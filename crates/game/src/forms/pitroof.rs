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
pub(super) const DOWN: f32 = 14.5;
/// The grid is laid in squares this wide, metres, each cut its own way: fine
/// over the pit's middle, coarser toward the mountains, coarsest behind the
/// walls, where only the lid's underside runs on.
const BIG: f32 = 32.0;
/// How much of the cave's noise is left on the rock as grain.
const GRAIN: f32 = 0.3;

/// Where the beds slope this much, metres a metre, or hang, the grid is
/// finest.
const FACE: f32 = 0.3;
/// How far apart the strata of a fold are, metres of hang.
const STRATUM: f32 = 2.7;

/// The squares of the pit whose beds are steep somewhere, by `(i, k)` from
/// `(-16, -8)`: found once.
fn steep_square(i: i32, k: i32) -> bool {
    const SIDE: (i32, i32) = (32, 40);
    static STEEP: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let all = STEEP.get_or_init(|| {
        (0..SIDE.0 * SIDE.1)
            .map(|n| {
                let (i, k) = (n % SIDE.0 - 16, n / SIDE.0 - 8);
                (0..25).any(|m| {
                    let x = i as f32 * BIG + (m % 5) as f32 * 8.0;
                    let z = k as f32 * BIG + (m / 5) as f32 * 8.0;
                    slope(x, z, 4.0) > FACE || beds(x, z) < -1.5
                })
            })
            .collect()
    });
    let (a, b) = (i + 16, k + 8);
    (0..SIDE.0).contains(&a) && (0..SIDE.1).contains(&b) && all[(b * SIDE.0 + a) as usize]
}

/// How steep the beds are at a point, metres a metre, over `d` either way.
fn slope(x: f32, z: f32, d: f32) -> f32 {
    let dx = beds(x + d, z) - beds(x - d, z);
    let dz = beds(x, z + d) - beds(x, z - d);
    dx.hypot(dz) / (2.0 * d)
}

/// How wide the cells of a big square are, by which square it is.
fn cell(i: i32, k: i32) -> f32 {
    if steep_square(i, k) {
        return 4.0;
    }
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
    let beds = beds(x, z);
    // **A bed that slipped broke as it went**: blocks of it stand out and
    // are missing, so that a fold's edge is torn rock and not a swell.
    let torn = smooth((-beds - 0.5) / 3.0);
    let block = vnoise(0x70a1, x / 19.0, z / 19.0, 1) - 0.5;
    let stone = vnoise(0x70a1, x / 7.0, z / 7.0, 2) - 0.5;
    // Most on the face; the long side is broken only a little.
    let face = 0.25 + 0.75 * smooth((slope(x, z, 4.0) - 0.15) / 0.3);
    let broken = torn * face * (5.0 * block + 3.0 * stone);
    (beds + broken + GRAIN * super::cavern::lift(x, z)).clamp(-DOWN, UP)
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

/// **The rock at a corner**: its colour, its gain and the way it takes the
/// light, of the map point and of which stratum the triangle is in (`bed`),
/// so that the surface is shaded as smoothly as it runs, no cell of the grid
/// shows, and a fold's strata are sharp.
pub(super) fn shade(p: &Palette, v: Vec3, bed: i32) -> (([f32; 3], f32), Vec3) {
    // Stains and damp in broad patches.
    let broad = vnoise(0x700f, v.x / 41.0, v.z / 41.0, 2);
    let near = vnoise(0x700f, v.x / 17.0, v.z / 17.0, 3);
    let tone = 0.25 + 0.4 * broad + 0.3 * near;
    let stain = vnoise(0x700f, v.x / 57.0, v.z / 57.0, 4);
    let damp = vnoise(0x700f, v.x / 29.0, v.z / 29.0, 5) * (v.y / UP).clamp(0.0, 1.0);
    let rock = look::cave::rock(tone, stain, damp);
    // What a fold that hangs here makes of it.
    let hang = -beds(v.x, v.z);
    let into = smooth((hang - 0.2) / 2.5);
    let steep = smooth((slope(v.x, v.z, 3.0) - 0.22) / 0.35);
    // The lip: deep, and the face falls away from it on one side.
    let beside = slope(v.x + 3.0, v.z, 3.0)
        .max(slope(v.x - 3.0, v.z, 3.0))
        .max(slope(v.x, v.z + 3.0, 3.0))
        .max(slope(v.x, v.z - 3.0, 3.0));
    let lip = smooth((hang - 6.0) / 3.0) * (1.0 - steep) * smooth((beside - 0.35) / 0.3);
    let (rock, catch) = look::cave::fold(rock, into, steep, bed, lip);
    // The slope over a few metres either way.
    const D: f32 = 2.0;
    let dx = (height(v.x + D, v.z) - height(v.x - D, v.z)) / (2.0 * D);
    let dz = (height(v.x, v.z + D) - height(v.x, v.z - D)) / (2.0 * D);
    let down = Vec3::new(dx, -1.0, dz).normalize();
    let lit = Vec3::new(down.x * 0.9, 0.0, down.z * 0.9) + Vec3::Y * 0.5;
    let (rgb, gain) = super::cavern::under_colour(p, rock, v.x, v.z);
    ((rgb, gain * catch), lit)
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
                            emit(kit, p, origin, v, 0);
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
                    strata(kit, p, origin, &face, &poly);
                }
            }
        }
    }
}

/// **A part of a face, cut where a fold's strata cross it**: each band is
/// its own colour, and the lines between run along the beds, sharp however
/// coarse the grid.
fn strata(kit: &mut Kit, p: &Palette, origin: Vec3, face: &Face, poly: &[[f32; 2]]) {
    if poly.len() < 3 {
        return;
    }
    // The face's plane: `y = a x + b z + c`.
    let c = face.at(0.0, 0.0);
    let (a, b) = (face.at(1.0, 0.0) - c, face.at(0.0, 1.0) - c);
    let ys = poly.iter().map(|q| face.at(q[0], q[1]));
    let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
    let band = |y: f32| (-y / STRATUM).floor() as i32;
    let mut emit_part = |part: &[[f32; 2]], bed: i32| {
        let v = |n: usize| {
            let [x, z] = part[n];
            Vec3::new(x, face.at(x, z), z)
        };
        for n in 1..part.len().saturating_sub(1) {
            emit(kit, p, origin, [v(0), v(n), v(n + 1)], bed);
        }
    };
    // Only rock that hangs has strata to show.
    if lo > -0.4 || band(lo) == band(hi.min(-0.01)) && hi < 0.0 {
        emit_part(poly, band(lo.min(0.0)));
        return;
    }
    let mut part = Vec::new();
    let mut rest = Vec::new();
    for bed in band(hi.min(0.0))..=band(lo) {
        // Between this bed's two levels of hang.
        let top = if bed <= 0 {
            f32::MAX
        } else {
            -(bed as f32) * STRATUM
        };
        let foot = -(bed as f32 + 1.0) * STRATUM;
        clip(poly, (a, b, foot - c), &mut rest);
        if top < f32::MAX {
            clip(&rest, (-a, -b, c - top), &mut part);
            emit_part(&part, bed);
        } else {
            emit_part(&rest, bed);
        }
    }
}

/// One triangle of the surface into the mesh, wound to face down.
fn emit(kit: &mut Kit, p: &Palette, origin: Vec3, v: [Vec3; 3], bed: i32) {
    let raw = (v[1] - v[0]).cross(v[2] - v[0]);
    if raw.length_squared() < 1e-9 {
        return;
    }
    let base = kit.p.len() as u32;
    for v in v {
        let ((rgb, gain), lit) = shade(p, v, bed);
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
