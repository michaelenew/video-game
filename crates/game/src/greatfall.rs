//! **The Underfall's two falls, drawn as water that falls** (`greatfall.wgsl`,
//! `look::fall`). Each is two sheets of quads hung down its stations
//! (`sim::underfall::rent`): the body at the fall's face and the ropes a little
//! ahead of it. The mesh only says where each point is **along the lip** and
//! **how far down**; what water is there, and so the fall's whole outline, is
//! the shader's, from the simulation's frame. Blended, in no depth prepass, so
//! nothing is inked round it, and built once: a frame writes one tag.

// `ShaderType` writes a helper per field that nothing calls, and the lint
// lands on the field (as in `outline.rs`).
#![allow(dead_code)]

use bevy::asset::weak_handle;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderRef, ShaderType, SpecializedMeshPipelineError,
};
use look::fall::{BODY, BODY_SPEED, DAY, DEEP, GRAVITY, LIP_SPEED, ROPE_SPEED, WHITE};
use sim::underfall::rent::{GREAT, SMALL, Station};

use crate::lightwell::Shimmer;

const SHADER: Handle<Shader> = weak_handle!("2b8d5f10-94c6-4e1a-8a3c-61f0d7b9e254");
const MATERIAL: Handle<Falling> = weak_handle!("9e4a7c31-0d52-4b8f-a176-c3e8f2b50a19");

/// The shader's numbers, all from `look::fall`.
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct Numbers {
    /// `x`: the lip's speed, `y`: the body's terminal, `z`: the ropes', `w`: gravity.
    pub water: Vec4,
    pub deep: Vec4,
    pub body: Vec4,
    pub white: Vec4,
    pub day: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Falling {
    #[uniform(0)]
    pub numbers: Numbers,
}

impl Falling {
    fn new() -> Self {
        let c = |rgb: [f32; 3]| {
            let l = look::tint::linear(rgb);
            Vec4::new(l[0], l[1], l[2], 1.0)
        };
        Falling {
            numbers: Numbers {
                water: Vec4::new(LIP_SPEED, BODY_SPEED, ROPE_SPEED, GRAVITY),
                deep: c(DEEP),
                body: c(BODY),
                white: c(WHITE),
                day: c(DAY),
            },
        }
    }
}

impl Material for Falling {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Before the mist and the splashes, which stand in front of it.
    fn depth_bias(&self) -> f32 {
        -200.0
    }

    /// Seen from both sides: a player may stand behind the water.
    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub struct GreatFallPlugin;

impl Plugin for GreatFallPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("greatfall.wgsl"), "game/src/greatfall.wgsl"),
        );
        app.add_plugins(MaterialPlugin::<Falling> {
            prepass_enabled: false,
            shadows_enabled: false,
            ..default()
        });
        app.world_mut()
            .resource_mut::<Assets<Falling>>()
            .insert(MATERIAL.id(), Falling::new());
        app.add_systems(Update, dry_the_ink);
    }
}

/// Hang the fall of `stations` from `parent`, whose middle is at `centre` on the
/// map.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    parent: Entity,
    centre: Vec3,
    stations: &[Station],
) {
    commands.spawn((
        Mesh3d(meshes.add(sheets(stations, centre))),
        MeshMaterial3d(MATERIAL),
        Transform::default(),
        NotShadowCaster,
        MeshTag(0),
        Shimmer,
        Face {
            middle: centre,
            ..Face::of(stations)
        },
        ChildOf(parent),
        Name::new("falling water"),
    ));
}

/// Where a fall's face is, about its holder's middle: what the outline is told
/// not to draw through.
#[derive(Component)]
pub struct Face {
    west: f32,
    east: f32,
    front: f32,
    top: f32,
    middle: Vec3,
}

impl Face {
    /// A face given whole, in the world's metres, on an entity whose
    /// transform is at `middle` (the bowl's lip, `crate::river`).
    pub(crate) fn at(west: f32, east: f32, front: f32, top: f32, middle: Vec3) -> Face {
        Face {
            west,
            east,
            front,
            top,
            middle,
        }
    }

    fn of(stations: &[Station]) -> Face {
        let m = |v: i32| v as f32 / 100.0;
        let (top, foot) = (&stations[0], &stations[stations.len() - 1]);
        let half = m(foot.wide) * 0.5;
        Face {
            west: m(foot.x) - half,
            east: m(foot.x) + half,
            front: m(top.front),
            top: m(top.y),
            middle: Vec3::ZERO,
        }
    }
}

/// **Each frame**: the outline is told where the falls in view stand.
fn dry_the_ink(
    falls: Query<(&Face, &GlobalTransform, &InheritedVisibility)>,
    mut outlines: Query<&mut crate::outline::Outline>,
) {
    let (mut great, mut small) = (Vec4::ZERO, Vec4::ZERO);
    for (f, place, seen) in &falls {
        // The storey not drawn says nothing.
        if !seen.get() {
            continue;
        }
        let by = place.translation() - f.middle;
        let v = Vec4::new(f.west + by.x, f.east + by.x, f.front + by.z, f.top + by.y);
        if f.east - f.west > 20.0 {
            great = v;
        } else {
            small = v;
        }
    }
    for mut o in &mut outlines {
        if o.water != great || o.water_small != small {
            o.water = great;
            o.water_small = small;
        }
    }
}

/// The stations of the fall whose water box is `wide` metres across.
pub fn stations(wide: f32) -> &'static [Station] {
    if wide > 20.0 { &GREAT } else { &SMALL }
}

/// A row of a sheet: how far down the water has come to it, and where the
/// fall is there.
struct Row {
    d: f32,
    x: f32,
    y: f32,
    front: f32,
    wide: f32,
    thick: f32,
}

/// The radius of the bend over the lip, metres.
const LIP_BEND: f32 = 4.0;
/// A row every this many metres below the bend.
const ROW: f32 = 9.0;
/// Columns across the body and across the ropes: the great one's, and the small
/// one's.
const COLUMNS: [[usize; 2]; 2] = [[10, 7], [5, 4]];
/// The sheet is wider than its stations say, so that the torn edge has room.
const ROOM: f32 = 1.3;
/// How far ahead of the body the ropes fall.
const AHEAD: f32 = 1.6;

/// How high above the water the spray is thrown, and how far out.
const SPRAY: f32 = 36.0;
const SPRAY_OUT: f32 = 8.0;
/// Quads of the water round the foot, across and out; how far behind the face
/// they begin, and how high they lie.
const RINGS: [usize; 2] = [8, 5];
const BEHIND: f32 = 4.0;
const ON_WATER: f32 = 0.2;

/// Under the roof the water stands at the box's face, clear of the climb; up in
/// its hole the rock reaches as far out as the notch, so there it is thrown out
/// past it, or nobody sees it leave the lip.
const PROUD: f32 = 4.5;
const PROUD_FROM: f32 = 105.0;
const PROUD_BY: f32 = 137.0;

fn proud(y: f32) -> f32 {
    let t = ((y - PROUD_FROM) / (PROUD_BY - PROUD_FROM)).clamp(0.0, 1.0);
    PROUD * t * t * (3.0 - 2.0 * t)
}

/// The rows from the lip to the foot: the water leaves the rim level, a
/// [`LIP_BEND`] behind the face, and bends over to fall.
fn rows(stations: &[Station]) -> Vec<Row> {
    let m = |v: i32| v as f32 / 100.0;
    let top = &stations[0];
    let mut out = Vec::new();
    let bend = LIP_BEND.min(m(top.wide) * 0.25);
    for k in 0..4 {
        let a = k as f32 / 4.0 * std::f32::consts::FRAC_PI_2;
        out.push(Row {
            d: bend * a,
            x: m(top.x),
            y: m(top.y) - bend * (1.0 - a.cos()),
            front: m(top.front) + bend * (1.0 - a.sin()),
            wide: m(top.wide),
            thick: m(top.thick),
        });
    }
    let start = bend * std::f32::consts::FRAC_PI_2;
    let mut d = start;
    let mut y = m(top.y) - bend;
    for w in stations.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let (from, to) = (y.min(m(a.y)), m(b.y));
        let n = ((from - to) / ROW).ceil().max(1.0) as usize;
        for k in 0..n {
            let at = from - (from - to) * k as f32 / n as f32;
            let t = ((m(a.y) - at) / (m(a.y) - m(b.y))).clamp(0.0, 1.0);
            let mix = |p: i32, q: i32| m(p) + (m(q) - m(p)) * t;
            out.push(Row {
                d: d + (from - at),
                x: mix(a.x, b.x),
                y: at,
                front: mix(a.front, b.front),
                wide: mix(a.wide, b.wide),
                thick: mix(a.thick, b.thick),
            });
        }
        d += from - to;
        y = to;
    }
    let foot = stations[stations.len() - 1];
    out.push(Row {
        d,
        x: m(foot.x),
        y: m(foot.y),
        front: m(foot.front),
        wide: m(foot.wide),
        thick: m(foot.thick),
    });
    out
}

/// The rings and the two sheets of a fall, about `centre`. `uv`: metres along the lip from
/// its middle, metres fallen; `uv_b`: -1 to 1 across the sheet, and which sheet;
/// the colour's red: how far the whole fall is.
fn sheets(stations: &[Station], centre: Vec3) -> Mesh {
    let rows = rows(stations);
    let all = rows[rows.len() - 1].d;
    let lip = rows[0].wide * 0.5 * ROOM;
    let foot = rows[rows.len() - 1].y;
    let (mut p, mut uv, mut uv_b, mut c, mut i) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // The water it lands on first, then the body, then the ropes, so that
    // within the one mesh each is laid over the last.
    {
        let f = &rows[rows.len() - 1];
        let half = f.wide * 0.5;
        let reach = f.wide * 0.9 + 12.0;
        let base = p.len() as u32;
        for k in 0..=RINGS[1] {
            // From the fall's face out toward the pit, and a little behind.
            let out = -BEHIND + (reach + BEHIND) * k as f32 / RINGS[1] as f32;
            for j in 0..=RINGS[0] {
                let x = (j as f32 / RINGS[0] as f32 * 2.0 - 1.0) * (half + reach);
                let at = Vec3::new(f.x + x, f.y + ON_WATER, f.front - out);
                p.push((at - centre).to_array());
                uv.push([x, out]);
                uv_b.push([half, 2.0]);
                c.push([all, reach, 0.0, 1.0]);
            }
        }
        let n = RINGS[0] as u32 + 1;
        for k in 0..RINGS[1] as u32 {
            for j in 0..RINGS[0] as u32 {
                let a = base + k * n + j;
                i.extend_from_slice(&[a, a + 1, a + n + 1, a, a + n + 1, a + n]);
            }
        }
    }
    let narrow = usize::from(rows[0].wide < 20.0);
    for (sheet, &columns) in COLUMNS[narrow].iter().enumerate() {
        let base = p.len() as u32;
        for r in &rows {
            for k in 0..=columns {
                let v = k as f32 / columns as f32 * 2.0 - 1.0;
                // Bellied out in the middle: the sides hang back.
                // Near the water the ropes are thrown out as spray.
                let flare = (1.0 - (r.y - foot) / SPRAY).clamp(0.0, 1.0).powi(2) * sheet as f32;
                let at = Vec3::new(
                    r.x + v * r.wide * 0.5 * ROOM * (1.0 + 0.3 * flare),
                    r.y,
                    r.front + 0.5 * r.thick * v * v * (1.0 - flare)
                        - proud(r.y)
                        - AHEAD * sheet as f32
                        - SPRAY_OUT * flare,
                );
                p.push((at - centre).to_array());
                uv.push([v * lip, r.d]);
                uv_b.push([v, sheet as f32]);
                c.push([all, 0.0, 0.0, 1.0]);
            }
        }
        let n = columns as u32 + 1;
        for r in 0..rows.len() as u32 - 1 {
            for k in 0..columns as u32 {
                let a = base + r * n + k;
                i.extend_from_slice(&[a, a + 1, a + n + 1, a, a + n + 1, a + n]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, c)
    .with_inserted_indices(Indices::U32(i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::underfall::rent::FALLS;

    #[test]
    fn each_fall_is_a_whole_mesh_cheaper_than_what_it_replaced() {
        for (s, most) in [(&GREAT[..], 1440), (&SMALL[..], 816)] {
            let mesh = sheets(s, Vec3::ZERO);
            let verts = mesh.count_vertices();
            assert!(verts > 0);
            let Some(Indices::U32(i)) = mesh.indices() else {
                panic!("no indices")
            };
            assert!(!i.is_empty() && i.iter().all(|&k| (k as usize) < verts));
            assert!(i.len() / 3 <= most, "{} triangles", i.len() / 3);
        }
    }

    #[test]
    fn the_water_only_ever_goes_down_from_the_lip_to_the_lake() {
        for s in [&GREAT[..], &SMALL[..]] {
            let rows = rows(s);
            for w in rows.windows(2) {
                assert!(w[1].d > w[0].d && w[1].y < w[0].y);
            }
            assert_eq!(rows[rows.len() - 1].y, 0.0);
        }
        assert_eq!(FALLS[0].x[1] - FALLS[0].x[0], 36);
        assert_eq!(stations(36.0).len(), GREAT.len());
        assert_eq!(stations(8.0).len(), SMALL.len());
    }
}
