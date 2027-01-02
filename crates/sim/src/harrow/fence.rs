//! **The yard's fence**: post and rail, open to the eye and shut to a body.
//! What a body meets is one thin wall along each run, not drawn
//! (`Plan::hidden`); what is drawn is the posts and the two rails inside it.
//! Centimetres. Its inner faces are where the yard's edge always was; the
//! west end is open, toward the camp: a mouth 14 m wide, z -9 to 5, whose
//! north edge is the time board's south post (the captain stands in it, 3 m south of it, so
//! the through road's first sight of him is across open ground).

use crate::arena::{Material, Solid};
use crate::harrow::{Kind, Row};

/// The runs, `(x0, z0, x1, z1)`: each a box this thin, along one axis.
pub const RUNS: [(i32, i32, i32, i32); 5] = [
    (-3020, -1520, -3000, -910),
    (-3020, 500, -3000, 1520),
    (3000, -1520, 3020, 1520),
    (-3000, -1520, 3000, -1500),
    (-3000, 1500, 3000, 1520),
];
pub const HIGH: i32 = 120;
/// The two rails, `(bottom, top)`.
pub const RAILS: [(i32, i32); 2] = [(45, 60), (100, 115)];
/// How far apart the posts stand, at most, and how long one is along the run.
pub const APART: i32 = 300;
const POST: i32 = 20;

/// The wall a body meets along each run.
pub(crate) fn walls(out: &mut Vec<Solid>) {
    out.extend(
        RUNS.iter()
            .map(|&(x0, z0, x1, z1)| Solid::cm([x0, 0, z0], [x1, HIGH, z1], Material::Wood)),
    );
}

/// The posts and rails, as rows.
pub fn rows() -> Vec<Row> {
    let mut out = Vec::new();
    for (x0, z0, x1, z1) in RUNS {
        let along_x = x1 - x0 > z1 - z0;
        let (from, to) = if along_x { (x0, x1) } else { (z0, z1) };
        let boxed = |kind, a: i32, b: i32, y0: i32, y1: i32| {
            let (min, max) = if along_x {
                ([a, y0, z0], [b, y1, z1])
            } else {
                ([x0, y0, a], [x1, y1, b])
            };
            Row::cm(kind, min, max, Material::Wood)
        };
        let bays = (to - from - POST + APART - 1) / APART;
        for i in 0..=bays {
            let a = from + (to - from - POST) * i / bays;
            out.push(boxed(Kind::Post, a, a + POST, 0, HIGH));
        }
        for (y0, y1) in RAILS {
            out.push(boxed(Kind::Fence, from, to, y0, y1));
        }
    }
    out
}

pub(crate) fn put(out: &mut Vec<Solid>) {
    out.extend(rows().iter().map(Row::solid));
}
