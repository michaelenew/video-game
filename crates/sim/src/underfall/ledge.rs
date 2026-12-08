//! **The way down, as rock** (the owner, 2026-12-08: "natural terrain needs
//! to have a natural shape to it"). The landing was a flat tan box with a
//! ruled front, the three pillars boxes with four straight sides, the aprons
//! under the gaps slabs, the footing along the face an eighty-metre ruled
//! strip. They are now [`ROCKS`], one outline each, and **nothing else says
//! what shape they are**: the collision ([`slices`], tiled to the outline as
//! `lip.rs` tiles the Lip's edge) and the renderer (`game::forms::ledge`,
//! which draws the top and the rock under it from the same points) both read
//! the table, as `rent.rs` and `cover.rs` are read.
//!
//! **Data, in whole metres, `x` and `z` only**, a closed polygon each, listed
//! in order round it. Heights are the ledges' own (`layout::ledges`): a rock
//! is a top and a bottom and an outline. Like `lip::EDGE` and `rent::OUTLINE`
//! it is a table and a few integer queries, nothing in the snapshot.
//!
//! **What an outline may be.** It is *monotone in `x`*: a line at any `x`
//! crosses it twice and no more, so a rock is a span of `z` at every `x` (the
//! collision is tiled by that, and the drawing's grid). It never runs straight
//! for more than six metres (`tests/underfall_rocks.rs`: edges that turn by less than a
//! few degrees are one run), except where it lies on the Lip's face
//! (`layout::FACE`), which is straight because the cliff is. And it lies
//! inside the box [`layout::ledges`] gives each ledge, so that the way down is
//! as far apart as it was: the gaps are still four metres at the places the
//! way crosses them, and wider elsewhere, as broken rock is.
//!
//! **The collision is inside the drawn edge**, by up to a metre where the
//! edge is steep (a slice is `step` centimetres of `x`, its `z` the least the
//! outline leaves across it, rounded inward to a quarter metre): a body is
//! never held up over air.

use crate::arena::{Material, Solid};

use super::layout::{FACE, LANDING_Y};

/// One rock of the way down.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub name: &'static str,
    /// The height of its top, and of its foot, in whole metres. A column
    /// stands on the ground (`-2`); a shelf hangs on the cliff or is a slab.
    pub top: i32,
    pub bottom: i32,
    /// How wide a slice of the collision is, in centimetres.
    pub step: i32,
    /// The closed outline, `(x, z)` in metres.
    pub outline: &'static [(i32, i32)],
}

/// **The footing along the face, west of the landing**: a shelf on the
/// cliff, four to nine metres deep at the landing's level, so that a step off
/// the Lip's front anywhere lands nine free metres down and not thirty-six.
const FOOTING_WEST: &[(i32, i32)] = &[
    (-130, 25),
    (-130, 30),
    (-125, 31),
    (-122, 34),
    (-119, 32),
    (-114, 34),
    (-110, 31),
    (-107, 30),
    (-103, 30),
    (-99, 32),
    (-95, 33),
    (-92, 32),
    (-88, 34),
    (-84, 32),
    (-79, 34),
    (-76, 33),
    (-73, 34),
    (-70, 33),
    (-65, 34),
    (-60, 34),
    (-55, 33),
    (-52, 31),
    (-50, 31),
    (-50, 25),
];

/// **The footing, east of the landing.**
const FOOTING_EAST: &[(i32, i32)] = &[
    (21, 25),
    (21, 31),
    (25, 34),
    (29, 31),
    (33, 33),
    (38, 31),
    (42, 33),
    (45, 30),
    (48, 33),
    (53, 33),
    (58, 32),
    (61, 34),
    (66, 34),
    (71, 32),
    (76, 33),
    (80, 33),
    (84, 32),
    (88, 30),
    (93, 31),
    (97, 34),
    (101, 31),
    (105, 33),
    (108, 31),
    (113, 31),
    (117, 32),
    (120, 31),
    (123, 31),
    (127, 32),
    (130, 30),
    (130, 25),
];

/// **The landing**: sixteen metres deep at its deepest, bays taken out of
/// its front, a lobe toward the first pillar where the way crosses (`x` 9 to
/// 14, `z` 40-41), the chimney's slot (`x` 0 to 12) along its back.
const LANDING: &[(i32, i32)] = &[
    (-50, 25),
    (-50, 31),
    (-48, 35),
    (-45, 38),
    (-41, 40),
    (-37, 41),
    (-33, 41),
    (-31, 38),
    (-28, 36),
    (-24, 37),
    (-21, 40),
    (-17, 41),
    (-13, 41),
    (-11, 39),
    (-8, 37),
    (-5, 36),
    (-2, 38),
    (1, 39),
    (4, 41),
    (7, 40),
    (10, 41),
    (12, 40),
    (14, 41),
    (15, 38),
    (17, 36),
    (18, 33),
    (21, 31),
    (21, 25),
];

/// **The first pillar**, 12 m by 8: out from the landing, the way crossing
/// its near side at `x` 9 to 12 and its far side at `x` 12 to 15.
const PILLAR_ONE: &[(i32, i32)] = &[
    (6, 48),
    (7, 46),
    (9, 45),
    (12, 45),
    (14, 46),
    (16, 46),
    (18, 48),
    (18, 50),
    (17, 52),
    (15, 53),
    (12, 53),
    (10, 52),
    (8, 52),
    (6, 50),
];

/// **The second**, the hairpin, 20 m by 8: its near side meets the first
/// pillar's far side at `x` 15 to 17, and a lobe at its south-east corner
/// meets the third's north-west corner at `x` 33.
const PILLAR_TWO: &[(i32, i32)] = &[
    (14, 60),
    (15, 57),
    (17, 57),
    (20, 58),
    (23, 57),
    (26, 58),
    (29, 57),
    (33, 57),
    (34, 60),
    (34, 62),
    (32, 64),
    (29, 65),
    (25, 64),
    (22, 65),
    (19, 63),
    (16, 64),
    (14, 62),
];

/// **The third**, 8 m by 8: back toward the Lip, over the plain.
const PILLAR_THREE: &[(i32, i32)] = &[
    (32, 48),
    (34, 46),
    (36, 45),
    (38, 46),
    (40, 48),
    (40, 50),
    (39, 52),
    (37, 53),
    (33, 53),
    (32, 51),
];

/// **The catch under the first gap**: a slab a metre under the second
/// pillar's top (`layout::aprons`), round the landing's front and the first
/// pillar's foot, so a miss lands on stone ten metres down and not on the
/// plain thirty-six.
const APRON_ONE: &[(i32, i32)] = &[
    (-52, 25),
    (-52, 31),
    (-50, 36),
    (-47, 40),
    (-43, 43),
    (-38, 44),
    (-33, 43),
    (-28, 45),
    (-23, 43),
    (-18, 45),
    (-13, 44),
    (-8, 46),
    (-4, 44),
    (1, 47),
    (3, 51),
    (7, 54),
    (12, 55),
    (17, 54),
    (21, 51),
    (23, 47),
    (24, 43),
    (26, 41),
    (27, 37),
    (28, 35),
    (29, 31),
    (30, 29),
    (30, 25),
];

/// **The catch under the second**.
const APRON_TWO: &[(i32, i32)] = &[
    (0, 53),
    (2, 49),
    (5, 46),
    (10, 45),
    (15, 46),
    (20, 48),
    (24, 51),
    (27, 55),
    (31, 56),
    (31, 62),
    (28, 65),
    (23, 64),
    (18, 65),
    (14, 63),
    (9, 64),
    (6, 61),
    (3, 60),
    (1, 57),
];

/// **The catch under the third.**
const APRON_THREE: &[(i32, i32)] = &[
    (8, 56),
    (10, 52),
    (14, 50),
    (18, 47),
    (22, 46),
    (26, 44),
    (31, 46),
    (36, 44),
    (39, 45),
    (42, 47),
    (45, 50),
    (46, 55),
    (44, 60),
    (40, 63),
    (35, 63),
    (30, 65),
    (25, 63),
    (21, 65),
    (18, 65),
    (14, 63),
    (10, 60),
];

/// **Every rock of the way down.** The shelves are eight metres thick,
/// hung on the face; the landing and the pillars stand on the ground; the
/// aprons are two metres of slab.
pub const ROCKS: [Rock; 9] = [
    Rock {
        name: "the footing, west",
        top: LANDING_Y,
        bottom: LANDING_Y - 8,
        step: 100,
        outline: FOOTING_WEST,
    },
    Rock {
        name: "the footing, east",
        top: LANDING_Y,
        bottom: LANDING_Y - 8,
        step: 100,
        outline: FOOTING_EAST,
    },
    Rock {
        name: "the landing",
        top: LANDING_Y,
        bottom: -2,
        step: 50,
        outline: LANDING,
    },
    Rock {
        name: "the first pillar",
        top: LANDING_Y - 9,
        bottom: -2,
        step: 25,
        outline: PILLAR_ONE,
    },
    Rock {
        name: "the second pillar",
        top: LANDING_Y - 18,
        bottom: -2,
        step: 25,
        outline: PILLAR_TWO,
    },
    Rock {
        name: "the third pillar",
        top: LANDING_Y - 27,
        bottom: -2,
        step: 25,
        outline: PILLAR_THREE,
    },
    Rock {
        name: "the first apron",
        top: LANDING_Y - 10,
        bottom: LANDING_Y - 12,
        step: 50,
        outline: APRON_ONE,
    },
    Rock {
        name: "the second apron",
        top: LANDING_Y - 19,
        bottom: LANDING_Y - 21,
        step: 50,
        outline: APRON_TWO,
    },
    Rock {
        name: "the third apron",
        top: LANDING_Y - 28,
        bottom: LANDING_Y - 30,
        step: 50,
        outline: APRON_THREE,
    },
];

/// Which rocks are the pillars of the way (the landing is the first, the
/// pillars follow): the index into [`ROCKS`] of ledge `i` of
/// `layout::ledges()`.
pub const fn of_ledge(i: usize) -> usize {
    2 + i
}

/// Which rock is the apron under the gap after ledge `i`.
pub const fn of_apron(i: usize) -> usize {
    6 + i
}

/// The least and greatest `x` of a rock's outline, in metres.
pub fn x_range(r: &Rock) -> (i32, i32) {
    let lo = r.outline.iter().map(|p| p.0).min().unwrap_or(0);
    let hi = r.outline.iter().map(|p| p.0).max().unwrap_or(0);
    (lo, hi)
}

/// **The span of `z` the outline leaves open at `x`** (centimetres, both),
/// from the lowest to the highest point of its boundary on that line, or
/// nothing outside it. The edge is the data's own: this is the line, not the
/// tiles.
pub fn bounds_cm(r: &Rock, x: i32) -> Option<(i32, i32)> {
    let mut lo = i32::MAX;
    let mut hi = i32::MIN;
    let n = r.outline.len();
    for i in 0..n {
        let (x0, z0) = r.outline[i];
        let (x1, z1) = r.outline[(i + 1) % n];
        let (a, b) = (x0.min(x1) * 100, x0.max(x1) * 100);
        if x < a || x > b {
            continue;
        }
        if x0 == x1 {
            for z in [z0, z1] {
                lo = lo.min(z * 100);
                hi = hi.max(z * 100);
            }
        } else {
            let z = z0 * 100 + (z1 - z0) * (x - x0 * 100) / (x1 - x0);
            lo = lo.min(z);
            hi = hi.max(z);
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// **The spans the outline leaves at `x`** (centimetres), `x` in
/// centimetres: where a vertical line crosses the boundary, paired off. Edges
/// count from their left end up to, not including, their right, so a vertex
/// is crossed once and a vertical edge not at all. Up to four spans.
pub fn spans_cm(r: &Rock, x: i32) -> ([(i32, i32); 4], usize) {
    let mut zs = [0i32; 8];
    let mut n = 0;
    let len = r.outline.len();
    for i in 0..len {
        let (x0, z0) = r.outline[i];
        let (x1, z1) = r.outline[(i + 1) % len];
        if x0 == x1 {
            continue;
        }
        let (a, b) = (x0.min(x1) * 100, x0.max(x1) * 100);
        if x < a || x >= b {
            continue;
        }
        if n < zs.len() {
            zs[n] = z0 * 100 + (z1 - z0) * (x - x0 * 100) / (x1 - x0);
            n += 1;
        }
    }
    zs[..n].sort_unstable();
    let mut out = [(0, 0); 4];
    let mut k = 0;
    let mut i = 0;
    while i + 1 < n && k < 4 {
        out[k] = (zs[i], zs[i + 1]);
        k += 1;
        i += 2;
    }
    (out, k)
}

/// **A rock's collision**, tiled to its outline: boxes `step` centimetres of
/// `x` across, from its foot to its top, each as much of `z` as the outline
/// leaves across the whole of its slice, rounded in to a quarter metre; level
/// neighbours joined. A body is never held up over air: the collision is
/// inside the drawn edge, by a few tenths of a metre, more on a steep wall.
pub fn slices(r: &Rock) -> Vec<Solid> {
    const QUANT: i32 = 25;
    let (west, east) = x_range(r);
    let mut out: Vec<Solid> = Vec::new();
    let mut run: Option<(i32, i32, (i32, i32))> = None;
    let flush = |out: &mut Vec<Solid>, run: Option<(i32, i32, (i32, i32))>| {
        if let Some((x0, x1, (a, b))) = run {
            out.push(Solid::cm(
                [x0, r.bottom * 100, a],
                [x1, r.top * 100, b],
                Material::Rock,
            ));
        }
    };
    let mut x = west * 100;
    while x < east * 100 {
        let x1 = (x + r.step).min(east * 100);
        // What is open all the way across the slice: the spans at its two
        // ends and its middle, in common.
        let (a, an) = spans_cm(r, x);
        let (b, bn) = spans_cm(r, (x + x1) / 2);
        let (c, cn) = spans_cm(r, x1 - 1);
        for &(lo, hi) in &a[..an] {
            let mut lo = lo;
            let mut hi = hi;
            let mut open = true;
            for (s, sn) in [(&b, bn), (&c, cn)] {
                match s[..sn]
                    .iter()
                    .find(|&&(l, h)| l.max(lo) < h.min(hi))
                    .copied()
                {
                    Some((l, h)) => {
                        lo = lo.max(l);
                        hi = hi.min(h);
                    }
                    None => open = false,
                }
            }
            // In to a quarter metre: the low edge up, the high edge down.
            let lo = (lo + QUANT - 1).div_euclid(QUANT) * QUANT;
            let hi = hi.div_euclid(QUANT) * QUANT;
            if !open || lo >= hi {
                continue;
            }
            run = match run {
                Some((x0, rx, span)) if rx == x && span == (lo, hi) => Some((x0, x1, span)),
                other => {
                    flush(&mut out, other);
                    Some((x, x1, (lo, hi)))
                }
            };
        }
        x = x1;
    }
    flush(&mut out, run);
    out
}

/// **The most of a rock a rectangle can be**, from `x0` to `x1` (centimetres
/// of `x`): the box whose `z` is what the outline leaves open the whole way
/// across, in to a quarter metre. For a play check that runs a body at a
/// stretch of a rock (`tests/underfall.rs`), which wants a box and not an
/// outline; `None` where less than two metres is left.
pub fn core(r: &Rock, x0: i32, x1: i32) -> Option<Solid> {
    let (mut lo, mut hi) = (i32::MIN, i32::MAX);
    let mut x = x0;
    while x <= x1 {
        let (a, b) = bounds_cm(r, x)?;
        lo = lo.max(a);
        hi = hi.min(b);
        x += 25;
    }
    let (lo, hi) = ((lo + 24) / 25 * 25, hi / 25 * 25);
    (hi - lo >= 200).then(|| {
        Solid::cm(
            [x0, r.bottom * 100, lo],
            [x1, r.top * 100, hi],
            Material::Rock,
        )
    })
}

/// **The way down, as solids**: the carrier of each rock (the last of its
/// slices, which the renderer draws the rock's whole mesh from) in the order
/// of [`ROCKS`], and every other slice (which it does not draw).
pub fn pieces() -> (Vec<Solid>, Vec<Solid>) {
    let mut carriers = Vec::new();
    let mut rest = Vec::new();
    for r in ROCKS.iter() {
        let mut s = slices(r);
        carriers.extend(s.pop());
        rest.extend(s);
    }
    (carriers, rest)
}

/// **Which rock is this solid the carrier of**, if any: the index into
/// [`ROCKS`], for the renderer.
pub fn carrier(s: &Solid) -> Option<usize> {
    static CARRIERS: std::sync::OnceLock<Vec<Solid>> = std::sync::OnceLock::new();
    CARRIERS
        .get_or_init(|| pieces().0)
        .iter()
        .position(|c| c == s)
}

/// The Lip's face, where the shelves and the landing meet it: a rock's edge
/// that lies on it is straight because the cliff is.
pub const fn on_the_face(z0: i32, z1: i32) -> bool {
    z0 == FACE && z1 == FACE
}
