//! **The underside of the Underfall's roof, one surface** (the owner,
//! 2026-12-23: the roof "still seems unfinished"; a saw-toothed line crossed
//! the middle of it where two drawings of it met).
//!
//! The roof is many boxes (`sim::underfall::roof`, and the lid's,
//! `layout::lid`), and each draws the part of this surface over its own
//! footprint: [`lay`]. The surface is a function of the map point alone --
//! the folds and hollows of `sim::underfall::geology`, and a little of the
//! cave's noise as grain -- and it is **flat triangles on a grid fixed to the
//! map** ([`height`]), so that two boxes drawing the same ground draw the
//! very same triangles: no step, no gap and no tooth at any edge, however the
//! boxes are cut, and nothing that changes with the camera's distance.

use super::*;
use sim::underfall::layout::SHELF_UNDER;

/// The flat the surface is measured from: the underside of the roof's slabs,
/// thirty centimetres under the lid's.
pub(super) const FLAT: f32 = SHELF_UNDER as f32 - 0.3;
/// The most the rock goes up into its boxes, metres.
pub(super) const UP: f32 = 7.0;
/// The most it hangs below them, metres (the table's folds, and no more).
#[cfg(test)]
pub(super) const DOWN: f32 = 14.5;
/// The grid is laid in squares this wide, metres, each cut its own way: fine
/// over the pit's middle, coarser toward the mountains, coarsest behind the
/// walls, where only the lid's underside runs on.
const BIG: f32 = 32.0;
/// How much of the cave's noise is left on the rock as grain.
const GRAIN: f32 = 0.3;

/// How wide the cells of a big square are, by which square it is.
fn cell(i: i32, k: i32) -> f32 {
    let (x, z) = ((i as f32 + 0.5) * BIG, (k as f32 + 0.5) * BIG);
    let pit = (-224.0..992.0).contains(&z);
    if pit && (-288.0..448.0).contains(&x) {
        8.0
    } else if pit && x.abs() < 640.0 {
        16.0
    } else {
        BIG
    }
}

/// **How far a fold hangs (under nothing) or a hollow is worn (over it)** at
/// a map point, metres: the table's (`sim::underfall::geology::lift`).
pub(super) fn beds(x: f32, z: f32) -> f32 {
    sim::underfall::geology::lift((x * 100.0).round() as i32, (z * 100.0).round() as i32) as f32
        / 100.0
}

/// The rock's height over [`FLAT`] at a corner of the grid.
fn raw(x: f32, z: f32) -> f32 {
    (beds(x, z) + GRAIN * super::cavern::lift(x, z)).min(UP)
}

/// A corner of the grid in the big square `(i, k)`: on a side shared with a
/// coarser square, on that square's straight edge, so the two meet.
fn corner(i: i32, k: i32, x: f32, z: f32) -> f32 {
    let own = cell(i, k);
    let (x0, z0) = (i as f32 * BIG, k as f32 * BIG);
    let along = |wide: f32, at: f32, f: &dyn Fn(f32) -> f32| {
        let a = (at / wide).floor() * wide;
        let t = (at - a) / wide;
        if t > 0.0 {
            f(a) + (f(a + wide) - f(a)) * t
        } else {
            f(a)
        }
    };
    for (on, beside) in [(x == x0, (i - 1, k)), (x == x0 + BIG, (i + 1, k))] {
        let wide = cell(beside.0, beside.1);
        if on && wide > own {
            return along(wide, z, &|z| raw(x, z));
        }
    }
    for (on, beside) in [(z == z0, (i, k - 1)), (z == z0 + BIG, (i, k + 1))] {
        let wide = cell(beside.0, beside.1);
        if on && wide > own {
            return along(wide, x, &|x| raw(x, z));
        }
    }
    raw(x, z)
}

/// **One triangle of the surface**: its corners on the map, `y` the height
/// over [`FLAT`].
#[derive(Clone, Copy)]
pub(super) struct Face(pub [Vec3; 3]);

impl Face {
    /// The height of its plane at a map point.
    fn at(&self, x: f32, z: f32) -> f32 {
        let [a, b, c] = self.0;
        let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
        let u = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
        let v = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
        u * a.y + v * b.y + (1.0 - u - v) * c.y
    }
}

/// The two triangles of a cell of the grid in the big square `(i, k)`, its
/// near corner at `(x, z)`.
fn faces(i: i32, k: i32, x: f32, z: f32) -> [Face; 2] {
    let w = cell(i, k);
    let v = |x: f32, z: f32| Vec3::new(x, corner(i, k, x, z), z);
    let q = [v(x, z), v(x + w, z), v(x + w, z + w), v(x, z + w)];
    // The diagonal turns from cell to cell, so that no line runs on.
    let turn = hash01(0x700f, (x / 8.0) as i32 as u32, (z / 8.0) as i32 as u32) < 0.5;
    if turn {
        [Face([q[0], q[1], q[3]]), Face([q[1], q[2], q[3]])]
    } else {
        [Face([q[0], q[1], q[2]]), Face([q[0], q[2], q[3]])]
    }
}

/// **The rock's height over [`FLAT`] at a map point**, metres, as it is
/// drawn: what hangs from the roof stands here.
pub fn height(x: f32, z: f32) -> f32 {
    let (i, k) = ((x / BIG).floor() as i32, (z / BIG).floor() as i32);
    let w = cell(i, k);
    let (cx, cz) = ((x / w).floor() * w, (z / w).floor() * w);
    let [a, b] = faces(i, k, cx, cz);
    let inside = |f: &Face| {
        let [p, q, r] = f.0;
        let side = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
        let (s, t, u) = (side(p, q), side(q, r), side(r, p));
        (s >= -1e-3 && t >= -1e-3 && u >= -1e-3) || (s <= 1e-3 && t <= 1e-3 && u <= 1e-3)
    };
    if inside(&a) { a.at(x, z) } else { b.at(x, z) }
}

/// A part of the plan to keep: `a x + b z >= c`.
pub(super) type Keep = (f32, f32, f32);

/// A convex polygon on the plan cut to one side of a line.
fn clip(poly: &[[f32; 2]], (a, b, c): Keep, out: &mut Vec<[f32; 2]>) {
    out.clear();
    for n in 0..poly.len() {
        let (p, q) = (poly[n], poly[(n + 1) % poly.len()]);
        let (dp, dq) = (a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c);
        if dp >= 0.0 {
            out.push(p);
        }
        if (dp < 0.0) != (dq < 0.0) {
            let t = dp / (dp - dq);
            out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
}

/// **The rock at a corner**: its colour and the way it takes the light, both
/// of the map point alone, so that the surface is shaded as smoothly as it
/// runs and no cell of the grid shows.
fn shade(p: &Palette, v: Vec3) -> (([f32; 3], f32), Vec3) {
    // Stains and damp in broad patches.
    let broad = vnoise(0x700f, v.x / 41.0, v.z / 41.0, 2);
    let near = vnoise(0x700f, v.x / 17.0, v.z / 17.0, 3);
    let tone = 0.25 + 0.4 * broad + 0.3 * near;
    let stain = vnoise(0x700f, v.x / 57.0, v.z / 57.0, 4);
    let damp = vnoise(0x700f, v.x / 29.0, v.z / 29.0, 5) * (v.y / UP).clamp(0.0, 1.0);
    let rock = look::cave::rock(tone, stain, damp);
    // The slope over a cell either way.
    const D: f32 = 4.0;
    let dx = (height(v.x + D, v.z) - height(v.x - D, v.z)) / (2.0 * D);
    let dz = (height(v.x, v.z + D) - height(v.x, v.z - D)) / (2.0 * D);
    let down = Vec3::new(dx, -1.0, dz).normalize();
    let lit = Vec3::new(down.x * 0.9, 0.0, down.z * 0.9) + Vec3::Y * 0.5;
    (super::cavern::under_colour(p, rock, v.x, v.z), lit)
}

/// **Lay the surface over a part of the plan**, `x0..x1` by `z0..z1`, cut to
/// `keep`, into a mesh whose own origin stands at `origin` on the map.
pub(super) fn lay(
    kit: &mut Kit,
    p: &Palette,
    origin: Vec3,
    (x0, x1): (f32, f32),
    (z0, z1): (f32, f32),
    keep: &[Keep],
) {
    let bounds = [
        (1.0, 0.0, x0),
        (-1.0, 0.0, -x1),
        (0.0, 1.0, z0),
        (0.0, -1.0, -z1),
    ];
    let (mut poly, mut next) = (Vec::new(), Vec::new());
    let big = |v: f32| (v / BIG).floor() as i32;
    for k in big(z0)..=big(z1) {
        for i in big(x0)..=big(x1) {
            let w = cell(i, k);
            let many = (BIG / w) as usize;
            for c in 0..many * many {
                let (cx, cz) = (
                    i as f32 * BIG + (c % many) as f32 * w,
                    k as f32 * BIG + (c / many) as f32 * w,
                );
                let (ax, bx) = (cx.max(x0), (cx + w).min(x1));
                let (az, bz) = (cz.max(z0), (cz + w).min(z1));
                if bx - ax < 1e-3 || bz - az < 1e-3 {
                    continue;
                }
                let both = faces(i, k, cx, cz);
                // By the great fall's hole the cell is cut back from it, in
                // small parts, flat under the collar.
                let q = [[ax, az], [bx, az], [bx, bz], [ax, bz]];
                if let Some(parts) = super::fallwall::cut_back(q) {
                    for part in parts {
                        let pts = part.map(|[s, t]| super::fallwall::between(q, s, t));
                        for t in [[0, 1, 2], [0, 2, 3]] {
                            let v = t.map(|n| Vec3::new(pts[n][0], 0.0, pts[n][1]));
                            let v = v.map(|v| Vec3::new(v.x, height(v.x, v.z), v.z));
                            emit(kit, p, origin, v);
                        }
                    }
                    continue;
                }
                for face in both {
                    poly.clear();
                    poly.extend(face.0.map(|v| [v.x, v.z]));
                    for &side in bounds.iter().chain(keep) {
                        clip(&poly, side, &mut next);
                        std::mem::swap(&mut poly, &mut next);
                    }
                    let v = |n: usize| {
                        let [x, z] = poly[n];
                        Vec3::new(x, face.at(x, z), z)
                    };
                    for n in 1..poly.len().saturating_sub(1) {
                        emit(kit, p, origin, [v(0), v(n), v(n + 1)]);
                    }
                }
            }
        }
    }
}

/// One triangle of the surface into the mesh, wound to face down.
fn emit(kit: &mut Kit, p: &Palette, origin: Vec3, v: [Vec3; 3]) {
    let raw = (v[1] - v[0]).cross(v[2] - v[0]);
    if raw.length_squared() < 1e-9 {
        return;
    }
    let base = kit.p.len() as u32;
    for v in v {
        let ((rgb, gain), lit) = shade(p, v);
        let l = look::tint::linear(rgb);
        kit.p
            .push((Vec3::new(v.x, FLAT + v.y, v.z) - origin).to_array());
        kit.n.push(lit.normalize_or(Vec3::Y).to_array());
        kit.c.push([l[0], l[1], l[2], gain.max(1.0)]);
    }
    if raw.y > 0.0 {
        kit.i.extend_from_slice(&[base, base + 2, base + 1]);
    } else {
        kit.i.extend_from_slice(&[base, base + 1, base + 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **No step and no gap**: the surface is one height at every point, so
    /// two points a hand apart are a hand apart in height at the most, over
    /// every square's side, fine or coarse.
    #[test]
    fn the_rock_has_no_step_between_one_square_and_the_next() {
        for k in -8..32 {
            for i in -22..22 {
                for n in 0..16 {
                    let t = n as f32 * 2.0 + 0.7;
                    let (x, z) = (i as f32 * BIG, k as f32 * BIG + t);
                    for (a, b) in [
                        (height(x - 0.02, z), height(x + 0.02, z)),
                        (
                            height(k as f32 * BIG + t, i as f32 * BIG - 0.02),
                            height(k as f32 * BIG + t, i as f32 * BIG + 0.02),
                        ),
                    ] {
                        assert!((a - b).abs() < 0.1, "a step of {} m at {x}, {z}", a - b);
                        assert!((-DOWN..=UP).contains(&a), "{a} m at {x}, {z}");
                    }
                }
            }
        }
    }
}
