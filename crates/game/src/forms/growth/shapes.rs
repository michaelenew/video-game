//! **The pieces a grown thing is made of**, smooth and shared: a lump (a
//! clump of leaves, a stone), a limb (a trunk, a bough, a root), a skirt (a
//! conifer's drooping tier). Each is built into a [`Kit`] a vertex at a
//! time, **vertices shared between faces and normals leaned toward the
//! whole** -- a clump's normals are half its own and half "away from the
//! heart of the crown", so twenty clumps shade as one volume (lit on top,
//! dark under, a dark middle showing through the gaps) and not as twenty
//! facetted balls. What they cost is a vertex a face and a half, against
//! the three or four a flat polygon spends.
//!
//! Colour is handed in as a function of where a vertex is, which way it
//! faces and a hash, so these know nothing of palettes: `look::cover`
//! decides what a leaf, a needle, a bark or a stone is.

use bevy::prelude::*;

use crate::forms::Kit;
use crate::shapes::hash01;

const TAU: f32 = std::f32::consts::TAU;

/// What colour a vertex is: its place, how far it faces the sky (0 under,
/// 1 over) and a hash in 0..1.
pub type Paint<'a> = &'a dyn Fn(Vec3, f32, f32) -> [f32; 3];

/// **A lump**: an ellipsoid of radii `r` about `c`, `rings` rings of
/// `sides` round it, each vertex pulled in or out by a hash of `seed` so
/// its edge is ragged. `heart` is the middle of the whole it belongs to
/// (a crown's), and `spread` how far its normals lean away from that rather
/// than from the lump's own middle. `flat` raises its floor to that share of
/// its height under the middle (1 leaves it round, 0.4 a stone's bed).
/// Vertices: `rings * sides + 2`.
#[allow(clippy::too_many_arguments)]
pub fn lump(
    kit: &mut Kit,
    c: Vec3,
    r: Vec3,
    seed: u32,
    (rings, sides): (usize, usize),
    heart: Vec3,
    spread: f32,
    flat: f32,
    paint: Paint,
) {
    let off = hash01(seed, 999, 1) * TAU;
    let put = |kit: &mut Kit, d: Vec3, ix: u32| -> u32 {
        let jit = 0.8 + 0.4 * hash01(seed, ix, 7);
        let mut pos = c + d * r * jit;
        pos.y = pos.y.max(c.y - r.y * flat);
        let own = (d / r).normalize_or(Vec3::Y);
        let away = (pos - heart).normalize_or(Vec3::Y);
        let n = own.lerp(away, spread) + Vec3::Y * 0.12;
        let n = n.normalize_or(Vec3::Y);
        kit.vert(
            pos,
            n,
            paint(pos, n.y * 0.5 + 0.5, hash01(seed, ix, 8)),
            1.0,
        )
    };
    let bottom = put(kit, Vec3::NEG_Y, 9000);
    assert!(rings <= 4 && sides <= 16);
    let mut ring = [[0u32; 16]; 4];
    for (j, row) in ring.iter_mut().enumerate().take(rings) {
        let t = -1.0 + 2.0 * (j + 1) as f32 / (rings + 1) as f32;
        let rho = (1.0 - t * t).sqrt();
        for (k, slot) in row.iter_mut().enumerate().take(sides) {
            let a = (k as f32 + 0.5 * (j & 1) as f32) / sides as f32 * TAU + off;
            *slot = put(
                kit,
                Vec3::new(a.cos() * rho, t, a.sin() * rho),
                (j * 32 + k) as u32,
            );
        }
    }
    let top = put(kit, Vec3::Y, 9001);
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        kit.tri_about(bottom, ring[0][k], ring[0][k1], c);
        for j in 0..rings - 1 {
            let (a, b) = (ring[j][k], ring[j][k1]);
            let (c2, d) = (ring[j + 1][k], ring[j + 1][k1]);
            kit.tri_about(a, b, d, c);
            kit.tri_about(a, d, c2, c);
        }
        kit.tri_about(top, ring[rings - 1][k], ring[rings - 1][k1], c);
    }
}

/// **A limb**: a tube through `pts`, `radii` at each, `sides` round, its
/// surface roughened a little so bark is not a pipe. A tip that thins to
/// nothing is closed with a point. Vertices: `pts * sides` (+1).
pub fn limb(
    kit: &mut Kit,
    pts: &[Vec3],
    radii: &[f32],
    sides: usize,
    seed: u32,
    close: bool,
    paint: Paint,
) {
    let n = pts.len();
    let way = (pts[n - 1] - pts[0]).normalize_or(Vec3::Y);
    let refer = if way.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    assert!(n <= 8 && sides <= 8);
    let mut rings = [[0u32; 8]; 8];
    for i in 0..n {
        let t = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or(way);
        let side = t.cross(refer).normalize_or(Vec3::X);
        let up = side.cross(t).normalize_or(Vec3::Y);
        let mut row = [0u32; 8];
        for (k, slot) in row.iter_mut().enumerate().take(sides) {
            let a = k as f32 / sides as f32 * TAU;
            let out = side * a.cos() + up * a.sin();
            let wob = 0.88 + 0.24 * hash01(seed, (i * 16 + k) as u32, 3);
            let pos = pts[i] + out * radii[i] * wob;
            // The streak of bark runs along the limb: one hash a side.
            let streak = hash01(seed, k as u32, 4);
            *slot = kit.vert(pos, out, paint(pos, out.y * 0.5 + 0.5, streak), 1.0);
        }
        rings[i] = row;
    }
    for i in 0..n - 1 {
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let (a, b) = (rings[i][k], rings[i][k1]);
            let (c, d) = (rings[i + 1][k], rings[i + 1][k1]);
            let mid = (pts[i] + pts[i + 1]) * 0.5;
            kit.tri_about(a, b, d, mid);
            kit.tri_about(a, d, c, mid);
        }
    }
    if close {
        let tip = pts[n - 1] + way * radii[n - 1] * 0.8;
        let t = kit.vert(tip, way, paint(tip, way.y * 0.5 + 0.5, 0.5), 1.0);
        for k in 0..sides {
            kit.tri_about(
                rings[n - 1][k],
                rings[n - 1][(k + 1) % sides],
                t,
                pts[n - 1],
            );
        }
    }
}

/// How a skirt is coloured: the needle at a vertex of the upper surface
/// (`edge` 0 at the trunk, 1 at the rim, `k` a hash), and the underside's.
pub struct Needles<'a> {
    pub top: &'a dyn Fn(f32, f32) -> [f32; 3],
    pub under: &'a dyn Fn(f32) -> [f32; 3],
}

/// **A conifer's tier**: a skirt of `sides` boughs round the trunk at `c`,
/// out to `radius`, **drooping** -- its rim hangs `droop` below where it
/// leaves the trunk, the boughs alternately long and short, so its edge is
/// scalloped and not a circle. The underside is its own dark surface.
/// Vertices: `3 * sides + 2`.
pub fn skirt(
    kit: &mut Kit,
    c: Vec3,
    radius: f32,
    droop: f32,
    sides: usize,
    seed: u32,
    needles: &Needles,
) {
    let off = hash01(seed, 5, 5) * TAU;
    let lift = radius * 0.2;
    let apex = kit.vert(
        c + Vec3::Y * lift,
        Vec3::Y,
        (needles.top)(0.0, hash01(seed, 90, 1)),
        1.0,
    );
    let hub = kit.vert(
        c - Vec3::Y * droop * 0.1,
        Vec3::NEG_Y,
        (needles.under)(0.5),
        1.0,
    );
    let mut mid = [0u32; 16];
    let mut rim = [0u32; 16];
    let mut under = [0u32; 16];
    for k in 0..sides {
        let a = k as f32 / sides as f32 * TAU + off + 0.25 * (hash01(seed, k as u32, 1) - 0.5);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        // Boughs alternately long and short.
        let lobe = if k % 2 == 0 { 1.0 } else { 0.66 } * (0.88 + 0.24 * hash01(seed, k as u32, 2));
        let m = c + dir * radius * 0.5 * lobe + Vec3::Y * (lift * 0.35 - droop * 0.1);
        let e = c + dir * radius * lobe - Vec3::Y * droop * (0.55 + 0.45 * lobe);
        let out_top = (dir * 0.5 + Vec3::Y).normalize();
        let out_rim = (dir * 0.8 + Vec3::Y * 0.6).normalize();
        mid[k] = kit.vert(
            m,
            out_top,
            (needles.top)(0.5, hash01(seed, k as u32, 3)),
            1.0,
        );
        rim[k] = kit.vert(
            e,
            out_rim,
            (needles.top)(1.0, hash01(seed, k as u32, 4)),
            1.0,
        );
        under[k] = kit.vert(
            e,
            (dir * 0.6 - Vec3::Y).normalize(),
            (needles.under)(hash01(seed, k as u32, 5)),
            1.0,
        );
    }
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        // The upper surface faces up, the underside down, whatever the
        // droop does to the rim's slope.
        let (below, above) = (c - Vec3::Y * radius * 4.0, c + Vec3::Y * radius * 4.0);
        kit.tri_about(apex, mid[k], mid[k1], below);
        kit.tri_about(mid[k], rim[k], rim[k1], below);
        kit.tri_about(mid[k], rim[k1], mid[k1], below);
        kit.tri_about(hub, under[k], under[k1], above);
    }
}
