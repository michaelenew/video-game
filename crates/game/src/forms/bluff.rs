//! **The Lip's block, drawn as the rim of a basin**: the rock the fighters
//! start on (`sim::underfall::ARENA`), 260 m by 95 m and 55 m of it standing
//! over the plain, which was a grass box -- one flat dark slab with a ruled
//! edge, the whole bottom third of the first frame.
//!
//! It is natural terrain, so it has a natural shape. **The box is what a body
//! collides against and nothing here moves it**, so every vertex is inside it
//! and every change of height is a dip *down* from the walking surface, never
//! a rise over it:
//!
//! - **the top** is turf in patches over pale weathered rock and dry earth,
//!   cracked along joints, with a low swell to it; **under the spawn it is
//!   exactly flat** (the fighters' feet are at the box's top), and the relief
//!   comes in a few metres out from it;
//! - **the lip** is broken: where the rim has crumbled the top bites down a
//!   few tenths of a metre in the last metre, so its edge is a scalloped line
//!   of falls and shoulders and not a ruled one;
//! - **the face** is strata -- turf over soil over bands of rock, each its own
//!   colour, with the face a metre or two behind its box in slow bulges and
//!   ledges -- and the sides and back, which nobody sees, are the same stuff.
//!
//! Colours are the palette's (`Palette::lip_turf` and its kin): nothing here
//! decides one. One mesh, built once, a few thousand triangles.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::Palette;

use crate::shapes::hash01;

/// Smooth value noise in two dimensions, 0..1: a hash at each whole step,
/// blended with a smoothstep.
fn noise(seed: u32, x: f32, y: f32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (x - fx, y - fy);
    let at = |i: f32, j: f32| hash01(seed, (i as i32 + 8192) as u32, (j as i32 + 8192) as u32);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let a = at(fx, fy) + (at(fx + 1.0, fy) - at(fx, fy)) * sx;
    let b = at(fx, fy + 1.0) + (at(fx + 1.0, fy + 1.0) - at(fx, fy + 1.0)) * sx;
    a + (b - a) * sy
}

/// Three octaves, 0..1.
fn fbm(seed: u32, x: f32, y: f32) -> f32 {
    0.6 * noise(seed, x, y)
        + 0.3 * noise(seed ^ 0x51, x * 2.1 + 5.0, y * 2.1 + 3.0)
        + 0.1 * noise(seed ^ 0xa3, x * 4.3 + 1.0, y * 4.3 + 7.0)
}

fn smooth(lo: f32, hi: f32, v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn scale(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// Grid lines from `from` to `to`: `fine` metres apart to `fine_to`, `mid`
/// apart to `mid_to`, `coarse` after that. The lines the lip is cut along
/// are close where it is seen from and wide where it is not.
fn lines(from: f32, to: f32, steps: [(f32, f32); 3]) -> Vec<f32> {
    let mut out = vec![from];
    let mut at = from;
    while at < to - 1e-3 {
        let step = steps
            .iter()
            .find(|(until, _)| at < *until)
            .map_or(steps[2].1, |s| s.1);
        at = (at + step).min(to);
        out.push(at);
    }
    out
}

/// What a grid is built from.
struct Sheet {
    p: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    i: Vec<u32>,
}

impl Sheet {
    /// One grid face: `a` and `b` are its lines, `at` where a pair of them
    /// is in space and `rgb` what colour it is, `out` the way it faces.
    fn grid(
        &mut self,
        a: &[f32],
        b: &[f32],
        out: Vec3,
        at: impl Fn(f32, f32) -> Vec3,
        rgb: impl Fn(f32, f32, Vec3) -> [f32; 3],
    ) {
        let base = self.p.len() as u32;
        for &bj in b {
            for &ai in a {
                let p = at(ai, bj);
                self.p.push(p.to_array());
                let c = look::tint::linear(rgb(ai, bj, p).map(|v| v.clamp(0.0, 1.0)));
                self.c.push([c[0], c[1], c[2], 1.0]);
            }
        }
        let row = a.len() as u32;
        let flip = {
            let (p0, p1, p2) = (at(a[0], b[0]), at(a[1], b[0]), at(a[0], b[1]));
            (p1 - p0).cross(p2 - p0).dot(out) < 0.0
        };
        for j in 0..b.len() as u32 - 1 {
            for i in 0..a.len() as u32 - 1 {
                let k = base + j * row + i;
                let l = k + row;
                if flip {
                    self.i.extend_from_slice(&[k, l, k + 1, k + 1, l, l + 1]);
                } else {
                    self.i.extend_from_slice(&[k, k + 1, l, k + 1, l + 1, l]);
                }
            }
        }
    }
}

/// **The slabs the top is broken into**, as a rock pavement is: the nearest
/// of a jittered lattice of points a couple of metres apart, which cell a
/// point is in (a number for the hash) and how far it is from the joint that
/// divides it from the next, in metres.
fn slab(seed: u32, x: f32, f: f32) -> (u32, f32) {
    const CELL: f32 = 2.6;
    let (gx, gf) = ((x / CELL).floor() as i32, (f / CELL).floor() as i32);
    let (mut first, mut second, mut id) = (f32::MAX, f32::MAX, 0u32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (cx, cf) = (gx + i, gf + j);
            let (hx, hf) = (
                hash01(seed ^ 0x61, (cx + 4096) as u32, (cf + 4096) as u32),
                hash01(seed ^ 0x62, (cx + 4096) as u32, (cf + 4096) as u32),
            );
            let (px, pf) = (
                (cx as f32 + 0.15 + 0.7 * hx) * CELL,
                (cf as f32 + 0.15 + 0.7 * hf) * CELL,
            );
            let d = ((x - px).powi(2) + (f - pf).powi(2)).sqrt();
            if d < first {
                second = first;
                first = d;
                id = (cx + 4096) as u32 * 8192 + (cf + 4096) as u32;
            } else if d < second {
                second = d;
            }
        }
    }
    (id, (second - first) * 0.5)
}

/// How far down from the box's top the walking surface is drawn, `f` metres
/// from the front edge and `x` along it: nought under the fighters' feet,
/// swells and joints a little further out, and the broken lip.
fn dip(seed: u32, x: f32, f: f32, size: Vec3) -> f32 {
    // Flat round the spawn (x -3..3, one metre and a quarter from the edge).
    let spawn = smooth(2.5, 8.0, (x * x + (f - 1.2) * (f - 1.2)).sqrt());
    let swell = 0.26 * fbm(seed, x / 11.0, f / 8.0);
    // Each slab sits a little lower or higher than the next, and the joints
    // between them are open.
    let (id, edge) = slab(seed, x, f);
    let step = 0.14 * hash01(seed ^ 0x63, id, 1);
    let groove = 0.2 * (1.0 - smooth(0.0, 0.3, edge));
    let joint = joint(seed, x, f) + (step + groove) * 1.6;
    // Not at the sides or the back: the walls stand on those.
    let (hx, d) = (size.x * 0.5, size.z);
    let wall = smooth(0.0, 3.0, (hx - x.abs()).min(d - f));
    let rim = 1.0 - smooth(0.0, 1.5, f);
    let crumble = smooth(0.40, 0.68, fbm(seed ^ 0x77, x / 4.2, 3.0)) * rim * rim;
    ((swell + 0.2 * joint) * spawn + 0.85 * crumble) * wall
}

/// How much of a crack a point is in, 0..1: the lines where a ridged noise
/// peaks, lost with distance from where the fighters stand.
fn joint(seed: u32, x: f32, f: f32) -> f32 {
    let r = 1.0 - (2.0 * noise(seed ^ 0x31, x / 2.7, f / 2.1) - 1.0).abs();
    let r2 = 1.0 - (2.0 * noise(seed ^ 0x32, x / 3.4 + 9.0, f / 2.6 + 4.0) - 1.0).abs();
    let near = 1.0 - smooth(18.0, 40.0, x.abs()) * 1.0;
    let near = near * (1.0 - smooth(16.0, 36.0, f));
    smooth(0.86, 0.97, r.max(r2)) * near
}

/// The Lip's mesh, in the box's own coordinates.
pub fn bluff(size: Vec3, seed: u32, p: &Palette) -> Mesh {
    let half = size * 0.5;
    let (turf, rock, soil) = (p.lip_turf(), p.lip_rock(), p.lip_soil());
    let mut sheet = Sheet {
        p: Vec::new(),
        c: Vec::new(),
        i: Vec::new(),
    };

    // ---- The top: `a` is x, `b` is the distance from the front edge.
    let xs = {
        // Symmetric about the middle: fine under the spawn, wide at the ends.
        let side = lines(0.0, half.x, [(18.0, 0.5), (50.0, 1.5), (f32::MAX, 6.0)]);
        let mut all: Vec<f32> = side.iter().rev().skip(1).map(|v| -v).collect();
        all.extend(side);
        all
    };
    let fs = lines(0.0, size.z, [(14.0, 0.5), (40.0, 1.5), (f32::MAX, 5.0)]);
    let colour_top = |x: f32, f: f32| -> [f32; 3] {
        let m = fbm(seed ^ 0x11, x / 7.0 + 3.0, f / 6.0 + 9.0);
        let (id, edge) = slab(seed, x, f);
        let own = hash01(seed ^ 0x64, id, 2);
        // Which slabs the turf has covered, and which are bare.
        let bare = smooth(0.42, 0.60, m + 0.25 * (own - 0.5));
        let grain = noise(seed ^ 0x21, x * 1.9, f * 1.9);
        let turfy = scale(mix(turf, scale(turf, 1.3), grain), 0.8 + 0.4 * own);
        let stone = scale(mix(rock, scale(rock, 0.8), grain), 0.72 + 0.4 * own);
        let earth = mix(soil, scale(soil, 1.25), grain);
        let mut c = mix(turfy, stone, bare);
        // Dry earth where the turf is thin, and turf's own green in a joint.
        let thin = smooth(0.34, 0.46, m) * (1.0 - smooth(0.46, 0.60, m));
        c = mix(c, earth, 0.5 * thin);
        let open = 1.0 - smooth(0.0, 0.35, edge);
        c = mix(c, scale(mix(soil, turf, 0.3), 0.45), 0.85 * open);
        // The cracks are dark, and the broken lip is earth.
        c = scale(c, 1.0 - 0.5 * joint(seed, x, f));
        let rim = 1.0 - smooth(0.0, 1.0, f);
        mix(c, earth, 0.7 * rim)
    };
    sheet.grid(
        &xs,
        &fs,
        Vec3::Y,
        |x, f| Vec3::new(x, half.y - dip(seed, x, f, size), half.z - f),
        |x, f, _| colour_top(x, f),
    );

    // ---- The front: strata. `a` is x, `b` is how far down from the top.
    // The face is a metre or two behind its box in slow bulges, so it is not
    // a wall, and has a ledge here and there.
    let depth = size.y;
    // Where a body of the face lies, `d` metres down from the top: the first
    // `LIP` metres follow the broken edge (so the face is closed under it,
    // column by column, on the top's own fine lines), and from there down it
    // hangs straight.
    const LIP: f32 = 1.2;
    let inset = |x: f32, d: f32| -> f32 {
        let k =
            smooth(0.0, 6.0, half.x - x.abs()) * smooth(0.0, 4.0, depth - d) * smooth(0.0, 2.5, d);
        let bulge = 1.4 * fbm(seed ^ 0x41, x / 9.0, d / 7.0);
        // Ledges: where a band of rock stands out of the one over it.
        let band = (d / 5.5 + 1.7 * fbm(seed ^ 0x42, x / 24.0, 0.0)).floor();
        let ledge = 0.6 * hash01(seed ^ 0x43, band as i32 as u32, 2);
        (bulge + ledge) * k
    };
    let face_rgb = |x: f32, d: f32| -> [f32; 3] {
        let band = (d / 5.5 + 1.7 * fbm(seed ^ 0x42, x / 24.0, 0.0)).floor();
        let pick = hash01(seed ^ 0x44, band as i32 as u32, 5);
        let streak = noise(seed ^ 0x45, x * 0.9, d * 0.15);
        let strata = p.rent_strata((0.15 + 0.85 * pick).min(1.0));
        let c = mix(strata, rock, 0.25 + 0.3 * streak);
        let c = scale(c, 0.7 + 0.3 * streak);
        // Turf over soil at the very top, a skin of green on the shoulder.
        let skin = 1.0 - smooth(0.4, 1.6, d);
        let under = smooth(1.2, 3.0, d);
        let c = mix(soil, c, under);
        mix(c, turf, 0.8 * skin)
    };
    let hang = |x: f32, d: f32| -> Vec3 {
        let drop = dip(seed, x, 0.0, size) * (1.0 - d / LIP).max(0.0);
        Vec3::new(x, half.y - d - drop, half.z - inset(x, d))
    };
    let strip = [0.0, LIP * 0.5, LIP];
    sheet.grid(&xs, &strip, Vec3::Z, hang, |x, d, _| face_rgb(x, d));
    let down = lines(LIP, depth, [(10.0, 1.0), (30.0, 2.0), (f32::MAX, 3.0)]);
    let across = lines(
        -half.x,
        half.x,
        [(-half.x + 60.0, 4.0), (half.x - 60.0, 2.5), (f32::MAX, 4.0)],
    );
    sheet.grid(&across, &down, Vec3::Z, hang, |x, d, _| face_rgb(x, d));

    // ---- The sides and the back, which nobody sees, are the same stuff.
    let rows = lines(
        0.0,
        depth,
        [(f32::MAX, 5.0), (f32::MAX, 5.0), (f32::MAX, 5.0)],
    );
    let along = lines(
        0.0,
        size.z,
        [(f32::MAX, 8.0), (f32::MAX, 8.0), (f32::MAX, 8.0)],
    );
    let across_back = lines(
        0.0,
        size.x,
        [(f32::MAX, 8.0), (f32::MAX, 8.0), (f32::MAX, 8.0)],
    );
    for sign in [-1.0f32, 1.0] {
        sheet.grid(
            &along,
            &rows,
            Vec3::X * sign,
            |u, d| Vec3::new(sign * half.x, half.y - d, half.z - u),
            |u, d, _| face_rgb(u * 1.3 + 40.0 * sign, d),
        );
    }
    sheet.grid(
        &across_back,
        &rows,
        Vec3::NEG_Z,
        |u, d| Vec3::new(-half.x + u, half.y - d, -half.z),
        |u, d, _| face_rgb(u, d),
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, sheet.p)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, sheet.c)
    .with_inserted_indices(Indices::U32(sheet.i));
    mesh.compute_smooth_normals();
    crate::shapes::lay_natural(&mut mesh, crate::shapes::NATURAL_STONE);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fighters' feet are at the box's top, so the drawn ground must be
    /// there under the spawns (`sim::underfall::ARENA`: x -3 and 3, 1.2 m
    /// from the edge) whatever the seed.
    #[test]
    fn the_ground_is_where_the_feet_are_under_the_spawns() {
        let size = Vec3::new(260.0, 55.0, 95.0);
        for seed in 0..64u32 {
            for x in [-3.0, 3.0, -1.0, 0.0, 1.0] {
                let d = dip(seed.wrapping_mul(2_654_435_761), x, 1.2, size);
                assert!(d < 0.03, "seed {seed}: the ground is {d} m under x {x}");
            }
        }
    }

    /// And the walking surface only ever goes down from the box's top: the
    /// box is what bodies collide against.
    #[test]
    fn the_ground_never_rises_over_the_box() {
        let size = Vec3::new(260.0, 55.0, 95.0);
        for k in 0..4000u32 {
            let x = (k % 80) as f32 * 3.2 - 128.0;
            let f = (k / 80) as f32 * 1.9;
            assert!(dip(7, x, f, size) >= 0.0);
        }
    }
}
