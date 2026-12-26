//! **The two holes of the bowl, seen from above**: a ragged edge torn in the
//! ground, broken brown earth round it, the walls of the drop going down into
//! the dark, and a faint blue light a long way below. Their outlines are the
//! tables' (`sim::underfall::bowl`). Only their look: what is seen through
//! them comes when the two storeys are joined.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::atlas::Atlas;
use sim::underfall::bowl;

use crate::land::patches;
use crate::paint::Materials;
use crate::shapes::hash01;
use look::bowl::{CUT, ROOT};

/// The outlines of the two holes, metres.
fn outlines() -> [Vec<Vec2>; 2] {
    [&bowl::FALL_HOLE[..], &bowl::NEW_HOLE[..]].map(|o| {
        o.iter()
            .map(|&(x, z)| Vec2::new(x as f32, z as f32) / 100.0)
            .collect()
    })
}

/// How far outside an outline a point is, negative inside, metres.
fn outside(line: &[Vec2], p: Vec2) -> f32 {
    let mut best = f32::MAX;
    let mut within = false;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let along = b - a;
        let t = ((p - a).dot(along) / along.length_squared().max(1e-3)).clamp(0.0, 1.0);
        best = best.min(p.distance(a + along * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * along.x {
            within = !within;
        }
    }
    if within { -best } else { best }
}

/// What tears the edge: metres either way, at a few and at under one.
fn torn(x: f32, z: f32) -> f32 {
    (patches(x, z, 5.0, 211) - 0.5) * 4.0 + (patches(x, z, 1.3, 213) - 0.5) * 1.4
}

/// **How far a map point is outside the nearer hole's torn edge**, metres,
/// negative over the drop. Anywhere far from both it is just a great number.
pub fn edge_off(x: f32, z: f32) -> f32 {
    static LINES: std::sync::OnceLock<[Vec<Vec2>; 2]> = std::sync::OnceLock::new();
    let near = (-100.0..60.0).contains(&x) && (-40.0..610.0).contains(&z);
    if !near || (110.0..470.0).contains(&z) {
        return 1000.0;
    }
    let p = Vec2::new(x, z);
    let d = LINES
        .get_or_init(outlines)
        .iter()
        .map(|l| outside(l, p))
        .fold(f32::MAX, f32::min);
    d + torn(x, z)
}

/// The rings of a hole's wall: how far down, and how far back from the edge
/// it may break, metres. Their colours are `look::bowl::CUT`.
const RINGS: [(f32, f32); 8] = [
    (0.0, 0.0),
    (0.45, 0.15),
    (1.3, 0.7),
    (2.3, 0.6),
    (6.0, 2.0),
    (18.0, 2.8),
    (32.0, 3.2),
    (55.0, 3.4),
];

/// The light a long way down.
use look::bowl::{DROP_GLINT as GLINT, DROP_GLOW as GLOW};

#[derive(Default)]
struct Tris {
    at: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
}

impl Tris {
    fn tri(&mut self, p: [Vec3; 3], rgb: [[f32; 3]; 3]) {
        for (v, c) in p.into_iter().zip(rgb) {
            self.at.push(v.to_array());
            let c = look::tint::linear(c);
            self.colour.push([c[0], c[1], c[2], 1.0]);
        }
    }

    fn mesh(self) -> Mesh {
        let n = self.at.len() as u32;
        let up = vec![[0.0, 1.0, 0.0]; n as usize];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
        .with_inserted_indices(Indices::U32((0..n).collect()))
    }
}

fn shaded(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

/// The drop of one hole, in map coordinates.
fn drop_mesh(atlas: &Atlas, line: &[Vec2], seed: u32) -> Mesh {
    let height = |p: Vec2| {
        let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
        atlas.relief_at(fx(p.x), fx(p.y)).to_f32_for_render()
    };
    let middle = line.iter().copied().sum::<Vec2>() / line.len() as f32;
    // The torn edge: walked round the outline, each step's point slid in or
    // out to where `edge_off` is nought.
    let mut rim: Vec<(Vec2, Vec2)> = Vec::new();
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let steps = (a.distance(b) / 1.2).ceil() as u32;
        for k in 0..steps {
            let q = a.lerp(b, k as f32 / steps as f32);
            let mut out = Vec2::new((b - a).y, -(b - a).x).normalize_or_zero();
            if outside(line, q + out) < 0.0 {
                out = -out;
            }
            let (mut lo, mut hi) = (-5.0f32, 5.0f32);
            for _ in 0..10 {
                let mid = (lo + hi) * 0.5;
                let p = q + out * mid;
                if edge_off(p.x, p.y) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let p = q + out * lo;
            rim.push((p, (p - middle).normalize_or(out)));
        }
    }
    let n = rim.len();
    let point = |i: usize, r: usize| {
        let (p, out) = rim[i % n];
        let (down, back) = RINGS[r];
        // Broken back in lumps, some of it left standing out.
        let lump = patches(p.x + down, p.y - down, 4.0, seed) - 0.45;
        let fine = hash01((i % n) as u32, r as u32, seed + 1) - 0.5;
        let at = p + out * back * (1.6 * lump + 0.7 * fine);
        let drop = down * (1.0 + 0.35 * fine);
        Vec3::new(at.x, height(p) - drop - 0.02, at.y)
    };
    let mut tris = Tris::default();
    for i in 0..n {
        for r in 0..RINGS.len() - 1 {
            let (a, b) = (point(i, r), point(i + 1, r));
            let (c, d) = (point(i, r + 1), point(i + 1, r + 1));
            // The walls the sun reaches are those on the far side from it.
            let (_, out) = rim[i];
            let lit = 1.0 + 0.25 * out.dot(Vec2::new(-0.57, -0.82)) * (1.0 - r as f32 / 7.0);
            for (k, half) in [[a, b, d], [a, d, c]].into_iter().enumerate() {
                let tone = lit * (0.8 + 0.4 * hash01(i as u32, (r * 2 + k) as u32, seed + 2));
                // The upper bands are layers, each its own colour to its
                // foot; lower down they run into one another.
                let top = shaded(CUT[if r < 4 { r + 1 } else { r }], tone);
                let low = shaded(CUT[r + 1], tone);
                let colours = if k == 0 {
                    [top, top, low]
                } else {
                    [top, low, low]
                };
                tris.tri(half, colours);
            }
        }
        // A lip of earth under the turf, so no gap shows at the edge.
        let (p, q) = (rim[i], rim[(i + 1) % n]);
        let out = |(at, o): (Vec2, Vec2)| {
            let w = at + o * 0.8;
            Vec3::new(w.x, height(w) - 0.12, w.y)
        };
        let soil = shaded(CUT[1], 0.85 + 0.3 * hash01(i as u32, 9, seed));
        let (a, b) = (point(i, 0), point(i + 1, 0));
        tris.tri([a, out(p), out(q)], [soil; 3]);
        tris.tri([a, out(q), b], [soil; 3]);
        // Clods and slabs hanging at the lip.
        if hash01(i as u32, 3, seed) < 0.3 {
            let h = |salt| hash01(i as u32, salt, seed + 3);
            let c = point(i, 1) - Vec3::new(p.1.x, 0.0, p.1.y) * (0.2 + 0.6 * h(1));
            let s = 0.25 + 0.7 * h(2);
            let along = Vec3::new(-p.1.y, 0.0, p.1.x) * s;
            let tip = c - Vec3::Y * s * (0.6 + h(3));
            let inward = Vec3::new(p.1.x, 0.0, p.1.y) * -s * 0.6;
            let top = shaded(CUT[1], 1.1);
            let low = shaded(CUT[2], 0.9);
            tris.tri([c - along, c + along, c + inward], [top; 3]);
            tris.tri([c - along, tip, c + inward], [low; 3]);
            tris.tri([c + inward, tip, c + along], [top, low, top]);
        }
        // Roots hanging from the turf's lip.
        for k in 0..3u32 {
            let h = |salt| hash01(i as u32, k * 8 + salt, seed + 13);
            if h(0) > 0.33 {
                continue;
            }
            let (a, b) = (point(i, 0), point(i + 1, 0));
            let away = rim[i].1;
            let inward = -Vec3::new(away.x, 0.0, away.y);
            let along = (b - a).normalize_or_zero();
            let mut at = a.lerp(b, h(1)) + inward * 0.08 - Vec3::Y * 0.1;
            let long = 0.5 + 2.2 * h(2) * h(2);
            let mut wide = 0.06 + 0.06 * h(3);
            let tone = shaded(ROOT, 0.6 + 0.6 * h(4));
            for part in 0..3 {
                let kink = along * (h(5 + part) - 0.5) * 0.45 * long;
                let next = at - Vec3::Y * long / 3.0 + inward * 0.1 + kink;
                let thin = wide * 0.55;
                tris.tri(
                    [at - along * wide, at + along * wide, next + along * thin],
                    [tone; 3],
                );
                tris.tri(
                    [at - along * wide, next + along * thin, next - along * thin],
                    [tone; 3],
                );
                (at, wide) = (next, thin);
            }
        }
        // The floor of the dark: black at the walls, the faint light in the
        // middle.
        let last = RINGS.len() - 1;
        let deep = CUT[last];
        let (a, b) = (point(i, last), point(i + 1, last));
        let y = height(middle) - RINGS[last].0;
        let inner = |v: Vec3| {
            let w = middle.lerp(v.xz(), 0.45);
            Vec3::new(w.x, y, w.y)
        };
        let half = [0, 1, 2].map(|k| (deep[k] + GLOW[k]) * 0.5);
        tris.tri([a, b, inner(b)], [deep, deep, half]);
        tris.tri([a, inner(b), inner(a)], [deep, half, half]);
        let heart = Vec3::new(middle.x, y, middle.y);
        tris.tri([inner(a), inner(b), heart], [half, half, GLOW]);
    }
    // Glints of crystal far down.
    for k in 0..60u32 {
        let h = |salt| hash01(k, salt, seed + 7);
        let (p, _) = rim[(h(1) * n as f32) as usize % n];
        let at = middle.lerp(p, 0.15 + 0.75 * h(2));
        let y = height(middle) - 30.0 - 23.0 * h(3);
        let c = Vec3::new(at.x, y, at.y);
        let s = 0.12 + 0.3 * h(4);
        let glint = shaded(GLINT, 0.4 + 0.6 * h(5));
        tris.tri(
            [c - Vec3::X * s, c + Vec3::X * s, c + Vec3::Z * s * 1.8],
            [glint; 3],
        );
    }
    tris.mesh()
}

/// **The clods on the torn ground**: lumps 0.1 to 0.8 m across, none on any
/// grid, thick at the lip and thinning away from it, the damp ones nearest.
/// In map coordinates, lit as the ground they lie on.
fn clods(atlas: &Atlas, line: &[Vec2], seed: u32) -> Mesh {
    let height = |p: Vec2| {
        let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
        atlas.relief_at(fx(p.x), fx(p.y)).to_f32_for_render()
    };
    let (mut at, mut normal, mut colour): (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>) = default();
    let mut number = 0u32;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let along = (b - a).normalize_or_zero();
        let mut away = Vec2::new(along.y, -along.x);
        if outside(line, a.midpoint(b) + away) < 0.0 {
            away = -away;
        }
        for _ in 0..(a.distance(b) * 6.0) as u32 {
            number += 1;
            let h = |salt| hash01(number, salt, seed);
            let q = a.lerp(b, h(1));
            // From the torn edge, not the table's: walk in or out to it.
            let (mut lo, mut hi) = (-5.0f32, 5.0f32);
            for _ in 0..9 {
                let mid = (lo + hi) * 0.5;
                let p = q + away * mid;
                if edge_off(p.x, p.y) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let back = 0.1 + 4.5 * h(2) * h(2);
            let p = q + away * (hi + back) + along * (h(3) - 0.5) * 0.8;
            let big = h(4) * h(4) * h(4);
            let r = 0.05 + 0.35 * big * (1.0 - back / 7.0);
            if edge_off(p.x, p.y) < r {
                continue;
            }
            let rgb = look::bowl::clod(back, h(5));
            let c = Vec3::new(p.x, height(p) - 0.2 * r, p.y);
            // A lump: a ragged foot, a shoulder turned from it, a crown off
            // the middle.
            const SIDES: usize = 6;
            let turn = h(6) * std::f32::consts::TAU;
            let ring = |k: usize, level: u32| {
                let k = k % SIDES;
                let h = |salt| hash01(number * 16 + k as u32, salt + level, seed + 1);
                let a = turn
                    + (k as f32 + 0.45 * level as f32 + 0.5 * h(11)) / SIDES as f32
                        * std::f32::consts::TAU;
                let wide = r * (0.6 + 0.8 * h(13)) * (1.0 - 0.3 * level as f32);
                let up = r * level as f32 * (0.45 + 0.6 * h(15));
                c + Vec3::new(a.cos() * wide, up, a.sin() * wide)
            };
            let crown = c + Vec3::new((h(7) - 0.5) * r, r * (0.8 + 0.7 * h(8)), (h(9) - 0.5) * r);
            let mut face = |p: [Vec3; 3]| {
                let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
                let mid = (p[0] + p[1] + p[2]) / 3.0;
                if n.dot(mid - c) < 0.0 {
                    n = -n;
                }
                // Wound to face out, so the far side is not drawn.
                let p = if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0 {
                    [p[0], p[2], p[1]]
                } else {
                    p
                };
                let lin = look::tint::linear(rgb);
                for v in p {
                    at.push(v.to_array());
                    normal.push(n.to_array());
                    colour.push([lin[0], lin[1], lin[2], 1.0]);
                }
            };
            for k in 0..SIDES {
                face([ring(k, 0), ring(k + 1, 0), ring(k, 1)]);
                face([ring(k + 1, 0), ring(k + 1, 1), ring(k, 1)]);
                face([ring(k, 1), ring(k + 1, 1), crown]);
            }
        }
    }
    let n = at.len() as u32;
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32((0..n).collect()))
}

/// **Draw both drops**, `origin` the map's origin as the world sees it.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    atlas: &Atlas,
    origin: Vec3,
    scenery: impl Bundle + Clone,
) {
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for (k, line) in outlines().iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(clods(atlas, line, 241 + k as u32 * 16))),
            MeshMaterial3d(materials.paint.add(crate::paint::Paint::white())),
            Transform::from_translation(-origin),
            scenery.clone(),
        ));
        commands.spawn((
            Mesh3d(meshes.add(drop_mesh(atlas, line, 221 + k as u32 * 16))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(-origin),
            bevy::pbr::NotShadowCaster,
            scenery.clone(),
        ));
    }
}
