//! **The view on the builder's hill** (round 15,
//! `docs/world/perch15/README.md`): where the climb up the hill ends. A bonus
//! branch and no way on: the lid is 135 m up. **The find is the view** from the
//! summit, the whole fall, the climb up it and the lake in one sight.
//!
//! All there is here is the place to stand for it, [`STAND_AT`], a flat rock
//! proud of the north-east brow, and the bare [`OUTCROP`] that leads the eye
//! and the feet to it from the summit's middle. The land is the hill's
//! (`layout::hill`); the rock is turned (`Shape::Turned`), no box, and sunk
//! into it. Level data only; no item, message or creature. Joined into the
//! plan by `super::plan`.

use crate::arena::Solid;
use crate::atlas::Plan;

use super::summit::{Slab, slab_solid};

/// **The standing rock**: flat, its long side across the look to the fall,
/// a metre and more proud of the turf under it, so its edge stands on the
/// skyline; walked on to along [`OUTCROP`].
pub const STAND_AT: Slab = Slab {
    x: -14690,
    z: 39830,
    foot: 7900,
    top: 8360,
    half: 190,
    wide: 140,
    yaw: 330,
};

/// **The outcrop**: bare rock breaking through the turf from the summit's
/// middle down to the standing rock, west to east. The crest's piece stands
/// highest, seen from where the last treads arrive; each is a step a body
/// walks from the one before.
pub const OUTCROP: [Slab; 2] = [
    Slab {
        x: -15180,
        z: 39760,
        foot: 8250,
        top: 8410,
        half: 130,
        wide: 80,
        yaw: 40,
    },
    Slab {
        x: -14950,
        z: 39815,
        foot: 8130,
        top: 8385,
        half: 160,
        wide: 90,
        yaw: 975,
    },
];

/// **The walk to it**, `(x, z)` in centimetres: from the summit's middle, along
/// the outcrop, on to the rock.
pub const WAY: [(i32, i32); 4] = [
    (-15300, 39700),
    (-15180, 39760),
    (-14950, 39815),
    (-14690, 39830),
];

/// Every solid of the find, in map centimetres.
pub fn solids() -> Vec<Solid> {
    OUTCROP.iter().chain([&STAND_AT]).map(slab_solid).collect()
}

/// **Put it on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
