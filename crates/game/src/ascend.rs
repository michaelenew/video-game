//! **A class taken, seen** (`sim::advance`, the owner 2027-01-02: "a simple
//! single animation we use for class advancement should be fine, some kind of
//! flash thing a bit like MS level up"): one effect for every class, round
//! the body of the seat that is becoming it, in the class's colour and a
//! warm white. An **open column of light**, never a shell round the body
//! (the first version, a capsule, read as a shield): a pale pillar that
//! narrows to a point overhead, a ring of thin rays lifting off the ground,
//! a **burst at the peak** (about frame 24: a ring thrown out along the
//! ground and a brief flare) and many motes climbing past the head and
//! lingering. The body is clear by about frame 50 and it is all gone by the
//! end of the 90. **Used for nothing else.**
//!
//! **When** is read off the world alone: `World::becoming(seat)` says how far
//! along it is (`elapsed`, `length`), set by the advance and nowhere else, so
//! a place loaded, a fight restarted or a rollback shows exactly the frames
//! the simulation is at. The sound is `crates/sound`'s, from `World::became`.
//! The camera is not taken: the flash is drawn where the body is.
//!
//! A fixed set of meshes and materials a seat, made at startup, drawn the way
//! `impact`'s are: unlit and no light of their own, warmed by being spawned.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use bevy::transform::TransformSystem;
use sim::state::MAX_PLAYERS;

const RAYS: usize = 12;
const MOTES: usize = 40;

/// A trapezoid `0..=1` over `e`: nought before `from`, one from `full` to
/// `hold`, nought again at `gone`, smooth at both ends.
fn bump(e: f32, from: f32, full: f32, hold: f32, gone: f32) -> f32 {
    let smooth = |u: f32| {
        let u = u.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    smooth((e - from) / (full - from).max(1e-3))
        * (1.0 - smooth((e - hold) / (gone - hold).max(1e-3)))
}

/// The four lights, each the brightness it is at `e` frames in: the pillar,
/// the rays, the burst and the motes. The pillar and the burst are what could
/// hide the body, and they are over by frame 50.
fn lights(e: f32) -> [f32; 4] {
    [
        bump(e, 0.0, 16.0, 26.0, 48.0),
        bump(e, 2.0, 14.0, 34.0, 74.0),
        bump(e, 17.0, 23.0, 25.0, 34.0),
        bump(e, 6.0, 20.0, 56.0, 90.0),
    ]
}

#[derive(Component, Clone, Copy)]
pub enum Part {
    Column(usize),
    Ray(usize, usize),
    Flare(usize),
    Ring(usize),
    Mote(usize, usize),
}

#[derive(Resource, Default)]
pub struct Looks(Vec<[Handle<StandardMaterial>; 4]>);

pub struct AscendPlugin;

impl Plugin for AscendPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, spawn)
            // Before the transforms are carried down, so the shell is round
            // the body on the very frame it changes.
            .add_systems(PostUpdate, draw.before(TransformSystem::TransformPropagate));
    }
}

fn flat(alpha_mode: AlphaMode) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::NONE,
        unlit: true,
        alpha_mode,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut looks: ResMut<Looks>,
) {
    let ball = meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap());
    let ring = meshes.add(Torus::new(0.42, 0.5));
    let shard = meshes.add(crate::blades::shard());
    for seat in 0..MAX_PLAYERS {
        let four = [
            materials.add(flat(AlphaMode::Add)),
            materials.add(flat(AlphaMode::Add)),
            materials.add(flat(AlphaMode::Add)),
            materials.add(flat(AlphaMode::Add)),
        ];
        let hidden = || {
            (
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NoFrustumCulling,
            )
        };
        let mut put = |mesh: &Handle<Mesh>, material: usize, part: Part| {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(four[material].clone()),
                hidden(),
                part,
            ));
        };
        put(&shard, 0, Part::Column(seat));
        for k in 0..RAYS {
            put(&shard, 1, Part::Ray(seat, k));
        }
        put(&ball, 2, Part::Flare(seat));
        put(&ring, 2, Part::Ring(seat));
        for k in 0..MOTES {
            put(&shard, 3, Part::Mote(seat, k));
        }
        looks.0.push(four);
    }
}

/// The class's colour, `white` of the way to white, `gain` bright, linear.
fn tone(rgb: [f32; 3], white: f32, gain: f32, alpha: f32) -> Color {
    let c = look::tint::linear(look::tint::mix(rgb, [1.0, 1.0, 1.0], white));
    Color::linear_rgba(c[0] * gain, c[1] * gain, c[2] * gain, alpha)
}

#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are what it reads
fn draw(
    sim: Res<crate::Sim>,
    fighters: Query<(&crate::Fighter, &Transform), Without<Part>>,
    looks: Res<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    // Whether any part was left shown by the last frame.
    mut shown: Local<bool>,
) {
    // Where each seat's burst is, and how old, if one is playing.
    let mut playing: [Option<(Vec3, f32)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
    for i in 0..MAX_PLAYERS {
        let Some((elapsed, length)) = sim.cur.becoming(i) else {
            continue;
        };
        let Some(body) = fighters.iter().find(|(f, _)| f.0 == i) else {
            continue;
        };
        let t = f32::from(elapsed) / f32::from(length);
        playing[i] = Some((body.1.translation, t));
        let rgb = look::class::colour(sim.cur.players[i].class);
        let [pillar, rays, burst, motes] = lights(f32::from(elapsed));
        let wants = [
            tone(rgb, 0.7, 0.9 * pillar, 1.0),
            tone(rgb, 0.4, 2.0 * rays, 1.0),
            tone(rgb, 0.8, 2.6 * burst, 1.0),
            tone(rgb, 0.3, 2.4 * motes, 1.0),
        ];
        for (handle, want) in looks.0[i].iter().zip(wants) {
            if materials.get(handle).is_some_and(|m| m.base_color != want)
                && let Some(m) = materials.get_mut(handle)
            {
                m.base_color = want;
            }
        }
    }
    // With nothing playing and nothing left to hide, the parts are not read.
    let any = playing.iter().any(Option::is_some);
    if !any && !*shown {
        return;
    }
    *shown = any;
    for (part, mut tf, mut seen) in parts.iter_mut() {
        let owner = match *part {
            Part::Column(o)
            | Part::Ray(o, _)
            | Part::Flare(o)
            | Part::Ring(o)
            | Part::Mote(o, _) => o,
        };
        let Some((foot, t)) = playing[owner] else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        let e = t * f32::from(sim::tuning::becoming_length() as u16);
        let out = 1.0 - (1.0 - t) * (1.0 - t);
        let frac = |k: usize, m: f32| (k as f32 * m).fract();
        *tf = match *part {
            // A pillar narrowing to a point high overhead; it shoots up over
            // the first frames and is thin enough to see the body through.
            Part::Column(_) => {
                let reach = 9.0 * (e / 14.0).min(1.0);
                Transform::from_translation(foot + Vec3::Y * -0.2)
                    .with_scale(Vec3::new(1.9, reach, 1.9))
            }
            // Thin rays round the body, lifting off the ground as they go.
            Part::Ray(_, k) => {
                let a = k as f32 * 2.4;
                let r = 0.3 + 0.35 * frac(k, 0.618);
                let long = 2.4 + 2.4 * frac(k, 0.37);
                let lift = -0.4 + 3.2 * out + 1.2 * frac(k, 0.83);
                Transform::from_translation(foot + Vec3::new(a.cos() * r, lift, a.sin() * r))
                    .with_rotation(Quat::from_rotation_y(a))
                    .with_scale(Vec3::new(0.13, long * (1.0 - 0.5 * t), 0.13))
            }
            // The flash at the peak, round the middle and briefly.
            Part::Flare(_) => Transform::from_translation(foot + Vec3::Y * 1.1)
                .with_scale(Vec3::new(1.0, 1.5, 1.0) * (0.35 + 0.06 * (e - 16.0).clamp(0.0, 16.0))),
            // A ring thrown out along the ground from the peak.
            Part::Ring(_) => {
                let spread = ((e - 18.0) / 34.0).clamp(0.0, 1.0);
                Transform::from_translation(foot + Vec3::Y * 0.08).with_scale(
                    Vec3::new(1.0, 0.5, 1.0) * (0.6 + 9.0 * (1.0 - (1.0 - spread).powi(2))),
                )
            }
            // Motes climbing past the head, each starting a little after
            // the last and lingering.
            Part::Mote(_, k) => {
                let start = 6.0 + 26.0 * frac(k, 0.618);
                let age = (e - start).max(0.0);
                let a = k as f32 * 2.4 + age * 0.05;
                let r = 0.35 + 0.5 * frac(k, 0.37);
                let y = 0.1 + age * (0.028 + 0.02 * frac(k, 0.73));
                let size = (1.0 - t * 0.6) * if e < start { 0.0 } else { 1.0 };
                Transform::from_translation(foot + Vec3::new(a.cos() * r, y, a.sin() * r))
                    .with_rotation(Quat::from_rotation_y(a))
                    .with_scale(Vec3::new(0.16, 0.6, 0.16) * size)
            }
        };
        seen.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lights_come_up_peak_and_are_all_gone_by_the_end() {
        let length = sim::tuning::becoming_length() as u16;
        for light in 0..4 {
            assert!(lights(0.0)[light] < 0.01, "{light}");
            assert!(lights(f32::from(length))[light] < 0.01, "{light}");
        }
        // The burst is at its brightest about frame 24, and is over by 34.
        assert!(lights(24.0)[2] > 0.99);
        assert!(lights(34.0)[2] < 0.01);
        // Nothing that could hide the body is left after frame 50.
        assert!(lights(50.0)[0] < 0.01 && lights(50.0)[2] < 0.01);
        // The motes linger.
        assert!(lights(56.0)[3] > 0.99 && lights(75.0)[3] > 0.05);
    }
}
