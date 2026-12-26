//! **The yard of targets** (`crate::targets`): the stand-in ground every
//! challenge course is run on, 60 m by 30 m, until the Underfall's own yard
//! is built -- which replaces this file and nothing else.
//!
//! All courses share the same furniture; a course is only the targets it
//! stands among it: two walls to break sight, a top at 1.5 m, one at 3 m and
//! one at 5 m, a post 8 m high, and a shallow ditch across the lane (the
//! floor's relief, `arena::relief`).
//!
//! Level data, as an arena's table always is, in centimetres.

use super::rim::Rim;
use super::{Arena, ArenaId, Bounds, Mark, Material, Solid, Spawns};

use Material::{Ground, Rock, Stone, Wood};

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
    rim: Some(Rim::new(
        (-3100, 3100),
        (-1600, 1600),
        [150, 150, 150, 150],
        400,
    )),
};

const SOLIDS: [Solid; 10] = [
    // The edge.
    Solid::cm([-3100, 0, -1600], [-3000, 150, 1600], Stone),
    Solid::cm([3000, 0, -1600], [3100, 150, 1600], Stone),
    Solid::cm([-3100, 0, -1600], [3100, 150, -1500], Stone),
    Solid::cm([-3100, 0, 1500], [3100, 150, 1600], Stone),
    // Two walls that break sight.
    Solid::cm([-500, 0, -1100], [-440, 250, -450], Stone),
    Solid::cm([900, 0, 450], [960, 250, 1100], Stone),
    // The three tops: 1.5 m, 3 m and 5 m.
    Solid::cm([-1100, 0, 600], [-700, 150, 1000], Rock),
    Solid::cm([100, 0, -1100], [500, 300, -700], Rock),
    Solid::cm([1700, 0, -900], [2100, 500, -500], Rock),
    // The post.
    Solid::cm([1370, 0, 570], [1430, 800, 630], Wood),
];
