//! **The camp's land**: a floor made of a few wide ways, the mountains that
//! rise off their edges ([`crate::valley::land::rise`]), the stream and its
//! fall, the road over the western saddle, and a few mounds. Centimetres.

use crate::fixed::Fx;
use crate::valley::land::{Land, Mound, Pad, Point, Way, at, mound};

/// The level floor, 1 cm over the yard's so that inside [`LEVEL`] the pad is
/// strictly the lower and no noise lies on it.
const FLOOR: i32 = 1;

/// **The level ground**: the yard, the camp and the forecourt, exactly flat.
/// `(x0, z0, x1, z1)`.
pub const LEVEL: (i32, i32, i32, i32) = (-8400, -3900, 3300, 2600);

/// **The floor's two ways**, `(x, z, half)`: the strip under the city's wall
/// (and behind it, where the city stands) and the field. Where neither is,
/// the ground rises, and that is the ridges.
pub const WALL_STRIP: [(i32, i32, i32); 4] = [
    (-9000, -4000, 2800),
    (-4500, -4000, 3200),
    (1000, -4400, 3000),
    (6000, -5000, 2800),
];
pub const FIELD: [(i32, i32, i32); 4] = [
    (-10000, 2000, 4600),
    (-4000, 2500, 5200),
    (2000, 3000, 5500),
    (5000, 3500, 4200),
];

/// **The road**, from the gate west and over the saddle, `(x, z, y, half)`.
/// Its last forty metres run straight at the doors.
pub const ROAD: [(i32, i32, i32, i32); 9] = [
    (-6200, -4400, FLOOR, 500),
    (-6200, -400, FLOOR, 400),
    (-7200, 1500, FLOOR, 400),
    (-9600, 3800, FLOOR, 400),
    (-13000, 5200, 150, 400),
    (-15800, 5600, 500, 500),
    (-17800, 5800, 800, 500),
    (-20000, 6200, 300, 600),
    (-23000, 6600, 0, 1000),
];

/// **The stream**, from the fall's foot out west under the trees: its bed,
/// `(x, z, y, half)`, falling all the way. Water [`STREAM_DEPTH`] deep.
pub const STREAM: [(i32, i32, i32, i32); 7] = [
    (5600, 7200, -450, 500),
    (3500, 7000, -460, 500),
    (0, 7400, -470, 400),
    (-5000, 6600, -480, 500),
    (-10000, 7000, -500, 400),
    (-15000, 7800, -520, 400),
    (-16400, 8900, -540, 400),
];
pub const STREAM_DEPTH: i32 = 60;
/// **The fall**, out of the ridge to the right of the targets as the start
/// line sees them: steeper than a body swims.
pub const FALL: [(i32, i32, i32, i32); 4] = [
    (5600, 7200, -450, 500),
    (6400, 8000, -400, 400),
    (6900, 8500, 600, 400),
    (7600, 9600, 1000, 300),
];
/// The dry hollow the stream lies in: what makes the field fall gently to it.
pub const SHORE: [(i32, i32, i32, i32); 3] = [
    (-13000, 6600, -300, 800),
    (0, 6000, -300, 1000),
    (5000, 6200, -300, 600),
];

/// **The mounds**: soft rises in the field (all walkable), and the uneven
/// ground between the yard's fence and the wall's foot.
pub const MOUNDS: [Mound; 9] = [
    mound(7000, 4000, 4000, 250),
    mound(-2000, 4800, 3000, 160),
    mound(-10500, -500, 3800, 220),
    mound(8800, -1500, 4500, 400),
    mound(-1800, -2600, 800, 80),
    mound(-200, -2800, 900, -50),
    mound(1400, -2500, 800, 100),
    mound(2800, -2800, 800, -40),
    mound(4200, -2700, 1000, 90),
];

/// The camp's land.
pub fn land() -> Land {
    let way = |points: Vec<Point>, path: bool, water: Option<i32>| Way {
        points,
        path,
        water,
    };
    let floor = |line: &[(i32, i32, i32)]| {
        way(
            line.iter().map(|&(x, z, h)| at(x, z, FLOOR, h)).collect(),
            false,
            None,
        )
    };
    let bed = |line: &[(i32, i32, i32, i32)], path: bool, water: Option<i32>| {
        way(
            line.iter().map(|&(x, z, y, h)| at(x, z, y, h)).collect(),
            path,
            water,
        )
    };
    let cm = |v: i32| Fx::ratio(v, 100);
    let level = Pad {
        lo: (cm(LEVEL.0), cm(LEVEL.1)),
        hi: (cm(LEVEL.2), cm(LEVEL.3)),
        y: Fx::ZERO,
        rim: None,
        door: (cm(LEVEL.0), cm(LEVEL.1)),
        ledge: false,
    };
    Land::raised(
        &[
            floor(&WALL_STRIP),
            floor(&FIELD),
            bed(&ROAD, true, None),
            bed(&SHORE, false, None),
            bed(&STREAM, false, Some(STREAM_DEPTH)),
            bed(&FALL, false, Some(STREAM_DEPTH)),
        ],
        vec![level],
        &MOUNDS,
    )
}
