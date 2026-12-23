use bevy::prelude::*;
use bevy::render::mesh::VertexAttributeValues;
use look::Palette;
use sim::arena::Solid;
use sim::underfall::{debris, spray};

use super::Kit;
use super::growth::lift;
use super::growth::shapes::lump;
use crate::shapes::hash01;

/// The most a lump's vertices reach past its radii (`shapes::lump`'s jitter).
const JIT: f32 = 1.2;

/// How square a heap's outline is at the top and foot: a superellipse of this
/// power (`|x/a|^P + |z/b|^P = 1`), so the cap reaches the corners of its
/// box and a body standing near a corner stands on it.
const P: f32 = 8.0;

/// Which heap a box is part of, as a seed: the index into the spray's specs
/// or the debris flight's `column * 4 + level`, mixed so that neighbouring
/// heaps are unlike. `None` for every other box.
pub fn heap_seed(s: &Solid) -> Option<u32> {
    if let Some(i) = spray::which_heap(s) {
        return Some(mix(1, i as u32));
    }
    debris::heap(s).map(|i| mix(2, i as u32))
}

/// How far a spray stand's box goes below the ground under it, metres: its
/// foot is the sim's `-10 m`, its floor `+1 m` (the hill's plateau), and the part under the floor
/// is never seen, so the form leaves it out (see [`lift_mesh`]). Zero for any
/// other box.
pub fn buried(s: &Solid) -> f32 {
    if spray::which_heap(s).is_none() {
        return 0.0;
    }
    let floor = spray::HILL_FLOOR as f32 / 100.0;
    (floor - s.min.y.to_f32_for_render()).max(0.0)
}

fn mix(kind: u32, i: u32) -> u32 {
    let mut h = kind.wrapping_mul(0x9E37_79B1) ^ (i + 1).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h.wrapping_mul(0x2C1B_3C6D)
}

/// A point on the outline at bearing `a`, for the box's half-sizes `h`.
fn outline(a: f32, h: Vec2) -> Vec2 {
    let (c, s) = (a.cos(), a.sin());
    let f = |v: f32| v.signum() * v.abs().powf(2.0 / P);
    Vec2::new(h.x * f(c), h.y * f(s))
}

/// **Move a built mesh up by `dy`** (the buried part of a stand is left out, so
/// its visible middle is higher than the box's).
pub fn lift_mesh(mesh: &mut Mesh, dy: f32) {
    if let Some(VertexAttributeValues::Float32x3(vs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for v in vs.iter_mut() {
            v[1] += dy;
        }
    }
}

/// **A heap of broken rock**, in the box's own coordinates about its middle.
///
/// A closed body -- a rock column of the box's outline, its cap flat over the
/// whole top footprint (corners too), its wall lumpy inward between the cap and
/// the foot -- with loose stones along its wall and on its top. There is no
/// see-through anywhere: the body is one closed shell, and the top is its cap.
/// Near: more rows and sides, and more stones; far: a fifth of that.
pub fn rubble(kit: &mut Kit, size: Vec3, seed: u32, p: &Palette, near: bool) {
    let half = size * 0.5;
    let from = kit.len();
    let floor = -half.y;
    let top = half.y;
    let h = Vec2::new(half.x.max(0.02), half.z.max(0.02));
    let rmin = h.x.min(h.y);
    // The body: rows up its wall, the lowest on the floor and the highest on
    // the cap's rim; each ring a bearing's outline, pulled in by a hashed share.
    let (sides, rows) = if near {
        (16usize, ((size.y / 2.5).round() as usize).clamp(2, 10))
    } else {
        (8usize, ((size.y / 8.0).round() as usize).clamp(2, 4))
    };
    let tau = std::f32::consts::TAU;
    let ring_at = |j: usize| -> Vec<Vec3> {
        let t = j as f32 / (rows - 1) as f32;
        let y = floor + size.y * t;
        (0..sides)
            .map(|k| {
                let a = k as f32 / sides as f32 * tau;
                let rim = outline(a, h);
                let inward = if j == 0 || j + 1 == rows {
                    1.0
                } else {
                    0.9 + 0.1 * hash01(seed, (j * 32 + k) as u32, 401)
                };
                Vec3::new(rim.x * inward, y, rim.y * inward)
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = (0..rows).map(ring_at).collect();
    let wet = |y: f32| (1.0 - (y - floor) / (size.y * 0.25 + 0.05)).clamp(0.0, 1.0);
    // The wall, a quad strip between rings, each vertex coloured by its height.
    for j in 0..rows - 1 {
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let q = [rings[j][k], rings[j][k1], rings[j + 1][k1], rings[j + 1][k]];
            let n = q.map(|v| {
                let r = Vec2::new(v.x, v.z).normalize_or(Vec2::X);
                Vec3::new(r.x, 0.0, r.y)
            });
            // Each corner's own tone, shared by the faces that meet there:
            // the wall mottles, and no face stops dead against the next.
            let at = [(j, k), (j, k1), (j + 1, k1), (j + 1, k)];
            let c = [0, 1, 2, 3].map(|i| {
                let (jj, kk) = at[i];
                let shade = 0.2 + 0.6 * hash01(seed, (jj * 32 + kk) as u32, 402);
                look::fallen::rubble(p, shade, 0.0, wet(q[i].y), 0.0)
            });
            kit.smooth_poly(&q, &n, &c);
        }
    }
    // The cap: a fan from the middle to the top ring, flat at the box's top.
    let top_ring = &rings[rows - 1];
    let mid = Vec3::new(0.0, top, 0.0);
    let cap = look::fallen::rubble(p, 0.5, 1.0, 0.0, 0.2);
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        kit.smooth_poly(
            &[mid, top_ring[k], top_ring[k1]],
            &[Vec3::Y; 3],
            &[cap, cap, cap],
        );
    }
    // Loose stones along the wall and on the cap.
    let stones = if near {
        (6 + (size.y / 4.0) as usize).min(18)
    } else {
        (2 + (size.y / 12.0) as usize).min(4)
    };
    for i in 0..stones {
        let key = i as u32;
        let k = |q: u32| hash01(seed, key, 500 + q);
        let r = rmin * (0.18 + 0.12 * k(0));
        let (rx, ry, rz) = (r, r * (0.8 + 0.2 * k(1)), r * (0.9 + 0.1 * k(2)));
        let a = k(3) * tau;
        let reach = Vec2::new((half.x - rx).max(0.0), (half.z - rz).max(0.0));
        let rim = outline(a, h);
        let cx = (rim.x * (1.0 - 1.4 * r / rmin.max(1e-3)).max(0.0)).clamp(-reach.x, reach.x);
        let cz = (rim.y * (1.0 - 1.4 * r / rmin.max(1e-3)).max(0.0)).clamp(-reach.y, reach.y);
        let lo = floor + ry * 0.5;
        let hi = top - ry;
        // On the cap for the last of them, up the wall for the rest.
        let cy = if i + 1 == stones {
            hi
        } else {
            lo + (hi - lo) * k(4)
        };
        let cy = if hi > lo {
            cy.clamp(lo, hi)
        } else {
            (lo + hi) * 0.5
        };
        let c = Vec3::new(cx, cy, cz);
        let stone_seed = seed ^ ((key + 1) * 211);
        let paint = move |pos: Vec3, up: f32, kk: f32| {
            look::fallen::rubble(
                p,
                kk,
                up,
                (1.0 - (pos.y - floor) / (ry * 1.5 + 0.05)).clamp(0.0, 1.0),
                0.25 * (1.0 - up),
            )
        };
        lump(
            kit,
            c,
            Vec3::new(rx, ry, rz) / JIT,
            stone_seed,
            (2, 6),
            Vec3::ZERO,
            0.0,
            0.4,
            &paint,
        );
    }
    lift(kit, from, p);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::ArenaId;

    /// The sizes a heap is built at: a spray stand as tall as the tallest, a
    /// stand the width of the others, and a debris tread.
    const SIZES: [Vec3; 3] = [
        Vec3::new(3.6, 88.0, 3.6),
        Vec3::new(3.6, 10.0, 3.6),
        Vec3::new(6.3, 2.1, 6.2),
    ];

    /// Vertices of a heap, near and far, stay in the budget a closed body and
    /// its stones should take: far below the 200k a heap cost before.
    #[test]
    fn a_heap_stays_in_its_budget() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        for size in SIZES {
            for (near, cap) in [(true, 1200usize), (false, 300)] {
                let mut kit = Kit::new();
                rubble(&mut kit, size, 7, &p, near);
                assert!(
                    kit.len() <= cap,
                    "{size:?} near {near}: {} vertices",
                    kit.len()
                );
            }
        }
    }

    /// **The top is covered**: every point of a stand's top footprint, out to
    /// ninety per cent of its half-sizes, lies in a triangle of the mesh that is
    /// flat at the box's top -- so a body standing on the top stands on rock.
    #[test]
    fn a_heap_top_is_covered_to_the_corners() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        for size in SIZES {
            let mut kit = Kit::new();
            rubble(&mut kit, size, 7, &p, true);
            let mesh = kit.build();
            let ps: Vec<[f32; 3]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(bevy::render::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
                _ => panic!("no positions"),
            };
            let idx: Vec<usize> = match mesh.indices() {
                Some(bevy::render::mesh::Indices::U32(i)) => {
                    i.iter().map(|&k| k as usize).collect()
                }
                _ => panic!("no indices"),
            };
            let top = size.y * 0.5;
            let flat: Vec<[Vec2; 3]> = idx
                .chunks(3)
                .filter(|t| t.iter().all(|&k| (ps[k][1] - top).abs() < 1e-3))
                .map(|t| [t[0], t[1], t[2]].map(|k| Vec2::new(ps[k][0], ps[k][2])))
                .collect();
            assert!(!flat.is_empty(), "{size:?}: no flat top");
            for ix in -9..=9 {
                for iz in -9..=9 {
                    let q = Vec2::new(
                        ix as f32 / 10.0 * size.x * 0.5,
                        iz as f32 / 10.0 * size.z * 0.5,
                    );
                    let inside = flat.iter().any(|t| in_triangle(q, t));
                    assert!(inside, "{size:?}: top point {q:?} is not covered");
                }
            }
        }
    }

    fn in_triangle(q: Vec2, t: &[Vec2; 3]) -> bool {
        let sign = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
        let (d1, d2, d3) = (
            sign(t[0], t[1], q),
            sign(t[1], t[2], q),
            sign(t[2], t[0], q),
        );
        // A point on a shared edge is in both triangles, and rounding may say
        // otherwise for either: a hair's tolerance, in square metres.
        let eps = 1e-4;
        let neg = d1 < -eps || d2 < -eps || d3 < -eps;
        let pos = d1 > eps || d2 > eps || d3 > eps;
        !(neg && pos)
    }

    /// The buried part of a spray stand is left out: a stand's foot is the
    /// sim's ten metres down and its floor one up, so eleven metres are under the
    /// ground and never seen. A box that is no heap has none.
    #[test]
    fn a_buried_stand_is_not_built_under_the_floor() {
        let stand = spray::heaps()[0].stands[0].solid();
        assert!((buried(&stand) - 11.0).abs() < 0.01, "{}", buried(&stand));
        let other =
            sim::arena::Solid::cm([0, -1000, 0], [100, 3110, 100], sim::arena::Material::Rock);
        assert_eq!(buried(&other), 0.0);
    }
}
