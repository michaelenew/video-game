//! **The seep**: water standing in a ragged hollow of the lid, reeds round
//! it, wet ground, and the only tall green south of the climb-out. The
//! spoor starts here.

use super::{Lure, Spot};
use crate::arena::{Material, cm};
use crate::shelf::kit::*;
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the seep", (-112, 462), 8);

/// Pools: middle (cm) and radius, overlapping into one ragged water.
const POOLS: [(i32, i32, i32); 8] = [
    (-11200, 46200, 420),
    (-11580, 46000, 300),
    (-10900, 46450, 280),
    (-11450, 46550, 230),
    (-10850, 45900, 190),
    (-11900, 45700, 170),
    (-12150, 45350, 110),
    (-10450, 46800, 130),
];

pub fn lure() -> Lure {
    let mut solids = Vec::new();
    let mut plants = Vec::new();
    for (i, (x, z, r)) in POOLS.into_iter().enumerate() {
        // Unequal tops, so they never fight.
        solids.push(crate::arena::Solid::round(
            cm(x),
            cm(z),
            cm(TOP - SINK),
            cm(TOP + 7 - (i as i32) % 3),
            cm(r),
            cm(r),
            Material::Water,
        ));
    }
    for (k, (x, z, r, n)) in [
        (-106, 466, 350, 34),
        (-119, 458, 300, 28),
        (-110, 454, 260, 16),
        (-118, 468, 250, 16),
    ]
    .into_iter()
    .enumerate()
    {
        let s = 0x81 + k as u32;
        patch(&mut plants, s, (x, z), r, n, (35, 60, 90, 210));
        super::green::patch(
            &mut plants,
            s + 20,
            (x, z),
            r + 500,
            16,
            Kind::Sedge,
            (30, 70, 30, 80),
        );
    }
    super::green::patch(
        &mut plants,
        0x8f,
        (-118, 448),
        500,
        9,
        Kind::Bush,
        (60, 120, 60, 160),
    );
    Lure { solids, plants }
}

fn patch(
    out: &mut Vec<crate::underfall::growth::Plant>,
    seed: u32,
    at: (i32, i32),
    r: i32,
    n: i32,
    size: (i32, i32, i32, i32),
) {
    super::green::patch(out, seed, at, r, n, Kind::Reed, size);
}
