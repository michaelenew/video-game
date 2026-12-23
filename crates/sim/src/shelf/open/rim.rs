//! **The lookout on the fall's hole**: the one place on the open ground where
//! the roof is open and the country under it is seen. A trodden patch turns
//! off south from the climb-out to two split rocks and a fallen trunk
//! pointing at the edge, a few metres west of it.

use super::{Lure, Spot};
use crate::arena::Material;
use crate::shelf::kit::*;
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the lookout on the drop", (-44, 520), 6);

pub fn lure() -> Lure {
    let mut solids = vec![
        lump(-4700, 52900, 230, 130, Material::Rock),
        lump(-4860, 53070, 140, 110, Material::Rock),
        lump(-4550, 50900, 110, 90, Material::Rock),
        // The trunk, lying toward the edge.
        slab(-4750, 51300, TOP, TOP + 50, 300, 28, 960, Material::Wood),
        slab(-4880, 51500, TOP, TOP + 35, 110, 16, 820, Material::Wood),
    ];
    let mut plants = Vec::new();
    // The patches from the way down to it.
    for k in 0..9 {
        let x = -4050 - k * 45 + jit(0xa1, k, 1, 40);
        let z = 56500 - k * 500 + jit(0xa1, k, 2, 60);
        solids.push(super::drag::mark(
            x,
            z,
            80,
            45,
            750 + jit(0xa1, k, 3, 40),
            5,
            Material::Peat,
        ));
    }
    super::green::patch(
        &mut plants,
        0xa2,
        (-50, 525),
        500,
        12,
        Kind::Bush,
        (40, 100, 40, 130),
    );
    super::green::patch(
        &mut plants,
        0xa3,
        (-47, 515),
        700,
        22,
        Kind::Sedge,
        (30, 70, 30, 80),
    );
    Lure { solids, plants }
}
