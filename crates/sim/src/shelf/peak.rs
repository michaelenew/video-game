//! **The mountain, and A3 the Hanging Stair on it.** The mountain is the one
//! far thing the first walkers all walked to: a leaning, two-horned mass 360 m
//! west of the climb-out, the tall horn 83 m over the lid. It is the
//! Underfall lead's table from `origin/claude/world-underfall`
//! (`underfall/summit.rs`, `PEAK`), the same place and size, moved here; the
//! Underfall lead deletes theirs when this merges.
//!
//! **The stair**: it starts on the ground, on the side the climb-out is. Eight
//! broad blocks, 1.36 m apiece ([`FOOT`]), climb the flank of the tall horn to
//! the terrace its lowest course makes, 10.9 m up; eight more of the same
//! ([`HUNG`] and the shelf, under 1.6 m each) hang on up the east face to a broad rest shelf ([`SHELF`]) 23.5 m
//! up, looking out over the plain. All are still and made to be climbed by an
//! unaimed forward jump. Above the shelf the stair breaks: the next slab is
//! 10.5 m higher, out of any jump and any hand. From there slabs that sway (a
//! drift, Air: the breath that pulls at the stems) go on 5 m apart to the ledge
//! below the summit, where a stone gate (a hoop with the sky through it)
//! stands.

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
    // 1.2 m taller than its neighbours' step: its rim is the next footing over
    // the rest shelf, and out of the reach of somebody on a raised stone there.
    c(-37900, 53300, 20980, 22290, 3000, 2700),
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

/// **The blocks from the ground to the terrace**, lowest first: middle
/// `(x, z)`, top over the lid, half its length and width, its turn
/// (thousandths). The last is level with the foot course's own top (`PEAK[0]`,
/// 10.9 m) and lies over its edge.
pub const FOOT: [(i32, i32, i32, i32, i32, i32); 8] = [
    (-33300, 58260, 136, 260, 300, 750),
    (-33385, 57770, 272, 265, 310, 740),
    (-33490, 57280, 409, 260, 295, 732),
    (-33610, 56790, 545, 270, 305, 716),
    (-33730, 56300, 681, 260, 300, 714),
    (-33845, 55810, 818, 265, 310, 710),
    (-33965, 55320, 954, 260, 300, 718),
    (-34080, 54830, 1090, 290, 360, 712),
];
/// **The blocks hung up the face above the terrace**, the same way; each one's
/// foot is just under the top of the one before.
pub const HUNG: [(i32, i32, i32, i32, i32, i32); 7] = [
    (-34215, 54460, 1248, 250, 310, 692),
    (-34330, 54100, 1405, 240, 320, 700),
    (-34465, 53740, 1562, 250, 305, 694),
    (-34580, 53380, 1720, 245, 315, 702),
    (-34720, 53020, 1878, 250, 305, 692),
    (-34835, 52660, 2035, 240, 320, 700),
    (-34965, 52300, 2192, 250, 310, 694),
];
/// **The rest shelf**: broad, its top 23.5 m up.
pub const SHELF: (i32, i32, i32, i32, i32, i32) = (-35080, 51750, 2350, 480, 400, 692);
/// The first of the swaying slabs that is still there: those below it gave way
/// to the fixed blocks, and the gap over the shelf is left by it.
pub const FIRST_SLAB: i32 = 4;

/// The middle of each slab and its top, in the order up.
pub fn slab_places() -> Vec<((i32, i32), i32)> {
    let mut out = Vec::new();
    for k in FIRST_SLAB..SLABS {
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
    // The blocks from the ground to the terrace, then up the face.
    for &(x, z, top, half, wide, turn) in &FOOT {
        block(
            &mut part.solids,
            (x, z),
            (TOP - SINK, TOP + top),
            (half, wide),
            turn,
        );
    }
    let mut under = FOOT[FOOT.len() - 1].2;
    for &(x, z, top, half, wide, turn) in HUNG.iter().chain([&SHELF]) {
        block(
            &mut part.solids,
            (x, z),
            (TOP + under - 20, TOP + top),
            (half, wide),
            turn,
        );
        under = top;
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
