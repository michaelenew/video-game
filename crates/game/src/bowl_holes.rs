//! **The two holes of the bowl, seen from above**: a ragged edge torn in the
//! ground, broken brown earth round it, and the walls of the drop going down
//! out of the day. Their outlines are the pit's roof's
//! (`look::lightwell::holes`). What is seen through them is the pit itself
//! (`crate::stream`), and far under it a plane of the dark for where nothing
//! of the pit is drawn.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::atlas::Atlas;

use crate::land::patches;
use crate::paint::Materials;
use crate::river::Faces;
use crate::shapes::hash01;
use look::bowl::{CUT, ROOT};

/// The outlines of the two holes, metres: the openings in the pit's roof,
/// which are what a body falls through (the bowl's cover carries
/// the grass up to them).
fn outlines() -> [Vec<Vec2>; 2] {
    look::lightwell::holes().map(|h| h.outline.iter().map(|&[x, z]| Vec2::new(x, z)).collect())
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

/// What tears the edge: metres either way, at a few and at under one. Small,
/// since a body stands on the ground to the roof's own edge.
fn torn(x: f32, z: f32) -> f32 {
    (patches(x, z, 5.0, 211) - 0.5) * 1.2 + (patches(x, z, 1.3, 213) - 0.5) * 0.6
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

/// The rings of a hole's wall, from the turf down to the pit's ceiling: how
/// far down, and how far the face breaks at that height, metres -- back into
/// the rock above the roof's boxes, and out from them as ledges below.
const RINGS: [(f32, f32); 21] = [
    (0.0, 0.0),
    (0.45, 0.15),
    (1.3, 0.7),
    (2.3, 0.6),
    (4.0, 1.6),
    (6.0, 1.3),
    (8.5, 0.9),
    (10.5, 0.0),
    (13.0, 0.3),
    (16.0, 0.0),
    (16.8, 1.3),
    (20.0, 0.5),
    (24.0, 0.1),
    (24.8, 1.5),
    (29.0, 0.6),
    (34.0, 0.2),
    (34.8, 1.4),
    (40.0, 0.4),
    (46.0, 1.0),
    (52.0, 0.2),
    (57.0, 0.6),
];
/// The rings down to here stand on the torn edge; the roof's boxes begin just
/// under them.
const OVER_ROOF: usize = 7;

/// **How far into the drop the roof's rock reaches** past each point of the
/// edge, metres, eased along the edge: the wall under the roof's top stands
/// out this far, so that no box is seen.
fn jut(rim: &[(Vec2, Vec2)]) -> Vec<f32> {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let mut slabs = sim::underfall::roof::near();
    slabs.extend(sim::underfall::roof::infill());
    slabs.extend(sim::underfall::layout::lid());
    let boxes: Vec<[f32; 4]> = slabs
        .iter()
        .map(|s| [f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)])
        .collect();
    let raw: Vec<f32> = rim
        .iter()
        .map(|&(p, out)| {
            (0..=24)
                .rev()
                .map(|k| k as f32 * 0.25)
                .find(|t| {
                    let q = p - out * *t;
                    boxes
                        .iter()
                        .any(|b| q.x >= b[0] && q.x <= b[1] && q.y >= b[2] && q.y <= b[3])
                })
                .unwrap_or(0.0)
        })
        .collect();
    let n = raw.len();
    let near = |v: &[f32], i: usize, r: usize| -> Vec<f32> {
        (0..=2 * r).map(|k| v[(i + n + k - r) % n]).collect()
    };
    let most: Vec<f32> = (0..n)
        .map(|i| near(&raw, i, 4).into_iter().fold(0.0, f32::max))
        .collect();
    (0..n)
        .map(|i| near(&most, i, 3).iter().sum::<f32>() / 7.0 + 0.4)
        .collect()
}

/// The dark at the bottom of everything.
const ABYSS: [f32; 3] = [0.02, 0.045, 0.085];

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
/// `over` the roof's boxes, the wall under the roof's top stands out past
/// them; else it stands back behind the great fall's own wall.
fn drop_mesh(atlas: &Atlas, line: &[Vec2], seed: u32, over: bool) -> Mesh {
    let height = |p: Vec2| crate::storey::upper_height(atlas, p.x, p.y);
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
    let jut = jut(&rim);
    let point = |i: usize, r: usize| {
        let (p, out) = rim[i % n];
        let (down, back) = RINGS[r];
        // Broken back in lumps, some of it left standing out.
        let lump = patches(p.x + down, p.y - down, 4.0, seed) - 0.45;
        let fine = hash01((i % n) as u32, r as u32, seed + 1) - 0.5;
        let back = if r < OVER_ROOF {
            back * (1.6 * lump + 0.7 * fine)
        } else {
            // Broad buttresses and ledges, never back past the boxes.
            let broad = patches(p.x + down * 0.3, p.y - down * 0.3, 9.0, seed + 4);
            let rough = back + 1.8 * broad + 0.8 * (fine + 0.5);
            if over {
                -(jut[i % n] + rough)
            } else {
                2.6 + 0.5 * rough
            }
        };
        let at = p + out * back;
        // The ledges dip and rise along the wall.
        let dip = if r >= OVER_ROOF && r + 1 < RINGS.len() {
            (patches(p.x, p.y, 11.0, seed + 12) - 0.5) * 3.6
        } else {
            0.0
        };
        let drop = down * (1.0 + 0.04 * fine) + dip;
        Vec3::new(at.x, height(p) - drop - 0.02, at.y)
    };
    let mut tris = Tris::default();
    for i in 0..n {
        let (_, out) = rim[i];
        // How far the face here turns to the sun.
        let sunny = out.dot(Vec2::new(-0.57, -0.82)).max(0.0);
        // A crack now and then, running down.
        let cracked = hash01(i as u32, 5, seed) < 0.07;
        for r in 0..RINGS.len() - 1 {
            let (a, b) = (point(i, r), point(i + 1, r));
            let (c, d) = (point(i, r + 1), point(i + 1, r + 1));
            let (top_down, low_down) = (RINGS[r].0, RINGS[r + 1].0);
            for (k, half) in [[a, b, d], [a, d, c]].into_iter().enumerate() {
                let facet = hash01(i as u32, (r * 2 + k) as u32, seed + 2);
                let mid = (half[0] + half[1] + half[2]) / 3.0;
                let moss = (patches(mid.x + mid.y, mid.z - mid.y, 3.5, seed + 9) - 0.55) * 3.0;
                // A ledge's top takes what light comes down the drop, and
                // what hangs under one takes none.
                let face = (half[1] - half[0]).cross(half[2] - half[0]);
                let up =
                    face.normalize_or_zero().y * -face.dot(Vec3::new(out.x, 0.0, out.y)).signum();
                let tread = (1.0 + 1.1 * up).clamp(0.6, 1.9);
                let dark = if cracked && top_down > 3.0 && top_down < 34.0 {
                    0.5
                } else {
                    1.0
                };
                let at = |down: f32, ring: usize| {
                    let c = if ring < 4 {
                        // The layers of earth under the turf.
                        shaded(CUT[ring.max(1)], (0.8 + 0.4 * facet) * (1.0 + 0.6 * sunny))
                    } else {
                        look::bowl::wall(down, sunny, facet, moss)
                    };
                    shaded(c, dark * tread)
                };
                let top = at(top_down, if r < 4 { r + 1 } else { r });
                let low = at(low_down, r + 1);
                let colours = if k == 0 {
                    [top, top, low]
                } else {
                    [top, low, low]
                };
                tris.tri(half, colours);
            }
        }
        // Moss hanging from the ledges near the day.
        for r in [5usize, 7, 10] {
            let h = |salt| hash01(i as u32, r as u32 * 8 + salt, seed + 17);
            if h(0) > 0.3 {
                continue;
            }
            let (a, b) = (point(i, r), point(i + 1, r));
            let proud = -Vec3::new(out.x, 0.0, out.y) * 0.12;
            let hang = 0.5 + 2.0 * h(1) * h(1);
            let tip = a.lerp(b, h(2)) - Vec3::Y * hang + proud;
            let rgb = look::bowl::wall(RINGS[r].0, sunny, h(3), 1.0);
            tris.tri([a + proud, b + proud, tip], [rgb, rgb, shaded(rgb, 0.7)]);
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
            let long = 0.5 + 5.0 * h(2) * h(2) * h(2);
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
    }
    tris.mesh()
}

/// **The clods on the torn ground**: lumps 0.1 to 0.8 m across, none on any
/// grid, thick at the lip and thinning away from it, the damp ones nearest.
/// In map coordinates, lit as the ground they lie on.
fn clods(atlas: &Atlas, line: &[Vec2], seed: u32) -> Mesh {
    let height = |p: Vec2| crate::storey::upper_height(atlas, p.x, p.y);
    let (mut at, mut normal, mut colour) = Faces::default();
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
    // The dark itself takes none of the day's haze.
    let dark = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    // Under everything the pit is, the dark: a hole shows no sky where the
    // pit is not drawn out to what it can see.
    let mut floor = Tris::default();
    let (w, e, s, n) = (-1200.0, 1200.0, -900.0, 1500.0);
    let at = |x: f32, z: f32| Vec3::new(x, -12.0, z);
    floor.tri([at(w, s), at(e, s), at(e, n)], [ABYSS; 3]);
    floor.tri([at(w, s), at(e, n), at(w, n)], [ABYSS; 3]);
    commands.spawn((
        Mesh3d(meshes.add(floor.mesh())),
        MeshMaterial3d(dark),
        Transform::from_translation(-origin),
        bevy::pbr::NotShadowCaster,
        scenery.clone(),
    ));
    for (k, line) in outlines().iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(clods(atlas, line, 241 + k as u32 * 16))),
            MeshMaterial3d(materials.paint.add(crate::paint::Paint::white())),
            Transform::from_translation(-origin),
            scenery.clone(),
        ));
        commands.spawn((
            Mesh3d(meshes.add(drop_mesh(atlas, line, 221 + k as u32 * 16, k == 0))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(-origin),
            bevy::pbr::NotShadowCaster,
            scenery.clone(),
        ));
    }
}
