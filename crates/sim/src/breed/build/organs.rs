//! **The organs on a body** (generator Pass C): a lit part, and the gland
//! that shows a kind of magic. Both ride the top of the torso on the root
//! bone, whatever the body is -- a trunk, a limbless length, a quadruped --
//! so they are added to a finished body rather than built in every plan.
//! Two parts at most; [`Body::overflow`] says if there was no room for them.

use super::*;
use crate::breed::organ::{Magic, Parts, Target, expression, indicators};
use crate::breed::{Role, Station};
use crate::tuning;

/// How far a spit flies, metres: so many of its lengths, and never less
/// than the Oven's least.
pub fn spit_reach(len: Fx) -> Fx {
    len.mul(tuning::breed_spit_lengths())
        .max(tuning::breed_spit_least())
}

/// How far a kind of magic reaches, metres: a slab ahead, a spray, a blink.
/// A gust or a flash does not travel: its reach is how wide it bursts.
pub fn conjure_reach(magic: Magic, len: Fx) -> Fx {
    let far = len.mul(tuning::breed_conjure_reach());
    match magic {
        Magic::None => Fx::ZERO,
        Magic::Stone => far.max(Fx::from_int(4)),
        Magic::Fire | Magic::Blood => far.mul(Fx::from_int(2)).max(Fx::from_int(6)),
        Magic::Shadow => far.mul(Fx::from_int(2)).max(Fx::from_int(6)),
        Magic::Air | Magic::Light | Magic::Dark => {
            len.mul(tuning::breed_conjure_burst()).max(Fx::from_int(2))
        }
    }
}

/// Whether a part is the spine's own: not a limb, a tail, a head or a plate
/// on the back, and not another organ.
fn is_spine(name: &str) -> bool {
    // A limbless body's rings are named neck1..neck5.
    let ring = name.len() == 5 && name.starts_with("neck") && name.as_bytes()[4].is_ascii_digit();
    ring || (!name.contains('.')
        && ![
            "tail", "neck", "head", "jaw", "horns", "crest", "frill", "wing",
        ]
        .iter()
        .any(|p| name.starts_with(p))
        && !["sail", "shell", "lamp"].contains(&name))
}

/// Where the body's back is under body-frame `x`, held to `reach` either
/// side: the spine part nearest it, the top of that part above the root
/// bone, and `x` brought back over the part if it is off its end. A body is
/// not the size its proportions say -- a trunk's rings are far shallower
/// than the half-depth the plans share, and the rear fifth of a long torso
/// is a tail's root -- so an organ set by the proportions floated off it.
fn back_at(body: &Body, x: Fx, reach: Fx) -> Option<(Fx, Fx)> {
    let root = body.at(0);
    let mut best: Option<(Fx, Fx, Fx)> = None;
    for i in 0..body.part_count {
        if !is_spine(body.parts[i].name) {
            continue;
        }
        let stood = body.placed(i);
        let off = stood.centre.x.sub(root.x).sub(x).abs();
        if !best.is_none_or(|(o, _, _)| off < o) {
            continue;
        }
        let corners = stood.corners();
        let (mut lo, mut hi) = (Fx::from_int(1000), Fx::from_int(-1000));
        for k in corners {
            lo = lo.min(k.x);
            hi = hi.max(k.x);
        }
        let (lo, hi) = (lo.sub(root.x).add(reach), hi.sub(root.x).sub(reach));
        let mid = lo.add(hi).mul(fx(1, 2));
        let at = if lo > hi { mid } else { x.max(lo).min(hi) };
        // The box's outline from the side, as high as it gets over `at`: a
        // body stood up is a tilted box, whose highest corner is not above
        // the spot.
        let ax = at.add(root.x);
        let mut top = Fx::from_int(-1000);
        for (m, a) in corners.iter().enumerate() {
            top = top.max(if a.x == ax { a.y } else { Fx::from_int(-1000) });
            for b in &corners[m + 1..] {
                let (x0, x1) = (a.x.min(b.x), a.x.max(b.x));
                if ax >= x0 && ax <= x1 && x1 > x0 {
                    let t = ax.sub(a.x).div(b.x.sub(a.x));
                    top = top.max(a.y.add(b.y.sub(a.y).mul(t)));
                }
            }
        }
        best = Some((off, top.sub(root.y), at));
    }
    best.map(|(_, t, at)| (t, at))
}

/// Put the body's organs on it.
pub(super) fn attach(g: &Genome, body: Body) -> Body {
    if g.organ == crate::breed::Organ::NONE {
        return body;
    }
    let p = proportions(g);
    let mut r = Rig { body };
    let top_at = |r: &Rig, x: Fx, reach: Fx| {
        back_at(&r.body, x, reach).unwrap_or((p.half_h.mul(fx(6, 5)), x))
    };
    if g.organ.glows() {
        // A lit part: a bead on the back, bigger the brighter.
        let half = p
            .half_h
            .mul(fx(1, 8))
            .add(p.half_h.mul(g.organ.glow).mul(fx(1, 8)));
        let x = p.torso.mul(fx(-1, 4));
        let (top, x) = top_at(&r, x, half);
        r.boxed(
            "lamp",
            0,
            v3(x, top.add(half), Fx::ZERO),
            v3(half, half, half),
        );
    }
    if let Some(e) = expression(g.organ.magic) {
        // The gland: a swelling on the shoulders, where it is drawn on.
        let half = p.half_h.mul(fx(1, 5));
        let x = p.torso.mul(fx(1, 4));
        let (top, x) = top_at(&r, x, half.mul(fx(3, 2)));
        r.boxed(
            e.organ,
            0,
            v3(x, top.add(half), Fx::ZERO),
            v3(half.mul(fx(3, 2)), half, half.mul(fx(5, 4))),
        );
    }
    // The schools' looks: up to three parts, each cut from a part the body
    // has (`organ::indicators`).
    if g.organ.schools == crate::breed::Schools::NONE {
        return r.body;
    }
    let parts = Parts::of(g);
    for ind in indicators(&g.organ.schools, &parts).into_iter().flatten() {
        let look = ind.look();
        let at = find_target(&r.body, g, look.target, p.torso)
            .or_else(|| find_target(&r.body, g, Target::Back, p.torso));
        let Some(t) = at else { continue };
        let (bone, axis, shape) = (
            r.body.parts[t].shape.bone,
            r.body.axes[t],
            r.body.parts[t].shape,
        );
        let c = shape.min.add(shape.max).scale(fx(1, 2));
        let h = shape.max.sub(shape.min).scale(fx(1, 2));
        let floor = r.body.length.mul(fx(1, 120));
        let eighth = |n: i8| fx(n as i32, 8);
        let half = v3(
            h.x.mul(eighth(look.style.scale[0])).max(floor),
            h.y.mul(eighth(look.style.scale[1])).max(floor),
            h.z.mul(eighth(look.style.scale[2])).max(floor),
        );
        let centre = v3(
            c.x.add(h.x.mul(eighth(look.style.shift[0]))),
            c.y.add(h.y.mul(eighth(look.style.shift[1]))),
            c.z.add(h.z.mul(eighth(look.style.shift[2]))),
        );
        let i = r.part(look.name, bone, centre.sub(half), centre.add(half));
        r.body.axes[i] = axis;
    }
    r.body
}

/// The index of the first part with this name.
fn named(body: &Body, name: &str) -> Option<usize> {
    (0..body.part_count).find(|&i| body.parts[i].name == name)
}

/// The spine part nearest body-frame `x`. On a body that wears flesh, `x` is
/// measured along its trunk and not over the floor: the pieces of one stood up
/// are over one another, and a lean in a move changed which was nearest, so
/// what is cut from it jumped from the one to the other.
fn spine_at(body: &Body, g: &Genome, x: Fx) -> Option<usize> {
    let root = body.at(0);
    let along = flesh::worn_by(g)
        .then(|| named(body, "barrel"))
        .flatten()
        .map_or(v3(Fx::ONE, Fx::ZERO, Fx::ZERO), |i| body.axes[i]);
    (0..body.part_count)
        .filter(|&i| is_spine(body.parts[i].name))
        .min_by_key(|&i| dot(body.centre(i).sub(root), along).sub(x).abs().raw())
}

/// The part of the body an indicator is cut from.
fn find_target(body: &Body, g: &Genome, t: Target, torso: Fx) -> Option<usize> {
    let lower = |station: Station| named(body, super::LIMB_NAMES[station.index()][0][1]);
    let foot = |station: Station| named(body, super::LIMB_NAMES[station.index()][0][2]);
    let pair_where =
        |f: &dyn Fn(&crate::breed::LimbPair) -> bool| g.pairs().find(|(_, p)| f(p)).map(|(s, _)| s);
    match t {
        Target::StrikeLimb => {
            pair_where(&|p| matches!(p.role, Role::Both | Role::Strike)).and_then(lower)
        }
        Target::WalkLimb => {
            pair_where(&|p| matches!(p.role, Role::Walk | Role::Both)).and_then(lower)
        }
        Target::DigFoot => pair_where(&|p| p.build == crate::breed::Build::Spade)
            .or_else(|| pair_where(&|p| p.role.grounded()))
            .and_then(foot),
        Target::Wing => (0..body.part_count)
            .find(|&i| body.parts[i].name.starts_with("wing") && body.parts[i].name.ends_with(".l"))
            .or_else(|| (0..body.part_count).find(|&i| body.parts[i].name.starts_with("wing"))),
        Target::Tail => (0..body.part_count)
            .rev()
            .find(|&i| body.parts[i].name.starts_with("tail")),
        Target::Head => named(body, "head"),
        Target::Jaw => named(body, "jaw").or_else(|| named(body, "head")),
        Target::Crown => ["frill", "crest", "horns"]
            .iter()
            .find_map(|n| named(body, n))
            .or_else(|| named(body, "head")),
        Target::CrownOrFin => ["frill", "crest", "horns"]
            .iter()
            .find_map(|n| named(body, n))
            .or_else(|| pair_where(&|p| p.tip == crate::breed::Tip::Fin).and_then(foot)),
        Target::Back => spine_at(body, g, Fx::ZERO),
        Target::Shoulders => spine_at(body, g, torso.mul(fx(1, 4))),
    }
}
