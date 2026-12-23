//! **Flat marks and bones**, which the lures lay: nothing here is a lure.

use crate::arena::{Material, Solid};
use crate::shelf::kit::*;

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
