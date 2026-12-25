//! **The lesser crystals of the pit's roof** (the owner, 2026-12-25: "Roof is
//! pretty sparse of crystals ... add more crystals along the faults and
//! scattered around. The bigger crystals look good, but there needs to be some
//! variation in size"). `game::crystal` draws them beside the table's own
//! (`sim::underfall::crystals`), whose great ones stay as they are.
//!
//! A rule and its knobs, no list:
//!
//! - **Along the faults** (`geology::CRACKS`), knots: from one to the next is
//!   a stretch between [`GAP`]'s two, never even, and now and then a long dark
//!   one ([`DARK`]). A knot has a middle, where its longest stands, and the
//!   rest crowd to it along the fault, shorter the further out, leaning away.
//! - **Scattered** between them, small families ([`FAMILY`]) in cells of
//!   [`CELL`] metres of which only some hold one ([`HOLDS`]).
//! - **How long**: from [`LEAST`] to [`MOST`] metres by a law that makes many
//!   small and few large ([`LAW`]), so that no size is the usual one.
//!
//! None hangs where the table may not hang one (`crystals::may_hang`): the
//! holes are the daylight's. They are drawn and nothing more: no part in the
//! baked light, which stays the table's.

use sim::underfall::{crystals, geology, layout};

/// Metres of fault from one knot's middle to the next.
pub const GAP: [f32; 2] = [9.0, 30.0];
/// How many gaps in a hundred are left dark, and how many times as long.
pub const DARK: (u32, f32) = (16, 2.4);
/// How many stand in a knot, and how far out along the fault, metres.
pub const KNOT: [u32; 2] = [4, 11];
pub const SPREAD: [f32; 2] = [4.0, 13.0];
/// How far off the fault's line, as a share of the spread.
pub const ACROSS: f32 = 0.32;
/// A scattered family's cell, metres; how many cells in a hundred hold one;
/// how many are in it; how far apart, metres.
pub const CELL: i32 = 52;
pub const HOLDS: u32 = 32;
pub const FAMILY: [u32; 2] = [3, 8];
pub const APART: f32 = 6.5;
/// The shortest and longest, metres; the higher the law, the fewer are long.
pub const LEAST: f32 = 0.8;
pub const MOST: f32 = 14.0;
pub const LAW: f32 = 1.3;
/// A family's eldest is at least and at most these shares of the way from
/// the shortest to the longest: a lone speck reads as litter.
pub const ELDEST: [f32; 2] = [0.45, 0.85];

/// One cluster: where on the map, metres; its longest shard; which way it
/// leans off straight down, metres a metre; how many shards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strewn {
    pub at: [f32; 2],
    pub long: f32,
    pub lean: [f32; 2],
    pub shards: u32,
    pub seed: u32,
}

/// A number from 0 to 1, the same for the same three.
fn u(a: u32, b: u32, salt: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(salt.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1 << 24) as f32
}

fn between(pair: [f32; 2], t: f32) -> f32 {
    pair[0] + (pair[1] - pair[0]) * t
}

fn count(pair: [u32; 2], t: f32) -> u32 {
    pair[0] + ((pair[1] - pair[0] + 1) as f32 * t) as u32
}

/// How long the one at `t` of the way from the least is.
pub fn long(t: f32) -> f32 {
    LEAST * (MOST / LEAST).powf(t.clamp(0.0, 1.0).powf(LAW))
}

/// All of them.
pub fn strew() -> Vec<Strewn> {
    let land = layout::land();
    let mut out = Vec::new();
    let mut hang = |x: f32, z: f32, long: f32, lean: [f32; 2], seed: u32| {
        if crystals::may_hang(&land, x.round() as i32, z.round() as i32).is_some() {
            let shards = 1 + (long / 3.0) as u32 + (u(seed, 1, 90) * 2.6) as u32;
            out.push(Strewn {
                at: [x, z],
                long,
                lean,
                shards: shards.min(6),
                seed,
            });
        }
    };
    for k in 0..geology::CRACKS.len() {
        let line = geology::line(k);
        let id = k as u32 * 1000;
        let mut along = between(GAP, u(id, 0, 1)) * 0.5;
        for knot in 1u32.. {
            let Some((at, way)) = geology::along(&line, (along * 100.0) as i32) else {
                break;
            };
            let key = id + knot;
            let way = [way.0 as f32, way.1 as f32];
            let len = way[0].hypot(way[1]).max(1.0);
            let way = [way[0] / len, way[1] / len];
            // The knot's own size: some are rich and some a pinch.
            let rich = u(key, 0, 2);
            let spread = between(SPREAD, rich);
            for i in 0..count(KNOT, rich * u(key, 0, 3).sqrt()) {
                let far = if i == 0 { 0.0 } else { u(key, i, 4) };
                let side = if u(key, i, 5) < 0.5 { -1.0 } else { 1.0 };
                let a = side * spread * far * far.sqrt();
                let b = (u(key, i, 6) - 0.5) * 2.0 * ACROSS * spread * (0.4 + 0.6 * far);
                let t = u(key, i, 7) * (1.0 - 0.55 * far) + if i == 0 { 0.3 } else { 0.0 };
                let off = [way[0] * a - way[1] * b, way[1] * a + way[0] * b];
                let lean = 0.45 * far + 0.12;
                let r = off[0].hypot(off[1]).max(0.5);
                hang(
                    at.0 as f32 / 100.0 + off[0],
                    at.1 as f32 / 100.0 + off[1],
                    long(t),
                    [
                        off[0] / r * lean + (u(key, i, 8) - 0.5) * 0.3,
                        off[1] / r * lean + (u(key, i, 9) - 0.5) * 0.3,
                    ],
                    key * 64 + i,
                );
            }
            along += between(GAP, u(key, 0, 10))
                * if (u(key, 0, 11) * 100.0) < DARK.0 as f32 {
                    DARK.1
                } else {
                    1.0
                };
        }
    }
    let (x1, (z0, z1)) = (crystals::PIT_X / CELL, crystals::PIT_Z);
    for cx in -x1..=x1 {
        for cz in z0.div_euclid(CELL)..=z1 / CELL {
            let key = 0x4000_0000 + ((cx + 512) as u32) * 1024 + (cz + 512) as u32;
            if u(key, 0, 20) * 100.0 >= HOLDS as f32 {
                continue;
            }
            let at = |c: i32, salt: u32| (c as f32 + u(key, 0, salt)) * CELL as f32;
            let (x, z) = (at(cx, 21), at(cz, 22));
            for i in 0..count(FAMILY, u(key, 0, 23)) {
                let r = if i == 0 { 0.0 } else { APART * u(key, i, 24) };
                let (s, c) = (u(key, i, 25) * std::f32::consts::TAU).sin_cos();
                let own = if i == 0 {
                    long(between(ELDEST, u(key, 0, 26)))
                } else {
                    long(u(key, i, 26) * 0.55)
                };
                hang(
                    x + c * r,
                    z + s * r,
                    own,
                    [c * r * 0.06, s * r * 0.06],
                    key ^ (i << 20),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_are_small_a_few_are_long_and_none_is_usual() {
        let all = strew();
        let of = |lo: f32, hi: f32| {
            all.iter().filter(|s| (lo..hi).contains(&s.long)).count() * 100 / all.len()
        };
        let shares = [of(0.0, 1.5), of(1.5, 3.0), of(3.0, 6.0), of(6.0, 99.0)];
        println!(
            "{} clusters; under 1.5, 3, 6 m and over: {shares:?} %",
            all.len()
        );
        assert!(shares.iter().all(|&s| s >= 4), "{shares:?}");
        assert!(shares[0] > shares[2] && shares[2] > shares[3], "{shares:?}");
        assert!(shares[0] < 60, "{shares:?}");
        assert!((400..1200).contains(&all.len()), "{}", all.len());
    }

    #[test]
    fn most_stand_by_a_fault() {
        let lines: Vec<_> = (0..geology::CRACKS.len()).map(geology::line).collect();
        let near = |s: &Strewn| {
            lines.iter().flat_map(|l| l.windows(2)).any(|w| {
                let (a, b) = (w[0], w[1]);
                let (ax, az) = (a.0 as f32 / 100.0, a.1 as f32 / 100.0);
                let (dx, dz) = (b.0 as f32 / 100.0 - ax, b.1 as f32 / 100.0 - az);
                let t = ((s.at[0] - ax) * dx + (s.at[1] - az) * dz) / (dx * dx + dz * dz).max(1e-3);
                let t = t.clamp(0.0, 1.0);
                (s.at[0] - ax - dx * t).hypot(s.at[1] - az - dz * t) < 14.0
            })
        };
        let all = strew();
        let by = all.iter().filter(|s| near(s)).count() * 100 / all.len();
        println!("{by} % by a fault");
        assert!((50..92).contains(&by), "{by}");
    }
}
