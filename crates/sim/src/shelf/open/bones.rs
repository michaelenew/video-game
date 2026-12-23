//! **The great bones**: the ribs of something far bigger than anything seen,
//! standing over head height on the way to the mountain. Walked between.
//! Smaller bones and broken rock lie round; the guard (`fauna`) is by them.

use super::{Lure, Spot};
use crate::arena::{Material, Solid};
use crate::shelf::kit::*;
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the great bones", (-204, 556), 8);

/// The middle of the spine, its bearing and half its length (cm).
const AT: (i32, i32) = (-20400, 55600);
const TURN: i32 = 455;
const HALF: i32 = 650;
/// Ribs each side of the middle, and how far apart.
const RIBS: i32 = 3;
const APART: i32 = 210;

/// One rib: stacked blocks that rise and lean in, `tall` cm.
fn rib(out: &mut Vec<Solid>, root: (i32, i32), side: i32, tall: i32) {
    // (how far out from the root, from how high, to how high), tenths of tall.
    for (o, y0, y1) in [
        (0, 0, 3),
        (2, 3, 6),
        (2, 6, 8),
        (1, 8, 9),
        (-1, 9, 10),
        (-3, 9, 10),
    ] {
        let p = polar(root, TURN + 250, side * o * tall / 14);
        out.push(slab(
            p.0,
            p.1,
            TOP + tall * y0 / 10,
            TOP + tall * y1 / 10,
            22,
            28,
            TURN,
            Material::Snow,
        ));
    }
}

pub fn lure() -> Lure {
    let mut solids = Vec::new();
    let mut plants = Vec::new();
    let mut s = -HALF;
    while s <= HALF {
        let p = polar(AT, TURN, s);
        solids.push(lump(p.0, p.1, 55, 40, Material::Snow));
        s += 75;
    }
    for i in -RIBS..=RIBS {
        let tall = 470 - i.abs() * 70 + jit(0x61, i, 1, 30);
        for side in [-1, 1] {
            // One is broken off short.
            let tall = if i == 1 && side == 1 { 150 } else { tall };
            let root = polar(polar(AT, TURN, i * APART), TURN + 250, side * 170);
            rib(&mut solids, root, side, tall);
        }
    }
    let skull = polar(AT, TURN + 25, HALF + 260);
    solids.push(lump(skull.0, skull.1, 180, 140, Material::Snow));
    let jaw = polar(skull, TURN, 190);
    solids.push(lump(jaw.0, jaw.1, 90, 80, Material::Snow));
    for k in 0..14 {
        let p = polar(AT, noise(0x62, k, 1), 700 + noise(0x62, k, 2) * 900 / 1000);
        solids.push(super::drag::mark(
            p.0,
            p.1,
            35 + noise(0x62, k, 3) * 60 / 1000,
            9,
            noise(0x62, k, 4),
            14,
            Material::Snow,
        ));
    }
    super::green::patch(
        &mut plants,
        0x63,
        (-204, 556),
        1400,
        40,
        Kind::Sedge,
        (30, 70, 30, 90),
    );
    super::green::patch(
        &mut plants,
        0x64,
        (-204, 556),
        1100,
        10,
        Kind::Deadwood,
        (80, 170, 30, 60),
    );
    Lure { solids, plants }
}
