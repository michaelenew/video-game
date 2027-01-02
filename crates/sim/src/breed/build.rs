//! The genome as a body and a move set.
//!
//! The body comes out in the same terms the species tables are written in --
//! [`crate::beast::Bone`]s hanging off their parents at rest offsets in
//! metres, [`crate::beast::Part`] boxes on those bones, and
//! [`crate::beast::Leg`]s -- so a built genome and a hand-written creature
//! can be laid side by side (`tests/breed.rs` does: the Ridgeback's hips are
//! 4.95 m up in its table, and its genome builds to within a fifth of that).
//! Nothing is allocated: every list is a fixed array with a count.
//!
//! The move set is what the plan *can* do: a jaw bites, horns gore, a level
//! body on walking legs charges, a raptorial fore pair scythes and guards, a
//! wing that lifts stoops. Each move's frames and damage are read off the
//! sliders -- heavier and bigger is slower and harder, a quick tempo trims
//! the startup -- and its appetite off the disposition.

pub mod flesh;
pub mod organs;
pub mod trunk;

use super::drive::{Drive, Wings};
use super::plan::{Caps, assess};
use super::{
    Back, Build, Crown, Genome, HeadKind, Hide, Jaw, Role, Stance, Station, Tail, TailTip, Tip, fx,
};
use crate::beast::{Bone, Leg, MAX_BONES, MAX_PARTS, NO_PARENT, Part, bone, part};
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::tuning::HUMAN_REACTION_FRAMES;

// ---------------------------------------------------------------------------
// Scale
// ---------------------------------------------------------------------------

/// Two to a power between nought and eight, from a table of eighths.
fn pow2(x: Fx) -> Fx {
    const EIGHTHS: [Fx; 9] = [
        fx(1000, 1000),
        fx(1091, 1000),
        fx(1189, 1000),
        fx(1297, 1000),
        fx(1414, 1000),
        fx(1542, 1000),
        fx(1682, 1000),
        fx(1834, 1000),
        fx(2000, 1000),
    ];
    let x = x.clamp(Fx::ZERO, Fx::from_int(8));
    let whole = x.to_int();
    let frac = x.sub(Fx::from_int(whole));
    let step = frac.mul(Fx::from_int(8));
    let i = step.to_int().clamp(0, 7) as usize;
    let t = step.sub(Fx::from_int(i as i32));
    let f = EIGHTHS[i].add(EIGHTHS[i + 1].sub(EIGHTHS[i]).mul(t));
    Fx::from_int(1 << whole).mul(f)
}

/// The body's length in metres, nose to rump, from the size slider: 0.4 m
/// at nought, 36 m at one, doubling every sixth and a half of the way. A
/// gnawer is a quarter of the way along, the Ridgeback three quarters, the
/// Siegeshell near the end.
pub fn length_m(size: Fx) -> Fx {
    fx(2, 5).mul(pow2(size.mul(fx(13, 2))))
}

// ---------------------------------------------------------------------------
// The body
// ---------------------------------------------------------------------------

/// The most legs a body has: two per station, or two per segment of a
/// trunk -- the most the bone budget carries.
pub const MAX_LEGS: usize = super::MAX_TRUNK * 2;

/// A built body.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub bones: [Bone; MAX_BONES],
    pub bone_count: usize,
    pub parts: [Part; MAX_PARTS],
    pub part_count: usize,
    pub legs: [Leg; MAX_LEGS],
    pub leg_count: usize,
    /// Nose to rump, metres.
    pub length: Fx,
    /// How high the hips sit, metres.
    pub hips: Fx,
    /// Half the width of the torso.
    pub half_width: Fx,
    /// Tip to tip of the wings, metres, or zero.
    pub span: Fx,
    /// The pitch of the torso, in turns above level.
    pub pitch: Fx,
    /// Each part's axis: the unit direction its box runs along, in the
    /// body's frame. A part's box is authored in the frame this axis
    /// makes ([`frame`]): `shape.min`/`max` are along (axis, across,
    /// up), centred where the part sits. The game draws a part in its
    /// bone's rotated frame; this is that frame, written down.
    pub axes: [V3; MAX_PARTS],
    /// **The guard**: something was dropped because a count was past its
    /// cap -- a bone past [`MAX_BONES`], a part past [`MAX_PARTS`], a leg
    /// past [`MAX_LEGS`]. A body that overflowed is missing pieces that the
    /// genome asked for, and is never a creature to bake: `tests/breed.rs`
    /// asserts it false for every archetype and every gene's extremes.
    pub overflow: bool,
}

/// Vector arithmetic the builder needs and `V3` does not carry.
fn dot(a: V3, b: V3) -> Fx {
    a.x.mul(b.x).add(a.y.mul(b.y)).add(a.z.mul(b.z))
}

fn cross(a: V3, b: V3) -> V3 {
    V3::new(
        a.y.mul(b.z).sub(a.z.mul(b.y)),
        a.z.mul(b.x).sub(a.x.mul(b.z)),
        a.x.mul(b.y).sub(a.y.mul(b.x)),
    )
}

fn vlen(a: V3) -> Fx {
    dot(a, a).sqrt()
}

/// `a` made unit length; `+x` for a zero vector.
pub fn unit(a: V3) -> V3 {
    let l = vlen(a);
    if l < fx(1, 1000) {
        V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
    } else {
        a.scale(Fx::ONE.div(l))
    }
}

/// The frame an axis makes: `(across, up)`, both unit and perpendicular to
/// it. `up` is the world's up turned perpendicular to the axis (or `+x`
/// turned, for a vertical axis), and `across` is `up × axis`, so for an
/// axis along `+x` the frame is (`-z`, `+y`): a box's (along, across, up)
/// extents are its (x, z, y) ones. The sheet derives the same frame.
pub fn frame(axis: V3) -> (V3, V3) {
    let up = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);
    let x = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    // Most boxes lie along `+x`, and their frame is worked out exactly: the
    // general road below comes to the same, three square roots later.
    if axis == x {
        return (V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE.neg()), up);
    }
    // **Remembered**, as the land's samples are (`valley::land::Land::sample`):
    // a part's frame is asked for where it is laid, where it is stood, for its
    // lowest point and for its corners, in every pose of every move, and the
    // limbs that are not moving have the axes they had. It is a function of
    // the axis alone, so what is kept is what working it out gives.
    const KEPT: usize = 256;
    type Kept = Option<(V3, (V3, V3))>;
    thread_local! {
        static FRAMES: std::cell::RefCell<[Kept; KEPT]> =
            const { std::cell::RefCell::new([None; KEPT]) };
    }
    let h = (axis.x.raw() as u32).wrapping_mul(0x9E37_79B1)
        ^ (axis.y.raw() as u32).wrapping_mul(0x85EB_CA77)
        ^ (axis.z.raw() as u32).wrapping_mul(0xC2B2_AE35);
    let slot = ((h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D) >> (32 - KEPT.trailing_zeros())) as usize;
    if let Some((of, frame)) = FRAMES.with_borrow(|kept| kept[slot])
        && of == axis
    {
        return frame;
    }
    let frame = frame_worked_out(axis);
    FRAMES.with_borrow_mut(|kept| kept[slot] = Some((axis, frame)));
    frame
}

/// [`frame`], worked out.
fn frame_worked_out(axis: V3) -> (V3, V3) {
    let up = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);
    let x = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    let u = unit(axis);
    let mut w = up.sub(u.scale(dot(u, up)));
    let mut l = vlen(w);
    if l < fx(1, 100) {
        w = x.sub(u.scale(dot(u, x)));
        l = vlen(w);
    }
    // `unit`, from the length already taken.
    let w = if l < fx(1, 1000) {
        x
    } else {
        w.scale(Fx::ONE.div(l))
    };
    let v = cross(w, u);
    (v, w)
}

impl Body {
    pub fn bones(&self) -> &[Bone] {
        &self.bones[..self.bone_count]
    }
    pub fn parts(&self) -> &[Part] {
        &self.parts[..self.part_count]
    }
    pub fn legs(&self) -> &[Leg] {
        &self.legs[..self.leg_count]
    }
    pub fn bone_named(&self, name: &str) -> Option<usize> {
        self.bones().iter().position(|b| b.name == name)
    }
    /// The rest position of a bone in the body's frame, metres.
    pub fn at(&self, bone: usize) -> V3 {
        let mut b = bone;
        let mut p = V3::ZERO;
        let mut guard = 0;
        while b != NO_PARENT && guard < MAX_BONES {
            p = p.add(self.bones[b].rest);
            b = self.bones[b].parent;
            guard += 1;
        }
        p
    }
    /// A part's centre in the body's frame, metres.
    pub fn centre(&self, i: usize) -> V3 {
        self.placed(i).centre
    }

    /// A part stood where it is: its [`frame`] and centre worked out once,
    /// for a caller that asks the same part more than one thing.
    pub fn placed(&self, i: usize) -> Placed {
        let p = &self.parts[i];
        let u = self.axes[i];
        let (v, w) = frame(u);
        let c = p.shape.min.add(p.shape.max).scale(fx(1, 2));
        Placed {
            centre: self
                .at(p.shape.bone)
                .add(u.scale(c.x))
                .add(v.scale(c.y))
                .add(w.scale(c.z)),
            u,
            v,
            w,
            half: p.shape.max.sub(p.shape.min).scale(fx(1, 2)),
        }
    }

    /// A part's eight corners in the body's frame, metres.
    pub fn corners(&self, i: usize) -> [V3; 8] {
        self.placed(i).corners()
    }

    /// The highest point of any part, metres.
    pub fn top(&self) -> Fx {
        let mut top = Fx::ZERO;
        for i in 0..self.part_count {
            top = top.max(self.placed(i).heights().1);
        }
        top
    }

    /// The lowest point of one part, metres.
    pub fn lowest(&self, i: usize) -> Fx {
        self.placed(i).lowest()
    }
}

/// One part's box in the body's frame ([`Body::placed`]).
#[derive(Clone, Copy)]
pub struct Placed {
    pub centre: V3,
    pub(super) u: V3,
    pub(super) v: V3,
    pub(super) w: V3,
    pub(super) half: V3,
}

impl Placed {
    pub fn corners(&self) -> [V3; 8] {
        let h = self.half;
        let mut out = [self.centre; 8];
        for (k, corner) in out.iter_mut().enumerate() {
            let sa = if k & 1 == 0 { h.x } else { h.x.neg() };
            let sv = if k & 2 == 0 { h.y } else { h.y.neg() };
            let sw = if k & 4 == 0 { h.z } else { h.z.neg() };
            *corner = self
                .centre
                .add(self.u.scale(sa))
                .add(self.v.scale(sv))
                .add(self.w.scale(sw));
        }
        out
    }

    /// The least and the most height of its corners. Each corner's height is
    /// the centre's plus one of two steps on each of three axes, and a
    /// saturating add never turns an order round, so the extremes are the
    /// steps' own extremes and the eight corners are not built.
    fn heights(&self) -> (Fx, Fx) {
        let h = self.half;
        let (mut low, mut high) = (self.centre.y, self.centre.y);
        for (axis, half) in [(self.u.y, h.x), (self.v.y, h.y), (self.w.y, h.z)] {
            let (a, b) = (axis.mul(half), axis.mul(half.neg()));
            low = low.add(a.min(b));
            high = high.add(a.max(b));
        }
        (low, high)
    }

    /// Its lowest point, metres.
    pub fn lowest(&self) -> Fx {
        self.heights().0.min(Fx::from_int(1_000))
    }
}

/// How much of a low body's breadth a step of [`Menace::narrow`] leaves it.
const NARROW: [Fx; 3] = [fx(3, 4), fx(11, 20), fx(2, 5)];

const EMPTY_BONE: Bone = bone("", NO_PARENT, V3::ZERO, 0);
const EMPTY_PART: Part = part("", 0, V3::ZERO, V3::ZERO, 0);
const EMPTY_LEG: Leg = Leg {
    upper: 0,
    foot: 0,
    hip: 0,
    knee: 0,
    front: false,
    side: 0,
};

struct Rig {
    body: Body,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            body: Body {
                bones: [EMPTY_BONE; MAX_BONES],
                bone_count: 0,
                parts: [EMPTY_PART; MAX_PARTS],
                part_count: 0,
                legs: [EMPTY_LEG; MAX_LEGS],
                leg_count: 0,
                length: Fx::ZERO,
                hips: Fx::ZERO,
                half_width: Fx::ZERO,
                span: Fx::ZERO,
                pitch: Fx::ZERO,
                axes: [V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO); MAX_PARTS],
                overflow: false,
            },
        }
    }

    fn bone(&mut self, name: &'static str, parent: usize, rest: V3, side: i32) -> usize {
        let i = self.body.bone_count;
        if i < MAX_BONES {
            self.body.bones[i] = bone(name, parent, rest, side);
            self.body.bone_count += 1;
        } else {
            self.body.overflow = true;
        }
        i.min(MAX_BONES - 1)
    }

    fn part(&mut self, name: &'static str, bone: usize, min: V3, max: V3) -> usize {
        let i = self.body.part_count;
        if i < MAX_PARTS {
            self.body.parts[i] = part(name, bone, min, max, 0);
            self.body.part_count += 1;
        } else {
            self.body.overflow = true;
        }
        i.min(MAX_PARTS - 1)
    }

    /// A box centred on a point, half-sizes given.
    /// A box centred `at` (an offset from the bone, in the body's frame)
    /// running along `axis`, with half-extents `half` given as (along,
    /// up, across) -- the same order a box along `+x` would give them as
    /// (x, y, z). Stored in the axis's frame ([`frame`]) as the species
    /// tables store theirs in a bone's.
    fn along(&mut self, name: &'static str, bone: usize, at: V3, axis: V3, half: V3) -> usize {
        let u = unit(axis);
        let (v, w) = frame(u);
        let c = v3(dot(at, u), dot(at, v), dot(at, w));
        let h = v3(half.x, half.z, half.y);
        let i = self.part(name, bone, c.sub(h), c.add(h));
        self.body.axes[i] = u;
        i
    }

    /// Lift a part so its lowest corner rests on the floor.
    fn rest_on_floor(&mut self, i: usize) {
        let low = self.body.lowest(i);
        if low >= Fx::ZERO {
            return;
        }
        let u = self.body.axes[i];
        let (v, w) = frame(u);
        let up = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);
        let lift = v3(dot(up, u), dot(up, v), dot(up, w)).scale(low.neg());
        let p = &mut self.body.parts[i];
        p.shape.min = p.shape.min.add(lift);
        p.shape.max = p.shape.max.add(lift);
    }

    /// A box along the body's `+x`: `half` is (x, y, z).
    fn boxed(&mut self, name: &'static str, bone: usize, at: V3, half: V3) -> usize {
        self.along(name, bone, at, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), half)
    }

    /// A limb segment: a box from the bone's origin along `seg`, as thick
    /// as `girth`, reaching half a girth past either end so it meets what
    /// it joins.
    fn segment(&mut self, name: &'static str, bone: usize, seg: V3, girth: Fx) -> usize {
        let l = vlen(seg);
        self.along(
            name,
            bone,
            seg.scale(fx(1, 2)),
            seg,
            v3(l.mul(fx(1, 2)).add(girth.mul(fx(1, 2))), girth, girth),
        )
    }

    fn leg(&mut self, upper: usize, foot: usize, hip: usize, knee: usize, front: bool, side: i32) {
        let i = self.body.leg_count;
        if i < MAX_LEGS {
            self.body.legs[i] = Leg {
                upper,
                foot,
                hip,
                knee,
                front,
                side,
            };
            self.body.leg_count += 1;
        } else {
            self.body.overflow = true;
        }
    }
}

/// Names for the limb bones and parts, by station and side, so nothing is
/// formatted at build time.
pub(super) const LIMB_NAMES: [[[&str; 3]; 2]; super::STATIONS] = [
    [
        ["fore.l", "fore.l.lower", "fore.l.foot"],
        ["fore.r", "fore.r.lower", "fore.r.foot"],
    ],
    [
        ["midfore.l", "midfore.l.lower", "midfore.l.foot"],
        ["midfore.r", "midfore.r.lower", "midfore.r.foot"],
    ],
    [
        ["midhind.l", "midhind.l.lower", "midhind.l.foot"],
        ["midhind.r", "midhind.r.lower", "midhind.r.foot"],
    ],
    [
        ["hind.l", "hind.l.lower", "hind.l.foot"],
        ["hind.r", "hind.r.lower", "hind.r.foot"],
    ],
];

fn v3(x: Fx, y: Fx, z: Fx) -> V3 {
    V3::new(x, y, z)
}

// ---------------------------------------------------------------------------
// Proportions
// ---------------------------------------------------------------------------

/// The body's measurements in metres, before anything is placed: what the
/// posture pass balances and the builder draws. Positions are along the
/// torso's axis, forward positive, from the root.
#[derive(Clone, Copy, Debug)]
pub struct Proportions {
    pub len: Fx,
    pub torso: Fx,
    pub half_w: Fx,
    pub half_h: Fx,
    /// A tail's half-thickness at its root: what it was before the body
    /// was deepened (exploration 0033), because a tail sweep is a fight's
    /// to tune -- a jump clears it.
    pub tail_th: Fx,
    pub head_half: Fx,
    pub neck_len: Fx,
    pub tail_len: Fx,
    pub thorax: bool,
    pub abdomen: bool,
    pub shell: bool,
    /// Where the neck leaves: the front of the last segment.
    pub front: Fx,
    /// The rear of the last segment behind the root.
    pub rear: Fx,
    /// The furthest back a limb may attach: the haunch's rear.
    pub rear_attach: Fx,
    /// Each pair's length in metres (a wing's is longer than its share),
    /// where it attaches by default, and its half-thickness.
    pub limb: [Fx; super::STATIONS],
    pub attach: [Fx; super::STATIONS],
    pub girth: [Fx; super::STATIONS],
}

pub fn proportions(g: &Genome) -> Proportions {
    let s = &g.sliders;
    let len = length_m(s.size);
    let mut half_w = len.mul(fx(3, 50).add(s.mass.mul(fx(3, 50))));
    // A low body is wide -- a toad, a walking hill -- unless it stands on
    // spindles, whose width is in their legs: a spider's cephalothorax is
    // narrow and its legs make the span.
    let spindly = g.pairs().any(|(_, p)| p.role.grounded())
        && g.pairs()
            .filter(|(_, p)| p.role.grounded())
            .all(|(_, p)| p.build == Build::Spindle);
    if g.stance == Stance::Lowslung {
        half_w = half_w.mul(if spindly { fx(7, 5) } else { Fx::from_int(4) });
    }
    // **Deeper than it is wide** (exploration 0033): an animal's body is
    // carried on its legs and is as deep through the chest as it is broad.
    // The hand-edited lines took every standing body to about this; at a
    // half of its width it read as a slab. A low body stays flat.
    // A flier's deeper still: a bird is deep through the keel its wing
    // muscles hang from, and a thin one was dwarfed by its folded wings
    // (exploration 0034).
    let half_h = if g.stance == Stance::Lowslung {
        half_w.mul(fx(9, 20))
    } else if g.has_wings() {
        half_w.mul(fx(6, 5))
    } else {
        half_w.mul(fx(9, 10))
    };
    // **A deep narrow trunk** (the menace pass): a low body is four times as
    // wide as it is deep, and a body that carries `narrow` is as deep as it
    // was and narrower by a step.
    let menace = g.menace;
    if menace.narrow > 0 {
        half_w = half_w.mul(NARROW[(menace.narrow as usize).min(3) - 1]);
    }
    let tail_th = half_w.mul(fx(9, 40));
    // A flier's body carries its wings: a bird's breast is broad.
    if g.has_wings() && g.stance != Stance::Lowslung {
        half_w = half_w.mul(fx(6, 5));
    }
    let torso = match g.stance {
        // Two fifths on two pairs of legs or more: at three tenths a big
        // body stood on legs longer than the space between its shoulders
        // and hips, and they had no room to step (exploration 0034). A
        // biped's is short and compact over its one pair, as a bird's is.
        Stance::Level if g.grounded_pairs() >= 2 => len.mul(fx(2, 5)),
        Stance::Level => len.mul(fx(3, 10)),
        Stance::Upright => len.mul(fx(1, 4)),
        Stance::Lowslung => len.mul(fx(9, 20)),
        Stance::Limbless => len.mul(fx(1, 16)),
    };
    // And a little longer for every step of it.
    let torso = torso.mul(Fx::ONE.add(fx(3, 20).mul(Fx::from_int(menace.narrow.min(3) as i32))));
    let sixth = torso.mul(fx(1, 6));
    let front = if g.segments.thorax {
        torso.add(sixth)
    } else {
        torso.mul(fx(5, 6))
    };
    // An abdomen hangs from the waist at the haunch's rear and runs a
    // torso and a half behind it.
    let rear = if g.segments.abdomen {
        sixth.neg().sub(torso.mul(fx(3, 2)))
    } else {
        sixth.neg()
    };
    let head_half = len.mul(fx(1, 20)).add(half_w.mul(fx(1, 4)));
    let neck_len = match g.head {
        // A long neck (vocabulary round): 0.30, 0.45 or 0.60 of the length,
        // whatever the head kind, which only says how it is carried.
        _ if g.form.neck > 0 && g.head != HeadKind::Merged => {
            len.mul(fx(3, 20).mul(Fx::from_int(1 + g.form.neck.min(super::MAX_NECK) as i32)))
        }
        HeadKind::Forward => len.mul(fx(3, 20)),
        HeadKind::Raised => len.mul(fx(1, 5)),
        HeadKind::Low => len.mul(fx(3, 20)),
        HeadKind::Merged => len.mul(fx(1, 16)),
    };
    let tail_len = match g.segments.tail {
        Tail::None => Fx::ZERO,
        Tail::Level | Tail::Drooping => len.mul(fx(2, 5)),
        Tail::Raised => len.mul(fx(1, 4)),
    };
    let mut limb = [Fx::ZERO; super::STATIONS];
    let mut attach = [Fx::ZERO; super::STATIONS];
    let mut girth = [Fx::ZERO; super::STATIONS];
    for station in Station::ALL {
        let i = station.index();
        // Where a pair sits by default: under the front segment, along
        // the body, and just behind the root. On an upright body the
        // walking pairs cluster at the base of the raised part.
        attach[i] = match (g.stance, station) {
            (Stance::Upright, Station::Fore) => torso.mul(fx(1, 3)),
            (Stance::Upright, Station::MidFore) => sixth,
            (Stance::Upright, Station::MidHind) => torso.mul(fx(1, 12)),
            (Stance::Upright, Station::Hind) => torso.mul(fx(-1, 12)),
            (_, Station::Fore) => front.sub(sixth),
            (_, Station::MidFore) => torso.mul(fx(1, 2)),
            (_, Station::MidHind) => torso.mul(fx(1, 4)),
            (_, Station::Hind) => torso.mul(fx(-1, 12)),
        };
        let Some(p) = g.pair(station) else { continue };
        // A wing is longer than a leg of the same share: the Galewing's
        // reach nine metres on a body of five and a half.
        // A raptorial arm is a mantis's: three fifths of the share a leg
        // would have, folded at the chest -- longer, a crossbreed's
        // inherited from a wing reached two thirds of its body. Its strikes
        // are read off the whole body now, not the arm's sweep alone
        // (exploration 0034).
        limb[i] = if p.role == Role::Wing {
            p.length.mul(len).mul(fx(3, 2))
        } else if p.build == Build::Raptorial {
            p.length.mul(len).mul(fx(3, 5))
        } else {
            p.length.mul(len)
        };
        // A limb's half-thickness: a fourteenth of its length times its
        // girth, plus an eighth of the body's half-width unless it is a
        // spindle, and never under a thirtieth of its length.
        let mut gi = limb[i].mul(p.girth).mul(fx(1, 14));
        if p.build != Build::Spindle {
            gi = gi.add(half_w.mul(fx(1, 8)));
        }
        if p.build == Build::Raptorial {
            gi = gi.mul(fx(7, 10));
        }
        girth[i] = gi.max(limb[i].mul(fx(1, 30)));
    }
    Proportions {
        len,
        torso,
        half_w,
        half_h,
        tail_th,
        head_half,
        neck_len,
        tail_len,
        thorax: g.segments.thorax,
        abdomen: g.segments.abdomen,
        shell: g.minors.back == Back::Burden || g.minors.hide == Hide::Shell,
        front,
        rear,
        rear_attach: sixth.neg(),
        limb,
        attach,
        girth,
    }
}

// ---------------------------------------------------------------------------
// The body
// ---------------------------------------------------------------------------

/// Build the body, standing as its posture says.
pub fn body(g: &Genome) -> Body {
    let q = super::posture::posture(g);
    body_in(g, &q)
}

/// Build the body in a given posture.
pub fn body_in(g: &Genome, q: &super::posture::Posture) -> Body {
    build(g, q, &super::locomotion::rest(g))
}

/// The body in a posture, bent as a [`Drive`] says: the one way every
/// moment of a walk, a move or a flight is built.
pub fn body_driven(g: &Genome, q: &super::posture::Posture, d: &Drive) -> Body {
    build(g, q, d)
}

/// A moment of its walk: `phase` is where in the stride cycle, nought to
/// one, in the gait it walks in ([`super::locomotion::walking`]): feet planted
/// and swung in that gait's order, the body bobbing, a limbless body
/// throwing a wave down its length. A walk is never still.
pub fn body_posed(g: &Genome, q: &super::posture::Posture, phase: Fx) -> Body {
    let gait = super::locomotion::walking(g, q);
    build(
        g,
        q,
        &super::locomotion::drive(g, q, &gait, phase, fx(1, 2)),
    )
}

/// A moment of its flight: wings spread through the beat, legs trailing,
/// the body lifted off the floor by half its length. A creature whose
/// wings cannot lift it **flares** them on the ground instead -- spread
/// and standing. A creature with no wings walks. The pose that says
/// whether it flies, kept apart from how it stands, so a creature that
/// leans on its wings to walk still shows the wings it flies on.
pub fn body_flying(g: &Genome, q: &super::posture::Posture, phase: Fx) -> Body {
    build(g, q, &super::locomotion::flight(g, q, phase))
}

/// What a wing is made of, from the hide: three looks that each read as
/// a wing. Feathered keeps its chord to the tip and fans primaries behind
/// it; a membrane tapers to a point along a leading-edge finger; a furred
/// wing is a thick fringed plane.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WingLook {
    Feathered,
    Membrane,
    Furred,
}

impl WingLook {
    pub const fn of(hide: Hide) -> WingLook {
        match hide {
            Hide::Feathers => WingLook::Feathered,
            Hide::Fur => WingLook::Furred,
            Hide::Skin | Hide::Plates | Hide::Shell | Hide::Chitin | Hide::Slick => {
                WingLook::Membrane
            }
        }
    }

    /// The chord of each of the three segments, as shares of the body's
    /// length: the Galewing's root chord is three metres on a body of
    /// five and a half.
    const fn chords(self) -> [(i32, i32); 3] {
        match self {
            // Half as deep again as they were: a strap of a wing read as
            // a strap (exploration 0033).
            WingLook::Feathered => [(27, 40), (3, 5), (9, 20)],
            WingLook::Membrane => [(3, 4), (9, 20), (9, 40)],
            WingLook::Furred => [(3, 5), (21, 40), (3, 8)],
        }
    }

    /// Part names, by side, so the sheet can colour the look.
    const fn names(self, side: usize) -> [&'static str; 3] {
        match (self, side) {
            (WingLook::Feathered, 0) => {
                ["wing_feather.l", "wing_feather.l.mid", "wing_feather.l.tip"]
            }
            (WingLook::Feathered, _) => {
                ["wing_feather.r", "wing_feather.r.mid", "wing_feather.r.tip"]
            }
            (WingLook::Membrane, 0) => [
                "wing_membrane.l",
                "wing_membrane.l.mid",
                "wing_membrane.l.tip",
            ],
            (WingLook::Membrane, _) => [
                "wing_membrane.r",
                "wing_membrane.r.mid",
                "wing_membrane.r.tip",
            ],
            (WingLook::Furred, 0) => ["wing_fur.l", "wing_fur.l.mid", "wing_fur.l.tip"],
            (WingLook::Furred, _) => ["wing_fur.r", "wing_fur.r.mid", "wing_fur.r.tip"],
        }
    }
}

/// A genome's body as its plan alone lays it out, standing at rest, before
/// any [`flesh`]: what the search tells two plans apart by. It is choosing
/// between plans, and a row it has already baked is one of them.
pub fn plan_body(g: &Genome) -> Body {
    let q = super::posture::posture(g);
    let d = super::locomotion::rest(g);
    organs::attach(g, build_body(g, &q, &d))
}

/// A genome's body at rest with its [`flesh`] on, whether or not it wears any in
/// the game: for asking what one would look like before it does.
pub fn fleshed_body(g: &Genome) -> Body {
    let q = super::posture::posture(g);
    let mut r = Rig {
        body: build_body(g, &q, &super::locomotion::rest(g)),
    };
    flesh::fill(g, &proportions(g), &mut r);
    organs::attach(g, r.body)
}

fn build(g: &Genome, q: &super::posture::Posture, d: &Drive) -> Body {
    let mut body = build_body(g, q, d);
    if !q.bare && flesh::worn_by(g) {
        let mut r = Rig { body };
        flesh::fill(g, &proportions(g), &mut r);
        body = r.body;
    }
    organs::attach(g, body)
}

fn build_body(g: &Genome, q: &super::posture::Posture, d: &Drive) -> Body {
    if g.form.trunk > 0 && trunk::template(g).is_some() {
        return trunk::build(g, d, &proportions(g));
    }
    let mut r = Rig::new();
    let flies = super::plan::assess(g).caps.flies;
    // In the air: off the floor by half its length, legs trailing.
    let aloft = d.wings == Wings::Aloft && flies;
    // Wings spread in flight or in a flare on the ground; folded otherwise.
    let spread = d.wings != Wings::Folded && g.has_wings();
    let look = WingLook::of(g.minors.hide);
    let p = proportions(g);
    // **A collared body charges**: it carries a brow pair of horns pointing
    // forward (the menace pass's own, `BredNoseHorn` adds a third on the nose),
    // unless its genes already give it some.
    let menace = if flesh::collared(g) && g.menace.horns == 0 {
        super::Menace {
            horns: 1,
            horn_len: 3,
            horn_rise: 2,
            horn_out: 1,
            ..g.menace
        }
    } else {
        g.menace
    };

    let swell = Fx::ONE.add(d.swell).add(d.curl.mul(fx(1, 6))).max(fx(1, 2));
    let (len, torso, half_w, half_h) = (p.len, p.torso, p.half_w.mul(swell), p.half_h.mul(swell));
    let pitch = q.pitch.add(d.pitch);
    let along = v3(cos_turns(pitch), sin_turns(pitch), Fx::ZERO);
    r.body.length = len;
    r.body.hips = q.root;
    r.body.half_width = half_w;
    r.body.pitch = pitch;

    // A body swelling grows up from its belly, as a toad puffs up: grown
    // as much down as up, it went through the floor its short legs could
    // not lift it off (exploration 0035).
    let bob = if g.stance == Stance::Limbless {
        d.lift
    } else {
        d.lift.add(half_h.sub(p.half_h).max(Fx::ZERO))
    };
    let bob = if aloft {
        bob.add(len.mul(fx(1, 2)))
    } else {
        bob
    };
    let root = r.bone("root", NO_PARENT, v3(d.surge, q.root.add(bob), Fx::ZERO), 0);

    // The torso and its segments.
    let (fore_bone, fore_at) = if g.stance == Stance::Limbless {
        // A limbless body in motion throws a wave down its length: each
        // segment yaws a little further round than the last, and the
        // front of it lifts.
        let seg = along.scale(torso);
        let mut parent = root;
        r.along(
            "segment",
            root,
            V3::ZERO,
            along,
            v3(torso.mul(fx(1, 2)), half_w, half_w),
        );
        for (k, name) in ["neck1", "neck2", "neck3", "neck4", "neck5"]
            .into_iter()
            .enumerate()
        {
            let seg_k = if d.wave.is_some() || d.rise != Fx::ZERO {
                let yaw = match d.wave {
                    Some((phase, sway)) => sin_turns(phase.add(Fx::ratio(k as i32, 5))).mul(sway),
                    None => Fx::ZERO,
                };
                let lifted = if d.wave.is_some() {
                    fx(1, 40)
                } else {
                    Fx::ZERO
                };
                // Never past upright: a reared front stands, it does not curl back
                // over itself.
                let rise = lifted
                    .add(d.rise)
                    .mul(Fx::from_int(k as i32 + 1))
                    .min(fx(1, 5))
                    .max(fx(-1, 8));
                v3(
                    torso.mul(cos_turns(yaw)).mul(cos_turns(rise)),
                    torso.mul(sin_turns(rise)),
                    torso.mul(sin_turns(yaw)),
                )
            } else {
                seg
            };
            parent = r.bone(name, parent, seg_k, 0);
            r.along(
                name,
                parent,
                V3::ZERO,
                seg_k,
                v3(torso.mul(fx(11, 20)), half_w, half_w),
            );
        }
        (parent, seg)
    } else {
        let hump = Fx::from_int(g.menace.hump.min(3) as i32).mul(fx(1, 4));
        let third = along.scale(torso.mul(fx(1, 3)));
        let spine = r.bone("spine", root, third, 0);
        let chest = r.bone("chest", spine, third, 0);
        // A hump (the menace pass): the three boxes of the trunk share a
        // floor and differ in height, high at the shoulders and low at the
        // hips (its half height, and how far its middle is lifted, in the
        // body's half-depth).
        let (hh, hb, hs) = (
            (Fx::ONE.sub(hump).max(fx(1, 3)), hump.neg()),
            (Fx::ONE, Fx::ZERO),
            (Fx::ONE.add(hump), hump),
        );
        for (name, bone, (high, lift)) in [
            ("haunch", root, hh),
            ("barrel", spine, hb),
            ("shoulders", chest, hs),
        ] {
            r.along(
                name,
                bone,
                v3(Fx::ZERO, half_h.mul(lift), Fx::ZERO),
                along,
                v3(torso.mul(fx(1, 6)), half_h.mul(high), half_w),
            );
        }
        (chest, third)
    };
    let thorax = if g.segments.thorax {
        let t = r.bone("thorax", fore_bone, fore_at, 0);
        r.along(
            "thorax",
            t,
            V3::ZERO,
            along,
            v3(
                torso.mul(fx(1, 6)),
                half_h.mul(fx(3, 2)),
                half_w.mul(fx(4, 5)),
            ),
        );
        t
    } else {
        fore_bone
    };
    if g.segments.abdomen {
        // The waist: the haunch's rear. The abdomen runs back from it,
        // overlapping the haunch so the two are one body, tilted up a
        // little when it is a sac (a spider's) and trailing level when it
        // is not (a mantis's).
        let waist = along.scale(torso.mul(fx(-1, 6)));
        let a = r.bone("abdomen", root, waist, 0);
        let sac = g.minors.back == Back::Sacs;
        let (half_len, half_up, half_across) = if sac {
            (
                torso.mul(fx(3, 4)),
                torso.mul(fx(2, 5)),
                torso.mul(fx(11, 20)),
            )
        } else {
            (
                torso.mul(fx(3, 4)),
                half_h.mul(fx(6, 5)),
                half_w.mul(fx(9, 10)),
            )
        };
        // **Held off the floor** (2026-10-19). It trailed at the torso's
        // own pitch, so an upright torso -- a mantis's, nose up -- drove it
        // down into the ground (the Mantis's own, 0.8 m under). An abdomen
        // is carried: it points down a little at most, whatever the torso
        // does, and further up if its underside would still touch the floor
        // standing.
        let tilt = if sac { fx(1, 24) } else { Fx::ZERO }.add(d.abdomen);
        let rest = q.root.add(bob).add(waist.y);
        let depth = half_up.max(half_across);
        let under = |angle: Fx| {
            let (sa, ca) = (sin_turns(angle), cos_turns(angle));
            rest.add(half_len.mul(sa).mul(fx(9, 10)))
                .sub(half_len.mul(sa.abs()))
                .sub(depth.mul(ca.abs()))
        };
        let clear = q.root.mul(fx(3, 20));
        let mut angle = tilt.sub(pitch).max(fx(-1, 24));
        while under(angle) < clear && angle < fx(1, 8) {
            angle = angle.add(fx(1, 96));
        }
        let dir = v3(cos_turns(angle).neg(), sin_turns(angle), Fx::ZERO);
        let centre = dir.scale(half_len.mul(fx(9, 10)));
        r.along(
            "abdomen",
            a,
            centre,
            dir,
            v3(half_len, half_up, half_across),
        );
        if sac {
            // The sacs ride the top of it.
            r.along(
                "sacs",
                a,
                centre.add(v3(Fx::ZERO, half_up.mul(fx(4, 5)), Fx::ZERO)),
                dir,
                v3(
                    half_len.mul(fx(3, 5)),
                    half_up.mul(fx(2, 5)),
                    half_across.mul(fx(3, 5)),
                ),
            );
        }
    }
    if q.drags {
        // The rear rests on the floor and trails: a rump from the haunch's
        // underside down to the ground behind it.
        // A sloping segment from the haunch's underside to the floor.
        let th = half_h.mul(fx(1, 2));
        let start = v3(p.rear, half_h.neg().mul(fx(3, 5)), Fx::ZERO);
        let end = v3(p.rear.sub(q.drag_len), q.root.neg().add(th), Fx::ZERO);
        let run = end.sub(start);
        let rump = r.along(
            "rump",
            root,
            start.add(run.scale(fx(1, 2))),
            run,
            v3(vlen(run).mul(fx(1, 2)).add(th), th, half_w.mul(fx(4, 5))),
        );
        r.rest_on_floor(rump);
    }
    if g.minors.back == Back::Ridge {
        r.along(
            "ridge",
            root,
            v3(
                torso.mul(fx(1, 3)),
                half_h.add(half_h.mul(fx(1, 3))),
                Fx::ZERO,
            ),
            along,
            v3(
                torso.mul(fx(1, 2)),
                half_h.mul(fx(1, 3)),
                half_w.mul(fx(1, 4)),
            ),
        );
    }
    if menace.spines > 0 {
        // **Spines along the back** (the menace pass, decoration): they stand
        // on the top of the trunk, which slopes from the shoulders to the hips
        // when there is a hump, lean back, and are tall at the shoulders and
        // short at the rump.
        let on_body = |x: Fx, y: Fx| {
            v3(
                x.mul(cos_turns(pitch)).sub(y.mul(sin_turns(pitch))),
                x.mul(sin_turns(pitch)).add(y.mul(cos_turns(pitch))),
                Fx::ZERO,
            )
        };
        let h = Fx::from_int(menace.hump.min(3) as i32).mul(fx(1, 4));
        let n = menace.spines.min(8) as i32;
        let tall = Fx::from_int(menace.spine_height.clamp(1, 3) as i32).mul(fx(3, 20));
        let theta = pitch.add(fx(3, 10));
        let dir = v3(cos_turns(theta), sin_turns(theta), Fx::ZERO);
        for k in 0..n {
            let share = if n > 1 { Fx::ratio(k, n - 1) } else { Fx::ZERO };
            let x = torso.mul(fx(8, 10).sub(share.mul(fx(9, 10))));
            let along_top = x.div(torso.mul(fx(2, 3))).clamp(Fx::ZERO, fx(11, 10));
            let top = Fx::ONE
                .sub(h.mul(Fx::from_int(2)))
                .add(h.mul(Fx::from_int(4)).mul(along_top));
            let len = half_h.mul(tall).mul(Fx::ONE.sub(share.mul(fx(2, 5))));
            let base = on_body(x, half_h.mul(top));
            r.along(
                "spine",
                root,
                base.add(dir.scale(len)),
                dir,
                v3(len, half_h.mul(fx(1, 8)), half_h.mul(fx(1, 8))),
            );
        }
    }
    if g.minors.back == Back::Sail {
        // A fin: a thin plate standing over the spine two and a half
        // half-depths over it, a third of the torso long: tall and
        // narrow from the side.
        r.along(
            "sail",
            root,
            v3(torso.mul(fx(1, 4)), half_h.mul(fx(11, 5)), Fx::ZERO),
            along,
            v3(
                torso.mul(fx(3, 20)),
                half_h.mul(fx(13, 10)),
                half_w.mul(fx(1, 8)).max(fx(1, 100)),
            ),
        );
    }
    if p.shell {
        r.along(
            "shell",
            root,
            v3(torso.mul(fx(1, 3)), half_h.mul(fx(3, 2)), Fx::ZERO),
            along,
            v3(torso.mul(fx(3, 4)), half_h, half_w.mul(fx(11, 10))),
        );
    }

    // The head, on a neck raised as the posture says.
    // **A head carried low and heavy** (the menace pass): bigger, down on a
    // longer neck, a step of `carry` a tenth bigger and longer and a twentieth
    // of a turn lower.
    let carry = Fx::from_int(menace.carry.min(3) as i32);
    let head_half = p.head_half.mul(Fx::ONE.add(carry.mul(fx(1, 10))));
    let neck_len = p.neck_len.mul(Fx::ONE.add(d.neck_reach).max(fx(1, 4)));
    let neck_len = neck_len.mul(Fx::ONE.add(carry.mul(fx(1, 10))));
    let neck_yaw = d.neck_yaw;
    let neck_pitch = pitch
        .add(q.neck_rise)
        .add(d.neck_pitch)
        .sub(carry.mul(fx(1, 20)))
        // A collared head is carried low, muzzle forward (`BredHeadCarry`).
        .sub(if flesh::collared(g) {
            crate::tuning::bred_head_carry()
        } else {
            Fx::ZERO
        });
    let neck_dir = v3(
        cos_turns(neck_pitch).mul(cos_turns(neck_yaw)),
        sin_turns(neck_pitch),
        cos_turns(neck_pitch).mul(sin_turns(neck_yaw)),
    );
    let head = if g.head == HeadKind::Merged {
        // The front of the body is the head: as wide and as deep as the
        // body, a head's length long.
        let h = r.bone("head", thorax, along.scale(torso.mul(fx(1, 2))), 0);
        let deep = if g.stance == Stance::Limbless {
            half_w
        } else {
            half_h
        };
        r.along("head", h, V3::ZERO, along, v3(head_half, deep, half_w));
        h
    } else {
        let n = r.bone("neck", thorax, neck_dir.scale(neck_len.mul(fx(1, 2))), 0);
        let n2 = r.bone("neck2", n, neck_dir.scale(neck_len.mul(fx(1, 2))), 0);
        let h = r.bone("head", n2, neck_dir.scale(head_half), 0);
        // The neck runs the whole way from the body to the head, in two
        // overlapping pieces: a stalk on a body stood up.
        let stalk = if g.form.neck > 0 {
            // A long neck is a column, nearly as thick as the head is deep
            // (vocabulary round): a stalk read as a flagpole.
            fx(9, 10)
        } else if g.stance == Stance::Upright {
            fx(1, 3)
        } else {
            fx(3, 5)
        };
        let stalk = stalk.mul(Fx::ONE.add(carry.mul(fx(1, 12))));
        // The bones are the joints: `n` is half a neck out from the thorax,
        // `n2` a whole one, so a box a quarter of the neck ahead of its bone
        // floats off the body (the long neck's bug). A long neck is drawn
        // from the thorax to the head's centre instead -- one piece the first
        // half and a second to the head -- and the necks of every body
        // without the gene are as they were.
        if g.form.neck > 0 {
            let lap = head_half.mul(fx(1, 2));
            let half = neck_len.mul(fx(1, 4));
            r.along(
                "neck",
                n,
                neck_dir.scale(half.neg()),
                neck_dir,
                v3(half.add(lap), head_half.mul(stalk), head_half.mul(stalk)),
            );
            // From half a neck out to the head's centre, hung on the second
            // bone; `n2` is `far` less the half neck from its own start.
            let far = neck_len.mul(fx(1, 2)).add(head_half);
            let mid = far.mul(fx(1, 2));
            r.along(
                "neck",
                n2,
                neck_dir.scale(mid.sub(neck_len.mul(fx(1, 2)))),
                neck_dir,
                v3(mid.add(lap), head_half.mul(stalk), head_half.mul(stalk)),
            );
        } else {
            for bone in [n, n2] {
                r.along(
                    "neck",
                    bone,
                    neck_dir.scale(neck_len.mul(fx(1, 4))),
                    neck_dir,
                    v3(
                        neck_len.mul(fx(3, 10)),
                        head_half.mul(stalk),
                        head_half.mul(stalk),
                    ),
                );
            }
        }
        // Stood up, the neck is a stalk and the head wider than it
        // (exploration 0033). The head stays on the neck's line here, where
        // a bite is aimed by it; the growing carries it level
        // (`game::bred`).
        let wide = if g.stance == Stance::Upright {
            fx(13, 10)
        } else {
            Fx::ONE
        };
        r.along(
            "head",
            h,
            V3::ZERO,
            neck_dir,
            v3(
                // A longer head, a quarter of its length a step.
                head_half
                    .mul(Fx::ONE.add(Fx::from_int(menace.long_head.min(3) as i32).mul(fx(1, 4)))),
                head_half.mul(fx(4, 5)),
                head_half.mul(fx(4, 5)).mul(wide),
            ),
        );
        h
    };
    if menace.horns > 0 || menace.tusks > 0 || menace.beak > 0 {
        // **Horns, tusks and a beak** (the menace pass, dressing drawn to a
        // point): horns rise up and forward from the brow and spread out,
        // tusks come forward past the snout and curve up, a beak plate leads
        // the head. Their lengths are shares of the head's.
        let dirp = |pitch: Fx, yaw: Fx| {
            v3(
                cos_turns(pitch).mul(cos_turns(yaw)),
                sin_turns(pitch),
                cos_turns(pitch).mul(sin_turns(yaw)),
            )
        };
        let step = |n: u8| Fx::from_int(n as i32);
        for side in [1, -1] {
            let sd = Fx::from_int(side);
            for pair in 0..menace.horns.min(2) as i32 {
                // The first pair is the long steep one, the second shorter
                // and further out.
                let out = step(menace.horn_out.min(3))
                    .mul(fx(1, 28))
                    .mul(Fx::from_int(1 + pair));
                let rise = step(menace.horn_rise.min(3)).mul(fx(1, 14));
                let rise = if pair == 0 { rise } else { rise.mul(fx(3, 4)) };
                let axis = dirp(neck_pitch.add(rise), neck_yaw.add(out.mul(sd)));
                let across = if pair == 0 { 5 } else { 8 };
                let up = if pair == 0 { 8 } else { 6 };
                let at = v3(
                    head_half.mul(fx(3, 10)),
                    head_half.mul(fx(up, 10)),
                    head_half.mul(fx(side * across, 10)),
                );
                let long = step(menace.horn_len.clamp(1, 3)).mul(fx(3, 4));
                let l = head_half
                    .mul(long)
                    .mul(if pair == 0 { Fx::ONE } else { fx(2, 3) });
                // Thicker on a collared body's charging pair: a thin dark spike
                // does not read at a fighter's distance.
                let thick = if flesh::collared(g) {
                    fx(2, 5)
                } else {
                    fx(1, 5)
                };
                r.along(
                    "horn",
                    head,
                    at.add(axis.scale(l)),
                    axis,
                    v3(l, head_half.mul(thick), head_half.mul(thick)),
                );
            }
            if menace.tusks > 0 {
                let tusk = dirp(
                    neck_pitch.add(step(menace.tusk_curve.min(3)).mul(fx(1, 32))),
                    neck_yaw.add(fx(1, 40).mul(sd)),
                );
                let at = v3(
                    head_half,
                    head_half.mul(fx(-2, 10)),
                    head_half.mul(fx(side * 5, 10)),
                );
                let l = head_half.mul(step(menace.tusks.min(3))).mul(fx(11, 30));
                r.along(
                    "tusk",
                    head,
                    at.add(tusk.scale(l)),
                    tusk,
                    v3(l, head_half.mul(fx(1, 5)), head_half.mul(fx(1, 5))),
                );
            }
        }
        // A third horn, on the nose (`BredNoseHorn`): one rhinoceros horn
        // pointing forward and up from the front of the head.
        if flesh::collared(g) && crate::tuning::bred_nose_horn() {
            let axis = dirp(neck_pitch.add(fx(1, 16)), neck_yaw);
            let l = head_half.mul(fx(11, 10));
            r.along(
                "horn",
                head,
                v3(
                    head_half.mul(fx(13, 10)),
                    head_half.mul(fx(3, 10)),
                    Fx::ZERO,
                )
                .add(axis.scale(l)),
                axis,
                v3(l, head_half.mul(fx(3, 10)), head_half.mul(fx(3, 10))),
            );
        }
        if menace.beak > 0 {
            let l = head_half.mul(step(menace.beak.min(3))).mul(fx(2, 5));
            r.along(
                "beak",
                head,
                v3(
                    head_half.mul(fx(14, 10)).add(l.mul(fx(1, 2))),
                    head_half.mul(fx(-1, 10)),
                    Fx::ZERO,
                ),
                neck_dir,
                v3(l, head_half.mul(fx(3, 10)), head_half.mul(fx(3, 10))),
            );
        }
    }
    match g.minors.crown {
        Crown::Horns => {
            r.along(
                "horns",
                head,
                v3(head_half.mul(fx(1, 2)), head_half, Fx::ZERO),
                neck_dir,
                v3(head_half.mul(fx(1, 2)), head_half.mul(fx(1, 2)), head_half),
            );
        }
        Crown::Crest => {
            r.along(
                "crest",
                head,
                v3(Fx::ZERO, head_half, Fx::ZERO),
                neck_dir,
                v3(
                    head_half.mul(fx(3, 5)),
                    head_half.mul(fx(1, 2)),
                    head_half.mul(fx(1, 5)),
                ),
            );
        }
        Crown::Frill => {
            // One flat plate behind the skull, standing across the neck's
            // line and as wide as the torso: wide at the top from the front.
            r.along(
                "frill",
                head,
                neck_dir.scale(head_half.mul(fx(-4, 5))).add(v3(
                    Fx::ZERO,
                    head_half.mul(fx(5, 4)),
                    Fx::ZERO,
                )),
                neck_dir,
                v3(
                    head_half.mul(fx(1, 3)),
                    head_half.mul(fx(5, 2)),
                    half_w.mul(fx(7, 5)).max(head_half.mul(fx(5, 2))),
                ),
            );
        }
        Crown::Feelers | Crown::None => {}
    }
    if g.minors.jaw != Jaw::Grinder || menace.jaw > 0 {
        // The jaw drops open about its hinge at the back of the head.
        let gape = d.jaw.mul(fx(1, 8));
        let jaw_pitch = neck_pitch.sub(gape);
        let jaw_dir = v3(
            cos_turns(jaw_pitch).mul(cos_turns(neck_yaw)),
            sin_turns(jaw_pitch),
            cos_turns(jaw_pitch).mul(sin_turns(neck_yaw)),
        );
        let hinge = neck_dir.scale(head_half.mul(fx(-1, 2)));
        r.along(
            "jaw",
            head,
            hinge.add(jaw_dir.scale(head_half)).add(v3(
                Fx::ZERO,
                head_half.mul(fx(-3, 5)),
                Fx::ZERO,
            )),
            jaw_dir,
            {
                // A jaw that shows (the menace pass): deeper and longer a step.
                let j = Fx::from_int(menace.jaw.min(3) as i32);
                v3(
                    head_half.mul(fx(3, 5).add(j.mul(fx(3, 20)))),
                    head_half.mul(fx(1, 4).add(j.mul(fx(3, 40)))),
                    head_half.mul(fx(3, 5)),
                )
            },
        );
    }

    // The tail.
    let tail_len = p.tail_len;
    if g.stance == Stance::Limbless {
        let seg = along.scale(torso.neg());
        let mut parent = root;
        for (k, name) in ["tail1", "tail2", "tail3", "tail4", "tail5"]
            .into_iter()
            .enumerate()
        {
            let seg = if let Some((phase, sway)) = d.wave {
                let yaw = sin_turns(phase.sub(Fx::ratio(k as i32 + 1, 5))).mul(sway);
                v3(
                    torso.neg().mul(cos_turns(yaw)),
                    Fx::ZERO,
                    torso.neg().mul(sin_turns(yaw)),
                )
            } else {
                seg
            };
            parent = r.bone(name, parent, seg, 0);
            r.along(
                name,
                parent,
                V3::ZERO,
                seg,
                v3(
                    torso.mul(fx(11, 20)),
                    half_w.mul(fx(4, 5)),
                    half_w.mul(fx(4, 5)),
                ),
            );
        }
    } else if tail_len > Fx::ZERO {
        let droop = match g.segments.tail {
            Tail::Drooping => fx(-1, 8),
            Tail::Raised => fx(1, 6),
            _ => Fx::ZERO,
        };
        // Each segment a little further round than the last, so the tail
        // bends rather than pivots.
        let seg_at = |k: i32| {
            let yaw = d.tail_yaw.mul(Fx::from_int(k + 1));
            let droop = droop.add(d.tail_pitch.mul(Fx::from_int(k + 1)));
            let l = tail_len.mul(fx(1, 3));
            v3(
                l.neg().mul(cos_turns(droop)).mul(cos_turns(yaw)),
                l.mul(sin_turns(droop)),
                l.neg().mul(cos_turns(droop)).mul(sin_turns(yaw)),
            )
        };
        let t1 = r.bone("tail1", root, seg_at(0), 0);
        let t2 = r.bone("tail2", t1, seg_at(1), 0);
        let t3 = r.bone("tail3", t2, seg_at(2), 0);
        let th = p.tail_th.mul(swell);
        // Each piece runs from its joint to the next, a little past, so
        // the tail is one curve and not three sticks.
        let piece = tail_len.mul(fx(1, 6)).add(th.mul(fx(1, 2)));
        r.along(
            "tail",
            t1,
            seg_at(1).scale(fx(1, 2)),
            seg_at(1),
            v3(piece, th, th),
        );
        r.along(
            "tail, middle",
            t2,
            seg_at(2).scale(fx(1, 2)),
            seg_at(2),
            v3(piece, th.mul(fx(4, 5)), th.mul(fx(4, 5))),
        );
        let tip_half = match g.minors.tail_tip {
            TailTip::Club => th,
            TailTip::Blade => th.mul(fx(1, 2)),
            TailTip::Sting | TailTip::Plain => th.mul(fx(3, 5)),
        };
        r.along(
            "tail tip",
            t3,
            seg_at(3).scale(fx(1, 2)),
            seg_at(3),
            v3(piece, tip_half, tip_half),
        );
    }

    // The limbs, each standing as its station's pose says.
    // Tip to tip with the wings open, whatever pose they are in now.
    let mut span = Fx::ZERO;
    for (st, pair) in g.pairs() {
        if pair.role == Role::Wing {
            span = span.max(p.limb[st.index()].add(half_w).mul(Fx::from_int(2)));
        }
    }
    let hang = half_h.mul(super::posture::ATTACH_DOWN);
    // How far each pair steps out of its neighbours' way.
    let room = out_of_the_way(g, q, &p, pitch, hang);
    for station in Station::ALL {
        let i = station.index();
        let Some(pair) = g.pair(station) else {
            continue;
        };
        let pose = q.stations[i];
        let limb = p.limb[i];
        let girth = p.girth[i];
        let fore = matches!(station, Station::Fore | Station::MidFore);
        // The hip: on the flank, down at the belly line, where the posture
        // put the pair along the body.
        // A wing that is not walked on roots at the top of the flank, as a
        // bird's does; every other limb at the belly line.
        let root_at = if pair.role == Role::Wing && !pose.wing_walks {
            half_h.mul(fx(1, 2)).neg()
        } else if q.bellied {
            // A body on its belly carries its legs up its flank, a
            // thickness and a half off the floor: hung at the belly line,
            // they lay along it (exploration 0035).
            let at = q.root.add(pose.attach.mul(sin_turns(pitch)));
            hang.min(at.sub(girth.mul(fx(3, 2)))).max(half_h.neg())
        } else if super::posture::splayed(g.stance, pair.build) && !pose.wing_walks {
            // A sprawling leg runs out level from its hip: hung lower than
            // its own thickness off the floor (and a quarter, for the walk's
            // bob), it lay along it (exploration 0035). The hip goes up the
            // flank as far as that needs, and no further than the leg still
            // reaches the floor from.
            let standing = super::posture::standing_length(g.stance, pair.build, false, limb);
            let at = q.root.add(pose.attach.mul(sin_turns(pitch)));
            let want = girth
                .mul(fx(5, 4))
                .add(fx(1, 20))
                .min(standing.mul(fx(97, 100)));
            hang.min(at.sub(want)).max(half_h.neg())
        } else {
            hang
        };
        let hip_at = v3(
            pose.attach.mul(cos_turns(pitch)),
            pose.attach.mul(sin_turns(pitch)).sub(root_at),
            Fx::ZERO,
        );
        let hip_y = q.root.add(hip_at.y);
        for (side_i, side) in [-1, 1].into_iter().enumerate() {
            let names = LIMB_NAMES[station.index()][side_i];
            let sd = Fx::from_int(side);
            let z = half_w.mul(sd);
            let hip = r.bone(names[0], root, v3(hip_at.x, hip_at.y, z), side);
            let half_limb = limb.mul(fx(1, 2));
            // How far the wing has grown, nought to one: its chord grows
            // with it, so a wing that was a leg a few generations ago is a
            // small wing, folded or spread, and a full one a full one.
            let grown = pair.length.max(fx(1, 5));
            // How far behind the shoulder a folded wing may lie: to about
            // the tip of the tail, or the rump without one.
            let reach_back = pose
                .attach
                .add(torso.mul(fx(1, 6)))
                .add(p.tail_len.mul(fx(4, 5)));
            if pair.role == Role::Wing && spread {
                // A wing spread: three segments out to the side, swept
                // back and rising a little, each a broad thin plane. The
                // arm under it is shorter than the limb it balances as
                // (exploration 0033): at its full length the body was a
                // speck between two straps. Feathered, the feathers carry
                // the rest of the span.
                let limb = limb.mul(if look == WingLook::Feathered {
                    fx(3, 4)
                } else {
                    fx(5, 6)
                });
                let seg = limb.mul(fx(1, 3));
                let sweep = if aloft {
                    // In the air, a beat: the wing rises and falls.
                    let a = d.beat;
                    v3(
                        limb.mul(fx(-1, 10)),
                        seg.mul(sin_turns(a)).add(limb.mul(fx(1, 15))),
                        seg.mul(cos_turns(a)).mul(sd),
                    )
                } else {
                    // On the ground, a flare: spread and raised.
                    v3(limb.mul(fx(-1, 10)), limb.mul(fx(1, 8)), seg.mul(sd))
                };
                let thick = match look {
                    WingLook::Furred => len.mul(fx(1, 40)).max(girth.mul(fx(1, 2))),
                    _ => len.mul(fx(1, 100)).max(girth.mul(fx(1, 5))),
                };
                let arm = r.bone(names[1], hip, sweep, side);
                let hand = r.bone(names[2], arm, sweep, side);
                let chords = look.chords();
                let wnames = look.names(side_i);
                let bones = [hip, arm, hand];
                for k in 0..3 {
                    let chord = len.mul(fx(chords[k].0, chords[k].1)).mul(grown);
                    // One plane along the segment, a little past either
                    // end so the segments meet, its area aft of the bone.
                    let at =
                        sweep
                            .scale(fx(1, 2))
                            .add(v3(chord.mul(fx(-1, 4)), Fx::ZERO, Fx::ZERO));
                    r.along(
                        wnames[k],
                        bones[k],
                        at,
                        sweep,
                        v3(
                            vlen(sweep).mul(fx(1, 2)).add(thick),
                            thick,
                            chord.mul(fx(1, 2)),
                        ),
                    );
                    if look == WingLook::Membrane {
                        // The finger along the leading edge.
                        r.along(
                            wnames[k],
                            bones[k],
                            sweep.scale(fx(1, 2)),
                            sweep,
                            v3(
                                seg.mul(fx(1, 2)),
                                thick.mul(Fx::from_int(2)),
                                thick.mul(Fx::from_int(2)),
                            ),
                        );
                    }
                }
                if look == WingLook::Feathered {
                    // Primaries: a fan trailing behind the tip.
                    r.along(
                        wnames[2],
                        hand,
                        v3(
                            sweep.x.sub(len.mul(fx(3, 10))),
                            sweep.y,
                            sweep.z.mul(fx(4, 5)),
                        ),
                        sweep,
                        v3(seg.mul(fx(1, 4)), thick, len.mul(fx(1, 6))),
                    );
                }
                span = limb.add(half_w).mul(Fx::from_int(2));
                continue;
            }
            if pair.role == Role::Wing && !pose.wing_walks {
                // A wing folded and held: the humerus back along the
                // flank, the forearm forward to a wrist just below the
                // shoulder, coming down toward the floor as the body
                // leans more on it, the hand folded back to the flank.
                let (arm_a, arm_b) = wing_arm(limb);
                // Eased in: a wing is held high and tight until the body
                // really leans on it, then comes down to the floor.
                let reach_lean = super::unit(pose.wing_lean.div(super::posture::WING_PLANT));
                let reach_lean = reach_lean.mul(reach_lean);
                let held = limb.mul(fx(1, 20));
                let floor = hip_y.sub(girth);
                // Short of the floor until it is planted and walked on: a
                // wrist touching it would carry weight (exploration 0034).
                let down = held.add(floor.sub(held).max(Fx::ZERO).mul(reach_lean).mul(fx(4, 5)));
                // **Along the body** (exploration 0034): the humerus back
                // and a little down the flank, the forearm forward along it
                // to a wrist at the front of the breast -- in the body's own
                // frame, so a body tipped up keeps its wing on its side
                // rather than a plank across it -- and the wrist lowered
                // toward the floor as far as the body leans on it.
                let up_b = v3(sin_turns(pitch).neg(), cos_turns(pitch), Fx::ZERO);
                let elbow = along
                    .scale(arm_a.mul(fx(-9, 10)))
                    .add(up_b.scale(arm_a.mul(fx(-2, 5))));
                let held_wrist = elbow
                    .add(along.scale(arm_b.mul(fx(19, 20))))
                    .add(up_b.scale(arm_b.mul(fx(-1, 10))));
                let low_wrist = v3(limb.mul(fx(1, 10)), down.neg(), Fx::ZERO);
                let wrist =
                    held_wrist.add(low_wrist.sub(held_wrist).scale(reach_lean.mul(fx(4, 5))));
                let lower = wrist.sub(elbow);
                let girth = walking_wing_girth(len, girth);
                let wnames = look.names(side_i);
                let e = r.bone(names[1], hip, elbow, side);
                let w = r.bone(names[2], e, lower, side);
                r.segment(wnames[0], hip, elbow, girth);
                r.segment(wnames[1], e, lower, girth);
                fold_planes(
                    &mut r,
                    look,
                    side_i,
                    e,
                    w,
                    lower,
                    // Back from the wrist to the flank behind the shoulder,
                    // in the body's frame: along it when the wing is held,
                    // up from a wrist lowered toward the floor.
                    along.scale(limb.mul(fx(-9, 20))).sub(wrist),
                    limb,
                    len,
                    girth,
                    grown,
                    reach_back,
                    half_h,
                );
                continue;
            }
            if !pose.grounded {
                // A striking limb held up and forward: folded blades.
                let (upper, lower) = match pair.build {
                    // A mantis's fold: the upper arm up and forward from
                    // the shoulder, the blade folded back down under it
                    // with its point ahead -- a Z held at the chest.
                    // Walking, the leading arm half-extends.
                    // Cocked, the blade is raised open over the shoulder;
                    // thrust, the whole arm is out straight ahead.
                    Build::Raptorial => {
                        let (u, l) = arm_pose(
                            d.arms[side_i],
                            [((2, 5), (9, 10)), ((7, 10), (7, 10)), ((19, 20), (3, 10))],
                            [((1, 2), (4, 5)), ((1, 4), (-9, 10)), ((19, 20), (-1, 5))],
                        );
                        (
                            v3(
                                half_limb.mul(u.0),
                                half_limb.mul(u.1),
                                half_w.mul(fx(-1, 4)).mul(sd),
                            ),
                            v3(half_limb.mul(l.0), half_limb.mul(l.1), Fx::ZERO),
                        )
                    }
                    _ => {
                        let (u, l) = arm_pose(
                            d.arms[side_i],
                            [((-1, 5), (9, 10)), ((1, 2), (-1, 2)), ((9, 10), (-1, 5))],
                            [((3, 5), (4, 5)), ((1, 2), (0, 1)), ((1, 1), (0, 1))],
                        );
                        (
                            v3(half_limb.mul(u.0), half_limb.mul(u.1), Fx::ZERO),
                            v3(half_limb.mul(l.0), half_limb.mul(l.1), Fx::ZERO),
                        )
                    }
                };
                // The upper part swung up from the hip as far as keeps it
                // off the floor, its length kept: on a body resting on its
                // belly, a held leg's thigh went into the floor (exploration
                // 0035).
                let upper = {
                    let len = vlen(upper).max(fx(1, 100));
                    let floor = q.root.mul(fx(1, 10)).add(girth).sub(hip_y);
                    if aloft || upper.y >= floor {
                        upper
                    } else {
                        let y = floor.min(len);
                        let flat = len.mul(len).sub(y.mul(y)).max(Fx::ZERO).sqrt();
                        let along = v3(upper.x, Fx::ZERO, upper.z);
                        let along_len = vlen(along);
                        if along_len < fx(1, 1000) {
                            v3(flat, y, Fx::ZERO)
                        } else {
                            let k = flat.div(along_len);
                            v3(upper.x.mul(k), y, upper.z.mul(k))
                        }
                    }
                };
                // **Held clear of the floor** (exploration 0034): a long arm
                // folded on a low body rested its point on the ground. The
                // forearm swings forward, keeping its length, until the tip
                // is a tenth of the body's height up.
                let tip = match pair.tip {
                    Tip::Blade => girth.mul(Fx::from_int(6)),
                    _ => girth.mul(Fx::from_int(3)),
                };
                let lower = {
                    let l = vlen(lower).max(fx(1, 100));
                    let k = Fx::ONE.add(tip.div(l));
                    let clear = q.root.mul(fx(1, 10));
                    let want = clear.sub(hip_y).sub(upper.y).div(k);
                    if aloft || lower.y >= want {
                        lower
                    } else {
                        let y = want.min(l);
                        let x = l.mul(l).sub(y.mul(y)).max(Fx::ZERO).sqrt();
                        v3(x, y, lower.z)
                    }
                };
                let knee = r.bone(names[1], hip, upper, side);
                let foot = r.bone(names[2], knee, lower, side);
                r.segment(names[0], hip, upper, girth);
                r.segment(names[1], knee, lower, girth);
                let tip_half = match pair.tip {
                    Tip::Blade => v3(
                        girth.mul(fx(3, 1)),
                        girth.mul(fx(1, 2)),
                        girth.mul(fx(1, 2)),
                    ),
                    _ => v3(girth.mul(fx(3, 2)), girth, girth),
                };
                r.along(names[2], foot, V3::ZERO, lower, tip_half);
                continue;
            }
            // A standing limb: hip to foot is a straight line of length d,
            // with the foot `reach` ahead of the hip on the floor; the
            // joint sits off the midpoint of that line.
            let splay = super::posture::splayed(g.stance, pair.build);
            let standing =
                super::posture::standing_length(g.stance, pair.build, pose.wing_walks, limb);
            // Where the drive has the foot: ahead of or behind its
            // standing spot, and off the floor.
            let foot = d.feet[i][side_i];
            let (swing, lift) = (standing.mul(foot.forward), standing.mul(foot.lift));
            let (mut down, mut reach) = if aloft {
                // In the air the legs trail, folded under and back.
                (
                    standing.mul(fx(11, 20)).sub(lift),
                    standing.mul(fx(-9, 20)).add(swing),
                )
            } else {
                // A swinging foot comes up no higher than two thirds of its
                // hip: on a body low on its belly, lifted past the hip it
                // turned the leg inside out, its knee forward and up through
                // the leg in front (exploration 0035).
                (
                    hip_y.sub(lift.min(hip_y.mul(fx(2, 3)))),
                    pose.reach.add(swing),
                )
            };
            let mut d = down.mul(down).add(reach.mul(reach)).sqrt();
            if d > standing {
                // It cannot reach: it hangs toward the floor.
                let k = standing.div(d.max(fx(1, 100)));
                down = down.mul(k);
                reach = reach.mul(k);
                d = standing;
            }
            let (upper, lower) = match pair.build {
                _ if pose.wing_walks => {
                    // The humerus and forearm reach the floor, the wrist
                    // planted. The elbow folds out and a little back along
                    // the flank, as a pterosaur's does, so the forearm
                    // comes down and forward to the hand: aimed straight
                    // out, it stood the wrists a wingspan apart with the
                    // elbows up like a spider's (exploration 0034).
                    let (arm_a, arm_b) = wing_arm(limb);
                    let (elbow, wrist) = ik2(
                        arm_a,
                        arm_b,
                        v3(reach, down.neg(), Fx::ZERO),
                        v3(fx(-1, 2), Fx::ZERO, sd),
                    );
                    (elbow, wrist.sub(elbow))
                }
                Build::Spindle if !pose.wing_walks => {
                    // A spider's leg: out along its fan -- the fore pair
                    // reaching forward, the hind pair back -- the knee
                    // high above the body, the foot far out on the floor.
                    let yaw = spider_fan(station);
                    let (fan_x, fan_z) = (sin_turns(yaw), cos_turns(yaw).mul(sd));
                    let want = limb.mul(fx(7, 10));
                    let out = want
                        .mul(want)
                        .sub(down.mul(down))
                        .sub(reach.mul(reach))
                        .max(Fx::ZERO)
                        .sqrt();
                    let foot = v3(reach.add(fan_x.mul(out)), down.neg(), fan_z.mul(out));
                    let d = vlen(foot).min(limb);
                    let h = half_limb
                        .mul(half_limb)
                        .sub(d.mul(d).mul(fx(1, 4)))
                        .max(Fx::ZERO)
                        .sqrt();
                    let (_, up) = frame(foot);
                    let knee = foot.scale(fx(1, 2)).add(up.scale(h));
                    (knee, foot.sub(knee))
                }
                _ if splay => {
                    // Out to the side, then down.
                    let out = half_limb
                        .mul(half_limb)
                        .sub(reach.mul(reach).mul(fx(1, 4)))
                        .max(Fx::ZERO)
                        .sqrt();
                    // Stepping out of a neighbour's way: further out, the
                    // knee a little higher (`out_of_the_way`).
                    let (_, widen) = room[i];
                    (
                        v3(
                            reach.mul(fx(1, 2)),
                            widen.mul(fx(1, 2)),
                            out.add(widen).mul(sd),
                        ),
                        v3(
                            reach.mul(fx(1, 2)),
                            down.neg().sub(widen.mul(fx(1, 2))),
                            Fx::ZERO,
                        ),
                    )
                }
                _ => {
                    // Two halves, the joint off the line and behind it on
                    // every pair: an elbow on a fore limb, and on a hind one
                    // the hock a dog's or a bird's leg shows (exploration
                    // 0034). A hind knee forward met the fore elbow under
                    // the belly, and the collision turned it out sideways.
                    let h = half_limb
                        .mul(half_limb)
                        .sub(d.mul(d).mul(fx(1, 4)))
                        .max(Fx::ZERO)
                        .sqrt();
                    let (ux, uy) = (
                        reach.div(d.max(fx(1, 100))),
                        down.neg().div(d.max(fx(1, 100))),
                    );
                    let (nx, ny) = (uy.neg(), ux);
                    let mut bend = if knee_ahead(g, q, &p, i) { h } else { h.neg() };
                    // A hip low over a foot far out -- a paddle, a body on
                    // its belly -- would put the knee under the floor: it
                    // bends up instead (exploration 0034).
                    // Which way it bends is the standing pose's, kept through
                    // the stride: decided frame by frame, a knee flipped
                    // forward mid-step into the leg in front (exploration
                    // 0035). Mid-stride it is only held off the floor.
                    let still = {
                        let (r0, h0) = (pose.reach, hip_y);
                        let d0 = r0
                            .mul(r0)
                            .add(h0.mul(h0))
                            .sqrt()
                            .min(standing)
                            .max(fx(1, 100));
                        let k0 = half_limb
                            .mul(half_limb)
                            .sub(d0.mul(d0).mul(fx(1, 4)))
                            .max(Fx::ZERO)
                            .sqrt();
                        let b0 = if bend > Fx::ZERO { k0 } else { k0.neg() };
                        h0.neg().mul(fx(1, 2)).add(r0.div(d0).mul(b0)) < h0.neg().add(girth)
                    };
                    let mut splay_out = knee_out(g, q, i);
                    if still && !splay_out {
                        if q.bellied {
                            // On its belly the knee goes out to the side, a
                            // lizard's elbow: flipped forward, a hind knee
                            // went through the leg in front (exploration
                            // 0035).
                            splay_out = true;
                        } else {
                            bend = bend.neg();
                        }
                    }
                    // **Out of the next pair's way** (2026-10-19). The joint
                    // bends in the body's own plane, as every other pair's
                    // does, so a long limb bent deep at rest swung its knee
                    // into the next pair and they passed through each other
                    // walking. Where the knee, standing, would reach past
                    // halfway to a neighbouring pair, it turns out from the
                    // body instead -- the more it would cross, the further,
                    // as an elbow held out does (a walking wing's is) --
                    // and keeps that turn through the stride.
                    let (turn, widen) = room[i];
                    // A crowded middle leg sprawls from the hip, its foot a
                    // quarter of its length out, as an insect's does.
                    let widen = if knee_out(g, q, i) {
                        widen.max(limb.mul(fx(1, 4)))
                    } else {
                        widen
                    };
                    let (keep, side_out) = if splay_out {
                        (Fx::ZERO, Fx::ONE)
                    } else {
                        (cos_turns(turn), sin_turns(turn))
                    };
                    let mid = v3(reach.mul(fx(1, 2)), down.neg().mul(fx(1, 2)), Fx::ZERO);
                    let mut knee = v3(
                        mid.x.add(nx.mul(bend).mul(keep)),
                        mid.y.add(ny.mul(bend).mul(keep)),
                        bend.abs().mul(side_out).add(widen).mul(sd),
                    );
                    // Held a thickness and a half off the floor.
                    knee.y = knee.y.max(girth.mul(fx(3, 2)).sub(down));
                    (
                        knee,
                        v3(
                            reach.sub(knee.x),
                            down.neg().sub(knee.y),
                            widen.mul(sd).sub(knee.z),
                        ),
                    )
                }
            };
            // A walking wing's arm is a wing's bone, not a leg: thin.
            let girth = if pose.wing_walks {
                walking_wing_girth(len, girth)
            } else {
                girth
            };
            let knee = r.bone(names[1], hip, upper, side);
            let foot_bone = r.bone(names[2], knee, lower, side);
            // A walking wing's bones are drawn as the wing they are.
            let (n0, n1) = if pose.wing_walks {
                let w = look.names(side_i);
                (w[0], w[1])
            } else {
                (names[0], names[1])
            };
            let up = r.segment(n0, hip, upper, girth);
            let lo = r.segment(n1, knee, lower, girth);
            // The foot sits on the floor: its box rises from the sole.
            let foot_half = match pair.tip {
                // A fin is a blade: broad across, thin through.
                Tip::Fin => v3(
                    girth.mul(fx(3, 1)),
                    girth.mul(fx(1, 4)),
                    girth.mul(fx(5, 2)),
                ),
                // A sucker is a disc, a hook a thin curved claw.
                Tip::Sucker => v3(
                    girth.mul(fx(2, 1)),
                    girth.mul(fx(1, 3)),
                    girth.mul(fx(2, 1)),
                ),
                Tip::Hook => v3(
                    girth.mul(fx(2, 1)),
                    girth.mul(fx(1, 4)),
                    girth.mul(fx(1, 3)),
                ),
                _ => v3(girth.mul(fx(3, 2)), girth.mul(fx(1, 2)), girth),
            };
            r.boxed(
                names[2],
                foot_bone,
                v3(girth.mul(fx(1, 2)), girth.mul(fx(1, 2)), Fx::ZERO),
                foot_half,
            );
            if pose.wing_walks {
                fold_planes(
                    &mut r,
                    look,
                    side_i,
                    knee,
                    foot_bone,
                    lower,
                    // Back from the planted wrist to the flank behind the
                    // shoulder.
                    v3(limb.mul(fx(-9, 20)), Fx::ZERO, Fx::ZERO).sub(upper.add(lower)),
                    limb,
                    len,
                    girth,
                    grown,
                    reach_back,
                    half_h,
                );
            }
            r.leg(up, lo, hip, knee, fore, side);
        }
    }
    r.body.span = span;
    if d.yaw != Fx::ZERO {
        turn(&mut r.body, d.yaw);
    }
    r.body
}

/// Which way a spider's leg runs out from its hip, in turns of yaw off
/// straight out: the fore pair reaching forward, the hind back, the middle
/// two a little either way -- far enough apart that two middle pairs off
/// one short body do not step on each other (exploration 0035).
pub fn spider_fan(station: Station) -> Fx {
    match station {
        Station::Fore => fx(1, 12),
        Station::MidFore => fx(1, 18),
        Station::MidHind => fx(-1, 18),
        Station::Hind => fx(-1, 10),
    }
}

/// How far ahead of its hip's line a spider's foot stands, from its fan:
/// the leg runs out about seven tenths of its length.
pub fn spider_ahead(station: Station, limb: Fx) -> Fx {
    limb.mul(fx(7, 10)).mul(sin_turns(spider_fan(station)))
}

/// The whole body turned about the point it stands on by `yaw` turns,
/// toward `+z`: every bone's offset and every part's axis, so a turned
/// body is the same body facing elsewhere.
fn turn(body: &mut Body, yaw: Fx) {
    let (c, s) = (cos_turns(yaw), sin_turns(yaw));
    let spin = |v: V3| v3(v.x.mul(c).sub(v.z.mul(s)), v.y, v.x.mul(s).add(v.z.mul(c)));
    for b in body.bones[..body.bone_count].iter_mut() {
        b.rest = spin(b.rest);
    }
    for a in body.axes[..body.part_count].iter_mut() {
        *a = spin(*a);
    }
}

/// A striking arm's two bones at `a` (`-1` cocked, nought folded, one
/// thrust), each from three keys -- cocked, folded, thrust -- as
/// fractions of half the limb, eased between.
fn arm_pose(a: Fx, upper: [Key; 3], lower: [Key; 3]) -> ((Fx, Fx), (Fx, Fx)) {
    let at = |keys: [Key; 3]| {
        let k = |((a, b), (c, d)): Key| (fx(a, b), fx(c, d));
        let (from, to, t) = if a < Fx::ZERO {
            (k(keys[1]), k(keys[0]), a.neg().min(Fx::ONE))
        } else {
            (k(keys[1]), k(keys[2]), a.min(Fx::ONE))
        };
        (
            from.0.add(to.0.sub(from.0).mul(t)),
            from.1.add(to.1.sub(from.1).mul(t)),
        )
    };
    (at(upper), at(lower))
}

type Key = ((i32, i32), (i32, i32));

/// A wing's arm: the humerus and forearm, as shares of the wing. The hand
/// Whether a standing pair's joint bends forward rather than back: when a
/// pair behind it stands closer than two fifths of its leg -- an insect's
/// legs off one short thorax -- or than twice how far its bent knee stands
/// off the leg's line -- a long pair crouched deep -- the front one leads
/// with its knee, away from the legs behind, as an insect's do
/// (exploration 0034).
fn knee_ahead(g: &Genome, q: &super::posture::Posture, p: &Proportions, i: usize) -> bool {
    let at = q.stations[i].attach;
    // How far its knee stands off the line from hip to foot, bent as it
    // stands: a long pair crouched deep reaches back a long way.
    let ext = q.stations[i].extension.min(Fx::ONE);
    let off = p.limb[i]
        .mul(fx(1, 2))
        .mul(Fx::ONE.sub(ext.mul(ext)).max(Fx::ZERO).sqrt());
    // Apart along the floor, not along the body: an upright body stacks
    // its pairs one over the other (exploration 0035).
    let flat = cos_turns(q.pitch);
    (i + 1..super::STATIONS).any(|j| {
        q.stations[j].grounded
            && g.limbs[j].is_some()
            && at.sub(q.stations[j].attach).mul(flat)
                < p.limb[i].mul(fx(2, 5)).max(off.mul(Fx::from_int(2)))
    })
}

/// **A middle knee with no room either way turns out** (exploration
/// 0035): where the pairs in front and behind both stand nearer along the
/// floor than the knee bends out from its leg's line -- three pairs off a
/// short upright body -- the knee bent forward met the fore leg and bent
/// back met the hind. It goes out to the side instead, as an insect's
/// middle legs sprawl.
pub fn knee_out(g: &Genome, q: &super::posture::Posture, i: usize) -> bool {
    let pose = q.stations[i];
    let Some(pair) = g.limbs[i] else {
        return false;
    };
    if !pose.grounded || pose.wing_walks || super::posture::splayed(g.stance, pair.build) {
        return false;
    }
    let p = proportions(g);
    let ext = pose.extension.min(Fx::ONE);
    let off = p.limb[i]
        .mul(fx(1, 2))
        .mul(Fx::ONE.sub(ext.mul(ext)).max(Fx::ZERO).sqrt());
    let flat = cos_turns(q.pitch);
    let near = |j: usize| q.stations[j].grounded && g.limbs[j].is_some();
    let tight = |j: usize| {
        q.stations[i]
            .attach
            .sub(q.stations[j].attach)
            .abs()
            .mul(flat)
            < off.add(p.girth[i]).add(p.girth[j]).mul(fx(3, 2))
    };
    let ahead = (0..i).rev().find(|&j| near(j));
    let behind = (i + 1..super::STATIONS).find(|&j| near(j));
    matches!((ahead, behind), (Some(a), Some(b)) if tight(a) && tight(b))
}

/// **Out of each other's way** (2026-10-19): for each pair, how far (turns,
/// nought to a fifth) its knee turns out from the body's plane, and how
/// far (metres) its foot steps out to the side.
///
/// Every pair bends in the body's own plane, so where two neighbouring
/// pairs reach toward each other -- a long limb bent deep, or a stride
/// that swings a fore foot back as the hind one comes forward -- they
/// passed through each other. Each pair's reach along the body is worked
/// out from how it stands, plus the furthest a stride swings a foot
/// (`locomotion::MAX_REACH`), so it holds through the walk; where two
/// pairs' reaches overlap, one of them -- the longer limb, or the hinder
/// on a tie -- holds its knee out from the body and steps outside the
/// other, as an elbow held out does (a walking wing's is), the more the
/// further they would cross. Wings and limbs that do not stand are only
/// in the way, never moved.
fn out_of_the_way(
    g: &Genome,
    q: &super::posture::Posture,
    p: &Proportions,
    pitch: Fx,
    hang: Fx,
) -> [(Fx, Fx); super::STATIONS] {
    #[derive(Clone, Copy)]
    struct Reach {
        /// Where its hip is front to back, on the floor's line: a body
        /// pitched up stacks its pairs closer than they sit along it.
        attach: Fx,
        ahead: Fx,
        behind: Fx,
        girth: Fx,
        limb: Fx,
        moves: bool,
    }
    let mut out = [(Fx::ZERO, Fx::ZERO); super::STATIONS];
    let reaches: [Option<Reach>; super::STATIONS] = core::array::from_fn(|i| {
        let station = Station::ALL[i];
        let pair = g.pair(station)?;
        let pose = q.stations[i];
        let (limb, girth) = (p.limb[i], p.girth[i]);
        let half_limb = limb.mul(fx(1, 2));
        // A spider's leg runs out sideways from the hip at once, far
        // outside the body's line: not among the legs under it either --
        // counted there, it turned the legs behind it out (exploration
        // 0035).
        if !pose.grounded || pose.wing_walks || pair.build == Build::Spindle || knee_out(g, q, i) {
            // A wing folded at the top of the flank, an arm held at the
            // chest: above the legs, not among them (exploration 0034). As
            // obstacles they turned every leg under them out sideways. A
            // wing walked on is planted clear ahead of the hind feet by the
            // posture (`Solver::feet`).
            return None;
        }
        if pair.role == Role::Wing {
            // In the way, as it stands.
            let ahead = girth;
            return Some(Reach {
                attach: pose.attach.mul(cos_turns(pitch)),
                ahead,
                behind: girth.neg(),
                girth,
                limb,
                moves: false,
            });
        }
        let hip_y = q.root.add(pose.attach.mul(sin_turns(pitch))).sub(hang);
        let standing = super::posture::standing_length(g.stance, pair.build, false, limb);
        let reach = pose.reach;
        let knee = if super::posture::splayed(g.stance, pair.build) {
            reach.mul(fx(1, 2))
        } else {
            let d = hip_y
                .mul(hip_y)
                .add(reach.mul(reach))
                .sqrt()
                .min(standing)
                .max(fx(1, 100));
            let h = half_limb
                .mul(half_limb)
                .sub(d.mul(d).mul(fx(1, 4)))
                .max(Fx::ZERO)
                .sqrt();
            let mut bend = if knee_ahead(g, q, p, i) { h } else { h.neg() };
            // Flipped where the build flips it, a knee that would be under
            // the floor bent up the other way (exploration 0035): reckoned
            // unflipped, the knee it clashed with was never seen.
            let ny = reach.div(d);
            if hip_y.neg().mul(fx(1, 2)).add(ny.mul(bend)) < hip_y.neg().add(girth) && !q.bellied {
                bend = bend.neg();
            }
            reach.mul(fx(1, 2)).add(hip_y.div(d).mul(bend))
        };
        // As far as a stride swings the foot: a leg's reach at most, and
        // never past half the clear ground to the next pair's feet, the
        // same limit the gait keeps (`locomotion::at`).
        let foot_x = |k: usize| {
            q.stations[k]
                .attach
                .mul(cos_turns(pitch))
                .add(q.stations[k].reach)
        };
        let mut stride = standing.mul(super::locomotion::MAX_REACH);
        for k in 0..super::STATIONS {
            if k == i || !q.stations[k].grounded {
                continue;
            }
            let clear = foot_x(i)
                .sub(foot_x(k))
                .abs()
                .sub(p.limb[i].add(p.limb[k]).mul(fx(3, 20)))
                .max(Fx::ZERO);
            stride = stride.min(clear.mul(fx(9, 20)));
        }
        Some(Reach {
            attach: pose.attach.mul(cos_turns(pitch)),
            ahead: knee.max(reach.add(stride)),
            behind: knee.min(reach.sub(stride)),
            girth,
            limb,
            moves: true,
        })
    });
    // Twice through, so a step out to clear one pair is cleared in turn
    // by the next: each steps outside the other's line, not its old one.
    for _ in 0..2 {
        for i in 0..super::STATIONS {
            for j in 0..super::STATIONS {
                let (Some(a), Some(b)) = (reaches[i], reaches[j]) else {
                    continue;
                };
                // `a` the one in front.
                if i == j || a.attach <= b.attach {
                    continue;
                }
                let overlap = b
                    .attach
                    .add(b.ahead)
                    .sub(a.attach.add(a.behind))
                    .add(a.girth)
                    .add(b.girth);
                if overlap <= Fx::ZERO {
                    continue;
                }
                let (k, other) = match (a.moves, b.moves) {
                    (false, false) => continue,
                    (true, false) => (i, j),
                    (false, true) => (j, i),
                    _ if a.limb > b.limb => (i, j),
                    _ => (j, i),
                };
                // Clear of the other's thickness as soon as they overlap by
                // as much: a little crossing is as solid a hit as a lot.
                let share = overlap
                    .div(a.girth.add(b.girth).max(fx(1, 100)))
                    .min(Fx::ONE);
                let widen = out[other]
                    .1
                    .add(share.mul(a.girth.add(b.girth)).mul(fx(6, 5)));
                out[k] = (out[k].0.max(share.mul(fx(1, 5))), out[k].1.max(widen));
            }
        }
    }
    out
}

/// and its primaries are the other half: a wing's span is mostly hand.
pub fn wing_arm(limb: Fx) -> (Fx, Fx) {
    (limb.mul(fx(1, 5)), limb.mul(fx(3, 10)))
}

/// Two bones of lengths `a` and `b` reaching from the origin toward `t`:
/// the joint between them, bent toward `toward`, and where the end lands
/// (at `t`, or as near as the bones reach).
fn ik2(a: Fx, b: Fx, t: V3, toward: V3) -> (V3, V3) {
    // Nearer than the bones can fold to: the end goes out level, keeping
    // its height, rather than along the line -- a wrist on the floor stays
    // on the floor.
    let nearest = a.sub(b).abs().add(fx(1, 50));
    let t = if vlen(t) < nearest {
        let flat = v3(t.x, Fx::ZERO, t.z);
        let dir = if vlen(flat) < fx(1, 1000) {
            v3(Fx::ONE, Fx::ZERO, Fx::ZERO)
        } else {
            unit(flat)
        };
        let out = nearest.mul(nearest).sub(t.y.mul(t.y)).max(Fx::ZERO).sqrt();
        v3(dir.x.mul(out), t.y, dir.z.mul(out))
    } else {
        t
    };
    let u = unit(t);
    let d = vlen(t)
        .min(a.add(b).mul(fx(99, 100)))
        .max(a.sub(b).abs().add(fx(1, 100)));
    let x = a
        .mul(a)
        .sub(b.mul(b))
        .add(d.mul(d))
        .div(d.mul(Fx::from_int(2)));
    let h = a.mul(a).sub(x.mul(x)).max(Fx::ZERO).sqrt();
    let n = unit(toward.sub(u.scale(dot(u, toward))));
    (u.scale(x).add(n.scale(h)), u.scale(d))
}

/// A folded wing's planes: the hand folded from the wrist back to the
/// flank with its primaries along it, and the forearm's secondaries
/// below the forearm -- as large as the wing has grown, so a folded full
/// wing reads as a wing and a stub as a stub. The same whether the wrist
/// is held up or walked on; `wrist_at` is where the wrist is, from the
/// shoulder.
#[allow(clippy::too_many_arguments)]
fn fold_planes(
    r: &mut Rig,
    look: WingLook,
    side_i: usize,
    elbow: usize,
    wrist: usize,
    forearm: V3,
    back: V3,
    limb: Fx,
    len: Fx,
    girth: Fx,
    grown: Fx,
    reach_back: Fx,
    depth: Fx,
) {
    // The primaries tuck to about the tail's tip and no further: the
    // rest of the hand lies folded under them.
    let hand = limb.mul(fx(1, 2)).min(reach_back.max(limb.mul(fx(1, 5))));
    // Back along the flank the way it is given.
    let fold = unit(back).scale(hand);
    let chords = look.chords();
    let thick = match look {
        WingLook::Furred => len.mul(fx(1, 40)).max(girth.mul(fx(1, 2))),
        _ => len.mul(fx(1, 100)).max(girth.mul(fx(1, 4))),
    };
    let names = look.names(side_i);
    // Folded, the feathers stack: a folded wing shows a band about an
    // eighth of its open chord deep, along the bone and above it -- hung
    // below, a wing walked on dragged its fold along the floor
    // (exploration 0034).
    // No deeper than the flank it lies against.
    let c_hand = len
        .mul(fx(chords[1].0, chords[1].1))
        .mul(grown)
        .mul(fx(1, 8))
        .min(depth.mul(fx(2, 5)));
    r.along(
        names[2],
        wrist,
        fold.scale(fx(1, 2)).add(v3(Fx::ZERO, c_hand, Fx::ZERO)),
        fold,
        v3(hand.mul(fx(1, 2)).add(thick), c_hand, thick),
    );
    let c_arm = len
        .mul(fx(chords[0].0, chords[0].1))
        .mul(grown)
        .mul(fx(1, 8))
        .min(depth.mul(fx(2, 5)));
    r.along(
        names[1],
        elbow,
        forearm.scale(fx(1, 2)).add(v3(Fx::ZERO, c_arm, Fx::ZERO)),
        forearm,
        v3(vlen(forearm).mul(fx(1, 2)).add(thick), c_arm, thick),
    );
}

/// How thick a wing's bone is when it walks on it: a sixtieth of the body,
/// or a third of what the leg would be, whichever is more.
pub fn walking_wing_girth(len: Fx, girth: Fx) -> Fx {
    len.mul(fx(1, 60)).max(girth.mul(fx(1, 3)))
}

// ---------------------------------------------------------------------------
// Moves
// ---------------------------------------------------------------------------

/// A kind of move a body plan can produce. Each is the shape of one or more
/// of the cast's moves (`archetypes` says which).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum MoveKind {
    // the jaw
    Bite,
    Peck,
    Swallow,
    Tongue,
    Plough,
    // the crown
    Gore,
    Charge,
    // the tail
    TailSweep,
    TailSpear,
    Sting,
    TailTrip,
    // the limbs
    Stomp,
    Rake,
    Scythe,
    Lunge,
    Guard,
    Parry,
    LegStab,
    BackKick,
    Pounce,
    Leap,
    // the wings
    Stoop,
    TalonPass,
    Downwash,
    Buffet,
    FeatherVolley,
    WingFlare,
    // the body
    RearSlam,
    BellyFlop,
    SacSlam,
    RiseBite,
    BreachDive,
    Lash,
    Spit,
    Shake,
    Inflate,
    Ambush,
    Shoulder,
    /// A run at you along a line: what any body that walks has when
    /// nothing else in its kit reaches past a few strides (bestiary §1.3).
    Rush,
    /// Down into the ground: the way under, for a body that burrows.
    Burrow,
    /// Up out of it, under where it was aimed: the floor churns there
    /// through the whole windup, and that is the tell.
    Erupt,
    /// **Down from the roof onto you** (generator A4): a clinger hanging
    /// from the ceiling lets go. Only played from a roof.
    Drop,
    /// **Curled into a ball** (generator A6): armoured outside, nothing
    /// reaching out of it. A guard that is a shape.
    Curl,
    /// **A kind of magic, as an animal does it** (generator C3): which one
    /// is [`super::organ::Magic`], in the genome.
    Conjure,
    // the back and hide
    SpikeSpray,
    QuillFling,
    WebShot,
    Screech,
    Spew,
    Wallow,
    Shrug,
    Shed,
}

/// Quick, heavy, or neither: which end of the tempo slider likes it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    Quick,
    Heavy,
    Even,
}

impl MoveKind {
    /// Startup frames, damage and pace for a middling body (size and mass
    /// a half, tempo a half). The built numbers scale from these.
    const fn base(self) -> (i32, i32, Pace) {
        use MoveKind::*;
        match self {
            Bite => (18, 90, Pace::Quick),
            Peck => (14, 70, Pace::Quick),
            Swallow => (40, 60, Pace::Heavy),
            Tongue => (24, 50, Pace::Even),
            Plough => (50, 160, Pace::Heavy),
            Gore => (22, 120, Pace::Even),
            Charge => (36, 180, Pace::Heavy),
            TailSweep => (30, 130, Pace::Even),
            TailSpear => (20, 110, Pace::Quick),
            Sting => (16, 80, Pace::Quick),
            TailTrip => (14, 50, Pace::Quick),
            Stomp => (28, 150, Pace::Heavy),
            Rake => (12, 70, Pace::Quick),
            Scythe => (16, 120, Pace::Quick),
            Lunge => (22, 110, Pace::Even),
            Guard => (6, 0, Pace::Even),
            Parry => (4, 90, Pace::Quick),
            LegStab => (20, 100, Pace::Even),
            BackKick => (18, 140, Pace::Even),
            Pounce => (24, 100, Pace::Quick),
            Leap => (16, 0, Pace::Quick),
            Stoop => (40, 170, Pace::Heavy),
            TalonPass => (20, 90, Pace::Quick),
            Downwash => (30, 0, Pace::Even),
            Buffet => (26, 80, Pace::Even),
            FeatherVolley => (30, 60, Pace::Even),
            WingFlare => (10, 30, Pace::Quick),
            RearSlam => (45, 220, Pace::Heavy),
            BellyFlop => (50, 240, Pace::Heavy),
            SacSlam => (44, 200, Pace::Heavy),
            RiseBite => (36, 170, Pace::Heavy),
            BreachDive => (48, 200, Pace::Heavy),
            Lash => (26, 110, Pace::Even),
            Spit => (24, 60, Pace::Even),
            Shake => (20, 0, Pace::Even),
            Inflate => (30, 40, Pace::Heavy),
            Ambush => (28, 150, Pace::Even),
            Shoulder => (18, 60, Pace::Even),
            Rush => (32, 110, Pace::Heavy),
            Burrow => (36, 0, Pace::Heavy),
            Drop => (30, 140, Pace::Heavy),
            Curl => (12, 0, Pace::Quick),
            Conjure => (30, 100, Pace::Even),
            Erupt => (44, 170, Pace::Heavy),
            SpikeSpray => (34, 60, Pace::Even),
            QuillFling => (20, 50, Pace::Quick),
            WebShot => (32, 20, Pace::Even),
            Screech => (24, 0, Pace::Even),
            Spew => (34, 60, Pace::Heavy),
            Wallow => (60, 0, Pace::Heavy),
            Shrug => (40, 120, Pace::Heavy),
            Shed => (50, 140, Pace::Heavy),
        }
    }

    pub const fn name(self) -> &'static str {
        use MoveKind::*;
        match self {
            Bite => "bite",
            Peck => "peck",
            Swallow => "swallow",
            Tongue => "tongue",
            Plough => "plough",
            Gore => "gore",
            Charge => "charge",
            TailSweep => "tail sweep",
            TailSpear => "tail spear",
            Sting => "sting",
            TailTrip => "tail trip",
            Stomp => "stomp",
            Rake => "rake",
            Scythe => "scythe",
            Lunge => "lunge",
            Guard => "guard",
            Parry => "parry",
            LegStab => "leg stab",
            BackKick => "back kick",
            Pounce => "pounce",
            Leap => "leap",
            Stoop => "stoop",
            TalonPass => "talon pass",
            Downwash => "downwash",
            Buffet => "buffet",
            FeatherVolley => "feather volley",
            WingFlare => "wing flare",
            RearSlam => "rear and slam",
            BellyFlop => "belly flop",
            SacSlam => "sac slam",
            RiseBite => "rise-bite",
            BreachDive => "breach-dive",
            Lash => "lash",
            Spit => "spit",
            Shake => "shake",
            Inflate => "inflate",
            Ambush => "ambush",
            Shoulder => "shoulder",
            Rush => "rush",
            Burrow => "burrow",
            Erupt => "erupt",
            SpikeSpray => "spike spray",
            QuillFling => "quill fling",
            WebShot => "web shot",
            Screech => "screech",
            Spew => "spew",
            Wallow => "wallow",
            Shrug => "shrug",
            Shed => "shed",
            Drop => "drop",
            Curl => "curl",
            Conjure => "conjure",
        }
    }
}

/// One move, with its numbers worked out for this body.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MoveSpec {
    pub kind: MoveKind,
    pub startup: i32,
    pub active: i32,
    pub recovery: i32,
    pub damage: i32,
    /// How far it reaches from the body, metres.
    pub reach: Fx,
    /// The brain's appetite for it, nought to one.
    pub weight: Fx,
}

/// The most moves a plan produces.
pub const MAX_MOVES: usize = 20;

#[derive(Clone, Copy, Debug)]
pub struct MoveSet {
    pub items: [Option<MoveSpec>; MAX_MOVES],
    pub count: usize,
    /// **The guard**: a move the plan gave rose past [`MAX_MOVES`] and was
    /// dropped. Asserted false by `tests/breed.rs`.
    pub overflow: bool,
}

impl MoveSet {
    pub fn iter(&self) -> impl Iterator<Item = &MoveSpec> {
        self.items[..self.count].iter().flatten()
    }

    pub fn has(&self, kind: MoveKind) -> bool {
        self.iter().any(|m| m.kind == kind)
    }

    pub fn get(&self, kind: MoveKind) -> Option<&MoveSpec> {
        self.iter().find(|m| m.kind == kind)
    }

    /// Add a move, if it is not there and there is room.
    pub fn push(&mut self, spec: MoveSpec) {
        if self.has(spec.kind) {
            return;
        }
        if self.count < MAX_MOVES {
            self.items[self.count] = Some(spec);
            self.count += 1;
        } else {
            self.overflow = true;
        }
    }
}

struct Deriver<'a> {
    g: &'a Genome,
    caps: Caps,
    set: MoveSet,
}

impl Deriver<'_> {
    fn add(&mut self, kind: MoveKind, reach: Fx) {
        if self.set.has(kind) {
            return;
        }
        if self.set.count >= MAX_MOVES {
            self.set.overflow = true;
            return;
        }
        self.set.items[self.set.count] = Some(spec_for(self.g, kind, reach));
        self.set.count += 1;
    }
}

/// One move's numbers for this body: slower and harder the bigger and
/// heavier it is, quicker for a quick tempo, never faster than a reaction
/// unless where you stand answers it, and always with a window to punish.
pub fn spec_for(g: &Genome, kind: MoveKind, reach: Fx) -> MoveSpec {
    let s = &g.sliders;
    let (startup, damage, pace) = kind.base();
    // Bigger and heavier is slower; a quick tempo trims it.
    let slow = Fx::ONE
        .add(s.mass.sub(fx(1, 2)).mul(fx(3, 5)))
        .add(s.size.sub(fx(1, 2)).mul(fx(1, 2)))
        .mul(fx(13, 10).sub(s.tempo.mul(fx(3, 5))));
    let mut startup = Fx::from_int(startup).mul(slow).to_int().max(1);
    // A move answered by reacting to it is never faster than a
    // reaction (bestiary §1.4); only one answered by where you stand
    // may be, and a small quick body's bite is slowed to it.
    // An answer that takes time to do -- a jump has to rise clear --
    // needs that much more tell.
    let answer = super::strike::answer_for(g, kind);
    // What a kind of magic does to a body: the shadow's blink and the dark's
    // eye hit nothing, the air is a rap.
    let damage = if kind == MoveKind::Conjure {
        match g.organ.magic {
            super::Magic::Shadow | super::Magic::Dark | super::Magic::None => 0,
            super::Magic::Air => damage / 3,
            _ => damage,
        }
    } else {
        damage
    };
    if damage > 0 && !answer.positional() {
        startup = startup.max(HUMAN_REACTION_FRAMES as i32 + super::strike::lead(answer));
    }
    // A ball stays a ball: the curl holds for six windups before it opens.
    let active = if kind == MoveKind::Curl {
        startup * 6
    } else {
        (startup / 3).max(2)
    };
    // Every move holds still long enough after it to be punished
    // (§1.9): a third of its recovery, never under eight frames.
    let recovery = Fx::from_int(startup).mul(fx(3, 2)).to_int().max(24);
    // Bigger and heavier hits harder.
    let hard = fx(1, 4)
        .add(s.size.mul(s.size).mul(Fx::from_int(2)))
        .mul(fx(3, 5).add(s.mass.mul(fx(4, 5))));
    let damage = Fx::from_int(damage).mul(hard).to_int();
    let mut weight = fx(1, 2).add(s.aggression.mul(fx(1, 2)));
    weight = match pace {
        Pace::Quick => weight.mul(fx(1, 2).add(s.tempo)),
        Pace::Heavy => weight.mul(fx(3, 2).sub(s.tempo)),
        Pace::Even => weight,
    };
    if matches!(kind, MoveKind::Guard | MoveKind::Parry) {
        weight = s.guard;
    }
    // The one that teaches the dodge says so for a second, and it is felt.
    let (startup, damage) = if kind == MoveKind::Conjure && super::homes::teaches(g) {
        (
            crate::tuning::teach_warning(),
            crate::tuning::teach_damage(),
        )
    } else {
        (startup, damage)
    };
    let spec = MoveSpec {
        kind,
        startup,
        active,
        recovery,
        damage,
        reach,
        weight: super::unit(weight),
    };
    if matches!(kind, MoveKind::Stomp | MoveKind::RearSlam) && super::homes::is_first_quarry(g) {
        // The start of the drop is still a warning. The hoof leaves
        // its high hold slowly, then travels most of the way in the
        // second half. Keep the landing and recovery on their old ticks.
        let live = active / 2;
        return MoveSpec {
            startup: startup + active - live,
            active: live,
            recovery: Fx::from_int(spec.recovery)
                .mul(crate::tuning::first_recovery_scale())
                .to_int(),
            damage: if kind == MoveKind::Stomp {
                crate::tuning::first_stomp_damage()
            } else {
                crate::tuning::first_rear_slam_damage()
            },
            ..spec
        };
    }
    if kind == MoveKind::Charge && super::homes::is_first_quarry(g) {
        // **The hunt's charge**: a long warning, a run at a speed over a length,
        // and a window to punish after it (the brain's rest comes after that).
        let startup = crate::tuning::first_charge_warning();
        let frames = crate::tuning::first_charge_length()
            .mul(Fx::from_int(60))
            .div(crate::tuning::first_charge_speed())
            .to_int()
            .max(2);
        return MoveSpec {
            startup,
            active: frames,
            recovery: Fx::from_int(Fx::from_int(startup).mul(fx(3, 2)).to_int().max(24))
                .mul(crate::tuning::first_recovery_scale())
                .to_int(),
            damage: crate::tuning::first_charge_damage(),
            ..spec
        };
    }
    if super::homes::is_first_quarry(g)
        && !matches!(kind, MoveKind::Shake | MoveKind::Bite | MoveKind::BackKick)
    {
        return MoveSpec {
            recovery: Fx::from_int(spec.recovery)
                .mul(crate::tuning::first_recovery_scale())
                .to_int(),
            damage: if kind == MoveKind::TailSweep {
                crate::tuning::first_tail_damage()
            } else {
                spec.damage
            },
            ..spec
        };
    }
    spec
}

/// **What a genome costs against the caps** (the guard): the bones, parts,
/// legs and moves it builds to, and whether any was dropped. Nothing is
/// allocated. `tests/breed.rs` asserts [`Budget::overflow`] false for every
/// archetype and every gene's extremes, so a generator can never bake a
/// creature that silently lost a leg.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Budget {
    pub bones: usize,
    pub parts: usize,
    pub legs: usize,
    pub moves: usize,
    pub overflow: bool,
}

/// The body at rest and the full kit, counted against the caps.
pub fn budget(g: &Genome) -> Budget {
    budget_in(g, &super::posture::posture(g))
}

/// [`budget`] for a posture already solved: the generator measures a
/// candidate's budget and its reads from one posture, not two.
pub fn budget_in(g: &Genome, q: &super::posture::Posture) -> Budget {
    let q = *q;
    let body = body_in(g, &q);
    let (_, moves, kit_over) = super::strike::kit_checked(g, &q);
    Budget {
        bones: body.bone_count,
        parts: body.part_count,
        legs: body.leg_count,
        moves,
        overflow: body.overflow || kit_over,
    }
}

/// **Does it all fit?** [`budget`]'s answer without working out a motion for
/// each move, which is nearly all of what that costs: `moves` here is what it is
/// given, before one it could not make is taken away.
pub fn fits(g: &Genome) -> Budget {
    let q = super::posture::posture(g);
    let body = body_in(g, &q);
    let set = super::strike::given(g, &q, &body);
    Budget {
        bones: body.bone_count,
        parts: body.part_count,
        legs: body.leg_count,
        moves: set.iter().count(),
        overflow: body.overflow || set.overflow,
    }
}

/// The move set a plan produces.
pub fn moves(g: &Genome) -> MoveSet {
    let a = assess(g);
    let len = length_m(g.sliders.size);
    let mut d = Deriver {
        g,
        caps: a.caps,
        set: MoveSet {
            items: [None; MAX_MOVES],
            count: 0,
            overflow: false,
        },
    };
    let s = &g.sliders;
    let head_reach = len.mul(fx(1, 4));

    // The organs (generator Pass C): a spit, and a kind of magic.
    if g.organ.spit {
        d.add(MoveKind::Spit, organs::spit_reach(len));
    }
    if g.organ.magic != super::Magic::None {
        d.add(MoveKind::Conjure, organs::conjure_reach(g.organ.magic, len));
    }

    // The jaw.
    match g.minors.jaw {
        Jaw::Grinder => {
            if s.size >= fx(4, 5) {
                d.add(MoveKind::Plough, head_reach);
            }
        }
        Jaw::Teeth | Jaw::Fangs | Jaw::Mandibles => d.add(MoveKind::Bite, head_reach),
        Jaw::Beak => d.add(MoveKind::Peck, head_reach),
        Jaw::Maw => {
            d.add(MoveKind::Bite, head_reach);
            if d.caps.swallows {
                d.add(MoveKind::Swallow, head_reach);
            }
            if g.stance == Stance::Lowslung {
                d.add(MoveKind::Tongue, len);
            }
        }
    }

    // The crown and the charge.
    if g.minors.crown == Crown::Horns {
        d.add(MoveKind::Gore, head_reach);
    }
    if super::homes::is_first_quarry(g) {
        // The first hunt's quarry carries the hunt's one charge, a run as long
        // as its knob says (not three of its lengths).
        d.add(MoveKind::Charge, crate::tuning::first_charge_length());
    } else if d.caps.charges && (g.minors.crown == Crown::Horns || s.mass >= fx(3, 5)) {
        d.add(MoveKind::Charge, len.mul(Fx::from_int(3)));
    }

    // The tail.
    if g.segments.tail != Tail::None && g.stance != Stance::Limbless {
        let tail_reach = len.mul(fx(2, 5));
        match g.minors.tail_tip {
            TailTip::Club => d.add(MoveKind::TailSweep, tail_reach),
            TailTip::Blade => d.add(MoveKind::TailSpear, tail_reach),
            TailTip::Sting => d.add(MoveKind::Sting, tail_reach),
            TailTip::Plain => {
                if g.stance == Stance::Level && s.size < fx(3, 5) {
                    d.add(MoveKind::TailTrip, tail_reach);
                }
            }
        }
    }

    // The limbs.
    for (station, p) in g.pairs() {
        let reach = p.length.mul(len);
        let fore = matches!(station, Station::Fore | Station::MidFore);
        match (p.role, p.build) {
            (Role::Wing, _) => {
                if d.caps.flies {
                    d.add(MoveKind::Stoop, len.mul(Fx::from_int(4)));
                    d.add(MoveKind::Downwash, reach);
                    d.add(MoveKind::Buffet, reach);
                    if g.minors.hide == Hide::Feathers {
                        d.add(MoveKind::FeatherVolley, len.mul(Fx::from_int(3)));
                    }
                    if g.pairs()
                        .any(|(_, q)| q.role.grounded() && q.tip == Tip::Talon)
                    {
                        d.add(MoveKind::TalonPass, len);
                    }
                } else {
                    d.add(MoveKind::WingFlare, reach);
                }
            }
            (Role::Walk, _) => {}
            (_, Build::Column) => {
                if fore {
                    d.add(MoveKind::Stomp, reach);
                } else if g.grounded_pairs() >= 2 {
                    // A kick back is made standing on the other legs: a
                    // body with none to stand on does not (exploration
                    // 0034).
                    d.add(MoveKind::BackKick, reach);
                }
            }
            (_, Build::Sprung) => d.add(MoveKind::Rake, reach),
            (_, Build::Raptorial) => {
                d.add(MoveKind::Scythe, reach);
                d.add(MoveKind::Lunge, reach.mul(Fx::from_int(3)));
                d.add(MoveKind::Parry, reach);
            }
            (_, Build::Spindle) => d.add(MoveKind::LegStab, reach),
            (_, Build::Stub) => {}
            (_, Build::Wing) => d.add(MoveKind::WingFlare, reach),
            // A digger's claws rake as they dig.
            (_, Build::Spade) => d.add(MoveKind::Rake, reach),
        }
    }
    if d.caps.pounces {
        d.add(MoveKind::Pounce, len.mul(Fx::from_int(3)));
        d.add(MoveKind::Leap, len.mul(Fx::from_int(2)));
    }
    if g.minors.jaw == Jaw::Fangs && d.caps.pounces {
        d.add(MoveKind::Ambush, len.mul(Fx::from_int(2)));
    }
    if g.minors.hide == Hide::Chitin && g.stance == Stance::Upright && !g.has_wings() {
        d.add(MoveKind::WingFlare, len.mul(fx(1, 2)));
    }

    // The body.
    if g.stance == Stance::Level && s.size >= fx(1, 2) && s.mass >= fx(3, 5) {
        d.add(MoveKind::RearSlam, len.mul(fx(1, 2)));
    }
    if g.stance == Stance::Lowslung && s.size >= fx(1, 2) {
        if g.segments.abdomen && g.minors.back == Back::Sacs {
            d.add(MoveKind::SacSlam, len.mul(fx(1, 2)));
        } else {
            d.add(MoveKind::BellyFlop, len.mul(fx(1, 2)));
        }
    }
    if g.stance == Stance::Limbless {
        d.add(MoveKind::RiseBite, len.mul(fx(1, 2)));
        // A dive into the ground is for a body that goes under it.
        if d.caps.burrows {
            d.add(MoveKind::BreachDive, len.mul(Fx::from_int(2)));
        }
        d.add(MoveKind::Spit, len);
        if g.segments.tail != Tail::None {
            d.add(MoveKind::Lash, len.mul(fx(1, 2)));
        }
    }
    if d.caps.burrows {
        d.add(MoveKind::Burrow, Fx::ZERO);
        d.add(MoveKind::Erupt, len.mul(fx(3, 2)).max(Fx::from_int(4)));
    }
    if d.caps.clings {
        d.add(MoveKind::Drop, len.mul(fx(3, 2)));
    }
    if d.caps.rolls {
        d.add(MoveKind::Curl, Fx::ZERO);
    }
    if d.caps.mountable {
        d.add(MoveKind::Shake, Fx::ZERO);
    }
    // Anything with a body can put its shoulder into you -- if its
    // shoulder is where you are: a giant's passes over your head.
    if g.stance != Stance::Limbless && s.size < fx(1, 2) {
        d.add(MoveKind::Shoulder, len.mul(fx(1, 4)));
    }

    // The back and the hide.
    match g.minors.back {
        Back::Ridge => {
            let sprung = g.pairs().any(|(_, p)| p.build == Build::Sprung);
            if sprung {
                d.add(MoveKind::QuillFling, len.mul(Fx::from_int(3)));
            } else if g.segments.tail != Tail::None {
                d.add(MoveKind::SpikeSpray, len.mul(Fx::from_int(2)));
            }
        }
        Back::Sacs => {
            if g.segments.abdomen {
                d.add(MoveKind::WebShot, len.mul(Fx::from_int(3)));
                d.add(MoveKind::Screech, len.mul(Fx::from_int(2)));
            } else {
                d.add(MoveKind::Inflate, len.mul(fx(1, 2)));
            }
        }
        Back::Burden => d.add(MoveKind::Shrug, len.mul(fx(1, 2))),
        Back::Plain | Back::Sail => {}
    }
    if g.minors.hide == Hide::Shell {
        d.add(MoveKind::Shed, len.mul(fx(1, 2)));
    }
    if g.minors.hide == Hide::Slick {
        d.add(MoveKind::Spew, len.mul(Fx::from_int(2)));
        d.add(MoveKind::Wallow, Fx::ZERO);
    }
    if g.minors.jaw == Jaw::Beak && d.caps.flies {
        d.add(MoveKind::Screech, len.mul(Fx::from_int(2)));
    }
    if s.guard >= fx(2, 5) {
        d.add(MoveKind::Guard, Fx::ZERO);
    }
    d.set
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame remembered is the frame worked out, asked again, and asked
    /// after thousands of others have been through the same places.
    #[test]
    fn a_frame_remembered_is_the_frame_worked_out() {
        let axes: Vec<V3> = (0..60_000u32)
            .map(|k| {
                let turn = |k: u32| Fx::from_raw((k.wrapping_mul(0x9E37_79B1) >> 16) as i32);
                let (yaw, pitch) = (turn(k), turn(k ^ 0x5555));
                v3(
                    cos_turns(pitch).mul(cos_turns(yaw)),
                    sin_turns(pitch),
                    cos_turns(pitch).mul(sin_turns(yaw)),
                )
            })
            .chain([
                V3::ZERO,
                v3(Fx::ONE, Fx::ZERO, Fx::ZERO),
                v3(Fx::ZERO, Fx::ONE, Fx::ZERO),
                v3(Fx::ZERO, Fx::ONE.neg(), Fx::ZERO),
            ])
            .collect();
        for _ in 0..2 {
            for pair in axes.windows(2) {
                for a in [pair[0], pair[1], pair[0]] {
                    let worked = if a == v3(Fx::ONE, Fx::ZERO, Fx::ZERO) {
                        // Laid out by hand, as it always was.
                        (
                            v3(Fx::ZERO, Fx::ZERO, Fx::ONE.neg()),
                            v3(Fx::ZERO, Fx::ONE, Fx::ZERO),
                        )
                    } else {
                        frame_worked_out(a)
                    };
                    assert_eq!(frame(a), worked, "{a:?}");
                }
            }
        }
    }
}
