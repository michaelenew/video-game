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
//! **Four scrambles of five boulders**, one against each face, each a stair of
//! rises of 1.6 m (the plain's face is eight metres) or 1.8 m (the terraces',
//! nine), against a Novice's tier of 3.0 -- so a Novice climbs it with a plain
//! hop and no run-up, and so does the grid's -- and each boulder's top three
//! metres across or more. The four go back and forth up the same twelve
//! metres of the faces: the first east, the second west, and so on, so that the
//! pile is one heap and not a road, and each ends on the next ledge a hand's
//! breadth into it. The last stands on the footing, `y` 36, which runs 25 m
//! east to the landing and the wreck.
//!
//! **Level data, nothing in the snapshot**: every boulder is a
//! [`Shape::Round`] frustum, sunk 0.6 m into what it stands on (the plain's
//! height is the land's own, the terraces' the way down's, `layout::ledges`).
//! `tests/underfall_scramble.rs` walks the way both ways with the real Novice;
//! `tests/underfall_hang.rs` walks bodies off the tiers round it and finds
//! none left hanging from a rim; `crates/play/tests/walk_back_up.rs` asks
//! `goto` for it.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;
use crate::valley::land::Land;

/// One boulder: where it stands (map centimetres), the height of what it
/// stands on (`None` where that is the plain, the land's own), the height of
/// its top, its foot's radius and the radius of its top.
#[derive(Clone, Copy, Debug)]
pub struct Boulder {
    pub x: i32,
    pub z: i32,
    pub on: Option<i32>,
    pub top: i32,
    pub foot: i32,
    pub crown: i32,
}

const fn b(x: i32, z: i32, on: Option<i32>, top: i32, foot: i32, crown: i32) -> Boulder {
    Boulder {
        x,
        z,
        on,
        top,
        foot,
        crown,
    }
}

/// **The twenty boulders**, in the order they are climbed: the plain's
/// scramble (to the third terrace, `y` 9), the third's (to the second, 18),
/// the second's (to the first, 27) and the first's (to the footing, 36).
pub const BOULDERS: [Boulder; 20] = [
    // The plain to the third terrace: east, along the face at z 65.
    b(-7200, 6700, None, 260, 245, 190),
    b(-6990, 6690, None, 420, 235, 195),
    b(-6780, 6670, None, 580, 250, 185),
    b(-6570, 6640, None, 740, 240, 190),
    b(-6360, 6620, None, 900, 245, 190),
    // The third to the second: back west, along the face at z 54.
    b(-6360, 5700, Some(900), 1080, 245, 190),
    b(-6570, 5680, Some(900), 1260, 235, 195),
    b(-6780, 5640, Some(900), 1440, 250, 185),
    b(-6990, 5600, Some(900), 1620, 240, 190),
    b(-7200, 5460, Some(900), 1800, 245, 190),
    // The second to the first: east again, along the face at z 44.
    b(-7200, 4640, Some(1800), 1980, 245, 190),
    b(-6990, 4620, Some(1800), 2160, 235, 195),
    b(-6780, 4580, Some(1800), 2340, 250, 185),
    b(-6570, 4540, Some(1800), 2520, 240, 190),
    b(-6360, 4490, Some(1800), 2700, 245, 190),
    // The first to the footing: west, along the face at z 33.
    b(-6360, 3580, Some(2700), 2880, 245, 190),
    b(-6570, 3560, Some(2700), 3060, 235, 195),
    b(-6780, 3540, Some(2700), 3240, 250, 185),
    b(-6990, 3500, Some(2700), 3420, 240, 190),
    b(-7200, 3380, Some(2700), 3600, 245, 190),
];

fn c(v: i32) -> Fx {
    crate::arena::cm(v)
}

/// A boulder as a solid on the land.
pub fn solid(land: &Land, k: &Boulder) -> Solid {
    let floor = match k.on {
        Some(y) => y,
        None => (land.height(c(k.x), c(k.z)).raw() as i64 * 100 / 65536) as i32,
    };
    Solid::round(
        c(k.x),
        c(k.z),
        c(floor - 60),
        c(k.top),
        c(k.foot),
        c(k.crown),
        Material::Rock,
    )
}

/// **Every boulder of the way back up.**
pub fn solids(land: &Land) -> Vec<Solid> {
    BOULDERS.iter().map(|k| solid(land, k)).collect()
}

/// **Put them on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend(solids(land));
}
