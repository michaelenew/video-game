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
use crate::country::Country;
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
/// of the river below the source ([`spring_table`]) down to the lip, in the order the water runs, and
/// the fords. A table renamed or added in `sim` is changed here and nowhere
/// else. Only the direction, the width and where to look come from them: what
/// is water and how deep is asked of the land.
pub(crate) fn tables() -> ([Reach; 6], [Reach; 2]) {
    let depth = bowl::DEPTH;
    let upper: Reach = (&bowl::FORD_UPPER, bowl::FORD_DEPTHS.0);
    let lower: Reach = (&bowl::FORD_LOWER, bowl::FORD_DEPTHS.1);
    (
        [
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

/// **The source**: the table of the water that runs down the rock of the
/// notch from the mouth it comes out of to the river's head, `(x, z, bed,
/// half)`, either end first (which end is up is asked of the land). The
/// ridge stands whole behind it; [`spring`] draws it, and the river's own
/// sheet begins at its foot.
pub(crate) fn spring_table() -> Option<&'static [(i32, i32, i32, i32)]> {
    Some(&bowl::FALL_WATER)
}

/// **The course from the head to the lip**, the river's tables end to end in
/// the order it runs, smoothed, a station every two metres or so.
fn course() -> Vec<Station> {
    course_of(&tables().0, crate::storey::FLOOR)
}

/// One table of the river, and how deep its bed is.
type RiverTable<'a> = (&'a [(i32, i32, i32, i32)], i32);

/// A course through `reaches`, their beds' heights over `floor`.
fn course_of(reaches: &[RiverTable], floor: f32) -> Vec<Station> {
    let mut knots: Vec<Station> = Vec::new();
    for &(reach, deep) in reaches {
        for &(x, z, bed, half) in reach {
            let at = metres(x, z);
            // Where two tables meet, the river's own figure stands.
            if knots.iter().any(|k| k.at.distance(at) < 1.0) {
                continue;
            }
            knots.push(Station {
                at,
                half: half as f32 / 100.0,
                surface: (bed + deep) as f32 / 100.0 + floor,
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
    country: Country,
}

impl Land<'_> {
    /// The country's ground, in the world's metres.
    fn ground(&self, p: Vec2) -> f32 {
        self.country.height(self.atlas, p.x, p.y)
    }

    fn water(&self, p: Vec2) -> Option<f32> {
        let water = self.country.water(self.atlas, p.x, p.y);
        water.map(|w| w.to_f32_for_render())
    }

    /// Metres outside a hole's edge, where the water goes over.
    fn edge(&self, p: Vec2) -> f32 {
        self.country.edge_off(p.x, p.y)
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
    lip_near(edge_off(p.x, p.y))
}

fn lip_near(edge: f32) -> f32 {
    (1.0 - (edge - 0.5) / 9.0).clamp(0.0, 1.0)
}

/// [`riffle`] where there are fords: in the bowl.
fn ford(land: &Land, along: f32, p: Vec2, course: &[Station]) -> f32 {
    match land.country {
        Country::Bowl => riffle(along, p, course),
        Country::Camp => 0.0,
    }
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
        while land.edge(p) < 0.0 && steps < 30 {
            p.y += 0.1;
            steps += 1;
        }
        if land.edge(p) < -0.05 {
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
                [
                    0.0,
                    ford(land, n.along, p, course),
                    n.steep,
                    lip_near(land.edge(p)),
                ],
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
fn stones(land: &Land, course: &[Station], foam: &mut Sheet, faces: &mut Faces) {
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
                faces,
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
}

/// Flat faces as a mesh.
fn faceted((at, normal, colour): Faces) -> Mesh {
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
    /// Where the torn edge lay at each `x` asked of, by its bits: finding it is
    /// a walk of up to two hundred steps, and the land's grid asks the same
    /// `x` for every row it has.
    torn: std::cell::RefCell<std::collections::HashMap<u32, f32>>,
}

impl Lip {
    /// Where the torn edge lies at `x`, coming from upstream.
    fn walk(from: Vec2, x: f32) -> f32 {
        let mut z = from.y + 6.0;
        while edge_off(x, z) > 0.0 && z > from.y - 14.0 {
            z -= 0.1;
        }
        z + 0.1
    }

    /// [`Lip::walk`], remembered.
    fn edge(&self, x: f32) -> f32 {
        *self
            .torn
            .borrow_mut()
            .entry(x.to_bits())
            .or_insert_with(|| Self::walk(self.from, x))
    }

    /// The smoothed line at `x`: never far short of the torn edge, and with
    /// none of its teeth.
    fn z(&self, x: f32) -> f32 {
        let most = |x: f32| {
            (-2..=2)
                .map(|k| self.edge(x + k as f32))
                .fold(f32::MIN, f32::max)
        };
        (-2..=2).map(|k| most(x + k as f32)).sum::<f32>() / 5.0
    }

    fn of(land: &Land, course: &[Station]) -> Option<Lip> {
        let last = course.last()?;
        let (mut west, mut east) = (f32::MAX, f32::MIN);
        let mut x = last.at.x - 22.0;
        while x <= last.at.x + 22.0 {
            let p = Vec2::new(x, Self::walk(last.at, x) + 0.4);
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
            torn: Default::default(),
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

/// **How wet the source keeps a map point**, 1 at the water's edge to
/// nothing a dozen metres off, ragged.
pub(crate) fn soak(p: Vec2) -> f32 {
    let Some(table) = spring_table() else {
        return 0.0;
    };
    let off = table
        .windows(2)
        .map(|w| {
            let (a, b) = (metres(w[0].0, w[0].1), metres(w[1].0, w[1].1));
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared().max(1e-3)).clamp(0.0, 1.0);
            p.distance(a + d * t) - w[0].3 as f32 / 100.0
        })
        .fold(f32::MAX, f32::min);
    if off > 20.0 {
        return 0.0;
    }
    let ragged = 9.0 * (crate::land::patches(p.x, p.y, 6.0, 275) - 0.5);
    (1.0 - (off + ragged - 2.0) / 11.0).clamp(0.0, 1.0)
}

/// Metres down from one of the source's ledges to the next.
const LEDGE: f32 = 4.4;
/// How high the mouth's lip stands over the water coming out of it.
const MOUTH_HIGH: f32 = 5.6;

/// One faceted lump of dark wet rock, `radii` about `mid`, moss on what
/// faces up.
fn lump((at, normal, colour): &mut Faces, mid: Vec3, radii: Vec3, seed: u32, mossy: f32) {
    const SIDES: u32 = 7;
    const RINGS: [(f32, f32); 3] = [(-0.75, 0.66), (-0.05, 1.0), (0.66, 0.7)];
    let h = |i: u32, salt: u32| hash01(seed, i * 16 + salt, 257);
    let turn = h(90, 0) * std::f32::consts::TAU;
    let point = |ring: usize, i: u32| {
        let i = i % SIDES;
        let (up, wide) = RINGS[ring];
        let a = turn + (i as f32 + 0.6 * h(i, ring as u32)) / SIDES as f32 * std::f32::consts::TAU;
        let wide = wide * (0.65 + 0.6 * h(i, 4 + ring as u32));
        let up = up + 0.3 * (h(i, 8 + ring as u32) - 0.5);
        mid + Vec3::new(a.cos() * wide, up, a.sin() * wide) * radii
    };
    let mut face = |mut p: [Vec3; 3]| {
        let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        if n.dot((p[0] + p[1] + p[2]) / 3.0 - mid) < 0.0 {
            n = -n;
            p.swap(1, 2);
        }
        let own = hash01(seed, at.len() as u32, 259);
        let green = n.y > 0.45 && own < mossy;
        let rgb = look::tint::linear(look::river::wet_rock(n.y, own, green));
        for v in p {
            at.push(v.to_array());
            normal.push(n.to_array());
            colour.push([rgb[0], rgb[1], rgb[2], 1.0]);
        }
    };
    let (top, foot) = (mid + Vec3::Y * radii.y, mid - Vec3::Y * radii.y);
    for i in 0..SIDES {
        face([foot, point(0, i + 1), point(0, i)]);
        for r in 0..2 {
            face([point(r, i), point(r, i + 1), point(r + 1, i)]);
            face([point(r, i + 1), point(r + 1, i + 1), point(r + 1, i)]);
        }
        face([point(2, i), point(2, i + 1), top]);
    }
}

/// A fern: fronds arching out of one root.
fn fern((at, normal, colour): &mut Faces, root: Vec3, size: f32, seed: u32) {
    let h = |i: u32, salt: u32| hash01(seed, i * 8 + salt, 263);
    for i in 0..7u32 {
        let a = (i as f32 + h(i, 0)) / 7.0 * std::f32::consts::TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos()) * size * 0.16;
        let knee = root + out * size * 0.5 + Vec3::Y * size * (0.45 + 0.35 * h(i, 1));
        let tip = root + out * size + Vec3::Y * size * (0.1 + 0.3 * h(i, 2));
        let rgb = look::tint::linear(look::river::fern(h(i, 3)));
        // Both ways round, so it is seen from either side.
        for p in [
            [root, knee - side, knee + side],
            [knee - side, tip, knee + side],
        ] {
            for p in [p, [p[0], p[2], p[1]]] {
                for v in p {
                    at.push(v.to_array());
                    normal.push([0.0, 1.0, 0.0]);
                    colour.push([rgb[0], rgb[1], rgb[2], 1.0]);
                }
            }
        }
    }
}

/// **The source**: a dark mouth standing in the rock as wide as the water,
/// with a broken lip hanging over it; the water out of it, down the rock in
/// ledges of white, as wide as its table; foam and spray where it meets the
/// river; dark wet rock, moss and ferns beside it. The table says where to
/// look and how wide; the heights are the land's.
fn spring(land: &Land, table: &[(i32, i32, i32, i32)], out: &mut Sheet, rocks: &mut Faces) {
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
    // A point every third of a metre, so that a ledge's edge is crisp.
    let mut path: Vec<(Vec2, f32)> = Vec::new();
    for w in points.windows(2) {
        let steps = (w[0].0.distance(w[1].0) / 0.35).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            path.push((w[0].0.lerp(w[1].0, t), w[0].1 + (w[1].1 - w[0].1) * t));
        }
    }
    path.extend(points.last().copied());
    if path.len() < 8 {
        return;
    }
    let (head, half) = path[0];
    let (foot, foot_half) = path[path.len() - 1];
    let toward = (path[12.min(path.len() - 1)].0 - head).normalize_or(Vec2::NEG_Y);
    let side = toward.perp();
    let level = |p: Vec2| land.water(p).unwrap_or_else(|| land.ground(p) + 0.9);
    let (top, bottom) = (level(head), level(foot));
    let flat = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);

    // **The dark inside**, stood upright across the head.
    let wide = half + 0.7;
    {
        const ACROSS: usize = 8;
        const UP: usize = 6;
        let base = out.at.len() as u32;
        for j in 0..=UP {
            let v = j as f32 / UP as f32;
            for i in 0..=ACROSS {
                let u = i as f32 / ACROSS as f32 * 2.0 - 1.0;
                let p = head + side * u * wide - toward * (0.3 + 0.5 * u * u);
                out.vertex(
                    flat(p, top - 2.2 + v * (MOUTH_HIGH + 3.0)),
                    Vec2::new(u, v),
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
    }

    // **The water**: down the rock in ledges. Two sheets, the body and the
    // loose water thrown off each edge.
    const COLUMNS: usize = 16;
    let ledged = |i: usize, u: f32| {
        let (p, h) = path[i];
        let y = level(p);
        // The ledges' edges run crooked across.
        let crook = 0.55 * crate::land::patches(u * h + 40.0, 3.0, 4.7, 265)
            + 0.12 * crate::land::patches(u * h + 9.0, 7.0, 1.3, 267);
        // No two ledges as high as one another.
        let uneven = 0.2 * (0.7 * y).sin();
        let x = ((y - bottom) / LEDGE + uneven + crook).rem_euclid(1.0);
        let t = (x / 0.55).clamp(0.0, 1.0);
        let step = t * t * (3.0 - 2.0 * t);
        let fade = ((y - bottom) / 2.0).clamp(0.0, 1.0);
        y + 0.8 * LEDGE * (step - x) * fade
    };
    for sheet in 0..2 {
        let base = out.at.len() as u32;
        let mut along = 0.0f32;
        for (i, &(p, h)) in path.iter().enumerate() {
            let next = path[(i + 1).min(path.len() - 1)].0;
            let prev = path[i.saturating_sub(1)].0;
            let way = (next - prev).normalize_or(toward);
            let across = way.perp();
            // It begins inside the mouth.
            let back = toward * (1.0 - i as f32 / 4.0).max(0.0) * 0.5;
            along += p.distance(prev);
            for k in 0..=COLUMNS {
                let u = k as f32 / COLUMNS as f32 * 2.0 - 1.0;
                // Its sides run in and out, and it humps over what is under it.
                let ragged =
                    0.9 + 0.3 * crate::land::patches(along + 31.0 * u.signum(), 5.0, 2.3, 277);
                let hump = 0.8 * (crate::land::patches(u * h + 17.0, along, 2.1, 279) - 0.5);
                let q = p + across * u * h * ragged - back;
                let here = ledged(i, u);
                let ahead = ledged((i + 3).min(path.len() - 1), u);
                let drop =
                    ((here - ahead) / p.distance(next).max(0.2) / 3.0 - 0.45).clamp(0.0, 1.0);
                // Bellied: highest in the middle, meeting the rock at its sides.
                let y = here.max(land.ground(q) + 0.2) + (0.25 + hump) * (1.0 - u * u);
                let thrown = sheet as f32 * (0.12 + 0.55 * drop);
                out.vertex(
                    flat(q + way * thrown * 0.6, y + thrown),
                    Vec2::new(u * h + 23.0 * sheet as f32, along),
                    Vec2::new(u, drop),
                    [3.0, sheet as f32, 0.0, 0.0],
                );
            }
        }
        let n = COLUMNS as u32 + 1;
        for i in 0..path.len() as u32 - 1 {
            for k in 0..COLUMNS as u32 {
                let a = base + i * n + k;
                out.quad([a, a + 1, a + n, a + n + 1]);
            }
        }
    }

    // Teeth of rock the water breaks on, at some of its edges: all high up
    // the fall, where no body goes.
    let mut last = 0usize;
    for i in (8..path.len().saturating_sub(8)).step_by(3) {
        let h = |salt| hash01(i as u32, salt, 281);
        let u = 1.7 * h(1) - 0.85;
        let here = ledged(i, u);
        let edge = here - ledged(i + 3, u) > 1.0;
        if !edge || here - bottom < 4.0 || i < last + 6 || h(2) > 0.6 {
            continue;
        }
        last = i;
        let (p, half) = path[i + 2];
        let next = path[i + 3].0;
        let across = (next - p).normalize_or(toward).perp();
        let big = 0.45 + 0.75 * h(3);
        lump(
            rocks,
            flat(p + across * u * half, here - 0.55 * big),
            Vec3::new(big * 1.1, big * 0.9, big * 0.9),
            3000 + i as u32,
            0.25,
        );
    }

    // **The foot**: the river boiling white, and spray standing over it.
    let back = (path[path.len() - 8].0 - foot).normalize_or(-toward);
    let over = back.perp();
    {
        let base = out.at.len() as u32;
        let reach = foot_half + 3.5;
        for j in 0..=8 {
            let d = -2.5 + j as f32 * 1.8;
            for i in 0..=10 {
                let x = (i as f32 / 5.0 - 1.0) * reach;
                let q = foot + over * x - back * d;
                out.vertex(
                    flat(q, bottom + 0.07),
                    Vec2::new(x, d),
                    Vec2::new(foot_half, 0.0),
                    [5.0, 0.0, 0.0, 0.0],
                );
            }
        }
        for j in 0..8 {
            for i in 0..10 {
                let a = base + j * 11 + i;
                out.quad([a, a + 1, a + 11, a + 12]);
            }
        }
    }
    for (k, (d, high)) in [(-0.8f32, 3.6f32), (0.7, 2.6), (2.6, 1.7)]
        .into_iter()
        .enumerate()
    {
        let base = out.at.len() as u32;
        for j in 0..=3 {
            let v = j as f32 / 3.0;
            for i in 0..=10 {
                let u = i as f32 / 5.0 - 1.0;
                let q = foot + over * u * (foot_half + 1.2) - back * (d + v * 0.8 - 1.2 * u * u);
                out.vertex(
                    flat(q, bottom - 0.1 + v * high),
                    Vec2::new(u * (foot_half + 1.2) + 9.0 * k as f32, v),
                    Vec2::new(u, k as f32),
                    [6.0, 0.0, 0.0, 0.0],
                );
            }
        }
        for j in 0..3 {
            for i in 0..10 {
                let a = base + j * 11 + i;
                out.quad([a, a + 1, a + 11, a + 12]);
            }
        }
    }

    // **The broken lip** over the mouth, and its jambs, running back into
    // the hill.
    let at = |u: f32, forward: f32, y: f32| flat(head + side * u + toward * forward, y);
    let across = (2.0 * wide / 1.5).ceil() as u32;
    for k in 0..=across {
        let h = |salt| hash01(k, salt, 267);
        let u = -wide + 2.0 * wide * k as f32 / across as f32 + (h(1) - 0.5) * 0.7;
        // Arched: lower toward the jambs.
        let arch = MOUTH_HIGH - 1.3 * (u / wide).powi(4);
        let out_by = 0.3 + 1.7 * h(2);
        lump(
            rocks,
            at(u, out_by, top + arch + 0.5 * h(3)),
            Vec3::new(1.0 + 0.5 * h(4), 0.55 + 0.6 * h(5), 1.3 + 0.9 * h(6)),
            900 + k,
            0.55,
        );
        // Teeth hanging from it.
        if h(7) < 0.55 {
            lump(
                rocks,
                at(u + 0.4, out_by + 0.5 * h(8), top + arch - 0.5 - 0.5 * h(9)),
                Vec3::new(0.35, 0.6 + 0.7 * h(10), 0.4),
                940 + k,
                0.0,
            );
        }
        // Behind it, more of the same, climbing back into the hill until
        // the land has swallowed it.
        for row in 1..7u32 {
            let h = |salt| hash01(k * 7 + row, salt, 269);
            let u = u * (1.0 + 0.13 * row as f32) + 1.4 * (h(1) - 0.5);
            let back = 0.6 - 2.1 * row as f32;
            let p = head + side * u + toward * back;
            let y = (top + arch + 0.9 * row as f32 + h(2)).max(land.ground(p) - 0.5);
            let fade = 1.0 - 0.06 * row as f32;
            lump(
                rocks,
                flat(p, y),
                Vec3::new(1.6 + h(3), (1.2 + h(4)) * fade, 2.0 + h(5)),
                1000 + k * 8 + row,
                0.5,
            );
        }
    }
    // The jambs, and shoulders running out from them down into the rock.
    for (s, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
        for k in 0..7u32 {
            let y = top - 2.4 + 1.15 * k as f32;
            for row in 0..5u32 {
                let h = |salt| hash01(k * 8 + row + 60 * s as u32, salt, 271);
                // Lower the further out and back.
                if y > top + MOUTH_HIGH + 2.0 - 1.1 * row as f32 {
                    continue;
                }
                let u = sign * (wide + 0.9 + 1.5 * row as f32 + 0.8 * h(1));
                let p = head + side * u + toward * (0.7 - 2.0 * row as f32 + h(2));
                lump(
                    rocks,
                    flat(p, y + 0.6 * h(6)),
                    Vec3::new(1.2 + 0.9 * h(3), 0.9 + 0.6 * h(4), 1.5 + 1.2 * h(5)),
                    1100 + s as u32 * 40 + k * 5 + row,
                    0.35,
                );
            }
        }
    }

    // **Beside the fall**: wet rock breaking its edges, ferns and moss. Where
    // a body can walk, nothing stands taller than it steps over.
    for (i, &(p, h)) in path.iter().enumerate().step_by(5) {
        let next = path[(i + 1).min(path.len() - 1)].0;
        let across = (next - p).normalize_or(toward).perp();
        for (s, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
            let k = (i * 2 + s) as u32;
            let r = |salt| hash01(k, salt, 273);
            let q = p + across * sign * (h + 0.2 + 1.8 * r(1));
            let ground = land.ground(q);
            let steep = (land.ground(q + across * sign * 0.8) - ground).abs() > 0.7;
            if land.water(q).is_some_and(|w| w > ground) && r(2) < 0.5 {
                continue;
            }
            let big = if steep {
                0.6 + 1.2 * r(3)
            } else {
                0.3 + 0.2 * r(3)
            };
            let radii = Vec3::new(big * 1.2, big * 0.7, big);
            let sunk = if steep { 0.2 } else { 0.45 };
            lump(
                rocks,
                flat(q, ground + radii.y * sunk),
                radii,
                2000 + k,
                0.6,
            );
            for f in 0..3u32 {
                if r(4 + f) > 0.55 {
                    continue;
                }
                let q = p
                    + across * sign * (h + 0.6 + 6.0 * r(7 + f))
                    + toward * (r(10 + f) - 0.5) * 2.0;
                let ground = land.ground(q);
                if land.water(q).is_some_and(|w| w > ground - 0.1) {
                    continue;
                }
                fern(rocks, flat(q, ground), 0.45 + 0.55 * r(13 + f), k * 4 + f);
            }
        }
    }
    if crate::platform::flag("--profile") {
        let behind: Vec<String> = (0..8)
            .map(|k| format!("{:.1}", land.ground(head - toward * (k as f32 * 2.0)) - top))
            .collect();
        eprintln!("spring: behind the head, over the water: {behind:?}");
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
    let land = Land {
        atlas,
        country: Country::Bowl,
    };
    let course = course();
    let mut over = Sheet::default();
    let lip = Lip::of(&land, &course);
    let mut faces = Faces::default();
    stones(&land, &course, &mut over, &mut faces);
    if let Some(lip) = &lip {
        fall(lip, &mut over);
    }
    if let Some(table) = spring_table() {
        spring(&land, table, &mut over, &mut faces);
    }
    let rocks = faceted(faces);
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

/// **The camp's fall and stream** (`sim::harrow::land`), as the same water:
/// the sheet alone, with no lip, no source and no stones.
pub fn spawn_camp(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    atlas: &Atlas,
    origin: Vec3,
    scenery: impl Bundle + Clone,
) {
    use sim::harrow::land;
    let fall: Vec<_> = land::FALL.iter().rev().copied().collect();
    let course = course_of(
        &[
            (&fall, land::FALL_DEPTH),
            (&land::STREAM, land::STREAM_DEPTH),
        ],
        0.0,
    );
    let land = Land {
        atlas,
        country: Country::Camp,
    };
    for mesh in sheets(&land, &course, None) {
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(MATERIAL),
            Transform::from_translation(-origin),
            NotShadowCaster,
            MeshTag(0),
            Shimmer,
            scenery.clone(),
            Name::new("the camp's stream"),
        ));
    }
}

fn info_once(triangles: usize) {
    eprintln!("river: {triangles} triangles");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lip as it was, before it remembered where the torn edge lies.
    fn z_as_it_was(from: Vec2, x: f32) -> f32 {
        let most = |x: f32| {
            (-2..=2)
                .map(|k| Lip::walk(from, x + k as f32))
                .fold(f32::MIN, f32::max)
        };
        (-2..=2).map(|k| most(x + k as f32)).sum::<f32>() / 5.0
    }

    #[test]
    fn the_lip_remembers_the_torn_edge_without_changing_where_it_is() {
        let from = course().last().expect("a river").at;
        let lip = Lip {
            west: from.x - 22.0,
            east: from.x + 22.0,
            from,
            surface: 0.0,
            torn: Default::default(),
        };
        let xs: Vec<f32> = (0..160).map(|s| from.x - 20.0 + s as f32 * 0.25).collect();
        // A grid's worth of x, each asked a row of times.
        let once = std::time::Instant::now();
        let was: Vec<f32> = (0..8)
            .flat_map(|_| xs.iter().map(|x| z_as_it_was(from, *x)))
            .collect();
        let was_took = once.elapsed();
        let once = std::time::Instant::now();
        let now: Vec<f32> = (0..8).flat_map(|_| xs.iter().map(|x| lip.z(*x))).collect();
        println!(
            "{} asks: as it was {was_took:?}, now {:?}",
            now.len(),
            once.elapsed()
        );
        assert!(
            was.iter()
                .zip(&now)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
    }
}
