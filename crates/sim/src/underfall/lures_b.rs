//! **Lures, round 1, ideator B** (`docs/world/lures-brief.md`, `docs/world/lures.md`
//! rows `B1`..`B3`): three throwaway pulls laid in the Underfall together, each
//! a pull seen from a distance, something in the way and something got at once.
//! Stand-in shapes, a few hours each; **a cut is a row, and the build is deleted
//! with it** (delete this module, its `pub mod` line and its one call in
//! [`super::plan`], and its test file).
//!
//! - **B1, the Spring** (the small fall, up beside it and behind it). A knoll
//!   of rock on the plain south-east of the carcass, seen from the way
//!   down with a white sheet pouring off its front, seven metres, onto the
//!   plain. **Behind the sheet is a gallery** under the knoll's overhang, five
//!   metres high and six deep, open at both ends beside the sheet; and **up
//!   beside it** three rough steps climb the knoll's east end to its top, the
//!   spring's own place, seven metres over the plain (every edge of it is a
//!   free fall). Not on the way down: the way down's edges are held to their
//!   catch (`tests/underfall_catch.rs`) and this adds none.
//! - **B2, the Spire** (up there, and the great fall). On the rent's east side,
//!   where the lid's edge bites in, a tower of rock stands in the lake
//!   with a car on it. The car goes from the quay to the top of the lid, 190 m
//!   up, and back; one steps off it on to the lid's top, beside the rent, with
//!   the whole basin under it and the great fall's notch across the rent to
//!   walk to ([`BRINK`]).
//! - **B3, the Cairns** (out there). Five cairns across the east shore from the
//!   Spring, each in sight of the next and of the one before, taller as they
//!   go, the last at the quay of B2: a way across the empty shore that ends
//!   where something can be done.
//!
//! **Nothing here is in the snapshot**: solids and drifts are data on the map
//! ([`put`], from [`super::plan`]), where a fighter is when it reaches a
//! pull is [`reached`], a pure function of a position. Outlines are natural:
//! [`blob`] gives each rock its own lumps, and [`super::crag::slices`] tiles
//! the collision to them.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::drift::Drift;
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::Land;

use super::crag::{self, Crag};
use super::layout::SHELF_TOP;

/// **A stand-in cue**: the pull a walker got to, for a play log to report as
/// "reached" (`reached`). Where, in map metres (`y` the standing height), and
/// how near counts.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub id: &'static str,
    pub what: &'static str,
    pub at: (i32, i32, i32),
    pub radius: i32,
}

/// **The brink**: the lid's top over the great fall's notch, where the water
/// goes over -- the sight B2 pays with once it is climbed to.
pub const BRINK: (i32, i32, i32) = (0, SHELF_TOP, 592);

/// The cairns of B3, `(x, z, height)` in metres, from the Spring to the quay.
/// No two the same distance apart; each is in sight of the next.
pub const CAIRNS: [(i32, i32, i32); 5] = [
    (84, 140, 3),
    (101, 190, 4),
    (121, 240, 3),
    (127, 276, 4),
    (112, 297, 5),
];

/// The Spring's middle: its sheet is `z` 97 in front of it, its mass behind.
pub const SPRING: (i32, i32) = (70, 102);

/// The spire's quay: the lake-side centre of the foot of B2.
pub const QUAY: (i32, i32) = (108, 321);

/// Every cue, in the order the bits of [`reached`] go.
pub const CUES: [Cue; 11] = [
    Cue {
        id: "B1",
        what: "in the gallery behind the small fall",
        at: (SPRING.0, 1, 101),
        radius: 3,
    },
    Cue {
        id: "B1.top",
        what: "on the Spring's top, beside where the water comes over",
        at: (SPRING.0, 8, 104),
        radius: 4,
    },
    Cue {
        id: "B3.1",
        what: "the first cairn",
        at: (CAIRNS[0].0, 1, CAIRNS[0].1),
        radius: 6,
    },
    Cue {
        id: "B3.2",
        what: "the second cairn",
        at: (CAIRNS[1].0, 1, CAIRNS[1].1),
        radius: 6,
    },
    Cue {
        id: "B3.3",
        what: "the third cairn",
        at: (CAIRNS[2].0, 1, CAIRNS[2].1),
        radius: 6,
    },
    Cue {
        id: "B3.4",
        what: "the fourth cairn",
        at: (CAIRNS[3].0, 1, CAIRNS[3].1),
        radius: 6,
    },
    Cue {
        id: "B3.5",
        what: "the last cairn, at the quay",
        at: (CAIRNS[4].0, 1, CAIRNS[4].1),
        radius: 6,
    },
    Cue {
        id: "B2.foot",
        what: "on the quay at the spire's foot",
        at: (101, 0, 317),
        radius: 5,
    },
    Cue {
        id: "B2.top",
        what: "on the lid, off the car",
        at: (117, SHELF_TOP, 317),
        radius: 5,
    },
    Cue {
        id: "B2.rim",
        what: "on the lid at the rent's far side, over the small fall",
        at: (95, SHELF_TOP, 560),
        radius: 12,
    },
    Cue {
        id: "B2.brink",
        what: "at the brink of the great fall",
        at: BRINK,
        radius: 14,
    },
];

/// **Which cues a fighter at a map point has reached**, as a bit for each of
/// [`CUES`]. Horizontal distance inside the radius, and within six metres of
/// its height (the lid and the plain are not the same place).
pub fn reached(p: V3) -> u16 {
    let (x, y, z) = (p.x.raw() >> 16, p.y.raw() >> 16, p.z.raw() >> 16);
    let mut out = 0;
    for (k, c) in CUES.iter().enumerate() {
        let (dx, dz) = (x - c.at.0, z - c.at.2);
        if dx * dx + dz * dz <= c.radius * c.radius && (y - c.at.1).abs() <= 6 {
            out |= 1 << k;
        }
    }
    out
}

// ------------------------------------------------------------ the rocks

/// The sixteen directions a lump's outline goes out in, thousandths.
const UNIT: [(i32, i32); 16] = [
    (1000, 0),
    (924, 383),
    (707, 707),
    (383, 924),
    (0, 1000),
    (-383, 924),
    (-707, 707),
    (-924, 383),
    (-1000, 0),
    (-924, -383),
    (-707, -707),
    (-383, -924),
    (0, -1000),
    (383, -924),
    (707, -707),
    (924, -383),
];

fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// **A lump's outline**, centimetres, a closed loop round `(cx, cz)` of radii
/// `rx` and `rz`: each of eight or sixteen points pulled in by up to `wobble` percent, a
/// different amount in each, so that no two lumps and no two sides of one are
/// alike.
pub fn blob(
    cx: i32,
    cz: i32,
    rx: i32,
    rz: i32,
    seed: u32,
    wobble: i32,
    sides: usize,
) -> Vec<(i32, i32)> {
    UNIT.iter()
        .step_by(16 / sides)
        .enumerate()
        .map(|(k, &(ux, uz))| {
            let pull = (mix(seed, k as u32) % (wobble as u32 + 1)) as i32;
            let r = 100 - pull;
            (
                cx + (rx as i64 * ux as i64 * r as i64 / 100_000) as i32,
                cz + (rz as i64 * uz as i64 * r as i64 / 100_000) as i32,
            )
        })
        .collect()
}

/// A crag of a lump, its outline kept for good (built once).
fn lump(
    name: &'static str,
    outline: Vec<(i32, i32)>,
    bottom: i32,
    top: i32,
    lean: i32,
    ends: i32,
) -> Crag {
    Crag {
        name,
        bottom,
        top,
        lean,
        ends,
        step: 300,
        outline: Box::leak(outline.into_boxed_slice()),
    }
}

fn metres(v: i32) -> Fx {
    Fx::from_int(v)
}

/// The ground under a point, to the nearest whole metre.
fn ground(land: &Land, x: i32, z: i32) -> i32 {
    (land.height(metres(x), metres(z)).raw() + (1 << 15)) >> 16
}

/// **B1's boxes**, map centimetres: the knoll's back, the roof over the gallery,
/// the three steps and the sheet.
///
/// The ground is the plain's (about 1 m). The back mass and the roof are
/// each a lump to eight metres; the roof's underside is at six, so the
/// gallery under it is five metres high (the camera is not pressed) and six
/// deep between the mass and the sheet; the sheet is four and a half across
/// and the roof fourteen, so the gallery is open round it at both ends.
/// A water box taller than it is broad is drawn as a fall. **No edge here is
/// higher than seven metres**, and nothing is on the way down.
fn b1(land: &Land) -> Vec<Solid> {
    let (x, z) = SPRING;
    let g = ground(land, x, z);
    let mut out = Vec::new();
    let mass = lump(
        "the spring's back",
        blob(x * 100, (z + 6) * 100, 850, 450, 71, 16, 8),
        g - 1,
        g + 7,
        0,
        0,
    );
    let roof = lump(
        "the spring's roof",
        blob(x * 100, z * 100, 720, 440, 73, 14, 8),
        g + 5,
        g + 7,
        0,
        20,
    );
    // The steps up the east end: three, each two to two and a half metres.
    let step1 = lump(
        "a step",
        blob((x + 13) * 100, (z + 3) * 100, 210, 200, 77, 20, 8),
        g - 1,
        g + 2,
        0,
        0,
    );
    let step2 = lump(
        "a step",
        blob((x + 10) * 100, (z + 6) * 100, 240, 220, 79, 20, 8),
        g - 1,
        g + 4,
        0,
        0,
    );
    for c in [&mass, &roof, &step1, &step2] {
        out.extend(crag::slices(c));
    }
    // The sheet off the roof's lip, in front of its middle: seven metres.
    out.push(Solid::cm(
        [x * 100 - 230, g * 100 - 50, (z - 5) * 100 - 20],
        [x * 100 + 230, (g + 7) * 100, (z - 5) * 100 + 80],
        Material::Water,
    ));
    out
}

/// **The Spire**, its quay, the bridge from its car to the lid and the car.
///
/// The quay is a low lump of rock in the shallows, its top at the lake's surface; the
/// tower stands on its north end, and the car's deck is at its foot six metres
/// off the tower's south face, a quarter of a metre over the quay.
fn b2() -> (Vec<Solid>, Vec<Drift>) {
    let mut out = Vec::new();
    let quay = lump(
        "the spire's quay",
        blob(QUAY.0 * 100, QUAY.1 * 100, 950, 1200, 31, 14, 16),
        -3,
        0,
        0,
        0,
    );
    // The tower the car climbs beside: free-standing in the rent, a hundred and
    // sixty metres of rock that narrows to a crown.
    let tower = lump(
        "the spire",
        blob(QUAY.0 * 100, QUAY.1 * 100 + 600, 520, 500, 47, 18, 8),
        -3,
        160,
        120,
        150,
    );
    out.extend(crag::slices(&quay));
    out.extend(crag::slices(&tower));
    // The bridge from the car's top stop to the lid: its far end is in the
    // lid, its near end a metre off the car.
    out.push(bridge());
    // The car: six metres square, a metre thick, standing on the quay with
    // its top a quarter of a metre over it, up to the lid's top and back.
    let car = Drift {
        solid: Solid::cm(
            [10650, -75, CAR_Z.0 * 100],
            [11250, 25, CAR_Z.1 * 100],
            Material::Wood,
        ),
        travel: V3::new(Fx::ZERO, Fx::ratio(SHELF_TOP * 100 - 25, 100), Fx::ZERO),
        wait: 600,
        go: 600,
        stay: 300,
        back: 420,
        phase: 0,
    };
    (out, vec![car])
}

/// The car's deck, in `z` metres.
pub const CAR_Z: (i32, i32) = (314, 320);

/// **The bridge** from the car's head to the lid, a flat slab, its top the
/// lid's.
pub fn bridge() -> Solid {
    Solid::cm(
        [11250, SHELF_TOP * 100 - 100, CAR_Z.0 * 100],
        [11750, SHELF_TOP * 100, CAR_Z.1 * 100],
        Material::Rock,
    )
}

/// **The cairns**: two lumps each, a wide one and a narrower, off-centre one on
/// it, on the ground where it stands.
fn b3(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    for (k, &(x, z, h)) in CAIRNS.iter().enumerate() {
        let g = ground(land, x, z);
        let seed = 91 + k as u32 * 7;
        let wide = 210 + (mix(seed, 99) % 80) as i32;
        let deep = 200 + (mix(seed, 98) % 80) as i32;
        let low = (h * 55 + 99) / 100 + 1;
        let base = lump(
            "a cairn",
            blob(x * 100, z * 100, wide, deep, seed, 22, 8),
            g - 1,
            g + low,
            40,
            60,
        );
        let off = (mix(seed, 3) % 61) as i32 - 30;
        let cap = lump(
            "a cairn's cap",
            blob(
                x * 100 + off,
                z * 100 - off / 2,
                wide * 6 / 10,
                deep * 6 / 10,
                seed + 1,
                22,
                8,
            ),
            g + low,
            g + h,
            30,
            30,
        );
        out.extend(crag::slices(&base));
        out.extend(crag::slices(&cap));
    }
    out
}

/// What is built, once.
struct Built {
    solids: Vec<Solid>,
    drifts: Vec<Drift>,
}

fn built(land: &Land) -> &'static Built {
    static BUILT: std::sync::OnceLock<Built> = std::sync::OnceLock::new();
    BUILT.get_or_init(|| {
        let mut solids = b1(land);
        let (s, drifts) = b2();
        solids.extend(s);
        solids.extend(b3(land));
        Built { solids, drifts }
    })
}

/// **Every box of these lures**, map coordinates.
pub fn solids(land: &Land) -> &'static [Solid] {
    &built(land).solids
}

/// **The car of B2.**
pub fn drifts(land: &Land) -> &'static [Drift] {
    &built(land).drifts
}

/// **Put the lures on the plan** (the one call from [`super::plan`]).
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend_from_slice(solids(land));
    plan.drifts.extend_from_slice(drifts(land));
}
