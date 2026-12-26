//! **The five great trunks, drawn against stood on** (2026-12-24): builds
//! the meshes the game draws for them, without a window, and measures every
//! point of them against the solid. A measurement, not a check:
//!
//! `./scripts/cargo.sh test -p game trunk_gap -- --ignored --nocapture`

use bevy::prelude::*;
use bevy::render::mesh::VertexAttributeValues;
use sim::arena::{ArenaId, Material, Shape, Solid};

fn f(v: sim::Fx) -> f32 {
    v.to_f32_for_render()
}

/// One trunk: its solids (every round piece on its axis), the drawing of all
/// of them as points relative to the axis at world heights, as triangles.
struct Trunk {
    at: (f32, f32),
    pieces: Vec<Solid>,
    tris: Vec<[Vec3; 3]>,
}

impl Trunk {
    /// The solid's radius at a height, if it has any there.
    fn solid(&self, y: f32) -> Option<f32> {
        self.pieces
            .iter()
            .filter(|s| y >= f(s.min.y) && y <= f(s.max.y))
            .filter_map(|s| match s.shape {
                Shape::Round { bottom, top, .. } => {
                    let t = (y - f(s.min.y)) / (f(s.max.y) - f(s.min.y));
                    Some(f(bottom) + (f(top) - f(bottom)) * t)
                }
                _ => None,
            })
            .reduce(f32::max)
    }

    /// The drawing's radius at a height, all round: the mesh cut by the
    /// plane, each cut walked in short steps.
    fn cut(&self, y: f32) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        for t in &self.tris {
            let mut ends = Vec::new();
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if (a.y - y) * (b.y - y) < 0.0 {
                    ends.push(a.lerp(b, (y - a.y) / (b.y - a.y)));
                }
            }
            if ends.len() == 2 {
                for i in 0..=8 {
                    let p = ends[0].lerp(ends[1], i as f32 / 8.0);
                    out.push((p.x.hypot(p.z), p.z.atan2(p.x)));
                }
            }
        }
        out
    }
}

fn trunks() -> Vec<Trunk> {
    let atlas = sim::atlas::underfall();
    let place = atlas
        .places
        .iter()
        .find(|p| p.arena == ArenaId::UNDERFALL)
        .expect("the Underfall is on the map");
    let offset = Vec3::new(f(place.at.x), f(place.at.y), f(place.at.z));
    let look = crate::arenas::PlaceLook::of(place.get());
    // Every round piece on a great trunk's axis: its shaft and its head.
    let round: Vec<(usize, &Solid)> = atlas
        .solids
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            matches!(s.shape, Shape::Round { .. })
                && s.material == Material::Rock
                && sim::underfall::layout::STEMS.iter().any(|&(x, z, ..)| {
                    ((f(s.min.x) + f(s.max.x)) * 0.5 - offset.x - x as f32).abs() < 0.5
                        && ((f(s.min.z) + f(s.max.z)) * 0.5 - offset.z - z as f32).abs() < 0.5
                })
        })
        .collect();
    let mut out: Vec<Trunk> = Vec::new();
    for (i, s) in round {
        let mid = (
            (f(s.min.x) + f(s.max.x)) * 0.5,
            (f(s.min.z) + f(s.max.z)) * 0.5,
        );
        let at = (mid.0 - offset.x, mid.1 - offset.z);
        let k = out
            .iter()
            .position(|t| (t.at.0 - at.0).hypot(t.at.1 - at.1) < 1.0)
            .unwrap_or_else(|| {
                out.push(Trunk {
                    at,
                    pieces: Vec::new(),
                    tris: Vec::new(),
                });
                out.len() - 1
            });
        // The piece in the place's own coordinates.
        let mut own = *s;
        let off = sim::V3::new(place.at.x, place.at.y, place.at.z);
        own.min = own.min.sub(off);
        own.max = own.max.sub(off);
        out[k].pieces.push(own);
        // The head's pieces are hidden: the shaft's drawing covers them.
        if atlas.hidden[i] {
            continue;
        }
        let Some((mesh, relief, from)) = crate::arenas::solid_mesh(s, offset, false, &look, true)
        else {
            continue;
        };
        for m in [Some(mesh), relief].into_iter().flatten() {
            let Some(VertexAttributeValues::Float32x3(v)) = m.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                continue;
            };
            let ids: Vec<usize> = match m.indices() {
                Some(i) => i.iter().collect(),
                None => (0..v.len()).collect(),
            };
            for t in ids.chunks_exact(3) {
                let p = |i: usize| {
                    let q = Vec3::from(v[t[i]]) + from;
                    Vec3::new(q.x - at.0, q.y, q.z - at.1)
                };
                out[k].tris.push([p(0), p(1), p(2)]);
            }
        }
    }
    out.sort_by(|a, b| a.at.0.total_cmp(&b.at.0));
    out
}

#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn the_trunks_drawn_against_their_solids() {
    let deg = |a: f32| a.to_degrees().rem_euclid(360.0);
    for t in trunks() {
        let tall = t.pieces.iter().map(|s| f(s.max.y)).fold(0.0, f32::max);
        let drawn = t
            .tris
            .iter()
            .flatten()
            .map(|p| p.y)
            .fold(f32::MIN, f32::max);
        println!(
            "\ntrunk at ({:.0}, {:.0}): {} solid piece(s) to y {tall:.1}, {} triangles to y {drawn:.1}",
            t.at.0,
            t.at.1,
            t.pieces.len(),
            t.tris.len()
        );
        let atlas = sim::atlas::underfall();
        let foot = t.solid(0.5).unwrap_or(0.0) + 2.0;
        let ground: Vec<String> = (0..12)
            .map(|k| {
                let a = (k as f32 * 30.0).to_radians();
                let fx = |v: f32| sim::Fx::from_int(v.round() as i32);
                let g = atlas.relief_at(sim::atlas::lower_land(
                    fx(t.at.0 + foot * a.cos()),
                    fx(t.at.1 + foot * a.sin()),
                ));
                format!("{}:{:.1}", k * 30, f(g))
            })
            .collect();
        println!(
            "  ground 2 m out from the foot, bearing:y -- {}",
            ground.join(" ")
        );
        println!(
            "  y | solid r | drawn least/mean/most | out worst (bearing) | in worst (bearing) | share out >0.5 m"
        );
        let heights = [0.5]
            .into_iter()
            .chain((1..=13).map(|k| k as f32 * 10.0))
            .chain([134.5]);
        for y in heights {
            let (Some(r), cut) = (t.solid(y), t.cut(y)) else {
                continue;
            };
            if cut.is_empty() {
                continue;
            }
            let most = cut
                .iter()
                .copied()
                .fold((f32::MIN, 0.0), |m, c| if c.0 > m.0 { c } else { m });
            let least = cut
                .iter()
                .copied()
                .fold((f32::MAX, 0.0), |m, c| if c.0 < m.0 { c } else { m });
            let mean = cut.iter().map(|c| c.0).sum::<f32>() / cut.len() as f32;
            let share = cut.iter().filter(|c| c.0 - r > 0.5).count() * 100 / cut.len();
            println!(
                "  {y:5.1} | {r:5.1} | {:5.1} / {mean:5.1} / {:5.1} | {:+5.1} ({:3.0}) | {:+5.1} ({:3.0}) | {share}%",
                least.0,
                most.0,
                (most.0 - r).max(0.0),
                deg(most.1),
                (r - least.0).max(0.0),
                deg(least.1),
            );
        }
        // Every vertex, and the cuts a metre apart for how far up.
        let (mut out, mut inn) = ((0.0f32, 0.0, 0.0), (0.0f32, 0.0, 0.0));
        for p in t.tris.iter().flatten() {
            let Some(r) = t.solid(p.y) else { continue };
            if p.y < 0.0 {
                continue;
            }
            let g = p.x.hypot(p.z) - r;
            if g > out.0 {
                out = (g, p.y, deg(p.z.atan2(p.x)));
            }
            if -g > inn.0 {
                inn = (-g, p.y, deg(p.z.atan2(p.x)));
            }
        }
        println!(
            "  worst vertex, drawn outside solid {:.1} m at y {:.0}, bearing {:.0}; inside {:.1} m at y {:.0}, bearing {:.0}",
            out.0, out.1, out.2, inn.0, inn.1, inn.2
        );
        for limit in [0.1f32, 0.5] {
            for (name, sign) in [("outside", 1.0f32), ("inside", -1.0)] {
                let over: Vec<u32> = (0..135)
                    .filter(|&k| {
                        let y = k as f32 + 0.5;
                        t.solid(y)
                            .is_some_and(|r| t.cut(y).iter().any(|c| (c.0 - r) * sign > limit))
                    })
                    .collect();
                println!(
                    "  drawn {name} by over {limit} m: {} of 135 one-metre heights, from {:?} to {:?}",
                    over.len(),
                    over.first(),
                    over.last()
                );
            }
        }
    }
}
