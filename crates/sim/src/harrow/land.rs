//! **The camp's land**: a floor made of a few wide ways, the mountains that
//! rise off their edges ([`crate::valley::land::rise`]), the stream and its
//! fall, the road over the western saddle, and a few mounds. Centimetres.

use crate::fixed::Fx;
use crate::valley::land::{Land, Mound, Pad, Point, Way, at, mound, ridge};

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

/// A narrow neck for the drove road, then two lobes round a tongue of rock.
/// The southern lobe follows the water out to the foot of the western hills.
pub const PASTURE: [(i32, i32, i32); 5] = [
    (-12300, 3800, 3600),
    (-16500, 4900, 3500),
    (-21800, 5300, 5900),
    (-26000, 3800, 3700),
    (-25900, 11000, 3100),
];

/// **The country beyond the ridges**, a ring of points each this wide
/// ([`OUTER_HALF`]), low: the ridge's crest is where its rise meets the
/// floor's, so the gap between the two is its height -- wide behind the city
/// and at the wall's ends, narrow east and south where the start line looks,
/// with a saddle, and uneven everywhere. Wide enough that nothing past it
/// stands in the sky. It is not walked: the edge closes it.
pub const OUTER: [(i32, i32); 19] = [
    (42333, -29042),
    (42755, -16082),
    (42956, -5927),
    (42720, 2000),
    (43728, 11720),
    (37388, 20367),
    (34551, 28556),
    (27984, 35300),
    (17586, 38837),
    (8112, 42558),
    (-2000, 41200),
    (-12612, 46300),
    (-21905, 49200),
    (-36300, 50900),
    (-49900, 41800),
    (-64800, 23600),
    (-66200, 2000),
    (-61700, -11026),
    (-48142, -24640),
];
pub const OUTER_HALF: i32 = 27000;
const OUTER_UP: i32 = 200;

/// A built road in camp. Let the ruts follow the hillside beyond it.
/// Extending the fill over the saddle would cut steep banks through the herd.
const BED: [(i32, i32, i32, i32); 4] = [
    (-6200, -4400, FLOOR, 500),
    (-6200, 2400, FLOOR, 400),
    (-7000, 3800, FLOOR, 400),
    (-9600, 4200, FLOOR, 400),
];

const TO_SADDLE: [(i32, i32); 3] = [(-13000, 5200), (-15800, 5600), (-17800, 5800)];

/// The cart route in centimetres. Beyond the saddle, descend left
/// and follow the bank to the wide shallows. Leave the herd a wide berth.
pub const TO_WATER: [(i32, i32); 6] = [
    (-18400, 7050),
    (-18700, 8110),
    (-19700, 9100),
    (-21900, 9850),
    (-23700, 10850),
    (-24700, 11650),
];

/// **The through road** (the owner, 2027-01-02: "walk past all the things they
/// cannot yet do"; `docs/design/plans/camp-before-the-hunt.md`), from the east
/// rise where a first crossing arrives, west along the south side of the
/// Span's site (its deck will stand at z -24 to -28 over x -4 to 51, so the
/// road keeps 4.5 m off it and nothing is built north of it here), past the
/// yard's north-west corner and open mouth, north of the fire, through the
/// tents by the veterans' marks, and onto the camp road at [`SPUR`]'s foot.
/// It is land, not boxes: a packed-earth surface and ruts laid on the ground
/// as it is ([`surface`]), with no bed cut under it ([`BED`]).
pub const EAST: [(i32, i32); 8] = [
    (8600, -1700),
    (5100, -1950),
    (-400, -1950),
    (-3200, -1950),
    (-3300, -200),
    (-4600, -700),
    (-5700, -800),
    (-6200, -800),
];

/// The camp road's spur north to the gate: a drawn branch, not walked from
/// the arrival.
pub const SPUR: [(i32, i32); 2] = [(-6200, -4400), (-6200, -800)];

/// **The hunt road**: the camp road's bend and the road west to the saddle
/// and the water. The lit way runs along it and nowhere else
/// ([`super::way`]): no stake stands in the camp.
pub fn hunt_road() -> impl Iterator<Item = (i32, i32)> {
    BED[1..]
        .iter()
        .map(|&(x, z, ..)| (x, z))
        .chain(TO_SADDLE)
        .chain(TO_WATER)
}

/// **The road, whole**: from the east rise through the camp to the bend, and
/// on to the saddle. What the ruts and the surface follow.
pub fn road() -> impl Iterator<Item = (i32, i32)> {
    EAST.into_iter().chain(hunt_road())
}

/// Walkable land outside the yard. The camp and wheel tracks are packed
/// earth. Follow the same bends as the drawn ruts even beyond the roadbed.
pub(crate) fn surface(at: crate::math::V3) -> crate::arena::Material {
    use crate::arena::{Material, cm};
    use crate::math::{V3, flat_segment_gap};

    if (cm(LEVEL.0)..=cm(LEVEL.2)).contains(&at.x) && (cm(LEVEL.1)..=cm(LEVEL.3)).contains(&at.z) {
        return Material::Ground;
    }
    let near = |line: &mut dyn Iterator<Item = (i32, i32)>| {
        let mut points = line.map(|(x, z)| V3::new(cm(x), Fx::ZERO, cm(z)));
        let mut last = points.next().expect("a road has a start");
        for next in points {
            if flat_segment_gap(at, last, next) < crate::valley::land::PATH_HALF {
                return true;
            }
            last = next;
        }
        false
    };
    if near(&mut road()) || near(&mut SPUR.into_iter()) {
        return Material::Ground;
    }
    Material::Grass
}

/// **The stream**, from the fall's foot out west under the trees: its bed,
/// `(x, z, y, half)`, falling all the way. Water [`STREAM_DEPTH`] deep.
pub const STREAM: [(i32, i32, i32, i32); 11] = [
    (5600, 7200, -450, 500),
    (3500, 7000, -460, 500),
    (0, 7400, -470, 400),
    (-5000, 6600, -480, 500),
    (-10000, 7000, -500, 400),
    (-15000, 7800, -520, 400),
    (-16400, 8900, -540, 400),
    (-18500, 9900, -560, 500),
    (-21900, 11300, -580, 460),
    (-25200, 12300, -610, 750),
    (-30600, 11200, -630, 480),
];
pub const STREAM_DEPTH: i32 = 60;
/// How deep the fall's water lies: thin, so it keeps to its gully.
pub const FALL_DEPTH: i32 = 15;
/// **The fall**, out of the ridge to the right of the targets as the start
/// line sees them: steeper than a body swims.
pub const FALL: [(i32, i32, i32, i32); 4] = [
    (5600, 7200, -450, 300),
    (6300, 7900, -400, 150),
    (6700, 8500, 550, 100),
    (7600, 9600, 1000, 100),
];
/// The dry hollow the stream lies in: what makes the field fall gently to it.
pub const SHORE: [(i32, i32, i32, i32); 6] = [
    (-20000, 9850, -240, 540),
    (-17000, 7830, -225, 540),
    (-15000, 6790, -225, 540),
    (-13000, 6600, -300, 800),
    (0, 6000, -300, 1000),
    (5000, 6200, -300, 600),
];

/// **The mounds**: soft rises in the field and the green hills between the
/// yard and the ridges (all walkable), and the uneven
/// ground between the yard's fence and the wall's foot.
pub const MOUNDS: [Mound; 20] = [
    // A low swell in the pasture and the saddle below the watch.
    mound(-21100, 6300, 2200, 100),
    ridge((-13500, 5150), (-17700, 5950), (1920, 2400), (190, 400)),
    ridge((-15100, 1400), (-16800, 4950), (4200, 3200), (1480, 850)),
    mound(-18500, 1200, 3200, 680),
    mound(-26100, 1800, 4000, 740),
    mound(-24800, 7600, 2200, 320),
    mound(-23100, 9200, 1800, 190),
    mound(7200, 3000, 3400, 550),
    mound(7200, -800, 2600, 450),
    mound(-6000, 9800, 2800, 600),
    mound(1500, 10000, 2600, 650),
    mound(-11000, 8500, 2500, 500),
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
            floor(&PASTURE),
            way(
                OUTER
                    .iter()
                    .map(|&(x, z)| at(x, z, OUTER_UP, OUTER_HALF))
                    .collect(),
                false,
                None,
            ),
            bed(&BED, true, None),
            bed(&SHORE, false, None),
            bed(&STREAM, false, Some(STREAM_DEPTH)),
            bed(&FALL, false, Some(FALL_DEPTH)),
        ],
        vec![level],
        &MOUNDS,
    )
}
