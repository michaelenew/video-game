//! **The yard of targets** (`crate::targets`): the stand-in ground every
//! challenge course is run on, 60 m by 30 m, until the Underfall's own yard
//! is built -- which replaces this file and nothing else.
//!
//! **It is the middle of the hunters' camp** (`crate::harrow`): the yard is
//! the one place of that map with its own floor, and the camp, the city's
//! wall and the valley round them are the map's. What is here is the yard
//! alone, from [`ROWS`].
//!
//! All courses share the same furniture; a course is only the targets it
//! stands among it: two walls to break sight, a top at 1.5 m, one at 3 m and
//! one at 5 m, a post 8 m high, and a shallow ditch across the lane (the
//! floor's relief, `arena::relief`).
//!
//! Level data, as an arena's table always is, in centimetres.

use super::{Arena, ArenaId, Bounds, Mark, Material, Solid, Spawns};
use crate::harrow::{Kind, Row};

use Material::{Ground, Rock, Wood};

pub static ARENA: Arena = Arena {
    id: ArenaId::YARD,
    name: "Yard",
    creature: None,
    bounds: Bounds::cm((-3100, 3100), (-1600, 1600)),
    floor: Ground,
    regions: &[],
    solids: &SOLIDS,
    spawns: Spawns {
        versus: [
            Mark::cm(-2300, 0, (0, 0)),
            // A watcher, out of the runner's way behind the start.
            Mark::cm(-2800, 1100, (0, 0)),
        ],
        hunt: None,
    },
    sites: &[],
    rim: None,
};

/// **The yard's own things**, each with what it is. Its fence is the map's
/// (`crate::harrow::fence`).
pub const ROWS: [Row; 10] = [
    // Two walls that break sight.
    Row::cm(Kind::Screen, [-500, 0, -1100], [-440, 250, -450], Wood),
    Row::cm(Kind::Screen, [900, 0, 450], [960, 250, 1100], Wood),
    // The three tops: 1.5 m, 3 m and 5 m.
    Row::cm(Kind::Top, [-1100, 0, 600], [-700, 150, 1000], Rock),
    Row::cm(Kind::Top, [100, 0, -1100], [500, 300, -700], Rock),
    Row::cm(Kind::Top, [1700, 0, -900], [2100, 500, -500], Rock),
    // The high top: a tower 28 m high and 5.5 m square in the north-east
    // corner, which no other course crosses, with the structure jump's start
    // two metres from its foot. Only the double stone jump's good timing lifts
    // the Elementalist above it (`structure_ceilings`, hunt).
    Row::cm(Kind::Top, [2400, 0, 1000], [2950, 2800, 1550], Rock),
    // The post.
    Row::cm(Kind::Post, [1370, 0, 570], [1430, 800, 630], Wood),
    // The time board, on two posts, read from the camp.
    Row::cm(
        Kind::BoardPost,
        [-2960, 0, -1240],
        [-2940, 140, -1220],
        Wood,
    ),
    Row::cm(Kind::BoardPost, [-2960, 0, -930], [-2940, 140, -910], Wood),
    Row::cm(Kind::Board, [-2960, 140, -1250], [-2940, 320, -900], Wood),
];

const SOLIDS: [Solid; ROWS.len()] = {
    let mut out = [ROWS[0].solid(); ROWS.len()];
    let mut i = 1;
    while i < ROWS.len() {
        out[i] = ROWS[i].solid();
        i += 1;
    }
    out
};
