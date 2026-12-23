//! **The mountain, and A3 the Hanging Stair on it.** The mountain is the one
//! far thing the first walkers all walked to: a leaning, two-horned mass 360 m
//! west of the climb-out, the tall horn 83 m over the lid. It is the
//! Underfall lead's table from `origin/claude/world-underfall`
//! (`underfall/summit.rs`, `PEAK`), the same place and size, moved here; the
//! Underfall lead deletes theirs when this merges.
//!
//! **The stair**: it starts on the ground, on the side the climb-out is. Five
//! flat dark stones bedded on broken rock ([`FOOT`]) climb the flank of the
//! tall horn to the terrace its lowest course makes, 10.9 m up; a last one
//! stands on the terrace under the first of the slabs that hang on up the
//! east face to the ledge below the summit, where a stone gate (a hoop with
//! the sky through it) stands. Each hung slab sways a little (a drift, Air:
//! the breath that pulls at the stems) and rises 5 m: the start is a walk and
//! a jump, the top is up and out of reach.

use super::{Part, kit::*};
use crate::arena::{Material, Solid, cm};

/// A boulder of the mountain: middle `(x, z)`, foot and top (absolute), its
/// radius at each. Centimetres.
#[derive(Clone, Copy)]
pub struct Course {
    pub x: i32,
    pub z: i32,
    pub foot: i32,
    pub top: i32,
    pub low: i32,
    pub high: i32,
}

const fn c(x: i32, z: i32, foot: i32, top: i32, low: i32, high: i32) -> Course {
    Course {
        x,
        z,
        foot,
        top,
        low,
        high,
    }
}

/// The tall horn, leaning south in eight worn courses, then the short horn
/// north of it in four, with sky between their heads.
pub const PEAK: [Course; 12] = [
    c(-38000, 54300, TOP - 100, 20090, 4800, 4100),
    c(-38350, 53900, 19940, 21130, 4100, 3200),
    c(-37900, 53300, 20980, 22170, 3000, 2700),
    c(-38200, 52750, 22020, 23210, 2750, 2000),
    c(-38000, 52050, 23060, 24250, 1950, 1700),
    c(-38250, 51500, 24100, 25290, 1750, 1050),
    c(-38100, 50900, 25140, 26330, 1100, 850),
    c(-38200, 50400, 26180, 27370, 800, 150),
    c(-37600, 60300, TOP - 100, 20090, 3500, 2700),
    c(-37450, 60550, 19940, 21130, 2450, 2000),
    c(-37700, 60850, 20980, 22170, 1900, 1100),
    c(-37600, 61200, 22020, 23000, 1000, 150),
];

/// **Two boulders that fill the notches where the two horns' feet cross.**
/// Both feet are round, so east and west of where they overlap there was a
/// notch about a right angle deep. An Elementalist who raised a stone there
/// was pushed into the rock by it and out again by the rock, and could not
/// move in any direction (a blind walk, 2026-12-23). Each boulder stands 2 m
/// proud of the notch, so the two corners it leaves are about half as sharp.
pub const NOTCH: [Course; 2] = [
    c(-36170, 57910, TOP - 100, 20090, 1430, 1100),
    c(-39330, 58120, TOP - 100, 20090, 1430, 1100),
];

/// How many courses make the tall horn.
pub const TALL: usize = 8;

fn solid(k: &Course) -> Solid {
    Solid::round(
        cm(k.x),
        cm(k.z),
        cm(k.foot),
        cm(k.top),
        cm(k.low),
        cm(k.high),
        Material::Rock,
    )
}

/// The mountain.
pub fn mountain() -> Part {
    Part {
        solids: PEAK.iter().chain(&NOTCH).map(solid).collect(),
        drifts: Vec::new(),
    }
}

/// A course's radius at height `y`, or none outside it.
fn radius_at(k: &Course, y: i32) -> Option<i32> {
    if y < k.foot || y > k.top {
        return None;
    }
    Some(k.low + (k.high - k.low) * (y - k.foot) / (k.top - k.foot).max(1))
}

/// How far east the tall horn reaches at height `y`, over a stretch of `z`
/// either side of `z`: the greatest `x` any course has there.
pub fn east_face(y: i32, z: i32, reach: i32) -> Option<i32> {
    let mut best: Option<i32> = None;
    for k in &PEAK[..TALL] {
        let Some(r) = radius_at(k, y) else { continue };
        for dz in [-reach, 0, reach] {
            let off = (z + dz - k.z) as i64;
            let left = (r as i64) * (r as i64) - off * off;
            if left > 0 {
                let x = k.x + isqrt(left) as i32;
                best = Some(best.map_or(x, |b| b.max(x)));
            }
        }
    }
    best
}

// ---- A3 ------------------------------------------------------------------

/// The stair: how many slabs, the lowest's height over the lid, the rise from
/// one to the next, how far a slab stands off the wall (least) and wanders
/// out (most), its half length and half width, its thickness.
pub const SLABS: i32 = 12;
pub const FIRST: i32 = 1400;
pub const RISE: i32 = 500;
pub const OFF: i32 = 150;
pub const WANDER: i32 = 250;
pub const HALF: i32 = 300;
pub const WIDE: i32 = 160;
pub const THICK: i32 = 110;
/// A slab's sway: how far, and its period in frames, 7 s.
pub const SWAY: i32 = 40;
pub const SWAY_GO: u16 = 210;

/// The landing below the summit, half its length and width, and the gate on
/// it: half its span and its height.
pub const LEDGE: usize = 6;
pub const LANDING_HALF: i32 = 450;
pub const LANDING_WIDE: i32 = 300;
pub const GATE_HALF: i32 = 300;
pub const GATE_TALL: i32 = 700;

/// **The stair's stones from the ground up**, lowest first: middle `(x, z)`,
/// top over the lid, half its length and width, its turn (thousandths). All
/// but the last climb the flank of the foot course to its own top, 10.9 m
/// (`PEAK[0]`); the last stands on that terrace under the first hung slab.
pub const FOOT: [(i32, i32, i32, i32, i32, i32); 6] = [
    (-33650, 58450, 100, 330, 240, 232),
    (-34080, 57800, 300, 310, 230, 276),
    (-33980, 57120, 510, 330, 240, 238),
    (-33800, 56450, 710, 300, 230, 268),
    (-33700, 55770, 900, 320, 240, 244),
    (-34230, 53200, 1250, 230, 140, 262),
];
/// A foot stone's thickness.
pub const FOOT_THICK: i32 = 100;

/// The middle of each slab and its top, in the order up.
pub fn slab_places() -> Vec<((i32, i32), i32)> {
    let mut out = Vec::new();
    for k in 0..SLABS {
        let top = TOP + FIRST + k * RISE;
        // The wall is read where the slab's foot is and where its top is.
        let z = 52500 - k * 150 + jit(3, k, 1, 220);
        let reach = HALF;
        let face = east_face(top, z, reach)
            .into_iter()
            .chain(east_face(top - THICK, z, reach))
            .max();
        if let Some(face) = face {
            let x = face + OFF + WIDE + (mix(5, k, 2) % WANDER as u32) as i32;
            out.push(((x, z), top));
        }
    }
    out
}

/// The stair: its stones from the ground, its hung slabs and the gate at its
/// top.
pub fn stair() -> Part {
    let mut part = Part::default();
    for (k, &((x, z), top)) in slab_places().iter().enumerate() {
        let s = slab(
            x,
            z,
            top - THICK,
            top,
            HALF,
            WIDE,
            250 + jit(7, k as i32, 3, 18),
            Material::Stone,
        );
        part.drifts.push(drift(
            s,
            (0, 0, SWAY),
            0,
            SWAY_GO,
            0,
            SWAY_GO,
            (k as u16) * 37,
        ));
    }
    // The stones from the ground. The last is on the terrace, not the lid:
    // its heap is under the mountain's own rock.
    for (k, &(x, z, top, half, wide, turn)) in FOOT.iter().enumerate() {
        step(
            &mut part.solids,
            0xd1 + k as u32,
            (x, z),
            (TOP + top - FOOT_THICK, TOP + top),
            (half, wide),
            turn,
        );
    }
    // The landing below the summit, a step above the last slab, and the gate
    // on it: two jambs and a lintel, seen from the east against the sky.
    let top = TOP + FIRST + SLABS * RISE;
    let z = PEAK[LEDGE + 1].z;
    if let Some(face) = east_face(top, z, LANDING_HALF) {
        let x = face + OFF + LANDING_WIDE;
        part.solids.push(slab(
            x,
            z,
            top - 2 * THICK,
            top,
            LANDING_HALF,
            LANDING_WIDE,
            250,
            Material::Stone,
        ));
        for s in [-1, 1] {
            part.solids.push(Solid::round(
                cm(x),
                cm(z + s * GATE_HALF),
                cm(top - 40),
                cm(top + GATE_TALL),
                cm(85),
                cm(70),
                Material::Stone,
            ));
        }
        part.solids.push(slab(
            x,
            z,
            top + GATE_TALL - 80,
            top + GATE_TALL + 60,
            GATE_HALF + 120,
            75,
            250,
            Material::Stone,
        ));
    }
    part
}
