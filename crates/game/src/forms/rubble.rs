use bevy::prelude::*;
use bevy::render::mesh::VertexAttributeValues;
use look::Palette;
use sim::arena::{Shape, Solid};
use sim::underfall::{debris, spray};

use super::climb::{Broken, broken};
use super::growth::lift;
use super::growth::shapes::lump;
use super::ledge::{Hues, face_stone};
use super::{Kit, vnoise};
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

/// **A block of the way back up** (`sim::underfall::debris`): the Lip's own
/// cliff, come down. A broken block ([`broken`]) as the climbs on the lid
/// are, square or turned as its solid is, about the solid's middle: its
/// faces the cliff's strata (`ledge::face_stone`, lent the same light), a
/// little paler where the break is fresh, and on its tread turf that came
/// down with it, the pale rock showing through, dust in the hollows and a
/// few chips.
pub fn way_back(s: &Solid, p: &Palette) -> Mesh {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let mid = Vec3::new(
        (f(s.min.x) + f(s.max.x)) * 0.5,
        (f(s.min.y) + f(s.max.y)) * 0.5,
        (f(s.min.z) + f(s.max.z)) * 0.5,
    );
    let (hx, hz, cos, sin) = match s.shape {
        Shape::Turned {
            half,
            half_wide,
            cos,
            sin,
        } => (f(half), f(half_wide), f(cos), f(sin)),
        _ => (
            (f(s.max.x) - f(s.min.x)) * 0.5,
            (f(s.max.z) - f(s.min.z)) * 0.5,
            1.0,
            0.0,
        ),
    };
    let tall = f(s.max.y) - f(s.min.y);
    let seed = super::seed_of(mid, Vec3::new(0.0, tall, 0.0));
    let shape = Broken {
        hx,
        hz,
        top: tall * 0.5,
        foot: -tall * 0.5,
        ragged: 0.0,
        taper: 0.0,
        rough: 0.8,
    };
    // Its tone only: the colours are laid on by where each corner is.
    let mut block = broken(&shape, seed, |t| {
        let v = (0.82 + 0.25 * t).clamp(0.0, 1.0);
        [v, v, v]
    });
    super::turn(&mut block, cos, sin);
    let mut kit = Kit::new();
    kit.keep(&block, Transform::IDENTITY);

    // ---- The tread's ground: a sheet just over the top, inside its
    // chipped edge, so that turf and dust lie in patches.
    let top = tall * 0.5;
    let (nx, nz) = (
        ((hx * 2.0 / 0.45).ceil() as usize).max(2),
        ((hz * 2.0 / 0.45).ceil() as usize).max(2),
    );
    let at = |u: f32, v: f32| Vec3::new(u * cos - v * sin, top + 0.006, u * sin + v * cos);
    let (ix, iz) = ((hx - 0.28).max(0.05), (hz - 0.28).max(0.05));
    let ground = kit.len();
    for i in 0..nx {
        for k in 0..nz {
            let u = |i: usize| -ix + 2.0 * ix * i as f32 / nx as f32;
            let v = |k: usize| -iz + 2.0 * iz * k as f32 / nz as f32;
            let c = [1.0, 1.0, 1.0];
            kit.poly(
                &[
                    at(u(i), v(k)),
                    at(u(i + 1), v(k)),
                    at(u(i + 1), v(k + 1)),
                    at(u(i), v(k + 1)),
                ],
                Vec3::Y,
                c,
            );
        }
    }
    // Chips of the same stone, under the breadth of a boot's sole.
    let chips = kit.len();
    for i in 0..(hx * hz * 0.9) as u32 + 3 {
        let k = |q: u32| hash01(seed, i, 600 + q);
        let c = at((k(0) * 2.0 - 1.0) * ix, (k(1) * 2.0 - 1.0) * iz);
        let w = 0.1 + 0.22 * k(2) * k(2);
        kit.nugget(
            c + Vec3::Y * 0.01,
            Vec3::new(w, 0.07, w * (0.6 + 0.5 * k(3))),
            seed ^ (i * 131),
            [0.9, 0.9, 0.9],
        );
    }
    let loose = kit.len();

    // ---- The colours, the cliff's.
    let hues = Hues::of(p);
    let rock = p.lip_rock();
    let turf = p.lip_turf();
    let dust = look::tint::mix(p.lip_soil(), rock, 0.45);
    let lip = sim::underfall::layout::LIP_Y as f32;
    let own = hash01(seed, 1, 601);
    let (face_lift, top_lift) = (p.bounce(0.0), p.bounce(1.0));
    let lin = |c: [f32; 3]| look::tint::linear(c.map(|v| v.clamp(0.0, 1.0)));
    for i in 0..kit.len() {
        let local = Vec3::from(kit.p[i]);
        let n = Vec3::from(kit.n[i]);
        let w = local + mid;
        let tone = if i >= ground && i < chips {
            1.0
        } else {
            kit.c[i][0]
        };
        let lying = n.y > 0.55;
        let col = if lying {
            let slow = vnoise(seed, w.x / 1.7, w.z / 1.7, 602);
            let grain = vnoise(seed, w.x / 0.45, w.z / 0.45, 603);
            let bare = look::tint::mix(rock, dust, (grain * 1.8 - 0.4).clamp(0.0, 1.0));
            let grown = ((slow + 0.3 * (grain - 0.5) - 0.46) * 6.0).clamp(0.0, 1.0);
            // A chip is the rock it broke from.
            let grown = if i >= chips && i < loose { 0.0 } else { grown };
            let c = look::tint::mix(bare, turf, grown);
            c.map(|v| v * (0.78 + 0.34 * grain))
        } else {
            let along = w.x * n.z - w.z * n.x;
            let d = 3.0 + 14.0 * own + (mid.y + top - w.y);
            // Where it lay before it fell is not how it lies now: each
            // block's beds its own.
            let c = face_stone(
                p,
                &hues,
                seed,
                w.y + d,
                along + 40.0 * own,
                d,
                Vec2::new(n.x, n.z).normalize_or(Vec2::Y),
            );
            // A fresh break here and there, and the whole a touch paler
            // than the face it left, so it reads as lying before it.
            let fresh = ((vnoise(seed, along / 1.3, w.y / 0.8, 604) - 0.55) * 4.0).clamp(0.0, 0.7);
            // Half toward the cliff's own middle tone: the beds sampled at a
            // block's few corners speckle otherwise.
            let tone = look::tint::mix(c, rock.map(|v| v * 0.62), 0.45);
            look::tint::mix(tone, rock, 0.08 + 0.3 * fresh)
        };
        // The lower a block lies under the Lip, the more of the cliff's
        // damp it has.
        let low = ((lip - w.y) / 45.0).clamp(0.0, 1.0);
        let col = col.map(|v| v * (1.0 - 0.12 * low));
        let lent = if lying { top_lift } else { face_lift };
        let c = lin(col);
        kit.c[i] = [
            c[0] * tone * lent.tint[0],
            c[1] * tone * lent.tint[1],
            c[2] * tone * lent.tint[2],
            lent.gain,
        ];
    }
    kit.build()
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
            let c = q.map(|v| {
                let shade = hash01(seed, (j * 32 + k) as u32, 402);
                look::fallen::rubble(p, shade, 0.0, wet(v.y), 0.0)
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

    /// **The way back is drawn where it is stood on**, square or turned:
    /// each tread flat at its solid's top up to a chip's breadth of the
    /// edge, and its faces no further in than a hand or two nor out.
    #[test]
    fn the_way_back_is_drawn_where_it_is_solid() {
        use super::super::climb::tests::{first, triangles};
        let p = look::palette::of(ArenaId::UNDERFALL);
        let mut all = debris::solids();
        assert!(all.len() > 40);
        // And turned, as the place may lay them.
        all.push(Solid::turned(
            sim::arena::cm(-2100),
            sim::arena::cm(3000),
            sim::arena::cm(900),
            sim::arena::cm(1125),
            sim::arena::cm(340),
            sim::arena::cm(130),
            sim::Fx::ratio(37, 1000),
            sim::arena::Material::Rock,
        ));
        let (mut worst_top, mut worst_side) = (0.0f32, 0.0f32);
        for s in &all {
            let tris = triangles(&way_back(s, &p));
            let f = |v: sim::Fx| v.to_f32_for_render();
            let (hx, hz, cos, sin) = match s.shape {
                Shape::Turned {
                    half,
                    half_wide,
                    cos,
                    sin,
                } => (f(half), f(half_wide), f(cos), f(sin)),
                _ => (
                    (f(s.max.x) - f(s.min.x)) * 0.5,
                    (f(s.max.z) - f(s.min.z)) * 0.5,
                    1.0,
                    0.0,
                ),
            };
            let top = (f(s.max.y) - f(s.min.y)) * 0.5;
            let way = |x: f32, z: f32| Vec3::new(x * cos - z * sin, 0.0, x * sin + z * cos);
            for i in 0..=8 {
                for j in 0..=8 {
                    let (u, v) = (i as f32 / 4.0 - 1.0, j as f32 / 4.0 - 1.0);
                    let o = way(u * (hx - 0.45), v * (hz - 0.45)) + Vec3::Y * (top + 0.3);
                    let at = first(&tris, o, -Vec3::Y).expect("a top");
                    worst_top = worst_top.max((at - 0.3).abs());
                }
            }
            for i in 0..=8 {
                let u = (i as f32 / 4.0 - 1.0) * 0.7;
                for (from, dir) in [
                    (way(u * hx, hz + 1.0), way(0.0, -1.0)),
                    (way(u * hx, -hz - 1.0), way(0.0, 1.0)),
                    (way(hx + 1.0, u * hz), way(-1.0, 0.0)),
                    (way(-hx - 1.0, u * hz), way(1.0, 0.0)),
                ] {
                    for down in [0.15f32, 0.45, 0.7] {
                        let y = top - down.min(top * 0.8);
                        let at = first(&tris, from + Vec3::Y * y, dir).expect("a face");
                        worst_side = worst_side.max((at - 1.0).abs());
                    }
                }
            }
        }
        println!("top {worst_top:.3} m, side {worst_side:.3} m");
        assert!(worst_top < 0.13, "a tread is {worst_top} m off");
        assert!(worst_side < 0.3, "a face is {worst_side} m off");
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
