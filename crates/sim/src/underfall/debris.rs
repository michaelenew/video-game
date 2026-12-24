//! **The way back up: heaps of what fell with you** (the owner, 2026-12-16:
//! the terraces are the debris of the fall the player just survived, and "the
//! way back to the start exists"; `docs/world/novice-one-way.md`).
//!
//! The Lip comes down in five faces, each nine metres (45, 36, 27, 18 and 9).
//! A Novice -- walk 7 m/s, a held jump rising 4.0 m, no wall-jump, no ability
//! -- walks off any of them and climbs none. So at each face, in two places
//! across the Lip, a **slide of rubble** has come down against it: slabs and
//! boulders heaped in three treads, each 2.25 m higher than the last and about
//! 2.2 m deep, and a last rise of 2.25 m onto the ledge above. A held jump
//! makes every one with 1.7 m to spare, **no catch and no dodge**: nothing is
//! a gap (each tread sits on the one before it and leans back into the
//! cliff) and no rise is over 2.25 m.
//!
//! **Where**: the flights stand in line down the cliffs, one over another, so
//! the way back is one climb with a rest at every landing: [`FLIGHTS`], by
//! `x`. The top flight stands on the footing against the Lip's own face, and
//! that face is straight (the edge at the face, `lip::EDGE`) in only a few
//! places: the spawn's own spur (`x` -24..-14, so the way back ends under the
//! spawn's feet) and the spur at `x` 77..84. In a bay a heap would be built
//! in the landing's ledge (`tests/lip.rs`: a bay's floor is the landing's
//! level).
//!
//! **Data and rules, no I/O**: every box is worked out from the rocks' own
//! outlines ([`super::ledge::bounds_cm`], [`super::lip::edge_z_cm`]), so a
//! change to a terrace's front moves its heap with it. Nothing is in the
//! snapshot. Every box is 2.25 m thick or more (the renderer panics under
//! 0.24 m).

use crate::arena::{Material, Solid};
use crate::fixed::Fx;

use super::layout::{FACE, LANDING_Y, LIP_Y};
use super::ledge::{self, ROCKS};

/// The `x` of each flight's middle, whole metres: the spawn's own spur, and
/// the spur at the east end of the bays (the only two stretches of the Lip's
/// face where the edge is at the face and wide enough to stand a heap under).
pub const FLIGHTS: [i32; 2] = [-21, 79];

fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A value in `-r..=r` from the heap's seed.
fn jitter(seed: u32, k: u32, r: i32) -> i32 {
    (mix(seed, k) % (2 * r as u32 + 1)) as i32 - r
}

/// **Where a rock's collision ends**, `z` in centimetres: the nearest its
/// front is across a flight's width (`x`, centimetres), as the collision
/// stands -- inside the drawn edge, by up to a metre -- and not as it is drawn.
fn front_of(rocks: &[usize], x: i32) -> i32 {
    let slices: Vec<Solid> = rocks
        .iter()
        .flat_map(|&r| ledge::slices(&ROCKS[r]))
        .collect();
    let cm = |v: crate::fixed::Fx| (v.raw() as i64 * 100 / 65536) as i32;
    (x - 450..=x + 450)
        .step_by(50)
        .map(|px| {
            slices
                .iter()
                .filter(|s| cm(s.min.x) <= px && px < cm(s.max.x))
                .map(|s| cm(s.max.z))
                .max()
                .unwrap_or(0)
        })
        .min()
        .unwrap_or(0)
}

/// The rocks a level's flight stands on (the floor) and against (the face).
fn floor_rocks(level: usize) -> &'static [usize] {
    match level {
        0 => &[0, 1, 2],
        1 => &[3],
        2 => &[4],
        _ => &[5],
    }
}

/// Where the face above a flight stands, `z` in centimetres: the Lip's own
/// face for the first flight, else the front of the terrace above.
fn face_z(level: usize, x: i32) -> i32 {
    match level {
        0 => FACE * 100,
        _ => front_of(floor_rocks(level - 1), x),
    }
}

/// Where the floor a flight stands on ends, `z` in centimetres.
fn front_z(level: usize, x: i32) -> i32 {
    front_of(floor_rocks(level), x)
}

/// The four faces, from the Lip down: the height of the ledge above (the top
/// of the flight), the floor it climbs from.
pub fn faces() -> [(i32, i32); 4] {
    [
        (LIP_Y, LANDING_Y),
        (LANDING_Y, LANDING_Y - 9),
        (LANDING_Y - 9, LANDING_Y - 18),
        (LANDING_Y - 18, LANDING_Y - 27),
    ]
}

/// **A fallen block**, turned: its middle's `x`, half its width along the
/// face, the `z` its back must reach at both corners and the `z` of the middle
/// of its front, its foot and its top (centimetres), and the turn in
/// thousandths of a whole one (28 is ten degrees).
fn block(x: i32, half: i32, back: i32, front: i32, y: (i32, i32), turn: i32) -> Solid {
    // How far a corner of the back swings out from the face: the sine of a
    // small turn, near enough.
    let swing = half * turn.abs() * 63 / 10_000;
    let back = back - swing;
    let c = crate::arena::cm;
    Solid::turned(
        c(x),
        c((back + front) / 2),
        c(y.0),
        c(y.1),
        c(half),
        c((front - back) / 2),
        Fx::ratio(turn, 1000),
        Material::Rock,
    )
}

/// One flight against one face: three treads, each sitting on the one before
/// and let into the cliff, a slab or two spilled beside the lower treads and
/// a boulder or three beside the foot. The last rise, from the top tread to
/// the ledge, is the fourth.
fn flight(level: usize, x: i32, seed: u32, out: &mut Vec<Solid>) {
    let (top, floor) = faces()[level];
    let z0 = face_z(level, x * 100);
    let sx = x * 100;
    let rise = 9 * 100 / 4;
    // As deep as the floor allows: 2.2 m, less where the terrace is shallow,
    // so the heap and its boulders stand two metres short of its front.
    let room = front_z(level, x * 100) - z0;
    let run = 220.min((room - 400) / 2).min((room - 200) / 3).max(150);
    // The Lip's own face is the face of its block: a heap stands against it
    // and is not let in (the bays behind it are the landing's level and
    // nothing is built in them, `tests/lip.rs`).
    let embed = if level == 0 { 0 } else { 30 };
    let _ = top;
    // **Each tread out over the one under it** (round 10). They were each
    // narrower than the one below, "so each tread stands inside the one
    // below", and the lower tread's top showed along the flank as a strip
    // from 0.1 to 0.6 m wide beside the next tread's wall: a rim a body
    // falling beside the heap caught at the hands and could not climb, there
    // being no room on a strip narrower than itself. The engine holds an edge
    // that has no room on it and nothing in a walker's hands lets go, so it
    // hung there, still (`docs/world/water10/README.md`, `tests/
    // underfall_hang.rs`: 326 of 15,832 walks off the landing and the
    // terraces round the heap ended so). Each tread is now 0.85 m wider
    // than the one below on both flanks, so the body that would hang from a
    // lower rim has the tread above in its head and there is no rim to
    // catch; the top tread's rim and each front step's are clear. (0.5 m
    // while they lay square to the face: turned, one left and the next right,
    // a corner of the lower stood out from under the upper again.)
    let cx = sx + jitter(seed, 2, 25);
    let base = 300 + (mix(seed, 3) % 20) as i32 + if level == 0 { 0 } else { 80 };
    let mut under = floor * 100;
    for k in 1..=3i32 {
        let s = seed.wrapping_add(k as u32 * 7);
        let t = floor * 100 + k * rise + if k == 3 { 0 } else { jitter(s, 5, 15) };
        let reach = z0 + (4 - k) * run + jitter(s, 1, 40);
        let half = base + (k - 1) * 85;
        // No two lie the same way: one left, the next right, and each a
        // little off the middle.
        let lies = 9 + (mix(s, 6) % 10) as i32;
        let turn = if (seed as i32 + k) % 2 == 0 {
            lies
        } else {
            -lies
        };
        out.push(block(
            cx + jitter(s, 7, 30),
            half,
            z0 - embed,
            reach,
            (under, t),
            turn,
        ));
        // A slab spilled beside it, lower and further out, one side then
        // the other; the first two treads' only.
        if k <= 2 {
            // On the Lip's face always to the west (the walk off the spawn's
            // spur lands on the landing east of the heap), and on the spawn's
            // own column never to the west below it (the way down walks past
            // at `x` -26, `tests/underfall.rs`).
            let side = side_of(level, x, k as u32);
            let w = 200 + (mix(s, 4) % 120) as i32;
            let edge = cx + side * half;
            let (a, b) = if side > 0 {
                (edge, edge + w)
            } else {
                (edge - w, edge)
            };
            out.push(block(
                (a + b) / 2,
                (b - a) / 2,
                z0 - embed,
                reach + 60,
                (floor * 100, floor * 100 + k * rise - 110),
                -turn - 8 * side,
            ));
        }
        under = t;
    }
    // Chunks of what fell, standing about the foot of the heap and beside it:
    // blocks, low, none in the path up it. On the footing (`level` 0) only
    // west of the heap, on the spur's own side, and none where a fall off
    // the spur lands (`tests/underfall.rs`).
    let reach_max = z0 + 3 * run + 60;
    for i in 0..6u32 {
        let s = seed.wrapping_add(900 + i);
        let west = side_of(level, x, i) < 0;
        let w = 160 + (mix(s, 1) % 140) as i32;
        let d = 160 + (mix(s, 2) % 120) as i32;
        let h = 80 + (mix(s, 3) % 130) as i32;
        let off = 330 + (mix(s, 4) % 240) as i32 + w / 2;
        let cx = sx + if west { -off } else { off };
        let hi_z =
            (z0 + 150 + (mix(s, 5) % (reach_max - z0 - 150).max(1) as u32) as i32).min(reach_max);
        out.push(block(
            cx,
            w / 2,
            hi_z - d,
            hi_z,
            (floor * 100, floor * 100 + h),
            jitter(s, 6, 42),
        ));
    }
}

/// Which side of the heap a spilled piece goes: -1 west, 1 east.
fn side_of(level: usize, x: i32, k: u32) -> i32 {
    if level == 0 {
        -1
    } else if x < 0 || k % 2 == 0 {
        1
    } else {
        -1
    }
}

/// **One flight's boxes**: `level` 0 is the one against the Lip's own face,
/// 3 the one down to the plain, `x` whole metres (one of [`FLIGHTS`]).
pub fn flight_at(level: usize, x: i32) -> Vec<Solid> {
    let i = FLIGHTS.iter().position(|&f| f == x).unwrap_or(0) as u32;
    let mut out = Vec::new();
    flight(level, x, 1000 * (i + 1) + level as u32, &mut out);
    out
}

/// **Every box of every flight**, for the plan's extras.
pub fn solids() -> Vec<Solid> {
    let mut out = Vec::new();
    for (i, &x) in FLIGHTS.iter().enumerate() {
        let _ = i;
        for level in 0..4 {
            out.extend(flight_at(level, x));
        }
    }
    out
}

/// **Put the heaps on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}

/// **Which heap is this solid part of**, if any: `column * 4 + level`
/// (column the index into [`FLIGHTS`], level as [`flight_at`] takes it), for
/// the renderer to draw it as fallen rock and vary one heap from the next.
pub fn heap(s: &Solid) -> Option<usize> {
    static HEAPS: std::sync::OnceLock<Vec<(Solid, usize)>> = std::sync::OnceLock::new();
    crate::lazy::table(&HEAPS, || {
        let mut out = Vec::new();
        for (c, &x) in FLIGHTS.iter().enumerate() {
            for level in 0..4 {
                for b in flight_at(level, x) {
                    out.push((b, c * 4 + level));
                }
            }
        }
        out
    })
    .iter()
    .find(|(b, _)| b == s)
    .map(|&(_, i)| i)
}
