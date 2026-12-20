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
//! down with the caravan, heaped against the same faces at the west end, 40 m
//! from the heaps under the spawn and 55 m from where you wake, well off the
//! first look (the herd and the fall are ahead; the pile is 60 to 75 m off to
//! the left and under the lip's edge).
//!
//! **Four scrambles of five slabs**, one against each face, each a stair of
//! rises of 1.6 m (the plain's face is eight metres) or 1.8 m (the terraces',
//! nine), 3.5 m apart along the face, so that the climb is about 27 degrees
//! (the camera walks it, `camcheck`: cramped 0.5%) against a Novice's tier of 3.0 -- so a Novice climbs it with a plain
//! hop and no run-up, and so does the grid's -- and each slab's top 3.6 m
//! across or more. The four go back and forth up the same fourteen
//! metres of the faces: the first east, the second west, and so on, so that the
//! pile is one heap and not a road, and each ends on the next ledge a hand's
//! breadth into it. The last stands on the footing, `y` 36, which runs 25 m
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

/// **The twenty slabs**, in the order they are climbed: the plain's
/// scramble (to the third terrace, `y` 9), the third's (to the second, 18),
/// the second's (to the first, 27) and the first's (to the footing, 36).
pub const SLABS: [Slab; 20] = [
    // The plain to the third terrace: east, along the face at z 65.
    b(-7200, 6700, None, 260, 185, 215, 6),
    b(-6850, 6690, None, 420, 180, 230, -9),
    b(-6500, 6670, None, 580, 190, 205, 12),
    b(-6150, 6640, None, 740, 182, 225, -5),
    b(-5800, 6620, None, 900, 186, 220, 8),
    // The third to the second: back west, along the face at z 54.
    b(-5800, 5700, Some(900), 1080, 185, 215, -9),
    b(-6150, 5680, Some(900), 1260, 180, 230, 12),
    b(-6500, 5640, Some(900), 1440, 190, 205, -5),
    b(-6850, 5600, Some(900), 1620, 182, 225, 8),
    b(-7200, 5460, Some(900), 1800, 186, 220, 6),
    // The second to the first: east again, along the face at z 44.
    b(-7200, 4640, Some(1800), 1980, 185, 215, 12),
    b(-6850, 4620, Some(1800), 2160, 180, 230, -5),
    b(-6500, 4580, Some(1800), 2340, 190, 205, 8),
    b(-6150, 4540, Some(1800), 2520, 182, 225, 6),
    b(-5800, 4490, Some(1800), 2700, 186, 220, -9),
    // The first to the footing: west, along the face at z 33.
    b(-5800, 3580, Some(2700), 2880, 185, 215, -5),
    b(-6150, 3560, Some(2700), 3060, 180, 230, 8),
    b(-6500, 3540, Some(2700), 3240, 190, 205, 6),
    b(-6850, 3500, Some(2700), 3420, 182, 225, -9),
    b(-7200, 3380, Some(2700), 3600, 186, 220, 12),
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
