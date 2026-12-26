//! **The roof and the end wall of the Underfall, drawn as cave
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
//!   domes and hollows with pendants hung at the low points, fins
//!   hanging along crease lines, the lift is a
//!   function of the *world* point so that two slabs that meet agree along the
//!   edge, and it fades to nothing at the lid's own underside and at a hole,
//!   where the roof meets something drawn another way. Above the lifted
//!   surface is a dark cap, so a hairline between two slabs shows the dark of
//!   the rock and not the sky.
//! - **The faces that look into a hole are not drawn**: each hole has one
//!   wall of its own, following its outline (`crate::bowl_holes`,
//!   `forms::fallwall`), so that no box face shows there.
//! - **The end wall** ([`wall`]) is stacked beds, each cut back a different
//!   amount, with a tread of rock between them.
//!
//! Colours are `look::cave::rock`; nothing here decides one. Every vertex
//! carries the gain on the ambient term in its alpha, as `throat` does.

use super::*;
use sim::underfall::layout::SHELF_UNDER;

/// The most the grain goes up into a slab, metres.
const RELIEF: f32 = 7.0;
/// How far from a hole the rock's grain is brought back to the box's plane,
/// metres.
const SEAM: f32 = 16.0;
/// The world's own seed for the cave's noise: a function of the world point
/// only, so slabs that touch agree.
const WORLD: u32 = 0x5ea1;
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
        && f(s.max.y) == ROOF_TOP_M
        && (f(s.min.y) - (SHELF_UNDER as f32 - 0.3)).abs() < 0.01
}

/// **Is this box a chunk of the pit's end wall** (`sim::underfall::roof::wall`)?
pub fn is_wall(s: &sim::arena::Solid) -> bool {
    use sim::underfall::roof::{WALL_DEEP, WALL_Z};
    let f = |v: sim::Fx| v.to_f32_for_render();
    s.material == sim::arena::Material::Rock
        && matches!(s.shape, sim::arena::Shape::Box)
        && f(s.max.y) == ROOF_TOP_M
        && f(s.min.y) == -10.0
        && f(s.min.z) >= WALL_Z as f32
        && f(s.max.z) == (WALL_Z + WALL_DEEP) as f32
}

const ROOF_TOP_M: f32 = sim::underfall::layout::ROOF_TOP as f32;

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
    // Nothing at the opening of a hole.
    let seam = super::throat::from_a_hole(x, z);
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
pub fn roof(min: Vec3, max: Vec3, p: &Palette, _near: bool) -> Mesh {
    let centre = (min + max) * 0.5;
    let mut kit = Kit::new();
    let local = |x: f32, y: f32, z: f32| Vec3::new(x - centre.x, y - centre.y, z - centre.z);
    let floor = min.y;
    // ---- The underside ----------------------------------------------------
    // This box's part of the one surface (`forms::pitroof`).
    super::pitroof::lay_slab(&mut kit, p, centre, (min.x, max.x), (min.z, max.z));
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
    // A sliver by the great fall is cut away whole: a speck inside the rock,
    // under the ground, so that no mesh is empty.
    if kit.len() == 0 {
        let top = Vec3::Y * ((max.y - min.y) * 0.5 - 0.1);
        let c = (cap, 1.0);
        let pts = [top, top + Vec3::X * 0.02, top - Vec3::Y * 0.02];
        kit.glow_tri(pts, Vec3::Z, Vec3::Y, [c, c, c]);
    }
    kit.weld(0);
    kit.build()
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

    /// Every vertex in the box, or under it by no more than `down`.
    fn inside(mesh: &Mesh, half: Vec3, down: f32) {
        let ps = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions");
        assert!(!ps.is_empty());
        for p in ps {
            let v = Vec3::from(*p);
            assert!(
                v.x.abs() <= half.x + 1e-3
                    && v.y <= half.y + 1e-3
                    && v.y >= -half.y - down - 1e-3
                    && v.z.abs() <= half.z + 1e-3,
                "{v:?} outside {half:?}"
            );
        }
    }

    #[test]
    fn the_roof_stays_in_its_box_but_for_a_fold_and_the_wall_in_its_box() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let under = SHELF_UNDER as f32 - 0.3;
        // A fold of the rock hangs under its box, as far as the table's
        // folds go and no further.
        let hang = super::super::pitroof::DOWN;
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
            inside(&roof(lo, hi, &p, true), (hi - lo) * 0.5, hang);
            inside(&roof(lo, hi, &p, false), (hi - lo) * 0.5, hang);
        }
        let (lo, hi) = (
            Vec3::new(-150.0, -10.0, 966.0),
            Vec3::new(0.0, SHELF_TOP as f32, 984.0),
        );
        inside(&wall(lo, hi), (hi - lo) * 0.5, 0.0);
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
}
