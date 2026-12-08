//! **The way down, drawn as rock** (`sim::underfall::ledge`): the landing,
//! the three pillars, the shelves along the face and the aprons under the
//! gaps, each from the outline the collision is tiled to. They were Sand
//! boxes -- a flat tan slab with a ruled front, columns with four straight
//! sides -- and are now one mesh each, hung from the last slice of the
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
use look::Palette;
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

/// How far the face bulges in at `d` metres down: a few tenths, in slow
/// lumps, none at the rim.
fn inset(seed: u32, x: f32, z: f32, d: f32) -> f32 {
    0.5 * fbm(seed ^ 0x41, (x + z) / 6.0, d / 5.0) * smooth(0.4, 2.5, d)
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
    let (turf, stone, soil) = (p.lip_turf(), p.lip_rock(), p.lip_soil());
    let mut sheet = Sheet {
        p: Vec::new(),
        c: Vec::new(),
        i: Vec::new(),
    };
    let xs = lines(r, if r.step >= 100 { 2 } else { 1 });
    // How far across the span a row is, as a share: the grid has the same
    // five rows at every `x`.
    let ts = [0.0, 0.25, 0.5, 0.75, 1.0];
    let at_top = |x: f32, t: f32| -> Vec3 {
        let (lo, hi) = bounds(r, x);
        let z = lo + (hi - lo) * t;
        let ed = ((hi - lo) * t.min(1.0 - t)).min((x - west).min(east - x));
        Vec3::new(x, top - dip(seed, x, z, ed), z) - centre
    };

    // ---- The top.
    let colour_top = |x: f32, t: f32| -> [f32; 3] {
        let (lo, hi) = bounds(r, x);
        let z = lo + (hi - lo) * t;
        let m = fbm(seed ^ 0x11, x / 6.0 + 3.0, z / 5.0 + 9.0);
        let own = hash01(
            seed ^ 0x64,
            (x / 2.6).floor() as i32 as u32,
            (z / 2.6).floor() as i32 as u32,
        );
        let grain = noise(seed ^ 0x21, x * 1.9, z * 1.9);
        let bare = smooth(0.42, 0.60, m + 0.25 * (own - 0.5));
        let turfy = scale(mix(turf, scale(turf, 1.3), grain), 0.8 + 0.4 * own);
        let rocky = scale(mix(stone, scale(stone, 0.8), grain), 0.72 + 0.4 * own);
        let earth = mix(soil, scale(soil, 1.25), grain);
        let c = mix(turfy, rocky, bare);
        let thin = smooth(0.34, 0.46, m) * (1.0 - smooth(0.46, 0.60, m));
        let c = mix(c, earth, 0.5 * thin);
        // The broken rim is earth.
        let ed = ((hi - lo) * t.min(1.0 - t)).min((x - west).min(east - x));
        mix(c, earth, 0.7 * (1.0 - smooth(0.0, 1.0, ed)))
    };
    sheet.grid(&xs, &ts, Vec3::Y, at_top, |x, t, _| colour_top(x, t));

    // ---- The underside of a shelf: flat, dark, rock.
    if r.bottom > 0 {
        let under = scale(stone, 0.42);
        sheet.grid(
            &xs,
            &ts,
            Vec3::NEG_Y,
            |x, t| {
                let (lo, hi) = bounds(r, x);
                Vec3::new(x, bottom, lo + (hi - lo) * t) - centre
            },
            |_, _, _| under,
        );
    }

    // ---- The face: strata, from every edge but the one on the Lip's.
    let face_rgb = |h: f32, d: f32| -> [f32; 3] {
        let band = (d / 5.5 + 1.7 * fbm(seed ^ 0x42, h / 24.0, 0.0)).floor();
        let pick = hash01(seed ^ 0x44, band as i32 as u32, 5);
        let streak = noise(seed ^ 0x45, h * 0.9, d * 0.15);
        let strata = p.rent_strata((0.15 + 0.85 * pick).min(1.0));
        let c = mix(strata, stone, 0.25 + 0.3 * streak);
        let c = scale(c, 0.7 + 0.3 * streak);
        let skin = 1.0 - smooth(0.4, 1.6, d);
        let under = smooth(1.2, 3.0, d);
        let c = mix(soil, c, under);
        mix(c, turf, 0.8 * skin)
    };
    // Which side is inside: the polygon's winding, by its area.
    let n = r.outline.len();
    let area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
            (a.0 * b.1 - b.0 * a.1) as f32
        })
        .sum();
    // Down the face: the rim, then a little further, then a band at a time.
    let mut rows = vec![0.0f32];
    rows.extend([0.6, 1.8].iter().copied().filter(|d| *d < depth));
    let mut d = 4.8;
    while d < depth {
        rows.push(d);
        d += 3.0;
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
            for &t in &ts[1..4] {
                us.push(((lo + (hi - lo) * t) - a.1 as f32) / dz);
            }
            if dz < 0.0 {
                us.sort_by(|p, q| p.partial_cmp(q).unwrap());
            }
        }
        us.push(1.0);
        // Inward: to the left of the edge's direction if the polygon winds
        // counter-clockwise, to the right if clockwise.
        let side = if area > 0.0 { 1.0 } else { -1.0 };
        let inward = Vec2::new(-dz, dx) / len * side;
        let outward = Vec3::new(-inward.x, 0.0, -inward.y);
        let rim = |x: f32, z: f32| -> f32 {
            // The top's own rim there: a vertical edge has no vertex of the
            // top between its ends but its rows.
            rim_dip(seed, x, z)
        };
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
            |u, down, _| face_rgb(a.0 as f32 + dx * u + a.1 as f32 + dz * u, down),
        );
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
}
