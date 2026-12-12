//! **Lures, round 1, ideator C** (`docs/world/lures-brief.md`, rows `C1`..`C4`
//! in `docs/world/lures.md`): what is *out there* and the small finds between.
//!
//! The owner's words: "I wanted to know what was out there and was
//! disappointed when there was just an empty grassy expanse", and "the world
//! feels quite barren, like there isn't really a reward for exploration". The
//! far plain (`z` 880..1340 under the Shelf, 550 m by 460 m of walkable
//! ground) had nothing on it past the growth table's edge. Four lures, one
//! chain, all stand-ins (stacked rounded rock, pale wood, crystal shards):
//!
//! - **C1 The cairn line** ([`CAIRNS`]): a trail of stacked-stone cairns from
//!   the near shore, out along the lake's east shore and over the far plain.
//!   Every cairn is taller than the one before it, so each is seen from the
//!   last, and each has a small find at its foot ([`FINDS`]): the answer to
//!   "no reward for exploration" is a reward every ninety metres.
//! - **C2 The pale snag** ([`SNAG`]): a bleached dead giant 60 m tall at the
//!   trail's end, seen from the Lip as a pale mark in the dark under the
//!   Shelf. Challenge: a leaning ramp of rubble up its flank, narrow, that
//!   climbs round it. Reward: its nest, 15 m up, with a find and the view.
//! - **C3 The stem stair** ([`STEM`]): a spiral of rock pillars round the
//!   foot of one of the Shelf's stems, each 2.5 m over the last, to a ledge
//!   15 m up where the stem goes on without you. A promise of "up there".
//! - **C4 The jam** ([`JAM`]): a heap of bleached trunks at the great fall's
//!   foot, in the lake, the fall's own wreckage, with a find in it.
//!
//! **Data, and drawn as rock**: every piece is a [`Solid`] made from a table
//! here and added to the map by `layout::parts` (one call), none of it in the
//! snapshot. [`reached`] says whether a point is at a find, which is the
//! play tool's report of a lure got (a stand-in for a reward: nothing in the
//! game pays out yet).

use crate::arena::{Material, Solid, cm};
use crate::fixed::Fx;
use crate::valley::land::Land;

/// **A find**: a small thing at the foot of a lure (a stand-in: a crystal
/// shard, drawn as one), and what to call it when it is reached.
#[derive(Clone, Copy, Debug)]
pub struct Find {
    pub lure: &'static str,
    pub name: &'static str,
    /// Metres on the map.
    pub x: i32,
    pub z: i32,
    /// How high over the ground it stands, metres (the nest is on a ramp).
    pub up: i32,
}

/// How near, in metres on the flat, a body has to be to have got a find, and
/// how far above it at most.
pub const REACH: i32 = 4;

/// The cairn line, metres on the map, in the order it is walked. About 85 m
/// apart, wandering; each stands in the knee-deep shallows or on the plain.
pub const CAIRNS: [(i32, i32); 11] = [
    (150, 300),
    (205, 385),
    (232, 470),
    (240, 560),
    (228, 650),
    (212, 740),
    (158, 832),
    (136, 905),
    (98, 985),
    (70, 1065),
    (48, 1140),
];

/// The pale snag: where its foot stands, in metres, and how tall it is.
pub const SNAG: (i32, i32, i32) = (30, 1185, 60);
/// The stem stair: the stem's middle and its foot's radius (`layout::parts`'
/// fourth stem), metres.
pub const STEM: (i32, i32, i32) = (230, 1300, 46);
/// The jam: the middle of the heap, metres: in the lake under the great fall.
pub const JAM: (i32, i32) = (2, 566);

const CAIRN_NAMES: [&str; 11] = [
    "a blue shard",
    "a ring of old rope-stone",
    "a bone whistle",
    "a green shard",
    "a knot of pale feathers",
    "a stone bowl",
    "a red shard",
    "a comb of horn",
    "a clay bead string",
    "a white shard",
    "a last cairn's heap",
];

/// Where each steps of the snag's ramp go: a count, a rise each (cm) and a
/// run each (cm of arc), and the ring's radius (cm) at the trunk.
const SNAG_STEPS: i32 = 15;
const SNAG_RISE: i32 = 100;
const SNAG_RING: i32 = 700;
/// The stem stair: pillars, the rise each (cm) and the angle apart (degrees).
const STEM_STEPS: i32 = 5;
const STEM_RISE: i32 = 250;

/// **Every find**, the cairns' first.
pub fn finds() -> Vec<Find> {
    let mut out = Vec::new();
    for (i, &(x, z)) in CAIRNS.iter().enumerate() {
        let (dx, dz) = find_offset(i as i32);
        out.push(Find {
            lure: "C1",
            name: CAIRN_NAMES[i],
            x: x + dx,
            z: z + dz,
            up: 0,
        });
    }
    let (sx, sz, _) = SNAG;
    let (nx, nz) = snag_step(SNAG_STEPS - 1);
    out.push(Find {
        lure: "C2",
        name: "the nest hoard",
        x: sx + nx / 100,
        z: sz + nz / 100,
        up: SNAG_STEPS * SNAG_RISE / 100,
    });
    let (px, pz) = stem_pillar(STEM_STEPS);
    out.push(Find {
        lure: "C3",
        name: "the stem ledge's cache",
        x: STEM.0 + px / 100,
        z: STEM.1 + pz / 100,
        up: (STEM_STEPS + 1) * STEM_RISE / 100,
    });
    out.push(Find {
        lure: "C4",
        name: "the jam's lodged shard",
        x: JAM.0 + 2,
        z: JAM.1 - 1,
        up: 3,
    });
    out
}

/// A find stands three metres off its cairn, on the side away from the way
/// on, a little different each time.
fn find_offset(i: i32) -> (i32, i32) {
    (-3 + jitter(1, i, 1), 1 + jitter(2, i, 2))
}

/// **The first find reached by a point** (metres on the map, and how high
/// the body's feet are over the lake): which lure, by id and name, or none.
pub fn reached(x: i32, z: i32, y: i32) -> Option<Find> {
    finds()
        .into_iter()
        .find(|f| (f.x - x).abs() <= REACH && (f.z - z).abs() <= REACH && (y - f.up).abs() <= 4)
}

// ------------------------------------------------------------------ rock

fn mix(seed: u32, a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA6B)
        ^ seed.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// A number in `-range..=range` from a seed and two numbers.
fn jitter(seed: u32, k: i32, range: i32) -> i32 {
    (mix(seed, k, range) % (2 * range as u32 + 1)) as i32 - range
}

/// The ground under a point in centimetres.
fn floor(land: &Land, x: i32, z: i32) -> i32 {
    (land.height(cm(x), cm(z)).raw() as i64 * 100 / 65536) as i32
}

/// **A lumpy stack of rock**: `tiers` rounded slabs on one another from
/// `base` (centimetres) up to `top`, each a little narrower than the last and
/// off to one side by a different amount, so no two cairns are alike and the
/// silhouette is not a cone. Returns the top tier's height.
#[allow(clippy::too_many_arguments)]
fn stack(
    out: &mut Vec<Solid>,
    seed: u32,
    (x, z): (i32, i32),
    r: i32,
    base: i32,
    top: i32,
    tiers: i32,
    material: Material,
) -> Solid {
    let (mut ox, mut oz) = (0, 0);
    let mut last = None;
    for i in 0..tiers {
        let y0 = if i == 0 {
            base - 50
        } else {
            base + (top - base) * i / tiers - 20
        };
        let y1 = base + (top - base) * (i + 1) / tiers;
        let share = 100 - 22 * i / tiers.max(1) * 3 / 2 + jitter(seed, i, 9);
        let rb = (r * share / 100).max(60);
        let rt = (rb * (80 + jitter(seed ^ 7, i, 9)) / 100).max(55);
        ox += jitter(seed ^ 3, i, r / 6);
        oz += jitter(seed ^ 5, i, r / 6);
        // Never off so far that the tier above hangs in the air.
        ox = ox.clamp(-r / 4, r / 4);
        oz = oz.clamp(-r / 4, r / 4);
        let tier = Solid::round(
            cm(x + ox),
            cm(z + oz),
            cm(y0),
            cm(y1),
            cm(rb),
            cm(rt),
            material,
        );
        out.push(tier);
        last = Some(tier);
    }
    last.expect("a stack has a tier")
}

/// A small find: three crystal shards in a cluster, knee high, as a stand-in
/// for what is found (the drawing is the Look lead's).
fn shard(out: &mut Vec<Solid>, land: &Land, seed: u32, x: i32, z: i32, up: i32) {
    for k in 0..3 {
        let (dx, dz) = (jitter(seed, k, 30), jitter(seed ^ 1, k, 30));
        let g = floor(land, x * 100 + dx, z * 100 + dz) + up * 100;
        let r = 14 + jitter(seed ^ 2, k, 5);
        let h = 55 + jitter(seed ^ 4, k, 20);
        out.push(Solid::round(
            cm(x * 100 + dx),
            cm(z * 100 + dz),
            cm(g - 20),
            cm(g + h),
            cm(r),
            cm(r / 3),
            Material::Crystal,
        ));
    }
}

/// How tall cairn `i` is, centimetres: 3.5 m, then ninety centimetres more
/// each, so the one ahead is always bigger than the one behind.
fn cairn_height(i: i32) -> i32 {
    350 + 90 * i
}

/// **Where step `i` of the snag's ramp stands**, centimetres from the
/// trunk's middle: round the trunk from the side facing the Lip,
/// counterclockwise seen from above, two metres of arc a step.
fn snag_step(i: i32) -> (i32, i32) {
    let arc = 200;
    let turns_x1000 = i * arc * 1000 / (2 * 314 * SNAG_RING / 100);
    let a = Fx::ratio(turns_x1000 + 750, 1000);
    let d = crate::math::V3::from_turns(a);
    (
        (d.x.raw() as i64 * SNAG_RING as i64 / 65536) as i32,
        (d.z.raw() as i64 * SNAG_RING as i64 / 65536) as i32,
    )
}

/// **Where pillar `i` of the stem stair stands**, centimetres from the stem's
/// middle: on the ring that touches the stem's flank, six and a half metres of arc
/// apart, climbing round it from the side that faces the Lip.
fn stem_pillar(i: i32) -> (i32, i32) {
    let ring = STEM.2 * 100 + 350;
    let turns_x1000 = i * 650 * 1000 / (2 * 314 * ring / 100) + 750;
    let a = Fx::ratio(turns_x1000, 1000);
    let d = crate::math::V3::from_turns(a);
    (
        (d.x.raw() as i64 * ring as i64 / 65536) as i32,
        (d.z.raw() as i64 * ring as i64 / 65536) as i32,
    )
}

/// **A climb, for the walkers' test**: a spot on the ground to start from and
/// the tops of its steps in order. Hopped one at a time, up, and down again.
#[derive(Clone, Debug)]
pub struct Climb {
    pub lure: &'static str,
    pub start: Solid,
    pub steps: Vec<Solid>,
}

/// A two-metre square of ground at a map point, for a climb to start from.
fn ground_at(land: &Land, x: i32, z: i32) -> Solid {
    let g = floor(land, x, z);
    Solid::cm(
        [x - 100, g - 100, z - 100],
        [x + 100, g, z + 100],
        Material::Grass,
    )
}

/// **All of it**, for `layout::parts`.
pub fn solids(land: &Land) -> Vec<Solid> {
    build(land).0
}

/// The climbs of the snag and the stem, for `tests/lures_c.rs`.
pub fn climbs(land: &Land) -> Vec<Climb> {
    build(land).1
}

fn build(land: &Land) -> (Vec<Solid>, Vec<Climb>) {
    let mut out = Vec::new();
    let mut climbs = Vec::new();
    // C1: the cairns and their finds.
    for (i, &(x, z)) in CAIRNS.iter().enumerate() {
        let i = i as i32;
        let (cx, cz) = (x * 100, z * 100);
        let g = floor(land, cx, cz);
        let r = 150 + 22 * i;
        let _ = stack(
            &mut out,
            0xC1 + i as u32,
            (cx, cz),
            r,
            g,
            g + cairn_height(i),
            4 + i / 4,
            Material::Rock,
        );
        let (dx, dz) = find_offset(i);
        shard(&mut out, land, 0x51 + i as u32, x + dx, z + dz, 0);
    }
    // C2: the snag: the trunk, its crown, the ramp, the nest.
    let (sx, sz, sh) = SNAG;
    let (cx, cz) = (sx * 100, sz * 100);
    let g = floor(land, cx, cz);
    let mut y = g - 50;
    let segments = 8;
    let (mut ox, mut oz) = (0, 0);
    for k in 0..segments {
        let y1 = g + sh * 100 * (k + 1) / segments;
        let r0 = 470 - 340 * k / segments;
        let r1 = 470 - 340 * (k + 1) / segments;
        ox += jitter(0xC2, k, 60);
        oz += jitter(0xC2 + 1, k, 60);
        out.push(Solid::round(
            cm(cx + ox),
            cm(cz + oz),
            cm(y),
            cm(y1),
            cm(r0),
            cm(r1),
            Material::Sand,
        ));
        y = y1 - 30;
    }
    // Two dead arms near the top, turned boxes.
    for (k, yaw) in [(0, 50), (1, 190)] {
        let at = g + sh * 100 * (82 + k * 7) / 100;
        out.push(Solid::turned(
            cm(cx + ox),
            cm(cz + oz),
            cm(at),
            cm(at + 90),
            cm(1100 + jitter(0xC2, k, 200)),
            cm(55),
            Fx::ratio(yaw, 360),
            Material::Sand,
        ));
    }
    // The ramp: pillars one metre higher each, two metres of arc apart.
    let (d0x, d0z) = snag_step(0);
    let mut ramp = Climb {
        lure: "C2",
        // Six metres off the first step, the way it came from: the Lip's side.
        start: ground_at(land, cx + d0x, cz + d0z - 600),
        steps: Vec::new(),
    };
    for i in 0..SNAG_STEPS {
        let (dx, dz) = snag_step(i);
        let (px, pz) = (cx + dx, cz + dz);
        let pg = floor(land, px, pz);
        let top = g + (i + 1) * SNAG_RISE;
        let step = Solid::round(
            cm(px),
            cm(pz),
            cm(pg - 50),
            cm(top),
            cm(200 + jitter(0xC3, i, 15)),
            cm(150 + jitter(0xC3 + 1, i, 12)),
            Material::Rock,
        );
        out.push(step);
        ramp.steps.push(step);
    }
    // The nest: a wider top where the ramp ends, against the trunk.
    let (dx, dz) = snag_step(SNAG_STEPS - 1);
    let top = g + SNAG_STEPS * SNAG_RISE;
    let nest = Solid::round(
        cm(cx + dx),
        cm(cz + dz),
        cm(top - 120),
        cm(top),
        cm(380),
        cm(330),
        Material::Rock,
    );
    out.push(nest);
    ramp.steps.push(nest);
    climbs.push(ramp);
    shard(
        &mut out,
        land,
        0x52,
        sx + dx / 100,
        sz + dz / 100,
        SNAG_STEPS * SNAG_RISE / 100,
    );
    // C3: the stem stair. Its stem is in `layout::parts`; these hug it.
    let (mx, mz, _) = STEM;
    let (mcx, mcz) = (mx * 100, mz * 100);
    let g = floor(land, mcx, mcz);
    let (e0x, e0z) = stem_pillar(0);
    let mut stair = Climb {
        lure: "C3",
        start: ground_at(land, mcx + e0x, mcz + e0z - 800),
        steps: Vec::new(),
    };
    for i in 0..=STEM_STEPS {
        let (dx, dz) = stem_pillar(i);
        let (px, pz) = (mcx + dx, mcz + dz);
        let pg = floor(land, px, pz);
        let top = g + (i + 1) * STEM_RISE;
        let last = i == STEM_STEPS;
        let top_tier = stack(
            &mut out,
            0xC4 + i as u32,
            (px, pz),
            if last { 640 } else { 480 + jitter(0xC4, i, 30) },
            pg,
            top,
            if last { 2 } else { 1 },
            Material::Rock,
        );
        stair.steps.push(top_tier);
    }
    climbs.push(stair);
    let (dx, dz) = stem_pillar(STEM_STEPS);
    shard(
        &mut out,
        land,
        0x53,
        mx + dx / 100,
        mz + dz / 100,
        (STEM_STEPS + 1) * STEM_RISE / 100,
    );
    // C4: the jam, bleached trunks lodged in three courses, each a mass from
    // the lake bed up (nothing hangs, so nothing is a cave).
    let (jx, jz) = JAM;
    for k in 0..12 {
        let course = k / 4;
        let spread = 420 - 110 * course;
        let at = (
            jx * 100 + jitter(0xC5, k, spread),
            jz * 100 + jitter(0xC6, k, spread * 3 / 4),
        );
        let base = floor(land, at.0, at.1);
        let girth = 210 + jitter(0xC7, k, 30);
        out.push(Solid::turned(
            cm(at.0),
            cm(at.1),
            cm(base - 40),
            cm(base + girth + course * 190),
            cm(900 + jitter(0xC8, k, 300) - 150 * course),
            cm(girth / 2),
            Fx::ratio(jitter(0xC9, k, 170) + 180, 360),
            Material::Sand,
        ));
    }
    shard(&mut out, land, 0x54, JAM.0 + 2, JAM.1 - 1, 7);
    (out, climbs)
}
