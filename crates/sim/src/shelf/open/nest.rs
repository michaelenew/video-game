//! **The ring**: a raised rim of broken rock, heaped by something, with a way
//! in on two sides; inside, a bed of sticks and pale round things. Its
//! keepers are by it (`fauna`).

use super::{Lure, Spot};
use crate::arena::Material;
use crate::shelf::kit::*;
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the ring", (-148, 632), 4);

const AT: (i32, i32) = (-14800, 63200);
/// The rim's radius and the bearings (thousandths) left open, each this wide
/// either side.
const R: i32 = 520;
const GAPS: [i32; 2] = [920, 410];
const GAP: i32 = 65;
/// A second, smaller ring behind: (middle, radius).
const SMALL: ((i32, i32), i32) = ((-16100, 62500), 280);

pub fn lure() -> Lure {
    let mut solids = Vec::new();
    let mut plants = Vec::new();
    for (ring, (at, r)) in [(AT, R), SMALL].into_iter().enumerate() {
        let ring = ring as u32;
        let n = r / 9;
        for k in 0..n {
            let turn = k * 1000 / n;
            let open = GAPS.iter().any(|g| {
                let d = (turn - g).rem_euclid(1000);
                d.min(1000 - d) < GAP
            });
            if open {
                continue;
            }
            let p = polar(at, turn, r + jit(0x71 + ring, k, 1, 35));
            let top = 55 + noise(0x71 + ring, k, 2) * 50 / 1000;
            solids.push(lump(
                p.0,
                p.1,
                top,
                55 + jit(0x71, k, 3, 15),
                Material::Rock,
            ));
        }
    }
    for k in 0..7 {
        let p = polar(AT, noise(0x72, k, 1), noise(0x72, k, 2) * 190 / 1000);
        solids.push(lump(
            p.0,
            p.1,
            42 + jit(0x72, k, 3, 6),
            26 + jit(0x72, k, 4, 5),
            Material::Snow,
        ));
    }
    super::green::patch(
        &mut plants,
        0x73,
        (-148, 632),
        330,
        14,
        Kind::Deadwood,
        (60, 140, 15, 35),
    );
    super::green::patch(
        &mut plants,
        0x74,
        (-148, 632),
        900,
        30,
        Kind::Sedge,
        (30, 60, 30, 70),
    );
    Lure { solids, plants }
}
