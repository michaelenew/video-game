//! **The roof, the throats and the end wall of the Underfall, drawn as cave
//! rock** (`docs/world/roof/light-plan.md`, step 3; the owner: natural terrain
//! has a natural shape, no boxes, no straight lines, no rows).
//!
//! The roof (`sim::underfall::roof`) is a tiling of rock boxes whose
//! undersides are all one plane, and the pit's end (`roof::wall`) is a few
//! slabs standing on the floor. Each is drawn here as what a stone looks like
//! from the inside of a cave, **inside its own box**:
//!
//! - **The underside** ([`roof`]) is a surface lifted into the slab, never
//!   below it (the box's underside is where a body's head stops): broad
//!   domes and hollows with pendants hung at the low points, a few fins
//!   hanging along crease lines, a few separate stalactites; the lift is a
//!   function of the *world* point so that two slabs that meet agree along the
//!   edge, and it fades to nothing at the lid's own underside and at a hole,
//!   where the roof meets something drawn another way. Above the lifted
//!   surface is a dark cap, so a hairline between two slabs shows the dark of
//!   the rock and not the sky.
//! - **A throat** is the face of a slab that looks into a hole. Drawn as
//!   beds of rock that stand out and recede (never out into the hole, so
//!   inside the box), lit by the sky at the top and falling away down to the
//!   cave, pale at the opening where the day comes in.
//! - **The end wall** ([`wall`]) is stacked beds, each cut back a different
//!   amount, with a tread of rock between them.
//!
//! Colours are `look::cave::rock`; nothing here decides one. Every vertex
//! carries the gain on the ambient term in its alpha, as `throat` does.

use super::*;
use sim::underfall::layout::SHELF_UNDER;
use sim::underfall::rent;

/// The roof's relief and the lattice it is sampled on, metres.
const CELL: f32 = 8.0;
/// The roof's cell far from the camera (`near` false), a quarter of the
/// triangles: seen from over 60 m flat from its footprint, relief of 7 m on a
/// 16 m lattice is the same rock.
const CELL_FAR: f32 = 16.0;
const RELIEF: f32 = 7.0;
/// How far from a seam (the lid's underside, a hole) the underside is
/// brought back to the box's plane, metres.
const SEAM: f32 = 16.0;
/// The world's own seed for the cave's noise: a function of the world point
/// only, so slabs that touch agree.
const WORLD: u32 = 0x5ea1;
/// How near a hole's outline a slab's face must be to be its throat.
const THROAT_AT: f32 = 8.0;
/// A throat's cell, metres along and up.
const THROAT_CELL: [f32; 2] = [5.0, 7.0];
/// How far along a face from where it ends, or from where a neighbour stands
/// against it, the cut is brought back to the face's plane, metres.
const THROAT_RAMP: f32 = 4.0;
/// How far into the rock a throat's beds may be cut back, metres.
const THROAT_CUT: f32 = 3.2;
/// The end wall's cell and bed height, and how far a bed may be cut back.
const WALL_CELL: f32 = 8.0;
const WALL_BED: f32 = 10.0;
const WALL_CUT: f32 = 6.0;
/// How high up the end wall is drawn: the lid's underside is ragged to this.
const WALL_TOP: f32 = SHELF_UNDER as f32 + 11.0;

/// **Is this box a slab of the roof?** (`sim::underfall::roof::slab`: rock,
/// its underside 30 cm under the lid's, its top the lid's.)
pub fn is_roof(s: &sim::arena::Solid) -> bool {
    let f = |v: sim::Fx| v.to_f32_for_render();
    s.material == sim::arena::Material::Rock
        && matches!(s.shape, sim::arena::Shape::Box)
        && f(s.max.y) == SHELF_TOP_M
        && (f(s.min.y) - (SHELF_UNDER as f32 - 0.3)).abs() < 0.01
}

/// **Is this box a chunk of the pit's end wall** (`sim::underfall::roof::wall`)?
pub fn is_wall(s: &sim::arena::Solid) -> bool {
    use sim::underfall::roof::{WALL_DEEP, WALL_Z};
    let f = |v: sim::Fx| v.to_f32_for_render();
    s.material == sim::arena::Material::Rock
        && matches!(s.shape, sim::arena::Shape::Box)
        && f(s.max.y) == SHELF_TOP_M
        && f(s.min.y) == -10.0
        && f(s.min.z) >= WALL_Z as f32
        && f(s.max.z) == (WALL_Z + WALL_DEEP) as f32
}

const SHELF_TOP_M: f32 = sim::underfall::layout::SHELF_TOP as f32;

/// How far a map point is from the nearest of the lid's own seams: the
/// rent's outline and the lid's near rim, where the lid's mesh takes over
/// from these slabs, metres.
fn from_a_seam(x: f32, z: f32) -> f32 {
    use std::sync::OnceLock;
    static LINES: OnceLock<Vec<([f32; 2], [f32; 2])>> = OnceLock::new();
    let lines = LINES.get_or_init(|| {
        let mut v = Vec::new();
        let o = rent::OUTLINE;
        for i in 0..o.len() {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            v.push(([a.0 as f32, a.1 as f32], [b.0 as f32, b.1 as f32]));
        }
        for w in rent::FRONT.windows(2) {
            v.push((
                [w[0].0 as f32, w[0].1 as f32],
                [w[1].0 as f32, w[1].1 as f32],
            ));
        }
        v
    });
    let mut best = f32::MAX;
    for &(a, b) in lines {
        let (ab, ap) = ([b[0] - a[0], b[1] - a[1]], [x - a[0], z - a[1]]);
        let l2 = ab[0] * ab[0] + ab[1] * ab[1];
        let t = if l2 > 0.0 {
            ((ap[0] * ab[0] + ap[1] * ab[1]) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (dx, dz) = (ap[0] - ab[0] * t, ap[1] - ab[1] * t);
        best = best.min(dx * dx + dz * dz);
    }
    best.sqrt()
}

/// **How far up into the rock the underside is at a map point**, 0 (the box's
/// own plane: a pendant's tip) to [`RELIEF`] metres.
pub fn lift(x: f32, z: f32) -> f32 {
    let broad = vnoise(WORLD, x / 61.0, z / 61.0, 1);
    let mid = vnoise(WORLD, x / 24.0, z / 24.0, 2);
    let fine = vnoise(WORLD, x / 9.5, z / 9.5, 3);
    let n = 0.5 * broad + 0.34 * mid + 0.16 * fine;
    // The low points of the noise are cones, hanging: the square root of a
    // quadratic minimum is a point.
    let low = ((n - 0.22) / 0.5).clamp(0.0, 1.0).sqrt();
    // Fins hanging along creases.
    let c = vnoise(WORLD, x / 33.0 + 0.3 * z / 33.0, z / 29.0, 4);
    let fin = (1.0 - (2.0 * c - 1.0).abs()).powi(3);
    let u = (RELIEF * low - 3.0 * fin).max(0.0);
    // Nothing at a seam: the lid's underside, or the opening of a hole.
    let seam = from_a_seam(x, z).min(super::throat::from_a_hole(x, z));
    let u = u * smooth(seam / SEAM);
    // Flat where the great fall's collar lies under it.
    if u > 0.0 {
        u * smooth((super::fallwall::depth(x, z) - super::fallwall::FLAT) / 8.0)
    } else {
        u
    }
}

/// Where the day comes in: how open to a hole a point is, 0..1, and its
/// distance, metres.
fn opening(x: f32, z: f32) -> (f32, f32) {
    let d = super::throat::from_a_hole(x, z);
    ((-d / look::cave::THROAT_UNDER_FADE).exp(), d)
}

impl Kit {
    /// One triangle, flat, wound to face `out`, lit as if it faced `normal`,
    /// a colour and a gain at each corner.
    pub(super) fn glow_tri(
        &mut self,
        pts: [Vec3; 3],
        out: Vec3,
        normal: Vec3,
        c: [([f32; 3], f32); 3],
    ) {
        let raw = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        if raw.length_squared() < 1e-9 {
            return;
        }
        let flip = raw.dot(out) < 0.0;
        let base = self.p.len() as u32;
        let n = normal.normalize_or(Vec3::Y).to_array();
        for (p, (rgb, gain)) in pts.iter().zip(c) {
            let l = look::tint::linear(rgb);
            self.p.push(p.to_array());
            self.n.push(n);
            self.c.push([l[0], l[1], l[2], gain.max(1.0)]);
        }
        if flip {
            self.i.extend_from_slice(&[base, base + 2, base + 1]);
        } else {
            self.i.extend_from_slice(&[base, base + 1, base + 2]);
        }
    }

    /// **A soft halo**: a fan of triangles about `centre`, the colour (and its
    /// alpha) at the middle, a little under half of it a third of the way out
    /// and nothing at the rim `ring`, for blending in `Add`: a bell, not a
    /// cone.
    pub fn halo(&mut self, centre: Vec3, ring: &[Vec3], core: [f32; 4]) {
        let n = ring.len() as u32;
        let base = self.p.len() as u32;
        let up = (ring[1] - centre)
            .cross(ring[0] - centre)
            .normalize_or(Vec3::Y);
        self.p.push(centre.to_array());
        self.n.push(up.to_array());
        self.c.push(core);
        // The inner ring, then the rim.
        for (k, level) in [(0.38, 0.5), (1.0, 0.0)] {
            for p in ring {
                self.p.push((centre + (*p - centre) * k).to_array());
                self.n.push(up.to_array());
                self.c.push([core[0], core[1], core[2], core[3] * level]);
            }
        }
        let (inner, rim) = (base + 1, base + 1 + n);
        for k in 0..n {
            let k1 = (k + 1) % n;
            self.i.extend_from_slice(&[base, inner + k, inner + k1]);
            self.i.extend_from_slice(&[
                inner + k,
                rim + k,
                rim + k1,
                inner + k,
                rim + k1,
                inner + k1,
            ]);
        }
    }
}

/// Lines across `lo..hi`: both ends and every multiple of `step` between, with
/// any that fall within a metre of another dropped.
fn lattice(lo: f32, hi: f32, step: f32) -> Vec<f32> {
    let mut v = vec![lo];
    let mut k = (lo / step).floor() + 1.0;
    while k * step < hi - 1.0 {
        if k * step > lo + 1.0 {
            v.push(k * step);
        }
        k += 1.0;
    }
    v.push(hi);
    v
}

/// The underside's rock about a world point `m`, `um` of the relief up.
pub(super) fn under_rock(m: Vec3, um: f32) -> [f32; 3] {
    let stain = vnoise(WORLD, m.x / 43.0, m.z / 43.0, 5);
    let damp = vnoise(WORLD, m.x / 27.0, m.z / 27.0, 6) * um;
    let jitter = hash01(WORLD, (m.x * 3.1) as i32 as u32, (m.z * 3.7) as i32 as u32);
    // Pendants' tips catch the glow; the hollows are dark.
    let tone = (0.80 - 0.75 * um + 0.3 * (jitter - 0.5)).clamp(0.0, 1.0);
    look::cave::rock(tone, stain, damp)
}

/// The colour and the gain of that rock at a corner: paler and lit by the
/// day where a hole opens.
pub(super) fn under_colour(p: &Palette, rock: [f32; 3], x: f32, z: f32) -> ([f32; 3], f32) {
    let (k, _) = opening(x, z);
    (
        look::tint::mix(rock, p.lip_rock(), k * 0.8),
        1.0 + (look::cave::THROAT_UNDER_GAIN - 1.0) * k,
    )
}

/// **A slab of the roof**: `min` and `max` are its corners on the map; the
/// mesh is in its own coordinates about its middle, its underside lifted into
/// the rock, its faces on a hole drawn as throat.
pub fn roof(min: Vec3, max: Vec3, p: &Palette, near: bool) -> Mesh {
    let centre = (min + max) * 0.5;
    let cell = if near { CELL } else { CELL_FAR };
    let mut kit = Kit::new();
    let bone = p.lip_rock();
    let local = |x: f32, y: f32, z: f32| Vec3::new(x - centre.x, y - centre.y, z - centre.z);
    let floor = min.y;
    // ---- The underside ----------------------------------------------------
    let xs = lattice(min.x, max.x, cell);
    let zs = lattice(min.z, max.z, cell);
    let hgt = |x: f32, z: f32| lift(x, z);
    for j in 0..zs.len() - 1 {
        for i in 0..xs.len() - 1 {
            let (x0, x1, z0, z1) = (xs[i], xs[i + 1], zs[j], zs[j + 1]);
            let q = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
            let u = q.map(|[x, z]| hgt(x, z));
            // By the great fall's hole the cell is cut back from it, in
            // small parts: flat near the hole, and as the whole cell's
            // corners beyond, so that it still meets its neighbours.
            let mut parts = Vec::new();
            match super::fallwall::cut_back(q) {
                None => parts.push((q, u)),
                Some(cells) => {
                    for cell in cells {
                        let pts = cell.map(|[s, t]| super::fallwall::between(q, s, t));
                        let up = [0, 1, 2, 3].map(|k| {
                            let [s, t] = cell[k];
                            let near = u[0] + (u[1] - u[0]) * s;
                            let far = u[3] + (u[2] - u[3]) * s;
                            if super::fallwall::depth(pts[k][0], pts[k][1]) < super::fallwall::FLAT
                            {
                                0.0
                            } else {
                                near + (far - near) * t
                            }
                        });
                        parts.push((pts, up));
                    }
                }
            }
            for (q, u) in parts {
                let pts = [0, 1, 2, 3].map(|k| local(q[k][0], floor + u[k], q[k][1]));
                // The diagonal that follows the low corners, so a pendant is a
                // point and not a crease.
                let flip = (u[0] + u[2]) < (u[1] + u[3]);
                let tris: [[usize; 3]; 2] = if flip {
                    [[0, 1, 3], [1, 2, 3]]
                } else {
                    [[0, 1, 2], [0, 2, 3]]
                };
                for t in tris {
                    let (a, b, c) = (pts[t[0]], pts[t[1]], pts[t[2]]);
                    let m = (a + b + c) / 3.0 + centre;
                    let um = (u[t[0]] + u[t[1]] + u[t[2]]) / 3.0 / RELIEF;
                    let rock = under_rock(m, um);
                    let raw = (b - a).cross(c - a).normalize_or(Vec3::NEG_Y);
                    let facing = if raw.y > 0.0 { -raw } else { raw };
                    let lit = Vec3::new(facing.x * 0.9, 0.0, facing.z * 0.9) + Vec3::Y * 0.5;
                    let col = |v: Vec3| under_colour(p, rock, v.x + centre.x, v.z + centre.z);
                    kit.glow_tri([a, b, c], Vec3::NEG_Y, lit, [col(a), col(b), col(c)]);
                }
            }
        }
    }
    // The dark cap above the relief: a hairline between slabs shows rock.
    let cap = look::cave::rock(0.0, 0.0, 0.0).map(|v| v * 0.6);
    let y = floor + RELIEF + 0.5;
    let q = [
        [min.x, min.z],
        [max.x, min.z],
        [max.x, max.z],
        [min.x, max.z],
    ];
    let whole = vec![[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]];
    for part in super::fallwall::cut_back(q).unwrap_or(whole) {
        let k = part.map(|[s, t]| {
            let [x, z] = super::fallwall::between(q, s, t);
            local(x, y, z)
        });
        for t in [[0, 1, 2], [0, 2, 3]] {
            kit.glow_tri(t.map(|i| k[i]), Vec3::NEG_Y, Vec3::Y, [(cap, 1.0); 3]);
        }
    }
    // ---- A few stalactites of their own -------------------------------------
    for j in 0..if near { zs.len() - 1 } else { 0 } {
        for i in 0..xs.len() - 1 {
            let (x0, x1, z0, z1) = (xs[i], xs[i + 1], zs[j], zs[j + 1]);
            let key = (x0 * 0.5) as i32 as u32;
            let kz = (z0 * 0.5) as i32 as u32;
            let seed = hash01(WORLD, key, kz);
            if seed > 0.22 {
                continue;
            }
            let s1 = seed / 0.22;
            let r = 1.1 + 1.6 * hash01(WORLD ^ 7, key, kz);
            let (cx, cz) = (
                x0 + (x1 - x0) * (0.3 + 0.4 * hash01(WORLD ^ 8, key, kz)),
                z0 + (z1 - z0) * (0.3 + 0.4 * hash01(WORLD ^ 9, key, kz)),
            );
            if cx - r < min.x || cx + r > max.x || cz - r < min.z || cz + r > max.z {
                continue;
            }
            let u = hgt(cx, cz);
            if u < 2.0 {
                continue;
            }
            let long = u * (0.55 + 0.4 * s1);
            let base_y = floor + u + 0.3;
            let tip = local(cx, base_y - long - 0.3, cz);
            let ring: Vec<Vec3> = (0..6)
                .map(|k| {
                    let a = std::f32::consts::TAU * (k as f32 + 0.5 * s1) / 6.0;
                    local(cx + r * a.cos(), base_y, cz + r * a.sin())
                })
                .collect();
            let (k0, _) = opening(cx, cz);
            for k in 0..6 {
                let (a, b) = (ring[k], ring[(k + 1) % 6]);
                let out = (a + b) * 0.5 - local(cx, base_y, cz);
                let tone = 0.55 + 0.25 * hash01(WORLD, k as u32, (cx * 5.0) as i32 as u32);
                let rock = look::cave::rock(tone, 0.2, 0.2);
                let lit = Vec3::new(out.x, 0.0, out.z).normalize_or(Vec3::X) * 0.9 + Vec3::Y * 0.5;
                let c = (
                    look::tint::mix(rock, bone, k0 * 0.8),
                    1.0 + (look::cave::THROAT_UNDER_GAIN - 1.0) * k0,
                );
                kit.glow_tri([a, b, tip], out + Vec3::NEG_Y * 0.3, lit, [c, c, c]);
            }
        }
    }
    // ---- The throats --------------------------------------------------------
    // Each of the four faces, a cell at a time, where it is on a hole.
    let sides = [
        (Vec3::NEG_X, (min.x, min.z), (min.x, max.z)),
        (Vec3::X, (max.x, min.z), (max.x, max.z)),
        (Vec3::NEG_Z, (min.x, min.z), (max.x, min.z)),
        (Vec3::Z, (min.x, max.z), (max.x, max.z)),
    ];
    for (out, a, b) in sides {
        throat(&mut kit, centre, out, a, b, floor, max.y, bone);
    }
    // A sliver by the great fall is cut away whole: a speck inside the rock,
    // under the ground, so that no mesh is empty.
    if kit.len() == 0 {
        let top = Vec3::Y * ((max.y - min.y) * 0.5 - 0.1);
        let c = (cap, 1.0);
        let pts = [top, top + Vec3::X * 0.02, top - Vec3::Y * 0.02];
        kit.glow_tri(pts, Vec3::Z, Vec3::Y, [c, c, c]);
    }
    kit.build()
}

/// Every box a roof slab's face can stand against, as (min, max) corners in
/// metres, once: the roof's own slabs, **the lid** (`layout::lid`, whose
/// undersides begin 30 cm over theirs) and the pit's back wall. What a face
/// asks when it wants to know who stands against it.
fn slabs() -> &'static [([f32; 3], [f32; 3])] {
    static SLABS: std::sync::OnceLock<Vec<([f32; 3], [f32; 3])>> = std::sync::OnceLock::new();
    SLABS.get_or_init(|| {
        let mut all = sim::underfall::roof::near();
        all.extend(sim::underfall::roof::infill());
        all.extend(sim::underfall::roof::wall());
        all.extend(sim::underfall::layout::lid());
        all.iter()
            .map(|s| {
                let f = |v: sim::Fx| v.to_f32_for_render();
                (
                    [f(s.min.x), f(s.min.y), f(s.min.z)],
                    [f(s.max.x), f(s.max.y), f(s.max.z)],
                )
            })
            .collect()
    })
}

/// **Where another slab stands against a face**: the stretches of it (along
/// coordinates, `lo..hi` being the face's own) that a neighbour covers, from
/// the roof's whole table. `plane` is the face's coordinate on its own axis, `out`
/// which way it faces. A neighbour that begins at the plane and reaches
/// outward, over any of the face's height, hides that stretch: it is not on the
/// hole, and it is where a cut must be nothing.
fn covered_by_neighbours(
    out: Vec3,
    plane: f32,
    lo: f32,
    hi: f32,
    y0: f32,
    y1: f32,
) -> Vec<(f32, f32)> {
    covered_in(slabs(), out, plane, lo, hi, y0, y1)
}

/// [`covered_by_neighbours`] against a given table of boxes.
fn covered_in(
    table: &[([f32; 3], [f32; 3])],
    out: Vec3,
    plane: f32,
    lo: f32,
    hi: f32,
    y0: f32,
    y1: f32,
) -> Vec<(f32, f32)> {
    const EPS: f32 = 0.06;
    let mut found: Vec<(f32, f32)> = Vec::new();
    for (mn, mx) in table.iter() {
        // Any vertical overlap: the lid's boxes begin above the roof's
        // bottoms, and a neighbour of another height still hides the stretch
        // it covers (a cut of nothing is always safe).
        if mn[1] > y1 - EPS || mx[1] < y0 + EPS {
            continue;
        }
        // The slab's two extents: across the face's axis and along it.
        let (across, along) = if out.x != 0.0 {
            ((mn[0], mx[0]), (mn[2], mx[2]))
        } else {
            ((mn[2], mx[2]), (mn[0], mx[0]))
        };
        let sign = if out.x + out.z > 0.0 { 1.0 } else { -1.0 };
        // Begins at the plane and reaches outward.
        let touches = if sign > 0.0 {
            (across.0 - plane).abs() < EPS && across.1 > plane + EPS
        } else {
            (across.1 - plane).abs() < EPS && across.0 < plane - EPS
        };
        if !touches {
            continue;
        }
        let (c0, c1) = (along.0.max(lo), along.1.min(hi));
        if c1 > c0 + EPS {
            found.push((c0, c1));
        }
    }
    found
}

/// **One face of a slab, as throat where it is on a hole**: beds of rock
/// cut back into the slab by the world's noise, the sky's gain strongest at
/// the top and falling down.
#[allow(clippy::too_many_arguments)]
fn throat(
    kit: &mut Kit,
    centre: Vec3,
    out: Vec3,
    a: (f32, f32),
    b: (f32, f32),
    y0: f32,
    y1: f32,
    bone: [f32; 3],
) {
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    let along = Vec3::new(b.0 - a.0, 0.0, b.1 - a.1) / len.max(1e-3);
    let n = (len / THROAT_CELL[0]).ceil().max(1.0) as usize;
    let rows = ((y1 - y0) / THROAT_CELL[1]).ceil().max(1.0) as usize;
    let at = |s: f32, y: f32| {
        let (x, z) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        (x, z, y)
    };
    // Is any of the face on a hole? Then all of it is drawn: the roof's boxes
    // meet the hole's outline only to within a few metres, so a face that
    // is on it here and there is the hole's wall along its whole length.
    let on_a_hole = (0..=8).any(|k| {
        let (x, z, _) = at(k as f32 / 8.0, y0);
        super::throat::from_a_hole(x, z) < THROAT_AT
    });
    // The great fall's hole has one wall for all of it (`forms::fallwall`).
    let (x, z, _) = at(0.5, y0);
    if !on_a_hole || super::throat::at_the_fall(x, z) {
        return;
    }
    // **The cut is nothing wherever the face is not open to the hole**: at its
    // two ends, so that it meets the face round the corner, and along every
    // stretch where another slab stands against it (a T-junction: the long
    // face of a column whose neighbour runs into it), and for a ramp each side
    // of those. The cut is only ever inward, so it stays in the box; and it is
    // exactly nothing at every place a neighbour's own face begins or ends, so
    // the long faces break up like the short ones without a gap to the void.
    let (lo, hi, plane) = if out.x != 0.0 {
        (a.1.min(b.1), a.1.max(b.1), a.0)
    } else {
        (a.0.min(b.0), a.0.max(b.0), a.1)
    };
    let covered = covered_by_neighbours(out, plane, lo, hi, y0, y1);
    let ends = |s: f32| {
        let t = if out.x != 0.0 {
            a.1 + (b.1 - a.1) * s
        } else {
            a.0 + (b.0 - a.0) * s
        };
        let mut d = (t - lo).min(hi - t);
        for &(c0, c1) in &covered {
            d = d.min(if t < c0 {
                c0 - t
            } else if t > c1 {
                t - c1
            } else {
                0.0
            });
        }
        smooth(d / THROAT_RAMP)
    };
    let depth = |s: f32, x: f32, y: f32, z: f32| {
        let bed = vnoise(WORLD, (y / 9.0).floor(), (x + z) / 37.0, 11);
        let wob = vnoise(WORLD, (x + z) / 6.5, y / 5.5, 12);
        let foot = smooth((y - y0) / 7.0);
        THROAT_CUT * (0.15 + 0.85 * (0.6 * bed + 0.4 * wob)) * foot * ends(s)
    };
    let vert = |s: f32, r: usize| {
        let y = y0 + (y1 - y0) * r as f32 / rows as f32;
        let (x, z, _) = at(s, y);
        let d = depth(s, x, y, z);
        let into = -out * d;
        let jag =
            along * (vnoise(WORLD, x / 4.0, y / 4.0, 13) - 0.5) * 1.2 * (d / THROAT_CUT) * ends(s);
        (Vec3::new(x, y, z) + into + jag, y, x, z)
    };
    for i in 0..n {
        let (s0, s1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        for r in 0..rows {
            let v = [vert(s0, r), vert(s1, r), vert(s1, r + 1), vert(s0, r + 1)];
            let pt = v.map(|(p, ..)| p - centre);
            let colour = |k: usize, tone: f32, stain: f32| {
                let (_, y, x, z) = v[k];
                let share = ((y - y0) / (y1 - y0)).clamp(0.0, 1.0);
                let (open, _) = opening(x, z);
                let lit = look::cave::THROAT_GAIN * share.powf(look::cave::THROAT_FALL) * open;
                let rock = look::cave::rock(tone, stain, 0.0);
                (
                    look::tint::mix(rock, bone, (0.35 + 0.5 * share) * open),
                    1.0 + lit,
                )
            };
            let m = (v[0].0 + v[2].0) * 0.5;
            let tone = 0.42
                + 0.35 * vnoise(WORLD, (m.x + m.z) / 9.0, m.y / 6.0, 14)
                + 0.1 * (hash01(WORLD, (m.x * 2.0) as i32 as u32, (m.y * 2.0) as i32 as u32) - 0.5);
            let stain = vnoise(WORLD, (m.x + m.z) / 31.0, m.y / 17.0, 15);
            // Two triangles a cell, the diagonal alternating.
            let flip = (i + r) % 2 == 0;
            let tris: [[usize; 3]; 2] = if flip {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 1, 3], [1, 2, 3]]
            };
            for t in tris {
                let raw = (pt[t[1]] - pt[t[0]]).cross(pt[t[2]] - pt[t[0]]);
                // **The sky's light falls on a bed's tread and not on its
                // underside**: the gain a triangle is given is scaled by how
                // far it faces up, so the beds' steps show as light and shade
                // instead of one pale wash across the whole wall.
                let up = (raw.normalize_or(out) * raw.dot(out).signum()).y;
                let sky = (look::cave::THROAT_SKY[0] + look::cave::THROAT_SKY[1] * up)
                    .clamp(look::cave::THROAT_SKY[2], look::cave::THROAT_SKY[3]);
                let c = t.map(|k| {
                    let (rgb, gain) = colour(k, tone, stain);
                    (rgb, 1.0 + (gain - 1.0) * sky)
                });
                let lit = (raw.normalize_or(out) * raw.dot(out).signum()
                    + out * look::cave::THROAT_FACET)
                    .normalize_or(out);
                kit.glow_tri([pt[t[0]], pt[t[1]], pt[t[2]]], out, lit, c);
            }
        }
    }
}

/// **The end wall of the pit**: one chunk of `roof::wall`, its face toward the
/// pit drawn as beds stacked from the floor up to the lid, each cut back a
/// different amount into the box, a tread between.
pub fn wall(min: Vec3, max: Vec3) -> Mesh {
    let centre = (min + max) * 0.5;
    let mut kit = Kit::new();
    let local = |x: f32, y: f32, z: f32| Vec3::new(x - centre.x, y - centre.y, z - centre.z);
    let top = WALL_TOP.min(max.y);
    let xs = lattice(min.x, max.x, WALL_CELL);
    // Beds from the floor up, on a lattice of the world's heights.
    let mut ys = vec![min.y];
    let mut k = (min.y / WALL_BED).floor() + 1.0;
    while k * WALL_BED < top - 2.0 {
        ys.push(k * WALL_BED);
        k += 1.0;
    }
    ys.push(top);
    let cut = |x: f32, y: f32| {
        // A bed's own recession, and a wander along it.
        let b = (y / WALL_BED).floor();
        let own = vnoise(WORLD, b * 1.7, 0.5, 21);
        let along = vnoise(WORLD, x / 13.0, b * 0.9, 22);
        WALL_CUT * (0.1 + 0.9 * (0.65 * own + 0.35 * along))
    };
    let z0 = min.z;
    let lower = |j: usize| ys[j];
    for j in 0..ys.len() - 1 {
        let (ya, yb) = (lower(j), lower(j + 1));
        let ymid = (ya + yb) * 0.5;
        for i in 0..xs.len() - 1 {
            let (xa, xb) = (xs[i], xs[i + 1]);
            // The face of the bed: a vertical slab at its own cut.
            let (da, db) = (cut(xa, ymid), cut(xb, ymid));
            let q = [
                local(xa, ya, z0 + da),
                local(xb, ya, z0 + db),
                local(xb, yb, z0 + db),
                local(xa, yb, z0 + da),
            ];
            let m = (q[0] + q[2]) * 0.5 + centre;
            let bed = (((m.y / WALL_BED).floor() * 12.9898).sin() * 43758.5)
                .fract()
                .abs();
            let tone = 0.18 + 0.4 * bed + 0.3 * vnoise(WORLD, m.x / 17.0, m.y / 6.0, 23);
            let stain = vnoise(WORLD, m.x / 37.0, m.y / 23.0, 24);
            let damp = ((20.0 - m.y) / 20.0).clamp(0.0, 1.0);
            let rock = look::cave::rock(tone, stain, damp);
            let g = (rock, 1.0);
            kit.glow_tri(
                [q[0], q[1], q[2]],
                Vec3::NEG_Z,
                Vec3::new(0.0, 0.3, -1.0),
                [g, g, g],
            );
            kit.glow_tri(
                [q[0], q[2], q[3]],
                Vec3::NEG_Z,
                Vec3::new(0.0, 0.3, -1.0),
                [g, g, g],
            );
            // The tread over it, to the bed above.
            if j + 2 < ys.len() {
                let (na, nb) = (
                    cut(xa, (yb + ys[j + 2]) * 0.5),
                    cut(xb, (yb + ys[j + 2]) * 0.5),
                );
                let t = [
                    local(xa, yb, z0 + da),
                    local(xb, yb, z0 + db),
                    local(xb, yb, z0 + nb),
                    local(xa, yb, z0 + na),
                ];
                let shade = look::cave::rock((tone + 0.15).min(1.0), stain, damp * 0.5);
                let g = (shade, 1.0);
                // Up if the bed above is cut back further, down (an
                // overhang's underside) if it stands out.
                let up = if (na + nb) > (da + db) {
                    Vec3::Y
                } else {
                    Vec3::NEG_Y
                };
                kit.glow_tri(
                    [t[0], t[1], t[2]],
                    up,
                    up * 0.6 + Vec3::NEG_Z * 0.4,
                    [g, g, g],
                );
                kit.glow_tri(
                    [t[0], t[2], t[3]],
                    up,
                    up * 0.6 + Vec3::NEG_Z * 0.4,
                    [g, g, g],
                );
            }
        }
    }
    // The two ends of the chunk, closed from this chunk's own cut face right
    // back to the box's back: wherever the next chunk stands further back (the
    // chunks are ragged by a few metres) this is the rock that shows, and where
    // it stands out it is hidden in it. Never a crack to the void.
    for (x, out) in [(min.x, Vec3::NEG_X), (max.x, Vec3::X)] {
        for j in 0..ys.len() - 1 {
            let (ya, yb) = (ys[j], ys[j + 1]);
            let d = cut(x, (ya + yb) * 0.5);
            let q = [
                local(x, ya, z0 + d),
                local(x, ya, max.z),
                local(x, yb, max.z),
                local(x, yb, z0 + d),
            ];
            let g = (look::cave::rock(0.25, 0.0, 0.0), 1.0);
            kit.glow_tri([q[0], q[1], q[2]], out, out, [g, g, g]);
            kit.glow_tri([q[0], q[2], q[3]], out, out, [g, g, g]);
        }
    }
    // A cap over the top bed, at the lid: where the lid's underside is
    // higher than the wall is drawn, the wall is closed and not open to the
    // void above it.
    let g = (look::cave::rock(0.1, 0.0, 0.0), 1.0);
    let t = [
        local(min.x, top, z0),
        local(max.x, top, z0),
        local(max.x, top, max.z),
        local(min.x, top, max.z),
    ];
    kit.glow_tri([t[0], t[1], t[2]], Vec3::NEG_Y, Vec3::Y, [g, g, g]);
    kit.glow_tri([t[0], t[2], t[3]], Vec3::NEG_Y, Vec3::Y, [g, g, g]);
    kit.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::underfall::layout::SHELF_TOP;

    fn inside(mesh: &Mesh, half: Vec3) {
        let ps = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions");
        assert!(!ps.is_empty());
        for p in ps {
            let v = Vec3::from(*p);
            assert!(
                v.x.abs() <= half.x + 1e-3
                    && v.y.abs() <= half.y + 1e-3
                    && v.z.abs() <= half.z + 1e-3,
                "{v:?} outside {half:?}"
            );
        }
    }

    #[test]
    fn the_roof_and_the_wall_stay_inside_their_boxes_and_never_hang_below_them() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let under = SHELF_UNDER as f32 - 0.3;
        // A column in the new hole, one over the pit and a long one.
        for (lo, hi) in [
            (
                Vec3::new(-40.0, under, -70.0),
                Vec3::new(-36.0, SHELF_TOP as f32, 80.0),
            ),
            (
                Vec3::new(-100.0, under, 300.0),
                Vec3::new(120.0, SHELF_TOP as f32, 305.0),
            ),
            (
                Vec3::new(3.0, under, 485.0),
                Vec3::new(9.0, SHELF_TOP as f32, 500.0),
            ),
        ] {
            inside(&roof(lo, hi, &p, true), (hi - lo) * 0.5);
            inside(&roof(lo, hi, &p, false), (hi - lo) * 0.5);
        }
        let (lo, hi) = (
            Vec3::new(-150.0, -10.0, 966.0),
            Vec3::new(0.0, SHELF_TOP as f32, 984.0),
        );
        inside(&wall(lo, hi), (hi - lo) * 0.5);
    }

    #[test]
    fn the_underside_is_lifted_into_the_rock_and_meets_a_seam_flat() {
        for k in 0..200 {
            let (x, z) = (k as f32 * 7.3 - 500.0, 120.0 + k as f32 * 3.1);
            let u = lift(x, z);
            assert!((0.0..=RELIEF).contains(&u), "{u}");
        }
        // On the new hole's back edge there is none.
        assert!(lift(-38.0, -22.0) < 0.05);
    }

    type Table = [([f32; 3], [f32; 3])];

    #[allow(non_snake_case)]
    fn B(x0: f32, x1: f32, z0: f32, z1: f32) -> ([f32; 3], [f32; 3]) {
        ([x0, 0.0, z0], [x1, 10.0, z1])
    }

    /// A face of the box at x 0..4, on its +x side (the plane x = 4), along z
    /// 0..20, against a table.
    fn on_east(table: &Table) -> Vec<(f32, f32)> {
        covered_in(table, Vec3::X, 4.0, 0.0, 20.0, 0.0, 10.0)
    }

    #[test]
    fn a_neighbour_that_runs_into_the_face_covers_its_stretch() {
        // A T-junction: a column from the plane outward, along z 6..12.
        assert_eq!(on_east(&[B(4.0, 9.0, 6.0, 12.0)]), vec![(6.0, 12.0)]);
        // A partial overlap past the face's end is clipped to it.
        assert_eq!(on_east(&[B(4.0, 9.0, 16.0, 30.0)]), vec![(16.0, 20.0)]);
    }

    #[test]
    fn a_corner_touch_or_a_neighbour_the_other_way_covers_nothing() {
        // Touches at one z only; stands on the face's own side; away from it.
        assert!(on_east(&[B(4.0, 9.0, 20.0, 30.0)]).is_empty());
        assert!(on_east(&[B(-5.0, 4.0, 6.0, 12.0)]).is_empty());
        assert!(on_east(&[B(6.0, 9.0, 6.0, 12.0)]).is_empty());
    }

    #[test]
    fn a_neighbour_of_another_height_covers_where_it_overlaps() {
        let short = ([4.0, 0.3, 6.0], [9.0, 5.0, 12.0]);
        let tall = ([4.0, -5.0, 2.0], [9.0, 30.0, 4.0]);
        let above = ([4.0, 11.0, 14.0], [9.0, 20.0, 18.0]);
        assert_eq!(
            on_east(&[short, tall, above]),
            vec![(6.0, 12.0), (2.0, 4.0)]
        );
    }

    #[test]
    fn the_lid_and_the_back_wall_are_neighbours_too() {
        use sim::underfall::layout::SHELF_UNDER;
        // A roof slab's face and a lid box standing against it: the lid begins
        // 30 cm over the slab's bottom.
        let (y0, y1) = (SHELF_UNDER as f32 - 0.3, SHELF_TOP as f32);
        let lid = ([4.0, SHELF_UNDER as f32, 6.0], [30.0, y1, 12.0]);
        let c = covered_in(&[lid], Vec3::X, 4.0, 0.0, 20.0, y0, y1);
        assert_eq!(c, vec![(6.0, 12.0)]);
        // And the real table holds them: the lid's near rim columns and the
        // back wall's chunks are in it.
        let all = slabs();
        let n = sim::underfall::roof::near().len()
            + sim::underfall::roof::infill().len()
            + sim::underfall::roof::wall().len()
            + sim::underfall::layout::lid().len();
        assert_eq!(all.len(), n);
    }
}
