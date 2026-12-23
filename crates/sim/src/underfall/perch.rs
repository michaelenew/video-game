//! **The pillar and the view on the builder's hill** (round 15,
//! `docs/world/perch15/README.md`): where the climb up the hill ends. A bonus
//! branch and no way on: the lid is 135 m up. **The find is the view** from the
//! summit, the whole fall, the climb up it and the lake in one sight.
//!
//! - **The pillar** ([`COLUMN`]): one weathered column of rock on the southern
//!   brow, the mark seen from below. It is on the brow, not the top, so that it
//!   shows from the foot of the climb past the treads overhead, and it is
//!   behind the look out to the fall.
//! - **The standing rock** ([`STAND_AT`]): a low flat rock on the north-east
//!   brow, a walk on to it, where the view is.
//! - [`RUBBLE`]: two fallen lumps under the pillar.
//!
//! The land is the hill's (`layout::hill`); everything is sunk into it, round
//! or turned (`Shape::Round`, `Shape::Turned`), no box. Level data only; no
//! item, message or creature. Joined into the plan by `super::plan`.

use crate::arena::Solid;
use crate::atlas::Plan;

use super::summit::{Boulder, Slab, boulder_solid, slab_solid};

/// The pillar's middle and its top, centimetres (as all of this file).
pub const PILLAR: (i32, i32) = (-14820, 38850);
pub const PILLAR_TOP: i32 = 9600;

const fn layer(dx: i32, dz: i32, foot: i32, top: i32, low: i32, high: i32) -> Boulder {
    Boulder {
        x: PILLAR.0 + dx,
        z: PILLAR.1 + dz,
        foot,
        top,
        low,
        high,
    }
}

/// **The pillar's layers**, foot to head: beds of unlike height and breadth,
/// waisted and bulging, the head set a little off. Each runs into the one
/// under it. None is taller than twice its radius: the renderer's worn boulder
/// (`game::forms::shore::boulder`) is drawn for a squat one.
pub const COLUMN: [Boulder; 9] = [
    layer(0, 0, 7200, 7650, 250, 220),
    layer(0, 0, 7600, 8000, 215, 185),
    layer(-10, 5, 7940, 8200, 199, 185),
    layer(5, 0, 8140, 8470, 170, 160),
    layer(20, -5, 8410, 8710, 199, 175),
    layer(5, 0, 8660, 8990, 170, 155),
    layer(30, -15, 8930, 9130, 195, 165),
    layer(40, -20, 9070, 9360, 150, 135),
    layer(30, -25, 9310, 9600, 155, 100),
];

/// Fallen lumps under it.
pub const RUBBLE: [Boulder; 2] = [
    Boulder {
        x: -14560,
        z: 38950,
        foot: 7150,
        top: 7480,
        low: 180,
        high: 130,
    },
    Boulder {
        x: -14680,
        z: 38580,
        foot: 7050,
        top: 7380,
        low: 180,
        high: 130,
    },
];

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
    let mut out: Vec<Solid> = COLUMN.iter().chain(&RUBBLE).map(boulder_solid).collect();
    out.push(slab_solid(&STAND_AT));
    out
}

/// **Put it on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
