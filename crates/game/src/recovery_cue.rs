//! **The recovery window, on the body** (`view::cue`, the owner's rule for a
//! fall: the defender can tell when they can act again, and no words).
//!
//! Two thin pale rings a seat, made at startup and shown or hidden, never
//! spawned: a flash that flies out from the body on the frame the window
//! opens, and a rim held round it while it is open. Everything is a function
//! of `Player::recovery_open_for`, which is in the snapshot, so there is no
//! clock here to pop on a rollback, and a fighter who cannot act has
//! neither. Unlit additive `StandardMaterial` and a `Torus`, both of which
//! `game::warm` already primes as it meets them.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use sim::state::MAX_PLAYERS;
use view::cue;

/// Pale, a little cool: the colour of a held breath, and unlike any hit's.
const PALE: [f32; 3] = [0.75, 0.95, 1.0];
/// How far over the floor a ring on the ground sits, and at what height of
/// the body one in the air rings it.
const ON_FLOOR: f32 = 0.12;
const IN_AIR: f32 = 0.9;
/// The mesh's own ring radius: `Torus::new(0.4, 0.52)`.
const MAJOR: f32 = 0.46;

#[derive(Component, Clone, Copy)]
enum Ring {
    Flash(usize),
    Rim(usize),
}

#[derive(Resource, Default)]
struct Looks(Vec<[Handle<StandardMaterial>; 2]>);

pub struct RecoveryCuePlugin;

impl Plugin for RecoveryCuePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, spawn)
            .add_systems(
                PostUpdate,
                draw.after(bevy::transform::TransformSystem::TransformPropagate),
            );
    }
}

fn glow() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        unlit: true,
        alpha_mode: AlphaMode::Add,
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
    let ring = meshes.add(Torus::new(0.4, 0.52));
    for seat in 0..MAX_PLAYERS {
        let pair = [materials.add(glow()), materials.add(glow())];
        for (k, part) in [Ring::Flash(seat), Ring::Rim(seat)].into_iter().enumerate() {
            commands.spawn((
                Mesh3d(ring.clone()),
                MeshMaterial3d(pair[k].clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NoFrustumCulling,
                part,
            ));
        }
        looks.0.push(pair);
    }
}

fn draw(
    sim: Res<crate::Sim>,
    fighters: Query<(&crate::Fighter, &GlobalTransform), Without<Ring>>,
    looks: Res<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rings: Query<(&Ring, &mut Transform, &mut GlobalTransform, &mut Visibility)>,
) {
    let mut cues: [Option<(cue::Cue, Vec3)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
    for (fighter, body) in fighters.iter() {
        let p = &sim.cur.players[fighter.0];
        cues[fighter.0] =
            cue::of(p.impact_recovery(), p.recovery_open_for()).map(|c| (c, body.translation()));
    }
    for (seat, pair) in looks.0.iter().enumerate() {
        let (flash, rim) = cues[seat].map_or((0.0, 0.0), |(c, _)| {
            (
                if c.age < cue::FLASH_FRAMES {
                    c.flash()
                } else {
                    0.0
                },
                c.rim(),
            )
        });
        for (k, level) in [
            (0, flash),
            (1, if cues[seat].is_some() { rim } else { 0.0 }),
        ] {
            let want = Color::linear_rgb(PALE[0] * level, PALE[1] * level, PALE[2] * level);
            if materials
                .get(&pair[k])
                .is_some_and(|m| m.base_color != want)
                && let Some(m) = materials.get_mut(&pair[k])
            {
                m.base_color = want;
            }
        }
    }
    for (ring, mut tf, mut global, mut seen) in rings.iter_mut() {
        let seat = match *ring {
            Ring::Flash(s) | Ring::Rim(s) => s,
        };
        let shown = match (*ring, cues[seat]) {
            (_, None) => false,
            (Ring::Flash(_), Some((c, _))) => c.age < cue::FLASH_FRAMES,
            (Ring::Rim(_), Some(_)) => true,
        };
        let want = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
        let Some((c, at)) = cues[seat].filter(|_| shown) else {
            continue;
        };
        let radius = match *ring {
            Ring::Flash(_) => c.flash_radius(),
            Ring::Rim(_) => c.rim_radius(),
        };
        let r = radius / MAJOR;
        tf.translation = at + Vec3::Y * if c.in_air { IN_AIR } else { ON_FLOOR };
        tf.scale = Vec3::new(r, 0.5, r);
        // Drawn after propagation: write the world transform too, or the ring
        // trails a thrown body by a frame.
        *global = GlobalTransform::from(*tf);
    }
}
