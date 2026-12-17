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

/// Put the body's organs on it.
pub(super) fn attach(g: &Genome, body: Body) -> Body {
    if g.organ == crate::breed::Organ::NONE {
        return body;
    }
    let p = proportions(g);
    let mut r = Rig { body };
    let top = p.half_h.mul(fx(6, 5));
    if g.organ.glows() {
        // A lit part: a bead on the back, bigger the brighter.
        let half = p
            .half_h
            .mul(fx(1, 8))
            .add(p.half_h.mul(g.organ.glow).mul(fx(1, 8)));
        r.boxed(
            "lamp",
            0,
            v3(p.torso.mul(fx(-1, 4)), top.add(half), Fx::ZERO),
            v3(half, half, half),
        );
    }
    if let Some(e) = expression(g.organ.magic) {
        // The gland: a swelling on the shoulders, where it is drawn on.
        let half = p.half_h.mul(fx(1, 5));
        r.boxed(
            e.organ,
            0,
            v3(p.torso.mul(fx(1, 4)), top.add(half), Fx::ZERO),
            v3(half.mul(fx(3, 2)), half, half.mul(fx(5, 4))),
        );
    }
    r.body
}
