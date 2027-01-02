//! The rig is the common authority for the skin's joints and melee contact.
//! Keep this in fixed point. Neither draw interpolation nor camera shake may
//! move anything in the simulation. No state outside two adjacent snapshots.

use super::{Live, MAX_PARTS, PartBox, Spent, boxes, quarry, swarm_of, with_kind};
use crate::breed::{build, fx, strike};
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::{self, V3};

// A relocation between snapshots has no physical path for a limb to cross.
const DISCONTINUITY: Fx = Fx::from_int(4);

pub fn slackness(s: Spent) -> (Fx, Fx) {
    // Keep the third cut of a clean step under the lowered shield.
    let sag = math::smoothstep(fx(i32::from(s.since), crate::tuning::first_sag().max(1)));
    let gather = crate::tuning::first_gather().max(5);
    // The count includes the current pose. At one there is no
    // movement left before returning to guard.
    let left = i32::from(s.left) - 1;
    let nod = |frames| sag.mul(math::smoothstep(fx(frames, gather * 4 / 5)));
    (nod(left), nod(left - gather / 5))
}

/// A tired animal offers its actual head to the hunter. Formerly this was
/// added only by the renderer, after the exchange had already taken place.
pub(super) fn rest(l: &Live, cue: Spent, parts: &mut [PartBox]) {
    let (body, head) = slackness(cue);
    if body <= Fx::ZERO && head <= Fx::ZERO {
        return;
    }
    let ahead = V3::from_turns(l.facing());
    let side = V3::new(ahead.z.neg(), Fx::ZERO, ahead.x);
    let breath = sin_turns(fx(i32::from(cue.left % 90), 90));
    let drop = fx(24, 100).sub(fx(6, 100).mul(breath)).mul(body);
    let pivot = parts
        .iter()
        .find(|b| b.name == "neck")
        .map(|b| b.centre.sub(ahead.scale(fx(12, 100))));
    let nod = |v: V3, angle: Fx| {
        let (a, u) = (v.dot(ahead), v.y);
        let (s, c) = (sin_turns(angle), cos_turns(angle));
        let mut rotated = v.add(ahead.scale(a.mul(c).add(u.mul(s)).sub(a)));
        rotated.y = u.mul(c).sub(a.mul(s));
        rotated
    };
    // A bite ends much nearer the ground than a stamp. Fold a high
    // neck, but let an already low head sink mostly with the shoulders.
    let floor = l.pos().y;
    let high = parts
        .iter()
        .find(|b| b.name == "head")
        .map_or(Fx::ZERO, |b| {
            b.centre
                .y
                .sub(floor)
                .sub(fx(17, 10))
                .mul(fx(5, 3))
                .max(Fx::ZERO)
                .min(Fx::ONE)
        });
    let angle = fx(28, 1000).add(high.mul(fx(84, 1000))).mul(head);
    let hanging = |b: &PartBox| {
        b.name.starts_with("neck")
            || b.name.starts_with("head")
            || b.name.starts_with("horn")
            || matches!(
                b.name,
                "crest" | "frill" | "tusk" | "jaw" | "look.light.halo"
            )
    };
    let mut lift = Fx::ZERO;
    for b in parts.iter_mut() {
        let fore = b.name.starts_with("fore");
        let leg = fore || b.name.starts_with("hind");
        let hung = hanging(b);
        let mut p = b.centre;
        if leg {
            // Splay the knees without lifting the feet.
            let (far, down) = if b.name.ends_with(".foot") {
                (42, 0)
            } else if b.name.ends_with(".lower") {
                (34, 15)
            } else if b.name.ends_with(".root") {
                (12, 100)
            } else {
                (24, 50)
            };
            let out = if p.sub(l.pos()).dot(side) < Fx::ZERO {
                -1
            } else {
                1
            };
            p = p
                .add(side.scale(fx(out * far, 100).mul(body)))
                .add(ahead.scale(fx(if fore { 4 * far } else { -4 * far }, 500).mul(body)));
            p.y = p.y.sub(drop.mul(fx(down, 100)));
        } else {
            if hung && let Some(pivot) = pivot {
                p = pivot.add(nod(p.sub(pivot), angle));
                // The head still sags after a low bite where the neck
                // was already nearly folded when recovery started.
                p.y = p.y.sub(head.mul(fx(19, 100)));
                b.axes = b.axes.map(|a| nod(a, angle));
            } else if b.name == "look.light.facet_plates" {
                p = p.sub(ahead.scale(body.mul(fx(1, 5))));
                p.y = p.y.sub(body.mul(fx(22, 100)));
                b.axes = b.axes.map(|a| nod(a, fx(-159, 1000).mul(body)));
            }
            p.y = p.y.sub(drop);
        }
        if hung {
            // Find the low corner along world up. Clipping centres
            // separately folded the jaw through the frill and could bury
            // the tips by more than half a metre. Move the chain together.
            let reach = b.axes[0]
                .y
                .abs()
                .mul(b.half.x)
                .add(b.axes[1].y.abs().mul(b.half.y))
                .add(b.axes[2].y.abs().mul(b.half.z));
            lift = lift.max(floor.add(reach).sub(p.y));
        } else {
            p.y = p.y.max(floor.add(fx(6, 100)));
        }
        b.centre = p;
    }
    if lift > Fx::ZERO {
        for b in parts.iter_mut().filter(|b| hanging(b)) {
            b.centre.y = b.centre.y.add(lift);
        }
    }
}

/// **Covered up** (the opening closed by the cap): the neck, head, horns and
/// frill lift and tip back, the frill rising most, against the flat guard of
/// an animal that was never open. Whole for the rest of the recovery.
pub(super) fn cover(l: &Live, parts: &mut [PartBox]) {
    let ahead = V3::from_turns(l.facing());
    for b in parts.iter_mut() {
        let up = if b.name == "frill" || b.name == "crest" {
            fx(34, 100)
        } else if b.name.starts_with("neck")
            || b.name.starts_with("head")
            || b.name.starts_with("horn")
            || matches!(b.name, "tusk" | "jaw" | "look.light.halo")
        {
            fx(22, 100)
        } else {
            continue;
        };
        b.centre.y = b.centre.y.add(up);
        b.centre = b.centre.sub(ahead.scale(up.mul(fx(1, 3))));
    }
}

const BLANK: PartBox = PartBox {
    centre: V3::ZERO,
    axes: [V3::ZERO; 3],
    half: V3::ZERO,
    name: "",
};

impl PartBox {
    fn local(&self, p: V3) -> V3 {
        let d = p.sub(self.centre);
        V3::new(
            d.dot(self.axes[0]),
            d.dot(self.axes[1]),
            d.dot(self.axes[2]),
        )
    }

    /// A blade, spear or hurt capsule against the same three oriented axes
    /// given to the joint. A radius dilates edges roundly, not as a box.
    pub fn touches(&self, from: V3, to: V3, radius: Fx) -> bool {
        self.overlaps(self.local(from), self.local(to), radius)
    }

    fn overlaps(&self, a: V3, b: V3, radius: Fx) -> bool {
        let mut half = self.half;
        let mut radius = radius;
        let misses =
            |x: Fx, y: Fx, h: Fx| x.min(y) > h.add(radius) || x.max(y) < h.add(radius).neg();
        if misses(a.x, b.x, half.x) || misses(a.y, b.y, half.y) || misses(a.z, b.z, half.z) {
            return false;
        }
        // The grown trunk rounds off each corner. Move the box faces
        // inward then put that thickness back as a spherical dilation.
        if matches!(
            self.name,
            "shoulders" | "barrel" | "abdomen" | "haunch" | "thorax" | "head"
        ) {
            let roll = half.x.min(half.y).min(half.z).mul(fx(2, 3));
            half = half.sub(V3::new(roll, roll, roll));
            radius = radius.add(roll);
        }
        if math::segment_box_gap(a, b, half.scale(Fx::ONE.neg()), half) > radius {
            return false;
        }
        if self.name == "frill" {
            // Its fan is an oval. A rectangular collar awarded hits half a
            // metre in empty air on diagonals. Restrict the joint to its
            // expanded ellipsoid, with room for the raised rim and ribs.
            let unit = |v: V3| {
                let scale = |x: Fx, h: Fx| x.div(h.add(radius).max(fx(1, 100)));
                V3::new(scale(v.x, half.x), scale(v.y, half.y), scale(v.z, half.z))
            };
            return math::segment_gap(unit(a), unit(b), V3::ZERO, V3::ZERO) <= fx(106, 100);
        }
        true
    }
}

/// Other families keep their native geometry (the burrower's plates, the
/// swarm's cloud). A hit reports the actual bone for frame-by-frame review.
pub fn blade(l: &Live, now: i32, origin: V3, from: V3, to: V3, radius: Fx) -> Option<&'static str> {
    let mut parts = [BLANK; MAX_PARTS];
    let n = boxes(l, now, origin, &mut parts);
    parts[..n]
        .iter()
        .find(|p| !strike::decoration(p.name) && p.touches(from, to, radius))
        .map(|p| p.name)
}

/// A projectile, erupting column or final shockwave has independent contact
/// geometry. Only the moving limbs leading up to an area impact use the rig.
pub fn strikers(l: &Live) -> Option<strike::Strikers> {
    if l.act != 3 || quarry::is(l) || swarm_of(l).is_some() {
        return None;
    }
    with_kind(l.kind as usize, |k| {
        let (spec, m) = k.actor.kit[l.index as usize]?;
        let frame = i32::from(l.act_a);
        if strike::beat(&spec, frame) != strike::Beat::Strike {
            return None;
        }
        match m.delivery {
            strike::Delivery::Swept => Some(m.strikers),
            strike::Delivery::Area(_)
                if frame < spec.startup + spec.active - 1
                    && spec.kind != build::MoveKind::Erupt
                    && !(spec.kind == build::MoveKind::Conjure
                        && k.actor.genome.organ.magic == crate::breed::Magic::Stone) =>
            {
                Some(m.strikers)
            }
            _ => None,
        }
    })
}

#[derive(Clone, Copy)]
pub struct Target {
    pub feet: V3,
    pub height: Fx,
    pub radius: Fx,
    pub untouchable: bool,
}

impl Target {
    fn spine(self, part: &PartBox) -> (V3, V3) {
        let inset = self.radius.min(self.height.mul(fx(1, 2)));
        let at = |dy| part.local(self.feet.add(V3::new(Fx::ZERO, dy, Fx::ZERO)));
        (at(inset), at(self.height.sub(inset)))
    }
}

/// Endpoints in the moving part's frame. Follow fast passes between adjacent
/// live samples. Sampling the *relative* motion keeps somebody running clear
/// of the horn from being struck by where the horn used to be. Never drag a
/// previous blow, warning, respawn or inactive frame into this contact.
fn passes(part: &PartBox, target: Target, previous: Option<(&PartBox, Target)>) -> bool {
    if target.untouchable {
        return false;
    }
    let (a, b) = target.spine(part);
    if part.overlaps(a, b, target.radius) {
        return true;
    }
    let Some((old, was)) = previous else {
        return false;
    };
    // The first vulnerable frame after a dodge owns its current overlap
    // only. A limb that already went past during the dodge cannot reach back.
    if was.untouchable {
        return false;
    }
    // Interpolate the relative *world* positions. A foreleg can cross
    // vertical and reverse its two transverse axes. Interpolating local
    // coordinates then sweeps the whole valley through the leg!
    let from = old.centre.sub(was.feet);
    let to = part.centre.sub(target.feet);
    let d = math::wide_len(to.sub(from));
    let extent = math::wide_len(part.half).max(math::wide_len(old.half));
    if math::far_on_an_axis(to, extent.add(target.height.max(was.height)).add(d)) {
        return false;
    }
    // Either sign describes the same box. Interpolate the nearest
    // representatives and rebuild a perpendicular frame at each sample.
    let axis = |i: usize| {
        let a = old.axes[i];
        if a.dot(part.axes[i]) < Fx::ZERO {
            a.scale(Fx::ONE.neg())
        } else {
            a
        }
    };
    let (x, y) = (axis(0), axis(1));
    let turn = math::wide_len(x.sub(part.axes[0])).add(math::wide_len(y.sub(part.axes[1])));
    let travel = d
        .add(turn.mul(extent))
        .add(target.height.sub(was.height).abs());
    let steps = (travel.div(fx(1, 10)).to_int() + 1).min(48);
    for i in 1..steps {
        let t = fx(i, steps);
        let along = math::lerp3(x, part.axes[0], t).normalized();
        let across = math::lerp3(y, part.axes[1], t);
        let up = along.cross(across).normalized();
        let joint = PartBox {
            centre: math::lerp3(from, to, t),
            axes: [along, up.cross(along), up],
            half: math::lerp3(old.half, part.half, t),
            name: part.name,
        };
        let body = Target {
            feet: V3::ZERO,
            height: math::lerp(was.height, target.height, t),
            radius: math::lerp(was.radius, target.radius, t),
            untouchable: false,
        };
        let (a, b) = body.spine(&joint);
        if joint.overlaps(a, b, body.radius) {
            return true;
        }
    }
    false
}

pub fn limb(
    l: &Live,
    now: i32,
    origin: V3,
    active: &strike::Strikers,
    target: Target,
    previous: (&Live, Target),
) -> Option<&'static str> {
    let mut parts = [BLANK; MAX_PARTS];
    let mut old = [BLANK; MAX_PARTS];
    let n = boxes(l, now, origin, &mut parts);
    let (prev, was) = previous;
    let sweep = prev.kind == l.kind
        && prev.index == l.index
        && prev.act == 3
        && prev.act_a.checked_add(1) == Some(l.act_a)
        && math::wide_len(target.feet.sub(was.feet)) < DISCONTINUITY
        && strikers(prev).is_some();
    let m = if sweep {
        boxes(prev, now.wrapping_sub(1), origin, &mut old)
    } else {
        0
    };
    for (i, p) in parts[..n].iter().enumerate() {
        if !strike::struck_by(p.name, active) || build::flesh::is_root(p.name) {
            continue;
        }
        let last = (i < m && old[i].name == p.name).then_some((&old[i], was));
        if passes(p, target, last) {
            return Some(p.name);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_in_one_frame_counts_but_parallel_travel_does_not() {
        let part = |x| PartBox {
            centre: V3::new(Fx::from_int(x), Fx::ONE, Fx::ZERO),
            axes: [
                V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE),
                V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO),
            ],
            half: V3::new(fx(1, 10), fx(1, 10), fx(1, 10)),
            name: "horns",
        };
        let target = |x| Target {
            feet: V3::new(Fx::from_int(x), Fx::ZERO, Fx::ZERO),
            height: fx(9, 5),
            radius: fx(1, 2),
            untouchable: false,
        };
        let dodging = Target {
            untouchable: true,
            ..target(0)
        };
        assert!(!passes(&part(0), dodging, None));
        assert!(!passes(&part(1), target(0), Some((&part(-1), dodging))));
        assert!(passes(&part(0), target(0), Some((&part(-1), dodging))));
        let mut flipped = part(8);
        for i in [0, 1] {
            flipped.axes[i] = flipped.axes[i].scale(Fx::ONE.neg());
        }
        assert!(!passes(&part(8), target(0), Some((&flipped, target(0)))));
        assert!(!passes(&part(1), target(0), None));
        assert!(passes(&part(1), target(0), Some((&part(-1), target(0)))));
        assert!(!passes(&part(1), target(0), Some((&part(-1), target(-2)))));
    }
}
