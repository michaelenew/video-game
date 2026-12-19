//! **The two walls on the skyline over the way down, as rock**: the chimney
//! (`layout::CHIMNEY`, the wall a body kicks up against the Lip's face) and
//! the spill's rib (the buttress on the face over `x` 44 to 50). They were
//! plain boxes -- a 12 by 2 by 18 slab, a 6 by 2 rib -- and the first thing
//! seen against the sky from every terrace under them, with four ruled edges
//! and a ruled top (the owner, 2026-12-08: "natural terrain needs to have a
//! natural shape to it"). They are now [`CRAGS`], one outline each, and
//! **nothing else says what shape they are**: the collision ([`slices`]) is
//! tiled to it, and what draws them should read the same table.
//!
//! **Data, in centimetres, `x` and `z` only**, a closed polygon each, the
//! section at the foot ([`Crag::bottom`]). It is *monotone in `x`* (a line at
//! any `x` crosses it twice and no more), as [`super::ledge`]'s rocks are, so
//! a section is a span of `z` at every `x`. **It leans back as it rises**
//! (batter): by the top ([`Crag::top`]) the side away from the face has
//! come in by [`Crag::lean`] toward it, in proportion to how far from the
//! face a point of the outline is (nothing at the face, all of it at the
//! far side), and each end by [`Crag::ends`], so the crown is narrower and
//! shallower than the foot and never wider. The section at any height is the
//! foot's, moved so, in integers.
//!
//! **What stays true of the chimney.** The way back up is a kick from the
//! Lip's face to the wall four metres across from it, and from it back
//! (`tests/underfall.rs`), so the wall's *face side stays put*: the lean is
//! all on the side a climber is not on, and the front is dead straight on its line (a gap a quarter metre wider is
//! enough to fail the Champion's kick, `tests/underfall.rs`), and the wall
//! stands where it stood, at `x` 0 to 12 at its foot, a metre
//! in at each end at its top, so it ends where it ended and the control
//! (the harness fails three metres outside it) is the same.
//!
//! **The collision is inside the drawn section**, by a few tenths of a metre
//! ([`TOLERANCE`]): tiled in bands of height, each as tall as the section
//! stays within the tolerance of itself, and in each band in slices along
//! `x` (a slice runs on while the edge stays within the tolerance, up to
//! its [`Crag::step`]). A straight stretch is one box and only a slope or a
//! lump is fine. Every box is `Material::Rock`.

use crate::arena::{Material, Solid};

use super::layout::{LANDING_Y, LIP_Y};

/// One wall of the skyline.
#[derive(Clone, Copy, Debug)]
pub struct Crag {
    pub name: &'static str,
    /// The height of its foot and its crown, in whole metres.
    pub bottom: i32,
    pub top: i32,
    /// How far the far side of it has come in toward the face by the crown,
    /// centimetres; and how far each end has come in.
    pub lean: i32,
    pub ends: i32,
    /// The widest a slice of the collision may be, in centimetres.
    pub step: i32,
    /// The closed outline at the foot, `(x, z)` in centimetres.
    pub outline: &'static [(i32, i32)],
}

/// How far the boxes of a crag may be from its section, centimetres: a
/// slice or a band runs on while the edge it follows stays within this of
/// itself.
pub const TOLERANCE: i32 = 25;

/// The least a box of a crag is across, centimetres.
const LEAST: i32 = 50;

/// **The chimney's wall**: `x` 0 to 12, its front on `z` 29 exactly (four
/// metres off the face, `layout::CHIMNEY_GAP`), its
/// back at 32 to 33 at the foot and leaning to the front as it rises, its
/// ends rounded. It stands on the landing and is three metres over the Lip
/// at the top, so a wall-jump up it ends on a catch.
const CHIMNEY_WALL: &[(i32, i32)] = &[
    // The front, west to east: straight, on the line a climber kicks off.
    (20, 2900),
    (600, 2900),
    (1180, 2900),
    // The east end, rounded.
    (1200, 2960),
    (1200, 3150),
    // The back, east to west, lumped.
    (1150, 3320),
    (930, 3280),
    (700, 3345),
    (460, 3290),
    (230, 3330),
    (25, 3290),
    // The west end.
    (0, 3200),
    (0, 3030),
];

/// **The spill's rib**: the buttress on the face over `x` 44 to 50, the
/// channel a small fall will run down. Its side on the face is the face
/// (straight, because the cliff is), the other runs out from it two to
/// three metres at the foot and leans back to one to two at the top.
const SPILL_RIB: &[(i32, i32)] = &[
    // On the face, west to east.
    (4420, 2500),
    (4700, 2500),
    (4980, 2500),
    // The east end.
    (5000, 2580),
    (4990, 2700),
    // Out from the face, east to west.
    (4930, 2770),
    (4820, 2715),
    (4700, 2790),
    (4580, 2725),
    (4470, 2775),
    // The west end.
    (4410, 2690),
    (4400, 2590),
];

/// **Every wall of the skyline**, the chimney first.
pub const CRAGS: [Crag; 2] = [
    Crag {
        name: "the chimney's wall",
        bottom: LANDING_Y,
        top: LIP_Y + 3,
        lean: 170,
        ends: 100,
        step: 300,
        outline: CHIMNEY_WALL,
    },
    Crag {
        name: "the spill's rib",
        bottom: LANDING_Y,
        top: LIP_Y,
        lean: 100,
        ends: 70,
        step: 300,
        outline: SPILL_RIB,
    },
];

/// The least and greatest `x` and `z` of a crag's outline at the foot.
fn extent(c: &Crag) -> (i32, i32, i32, i32) {
    let xs = c.outline.iter().map(|p| p.0);
    let zs = c.outline.iter().map(|p| p.1);
    (
        xs.clone().min().unwrap_or(0),
        xs.max().unwrap_or(0),
        zs.clone().min().unwrap_or(0),
        zs.max().unwrap_or(0),
    )
}

/// **The section at a height** (centimetres): the foot's outline, its far
/// side come in toward the face and its ends toward the middle by what the
/// height is of the way to the crown.
pub fn section(c: &Crag, y: i32) -> Vec<(i32, i32)> {
    let (x0, x1, z0, z1) = extent(c);
    let (num, den) = (
        (y - c.bottom * 100).clamp(0, (c.top - c.bottom) * 100) as i64,
        ((c.top - c.bottom) * 100).max(1) as i64,
    );
    let (width, depth) = ((x1 - x0).max(1) as i64, (z1 - z0).max(1) as i64);
    let mid = (x0 + x1) as i64 / 2;
    let narrowed = width - 2 * c.ends as i64 * num / den;
    c.outline
        .iter()
        .map(|&(x, z)| {
            let far = (z - z0) as i64;
            let z = z as i64 - c.lean as i64 * far * num / (depth * den);
            let x = mid + (x as i64 - mid) * narrowed / width;
            (x as i32, z as i32)
        })
        .collect()
}

/// The span of `z` a polygon leaves at `x`, lowest to highest point of its
/// boundary on that line, or nothing outside it.
pub fn span_of(poly: &[(i32, i32)], x: i32) -> Option<(i32, i32)> {
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    let n = poly.len();
    for i in 0..n {
        let ((x0, z0), (x1, z1)) = (poly[i], poly[(i + 1) % n]);
        if x < x0.min(x1) || x > x0.max(x1) {
            continue;
        }
        if x0 == x1 {
            lo = lo.min(z0.min(z1));
            hi = hi.max(z0.max(z1));
        } else {
            let z = z0 + ((z1 - z0) as i64 * (x - x0) as i64 / (x1 - x0) as i64) as i32;
            lo = lo.min(z);
            hi = hi.max(z);
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// The least and greatest `x` of a polygon.
fn x_range(poly: &[(i32, i32)]) -> (i32, i32) {
    (
        poly.iter().map(|p| p.0).min().unwrap_or(0),
        poly.iter().map(|p| p.0).max().unwrap_or(0),
    )
}

/// How far apart two heights are sampled when a band is made.
const LEVEL: i32 = 50;

/// Whether the section at `y1` is within the tolerance of the one at `y0`
/// all along, so a box from the one to the other is inside both.
fn same_within(c: &Crag, y0: i32, y1: i32) -> bool {
    let (a, b) = (section(c, y0), section(c, y1));
    let (ax, bx) = (x_range(&a), x_range(&b));
    if (ax.0 - bx.0).abs() > 2 * TOLERANCE || (ax.1 - bx.1).abs() > 2 * TOLERANCE {
        return false;
    }
    // Away from the rounded ends, where an edge is steep across and a few
    // centimetres of `x` is a long way in `z`: the box there is what every
    // section of its band leaves in common, which is inside them all.
    let mut x = ax.0.max(bx.0) + 150;
    while x <= ax.1.min(bx.1) - 150 {
        match (span_of(&a, x), span_of(&b, x)) {
            (Some(p), Some(q)) => {
                if (p.0 - q.0).abs() > TOLERANCE || (p.1 - q.1).abs() > TOLERANCE {
                    return false;
                }
            }
            _ => return false,
        }
        x += 25;
    }
    true
}

/// **A crag's collision**, tiled to its sections: bands of height, each as
/// tall as the section stays within [`TOLERANCE`] of itself, and in each
/// band boxes along `x` as much of `z` as every section of the band leaves
/// across the whole of the slice, in to a quarter metre.
pub fn slices(c: &Crag) -> Vec<Solid> {
    const QUANT: i32 = 25;
    const GRID: i32 = 25;
    let (bottom, top) = (c.bottom * 100, c.top * 100);
    let mut out = Vec::new();
    let mut y0 = bottom;
    while y0 < top {
        let mut y1 = (y0 + LEVEL).min(top);
        while y1 < top && same_within(c, y0, (y1 + LEVEL).min(top)) {
            y1 = (y1 + LEVEL).min(top);
        }
        // The band's sections, every `LEVEL` of it.
        let mut levels = Vec::new();
        let mut y = y0;
        while y < y1 {
            levels.push(section(c, y));
            y += LEVEL;
        }
        levels.push(section(c, y1));
        let west = levels.iter().map(|s| x_range(s).0).max().unwrap_or(0);
        let east = levels.iter().map(|s| x_range(s).1).min().unwrap_or(0);
        // What every section leaves at `x`, in common.
        let common = |x: i32| -> Option<(i32, i32)> {
            let (mut lo, mut hi) = (i32::MIN, i32::MAX);
            for s in &levels {
                let (a, b) = span_of(s, x)?;
                lo = lo.max(a);
                hi = hi.min(b);
            }
            (lo < hi).then_some((lo, hi))
        };
        let mut x = west;
        while x < east {
            let cell = |x0: i32| -> Option<(i32, i32)> {
                let x1 = (x0 + GRID).min(east);
                let (a, b) = (common(x0)?, common(x1 - 1)?);
                Some((a.0.max(b.0), a.1.min(b.1)))
            };
            let Some((mut lo, mut hi)) = cell(x) else {
                x += GRID;
                continue;
            };
            let (mut lo_least, mut hi_most) = (lo, hi);
            let mut x1 = (x + GRID).min(east);
            while x1 < east && x1 - x < c.step {
                let Some((l, h)) = cell(x1) else { break };
                let (nlo, nhi) = (lo.max(l), hi.min(h));
                if nlo - lo_least.min(l) > TOLERANCE
                    || hi_most.max(h) - nhi > TOLERANCE
                    || nlo >= nhi
                {
                    break;
                }
                lo = nlo;
                hi = nhi;
                lo_least = lo_least.min(l);
                hi_most = hi_most.max(h);
                x1 = (x1 + GRID).min(east);
            }
            let (qlo, qhi) = (
                (lo + QUANT - 1).div_euclid(QUANT) * QUANT,
                hi.div_euclid(QUANT) * QUANT,
            );
            if qhi - qlo >= LEAST {
                out.push(Solid::cm([x, y0, qlo], [x1, y1, qhi], Material::Rock));
            }
            x = x1;
        }
        y0 = y1;
    }
    out
}

/// **Every crag's collision**, the chimney's then the spill's.
pub fn pieces() -> Vec<Solid> {
    CRAGS.iter().flat_map(slices).collect()
}

/// The chimney's front, `z` in centimetres at `x` (centimetres), at the
/// height `y`: what a body in the slot kicks off. For the play checks.
pub fn chimney_front(x: i32, y: i32) -> Option<i32> {
    span_of(&section(&CRAGS[0], y), x).map(|s| s.0)
}
