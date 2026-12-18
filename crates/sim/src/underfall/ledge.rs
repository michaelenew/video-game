//! **The way down, as rock** (the owner, 2026-12-08: "natural terrain needs
//! to have a natural shape to it"; and the rig's route search the same day:
//! every fall off the way down must be free). The landing was a flat tan box
//! with a ruled front, the footing along the face an eighty-metre ruled
//! strip, and under them three pillars and three aprons -- islands in a
//! void, nearly every edge of which was a twenty- or thirty-metre fall. They
//! are now [`ROCKS`], one outline each, and **nothing else says what shape
//! they are**: the collision ([`slices`], tiled to the outline as `lip.rs`
//! tiles the Lip's edge) and the renderer (`game::forms::ledge`, which draws
//! the top and the rock under it from the same points) both read the table,
//! as `rent.rs` and `cover.rs` are read.
//!
//! **The way down is a stair of terraces** ([`TERRACE_ONE`] and the two
//! after it): the landing and the footing at 36, then three terraces, each
//! nine metres under the last -- which is the fall that costs nothing -- and
//! each reaching eight metres past the front of the one above, which is as
//! far as a body walking off an edge is carried in the time it takes to fall
//! nine (about six; a run with the jump held goes further, and is not asked
//! to be caught). So nobody walking off the way down, off the spawn's spur or
//! off the footing anywhere, falls further than nine metres onto rock, and
//! the third terrace's front is where the plain begins, eight metres under
//! it. Their ends are rounded off into the mountainside. They were generated
//! once, from the fronts of the tiers above (dilated by the length of a
//! fall, lumped by a few metres of noise, each vertex nudged so that no
//! front runs straight for six metres), and are data now: nothing here
//! computes them.
//!
//! **Data, in whole metres, `x` and `z` only**, a closed polygon each, listed
//! in order round it. Heights are the ledges' own (`layout::ledges`): a rock
//! is a top and a bottom and an outline. A terrace's outline starts and ends
//! on the Lip's face and its back is the face, as far under the rock above
//! as it goes; its *collision* starts where something can stand
//! ([`Rock::under`]). Like `lip::EDGE` and `rent::OUTLINE` it is a table and
//! a few integer queries, nothing in the snapshot.
//!
//! **What an outline may be.** It is *monotone in `x`*: a line at any `x`
//! crosses it twice and no more, so a rock is a span of `z` at every `x` (the
//! collision is tiled by that, and the drawing's grid). It never runs
//! straight for more than six metres (`tests/underfall_rocks.rs`: edges that
//! turn by less than a few degrees are one run), except where it lies on the
//! Lip's face (`layout::FACE`), which is straight because the cliff is. And
//! it lies inside the box [`layout::ledges`] gives each tier.
//!
//! **The collision is inside the drawn edge**, by up to a metre where the
//! edge is steep (a slice runs on while the edge stays within
//! [`TOLERANCE`] of itself, its `z` the least the outline leaves across it,
//! rounded inward to a quarter metre): a body is never held up over air.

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
    /// The widest a slice of the collision may be, in centimetres.
    pub step: i32,
    /// The rocks this one is under the front of (their indices in
    /// [`ROCKS`]), or none for a rock that stands against the Lip's face:
    /// its collision begins two metres under the least their fronts are
    /// within six metres either way, and the face where there are none
    /// ([`back_cm`]). The outline of a terrace runs back to the face, under
    /// the rock above it, where nothing can see or stand; there is nothing
    /// to tile.
    pub under: &'static [usize],
    /// The closed outline, `(x, z)` in metres.
    pub outline: &'static [(i32, i32)],
}

/// **The footing along the face, west of the landing**: a shelf on the
/// cliff, four to nine metres deep at the landing's level, so that a step off
/// the Lip's front anywhere lands nine free metres down and not thirty-six --
/// and from its edge the first terrace is nine metres more.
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

/// **The footing, east of the landing**: seven metres deep or more where the
/// small fall's rib stands on the face (`x` 44 to 50), which takes two of the
/// nine, so that a walk off the Lip there still lands on it.
const FOOTING_EAST: &[(i32, i32)] = &[
    (21, 25),
    (21, 31),
    (25, 34),
    (29, 31),
    (33, 33),
    (38, 32),
    (42, 34),
    (45, 34),
    (48, 35),
    (53, 34),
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
/// its front, lobes between them, the chimney's slot (`x` 0 to 12) along its
/// back. **The west lobe's front is broken** (2026-12-09: it was a flat grey
/// top with a straight front in the first frame): headlands two metres across
/// and notches a metre or two deep, nowhere further out than it was, so every
/// walk off it still lands on the terrace.
const LANDING: &[(i32, i32)] = &[
    (-50, 25),
    (-50, 31),
    (-49, 34),
    (-47, 36),
    (-45, 39),
    (-43, 38),
    (-41, 40),
    (-39, 38),
    (-37, 41),
    (-35, 39),
    (-33, 40),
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

/// **The first terrace**, nine metres under the landing (`y` 27) and the
/// footing: the ground the first fall lands on, from `x` -108 to 108, its front
/// eight metres out from the front of what is over it (the landing's lobes, the
/// footing's broken edge) and its ends rounded off into the mountainside.
const TERRACE_ONE: &[(i32, i32)] = &[
    (-108, 25),
    (-106, 30),
    (-104, 33),
    (-102, 38),
    (-100, 41),
    (-97, 41),
    (-94, 42),
    (-90, 45),
    (-86, 44),
    (-83, 44),
    (-80, 44),
    (-76, 43),
    (-72, 43),
    (-68, 45),
    (-65, 45),
    (-61, 44),
    (-57, 45),
    (-53, 43),
    (-50, 45),
    (-47, 48),
    (-43, 50),
    (-39, 51),
    (-35, 50),
    (-31, 52),
    (-28, 48),
    // **The notch** (F4, `docs/world/fall-lures-a.md`): a ragged V cut back
    // into the front along the sight line from the wake spot to the fall's
    // foot, 12 m wide at the mouth. It is shallow: the catch rule
    // (`tests/underfall_rocks.rs`) keeps every tier 6.5 m past the one above,
    // and the landing's front is at 40 to 41 m here, so the notch's floor
    // stays near 47 m (about 4 m back from the front, not 13).
    (-25, 49),
    (-23, 48),
    (-21, 47),
    (-20, 47),
    (-19, 48),
    (-17, 48),
    (-16, 50),
    (-14, 49),
    (-13, 50),
    (-9, 50),
    (-6, 48),
    (-2, 48),
    (1, 50),
    (5, 50),
    (9, 52),
    (12, 51),
    (15, 51),
    (19, 48),
    (21, 47),
    (24, 44),
    (28, 45),
    (32, 43),
    (36, 43),
    (39, 45),
    (43, 43),
    (47, 45),
    (50, 43),
    (54, 45),
    (57, 42),
    (61, 44),
    (65, 43),
    (69, 44),
    (73, 43),
    (76, 43),
    (80, 42),
    (84, 42),
    (87, 41),
    (91, 41),
    (94, 43),
    (98, 44),
    (101, 39),
    (103, 37),
    (105, 32),
    (107, 29),
    (108, 25),
];

/// **The second terrace** (`y` 18): eight metres past the first's front.
const TERRACE_TWO: &[(i32, i32)] = &[
    (-116, 25),
    (-114, 30),
    (-112, 33),
    (-110, 38),
    (-108, 41),
    (-106, 46),
    (-104, 49),
    (-100, 51),
    (-96, 52),
    (-93, 54),
    (-89, 54),
    (-85, 55),
    (-82, 54),
    (-78, 55),
    (-74, 54),
    (-71, 55),
    (-67, 55),
    (-63, 56),
    (-60, 55),
    (-56, 55),
    (-52, 56),
    (-49, 59),
    (-46, 60),
    (-42, 60),
    (-38, 62),
    (-35, 61),
    (-32, 61),
    (-29, 60),
    (-26, 60),
    (-23, 61),
    (-19, 61),
    (-16, 59),
    (-12, 62),
    (-8, 59),
    (-5, 58),
    (-1, 59),
    (2, 59),
    (6, 62),
    (10, 62),
    (13, 60),
    (17, 62),
    (21, 60),
    (24, 57),
    (28, 55),
    (31, 55),
    (35, 54),
    (39, 56),
    (43, 54),
    (46, 54),
    (50, 53),
    (54, 56),
    (58, 55),
    (62, 55),
    (65, 54),
    (69, 55),
    (73, 53),
    (76, 53),
    (80, 52),
    (83, 53),
    (87, 52),
    (90, 52),
    (93, 53),
    (97, 53),
    (100, 55),
    (103, 53),
    (105, 49),
    (107, 47),
    (109, 44),
    (111, 39),
    (113, 36),
    (115, 31),
    (116, 25),
];

/// **The third** (`y` 9), whose front the plain begins at.
const TERRACE_THREE: &[(i32, i32)] = &[
    (-124, 25),
    (-122, 30),
    (-120, 33),
    (-118, 38),
    (-116, 41),
    (-114, 46),
    (-112, 49),
    (-110, 54),
    (-108, 57),
    (-105, 60),
    (-101, 62),
    (-98, 62),
    (-94, 64),
    (-90, 65),
    (-86, 65),
    (-82, 66),
    (-78, 66),
    (-74, 65),
    (-70, 66),
    (-66, 65),
    (-62, 67),
    (-59, 64),
    (-56, 67),
    (-53, 68),
    (-49, 68),
    (-45, 69),
    (-42, 71),
    (-39, 71),
    (-35, 70),
    (-32, 71),
    (-29, 70),
    (-25, 72),
    (-21, 72),
    (-17, 71),
    (-13, 73),
    (-10, 72),
    (-7, 70),
    (-3, 69),
    (1, 69),
    (4, 72),
    (7, 72),
    (10, 71),
    (14, 71),
    (18, 72),
    (21, 71),
    (25, 68),
    (28, 68),
    (32, 65),
    (36, 66),
    (39, 65),
    (43, 65),
    (46, 64),
    (49, 65),
    (53, 65),
    (57, 67),
    (61, 64),
    (65, 66),
    (69, 65),
    (73, 63),
    (76, 64),
    (80, 61),
    (84, 62),
    (87, 62),
    (90, 62),
    (94, 64),
    (98, 65),
    (102, 64),
    (105, 64),
    (107, 61),
    (109, 56),
    (111, 53),
    (113, 48),
    (115, 45),
    (117, 40),
    (119, 37),
    (121, 32),
    (123, 29),
    (124, 25),
];

/// **Every rock of the way down.** The footings and the landing are the top
/// tier (`y` 36), the terraces the three below it, each nine metres under
/// the last: **every edge of one drops onto the next, nine metres, which
/// costs nothing**, and nothing is further from an edge than the walk of a
/// fall's length (`tests/underfall_catch.rs` walks every edge of every rock,
/// for every mover, and asks the worst). All of them stand on the ground.
///
/// `under` is for the collision only (see [`slices`]): a terrace's outline
/// runs back to the Lip's face, under the rock above it, where nothing can
/// see or stand, and its boxes begin under the front of that rock instead --
/// so there are no boxes where there is nothing but rock, and none of the
/// terraces' near the spawn.
pub const ROCKS: [Rock; 6] = [
    Rock {
        name: "the footing, west",
        top: LANDING_Y,
        bottom: -2,
        step: 300,
        under: &[],
        outline: FOOTING_WEST,
    },
    Rock {
        name: "the footing, east",
        top: LANDING_Y,
        bottom: -2,
        step: 300,
        under: &[],
        outline: FOOTING_EAST,
    },
    Rock {
        name: "the landing",
        top: LANDING_Y,
        bottom: -2,
        step: 200,
        under: &[],
        outline: LANDING,
    },
    Rock {
        name: "the first terrace",
        top: LANDING_Y - 9,
        bottom: -2,
        step: 300,
        under: &[0, 1, 2],
        outline: TERRACE_ONE,
    },
    Rock {
        name: "the second terrace",
        top: LANDING_Y - 18,
        bottom: -2,
        step: 300,
        under: &[3],
        outline: TERRACE_TWO,
    },
    Rock {
        name: "the third terrace",
        top: LANDING_Y - 27,
        bottom: -2,
        step: 300,
        under: &[4],
        outline: TERRACE_THREE,
    },
];

/// Which rocks are the tiers of the way (the landing is the first, the
/// terraces follow): the index into [`ROCKS`] of ledge `i` of
/// `layout::ledges()`.
pub const fn of_ledge(i: usize) -> usize {
    2 + i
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

/// How far the boxes of a rock may be from its outline, in centimetres: a
/// slice runs on while the edge it follows stays within this of itself
/// (and no further than the rock's `step`).
const TOLERANCE: i32 = 75;

/// What a rock's collision starts at in `z` at `x` (centimetres, both): the
/// face for a rock that stands against it, and for one that is
/// [`Rock::under`] others, two metres under the least their fronts are
/// within six metres either way -- a smooth line, not their lumps -- or the
/// face where none of them is.
pub fn back_cm(r: &Rock, x: i32) -> i32 {
    if r.under.is_empty() {
        return FACE * 100;
    }
    let mut least = i32::MAX;
    for dx in (-600..=600).step_by(150) {
        let front = r
            .under
            .iter()
            .filter_map(|&u| bounds_cm(&ROCKS[u], x + dx).map(|b| b.1))
            .max();
        least = least.min(front.unwrap_or(FACE * 100 + 200));
    }
    (least - 200).max(FACE * 100)
}

/// The span of `z` the collision leaves at `x` (centimetres), or nothing.
fn span_at(r: &Rock, x: i32) -> Option<(i32, i32)> {
    let (s, n) = spans_cm(r, x);
    (n > 0).then(|| (s[0].0.max(back_cm(r, x)), s[0].1))
}

/// **A rock's collision**, tiled to its outline: boxes from its foot to its
/// top, each as much of `z` as the outline leaves across the whole of its
/// slice, in to a quarter metre. **A slice runs on as long as the edge it
/// follows does not move by more than [`TOLERANCE`]** (up to the rock's
/// `step`), so a straight stretch is one box and only a slope is fine --
/// the rock is tiled with few, big boxes, as many as the edge needs and no
/// more. A body is never held up over air: the collision is inside the
/// drawn edge, by a few tenths of a metre, more on a steep wall.
pub fn slices(r: &Rock) -> Vec<Solid> {
    const QUANT: i32 = 25;
    const GRID: i32 = 25;
    let (west, east) = x_range(r);
    let (west, east) = (west * 100, east * 100);
    let mut out: Vec<Solid> = Vec::new();
    let mut x = west;
    while x < east {
        // The span at both ends of a cell of the grid, in common.
        let cell = |x0: i32| -> Option<(i32, i32)> {
            let x1 = (x0 + GRID).min(east);
            let (a, b) = (span_at(r, x0)?, span_at(r, x1 - 1)?);
            Some((a.0.max(b.0), a.1.min(b.1)))
        };
        let Some((mut lo, mut hi)) = cell(x) else {
            x += GRID;
            continue;
        };
        let (mut lo_least, mut hi_most) = (lo, hi);
        let mut x1 = (x + GRID).min(east);
        while x1 < east && x1 - x < r.step {
            let Some((l, h)) = cell(x1) else { break };
            let (nlo, nhi) = (lo.max(l), hi.min(h));
            if nlo - lo_least.min(l) > TOLERANCE || hi_most.max(h) - nhi > TOLERANCE || nlo >= nhi {
                break;
            }
            lo = nlo;
            hi = nhi;
            lo_least = lo_least.min(l);
            hi_most = hi_most.max(h);
            x1 = (x1 + GRID).min(east);
        }
        // In to a quarter metre: the low edge up, the high edge down.
        let (qlo, qhi) = (
            (lo + QUANT - 1).div_euclid(QUANT) * QUANT,
            hi.div_euclid(QUANT) * QUANT,
        );
        if qlo < qhi {
            out.push(Solid::cm(
                [x, r.bottom * 100, qlo],
                [x1, r.top * 100, qhi],
                Material::Rock,
            ));
        }
        x = x1;
    }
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

/// **The way down, as solids**: the carrier of each rock in the order of
/// [`ROCKS`] (the slice the renderer draws the rock's whole mesh from), and
/// every other slice (which it does not draw).
///
/// **The carrier is the broadest slice that holds the camera off**
/// (`Solid::holds_the_camera`), not the last. A box the camera may pass
/// through is drawn in a paint with a window cut along the line from the eye
/// to the fighter (`game::window`), and the whole rock's mesh hangs from its
/// carrier: a rock whose last slice was a sliver of its rounded end (a
/// metre or less across) was drawn with that window, and a low camera cut a
/// hole in the third terrace's top six metres across (the straight-edged
/// green patch of `docs/world/lip/built/serves_lowest_terrace.png`: the land
/// eight metres under it, through the window, and its ghost on the far end
/// of the rock, where nothing was near the line). Every slice is a box of
/// the collision either way; only which of them the mesh is hung from moves.
pub fn pieces() -> (Vec<Solid>, Vec<Solid>) {
    let mut carriers = Vec::new();
    let mut rest = Vec::new();
    for r in ROCKS.iter() {
        let mut s = slices(r);
        let best = (0..s.len()).max_by_key(|&i| {
            let b = &s[i];
            (b.holds_the_camera(), b.max.x.raw() - b.min.x.raw(), i)
        });
        if let Some(i) = best {
            carriers.push(s.remove(i));
        }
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
