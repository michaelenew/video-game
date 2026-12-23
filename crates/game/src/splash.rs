//! **Something going into water, seen** (`sim::state::water_shots`): a column
//! and a ragged crown of spray with drops flung off it, and a flat ring that
//! spreads on the surface; under the water, bubbles rising to a softer ring.
//!
//! **When and where** are the sound's (`crate::sound::Soundscape::marks`),
//! which takes each frame once, and **how it looks as it ages** is
//! `view::splash`'s. A fixed pool made at startup, a mesh shared by every
//! slot and a few materials shared by every slot at steps of fading, so
//! nothing is made or changed while it plays. With nothing in the water the
//! parts are not read.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use view::splash::{Kind, MARKS};

use crate::sound::Soundscape;

/// Steps of fading a part goes through.
const STEPS: usize = 6;
/// The ring's height over the surface, so the two do not fight.
const LIFT: f32 = 0.04;

#[derive(Component, Clone, Copy)]
pub enum Part {
    Column(usize),
    Crown(usize),
    Drops(usize),
    Ring(usize),
    Bubbles(usize),
    /// One side of a dive's wake: the slot, and -1 or 1.
    Wake(usize, i8),
}

/// The materials, faintest first, and the arena whose water they are.
#[derive(Resource, Default)]
struct Looks {
    spray: Vec<Handle<StandardMaterial>>,
    ring: Vec<Handle<StandardMaterial>>,
    of: Option<sim::arena::ArenaId>,
}

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (staged, draw).chain());
    }
}

/// `SHOT_SPLASHES=n,x,z[,age[,kind]]`: hold `n` splashes of one age on the
/// water in a grid from that point of the map, for a picture or a frame time
/// with that many at once. A screenshot hook only, as `SHOT_AT` is.
fn staged(sim: Res<crate::Sim>, mut scape: ResMut<Soundscape>) {
    let Some(spec) = crate::platform::env("SHOT_SPLASHES") else {
        return;
    };
    let v: Vec<f32> = spec.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    let [n, x, z, rest @ ..] = v.as_slice() else {
        return;
    };
    let age = rest.first().map_or(8, |a| *a as u32);
    let kind = match rest.get(1).map(|k| *k as u32) {
        Some(1) => Kind::Spent,
        Some(2) => Kind::Dive,
        _ => Kind::Shot,
    };
    let o = sim.cur.map_origin();
    let ground = sim.cur.terrain();
    scape.marks.clear();
    for i in 0..(*n as usize).min(MARKS) {
        let (mx, mz) = (x + (i / 4) as f32 * 3.0, z + (i % 4) as f32 * 3.0);
        let at = |v: f32, o: sim::Fx| sim::Fx::from_int(v as i32).sub(o);
        let Some(surface) = ground.water_surface_at(at(mx, o.x), at(mz, o.z)) else {
            continue;
        };
        let surface = surface.to_f32_for_render() + o.y.to_f32_for_render();
        let deep = if kind == Kind::Spent { 0.8 } else { 0.0 };
        scape.marks.add(view::splash::Mark {
            kind,
            born: sim.cur.frame.saturating_sub(age),
            at: [mx, surface - deep, mz],
            surface,
            travel: [5.0, 0.0],
        });
    }
}

/// A repeatable scatter, 0..1.
fn odd(i: usize, salt: f32) -> f32 {
    ((i as f32 * 0.618_034 + salt) * 7.31).sin().abs().fract()
}

fn mesh(triangles: Vec<[Vec3; 3]>) -> Mesh {
    let points: Vec<[f32; 3]> = triangles.iter().flatten().map(|v| v.to_array()).collect();
    let normals = vec![[0.0, 1.0, 0.0]; points.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// Ragged tongues leaning out from a ring of radius one, up to height one.
fn crown() -> Mesh {
    const TONGUES: usize = 14;
    let mut out = Vec::new();
    for i in 0..TONGUES {
        let a = (i as f32 + 0.5 * odd(i, 0.1)) / TONGUES as f32 * std::f32::consts::TAU;
        let half = std::f32::consts::PI / TONGUES as f32 * (0.8 + 0.5 * odd(i, 0.4));
        let at = |a: f32, r: f32, y: f32| Vec3::new(a.cos() * r, y, a.sin() * r);
        let h = 0.45 + 0.55 * odd(i, 0.7);
        let (l, r) = (at(a - half, 0.8, 0.0), at(a + half, 0.8, 0.0));
        // Wide at the foot, pinched, and a point flung outward.
        let (ml, mr) = (
            at(a - half * 0.35, 1.0, h * 0.6),
            at(a + half * 0.35, 1.0, h * 0.6),
        );
        let tip = at(a, 1.25, h);
        out.extend([[l, r, mr], [l, mr, ml], [ml, mr, tip]]);
    }
    mesh(out)
}

/// The column: two crossed tapers, one tall and one short each, so it has a
/// broken top from every side. Height one, width one.
fn column() -> Mesh {
    let mut out = Vec::new();
    for (k, turn) in [0.0f32, 1.05, 2.1].into_iter().enumerate() {
        let side = Vec3::new(turn.cos(), 0.0, turn.sin()) * 0.5;
        let lean = Vec3::new(-turn.sin(), 0.0, turn.cos()) * 0.25;
        let h = [1.0, 0.72, 0.55][k];
        let top = Vec3::Y * h + lean * (k as f32 - 1.0);
        let (ml, mr) = (
            top * 0.55 - side * 0.45 + Vec3::Y * 0.02,
            top * 0.55 + side * 0.45 + Vec3::Y * 0.02,
        );
        out.extend([[-side, side, mr], [-side, mr, ml], [ml, mr, top]]);
    }
    mesh(out)
}

/// A small eight-sided drop at `at`.
fn drop_at(out: &mut Vec<[Vec3; 3]>, at: Vec3, r: f32) {
    let v = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|d| at + d * r);
    let (up, down) = (at + Vec3::Y * r * 1.5, at - Vec3::Y * r);
    for i in 0..4 {
        out.push([v[i], v[(i + 1) % 4], up]);
        out.push([v[(i + 1) % 4], v[i], down]);
    }
}

/// Drops on a ring of radius one about height one.
fn drops() -> Mesh {
    let mut out = Vec::new();
    for i in 0..18 {
        let a = i as f32 * 2.4;
        let r = 0.55 + 0.45 * odd(i, 0.2);
        let at = Vec3::new(a.cos() * r, 0.45 + 0.55 * odd(i, 0.9), a.sin() * r);
        drop_at(&mut out, at, 0.035 + 0.03 * odd(i, 0.5));
    }
    mesh(out)
}

/// Bubbles in a ball of radius one.
fn bubbles() -> Mesh {
    let mut out = Vec::new();
    for i in 0..16 {
        let a = i as f32 * 2.4;
        let r = odd(i, 0.3).sqrt();
        let at = Vec3::new(a.cos() * r, odd(i, 0.8) * 2.0 - 1.0, a.sin() * r);
        drop_at(&mut out, at, 0.1 + 0.14 * odd(i, 0.6));
    }
    mesh(out)
}

/// A flat broken ring of radius one: arcs of uneven width with gaps between.
fn ring() -> Mesh {
    const PIECES: usize = 36;
    let mut out = Vec::new();
    for i in 0..PIECES {
        if i % 7 == 3 || i % 11 == 6 {
            continue;
        }
        let step = std::f32::consts::TAU / PIECES as f32;
        let (a, b) = (i as f32 * step, (i + 1) as f32 * step);
        let at = |a: f32, r: f32| Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        let wide = |j: usize| 0.14 + 0.2 * odd(j % PIECES, 0.25);
        let out_at = |j: usize| 0.94 + 0.1 * odd(j % PIECES, 0.55);
        let (p, q) = (at(a, out_at(i)), at(b, out_at(i + 1)));
        let (r, s) = (
            at(a, out_at(i) - wide(i)),
            at(b, out_at(i + 1) - wide(i + 1)),
        );
        out.extend([[p, q, s], [p, s, r]]);
    }
    mesh(out)
}

/// One side of a wake, from the start at the origin along +z to length one,
/// opening out to the side as it goes back toward the start.
fn wake() -> Mesh {
    let mut out = Vec::new();
    for i in 0..6 {
        let at = |k: f32, off: f32| Vec3::new(off + 0.55 * (1.0 - k) + 0.12, 0.0, k);
        let (a, b) = (i as f32 / 6.0, (i as f32 + 0.7) / 6.0);
        let w = |k: f32| 0.08 + 0.16 * (1.0 - k);
        out.extend([
            [at(a, 0.0), at(a, w(a)), at(b, w(b))],
            [at(a, 0.0), at(b, w(b)), at(b, 0.0)],
        ]);
    }
    mesh(out)
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut looks: ResMut<Looks>,
) {
    let mut set = |top: f32| -> Vec<Handle<StandardMaterial>> {
        (1..=STEPS)
            .map(|k| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(1.0, 1.0, 1.0, top * k as f32 / STEPS as f32),
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                })
            })
            .collect()
    };
    looks.spray = set(0.95);
    looks.ring = set(0.85);
    let shapes = [column(), crown(), drops(), ring(), bubbles(), wake()].map(|m| meshes.add(m));
    for slot in 0..MARKS {
        let parts = [
            (Part::Column(slot), 0),
            (Part::Crown(slot), 1),
            (Part::Drops(slot), 2),
            (Part::Ring(slot), 3),
            (Part::Bubbles(slot), 4),
            (Part::Wake(slot, -1), 5),
            (Part::Wake(slot, 1), 5),
        ];
        for (part, shape) in parts {
            commands.spawn((
                Mesh3d(shapes[shape].clone()),
                MeshMaterial3d(looks.spray[STEPS - 1].clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
                part,
            ));
        }
    }
}

fn draw(
    sim: Res<crate::Sim>,
    scape: Res<Soundscape>,
    mut looks: ResMut<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    // Whether any part was left shown by the last frame.
    mut shown: Local<bool>,
    mut timing: Local<(f64, u32)>,
) {
    let began = std::time::Instant::now();
    let mut tally = |timing: &mut (f64, u32)| {
        timing.0 += began.elapsed().as_secs_f64() * 1e6;
        timing.1 += 1;
        if timing.1 == 20 {
            eprintln!("SPLASHDRAW mean_us {:.2}", timing.0 / 20.0);
            *timing = (0.0, 0);
        }
    };
    let now = sim.cur.frame as f32 + sim.clock.alpha();
    let live: [_; MARKS] = std::array::from_fn(|i| scape.marks.showing(i, now));
    let any = sim.cur.valley.on && live.iter().any(Option::is_some);
    if !any && !*shown {
        tally(&mut timing);
        return;
    }
    *shown = any;
    // The water's own colour, taken when the place changes.
    if any && looks.of != Some(sim.cur.arena) {
        looks.of = Some(sim.cur.arena);
        let palette = look::palette::of(sim.cur.arena);
        let sets = [
            (&looks.spray, palette.splash_spray()),
            (&looks.ring, palette.splash_ring()),
        ];
        for (set, c) in sets {
            for handle in set {
                if let Some(m) = materials.get_mut(handle) {
                    let a = m.base_color.alpha();
                    m.base_color = Color::srgba(c[0], c[1], c[2], a);
                }
            }
        }
    }
    let o = sim.cur.map_origin();
    let origin = Vec3::new(
        o.x.to_f32_for_render(),
        o.y.to_f32_for_render(),
        o.z.to_f32_for_render(),
    );
    for (part, mut tf, mut seen, mut material) in parts.iter_mut() {
        let slot = match *part {
            Part::Column(s)
            | Part::Crown(s)
            | Part::Drops(s)
            | Part::Ring(s)
            | Part::Bubbles(s)
            | Part::Wake(s, _) => s,
        };
        let placed = live[slot].filter(|_| any).and_then(|(mark, age)| {
            let shape = view::splash::shape(mark.kind, age);
            let point = Vec3::from(mark.at) - origin;
            let top = Vec3::new(point.x, mark.surface - origin.y + LIFT, point.z);
            let turn = Quat::from_rotation_y(mark.born as f32 * 2.4);
            let at = |pos: Vec3, scale: Vec3| {
                Transform::from_translation(pos)
                    .with_rotation(turn)
                    .with_scale(scale)
            };
            let (tf, cover, set) = match *part {
                Part::Column(_) if shape.column > 0.0 => (
                    at(
                        top,
                        Vec3::new(shape.column_width, shape.column, shape.column_width),
                    ),
                    shape.spray_cover,
                    &looks.spray,
                ),
                Part::Crown(_) if shape.crown_height > 0.0 => (
                    at(
                        top,
                        Vec3::new(shape.crown_radius, shape.crown_height, shape.crown_radius),
                    ),
                    shape.spray_cover,
                    &looks.spray,
                ),
                Part::Drops(_) if shape.drops_height > 0.0 => (
                    at(
                        top,
                        Vec3::new(shape.drops_radius, shape.drops_height, shape.drops_radius),
                    ),
                    shape.spray_cover,
                    &looks.spray,
                ),
                Part::Ring(_) if shape.ring_radius > 0.0 => (
                    at(top, Vec3::new(shape.ring_radius, 1.0, shape.ring_radius)),
                    shape.ring_cover,
                    &looks.ring,
                ),
                // Up from where the shot stopped to the surface.
                Part::Bubbles(_) if mark.kind == Kind::Spent => {
                    let up = (age / 26.0).min(1.0);
                    let pos = point.lerp(top - Vec3::Y * 0.1, up);
                    let wide = 0.45 + 0.45 * up;
                    (
                        at(pos, Vec3::new(wide, 0.3 * (1.0 - 0.6 * up), wide)),
                        shape.spray_cover,
                        &looks.spray,
                    )
                }
                Part::Wake(_, side) => {
                    let long = view::splash::wake_length(&mark, age);
                    if long <= 0.05 {
                        return None;
                    }
                    let along = Vec3::new(mark.travel[0], 0.0, mark.travel[1]).normalize_or_zero();
                    let spread = f32::from(side) * (0.6 + age / 40.0);
                    let tf = Transform::from_translation(top)
                        .with_rotation(Quat::from_rotation_y(along.x.atan2(along.z)))
                        .with_scale(Vec3::new(spread, 1.0, long));
                    (tf, shape.ring_cover, &looks.ring)
                }
                _ => return None,
            };
            let step = (cover * STEPS as f32).round() as usize;
            (step > 0).then(|| (tf, set[step.min(STEPS) - 1].clone()))
        });
        let Some((want, handle)) = placed else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        *tf = want;
        if material.0 != handle {
            material.0 = handle;
        }
        seen.set_if_neq(Visibility::Inherited);
    }
    tally(&mut timing);
}
