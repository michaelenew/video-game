//! **The great crystal on the builder's hill** (round 15,
//! `docs/world/perch15/README.md`): where the climb up the hill ends. A bonus
//! branch and no way on: the lid is 135 m up and the hole over the wreck is
//! 370 m off to the south. **One interest**: a single spire of crystal, twenty-five
//! metres of it, standing up from the southern brow of the summit.
//!
//! - **The crystal** ([`SPIRE`]): the tall one and two small ones at its side.
//!   It is on the brow, not the top, so that it shows from the foot of the
//!   climb past the treads overhead.
//! - **Its seat** ([`SEAT`]): three low rocks round its foot.
//!
//! The land is the hill's (`layout::hill`); everything is sunk into it, round
//! (`Shape::Round`), no box. Level data only; no item, message or creature.
//! Joined into the plan by `super::plan`.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;

use super::summit::{Boulder, boulder_solid};

const fn rock(x: i32, z: i32, foot: i32, top: i32, low: i32, high: i32) -> Boulder {
    Boulder {
        x,
        z,
        foot,
        top,
        low,
        high,
    }
}

/// **The crystal**: the tall one's shaft and its point, then the two small
/// ones. The shaft stays broad (over two metres where it shows past the
/// treads), so that from below it is a thing and not a needle. Centimetres, as
/// all of this file.
pub const SPIRE: [Boulder; 4] = [
    rock(-14850, 38850, 7200, 9650, 195, 100),
    rock(-14850, 38850, 9650, 10000, 100, 6),
    rock(-14690, 38750, 7100, 8550, 95, 5),
    rock(-14920, 39060, 7600, 8350, 75, 5),
];

/// **The rocks at its foot.** Each no taller than twice its radius: the
/// renderer's worn boulder (`game::forms::shore::boulder`) is drawn for a
/// squat one.
pub const SEAT: [Boulder; 3] = [
    rock(-14650, 38920, 7500, 7850, 180, 130),
    rock(-14940, 39070, 7750, 8060, 160, 110),
    rock(-14720, 38680, 7150, 7480, 180, 130),
];

/// **The walk to it**, `(x, z)` in centimetres: from the summit's middle down
/// the brow to the crystal's side.
pub const WAY: [(i32, i32); 3] = [(-15300, 39700), (-15100, 39400), (-15040, 39250)];

/// The crystals.
pub fn crystals() -> Vec<Solid> {
    SPIRE
        .iter()
        .map(|b| {
            let mut s = boulder_solid(b);
            s.material = Material::Crystal;
            s
        })
        .collect()
}

/// Every solid of the find, in map centimetres.
pub fn solids() -> Vec<Solid> {
    let mut out = crystals();
    out.extend(SEAT.iter().map(boulder_solid));
    out
}

/// **Put it on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
