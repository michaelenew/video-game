//! **A class taken, seen** (`sim::advance`, the owner 2027-01-02: "a simple
//! single animation we use for class advancement should be fine, some kind of
//! flash thing a bit like MS level up"): one effect for every class, in the
//! class's own colour, round the body of the seat that is becoming it. A
//! light that climbs over the first half-second, a soft wash over the body
//! that never hides it, a ring thrown out along the ground and motes rising;
//! it has faded by the end of the 90 frames. **Used for nothing else.**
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

/// Frames the light takes to reach its height.
const RISE: f32 = 30.0;
const MOTES: usize = 18;

/// How bright the flash is: up over the first [`RISE`] frames (smoothly),
/// then away to nothing at the end. `0..=1`.
fn envelope(elapsed: u16, length: u16) -> f32 {
    let e = f32::from(elapsed);
    let up = (e / RISE).min(1.0);
    let up = up * up * (3.0 - 2.0 * up);
    let down = ((f32::from(length) - e) / (f32::from(length) - RISE)).clamp(0.0, 1.0);
    up * if e < RISE { 1.0 } else { down }
}

#[derive(Component, Clone, Copy)]
pub enum Part {
    Cover(usize),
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
            materials.add(flat(AlphaMode::Blend)),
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
        put(&ball, 0, Part::Cover(seat));
        put(&ball, 1, Part::Flare(seat));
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
        let lit = envelope(elapsed, length);
        // A wash over the body, never more than half there: the class it has
        // become is seen through it, and is all that is left when it goes.
        let wash = 0.5 * lit * (1.0 - t);
        let wants = [
            tone(rgb, 0.3, 1.15, wash),
            tone(rgb, 0.0, 0.9 * lit, 1.0),
            tone(rgb, 0.0, 1.8 * lit * lit * (1.0 - t), 1.0),
            tone(rgb, 0.0, 1.6 * lit, 1.0),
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
            Part::Cover(o) | Part::Flare(o) | Part::Ring(o) | Part::Mote(o, _) => o,
        };
        let Some((foot, t)) = playing[owner] else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        let out = 1.0 - (1.0 - t) * (1.0 - t);
        *tf = match *part {
            Part::Cover(_) => Transform::from_translation(foot + Vec3::Y * 0.95)
                .with_scale(Vec3::new(1.15, 2.15, 1.15) * (1.0 + 0.25 * t)),
            Part::Flare(_) => Transform::from_translation(foot + Vec3::Y * 1.0)
                .with_scale(Vec3::new(1.5, 2.6, 1.5) * (1.0 + 1.2 * out)),
            Part::Ring(_) => Transform::from_translation(foot + Vec3::Y * 0.12)
                .with_scale(Vec3::new(1.0, 0.6, 1.0) * (0.8 + 5.0 * out)),
            Part::Mote(_, k) => {
                let k = k as f32;
                let a = k * 2.4 + t * 3.2;
                let r = 0.45 + 0.75 * out + 0.2 * (k * 1.7).sin();
                let y = 0.15 + (k * 0.618).fract() * 1.5 + 1.6 * out;
                Transform::from_translation(foot + Vec3::new(a.cos() * r, y, a.sin() * r))
                    .looking_to(Vec3::Y, Vec3::new(a.cos(), 0.0, a.sin()))
                    .with_scale(Vec3::new(0.16, 0.42, 0.16) * (1.0 - t * 0.7))
            }
        };
        seen.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_climbs_then_fades_and_is_gone_at_the_end() {
        let length = sim::tuning::becoming_length() as u16;
        assert!(envelope(0, length) < 0.01);
        let mut last = 0.0;
        for e in 0..RISE as u16 {
            let v = envelope(e, length);
            assert!(v >= last);
            last = v;
        }
        assert!(envelope(RISE as u16, length) > 0.99);
        let mut last = 1.0;
        for e in RISE as u16..length {
            let v = envelope(e, length);
            assert!(v <= last && v >= 0.0);
            last = v;
        }
        assert!(envelope(length, length) < 0.01);
    }
}
