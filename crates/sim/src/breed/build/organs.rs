//! **The organs on a body** (generator Pass C): a lit part, and the gland
//! that shows a kind of magic. Both ride the top of the torso on the root
//! bone, whatever the body is -- a trunk, a limbless length, a quadruped --
//! so they are added to a finished body rather than built in every plan.
//! Two parts at most; [`Body::overflow`] says if there was no room for them.

use super::*;
use crate::breed::organ::{Magic, expression};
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
        let c = body.centre(i);
        let off = c.x.sub(root.x).sub(x).abs();
        if !best.is_none_or(|(o, _, _)| off < o) {
            continue;
        }
        let corners = body.corners(i);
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
    r.body
}
