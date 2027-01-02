//! **The recovery window, on the body** (`view::cue`, the owner's rule for a
//! fall: the defender can tell when they can act again, and no words).
//!
//! What says "now" first is the body's own pose (`view::play`). This adds two
//! things, both functions of `Player::recovery_open_for` and
//! `impact_recovery`, which are in the snapshot, so there is no clock here to
//! pop on a rollback:
//!
//! - one thin pale ring a seat, made at startup and shown or hidden, never
//!   spawned, that snaps on at full strength when the window opens and is held
//!   exactly as it is until it closes -- it neither shrinks nor dims, because
//!   a ring that does reads as a countdown;
//! - a **lit rim on the body** of a fighter who is thrown or down
//!   (`still::Detail::rim`, `skin.wgsl`), so a body lying in an animal's shadow
//!   is not lost. It is written to the skin the fighter is wearing and only
//!   when it changes (a material marked changed is rebuilt on the GPU), and a
//!   fighter who is free has none.
//!
//! Unlit additive `StandardMaterial` and a `Torus` for the ring, both of which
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
struct Ring(usize);

#[derive(Resource, Default)]
struct Looks(Vec<Handle<StandardMaterial>>);

pub struct RecoveryCuePlugin;

impl Plugin for RecoveryCuePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, spawn)
            .add_systems(
                PostUpdate,
                (
                    draw.after(bevy::transform::TransformSystem::TransformPropagate),
                    light_bodies,
                ),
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
        let look = materials.add(glow());
        commands.spawn((
            Mesh3d(ring.clone()),
            MeshMaterial3d(look.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
            Ring(seat),
        ));
        looks.0.push(look);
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
    for (seat, look) in looks.0.iter().enumerate() {
        let level = cues[seat].map_or(0.0, |(c, _)| c.ring());
        let want = Color::linear_rgb(PALE[0] * level, PALE[1] * level, PALE[2] * level);
        if materials.get(look).is_some_and(|m| m.base_color != want)
            && let Some(m) = materials.get_mut(look)
        {
            m.base_color = want;
        }
    }
    for (ring, mut tf, mut global, mut seen) in rings.iter_mut() {
        let want = if cues[ring.0].is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
        let Some((c, at)) = cues[ring.0] else {
            continue;
        };
        let r = c.ring_radius() / MAJOR;
        tf.translation = at + Vec3::Y * if c.in_air { IN_AIR } else { ON_FLOOR };
        tf.scale = Vec3::new(r, 0.5, r);
        // Drawn after propagation: write the world transform too, or the ring
        // trails a thrown body by a frame.
        *global = GlobalTransform::from(*tf);
    }
}

/// **The lit rim**: every skin a seat's fighter wears, set to how lit the body
/// is (`view::cue::body`), and only when that differs from what it holds.
fn light_bodies(
    sim: Res<crate::Sim>,
    rigs: Res<crate::models::Rigs>,
    parts: Query<(
        &crate::BodyPart,
        &MeshMaterial3d<crate::still::SkinMaterial>,
    )>,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
) {
    let mut set = |handle: &Handle<crate::still::SkinMaterial>, level: f32| {
        let want = Vec4::new(PALE[0], PALE[1], PALE[2], level);
        if skins
            .get(handle)
            .is_some_and(|s| s.extension.detail.rim != want)
            && let Some(s) = skins.get_mut(handle)
        {
            s.extension.detail.rim = want;
        }
    };
    let level_of = |seat: usize| {
        let p = &sim.cur.players[seat];
        cue::body(p.impact_recovery(), p.recovery_open_for())
    };
    for (seat, looks) in rigs.looks.iter().enumerate().take(MAX_PLAYERS) {
        let level = level_of(seat);
        for handle in looks {
            set(handle, level);
        }
    }
    for (part, material) in parts.iter() {
        set(&material.0, level_of(part.owner));
    }
}
