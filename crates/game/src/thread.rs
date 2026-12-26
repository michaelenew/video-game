//! **The wounded hunter's thread, drawn** (`sim::underfall::trail`): a wet
//! patch for blood, a furrow for the dragged leg, lying on the land the
//! simulation's marks are on. Shapes are `view::thread`'s, colours
//! `look::thread`'s.
//!
//! [`MARKS`] entities and a mesh each, made once. Marks are read off the
//! snapshot every frame, so a rewind or a restart puts the trail right by
//! itself. A mesh is written in place only when its mark is new (which asks
//! the terrain) or has aged a step (which does not), at most
//! `view::thread::BUILDS_A_FRAME` a frame; a mark that has not changed costs
//! a comparison. Vertices are about the mark's own place and the entity is
//! moved by the map's origin, so a change of frame as the fighter crosses
//! into another place moves nothing on the land. The grass over each mark is
//! pressed down by the cover's own vertex stage (`paint::Press`).
//!
//! **What the engine does beneath**: a mesh written is cloned to the render
//! world and uploaded again, and a changed press re-prepares the cover's
//! material. Bevy allocates for both; this file does not.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::primitives::Aabb;
use bevy::render::render_asset::RenderAssetUsages;
use sim::arena::{ArenaId, Material};
use sim::underfall::trail::{Kind, MARKS, Mark};
use view::thread::{Age, BLADES, BLOTS, FLAT, Ground, Pool, RIM, Tone, VERTS};

use crate::paint::{PRESSED, Paint, Press, Sway};

struct Slot {
    entity: Entity,
    mesh: Handle<Mesh>,
}

#[derive(Resource)]
struct Slots {
    slots: Vec<Slot>,
    pool: Pool,
}

/// Marks laid for a picture (`SHOT_TRAIL`), drawn in place of the world's.
#[derive(Resource, Default)]
struct Staged(Vec<Mark>);

#[derive(Component)]
struct Piece;

pub struct ThreadPlugin;

impl Plugin for ThreadPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Staged(
            crate::platform::env("SHOT_TRAIL").map_or_else(Vec::new, |s| staged(&s)),
        ))
        .add_systems(Startup, spawn)
        .add_systems(Update, draw);
    }
}

/// `SHOT_TRAIL=x,z,deg[,b|d];...`: marks at those map points, heading `deg`
/// from `+x`, blood and drag in turn unless said; `n*x,z,deg` is `n` of them
/// walked on from there, four metres apart and wandering a little. A
/// screenshot hook only: the world is not written.
fn staged(spec: &str) -> Vec<Mark> {
    let mut out: Vec<Mark> = Vec::new();
    for entry in spec.split(';').filter(|e| !e.trim().is_empty()) {
        let (n, rest) = match entry.split_once('*') {
            Some((n, rest)) => (n.trim().parse().unwrap_or(1), rest),
            None => (1usize, entry),
        };
        let mut parts = rest.split(',').map(str::trim);
        let mut number = || parts.next().and_then(|v| v.parse::<f32>().ok());
        let (Some(mut x), Some(mut z), Some(deg)) = (number(), number(), number()) else {
            continue;
        };
        let said = parts.next();
        for k in 0..n {
            let heading = (deg + 14.0 * (k as f32 * 0.9).sin()).to_radians();
            let kind = match said {
                Some("b") => Kind::Blood,
                Some("d") => Kind::Drag,
                _ if out.len() % 2 == 0 => Kind::Blood,
                _ => Kind::Drag,
            };
            out.push(Mark {
                kind,
                x: (x * 100.0).round() as i32,
                z: (z * 100.0).round() as i32,
                yaw: (heading.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * 65536.0)
                    as u16,
                size: if kind == Kind::Blood { 60 } else { 120 },
            });
            x += 4.0 * heading.cos();
            z += 4.0 * heading.sin();
        }
    }
    out.truncate(MARKS);
    out
}

/// A mesh of [`BLOTS`] fans and [`BLADES`] blades, all at nothing.
fn blank() -> Mesh {
    let mut indices: Vec<u32> = Vec::with_capacity(BLOTS * RIM * 3 + BLADES * 6);
    for b in 0..BLOTS as u32 {
        let c = b * (RIM as u32 + 1);
        for k in 0..RIM as u32 {
            indices.extend_from_slice(&[c, c + 1 + (k + 1) % RIM as u32, c + 1 + k]);
        }
    }
    // Blades from both sides.
    for b in 0..BLADES as u32 {
        let c = FLAT as u32 + b * 3;
        indices.extend_from_slice(&[c, c + 1, c + 2, c, c + 2, c + 1]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; VERTS])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; VERTS])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32, 0.0, 0.0, 1.0]; VERTS])
    .with_inserted_indices(Indices::U32(indices))
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let paint = paints.add(Paint::white());
    let slots = (0..MARKS)
        .map(|_| {
            let mesh = meshes.add(blank());
            let entity = commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(paint.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                    // About the mark's place; the mesh is written in place.
                    Aabb::from_min_max(Vec3::splat(-2.0), Vec3::splat(2.0)),
                    Piece,
                ))
                .id();
            Slot { entity, mesh }
        })
        .collect();
    commands.insert_resource(Slots {
        slots,
        pool: Pool::default(),
    });
}

/// The colour of a tone at an age, linear.
fn colour(tone: Tone, age: Age) -> [f32; 4] {
    use look::thread as c;
    let blood = match age {
        Age::Fresh => c::BLOOD_FRESH,
        Age::Recent => c::BLOOD_RECENT,
        Age::Old | Age::Faint => c::BLOOD_OLD,
    };
    let rgb = match tone {
        Tone::Blood => blood,
        Tone::Soak => c::SOAK,
        Tone::Rim => c::RIM,
        Tone::Glint if age == Age::Fresh => c::GLINT,
        Tone::Glint => blood,
        Tone::Spoil => c::SPOIL,
        Tone::Trough => c::TROUGH,
        Tone::Straw => c::STRAW,
        Tone::Green => c::GREEN,
        Tone::Wisp => c::WISP,
    };
    // Going back into the ground.
    let gone = match age {
        Age::Fresh | Age::Recent => 0.0,
        Age::Old => 0.2,
        Age::Faint => 0.7,
    };
    let c = look::tint::linear(std::array::from_fn(|i| {
        rgb[i] + (c::MUD[i] - rgb[i]) * gone
    }));
    [c[0], c[1], c[2], 1.0]
}

/// The land under a mark.
fn ground(world: &sim::World, m: &Mark) -> Ground {
    let [x, z] = view::thread::place(m);
    Ground::under(world, m, |slope| {
        if world.arena != ArenaId::UNDERFALL || z < 20.0 {
            return false;
        }
        // What the cover grows on, as `cover::far_ground` has it.
        let atlas = sim::atlas::of(ArenaId::UNDERFALL);
        let steepest = sim::tuning::terrain_steepest().to_f32_for_render();
        let (made_of, ..) = crate::land::ground_at(atlas, x, z, slope, steepest);
        matches!(made_of, Material::Grass | Material::Ground | Material::Peat)
    })
}

/// Write one step into its mesh, and say where it is about and whether on
/// water.
fn apply(
    mesh: &mut Mesh,
    world: &sim::World,
    pool: &Pool,
    step: view::thread::Step,
) -> (f32, bool) {
    let Some(held) = pool.held(step.slot) else {
        return (0.0, false);
    };
    let (mut base, mut wet) = (held.base, held.wet);
    if step.shape {
        let g = ground(world, &step.mark);
        let [x, z] = view::thread::place(&step.mark);
        base = g.at(x, z).0;
        wet = g.water.is_some();
        // Positions and normals are written into the mesh's own buffers.
        let mut at = [[0.0f32; 3]; VERTS];
        let mut normal = [[0.0f32; 3]; VERTS];
        view::thread::write(&step.mark, &g, base, &mut at, &mut normal);
        for (attribute, from) in [
            (Mesh::ATTRIBUTE_POSITION, &at),
            (Mesh::ATTRIBUTE_NORMAL, &normal),
        ] {
            if let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute_mut(attribute) {
                v.copy_from_slice(from);
            }
        }
    }
    if let Some(VertexAttributeValues::Float32x4(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        view::thread::dye(&step.mark, wet, step.age, v, colour);
    }
    (base, wet)
}

#[allow(clippy::too_many_arguments)] // A Bevy system: one argument per resource it reads.
fn draw(
    sim: Res<crate::Sim>,
    staged: Res<Staged>,
    mut slots: ResMut<Slots>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut pieces: Query<(&mut Transform, &mut Visibility), With<Piece>>,
    // Whether any piece was left shown by the last frame.
    mut shown: Local<bool>,
    storey: Res<crate::storey::Storey>,
) {
    let mut marks: [Option<Mark>; MARKS] = [None; MARKS];
    let mut n = 0;
    let laid = staged.0.iter().copied();
    // The thread lies in the pit.
    let real =
        sim::underfall::trail::marks(&sim.cur).take(if staged.0.is_empty() && !storey.bowl() {
            MARKS
        } else {
            0
        });
    for (into, mark) in marks.iter_mut().zip(laid.chain(real)) {
        *into = Some(mark);
        n += 1;
    }
    let o = sim.cur.map_origin();
    let origin = [
        o.x.to_f32_for_render(),
        o.y.to_f32_for_render(),
        o.z.to_f32_for_render(),
    ];
    press(&mut paints, &marks, n, origin);
    if n == 0 && !*shown {
        return;
    }
    *shown = n > 0;
    let Slots { slots, pool } = &mut *slots;
    for step in pool.step(&marks, n).into_iter().flatten() {
        let Some(mesh) = meshes.get_mut(&slots[step.slot].mesh) else {
            continue;
        };
        let (base, wet) = apply(mesh, &sim.cur, pool, step);
        pool.done(step, base, wet);
    }
    for (s, slot) in slots.iter().enumerate() {
        let Ok((mut tf, mut seen)) = pieces.get_mut(slot.entity) else {
            continue;
        };
        match pool.held(s).filter(|h| h.age.is_some()) {
            Some(held) => {
                let at = view::thread::drawn(&held.mark, held.base, origin);
                let want = Transform::from_translation(Vec3::from(at));
                if *tf != want {
                    *tf = want;
                }
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// **Press the grass down** over the marks: told to the near cover's paint,
/// in the place's own metres, and only when it differs.
fn press(paints: &mut Assets<Paint>, marks: &[Option<Mark>; MARKS], n: usize, origin: [f32; 3]) {
    let mut want = Press::NONE;
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (i, mark) in marks.iter().take(n.min(PRESSED)).enumerate() {
        let Some(mark) = mark else { continue };
        let [x, z, r, hard] = view::thread::press(mark, view::thread::age(i, n));
        let (x, z) = (x - origin[0], z - origin[2]);
        want.at[i] = Vec4::new(x, z, r, hard);
        bounds = [
            bounds[0].min(x - r),
            bounds[1].min(z - r),
            bounds[2].max(x + r),
            bounds[3].max(z + r),
        ];
        want.count.x = i as u32 + 1;
    }
    if want.count.x > 0 {
        want.bounds = Vec4::from_array(bounds);
    }
    // More cover paints than this there are not.
    let mut stale: [Option<AssetId<Paint>>; 4] = [None; 4];
    let near = paints
        .iter()
        .filter(|(_, p)| p.sway == Sway::Near && p.press != want);
    for (into, (id, _)) in stale.iter_mut().zip(near) {
        *into = Some(id);
    }
    for id in stale.into_iter().flatten() {
        if let Some(p) = paints.get_mut(id) {
            p.press = want;
        }
    }
}
