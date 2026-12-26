//! **The camp and the forecourt**: stand-ins, as rows the renderer draws the
//! real things from. Centimetres. The camp is level ground at x -60..-34,
//! z -25..25, between the road and the yard.

use crate::arena::{Material, Solid};
use crate::harrow::{Kind, Row};

use Material::{Ash, Rock, Stone, Wood};

const fn row(kind: Kind, min: [i32; 3], max: [i32; 3], material: Material) -> Row {
    Row::cm(kind, min, max, material)
}

/// A tent: its middle and half its width. Raised as two steps.
pub const TENTS: [(i32, i32, i32); 5] = [
    (-5200, -2000, 280),
    (-4400, -2200, 240),
    (-3700, -1800, 250),
    (-4100, 2000, 280),
    (-5000, 1800, 240),
];

pub const ROWS: [Row; 24] = [
    // The fire, and the stones round it.
    row(Kind::Fire, [-4640, 0, -40], [-4560, 50, 40], Ash),
    row(Kind::FireStone, [-4740, 0, -110], [-4460, 25, -80], Rock),
    row(Kind::FireStone, [-4740, 0, 80], [-4460, 25, 110], Rock),
    row(Kind::FireStone, [-4740, 0, -80], [-4710, 25, 80], Rock),
    row(Kind::FireStone, [-4490, 0, -80], [-4460, 25, 80], Rock),
    // Logs round it.
    row(Kind::Log, [-4750, 0, 370], [-4450, 45, 430], Wood),
    row(Kind::Log, [-5030, 0, -130], [-4970, 45, 130], Wood),
    row(Kind::Log, [-4730, 0, -430], [-4470, 45, -370], Wood),
    // The weapon rack.
    row(Kind::Rack, [-3810, 0, -910], [-3790, 220, -890], Wood),
    row(Kind::Rack, [-3530, 0, -910], [-3510, 220, -890], Wood),
    row(Kind::Rack, [-3860, 150, -910], [-3460, 170, -890], Wood),
    // The table, and crates.
    row(Kind::Table, [-5500, 0, 700], [-5100, 100, 940], Wood),
    row(Kind::Crate, [-5650, 0, 500], [-5550, 100, 600], Wood),
    row(Kind::Crate, [-5650, 0, 620], [-5530, 120, 740], Wood),
    row(Kind::Crate, [-3600, 0, 900], [-3500, 100, 1000], Wood),
    // The forecourt before the doors, and its two low walls.
    row(Kind::Forecourt, [-7450, -50, -4000], [-4950, 4, -2500], Stone),
    row(Kind::LowWall, [-7500, -50, -3600], [-7440, 110, -2800], Stone),
    row(Kind::LowWall, [-4960, -50, -3600], [-4900, 110, -2800], Stone),
    // Blocks fallen from the wall, between it and the yard.
    row(Kind::FallenBlock, [-2500, -30, -3100], [-2320, 90, -2950], Stone),
    row(Kind::FallenBlock, [-900, -30, -3400], [-760, 60, -3260], Stone),
    row(Kind::FallenBlock, [-780, -30, -3250], [-690, 40, -3150], Stone),
    row(Kind::FallenBlock, [1900, -30, -3000], [2160, 120, -2800], Stone),
    // Logs to sit on along the yard's right.
    row(Kind::SittingLog, [-2000, 0, 1750], [2200, 45, 1810], Wood),
    row(Kind::SittingLog, [-2000, 0, 1900], [2200, 90, 1960], Wood),
];

pub(crate) fn put(out: &mut Vec<Solid>) {
    out.extend(ROWS.iter().map(Row::solid));
    for (x, z, half) in TENTS {
        let narrow = half * 4 / 5;
        out.push(Solid::cm(
            [x - half, 0, z - narrow],
            [x + half, 140, z + narrow],
            Material::Sand,
        ));
        out.push(Solid::cm(
            [x - half, 140, z - narrow / 2],
            [x + half, 260, z + narrow / 2],
            Material::Sand,
        ));
    }
}
