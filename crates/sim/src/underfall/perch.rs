//! **The view on the builder's hill** (round 15,
//! `docs/world/perch15/README.md`): where the climb up the hill ends. A bonus
//! branch and no way on: the lid is 135 m up. **The find is the view** from the
//! summit, the whole fall, the climb up it and the lake in one sight.
//!
//! All there is here is the place to stand for it: [`STAND_AT`], a low flat
//! rock on the north-east brow, a walk on to it. The land is the hill's
//! (`layout::hill`); the rock is turned (`Shape::Turned`), no box, and sunk
//! into it. Level data only; no item, message or creature. Joined into the
//! plan by `super::plan`.

use crate::arena::Solid;
use crate::atlas::Plan;

use super::summit::{Slab, slab_solid};

/// **The standing rock**: flat, its long side across the look to the fall,
/// its top a short step over the summit's turf behind it.
pub const STAND_AT: Slab = Slab {
    x: -14690,
    z: 39830,
    foot: 7900,
    top: 8260,
    half: 180,
    wide: 130,
    yaw: 330,
};

/// **The walk to it**, `(x, z)` in centimetres: from the summit's middle on to
/// the rock.
pub const WAY: [(i32, i32); 3] = [(-15300, 39700), (-15000, 39850), (-14690, 39830)];

/// Every solid of the find, in map centimetres.
pub fn solids() -> Vec<Solid> {
    vec![slab_solid(&STAND_AT)]
}

/// **Put it on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
