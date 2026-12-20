//! **A second way back up to the wreck** (round 10,
//! `docs/world/water10/README.md`).
//!
//! The way down is a stair of nine-metre faces: the Lip's, the landing's and
//! the three terraces', and the plain's eight under the third. A fall off one
//! costs nothing; going back each is a wall. There is a way back up for four
//! of them, the heaps of fallen rock against the Lip's face and the three
//! terraces' at `x` -21 and 79 (`super::debris`: three treads of 2.25 m and a
//! last rise onto the ledge), which a Novice with a real body climbs from the
//! third terrace to the Lip. **None for the fifth, the plain's face under the
//! third terrace**, and a blind walker at the foot of the terraces could not
//! `goto` the spear it left on the landing ("a face 8 m high lies across the
//! way"). Nor could one on the third terrace: `play`'s grid, asked at frame
//! zero, sees a step of two metres at the most (it looks for the next top from
//! two metres over the last), and the heaps' rises are 2.25. **This is the way
//! back from the plain, in steps the grid sees**: the pile of scree that came
//! down with the caravan, heaped against the same faces. **Round 11 moved it
//! onto the line a walker takes** from the landing basin to the wreck
//! (`goto -34 34`): it stood at x -72 to -58, 40 m west of that line, and in
//! round 10 a walker tried the wreck from (-34,75) and from (-57,72) for
//! 20,000 frames and was always "stuck". Its foot, a slab 5 m across, is now
//! at x -44, 10 m from the line and in plain view from it and from the plain
//! to the west; the climb is the same four stairs, now of **four slabs each**
//! (the fifth was level with the ledge it led to), going west, east, west and
//! east up x -60 to -44 and ending on the footing 13 m west of the wreck.
//!
//! **Four scrambles of four slabs**, one against each face, each a stair of
//! rises of 1.6 m (the plain's face is eight metres) or 1.8 m (the terraces',
//! nine), 3.1 to 3.5 m apart along the face, so that the climb is about 27
//! degrees (the camera walks it, `camcheck`: cramped 0.2%) against a Novice's
//! tier of 3.0 -- so a Novice climbs it with a plain hop and no run-up, and so
//! does the grid's -- and each slab's top 3.6 m across or more. They go back
//! and forth up the same twenty metres of the faces, so that the pile is one
//! heap and not a road. The last slab of each is one rise under the ledge it
//! leads to, so the ledge is the last step; the footing (`y` 36) runs 25 m
//! east to the landing and the wreck.
//!
//! **Level data, nothing in the snapshot**: every slab is a
//! [`Shape::Turned`] block (a rectangle turned a few degrees, so the pile is
//! not ruled), sunk 0.6 m into what it stands on (the plain's
//! height is the land's own, the terraces' the way down's, `layout::ledges`).
//! `tests/underfall_scramble.rs` walks the way both ways with the real Novice;
//! `tests/underfall_hang.rs` walks bodies off the tiers round it and finds
//! none left hanging from a rim; `crates/play/tests/walk_back_up.rs` asks
//! `goto` for it.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;
use crate::valley::land::Land;

/// One slab of fallen rock: where its middle is (map centimetres), the height
/// of what it stands on (`None` where that is the plain, the land's own), the
/// height of its top, its half length along its turn and its half width
/// across it, and the turn, in thousandths of a turn from +x.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub x: i32,
    pub z: i32,
    pub on: Option<i32>,
    pub top: i32,
    pub half: i32,
    pub wide: i32,
    pub yaw: i32,
}

const fn b(x: i32, z: i32, on: Option<i32>, top: i32, half: i32, wide: i32, yaw: i32) -> Slab {
    Slab {
        x,
        z,
        on,
        top,
        half,
        wide,
        yaw,
    }
}

/// **The sixteen slabs**, in the order they are climbed: the plain's
/// scramble (to the third terrace, `y` 9), the third's (to the second, 18),
/// the second's (to the first, 27) and the first's (to the footing, 36).
pub const SLABS: [Slab; 16] = [
    // The plain to the third terrace: west, along the face at z 70, from a
    // broad foot on the line a walker takes from the basin to the wreck
    // (x -34): the first slab is 5 m across, so that it is within a walker's
    // reach from the line and from 10 m west of it.
    b(-4400, 7075, None, 260, 250, 215, 6),
    b(-4750, 7000, None, 420, 185, 225, -9),
    b(-5100, 6950, None, 580, 185, 215, 12),
    b(-5450, 6875, None, 740, 185, 215, -5),
    // The third to the second: back east, along the face at z 57 to 62.
    b(-5700, 5675, Some(900), 1080, 185, 225, 8),
    b(-5350, 5725, Some(900), 1260, 185, 215, -9),
    b(-5000, 5925, Some(900), 1440, 185, 215, 12),
    b(-4650, 6100, Some(900), 1620, 185, 225, -5),
    // The second to the first: west again, along the face at z 45 to 48
    // (the boulder on the second terrace at x -45..-41 is left alone).
    b(-4800, 4825, Some(1800), 1980, 185, 215, 8),
    b(-5150, 4550, Some(1800), 2160, 185, 215, 6),
    b(-5500, 4525, Some(1800), 2340, 185, 225, 12),
    b(-5850, 4625, Some(1800), 2520, 185, 215, -5),
    // The first to the footing: east, along the face at z 33 to 37, to the
    // footing 13 m west of the wreck.
    b(-6000, 3675, Some(2700), 2880, 185, 215, 8),
    b(-5650, 3600, Some(2700), 3060, 185, 225, 6),
    b(-5300, 3400, Some(2700), 3240, 185, 215, -9),
    b(-4950, 3550, Some(2700), 3420, 185, 215, -5),
];

fn c(v: i32) -> Fx {
    crate::arena::cm(v)
}

/// A slab as a solid on the land.
pub fn solid(land: &Land, k: &Slab) -> Solid {
    let floor = match k.on {
        Some(y) => y,
        None => (land.height(c(k.x), c(k.z)).raw() as i64 * 100 / 65536) as i32,
    };
    Solid::turned(
        c(k.x),
        c(k.z),
        c(floor - 60),
        c(k.top),
        c(k.half),
        c(k.wide),
        Fx::ratio(k.yaw, 1000),
        Material::Rock,
    )
}

/// **Every slab of the way back up.**
pub fn solids(land: &Land) -> Vec<Solid> {
    SLABS.iter().map(|k| solid(land, k)).collect()
}

/// **Put them on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend(solids(land));
}
