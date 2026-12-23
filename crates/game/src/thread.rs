//! **The wounded hunter's thread, drawn** (`sim::underfall::trail`): a wet
//! patch for blood, a furrow for the dragged leg, lying on the land the
//! simulation's marks are on. Shapes are `view::thread`'s, colours
//! `look::thread`'s.
//!
//! [`MARKS`] entities and a mesh each, made once. Marks are read off the
//! snapshot every frame, so a rewind or a restart puts the trail right by
//! itself. A mesh is written again only when its mark is new (which asks the
//! terrain) or has aged a step (which does not); a mark that has not changed
//! costs a comparison. Vertices are about the mark's own place and the entity
//! is moved by the map's origin, so a change of frame as the fighter crosses
//! into another place moves nothing on the land.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::primitives::Aabb;
use bevy::render::render_asset::RenderAssetUsages;
use sim::Fx;
use sim::arena::Material;
use sim::underfall::trail::{Kind, MARKS, Mark};
use view::thread::{Age, BLADES, BLOTS, Blot, RIM, Tone};

use crate::paint::Paint;

/// The blots' corners, then three to a blade of grass.
const FLAT: usize = BLOTS * (RIM + 1);
const VERTS: usize = FLAT + BLADES * 3;
/// Corners a side of the patch of land sampled under a mark, a metre apart:
/// the near land's own vertices, so the mark lies on what is drawn.
const GRID: usize = 6;

/// The drawn land under one mark, in map metres.
struct Ground {
    x0: f32,
    z0: f32,
    h: [[f32; GRID]; GRID],
    /// Water standing over its place: blood floats on it, a furrow is lost.
    water: Option<f32>,
    /// Grass stands on it, and would hide what lies flat.
    grassy: bool,
}

impl Ground {
    /// Height at a map point, over the two triangles of its cell as
    /// `land::grid_mesh` cuts them, and the way the ground faces there.
    fn at(&self, x: f32, z: f32) -> (f32, Vec3) {
        let cell = |v: f32| (v.floor().max(0.0) as usize).min(GRID - 2);
        let (i, j) = (cell(x - self.x0), cell(z - self.z0));
        let (u, v) = (x - self.x0 - i as f32, z - self.z0 - j as f32);
        let h = |a: usize, b: usize| self.h[j + b][i + a];
        let (y, dx, dz) = if u + v <= 1.0 {
            let (dx, dz) = (h(1, 0) - h(0, 0), h(0, 1) - h(0, 0));
            (h(0, 0) + u * dx + v * dz, dx, dz)
        } else {
            let (dx, dz) = (h(1, 1) - h(0, 1), h(1, 1) - h(1, 0));
            (h(1, 1) - (1.0 - u) * dx - (1.0 - v) * dz, dx, dz)
        };
        match self.water {
            Some(w) if w > y => (w, Vec3::Y),
            _ => (y, Vec3::new(-dx, 1.0, -dz).normalize()),
        }
    }
}

struct Slot {
    entity: Entity,
    mesh: Handle<Mesh>,
    /// The mark drawn in it, how old it was drawn, and the height (map
    /// metres) its mesh is about.
    shown: Option<(Mark, Age, f32)>,
}

#[derive(Resource)]
struct Slots(Vec<Slot>);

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
            Slot {
                entity,
                mesh,
                shown: None,
            }
        })
        .collect();
    commands.insert_resource(Slots(slots));
}

/// The land under a mark, asked of the world's terrain once.
fn ground(world: &sim::World, m: &Mark) -> Ground {
    let o = world.map_origin();
    let terrain = world.terrain();
    let [x, z] = view::thread::place(m);
    let (x0, z0) = (x.floor() - 2.0, z.floor() - 2.0);
    let here = |v: f32, o: Fx| Fx::from_raw((v * 65536.0) as i32).sub(o);
    let up = o.y.to_f32_for_render();
    let h = std::array::from_fn(|j| {
        std::array::from_fn(|i| {
            let (x, z) = (here(x0 + i as f32, o.x), here(z0 + j as f32, o.z));
            terrain.relief_at(x, z).to_f32_for_render() + up
        })
    });
    let water = terrain
        .water_surface_at(here(x, o.x), here(z, o.z))
        .map(|s| s.to_f32_for_render() + up);
    let mut ground = Ground {
        x0,
        z0,
        h,
        water: None,
        grassy: false,
    };
    // What the cover grows on, as `cover::far_ground` has it.
    let atlas = sim::atlas::of(sim::arena::ArenaId::UNDERFALL);
    let (_, up_at) = ground.at(x, z);
    let slope = up_at.x.hypot(up_at.z) / up_at.y.max(0.1);
    let steepest = sim::tuning::terrain_steepest().to_f32_for_render();
    let (made_of, ..) = crate::land::ground_at(atlas, x, z, slope, steepest);
    ground.grassy = z >= 20.0
        && ground.water.is_none()
        && matches!(made_of, Material::Grass | Material::Ground | Material::Peat);
    let floor = ground.at(x, z).0;
    ground.water = water.filter(|w| *w > floor + 0.02);
    ground
}

/// Write a mark's blots into its mesh, about `(its place, base)`.
fn shape(mesh: &mut Mesh, m: &Mark, g: &Ground, base: f32) {
    let [x, z] = view::thread::place(m);
    let blots = view::thread::blots(m);
    // In water a furrow is lost but for the streak it stirs.
    let lost = g.water.is_some() && m.kind == Kind::Drag;
    let blades = view::thread::blades(m);
    let corner = |b: &Blot, k: usize| -> (Vec3, Vec3) {
        // Corner `RIM` is the middle.
        let (p, lift, lean) = if k == RIM {
            (b.at, b.lift + b.heap, 0.0)
        } else {
            (b.rim(k), b.lift, b.lean)
        };
        let (y, up) = g.at(x + p[0], z + p[1]);
        let out = Vec3::new(p[0] - b.at[0], 0.0, p[1] - b.at[1]).normalize_or_zero();
        let at = Vec3::new(p[0], y + lift - base, p[1]);
        let at = if lost && !matches!(b.tone, Tone::Trough | Tone::Blood) {
            Vec3::ZERO
        } else {
            at
        };
        (at, (up + out * lean).normalize())
    };
    for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        let normal = attribute.id == Mesh::ATTRIBUTE_NORMAL.id;
        let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute_mut(attribute) else {
            continue;
        };
        for (i, v) in v.iter_mut().enumerate() {
            let (at, n) = if i < FLAT {
                let (b, k) = (i / (RIM + 1), i % (RIM + 1));
                corner(&blots[b], if k == 0 { RIM } else { k - 1 })
            } else {
                // A blade: two corners of its root across it, and its point.
                let (b, k) = (&blades[(i - FLAT) / 3], (i - FLAT) % 3);
                let across = Vec2::new(-b.tip[1], b.tip[0]).normalize_or(Vec2::X) * b.half;
                let p = match k {
                    0 => Vec2::from(b.foot) - across,
                    1 => Vec2::from(b.foot) + across,
                    _ => Vec2::from(b.foot) + Vec2::from(b.tip),
                };
                let (y, up) = g.at(x + p.x, z + p.y);
                let high = if k == 2 { b.height } else { 0.0 };
                let at = Vec3::new(p.x, y + high - base, p.y);
                (if g.grassy { at } else { Vec3::ZERO }, up)
            };
            *v = if normal { n } else { at }.to_array();
        }
    }
}

/// The colour of a tone at an age, sRGB; nothing for what has gone.
fn colour(tone: Tone, age: Age) -> [f32; 3] {
    use look::thread as c;
    let blood = match age {
        Age::Fresh => c::BLOOD_FRESH,
        Age::Recent => c::BLOOD_RECENT,
        Age::Old | Age::Faint => c::BLOOD_OLD,
    };
    let rgb = match tone {
        Tone::Blood => blood,
        Tone::Soak => c::SOAK,
        Tone::Glint if age == Age::Fresh => c::GLINT,
        Tone::Glint => blood,
        Tone::Spoil => c::SPOIL,
        Tone::Trough => c::TROUGH,
        Tone::Straw => c::STRAW,
    };
    // Going back into the ground.
    let gone = match age {
        Age::Fresh | Age::Recent => 0.0,
        Age::Old => 0.2,
        Age::Faint => 0.7,
    };
    std::array::from_fn(|i| rgb[i] + (c::MUD[i] - rgb[i]) * gone)
}

fn tint(mesh: &mut Mesh, m: &Mark, age: Age) {
    let blots = view::thread::blots(m);
    let blades = view::thread::blades(m);
    let Some(VertexAttributeValues::Float32x4(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    else {
        return;
    };
    for (i, v) in v.iter_mut().enumerate() {
        let tone = if i < FLAT {
            blots[i / (RIM + 1)].tone
        } else {
            blades[(i - FLAT) / 3].tone
        };
        let c = look::tint::linear(colour(tone, age));
        *v = [c[0], c[1], c[2], 1.0];
    }
}

fn draw(
    sim: Res<crate::Sim>,
    staged: Res<Staged>,
    mut slots: ResMut<Slots>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut pieces: Query<(&mut Transform, &mut Visibility), With<Piece>>,
    // Whether any piece was left shown by the last frame.
    mut shown: Local<bool>,
) {
    let mut marks: [Option<Mark>; MARKS] = [None; MARKS];
    let mut n = 0;
    let laid = staged.0.iter().copied();
    let real =
        sim::underfall::trail::marks(&sim.cur).take(if staged.0.is_empty() { MARKS } else { 0 });
    for (into, mark) in marks.iter_mut().zip(laid.chain(real)) {
        *into = Some(mark);
        n += 1;
    }
    if n == 0 && !*shown {
        return;
    }
    *shown = n > 0;
    // Which slot holds which mark already, and free those that hold none.
    let mut of: [Option<usize>; MARKS] = [None; MARKS];
    let mut taken = [false; MARKS];
    for (i, mark) in marks.iter().take(n).enumerate() {
        of[i] = (0..MARKS)
            .find(|&s| !taken[s] && slots.0[s].shown.is_some_and(|(m, ..)| Some(m) == *mark));
        if let Some(s) = of[i] {
            taken[s] = true;
        }
    }
    for (i, mark) in marks.iter().take(n).enumerate() {
        let Some(mark) = *mark else { continue };
        let age = view::thread::age(i, n);
        let (s, known) = match of[i] {
            Some(s) => (s, true),
            None => {
                let Some(s) = (0..MARKS).find(|&s| !taken[s]) else {
                    continue;
                };
                taken[s] = true;
                (s, false)
            }
        };
        let slot = &mut slots.0[s];
        let was = slot.shown.filter(|_| known);
        if was.is_some_and(|(_, a, _)| a == age) {
            continue;
        }
        let Some(mesh) = meshes.get_mut(&slot.mesh) else {
            continue;
        };
        let base = match was {
            Some((.., base)) => base,
            None => {
                let g = ground(&sim.cur, &mark);
                let [x, z] = view::thread::place(&mark);
                let base = g.at(x, z).0;
                shape(mesh, &mark, &g, base);
                base
            }
        };
        tint(mesh, &mark, age);
        slot.shown = Some((mark, age, base));
    }
    let o = sim.cur.map_origin();
    for (s, slot) in slots.0.iter().enumerate() {
        let Ok((mut tf, mut seen)) = pieces.get_mut(slot.entity) else {
            continue;
        };
        match slot.shown.filter(|_| taken[s]) {
            Some((mark, _, base)) => {
                let [x, z] = view::thread::place(&mark);
                let want = Transform::from_xyz(
                    x - o.x.to_f32_for_render(),
                    base - o.y.to_f32_for_render(),
                    z - o.z.to_f32_for_render(),
                );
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
