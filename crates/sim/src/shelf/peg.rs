//! **S3 the peg**: the absurd one. A grey stem-stump the width of a house,
//! 44 m, cut across the top, breaking through the lid 100 m from the climb-out
//! (the Moorings: a stem's cap, standing clear). A spiral of ledges winds up
//! it from a flight of three dark stones that stand out from the trunk on the
//! side the climb-out is, at the end of the worn way ([`super::way`]): 1.6,
//! 3.1 and 4.6 m, then the first ledge at 6 m. The treads are the mountain's
//! stair's own stone, so both say "a way up" the same way. Each ledge is 1 to
//! 3.7 m above the last, under a Novice's held jump
//! (`tests/underfall_steps.rs`). Across one 5 m gap a
//! hanging root swings (a drift, Earth/root) toward the next ledge. From the
//! top, both horns of the mountain level, the roof flat to the horizon.
//!
//! The trunk is eight drums, each a core and a ring of lumps round a twelve
//! point outline's worth of wobble (no two alike); the ledges are turned slabs
//! on a rising spiral, set into its flank.
//!
//! **Known limit (round 1):** the ledges above 9 m have only the lid under
//! them; the catch-shelf skirt the idea calls for was cut for cost.

use super::{Part, kit::*};
use crate::arena::{Material, Solid, cm};

/// The trunk's middle, centimetres.
pub const PEG: (i32, i32) = (-12600, 61200);
/// The trunk: drums, each as tall as this, its radius at the foot, and how
/// much it tapers drum by drum.
pub const DRUM: i32 = 556;
pub const DRUMS: i32 = 8;
pub const R_FOOT: i32 = 850;
pub const TAPER: i32 = 30;
/// The core's share of the radius (per mille), the ring lumps' distance and
/// size, and how many.
pub const CORE: i32 = 660;
pub const RING_AT: i32 = 740;
pub const RING_R: i32 = 420;
pub const RING_N: i32 = 8;
/// The cut top: its radius and height.
pub const CAP_R: i32 = 600;
pub const CAP_TOP: i32 = 4450;
/// The ledges: their tops over the lid, and the bearing of the first and
/// the step to each next (thousandths of a turn).
pub const TOPS: [i32; 14] = [
    600, 900, 1200, 1570, 1940, 2310, 2680, 3050, 3400, 3700, 3920, 4090, 4220, 4330,
];
pub const FIRST_TURN: i32 = 90;
pub const STEPS: [i32; 13] = [
    139, 139, 139, 167, 167, 250, 153, 153, 139, 139, 139, 139, 139,
];
/// A ledge stands this far out of the trunk's radius (to its middle), is this
/// long (half) and wide (half), and this thick.
pub const OUT: i32 = 90;
pub const HALF: i32 = 320;
pub const WIDE: i32 = 200;
pub const THICK: i32 = 130;
/// **The flight from the ground**, lowest first: each stone's bearing from
/// the trunk (thousandths of a turn), how far out its middle stands, its top
/// over the lid, half its length and width. Each is a tread of dark stone on a
/// heap of broken rock.
pub const START: [(i32, i32, i32, i32, i32); 3] = [
    (897, 1530, 160, 290, 210),
    (962, 1320, 310, 260, 190),
    (8, 1240, 460, 240, 180),
];
/// A tread's thickness.
pub const TREAD: i32 = 90;
/// The hanging root: which ledge it follows, half its length and width, how far
/// from each end it stops, and its swing's frames (a 6 s period).
pub const ROOT_AFTER: usize = 5;
pub const ROOT_HALF: i32 = 100;
pub const ROOT_WIDE: i32 = 90;
pub const ROOT_THICK: i32 = 100;
pub const ROOT_GAP: i32 = 90;
pub const ROOT_GO: u16 = 180;
/// How far outside the ledges' own radius it hangs, clear of the trunk's lumps.
pub const ROOT_OUT: i32 = 210;

/// The trunk's radius at a height over the lid.
pub fn radius_at(h: i32) -> i32 {
    R_FOOT - TAPER * (h / DRUM).min(DRUMS - 1)
}

/// Where each ledge's middle is, and its bearing.
pub fn ledges() -> Vec<((i32, i32), i32)> {
    let mut turn = FIRST_TURN;
    let mut out = Vec::new();
    for (k, &h) in TOPS.iter().enumerate() {
        if k > 0 {
            turn += STEPS[k - 1];
        }
        out.push((polar(PEG, turn, radius_at(h) + OUT), turn));
    }
    out
}

/// The middle of each stone of the flight from the ground, and its top over
/// the lid.
pub fn start() -> [((i32, i32), i32); 3] {
    START.map(|(turn, at, top, _, _)| (polar(PEG, turn, at), top))
}

/// The peg.
pub fn part() -> Part {
    let mut part = Part::default();
    for i in 0..DRUMS {
        let r = R_FOOT - TAPER * i;
        let (y0, y1) = (TOP + i * DRUM - 40, TOP + (i + 1) * DRUM);
        part.solids.push(Solid::round(
            cm(PEG.0),
            cm(PEG.1),
            cm(if i == 0 { TOP - SINK } else { y0 }),
            cm(y1),
            cm(r * CORE / 1000),
            cm(r * CORE / 1000 * 9 / 10),
            Material::Rock,
        ));
        for j in 0..RING_N {
            let turn = 1000 * j / RING_N + 61 * i + jit(0xb3, i, j, 50);
            let d = r * RING_AT / 1000 + jit(0xb4, i, j, 40);
            let (x, z) = polar(PEG, turn, d);
            let rr = r * RING_R / 1000 * (900 + noise(0xb5, i, j) / 5) / 1000;
            part.solids.push(Solid::round(
                cm(x),
                cm(z),
                cm(if i == 0 { TOP - SINK } else { y0 }),
                cm(y1 - noise(0xb6, i, j) / 25),
                cm(rr),
                cm(rr * 880 / 1000),
                Material::Rock,
            ));
        }
    }
    // The cut top.
    part.solids.push(Solid::round(
        cm(PEG.0),
        cm(PEG.1),
        cm(TOP + (DRUMS - 1) * DRUM),
        cm(TOP + CAP_TOP),
        cm(CAP_R),
        cm(CAP_R - 40),
        Material::Rock,
    ));
    // The ledges.
    let places = ledges();
    for (k, &((x, z), turn)) in places.iter().enumerate() {
        let top = TOP + TOPS[k];
        part.solids.push(slab(
            x,
            z,
            top - THICK,
            top,
            HALF,
            WIDE,
            turn + 250,
            Material::Rock,
        ));
    }
    // The flight from the ground.
    for (k, &(turn, at, top, half, wide)) in START.iter().enumerate() {
        let (x, z) = polar(PEG, turn, at);
        step(
            &mut part.solids,
            0xc1 + k as u32,
            (x, z),
            (TOP + top - TREAD, TOP + top),
            (half, wide),
            turn + 250 + jit(0xc0, k as i32, 0, 24),
        );
    }
    // The hanging root across the gap after ledge `ROOT_AFTER`: it swings
    // round the trunk's flank, on the ledges' own radius, from just past one
    // ledge's end toward the next.
    let (t0, t1) = (places[ROOT_AFTER].1, places[ROOT_AFTER + 1].1);
    let ledge_at = radius_at(TOPS[ROOT_AFTER]) + OUT;
    let rad = ledge_at + ROOT_OUT;
    let lead = (HALF + ROOT_GAP + ROOT_HALF) * 159 / ledge_at;
    let (p, q) = (polar(PEG, t0 + lead, rad), polar(PEG, t1 - lead, rad));
    let top = TOP + (TOPS[ROOT_AFTER] + TOPS[ROOT_AFTER + 1]) / 2;
    let root = slab(
        p.0,
        p.1,
        top - ROOT_THICK,
        top,
        ROOT_HALF,
        ROOT_WIDE,
        (t0 + t1) / 2 + 250,
        Material::Wood,
    );
    part.drifts.push(drift(
        root,
        (q.0 - p.0, 0, q.1 - p.1),
        0,
        ROOT_GO,
        0,
        ROOT_GO,
        0,
    ));
    part
}
