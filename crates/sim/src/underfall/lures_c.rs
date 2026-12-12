//! **Lures, round 1, ideator C** (`docs/world/lures.md`, rows under `## C`):
//! what is *out there* and the small finds between. Round 1's blind walks cut
//! C2 (the pale snag) and C3 (the stem stair): never seen, 1.2-1.3 km out.
//! What is kept is **C1, the cairn line** ([`CAIRNS`]): a trail of
//! stacked-stone cairns from the near shore, out along the lake's east shore
//! and over the far plain, each taller than the one before and each with a
//! small find at its foot ([`FINDS`](finds)), all stand-ins (stacked rounded
//! rock, crystal shards).
//!
//! **Data, and drawn as rock**: every piece is a [`Solid`] made from a table
//! here and added to the map by `layout::parts` (one call), none of it in the
//! snapshot. [`reached`] says whether a point is at a find, which is the
//! play tool's report of a lure got (a stand-in for a reward: nothing in the
//! game pays out yet).

use crate::arena::{Material, Solid, cm};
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

/// **All of it**, for `layout::parts`.
pub fn solids(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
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
    out
}
