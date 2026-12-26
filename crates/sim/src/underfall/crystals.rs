//! **Where the crystals grow from the roof** (the owner, 2026-12-16: the
//! light of the pit that is not daylight is "crystals growing irregularly
//! from the ceiling"). This is a table and nothing more: where each cluster
//! hangs, which way it grows, how big it is and which of its kind it is --
//! for the Look lead to draw, and to light a few to a neighbourhood
//! (`look`, `game::growth`). **Nothing here is drawn, nothing is in the
//! snapshot, and nothing in the simulation reads it.**
//!
//! **They stand on the roof's cracks and nowhere else** (2026-12-24, the
//! owner: "it reads like someone added crystals with a brownian noise
//! generator"): seven great ones where cracks meet, lesser ones close round
//! each, a few short runs along a crack, and long dark stretches
//! ([`super::geology`]).
//!
//! **What they were until then** ([`lattice`]) still says where the pit's
//! plants grow, and is a hashed lattice, integers only, no floats, no state:
//!
//! 1. Walk the pit's floor in cells of [`CELL`] metres. Each cell has one
//!    candidate, put anywhere in it by the hash (so no grid shows).
//! 2. **Patches**: a coarse noise ([`PATCH`] metres, two octaves) says how
//!    rich the roof is there, 0 to 99. Under [`BARE_BELOW`] it is bare (a
//!    cluster only [`BARE_PCT`] times in a hundred, a stray), between that
//!    and [`RICH_FROM`] it is sparse ([`SPARSE_PCT`]), and above it rich
//!    ([`RICH_PCT`]), where the clusters come in knots and grow larger.
//! 3. A candidate is dropped where it is not under the roof's own rock: in
//!    either hole or within [`HOLE_CLEAR`] metres of one (daylight is the
//!    holes'), within [`FALL_CLEAR`] metres of the fall's hole's outline
//!    (the shaft of light down it stays bright), where the ceiling is not [`MIN_HEAD`] metres over the floor
//!    (the mountain, where it comes down), or off the pit.
//!
//! **A cluster** ([`Cluster`]): `at` the ceiling (metres, on the roof's
//! flat underside, [`ceiling_cm`]: a drawing that draws the folds adds
//! `geology::lift` there), `dir` the way it grows (down, leaned by up to
//! [`LEAN`] of a metre of every metre: the roof is not level to it), `size`
//! 1 to 18 (the crystals in it, and how long: `size` metres to the longest),
//! `seed` so no two look alike, and `over_water` -- the floor under it is
//! the lake's (its light on the water, which is not the light on a bank).

use super::geology;
use super::layout::{self, SHELF_UNDER};
use super::rent;
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::Land;
use std::sync::OnceLock;

/// Metres between candidates.
pub const CELL: i32 = 14;
/// Metres across the coarse patches of a rich roof and a bare one.
pub const PATCH: i32 = 90;
/// Below this patch value (0..99) the roof is bare; from `RICH_FROM`, rich.
pub const BARE_BELOW: u32 = 38;
pub const RICH_FROM: u32 = 64;
/// How many cells in a hundred hold a cluster: in the bare, the sparse, the
/// rich.
pub const BARE_PCT: u32 = 3;
pub const SPARSE_PCT: u32 = 22;
pub const RICH_PCT: u32 = 78;
/// How near a hole's edge nothing grows, metres: that is daylight's.
pub const HOLE_CLEAR: i32 = 9;
/// The least headroom, ceiling over floor, a cluster is hung over: metres.
pub const MIN_HEAD: i32 = 40;
/// The least distance, metres, from the fall's hole's outline to a cluster:
/// the Look lead's daylight shaft down the waterfall's hole is the one warm
/// bright thing up there, and crystals round its edge would dull it.
pub const FALL_CLEAR: i32 = 25;
/// The most a cluster leans off straight down, as a fraction of a metre.
pub const LEAN: i32 = 30;
/// The pit, in metres: where the table looks. `x` either side of the
/// middle, `z` from the Lip's back to the back wall.
pub const PIT_X: i32 = 560;
pub const PIT_Z: (i32, i32) = (-60, 1000);
/// The seed of the whole table.
pub const SEED: u32 = 0x5EED_C0DE;

/// One cluster of crystals on the roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cluster {
    /// Where it hangs from: on the roof's underside, map metres.
    pub at: V3,
    /// Which way it grows: unit, down, leaned.
    pub dir: V3,
    /// How long its longest shard is, metres: 1 (a few small ones) to 18 (the
    /// greatest).
    pub size: u8,
    /// So that no two are alike: the Look lead's variant and phase.
    pub seed: u32,
    /// Is the floor under it water (the lake, shallows or deep)?
    pub over_water: bool,
}

fn hash(a: i32, b: i32, salt: u32) -> u32 {
    let mut h = SEED ^ salt.wrapping_mul(0x9E37_79B9);
    h = h.wrapping_add(a as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_add(b as u32).wrapping_mul(0xC2B2_AE35);
    h ^= h >> 13;
    h = h.wrapping_mul(0x27D4_EB2F);
    h ^ (h >> 16)
}

/// Value noise on a lattice of `scale` metres, 0..=999, integers.
fn noise(x: i32, z: i32, scale: i32, salt: u32) -> i32 {
    let (fx, fz) = (x.div_euclid(scale), z.div_euclid(scale));
    let (tx, tz) = (
        x.rem_euclid(scale) * 1000 / scale,
        z.rem_euclid(scale) * 1000 / scale,
    );
    let s = |t: i32| t * t * (3000 - 2 * t) / 1_000_000;
    let (tx, tz) = (s(tx), s(tz));
    let h = |i: i32, j: i32| (hash(fx + i, fz + j, salt) % 1000) as i32;
    let a = h(0, 0) + (h(1, 0) - h(0, 0)) * tx / 1000;
    let b = h(0, 1) + (h(1, 1) - h(0, 1)) * tx / 1000;
    a + (b - a) * tz / 1000
}

/// **How rich the roof is at a point**, 0..=99: two octaves of patches.
pub fn richness(x: i32, z: i32) -> u32 {
    let n = (noise(x, z, PATCH, 1) * 7 + noise(x, z, PATCH / 3, 2) * 3) / 10;
    // Spread the middle out: noise sits near 500.
    ((n - 250).clamp(0, 500) * 99 / 500) as u32
}

/// **The roof's underside at a point, in centimetres**: the rock the roof
/// boxes under the rent and the near roof are made of hangs 30 cm lower than
/// the lid's ([`super::roof`]).
pub fn ceiling_cm(x: i32, z: i32) -> i32 {
    if rent::contains(x, z) || z < rent::front_z(x) {
        SHELF_UNDER * 100 - 30
    } else {
        SHELF_UNDER * 100
    }
}

/// Is a point within `r` metres of either hole, or in it?
fn near_a_hole(x: i32, z: i32, r: i32) -> bool {
    [
        (0, 0),
        (r, 0),
        (-r, 0),
        (0, r),
        (0, -r),
        (r * 7 / 10, r * 7 / 10),
        (-r * 7 / 10, r * 7 / 10),
        (r * 7 / 10, -r * 7 / 10),
        (-r * 7 / 10, -r * 7 / 10),
    ]
    .iter()
    .any(|&(dx, dz)| rent::open_to_sky(x + dx, z + dz))
}

/// Is a point within `r` metres of the outline of `poly` (its edges, or
/// inside it)? Integers only: a point's distance to a segment is compared
/// squared, without dividing.
fn within_outline(x: i32, z: i32, r: i32, poly: &[(i32, i32)]) -> bool {
    if rent::inside(x as i64, z as i64, 1, poly) {
        return true;
    }
    let (px, pz, r) = (x as i64, z as i64, r as i64);
    (0..poly.len()).any(|i| {
        let ((ax, az), (bx, bz)) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ax, az, bx, bz) = (ax as i64, az as i64, bx as i64, bz as i64);
        let (dx, dz) = (bx - ax, bz - az);
        let (qx, qz) = (px - ax, pz - az);
        let len2 = dx * dx + dz * dz;
        let dot = qx * dx + qz * dz;
        if dot <= 0 {
            qx * qx + qz * qz <= r * r
        } else if dot >= len2 {
            let (ex, ez) = (px - bx, pz - bz);
            ex * ex + ez * ez <= r * r
        } else {
            let cross = qx * dz - qz * dx;
            cross * cross <= r * r * len2
        }
    })
}

/// **May a cluster hang here** (whole metres), and if so from what height of
/// the flat roof, and is the floor under it water: not in or by a hole, not
/// where two sorts of roof meet, not low over the mountain.
pub fn may_hang(land: &Land, x: i32, z: i32) -> Option<(Fx, bool)> {
    if near_a_hole(x, z, HOLE_CLEAR) || within_outline(x, z, FALL_CLEAR, rent::FALL_HOLE) {
        return None;
    }
    // Where two sorts of roof meet (the lid's rock and the roof's) the
    // underside is not one height: leave the seam bare.
    let here = ceiling_cm(x, z);
    let uneven = [(3, 0), (-3, 0), (0, 3), (0, -3), (3, 3), (-3, -3)]
        .iter()
        .any(|&(dx, dz)| ceiling_cm(x + dx, z + dz) != here);
    if uneven {
        return None;
    }
    let floor = land.height(Fx::from_int(x), Fx::from_int(z));
    let ceiling = Fx::ratio(here, 100);
    (ceiling.sub(floor).raw() >= Fx::from_int(MIN_HEAD).raw()).then_some((ceiling, floor.raw() < 0))
}

fn build_lattice() -> Vec<Cluster> {
    let land = layout::land();
    let mut out = Vec::new();
    let (z0, z1) = PIT_Z;
    let mut cz = z0.div_euclid(CELL);
    while cz * CELL < z1 {
        let mut cx = (-PIT_X).div_euclid(CELL);
        while cx * CELL < PIT_X {
            let h = hash(cx, cz, 10);
            let x = cx * CELL + (h % CELL as u32) as i32;
            let z = cz * CELL + ((h >> 8) % CELL as u32) as i32;
            cx += 1;
            let rich = richness(x, z);
            let pct = if rich < BARE_BELOW {
                BARE_PCT
            } else if rich < RICH_FROM {
                SPARSE_PCT
            } else {
                RICH_PCT
            };
            if hash(x, z, 11) % 100 >= pct {
                continue;
            }
            let Some((ceiling, over_water)) = may_hang(&land, x, z) else {
                continue;
            };
            // Knots grow larger where the roof is rich.
            let size = 1
                + (hash(x, z, 12) % 3) as u8
                + (rich >= RICH_FROM) as u8
                + (rich >= 85 && hash(x, z, 13) % 3 == 0) as u8;
            let lean = |salt: u32| {
                let v = (hash(x, z, salt) % (2 * LEAN as u32 + 1)) as i32 - LEAN;
                Fx::ratio(v, 100)
            };
            let dir = V3::new(lean(14), Fx::ONE.neg(), lean(15)).normalized();
            out.push(Cluster {
                at: V3::new(Fx::from_int(x), ceiling, Fx::from_int(z)),
                dir,
                size,
                seed: hash(x, z, 16),
                over_water,
            });
        }
        cz += 1;
    }
    out
}

/// **The old roof's scatter**, a hashed lattice of 1,265 clusters: no longer
/// drawn (2026-12-24), and **kept for what was laid out by its light**, the
/// plants of the pit's floor ([`super::growth`]) and the stops
/// ([`super::stops`]). The forest does not move because the roof was mended.
pub fn lattice() -> &'static [Cluster] {
    static LATTICE: OnceLock<Vec<Cluster>> = OnceLock::new();
    crate::lazy::table(&LATTICE, build_lattice)
}

fn build() -> Vec<Cluster> {
    let land = layout::land();
    geology::crystals()
        .into_iter()
        .filter_map(|((x, z), size, lean)| {
            // On a whole metre, as every cluster is.
            let (x, z) = (x.div_euclid(100), z.div_euclid(100));
            let (ceiling, over_water) = may_hang(&land, x, z)?;
            Some(Cluster {
                at: V3::new(Fx::from_int(x), ceiling, Fx::from_int(z)),
                dir: V3::new(
                    Fx::ratio(lean.0, 100),
                    Fx::ONE.neg(),
                    Fx::ratio(lean.1, 100),
                )
                .normalized(),
                size,
                seed: hash(x, z, 16),
                over_water,
            })
        })
        // The climb's rests' lights, growing up: delete this line to take
        // them out.
        .chain(super::seam::lights())
        .collect()
}

/// **The table**, built once: every cluster on the roof, on its cracks
/// ([`super::geology`]), the great ones first; and after them the lights of
/// the climb's rests ([`super::seam::lights`]), which grow up.
pub fn table() -> &'static [Cluster] {
    static TABLE: OnceLock<Vec<Cluster>> = OnceLock::new();
    crate::lazy::table(&TABLE, build)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_irregular_deterministic_and_off_the_holes() {
        let t = table();
        assert!(t.len() > 150, "{} clusters", t.len());
        assert_eq!(t, build().as_slice());
        assert!(t.len() < 350, "{} clusters", t.len());
        // The rests' lights stand in the hole, on stone, and grow up.
        for c in t.iter().filter(|c| c.dir.y.raw() < 0) {
            let (x, z) = (c.at.x.raw() >> 16, c.at.z.raw() >> 16);
            assert!(!near_a_hole(x, z, HOLE_CLEAR), "({x}, {z}) is at a hole");
            assert!(
                !within_outline(x, z, FALL_CLEAR, rent::FALL_HOLE),
                "({x}, {z}) is within {FALL_CLEAR} m of the fall's hole"
            );
        }
    }
}
