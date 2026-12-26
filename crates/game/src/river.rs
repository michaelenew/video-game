//! **The bowl's river, drawn as water that flows** (`river.wgsl`,
//! `look::river`). Its course, its width and its fords are the tables'
//! (`sim::underfall::bowl`: `FALL_WATER`, `RIVER_*`, `BRINK`, `FORD_*`), and where the water
//! stands and how deep it is are what the land says (`Land::sample`), so a
//! course moved in `sim` moves here. One sheet on a grid of the map, each
//! point told how far across and along the river it is, so everything on it
//! travels downstream; stones in it with foam round them; and where it goes
//! into the hole, the top of the great fall (`sim::underfall::rent`).

#![allow(dead_code)] // `ShaderType`'s helpers, as in `greatfall.rs`.

use std::collections::HashMap;

use bevy::asset::weak_handle;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, RenderPipelineDescriptor, ShaderRef,
    ShaderType, SpecializedMeshPipelineError,
};
use look::river as tone;
use sim::atlas::Atlas;
use sim::underfall::bowl;
use sim::underfall::rent::GREAT;

use crate::bowl_holes::edge_off;
use crate::lightwell::Shimmer;
use crate::paint::Materials;
use crate::shapes::hash01;

const SHADER: Handle<Shader> = weak_handle!("7c1b9e42-30a5-4d6f-9b18-e25c7a0f4d93");
pub const MATERIAL: Handle<River> = weak_handle!("d4a0c6f1-8b27-4e39-a5d2-19f8b6c370ae");

#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct Numbers {
    pub deep: Vec4,
    pub shallow: Vec4,
    pub sky: Vec4,
    pub foam: Vec4,
    pub glint: Vec4,
    pub wet: Vec4,
    pub dark: Vec4,
    pub mouth: Vec4,
    pub fall_deep: Vec4,
    pub fall_body: Vec4,
    pub fall_white: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct River {
    #[uniform(0)]
    pub numbers: Numbers,
}

impl River {
    fn new() -> Self {
        let c = |rgb: [f32; 3]| {
            let l = look::tint::linear(rgb);
            Vec4::new(l[0], l[1], l[2], 1.0)
        };
        River {
            numbers: Numbers {
                deep: c(tone::DEEP),
                shallow: c(tone::SHALLOW),
                sky: c(tone::SKY),
                foam: c(tone::FOAM),
                glint: c(tone::GLINT),
                wet: c(tone::WET),
                dark: c(tone::DARK),
                mouth: c(tone::MOUTH),
                fall_deep: c(look::fall::DEEP),
                fall_body: c(look::fall::BODY),
                fall_white: c(look::fall::WHITE),
            },
        }
    }
}

impl Material for River {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Under everything else that is blended.
    fn depth_bias(&self) -> f32 {
        -400.0
    }

    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        // **No line round water, nor across it**: wherever it is drawn the
        // picture's alpha is left at nought, the line pass's mark
        // (`outline.wgsl`), so nothing behind or under it is inked through.
        if let Some(target) = descriptor
            .fragment
            .as_mut()
            .and_then(|f| f.targets.first_mut())
            .and_then(Option::as_mut)
            && let Some(blend) = target.blend.as_mut()
        {
            blend.alpha = BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::Zero,
                operation: BlendOperation::Add,
            };
        }
        Ok(())
    }
}

pub struct RiverPlugin;

impl Plugin for RiverPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("river.wgsl"), "game/src/river.wgsl"),
        );
        app.add_plugins(MaterialPlugin::<River> {
            prepass_enabled: false,
            shadows_enabled: false,
            ..default()
        });
        app.world_mut()
            .resource_mut::<Assets<River>>()
            .insert(MATERIAL.id(), River::new());
    }
}

/// Flat faces being laid out: positions, normals, colours.
pub(crate) type Faces = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>);
/// A point of the sheet: where, across and along, how deep, what kind.
type Point = (Vec3, Vec2, f32, [f32; 4]);
/// A piece of the sheet, and which grid points it has already.
type Chunk = (Sheet, HashMap<(i32, i32), u32>);

/// A point of the course: where, how wide either side, where its water stands.
#[derive(Clone, Copy)]
struct Station {
    at: Vec2,
    half: f32,
    surface: f32,
}

fn metres(x: i32, z: i32) -> Vec2 {
    Vec2::new(x as f32, z as f32) / 100.0
}

/// One table's reach of the river: its points `(x, z, bed, half)` in
/// centimetres, and the water over its bed.
pub(crate) type Reach = (&'static [(i32, i32, i32, i32)], i32);

/// **The one place the river's tables are read**: every reach from the head
/// of the fall in the notch down to the lip, in the order the water runs, and
/// the fords. A table renamed or added in `sim` is changed here and nowhere
/// else. Only the direction, the width and where to look come from them: what
/// is water and how deep is asked of the land.
pub(crate) fn tables() -> ([Reach; 7], [Reach; 2]) {
    let depth = bowl::DEPTH;
    let upper: Reach = (&bowl::FORD_UPPER, bowl::FORD_DEPTHS.0);
    let lower: Reach = (&bowl::FORD_LOWER, bowl::FORD_DEPTHS.1);
    (
        [
            (&FALL_DOWN, bowl::FALL_DEPTH),
            (&bowl::RIVER_GORGE, depth),
            upper,
            (&bowl::RIVER_MIDDLE, depth),
            lower,
            (&bowl::RIVER_LOWER, depth),
            (&bowl::BRINK, bowl::FORD_DEPTHS.1),
        ],
        [upper, lower],
    )
}

/// The fall in the notch from its head: the table runs up from its foot.
const FALL_DOWN: [(i32, i32, i32, i32); 4] = {
    let [a, b, c, d] = bowl::FALL_WATER;
    [d, c, b, a]
};

/// **The great spring**: the table of the water that runs down the rock
/// from its mouth to the river's head, `(x, z, bed, half)`, either end first;
/// which end is up is asked of the land (`spring`). `None` while the notch
/// is open; when the ridge closes it over, this is the fall's table and
/// [`tables`] begins the river at `RIVER_GORGE`.
pub(crate) fn spring_table() -> Option<&'static [(i32, i32, i32, i32)]> {
    None
}

/// **The course from the head to the lip**, the river's tables end to end in
/// the order it runs, smoothed, a station every two metres or so.
fn course() -> Vec<Station> {
    let (reaches, _) = tables();
    let mut knots: Vec<Station> = Vec::new();
    for (reach, deep) in reaches {
        for &(x, z, bed, half) in reach {
            let at = metres(x, z);
            // Where two tables meet, the river's own figure stands.
            if knots.iter().any(|k| k.at.distance(at) < 1.0) {
                continue;
            }
            knots.push(Station {
                at,
                half: half as f32 / 100.0,
                surface: (bed + deep) as f32 / 100.0 + crate::storey::FLOOR,
            });
        }
    }
    let knot = |i: isize| knots[i.clamp(0, knots.len() as isize - 1) as usize];
    let mut out = Vec::new();
    for i in 0..knots.len().saturating_sub(1) {
        let i = i as isize;
        let (p0, p1, p2, p3) = (knot(i - 1).at, knot(i).at, knot(i + 1).at, knot(i + 2).at);
        let (a, b) = (knot(i), knot(i + 1));
        let steps = (p1.distance(p2) / 2.0).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            let at = 0.5
                * (2.0 * p1
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3);
            out.push(Station {
                at,
                half: a.half + (b.half - a.half) * t,
                surface: a.surface + (b.surface - a.surface) * t,
            });
        }
    }
    out.extend(knots.last().copied());
    out
}

/// What the course says of a map point.
#[derive(Clone, Copy)]
struct Near {
    off: f32,
    across: f32,
    along: f32,
    half: f32,
    surface: f32,
    steep: f32,
}

/// How far along from `a` to `b` the point nearest `p` is, and how far off.
fn nearest(a: &Station, b: &Station, from: f32, p: Vec2) -> Near {
    let d = b.at - a.at;
    let long = d.length().max(1e-3);
    let t = ((p - a.at).dot(d) / (long * long)).clamp(0.0, 1.0);
    let off = p.distance(a.at + d * t);
    let side = d.perp_dot(p - a.at).signum();
    let fall = (a.surface - b.surface) / long;
    Near {
        off,
        across: off * side,
        along: from + long * t,
        half: a.half + (b.half - a.half) * t,
        surface: a.surface + (b.surface - a.surface) * t,
        steep: ((fall - 0.08) / 0.4).clamp(0.0, 1.0),
    }
}

/// Metres outside the nearer ford's line.
fn ford_off(p: Vec2) -> f32 {
    tables()
        .1
        .into_iter()
        .flat_map(|(w, _)| w.windows(2))
        .map(|w| {
            let (a, b) = (metres(w[0].0, w[0].1), metres(w[1].0, w[1].1));
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared().max(1e-3)).clamp(0.0, 1.0);
            p.distance(a + d * t)
        })
        .fold(f32::MAX, f32::min)
}

struct Land<'a> {
    atlas: &'a Atlas,
}

impl Land<'_> {
    fn fx(v: f32) -> sim::Fx {
        sim::Fx::from_raw((v * 65536.0) as i32)
    }

    /// The bowl's ground, in the world's metres.
    fn ground(&self, p: Vec2) -> f32 {
        crate::storey::upper_height(self.atlas, p.x, p.y)
    }

    fn water(&self, p: Vec2) -> Option<f32> {
        let upper = self.atlas.upper.as_ref()?;
        upper
            .land
            .sample(Self::fx(p.x), Self::fx(p.y))
            .water
            .map(|w| w.add(upper.at).to_f32_for_render())
    }
}

#[derive(Default)]
struct Sheet {
    at: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    own: Vec<[f32; 2]>,
    kind: Vec<[f32; 4]>,
    index: Vec<u32>,
}

impl Sheet {
    fn vertex(&mut self, at: Vec3, uv: Vec2, own: Vec2, kind: [f32; 4]) -> u32 {
        self.at.push(at.to_array());
        self.uv.push(uv.to_array());
        self.own.push(own.to_array());
        self.kind.push(kind);
        self.at.len() as u32 - 1
    }

    fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.index.extend_from_slice(&[a, b, c, b, d, c]);
    }

    fn mesh(self) -> Mesh {
        let n = self.at.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.own)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.kind)
        .with_inserted_indices(Indices::U32(self.index))
    }
}

/// Metres between the sheet's points, and rows of them to one mesh.
const CELL: f32 = 1.25;
const CHUNK: i32 = 48;
/// How far past the table's edge the sheet is looked for.
const REACH: f32 = 9.0;

/// How near the lip: 0 up river, 1 at the hole's edge.
fn lipward(p: Vec2) -> f32 {
    (1.0 - (edge_off(p.x, p.y) - 0.5) / 9.0).clamp(0.0, 1.0)
}

/// **The shallowest line of each ford**, across its middle: 1 on it, 0 a few
/// metres up or down the river.
fn riffle(along: f32, p: Vec2, course: &[Station]) -> f32 {
    let mut best: f32 = 0.0;
    for (w, _) in tables().1 {
        let (Some(a), Some(b)) = (w.first(), w.last()) else {
            continue;
        };
        let mid = (metres(a.0, a.1) + metres(b.0, b.1)) * 0.5;
        if p.distance(mid) > 40.0 {
            continue;
        }
        // How far along the course the ford's middle is.
        let mut from = 0.0;
        let mut at = (f32::MAX, 0.0);
        for s in course.windows(2) {
            let n = nearest(&s[0], &s[1], from, mid);
            if n.off < at.0 {
                at = (n.off, n.along);
            }
            from += s[0].at.distance(s[1].at);
        }
        best = best.max(1.0 - (along - at.1).abs() / 3.0);
    }
    best
}

/// **The river's sheet**, in pieces of the map so that what is behind the eye
/// is not drawn.
fn sheets(land: &Land, course: &[Station], lip: Option<&Lip>) -> Vec<Mesh> {
    // Every grid point near the course, with what the nearest reach says.
    let mut near: HashMap<(i32, i32), Near> = HashMap::new();
    let mut from = 0.0;
    for w in course.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let r = a.half.max(b.half) + REACH;
        let cell = |v: f32| (v / CELL).floor() as i32;
        for j in cell(a.at.y.min(b.at.y) - r)..=cell(a.at.y.max(b.at.y) + r) {
            for i in cell(a.at.x.min(b.at.x) - r)..=cell(a.at.x.max(b.at.x) + r) {
                let p = Vec2::new(i as f32, j as f32) * CELL;
                let got = nearest(a, b, from, p);
                if got.off < got.half + REACH && near.get(&(i, j)).is_none_or(|n| got.off < n.off) {
                    near.insert((i, j), got);
                }
            }
        }
        from += a.at.distance(b.at);
    }
    // Each point's place, depth and kind.
    let mut points: HashMap<(i32, i32), Point> = HashMap::new();
    for (&key, n) in &near {
        let mut p = Vec2::new(key.0 as f32, key.1 as f32) * CELL;
        // The sheet ends where the water goes over.
        if let Some(lip) = lip
            && (lip.west - 1.5..lip.east + 1.5).contains(&p.x)
            && (p.y - lip.from.y).abs() < 16.0
        {
            p.y = p.y.max(lip.z(p.x.clamp(lip.west, lip.east)));
        }
        // A point over the hole is drawn back to its edge.
        let mut steps = 0;
        while edge_off(p.x, p.y) < 0.0 && steps < 30 {
            p.y += 0.1;
            steps += 1;
        }
        if edge_off(p.x, p.y) < -0.05 {
            continue;
        }
        let ground = land.ground(p);
        let told = land.water(p);
        let surface = told.unwrap_or(n.surface);
        let mut depth = surface - ground;
        // Dry ground the land holds no water on, out past the river's edge.
        if told.is_none() && n.off > n.half + 1.5 && n.steep <= 0.0 {
            depth = depth.min(-0.02);
        }
        let y = if depth > 0.02 {
            surface
        } else if n.steep > 0.3 && n.off < n.half {
            // Down a dry face the water lies on the rock.
            depth = 0.15;
            ground + 0.25
        } else if depth > -0.62 {
            ground + 0.07
        } else {
            depth = -1.0;
            ground - 0.2
        };
        points.insert(
            key,
            (
                Vec3::new(p.x, y, p.y),
                Vec2::new(n.across, n.along),
                depth,
                [0.0, riffle(n.along, p, course), n.steep, lipward(p)],
            ),
        );
    }
    let mut chunks: HashMap<i32, Chunk> = HashMap::new();
    let mut cells: Vec<(i32, i32)> = points.keys().copied().collect();
    cells.sort_unstable_by_key(|&(i, j)| (j, i));
    for (i, j) in cells {
        let corners = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
        let Some(got) = corners
            .iter()
            .map(|k| points.get(k).copied())
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        // Only where there is water, or its wet edge.
        if got.iter().all(|g| g.2 < -0.55) {
            continue;
        }
        let (sheet, seen) = chunks.entry(j.div_euclid(CHUNK)).or_default();
        let ix = [0, 1, 2, 3].map(|k| {
            *seen.entry(corners[k]).or_insert_with(|| {
                let (at, uv, depth, kind) = got[k];
                sheet.vertex(at, uv, Vec2::new(depth, 0.0), kind)
            })
        });
        sheet.quad([ix[0], ix[2], ix[1], ix[3]]);
    }
    let mut keys: Vec<i32> = chunks.keys().copied().collect();
    keys.sort_unstable();
    keys.into_iter()
        .filter_map(|k| chunks.remove(&k).map(|c| c.0.mesh()))
        .collect()
}

/// **The stones in the river**, and the foam round each: thick at the fords,
/// here and there along the banks, a few standing at the lip. The stones are
/// one mesh in the bowl's grey; the foam is added to `foam`.
fn stones(land: &Land, course: &[Station], foam: &mut Sheet) -> Mesh {
    let mut faces = Faces::default();
    let mut from = 0.0;
    for (s, w) in course.windows(2).enumerate() {
        let (a, b) = (&w[0], &w[1]);
        let long = a.at.distance(b.at);
        let along = (b.at - a.at).normalize_or(Vec2::Y);
        let across = along.perp();
        for k in 0..16u32 {
            let h = |salt| hash01(s as u32, k * 16 + salt, 231);
            let mid = a.at.lerp(b.at, h(1));
            let ford = (1.0 - (ford_off(mid) - 7.0) / 6.0).clamp(0.0, 1.0);
            let lip = lipward(mid);
            let many = 0.02 + 0.5 * ford + 0.05 * lip;
            if h(2) > many {
                continue;
            }
            // In a pool they keep to the sides; over a ford they are anywhere.
            let side = h(3) * 2.0 - 1.0;
            let side = if ford + lip > 0.3 {
                side
            } else {
                side.signum() * (0.7 + 0.35 * side.abs())
            };
            let p = mid + across * side * a.half;
            if edge_off(p.x, p.y) < 0.9 {
                continue;
            }
            let Some(surface) = land.water(p) else {
                continue;
            };
            let bed = land.ground(p);
            if surface < bed {
                continue;
            }
            let r = 0.16 + 0.6 * h(4) * h(4);
            // **Under 0.4 m over the bed**: a body steps over every one, for
            // the simulation has no box here.
            let high = (0.08 + 0.3 * h(5)).min(0.6 * r + 0.1);
            stone(
                &mut faces,
                Vec3::new(p.x, bed - 0.04, p.y),
                r,
                (high + 0.04) / 1.08,
                s as u32 * 24 + k,
            );
            // Broken water behind those that stand out of it.
            if bed + high > surface + 0.01 {
                let uv = [(-2.0, -1.8), (2.0, -1.8), (-2.0, 5.0), (2.0, 5.0)];
                let ix = uv.map(|(u, v)| {
                    let q = p + (across * u + along * v) * r;
                    let y = surface + 0.02 + 0.002 * h(6);
                    foam.vertex(
                        Vec3::new(q.x, y, q.y),
                        Vec2::new(u, v),
                        Vec2::new(h(7), from + long * h(1)),
                        [1.0, 0.0, 0.0, 0.0],
                    )
                });
                foam.quad(ix);
            }
        }
        from += long;
    }
    let (at, normal, colour) = faces;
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

/// One faceted stone on `base`, `r` across and `high` to its crown, its foot
/// dark where the water has wetted it.
fn stone((at, normal, colour): &mut Faces, base: Vec3, r: f32, high: f32, seed: u32) {
    const SIDES: u32 = 7;
    let h = |i: u32, salt: u32| hash01(seed, i * 8 + salt, 233);
    let turn = h(9, 0) * std::f32::consts::TAU;
    let ring = |i: u32, level: u32| {
        let i = i % SIDES;
        let a =
            turn + (i as f32 + 0.35 * (h(i, level) - 0.5)) / SIDES as f32 * std::f32::consts::TAU;
        let wide = r * [1.0, 1.05, 0.62][level as usize] * (0.75 + 0.45 * h(i, level + 3));
        let up = high * [0.0, 0.62, 0.95][level as usize] * (0.85 + 0.3 * h(i, level + 5));
        base + Vec3::new(a.cos() * wide, up, a.sin() * wide)
    };
    let crown = base + Vec3::new(0.0, high * 1.08, 0.0);
    let mut face = |p: [Vec3; 3], light: f32| {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let rgb = look::tint::linear(look::bowl::stone(light, n.y, 0.0));
        for v in p {
            at.push(v.to_array());
            normal.push(n.to_array());
            colour.push([rgb[0], rgb[1], rgb[2], 1.0]);
        }
    };
    for i in 0..SIDES {
        let lit = 0.12 * h(i, 7);
        let (a, b) = (ring(i, 0), ring(i + 1, 0));
        let (c, d) = (ring(i, 1), ring(i + 1, 1));
        let (e, f) = (ring(i, 2), ring(i + 1, 2));
        face([a, c, b], 0.12 + lit);
        face([b, c, d], 0.16 + lit);
        face([c, e, d], 0.48 + lit);
        face([d, e, f], 0.52 + lit);
        face([e, crown, f], 0.62 + lit);
    }
}

/// **The line the water leaves the ground by**: the hole's torn north edge,
/// smoothed, and the wet width of it.
struct Lip {
    west: f32,
    east: f32,
    /// The river's end, to look from.
    from: Vec2,
    surface: f32,
}

impl Lip {
    /// Where the torn edge lies at `x`, coming from upstream.
    fn edge(from: Vec2, x: f32) -> f32 {
        let mut z = from.y + 6.0;
        while edge_off(x, z) > 0.0 && z > from.y - 14.0 {
            z -= 0.1;
        }
        z + 0.1
    }

    /// The smoothed line at `x`: never far short of the torn edge, and with
    /// none of its teeth.
    fn z(&self, x: f32) -> f32 {
        let most = |x: f32| {
            (-2..=2)
                .map(|k| Self::edge(self.from, x + k as f32))
                .fold(f32::MIN, f32::max)
        };
        (-2..=2).map(|k| most(x + k as f32)).sum::<f32>() / 5.0
    }

    fn of(land: &Land, course: &[Station]) -> Option<Lip> {
        let last = course.last()?;
        let (mut west, mut east) = (f32::MAX, f32::MIN);
        let mut x = last.at.x - 22.0;
        while x <= last.at.x + 22.0 {
            let p = Vec2::new(x, Self::edge(last.at, x) + 0.4);
            if land.water(p).is_some_and(|s| s - land.ground(p) > 0.0) {
                (west, east) = (west.min(x), east.max(x));
            }
            x += 0.5;
        }
        (west < east).then_some(Lip {
            west,
            east,
            from: last.at,
            surface: last.surface,
        })
    }
}

/// How the water goes over: metres out past the line and metres down. Level
/// first, then a quick curve, then down.
const OVER: [(f32, f32); 16] = [
    (0.0, 0.0),
    (0.5, 0.02),
    (0.95, 0.13),
    (1.35, 0.38),
    (1.7, 0.82),
    (2.0, 1.5),
    (2.25, 2.5),
    (2.45, 4.0),
    (2.65, 6.5),
    (2.8, 10.0),
    (2.95, 15.0),
    (3.05, 22.0),
    (3.15, 30.0),
    (3.2, 40.0),
    (3.25, 50.0),
    (3.3, 58.0),
];

/// **The top of the great fall**, seen from above: from the river's last wet
/// width at the lip, spreading as it falls to the width the pit sees it at
/// (`rent::GREAT`), down into the dark. Two sheets, the second a little ahead
/// once the water has left the edge.
fn fall(lip: &Lip, out: &mut Sheet) {
    let mouth = (lip.west + lip.east) * 0.5;
    let narrow = lip.east - lip.west;
    let wide = GREAT[0].wide as f32 / 100.0;
    const COLUMNS: usize = 28;
    for sheet in 0..2 {
        let base = out.at.len() as u32;
        for &(past, d) in &OVER {
            let spread = ((d - 1.0) / 14.0).clamp(0.0, 1.0);
            let spread = spread * spread * (3.0 - 2.0 * spread);
            let across = narrow + (wide - narrow).max(0.0) * spread;
            for k in 0..=COLUMNS {
                let v = k as f32 / COLUMNS as f32 * 2.0 - 1.0;
                let from = mouth + v * narrow * 0.5;
                let ahead = 0.6 * sheet as f32 * (d / 3.0).min(1.0);
                out.vertex(
                    Vec3::new(
                        mouth + v * across * 0.5,
                        lip.surface - d,
                        lip.z(from) - past - ahead,
                    ),
                    Vec2::new(v * across * 0.5 + 31.0 * sheet as f32, d),
                    Vec2::new(v, 0.0),
                    [2.0, sheet as f32, 0.0, 0.0],
                );
            }
        }
        let n = COLUMNS as u32 + 1;
        for r in 0..OVER.len() as u32 - 1 {
            for k in 0..COLUMNS as u32 {
                let a = base + r * n + k;
                out.quad([a, a + 1, a + n, a + n + 1]);
            }
        }
    }
}

/// Metres a point of a spring's strand stands over the rock.
const OFF_ROCK: f32 = 0.3;

/// **The great spring**: a dark opening in the rock with a wet edge at the
/// upper end of `table`, the water bursting out of it white, running down the
/// ledges in three strands, and boiling into the pool at the lower end. The
/// table says only where to look; every height is the land's.
fn spring(land: &Land, table: &[(i32, i32, i32, i32)], out: &mut Sheet) {
    let points: Vec<(Vec2, f32)> = table
        .iter()
        .map(|&(x, z, _, half)| (metres(x, z), half as f32 / 100.0))
        .collect();
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return;
    };
    let mut points = points;
    // From the top down.
    if land.ground(first.0) < land.ground(last.0) {
        points.reverse();
    }
    // A point every half metre or so.
    let mut path: Vec<(Vec2, f32)> = Vec::new();
    for w in points.windows(2) {
        let steps = (w[0].0.distance(w[1].0) / 0.6).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            path.push((w[0].0.lerp(w[1].0, t), w[0].1 + (w[1].1 - w[0].1) * t));
        }
    }
    path.extend(points.last().copied());
    if path.len() < 3 {
        return;
    }
    // **The mouth is in the rock face**: where, back from the table's end,
    // the land first stands up steeply. A bench before it is run over.
    let out_of = (path[path.len().min(8) - 1].0 - path[0].0).normalize_or(Vec2::NEG_Y);
    let rise = |s: f32| {
        let at = |s: f32| land.ground(path[0].0 - out_of * s);
        at(s + 1.0) - at(s)
    };
    let face = (0..40).map(|k| k as f32 * 0.5).find(|&s| rise(s) > 0.85);
    if let Some(face) = face.filter(|&s| s > 0.5) {
        let (top, half) = path[0];
        let steps = (face / 0.6).ceil() as usize;
        let more =
            (0..steps).map(|k| (top - out_of * face * (1.0 - k as f32 / steps as f32), half));
        path.splice(0..0, more.collect::<Vec<_>>());
    }
    let on_rock = |p: Vec2| {
        let ground = land.ground(p) + OFF_ROCK;
        land.water(p).map_or(ground, |w| ground.max(w + 0.05))
    };
    let head = path[0].0;
    let toward = (path[path.len().min(8) - 1].0 - head).normalize_or(Vec2::NEG_Y);
    let side = toward.perp();
    let half = path[0].1;
    // The strands: each its own way down, wandering, widening, and the first
    // metres thrown clear of the rock.
    for (k, &(lane, wide, sheet)) in [(-0.55, 0.9, 0.0), (0.05, 1.5, 1.0), (0.6, 0.65, 2.0)]
        .iter()
        .enumerate()
    {
        let base = out.at.len() as u32;
        let mut along = 0.0f32;
        let mut was: Option<Vec3> = None;
        for (i, &(p, h)) in path.iter().enumerate() {
            let next = path[(i + 1).min(path.len() - 1)].0;
            let prev = path[i.saturating_sub(1)].0;
            let across = (next - prev).normalize_or(toward).perp();
            let wander = (crate::land::patches(p.x + 31.0 * k as f32, p.y, 3.5, 251) - 0.5) * 1.8;
            let grow = (along / 14.0).min(1.0);
            let mid = p + across * (lane * h * (0.45 + 0.55 * grow) + wander * grow);
            // The burst: out level from the opening and down to the rock.
            let burst = (1.0 - along / 4.0).max(0.0);
            let lift = 1.3 * burst * (1.0 - burst) + 0.25 * burst;
            let w = wide * (0.85 + 0.45 * grow);
            let centre = Vec3::new(mid.x, on_rock(mid) + lift, mid.y);
            if let Some(q) = was {
                along += q.distance(centre);
            }
            was = Some(centre);
            for j in 0..3 {
                let v = j as f32 - 1.0;
                let q = mid + across * v * w;
                // The sides lie on the rock under them; the middle stands up.
                let y = on_rock(q) + lift - if j == 1 { 0.0 } else { 0.12 };
                out.vertex(
                    Vec3::new(q.x, y.max(centre.y - 1.2), q.y),
                    Vec2::new(v * w + 7.0 * sheet, along),
                    Vec2::new(v, 0.0),
                    [3.0, sheet, 0.0, 0.0],
                );
            }
        }
        for i in 0..path.len() as u32 - 1 {
            for j in 0..2 {
                let a = base + i * 3 + j;
                out.quad([a, a + 1, a + 3, a + 4]);
            }
        }
    }
    // **The opening**, laid on the rock behind the head so that the land
    // never stands in front of it: its ragged outline and wet rim are the
    // shader's.
    const ACROSS: usize = 10;
    const UP: usize = 10;
    let wide = (half * 0.6).clamp(2.4, 4.0);
    let base = out.at.len() as u32;
    let level = land.ground(head);
    for j in 0..=UP {
        let v = j as f32 / UP as f32 * 2.0 - 1.0;
        for i in 0..=ACROSS {
            let u = i as f32 / ACROSS as f32 * 2.0 - 1.0;
            // Back into the rock as far as it takes to climb to this height,
            // and just proud of it; with no rock there it stands at the head.
            let want = level + (v + 0.8) * 2.6;
            let line = head + side * u * wide * 1.5;
            let back = (0..70)
                .map(|k| k as f32 * 0.2)
                .find(|&s| land.ground(line - toward * s) >= want)
                .unwrap_or(1.0);
            let q = line - toward * (back - 0.45);
            out.vertex(
                Vec3::new(q.x, want, q.y),
                Vec2::new(u * 1.5, v * 1.6),
                Vec2::ZERO,
                [4.0, 0.0, 0.0, 0.0],
            );
        }
    }
    let n = ACROSS as u32 + 1;
    for j in 0..UP as u32 {
        for i in 0..ACROSS as u32 {
            let a = base + j * n + i;
            out.quad([a, a + 1, a + n, a + n + 1]);
        }
    }
    // **The gush**: the water bursting from the opening, thrown out and
    // over as it leaves the great fall's lip, white.
    const THROWN: usize = 8;
    let base = out.at.len() as u32;
    for &(past, d) in &OVER[..THROWN] {
        for j in 0..=6 {
            let v = j as f32 / 3.0 - 1.0;
            let q = head + side * v * wide * (0.45 + 0.14 * past) + toward * (past * 1.6 - 1.0);
            let y = (level + 0.9 - d).max(land.ground(q) + 0.25);
            out.vertex(
                Vec3::new(q.x, y, q.y),
                Vec2::new(v * wide * 0.6, d * 0.6),
                Vec2::new(v, 0.0),
                [3.0, 1.0, 1.0, 0.0],
            );
        }
    }
    for i in 0..THROWN as u32 - 1 {
        for j in 0..6 {
            let a = base + i * 7 + j;
            out.quad([a, a + 1, a + 7, a + 8]);
        }
    }
    // **The boil in the pool**: rings of broken water where the strands land.
    let (foot, h) = path[path.len() - 1];
    for k in 0..5u32 {
        let r = 0.9 + 0.8 * hash01(k, 1, 253);
        let p =
            foot + side * (k as f32 - 2.0) * h * 0.25 + toward * (hash01(k, 2, 253) - 0.4) * 2.0;
        let y = land.water(p).unwrap_or_else(|| land.ground(p)) + 0.04 + 0.004 * k as f32;
        let ix = [(-2.0, -1.8), (2.0, -1.8), (-2.0, 5.0), (2.0, 5.0)].map(|(u, v)| {
            let q = p + (side * u + toward * v) * r;
            out.vertex(
                Vec3::new(q.x, y, q.y),
                Vec2::new(u, v),
                Vec2::new(hash01(k, 3, 253), 0.0),
                [1.0, 0.0, 0.0, 0.0],
            )
        });
        out.quad(ix);
    }
}

/// **Draw the river**, `origin` the map's origin as the world sees it.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    atlas: &Atlas,
    origin: Vec3,
    scenery: impl Bundle + Clone,
) {
    let land = Land { atlas };
    let course = course();
    let mut over = Sheet::default();
    let lip = Lip::of(&land, &course);
    let rocks = stones(&land, &course, &mut over);
    if let Some(lip) = &lip {
        fall(lip, &mut over);
    }
    if let Some(table) = spring_table() {
        spring(&land, table, &mut over);
    }
    let mut pieces = sheets(&land, &course, lip.as_ref());
    pieces.push(over.mesh());
    let mut triangles = 0;
    for mesh in pieces {
        triangles += mesh.indices().map_or(0, |i| i.len() / 3);
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(MATERIAL),
            Transform::from_translation(-origin),
            NotShadowCaster,
            MeshTag(0),
            Shimmer,
            scenery.clone(),
            Name::new("the river"),
        ));
    }
    triangles += rocks.count_vertices() / 3;
    commands.spawn((
        Mesh3d(meshes.add(rocks)),
        MeshMaterial3d(materials.paint.add(crate::paint::Paint::white())),
        Transform::from_translation(-origin),
        scenery,
        Name::new("the river's stones"),
    ));
    if crate::platform::flag("--profile") {
        info_once(triangles);
    }
}

fn info_once(triangles: usize) {
    eprintln!("river: {triangles} triangles");
}
