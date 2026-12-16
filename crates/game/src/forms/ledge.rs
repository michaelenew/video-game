//! **The way down, drawn as rock** (`sim::underfall::ledge`): the landing,
//! the three pillars, the shelves along the face and the aprons under the
//! gaps, each from the outline the collision is tiled to. They were Sand
//! boxes -- a flat tan slab with a ruled front, columns with four straight
//! sides -- and are now one mesh each, hung from the broadest slice of the
//! rock's collision (its carrier, `arenas::solid_mesh`), in map metres less
//! that slice's middle.
//!
//! **The edge is the outline's**, so the drawing follows what a body can walk
//! to. The collision is inside it, by a few tenths of a metre, so every
//! vertex of the top is at or outside what a body stands on and **only ever
//! dips below the walking surface**, never rises over it:
//!
//! - **the top** is a grid along `x` (a line at every vertex of the outline and
//!   at least every metre between) across the span the outline leaves, flat
//!   at the rock's height, with the last metre before the edge crumbled a
//!   few tenths down and its colour earth; weathered rock with turf in
//!   patches where the Lip's top is turf;
//! - **the face** hangs from every edge of the outline but the one that lies
//!   on the Lip's face, in strata -- soil under the turf, then bands of rock,
//!   each its own colour -- bulging in a little, never out, by slow lumps;
//! - **the underside** of a shelf (a rock that hangs, with air under it) is
//!   drawn flat and dark.
//!
//! Colours are the palette's (`Palette::lip_turf` and its kin), the same as
//! the Lip's: nothing here decides one. One mesh a rock, built once.

use bevy::prelude::*;
use look::{Bounce, Palette};
use sim::underfall::ledge::{self, ROCKS, Rock};

use super::bluff::{Sheet, fbm, mix, noise, scale, smooth};
use crate::shapes::hash01;

/// The span of `z` the outline leaves at `x`, metres.
fn bounds(r: &Rock, x: f32) -> (f32, f32) {
    let (lo, hi) = ledge::bounds_cm(r, (x * 100.0).round() as i32).unwrap_or((0, 0));
    (lo as f32 / 100.0, hi as f32 / 100.0)
}

/// How far the last of the top is crumbled down at the very edge, metres:
/// the rim is a line of falls and shoulders, not a ruled one.
fn rim_dip(seed: u32, x: f32, z: f32) -> f32 {
    0.05 + 0.2 * noise(seed ^ 0x5, x / 2.3, z / 2.3)
}

/// How far down from the top the drawn surface is, `ed` metres in from the
/// edge.
fn dip(seed: u32, x: f32, z: f32, ed: f32) -> f32 {
    rim_dip(seed, x, z) * (1.0 - smooth(0.0, 1.2, ed))
}

/// **Broken ground**: how far the top is humped down from the walking surface,
/// metres. A rock of the way down was a flat slab with a crumbled rim; its top
/// is now lumped in hollows a few metres across where soil and turf gather,
/// and slumped a little in long shelves between them, so it reads as rock
/// that has been rained on for ten thousand years. **Only ever down**: the
/// collision is the walking surface and the drawing never rises over it; and
/// none at the edge, where the rim's own crumble is.
fn relief(seed: u32, x: f32, z: f32, ed: f32) -> f32 {
    let hollow = smooth(0.5, 0.8, fbm(seed ^ 0x77, x / 3.4, z / 3.0));
    let shelf = smooth(0.35, 0.7, noise(seed ^ 0x78, x / 7.0 + 3.0, z / 6.0));
    (0.3 * hollow + 0.12 * shelf) * smooth(0.4, 2.0, ed)
}

/// How much soil and turf a hollow of [`relief`] holds, 0..1: what grows on
/// a slab is in its hollows.
fn soil_held(seed: u32, x: f32, z: f32) -> f32 {
    smooth(0.5, 0.8, fbm(seed ^ 0x77, x / 3.4, z / 3.0))
}

/// The grid lines of a rock along `x`, metres: every vertex of the outline
/// and a line at least every `step` metres.
fn lines(r: &Rock, step: i32) -> Vec<f32> {
    let (west, east) = ledge::x_range(r);
    let mut xs: Vec<i32> = (west..=east).step_by(step as usize).collect();
    xs.extend(r.outline.iter().map(|p| p.0));
    xs.push(east);
    xs.sort_unstable();
    xs.dedup();
    xs.into_iter().map(|x| x as f32).collect()
}

/// **A crack**: where a ridged noise peaks, 0..1 (a thin line, curved, not
/// ruled).
fn ridge(seed: u32, x: f32, y: f32) -> f32 {
    1.0 - (2.0 * noise(seed, x, y) - 1.0).abs()
}

/// **Where the top is jointed**, 0..1: two crossing sets of cracks.
fn jointed(seed: u32, x: f32, z: f32) -> f32 {
    ridge(seed ^ 0x31, x / 3.1, z / 2.7).max(ridge(seed ^ 0x32, x / 4.3 + 9.0, z / 3.6))
}

/// **The beds of a face**: which bed `d` metres down is in, and how far
/// through it (0 at its top, 1 at its foot). They are about three metres
/// thick and **warp with the rock**, rising and sagging slowly along it
/// (`h` is how far along the face), so a bed is a long lens and never a
/// ruled course.
fn bed(seed: u32, h: f32, d: f32) -> (u32, f32) {
    let t = d / 3.3 + 2.2 * fbm(seed ^ 0x42, h / 19.0, d / 23.0);
    let band = t.floor();
    (band as i32 as u32, t - band)
}

/// **How hard a bed is**, 0 (a soft bed that has weathered back) to 1 (one
/// that stands out as a ledge): the pale, forward ones.
fn hardness(seed: u32, band: u32) -> f32 {
    hash01(seed ^ 0x46, band, 9)
}

/// How far the face bulges in at `d` metres down: in slow lumps and in the
/// soft beds, none at the rim, and **battered**: the face leans back a
/// hand's breadth a metre of its height, as a weathered face does, so it is
/// never plumb (2026-12-09: the faces were plumb with half a metre of relief).
/// **Never out**: the collision's edge is the outline's and this only draws
/// the face behind it, 1.3 m at the most at the foot of what is seen.
fn inset(seed: u32, x: f32, z: f32, d: f32) -> f32 {
    let (band, _) = bed(seed, x + z, d);
    let soft = 1.0 - hardness(seed, band);
    (0.55 * fbm(seed ^ 0x41, (x + z) / 6.0, d / 5.0) + 0.25 * soft + 0.04 * d.min(14.0))
        * smooth(0.4, 2.5, d)
}

/// Lend the vertices laid since `from` the light the shade lacks
/// ([`Palette::bounce`]): their colour tinted (it stays an albedo, at or
/// under one) and the gain put in the vertex alpha, where `paint.wgsl` reads
/// it as a lift of the ambient term alone. Every other mesh has an alpha of
/// one, which is no lift.
pub(super) fn lift(sheet: &mut Sheet, from: usize, b: Bounce) {
    for c in &mut sheet.c[from..] {
        c[0] *= b.tint[0];
        c[1] *= b.tint[1];
        c[2] *= b.tint[2];
        c[3] = b.gain;
    }
}

/// The colours a face is made from, worked out once for a mesh (they are
/// the palette's, which costs a few conversions each).
pub(super) struct Hues {
    stone: [f32; 3],
    soil: [f32; 3],
    turf: [f32; 3],
    moss: [f32; 3],
}

impl Hues {
    pub(super) fn of(p: &Palette) -> Self {
        Self {
            stone: p.lip_rock(),
            soil: p.lip_soil(),
            turf: p.lip_turf(),
            moss: p.moss(),
        }
    }
}

/// **The colour of a face of rock**, `d` metres down from a top at `top`,
/// `h` along it, looking `out` (flat): the beds, their joints and stains,
/// the turf's skin and soil at the rim, the damp at the foot. Albedo, in the
/// palette's range: the Lip's own face is drawn through it too
/// (`forms::bluff`), so the two are one rock. **Lifted by the caller**
/// ([`lift`], [`Palette::bounce`]), because it is what the shade lacks.
pub(super) fn face_stone(
    p: &Palette,
    hues: &Hues,
    seed: u32,
    top: f32,
    h: f32,
    d: f32,
    out: Vec2,
) -> [f32; 3] {
    let Hues {
        stone,
        soil,
        turf,
        moss,
    } = *hues;
    let (band, within) = bed(seed, h, d);
    let pick = hash01(seed ^ 0x44, band, 5);
    let hard = hardness(seed, band);
    // The bed's own colour, kept to the pale family the Lip's rim has:
    // warm bone and tan, a cool slate in the odd bed.
    let strata = p.rent_strata((0.15 + 0.85 * pick).min(1.0));
    let c = mix(mix(strata, stone, 0.45), stone, 0.45 * hard);
    let streak = noise(seed ^ 0x45, h * 0.9, d * 0.35);
    let c = scale(c, 0.8 + 0.3 * streak);
    // Thin laminae, a metre or two, wandering along the face.
    let lam = noise(seed ^ 0x4a, h / 9.0, d / 1.4);
    let c = scale(c, 0.86 + 0.28 * lam);
    // Hard beds stand out pale; soft ones are weathered back and dark.
    let c = scale(c, 0.55 + 0.75 * hard);
    // Each bed is dark at its top, under the lip of the one over it, and a
    // hard one's lower edge catches the sky.
    let c = scale(c, 0.78 + 0.22 * smooth(0.0, 0.5, within));
    let c = scale(c, 1.0 + 0.2 * hard * smooth(0.55, 0.95, within));
    // Joints: curved cracks running down the face, dark.
    let joint =
        ridge(seed ^ 0x47, h / 2.3, d / 14.0).max(ridge(seed ^ 0x48, h / 3.1 + 7.0, d / 11.0));
    let c = scale(c, 1.0 - 0.5 * smooth(0.90, 0.985, joint));
    // Water has run down from the rim in stains.
    let drip = noise(seed ^ 0x49, h * 0.7, d * 0.04);
    let c = scale(c, 1.0 - 0.3 * smooth(0.6, 0.85, drip) * smooth(1.5, 4.0, d));
    // The turf's skin over soil over rock, at the top.
    let skin = 1.0 - smooth(0.4, 1.4, d);
    let under = smooth(0.8, 2.2, d);
    let c = mix(mix(soil, c, 0.55), c, under);
    let c = mix(c, turf, 0.65 * skin);
    // Dark under the rim's overhang.
    let c = scale(
        c,
        1.0 - 0.3 * smooth(1.6, 2.4, d) * (1.0 - smooth(2.4, 4.5, d)),
    );
    // Damp at the foot, where the plain is wet: darker, with moss.
    let y = top - d;
    let wet = 1.0 - smooth(0.5, 3.0, y);
    let c = mix(c, scale(moss, 0.7), 0.3 * wet);
    let c = scale(c, 1.0 - 0.4 * wet);
    // Facing the basin catches more of its light than facing along the
    // cliff.
    let open = out.dot(Vec2::new(0.55, 0.83)).max(0.0);
    let c = scale(c, 0.8 + 0.34 * open);
    // And lighter up the height, as the stems and the fall are.
    mix(c, p.down_the_height(c, (y + 2.0) / (top + 2.0)), 0.6)
}

/// The mesh of rock `k` of [`ROCKS`], in the carrier's coordinates (`centre`
/// is the middle of the carrier's box, in map metres).
pub fn rock(k: usize, centre: Vec3, p: &Palette) -> Mesh {
    let r = &ROCKS[k];
    let seed = 0x1ed6_e000u32 ^ (k as u32).wrapping_mul(0x9e37_79b1);
    let (top, bottom) = (r.top as f32, r.bottom as f32);
    // A terrace's face is seen down to the next tier, nine metres, and no
    // further: under that it is buried in the tier below (and the Lip's
    // first frame waits on this mesh, so it is built no larger than it shows).
    let depth = if r.under.is_empty() {
        top - bottom
    } else {
        (top - bottom).min(12.0)
    };
    let (west, east) = ledge::x_range(r);
    let (west, east) = (west as f32, east as f32);
    let hues = Hues::of(p);
    let (turf, stone, soil) = (hues.turf, hues.stone, hues.soil);
    let mut sheet = Sheet {
        p: Vec::new(),
        c: Vec::new(),
        i: Vec::new(),
    };
    let xs = lines(r, if r.step >= 100 { 2 } else { 1 });
    // How far across the span a row is, as a share: the grid has the same
    // rows at every `x`, about a metre and a half apart where the span is
    // widest (the top is seen from a fighter's feet, so it is cut finely
    // enough for a crack to be one).
    let widest = xs
        .iter()
        .map(|&x| {
            let (lo, hi) = bounds(r, x);
            hi - lo
        })
        .fold(0.0f32, f32::max);
    let steps = (widest / 1.5).ceil().clamp(4.0, 36.0) as usize;
    let ts: Vec<f32> = (0..=steps).map(|j| j as f32 / steps as f32).collect();
    let at_top = |x: f32, t: f32| -> Vec3 {
        let (lo, hi) = bounds(r, x);
        let z = lo + (hi - lo) * t;
        let ed = ((hi - lo) * t.min(1.0 - t)).min((x - west).min(east - x));
        // The joints are open a little: only ever down from the walking
        // surface.
        let groove = 0.12 * smooth(0.86, 0.97, jointed(seed, x, z)) * smooth(0.5, 3.0, ed);
        Vec3::new(
            x,
            top - dip(seed, x, z, ed) - groove - relief(seed, x, z, ed),
            z,
        ) - centre
    };

    // ---- The top.
    let colour_top = |x: f32, t: f32| -> [f32; 3] {
        let (lo, hi) = bounds(r, x);
        let z = lo + (hi - lo) * t;
        let m = fbm(seed ^ 0x11, x / 6.0 + 3.0, z / 5.0 + 9.0);
        // Which slab, by a slow noise rather than by squares, so a slab is
        // a lump and no patch of it is ruled.
        let own = noise(seed ^ 0x64, x / 2.9, z / 2.6);
        let grain = noise(seed ^ 0x21, x * 1.9, z * 1.9);
        // The hollows hold the soil: the turf is thick in them and the
        // stone shows on the humps between.
        let held = soil_held(seed, x, z);
        let bare = smooth(0.42, 0.60, m + 0.25 * (own - 0.5) - 0.3 * held);
        let turfy = scale(mix(turf, scale(turf, 1.3), grain), 0.8 + 0.4 * own);
        let rocky = scale(mix(stone, scale(stone, 0.8), grain), 0.72 + 0.4 * own);
        let earth = mix(soil, scale(soil, 1.25), grain);
        let c = mix(turfy, rocky, bare);
        let thin = smooth(0.34, 0.46, m) * (1.0 - smooth(0.46, 0.60, m));
        let c = mix(c, earth, 0.5 * thin);
        // Joints: dark where a crack is, filled with earth where there is turf.
        let crack = smooth(0.86, 0.97, jointed(seed, x, z));
        let c = mix(c, scale(mix(earth, c, bare), 0.55), 0.75 * crack);
        // The broken rim is weathered pale rock catching the sky, over a
        // crumbled earth shoulder a little back from it.
        let ed = ((hi - lo) * t.min(1.0 - t)).min((x - west).min(east - x));
        let shoulder = smooth(0.0, 0.7, ed) * (1.0 - smooth(0.7, 1.6, ed));
        let c = mix(c, scale(earth, 0.85), 0.55 * shoulder);
        let c = mix(c, scale(stone, 0.95), 0.6 * (1.0 - smooth(0.0, 0.7, ed)));
        scale(c, 0.9 + 0.2 * smooth(0.0, 2.5, ed))
    };
    let from = sheet.p.len();
    sheet.grid(&xs, &ts, Vec3::Y, at_top, |x, t, _| colour_top(x, t));
    lift(&mut sheet, from, p.bounce(1.0));

    // ---- The underside of a shelf: flat, dark, rock, lit by nothing but
    // what comes up from the basin.
    if r.bottom > 0 {
        let from = sheet.p.len();
        sheet.grid(
            &xs,
            &ts,
            Vec3::NEG_Y,
            |x, t| {
                let (lo, hi) = bounds(r, x);
                Vec3::new(x, bottom, lo + (hi - lo) * t) - centre
            },
            |x, t, _| {
                let (lo, hi) = bounds(r, x);
                let z = lo + (hi - lo) * t;
                let n = noise(seed ^ 0x71, x / 3.0, z / 3.0);
                scale(mix(p.rent_strata(0.8), stone, 0.3), 0.5 + 0.2 * n)
            },
        );
        lift(&mut sheet, from, p.bounce(0.0));
    }

    // ---- The face: strata, from every edge but the one on the Lip's.
    let face_rgb = |h: f32, d: f32, out: Vec2| face_stone(p, &hues, seed, top, h, d, out);
    // Which side is inside: the polygon's winding, by its area.
    let n = r.outline.len();
    let area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
            (a.0 * b.1 - b.0 * a.1) as f32
        })
        .sum();
    // The way out of each edge, flat, for the light.
    let side = if area > 0.0 { 1.0 } else { -1.0 };
    let outs: Vec<Vec2> = (0..n)
        .map(|i| {
            let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
            let (dx, dz) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
            let len = (dx * dx + dz * dz).sqrt().max(1e-3);
            Vec2::new(dz, -dx) / len * side
        })
        .collect();
    // Down the face: the rim, then a little further, then a metre at a time
    // through what is seen, then a band at a time.
    let mut rows = vec![0.0f32];
    rows.extend([0.6, 1.8].iter().copied().filter(|d| *d < depth));
    let mut d = 2.8;
    while d < depth {
        rows.push(d);
        d += if d < 30.0 { 1.0 } else { 2.0 };
    }
    rows.push(depth);
    for i in 0..n {
        let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
        if ledge::on_the_face(a.1, b.1) {
            continue;
        }
        let (dx, dz) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let len = (dx * dx + dz * dz).sqrt();
        // Along the edge: at the top's own grid lines where it runs across
        // them (so the rim is the top's rim), and at the top's rows where it
        // is one of the ends (a vertical edge).
        let mut us = vec![0.0f32];
        if a.0 != b.0 {
            let (lo, hi) = (a.0.min(b.0) as f32, a.0.max(b.0) as f32);
            for &x in xs.iter().filter(|x| **x > lo && **x < hi) {
                us.push((x - a.0 as f32) / dx);
            }
            if dx < 0.0 {
                us.sort_by(|p, q| p.partial_cmp(q).unwrap());
            }
        } else {
            let (lo, hi) = bounds(r, a.0 as f32);
            for &t in &ts[1..ts.len() - 1] {
                us.push(((lo + (hi - lo) * t) - a.1 as f32) / dz);
            }
            if dz < 0.0 {
                us.sort_by(|p, q| p.partial_cmp(q).unwrap());
            }
        }
        us.push(1.0);
        // Inward: to the left of the edge's direction if the polygon winds
        // counter-clockwise, to the right if clockwise.
        let inward = Vec2::new(-dz, dx) / len * side;
        let outward = Vec3::new(-inward.x, 0.0, -inward.y);
        let rim = |x: f32, z: f32| -> f32 {
            // The top's own rim there: a vertical edge has no vertex of the
            // top between its ends but its rows.
            rim_dip(seed, x, z)
        };
        let from = sheet.p.len();
        sheet.grid(
            &us,
            &rows,
            outward,
            |u, down| {
                let (x, z) = (a.0 as f32 + dx * u, a.1 as f32 + dz * u);
                let y = if down == 0.0 {
                    top - rim(x, z)
                } else {
                    top - down
                };
                // None at the corners, so that the faces of two edges meet
                // there, and the corner is the outline's.
                let along = (u * len).min((1.0 - u) * len);
                let into = inset(seed, x, z, down) * smooth(0.0, 1.5, along);
                Vec3::new(x + inward.x * into, y, z + inward.y * into) - centre
            },
            |u, down, _| {
                // Its way out, turned toward the neighbouring edge's near a
                // corner, so the light does not step there.
                let along = u * len;
                let before = outs[(i + n - 1) % n];
                let after = outs[(i + 1) % n];
                let mine = outs[i];
                let k = 3.0;
                let out = mine
                    + (before - mine) * 0.5 * (1.0 - smooth(0.0, k, along))
                    + (after - mine) * 0.5 * (1.0 - smooth(0.0, k, len - along));
                face_rgb(a.0 as f32 + dx * u + a.1 as f32 + dz * u, down, out)
            },
        );
        lift(&mut sheet, from, p.bounce(0.0));
    }
    sheet.into_mesh()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::underfall::layout::FACE;

    /// A rock's mesh stands where its outline says: no vertex further out
    /// than the outline, none above its top, none below its foot.
    #[test]
    fn a_rock_is_drawn_inside_its_outline_and_never_over_its_top() {
        let p = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        for (k, r) in ROCKS.iter().enumerate() {
            let centre = Vec3::new(0.0, (r.top + r.bottom) as f32 * 0.5, 40.0);
            let mesh = rock(k, centre, &p);
            let verts = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("positions");
            assert!(verts.len() > 50, "{}: {} vertices", r.name, verts.len());
            for v in verts {
                let (x, y, z) = (v[0] + centre.x, v[1] + centre.y, v[2] + centre.z);
                assert!(
                    y <= r.top as f32 + 1e-3,
                    "{}: a vertex at y {y} over the top",
                    r.name
                );
                assert!(
                    y >= r.bottom as f32 - 1e-3,
                    "{}: a vertex at y {y} under the foot",
                    r.name
                );
                let (lo, hi) = bounds(
                    r,
                    x.clamp(ledge::x_range(r).0 as f32, ledge::x_range(r).1 as f32),
                );
                assert!(
                    z >= lo - 0.02 && z <= hi + 0.02,
                    "{}: a vertex at ({x}, {z}) is outside the span {lo}..{hi}",
                    r.name
                );
            }
        }
    }

    /// The face never reaches the Lip's own: nothing of a rock is drawn
    /// nearer the cliff than the face.
    #[test]
    fn nothing_is_drawn_into_the_cliff() {
        let p = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        for (k, r) in ROCKS.iter().enumerate() {
            let mesh = rock(k, Vec3::ZERO, &p);
            let verts = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("positions");
            assert!(
                verts.iter().all(|v| v[2] >= FACE as f32 - 1e-3),
                "{}",
                r.name
            );
        }
    }

    /// **The rock is not black in the shade** (2026-12-08: every face of it was
    /// `(10, 18, 23)`). Under the Shelf nothing reaches a face but the ambient
    /// term, so what it draws as is its colour times the shade's, times how
    /// much of the ambient a face takes (0.067, measured off a white albedo:
    /// `(22, 39, 60)` of 255). The faces' mean, drawn so, has to be a mid
    /// grey, not a hundredth.
    #[test]
    fn a_face_is_not_black_in_the_shade() {
        let p = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let amb = look::tint::linear(p.shade);
        for (k, r) in ROCKS.iter().enumerate() {
            let mesh = rock(k, Vec3::ZERO, &p);
            let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(bevy::render::mesh::VertexAttributeValues::Float32x4(c)) => c.clone(),
                _ => panic!("colours"),
            };
            let normals = mesh
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .and_then(|a| a.as_float3())
                .expect("normals");
            let (mut sum, mut n) = (0.0f32, 0usize);
            for (c, nrm) in colours.iter().zip(normals) {
                // A face: upright.
                if nrm[1].abs() < 0.5 {
                    assert!(c[..3].iter().all(|v| *v <= 1.0), "an albedo over one");
                    let seen =
                        (c[0] * amb[0] * 0.2126 + c[1] * amb[1] * 0.7152 + c[2] * amb[2] * 0.0722)
                            * c[3]
                            * 0.067;
                    sum += seen;
                    n += 1;
                }
            }
            assert!(n > 20, "{}: no faces", r.name);
            let mean = sum / n as f32;
            // Linear 0.05 is about 63 of 255; the old rock was 0.004.
            assert!(
                mean > 0.05 && mean < 0.4,
                "{}: its faces draw at a linear {mean} in the shade",
                r.name
            );
        }
    }

    /// **Only rock in the shade carries a lift**, and the shader reads it as
    /// a lift of one for anything else: the lift is the vertex alpha, read as
    /// `max(alpha, 1)` into the ambient term alone, and the alpha it draws is
    /// held to one. A change to either line moves every other surface.
    #[test]
    fn the_lift_is_the_ambients_alone_and_no_other_mesh_has_one() {
        let shader = include_str!("../paint.wgsl");
        assert!(shader.contains("shade_lift = max(in.color.a, 1.0);"));
        assert!(shader.contains("(ambient_diffuse * shade_lift + ambient_specular)"));
        assert!(shader.contains("min(base.a, 1.0)"));
        // The rock: tops carry less than faces, none at or under one.
        let p = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let mesh = rock(2, Vec3::ZERO, &p);
        let Some(bevy::render::mesh::VertexAttributeValues::Float32x4(c)) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("colours");
        };
        assert!(
            c.iter()
                .all(|v| v[3] > 1.0 && v[..3].iter().all(|a| *a <= 1.0))
        );
    }
}
