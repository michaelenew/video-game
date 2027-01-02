//! **The recovery window, on the body** (`view::cue`, the owner's rule for a
//! fall: the defender can tell when they can act again, and no words).
//!
//! What says "now" first is the body's own pose (`view::play`). This adds two
//! things, both functions of `Player::recovery_open_for` and
//! `impact_recovery`, which are in the snapshot, so there is no clock here to
//! pop on a rollback:
//!
//! - one ring a seat (a bright cyan-white band on a dark edge, opaque, so it
//!   holds on pale yellow grass and on dark ground alike), made at startup and
//!   shown or hidden, never spawned, that starts wide when the window opens
//!   and closes onto the body until the window's last frame, never fading
//!   (`view::cue::Cue::ring_radius`);
//! - a **lit rim on the body** of a fighter who is thrown or down
//!   (`still::Detail::rim`, `skin.wgsl`), so a body lying in an animal's shadow
//!   is not lost. It is written to the skin the fighter is wearing and only
//!   when it changes (a material marked changed is rebuilt on the GPU), and a
//!   fighter who is free has none.
//!
//! Unlit opaque `StandardMaterial` and a `Torus` for the ring, both of which
//! `game::warm` already primes as it meets them.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use sim::state::MAX_PLAYERS;
use view::cue;

/// Pale, a little cool: the colour of a held breath, and unlike any hit's.
/// The body's rim.
const PALE: [f32; 3] = [0.75, 0.95, 1.0];
/// The ring: a saturated light cyan-white over a dark teal edge. Additive
/// light washed out on the yellow grass, so it is opaque, and the dark edge
/// holds it against pale ground as the bright band holds it against dark.
const BAND: [f32; 3] = [0.35, 1.0, 0.95];
const EDGE: [f32; 3] = [0.0, 0.1, 0.14];
/// How far over the floor a ring on the ground sits, and at what height of
/// the body one in the air rings it.
const ON_FLOOR: f32 = 0.2;
/// The bright band sits this far over the dark edge under it.
const BAND_UP: f32 = 0.03;
const IN_AIR: f32 = 0.9;
/// The mesh's own ring radius: `Torus::new(0.4, 0.52)`.
const MAJOR: f32 = 0.46;

/// One seat's ring: the seat, and whether this is the bright band (else the
/// dark edge under it).
#[derive(Component, Clone, Copy)]
struct Ring(usize, bool);

pub struct RecoveryCuePlugin;

impl Plugin for RecoveryCuePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(
            PostUpdate,
            (
                draw.after(bevy::transform::TransformSystem::TransformPropagate),
                light_bodies,
            ),
        );
    }
}

fn solid(c: [f32; 3]) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgb(c[0], c[1], c[2]),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let band = meshes.add(Torus::new(0.4, 0.52));
    let edge = meshes.add(Torus::new(0.37, 0.55));
    let (bright, dark) = (materials.add(solid(BAND)), materials.add(solid(EDGE)));
    for seat in 0..MAX_PLAYERS {
        for (mesh, look, is_band) in [(&edge, &dark, false), (&band, &bright, true)] {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(look.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NoFrustumCulling,
                Ring(seat, is_band),
            ));
        }
    }
}

fn draw(
    sim: Res<crate::Sim>,
    fighters: Query<(&crate::Fighter, &GlobalTransform), Without<Ring>>,
    mut rings: Query<(&Ring, &mut Transform, &mut GlobalTransform, &mut Visibility)>,
) {
    let mut cues: [Option<(cue::Cue, Vec3)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
    for (fighter, body) in fighters.iter() {
        let p = &sim.cur.players[fighter.0];
        cues[fighter.0] = cue::of(
            p.impact_recovery(),
            p.recovery_open_for(),
            p.action.frames_left(),
        )
        .map(|c| (c, body.translation()));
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
        let up = if ring.1 { BAND_UP } else { 0.0 };
        tf.translation = at + Vec3::Y * (up + if c.in_air { IN_AIR } else { ON_FLOOR });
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
