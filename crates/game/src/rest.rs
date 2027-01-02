//! **A rest at the camp fire, seen** (`sim::fire`, the coordinator's 'bonfire
//! deal'; no text, by the standing principle 'show by default'): when a
//! fighter's dwell completes (`World::rested(seat)`), **the fire flares** --
//! a tall tongue of flame and a burst of sparks thrown up, and a ring of
//! warm light run out along the ground -- and **a warm glow wraps the
//! fighter**: thin amber rays standing round the body and lifting, motes
//! rising past the head, a soft ring under the feet. About a second, then it
//! settles. It never covers the body: the same open-light rule as the
//! advancement's flash (`ascend`), in the fire's own colours, so the two do
//! not read as the same event.
//!
//! **When** is read off the world alone (`World::rested`), so a reload or a
//! rollback shows exactly the frames the simulation is at. The sound is
//! `crates/sound`'s to read later from the same cue (`rested(seat) ==
//! Some(tuning::rest_flare())` is the edge); it does not yet.
//!
//! A fixed set of meshes and materials, made at startup and only moved
//! after, as `ascend`'s are: nothing is created mid-fight.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use bevy::transform::TransformSystem;
use sim::state::MAX_PLAYERS;

const RAYS: usize = 10;
const MOTES: usize = 18;
const SPARKS: usize = 26;

#[derive(Component, Clone, Copy)]
pub enum Part {
    /// The fire's tongue and its ring on the ground.
    Tongue,
    Spread,
    Spark(usize),
    /// A fighter's glow: rays, motes, a ring at the feet.
    Ray(usize, usize),
    Mote(usize, usize),
    Foot(usize),
}

#[derive(Resource, Default)]
pub struct Looks {
    fire: Vec<Handle<StandardMaterial>>,
    glow: Vec<Handle<StandardMaterial>>,
}

pub struct RestPlugin;

impl Plugin for RestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, spawn)
            .add_systems(PostUpdate, draw.before(TransformSystem::TransformPropagate));
    }
}

fn additive() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::NONE,
        unlit: true,
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// `0..=1` rising over `from..full` and falling over `hold..gone`.
fn bump(e: f32, from: f32, full: f32, hold: f32, gone: f32) -> f32 {
    let smooth = |u: f32| {
        let u = u.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    smooth((e - from) / (full - from).max(1e-3))
        * (1.0 - smooth((e - hold) / (gone - hold).max(1e-3)))
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut looks: ResMut<Looks>,
) {
    let ring = meshes.add(Torus::new(0.47, 0.5));
    let shard = meshes.add(crate::blades::shard());
    let hidden = || {
        (
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
        )
    };
    // The fire's: the tongue and ring, and the sparks.
    let fire = [
        materials.add(additive()),
        materials.add(additive()),
        materials.add(additive()),
    ];
    let mut put = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, part: Part| {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            hidden(),
            part,
        ));
    };
    put(&shard, &fire[0], Part::Tongue);
    put(&ring, &fire[1], Part::Spread);
    for k in 0..SPARKS {
        put(&shard, &fire[2], Part::Spark(k));
    }
    looks.fire = fire.to_vec();
    // A seat's: rays and motes in one material, the foot ring in another.
    for seat in 0..MAX_PLAYERS {
        let rays = materials.add(additive());
        let feet = materials.add(additive());
        for k in 0..RAYS {
            put(&shard, &rays, Part::Ray(seat, k));
        }
        for k in 0..MOTES {
            put(&shard, &rays, Part::Mote(seat, k));
        }
        put(&ring, &feet, Part::Foot(seat));
        looks.glow.push(rays);
        looks.glow.push(feet);
    }
}

fn tone(rgb: [f32; 3], gain: f32) -> Color {
    let c = look::tint::linear(rgb);
    Color::linear_rgba(c[0] * gain, c[1] * gain, c[2] * gain, 1.0)
}

#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are what it reads
fn draw(
    sim: Res<crate::Sim>,
    fighters: Query<(&crate::Fighter, &Transform), Without<Part>>,
    looks: Res<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    mut shown: Local<bool>,
) {
    use look::party as c;
    let length = f32::from(sim::tuning::rest_flare());
    // Frames into the flare for each seat, and where its body stands.
    let mut playing: [Option<(Vec3, f32)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
    let mut fire: Option<(Vec3, f32)> = None;
    for (i, slot) in playing.iter_mut().enumerate() {
        let Some(left) = sim.cur.rested(i) else {
            continue;
        };
        let Some(body) = fighters.iter().find(|(f, _)| f.0 == i) else {
            continue;
        };
        let e = length - f32::from(left);
        *slot = Some((body.1.translation, e));
        if fire.is_none_or(|(_, older)| e < older) {
            fire = Some((body.1.translation, e));
        }
    }
    let any = playing.iter().any(Option::is_some);
    if !any && !*shown {
        return;
    }
    *shown = any;
    // Where the fire is, in the bodies' frame: its map spot less the origin,
    // at the height of the feet by it.
    let fire_at = fire.map(|(feet, e)| {
        let o = sim.cur.map_origin();
        (
            Vec3::new(
                sim::fire::FIRE.0 as f32 / 100.0 - o.x.to_f32_for_render(),
                feet.y,
                sim::fire::FIRE.1 as f32 / 100.0 - o.z.to_f32_for_render(),
            ),
            e,
        )
    });
    let set = |materials: &mut Assets<StandardMaterial>, h: &Handle<StandardMaterial>, want| {
        if materials.get(h).is_some_and(|m| m.base_color != want)
            && let Some(m) = materials.get_mut(h)
        {
            m.base_color = want;
        }
    };
    if let Some((_, e)) = fire_at {
        let tongue = bump(e, 0.0, 5.0, 14.0, length * 0.8);
        let ringlight = bump(e, 0.0, 6.0, 12.0, length * 0.7);
        let sparks = bump(e, 0.0, 6.0, 20.0, length);
        set(
            &mut materials,
            &looks.fire[0],
            tone(c::FIRE_INNER, 1.5 * tongue),
        );
        set(
            &mut materials,
            &looks.fire[1],
            tone(c::FIRE_OUTER, 1.6 * ringlight),
        );
        set(
            &mut materials,
            &looks.fire[2],
            tone(c::FIRE_INNER, 2.2 * sparks),
        );
    }
    for (i, mine) in playing.iter().enumerate() {
        let Some((_, e)) = mine else {
            continue;
        };
        let rays = bump(*e, 0.0, 8.0, 0.5 * length, length);
        let feet = bump(*e, 0.0, 6.0, 0.4 * length, 0.9 * length);
        set(
            &mut materials,
            &looks.glow[2 * i],
            tone([1.0, 0.62, 0.18], 1.7 * rays),
        );
        set(
            &mut materials,
            &looks.glow[2 * i + 1],
            tone(c::FIRE_OUTER, 1.4 * feet),
        );
    }
    let frac = |k: usize, m: f32| (k as f32 * m).fract();
    for (part, mut tf, mut seen) in parts.iter_mut() {
        let mine = |owner: usize| playing[owner];
        let placed = match *part {
            Part::Tongue => fire_at.map(|(at, e)| {
                let up = 5.5 * (e / 6.0).min(1.0) * (1.0 - 0.5 * (e / length).powi(2));
                Transform::from_translation(at + Vec3::Y * -0.1).with_scale(Vec3::new(
                    0.9,
                    up.max(0.01),
                    0.9,
                ))
            }),
            Part::Spread => fire_at.map(|(at, e)| {
                let spread = (e / (0.6 * length)).clamp(0.0, 1.0);
                Transform::from_translation(at + Vec3::Y * 0.06).with_scale(
                    Vec3::new(1.0, 0.3, 1.0) * (0.8 + 7.0 * (1.0 - (1.0 - spread).powi(2))),
                )
            }),
            Part::Spark(k) => fire_at.map(|(at, e)| {
                let start = 16.0 * frac(k, 0.618);
                let age = (e - start).max(0.0);
                let a = k as f32 * 2.4;
                let r = 0.15 + 0.5 * frac(k, 0.37) + age * 0.012;
                let y = 0.4 + age * (0.07 + 0.04 * frac(k, 0.73));
                let size = if e < start {
                    0.0
                } else {
                    1.0 - e / length * 0.7
                };
                Transform::from_translation(at + Vec3::new(a.cos() * r, y, a.sin() * r))
                    .with_rotation(Quat::from_rotation_y(a))
                    .with_scale(Vec3::new(0.09, 0.3, 0.09) * size)
            }),
            Part::Ray(o, k) => mine(o).map(|(foot, e)| {
                let t = e / length;
                let a = k as f32 * 2.4;
                let r = 0.55 + 0.25 * frac(k, 0.618);
                let long = 1.6 + 1.2 * frac(k, 0.37);
                let lift = -0.2 + 1.9 * (1.0 - (1.0 - t) * (1.0 - t)) + 0.4 * frac(k, 0.83);
                Transform::from_translation(foot + Vec3::new(a.cos() * r, lift, a.sin() * r))
                    .with_rotation(Quat::from_rotation_y(a))
                    .with_scale(Vec3::new(0.10, long * (1.0 - 0.4 * t), 0.10))
            }),
            Part::Mote(o, k) => mine(o).map(|(foot, e)| {
                let start = 20.0 * frac(k, 0.618);
                let age = (e - start).max(0.0);
                let a = k as f32 * 2.4 + age * 0.05;
                let r = 0.5 + 0.4 * frac(k, 0.37);
                let y = 0.1 + age * (0.028 + 0.02 * frac(k, 0.73));
                let size = if e < start {
                    0.0
                } else {
                    1.0 - 0.6 * e / length
                };
                Transform::from_translation(foot + Vec3::new(a.cos() * r, y, a.sin() * r))
                    .with_rotation(Quat::from_rotation_y(a))
                    .with_scale(Vec3::new(0.10, 0.4, 0.10) * size)
            }),
            Part::Foot(o) => mine(o).map(|(foot, e)| {
                let grow = (e / (0.5 * length)).clamp(0.0, 1.0);
                Transform::from_translation(foot + Vec3::Y * 0.04).with_scale(
                    Vec3::new(1.0, 0.3, 1.0) * (1.1 + 0.9 * (1.0 - (1.0 - grow).powi(2))),
                )
            }),
        };
        match placed {
            Some(t) => {
                *tf = t;
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
