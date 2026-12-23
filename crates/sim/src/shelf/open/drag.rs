//! **The drag**: something heavy was hauled off the way, south and west, and
//! left a broken dark furrow, tufts torn up beside it, and at its end what is
//! left of the thing: a spine and ribs, with a swarm on them
//! (`fauna`, "the feeders").

use super::{Lure, Spot};
use crate::arena::{Material, Solid};
use crate::shelf::kit::*;
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the drag's end", (-114, 509), 7);

/// The haul, from beside the way to the carcass, centimetres.
pub const LINE: [(i32, i32); 6] = [
    (-4200, 56100),
    (-5600, 55300),
    (-6800, 53800),
    (-8300, 52900),
    (-9700, 51500),
    (-11300, 50900),
];

/// A thing lying flat on the lid: middle cm, half length, half width, turn,
/// how proud.
pub fn mark(x: i32, z: i32, half: i32, wide: i32, turn: i32, proud: i32, m: Material) -> Solid {
    slab(x, z, TOP - SINK, TOP + proud, half, wide, turn, m)
}

/// A spine lying along `turn` with ribs standing off it, the near ones tall:
/// `half` cm of spine each way, `rise` how high the ribs stand.
pub fn skeleton(out: &mut Vec<Solid>, at: (i32, i32), turn: i32, half: i32, rise: i32) {
    let n = half / 45;
    for i in -n..=n {
        let p = polar(at, turn, i * 45);
        out.push(lump(p.0, p.1, 34, 24, Material::Snow));
    }
    let ribs = half / 70;
    for i in -ribs..=ribs {
        let tall = rise - (i.abs() * rise / (ribs + 2));
        for side in [-1, 1] {
            let root = polar(polar(at, turn, i * 70), turn + 250, side * 40);
            // Out low, up, and over toward the spine: three pieces.
            for (out_cm, y0, y1) in [(55, 0, 4), (110, 3, 8), (100, 7, 10)] {
                let p = polar(root, turn + 250, side * out_cm * rise / 150);
                out.push(slab(
                    p.0,
                    p.1,
                    TOP + tall * y0 / 10,
                    TOP + tall * y1 / 10,
                    12,
                    14,
                    turn,
                    Material::Snow,
                ));
            }
        }
    }
    // The skull, off the end.
    let p = polar(at, turn + 40, half + 110);
    out.push(lump(p.0, p.1, 65, 55, Material::Snow));
    let p = polar(p, turn, 70);
    out.push(lump(p.0, p.1, 35, 32, Material::Snow));
}

pub fn lure() -> Lure {
    let mut solids = Vec::new();
    let mut plants = Vec::new();
    let total = length(&LINE);
    let mut s = 0;
    let mut k = 0;
    while s < total - 200 {
        let Some((p, turn)) = along(&LINE, s) else {
            break;
        };
        let p = polar(p, turn + 250, jit(0x41, k, 1, 50));
        // The furrow, and the lines a dragged limb left beside it.
        let half = 90 + noise(0x41, k, 2) * 80 / 1000;
        solids.push(mark(
            p.0,
            p.1,
            half,
            45,
            turn + jit(0x41, k, 3, 20),
            5,
            Material::Wood,
        ));
        let side = polar(p, turn + 250, if k % 2 == 0 { 85 } else { -85 });
        solids.push(mark(
            side.0,
            side.1,
            60,
            9,
            turn + jit(0x41, k, 4, 60),
            4,
            Material::Wood,
        ));
        if k % 3 == 1 {
            let t = polar(p, turn + 250, 140 + jit(0x41, k, 5, 60));
            super::green::patch(
                &mut plants,
                0x41_00 + k as u32,
                (t.0 / 100, t.1 / 100),
                70,
                3,
                Kind::Sedge,
                (20, 45, 25, 60),
            );
        }
        // Now and then a bone that came off.
        if k % 6 == 4 {
            let b = polar(p, turn + 250, -170);
            solids.push(mark(b.0, b.1, 55, 11, turn + 130, 16, Material::Snow));
        }
        s += 260 + jit(0x41, k, 6, 50);
        k += 1;
    }
    skeleton(&mut solids, (-11450, 50850), 560, 260, 170);
    Lure { solids, plants }
}
