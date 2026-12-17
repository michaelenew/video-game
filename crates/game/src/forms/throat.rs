//! **The throats of the roof's two holes, lit by the sky**
//! (`docs/world/roof/light-plan.md`, step 2; `sim::underfall::roof`). The
//! roof is 55 m of rock, and at each of its two holes the rock round the
//! opening is the one stone in the pit the day reaches: its inner wall runs
//! up to the sky, bright where it is open to it and dimmer down into the
//! cave, and the underside near the opening takes a glow off it.
//!
//! The roof's slabs (`sim::underfall::roof`) are boxes, so each is drawn
//! here as five faces -- the underside, lit from above as the lid's is, and
//! four sides in bands up its height -- with the gain on the ambient term
//! carried in the vertex alpha as `Palette::bounce` carries it for rock
//! (`paint.wgsl`). A slab far from both holes is not drawn here at all.

use std::sync::OnceLock;

use bevy::prelude::*;
use look::Palette;

use super::Kit;
use crate::shapes::hash01;

/// The two holes' outlines, in map metres.
fn holes() -> &'static [Vec<[f32; 2]>; 2] {
    static HOLES: OnceLock<[Vec<[f32; 2]>; 2]> = OnceLock::new();
    HOLES.get_or_init(|| look::lightwell::holes().map(|h| h.outline))
}

/// How far a map point is from the nearest hole's edge, metres (flat).
pub fn from_a_hole(x: f32, z: f32) -> f32 {
    let mut best = f32::MAX;
    for outline in holes() {
        let n = outline.len();
        for i in 0..n {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let (ab, ap) = ([b[0] - a[0], b[1] - a[1]], [x - a[0], z - a[1]]);
            let l2 = ab[0] * ab[0] + ab[1] * ab[1];
            let t = if l2 > 0.0 {
                ((ap[0] * ab[0] + ap[1] * ab[1]) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (dx, dz) = (ap[0] - ab[0] * t, ap[1] - ab[1] * t);
            best = best.min((dx * dx + dz * dz).sqrt());
        }
    }
    best
}

/// Is a roof slab this near a hole (its nearest corner or middle), metres?
const NEAR: f32 = 40.0;

impl Kit {
    /// One quad, wound to face `out`, lit as if it faced `normal`, a colour
    /// and a gain at each corner.
    fn glowing_quad(&mut self, pts: [Vec3; 4], out: Vec3, normal: Vec3, c: [([f32; 3], f32); 4]) {
        let raw = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        let flip = raw.dot(out) < 0.0;
        let base = self.p.len() as u32;
        for (p, (rgb, gain)) in pts.iter().zip(c) {
            let l = look::tint::linear(rgb);
            self.p.push(p.to_array());
            self.n.push(normal.normalize().to_array());
            self.c.push([l[0], l[1], l[2], gain.max(1.0)]);
        }
        if flip {
            self.i
                .extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
        } else {
            self.i
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

/// **A roof slab near a hole, drawn**: `min` and `max` are its corners on the
/// map, and the mesh is in its own coordinates about its middle. `None` for
/// a slab nowhere near a hole.
pub fn slab(min: Vec3, max: Vec3, p: &Palette) -> Option<Mesh> {
    let (centre, half) = ((min + max) * 0.5, (max - min) * 0.5);
    let reach = (half.x * half.x + half.z * half.z).sqrt();
    if from_a_hole(centre.x, centre.z) - reach > NEAR {
        return None;
    }
    let mut kit = Kit::new();
    let (lo, hi) = (-half, half);
    let world = |v: Vec3| v + centre;
    let rock = p.crag();
    let bone = p.lip_rock();
    // The underside: dark cave rock, glowing toward a hole's edge.
    let glow = |v: Vec3| {
        let w = world(v);
        let d = from_a_hole(w.x, w.z);
        let k = (-d / look::cave::THROAT_UNDER_FADE).exp();
        (
            look::tint::mix(rock, bone, k),
            1.0 + (look::cave::THROAT_UNDER_GAIN - 1.0) * k,
        )
    };
    let c = [
        Vec3::new(lo.x, lo.y, lo.z),
        Vec3::new(hi.x, lo.y, lo.z),
        Vec3::new(hi.x, lo.y, hi.z),
        Vec3::new(lo.x, lo.y, hi.z),
    ];
    kit.glowing_quad(c, Vec3::NEG_Y, Vec3::Y, c.map(glow));
    // The four sides, in bands from the underside up to the sky.
    let bands = ((hi.y - lo.y) / 8.0).ceil().clamp(1.0, 8.0) as usize;
    let seed = (centre.x * 7.0 + centre.z * 13.0) as i32 as u32;
    let sides = [
        (Vec3::NEG_X, [(lo.x, lo.z), (lo.x, hi.z)]),
        (Vec3::X, [(hi.x, hi.z), (hi.x, lo.z)]),
        (Vec3::NEG_Z, [(hi.x, lo.z), (lo.x, lo.z)]),
        (Vec3::Z, [(lo.x, hi.z), (hi.x, hi.z)]),
    ];
    for (out, [a, b]) in sides {
        // Near a hole or not: a side far from it is plain dark rock, and
        // is mostly inside the roof anyway.
        let wa = world(Vec3::new(a.0, 0.0, a.1));
        let wb = world(Vec3::new(b.0, 0.0, b.1));
        let d = from_a_hole(wa.x, wa.z)
            .min(from_a_hole(wb.x, wb.z))
            .min(from_a_hole((wa.x + wb.x) * 0.5, (wa.z + wb.z) * 0.5));
        let open = (1.0 - d / look::cave::THROAT_REACH).clamp(0.0, 1.0);
        for k in 0..bands {
            let (v0, v1) = (k as f32 / bands as f32, (k + 1) as f32 / bands as f32);
            let (y0, y1) = (lo.y + (hi.y - lo.y) * v0, lo.y + (hi.y - lo.y) * v1);
            let tone = 0.9 + 0.2 * hash01(seed, k as u32, 21);
            // Brightest at the sky, fading down into the cave.
            let at = |v: f32| {
                let lit = look::cave::THROAT_GAIN * v.powf(look::cave::THROAT_FALL) * open;
                (
                    look::tint::mix(rock, bone, open).map(|c| (c * tone).min(1.0)),
                    1.0 + lit,
                )
            };
            let (c0, c1) = (at(v0), at(v1));
            kit.glowing_quad(
                [
                    Vec3::new(a.0, y0, a.1),
                    Vec3::new(b.0, y0, b.1),
                    Vec3::new(b.0, y1, b.1),
                    Vec3::new(a.0, y1, a.1),
                ],
                out,
                out,
                [c0, c0, c1, c1],
            );
        }
    }
    Some(kit.build())
}
