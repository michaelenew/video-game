//! **The spoor**: big prints and droppings going south from the seep, past
//! the slow grazer, to the sinkhole.

use super::{Lure, Spot};
use crate::arena::Material;
use crate::shelf::kit::*;
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the spoor's end", (-112, 80), 14);

/// From the seep to near the sinkhole's west rim, centimetres. West of the
/// rent all the way.
pub const LINE: [(i32, i32); 9] = [
    (-11700, 45200),
    (-13300, 43000),
    (-14900, 40400),
    (-16800, 37600),
    (-16400, 31500),
    (-16900, 25500),
    (-15500, 19500),
    (-13200, 13500),
    (-11400, 8600),
];

pub fn lure() -> Lure {
    let mut solids = Vec::new();
    let mut plants = Vec::new();
    let total = length(&LINE);
    let mut s = 300;
    let mut k = 0;
    while s < total {
        let Some((p, turn)) = along(&LINE, s) else {
            break;
        };
        let p = polar(p, turn + 250, if k % 2 == 0 { 75 } else { -75 });
        // Bigger than any print a walker has made.
        // A pad and three toes.
        solids.push(super::drag::mark(p.0, p.1, 48, 44, turn, 5, Material::Peat));
        for (t, far) in [(-70, 62), (70, 62)] {
            let q = polar(p, turn + t, far);
            solids.push(super::drag::mark(
                q.0,
                q.1,
                17,
                9,
                turn + t,
                4,
                Material::Peat,
            ));
        }
        // Droppings, and every so often something eaten down and a bone.
        if k % 9 == 5 {
            let d = polar(p, turn + 250, 190);
            for i in 0..5 {
                let q = polar(d, i * 210, 15 + noise(0x91, k, i) * 40 / 1000);
                solids.push(lump(q.0, q.1, 20 + jit(0x91, k, i, 7), 22, Material::Peat));
            }
        }
        if k % 7 == 3 {
            let t = polar(p, turn + 250, -260);
            super::green::patch(
                &mut plants,
                0x92_00 + k as u32,
                (t.0 / 100, t.1 / 100),
                260,
                10,
                Kind::Sedge,
                (30, 70, 30, 90),
            );
        }
        s += 460 + jit(0x93, k, 1, 60);
        k += 1;
    }
    // What the walker passes on the way, one about every seventy metres: a
    // standing snag of rock with its fallen half, a picked skeleton, a
    // trampled wallow.
    for (x, z) in [(-17300, 33500), (-16100, 16800)] {
        solids.push(lump(x, z, 340, 130, Material::Rock));
        solids.push(lump(x + 190, z - 120, 120, 120, Material::Rock));
        solids.push(slab(
            x - 300,
            z + 200,
            TOP,
            TOP + 45,
            260,
            26,
            870,
            Material::Wood,
        ));
        let at = (x / 100, z / 100);
        super::green::patch(
            &mut plants,
            0x95,
            at,
            600,
            8,
            Kind::Bush,
            (50, 120, 60, 170),
        );
        super::green::patch(
            &mut plants,
            0x96,
            at,
            900,
            18,
            Kind::Sedge,
            (30, 70, 30, 90),
        );
    }
    super::drag::skeleton(&mut solids, (-16400, 24600), 300, 180, 120);
    super::green::patch(
        &mut plants,
        0x97,
        (-164, 246),
        700,
        10,
        Kind::Deadwood,
        (80, 150, 25, 55),
    );
    for k in 0..12 {
        let x = -14200 + jit(0x98, k, 1, 420);
        let z = 14600 + jit(0x98, k, 2, 420);
        solids.push(super::drag::mark(
            x,
            z,
            70,
            50,
            noise(0x98, k, 3),
            4,
            Material::Peat,
        ));
    }
    super::green::patch(
        &mut plants,
        0x99,
        (-142, 146),
        900,
        22,
        Kind::Sedge,
        (40, 80, 50, 120),
    );
    // The end of it: a heap of bones short of the sinkhole's edge.
    super::drag::skeleton(&mut solids, (-11100, 7900), 880, 220, 140);
    super::drag::skeleton(&mut solids, (-11600, 8400), 120, 150, 100);
    super::green::patch(
        &mut plants,
        0x94,
        (-112, 80),
        700,
        12,
        Kind::Bush,
        (50, 110, 50, 150),
    );
    Lure { solids, plants }
}
