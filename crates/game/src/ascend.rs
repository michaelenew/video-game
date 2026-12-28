//! **A first class taken, seen** (`sim::underfall::step_up`,
//! `docs/world/systems/top-reward.md`): about a second of the class's colour
//! round the fighter. A shell that covers the body on the frame it changes, a
//! flare about it, a ring thrown out along the ground and motes climbing.
//!
//! **When** is read off the world alone: a seat that was a Novice on one look
//! and has a class on the next, a few frames later. A place loaded, a fight
//! restarted or a valley word never shows that pair (a graduate is one from
//! its first frame), and a rollback that takes the same word again finds the
//! burst already playing. Its age is the simulation's frame.
//!
//! A fixed set of meshes and materials a seat, made at startup, drawn the way
//! `impact`'s are: unlit and no light of their own, warmed by being spawned.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use bevy::transform::TransformSystem;
use sim::state::MAX_PLAYERS;

/// How long it lasts, frames.
const LIFE: u32 = 66;
/// The most frames between the two looks that still make a change seen.
const NEAR: u32 = 30;
const MOTES: usize = 18;

/// What one seat was last seen as, and what is playing round it.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Seat {
    /// The frame it was last looked at, and whether it was a Novice then.
    last: Option<(u32, bool)>,
    /// The frame the class was taken.
    taken: Option<u32>,
}

impl Seat {
    /// Look at the seat on `frame`; how old the burst round it is, if one is
    /// playing.
    pub fn look(&mut self, frame: u32, recruit: bool, graduated: bool) -> Option<u32> {
        if let Some((then, was_recruit)) = self.last {
            let took = was_recruit && graduated && frame >= then && frame - then <= NEAR;
            let playing = self.taken.is_some_and(|t| frame.abs_diff(t) < LIFE);
            if took && !playing {
                self.taken = Some(frame);
            }
        }
        self.last = Some((frame, recruit));
        let age = frame.checked_sub(self.taken?)?;
        (age < LIFE && !recruit).then_some(age)
    }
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

#[derive(Resource, Default)]
struct Seats([Seat; MAX_PLAYERS]);

pub struct AscendPlugin;

impl Plugin for AscendPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Seats>()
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
    mut seats: ResMut<Seats>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    // Whether any part was left shown by the last frame.
    mut shown: Local<bool>,
) {
    let frame = sim.cur.frame;
    // Where each seat's burst is, and how old, if one is playing.
    let mut playing: [Option<(Vec3, f32)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
    for (i, seat) in seats.0.iter_mut().enumerate() {
        let p = &sim.cur.players[i];
        let age = seat.look(frame, p.class == sim::Class::Recruit, p.kit.is_graduated());
        let Some(age) = age else { continue };
        let Some(body) = fighters.iter().find(|(f, _)| f.0 == i) else {
            continue;
        };
        playing[i] = Some((body.1.translation, age as f32 / LIFE as f32));
        let rgb = look::class::colour(p.class);
        let t = age as f32 / LIFE as f32;
        // Full on the first frame and gone by a third.
        let cover = (1.0 - (t - 0.1).max(0.0) / 0.24).clamp(0.0, 1.0);
        let fade = 1.0 - t;
        let wants = [
            tone(rgb, 0.3 * cover, 1.15, cover),
            tone(rgb, 0.0, 0.6 * (1.0 - t * 1.6).max(0.0), 1.0),
            tone(rgb, 0.0, 1.8 * fade * fade, 1.0),
            tone(rgb, 0.0, 1.6 * fade, 1.0),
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
    fn a_take_plays_once_and_a_load_plays_nothing() {
        let mut s = Seat::default();
        // A place loaded with a graduate in it: nothing.
        assert_eq!(s.look(100, false, true), None);
        assert_eq!(s.look(101, false, true), None);
        // A Novice who takes a class.
        let mut s = Seat::default();
        assert_eq!(s.look(100, true, false), None);
        assert_eq!(s.look(101, false, true), Some(0));
        assert_eq!(s.look(111, false, true), Some(10));
        // Rolled back past the word, and said again: the same burst.
        assert_eq!(s.look(99, true, false), None);
        assert_eq!(s.look(103, false, true), Some(2));
        assert_eq!(s.look(101 + LIFE, false, true), None);
        // A restart, or a word that winds the clock: nothing.
        assert_eq!(s.look(2, false, true), None);
        // A new game's Novice, then a graduate far later in one step.
        assert_eq!(s.look(3, true, false), None);
        assert_eq!(s.look(900, false, true), None);
    }
}
