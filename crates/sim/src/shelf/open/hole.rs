//! **The bones by the hole**: two picked skeletons and bushes short of the
//! sinkhole's west edge, clear of the line the intro's cart is dragged along
//! (`docs/world/bowl30`; they stood on it, at (-112, 80), until 2026-12-26),
//! and what lies by them (`fauna`, "the thing by the hole").

use super::{Lure, Spot};
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the bones by the hole", (-110, 18), 14);

pub fn lure() -> Lure {
    let mut solids = Vec::new();
    let mut plants = Vec::new();
    // The end of it: a heap of bones short of the sinkhole's edge.
    super::marks::skeleton(&mut solids, (-10900, 1700), 880, 220, 140);
    super::marks::skeleton(&mut solids, (-11400, 2200), 120, 150, 100);
    super::grow::patch(
        &mut plants,
        0x94,
        (-110, 18),
        700,
        12,
        Kind::Bush,
        (50, 110, 50, 150),
    );
    Lure { solids, plants }
}
