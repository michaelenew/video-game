//! Playing the game's voice.
//!
//! What a thing sounds like is decided in `crates/sound`, from the
//! simulation's own numbers; this file only plays it. Each simulation tick is
//! diffed into its cues ([`sound::cues`]) as it is advanced -- inside the
//! tick loop, because one picture can carry several ticks and a rollback
//! re-advances frames -- and [`play`] turns the cues into sources at their
//! places in the arena, heard by a listener on the camera.
//!
//! **Under rollback a frame is sounded once**: the first time it is
//! simulated, and never again when it is re-simulated with the other
//! player's real inputs. A mispredicted hit therefore makes its sound; that
//! is the price every rollback game pays, and the alternative -- waiting for
//! confirmation -- would put the whole rollback window between a parry and
//! its chime. See `docs/design/sound.md`.
//!
//! Every source is rendered on the spot from its patch: a blow is a few
//! hundred milliseconds of samples, well under a millisecond to make, and a
//! fight makes a few a second. A bank, keyed by a patch's rounded numbers,
//! is the obvious next step if that ever shows in the profile.

use bevy::prelude::*;
use sound::{Cue, Cues};

/// The cues gathered by this picture's ticks, and how far they have been
/// sounded.
#[derive(Resource, Default)]
pub struct Soundscape {
    /// Cues waiting to be played, each with the frame it belongs to.
    pending: Vec<(u32, Cue)>,
    /// The newest frame whose cues have been sounded. A frame simulated
    /// again (a rollback, a rewind and a step) is not sounded again.
    sounded_to: u32,
    /// Scratch for one tick's cues, so a tick allocates nothing to say what
    /// it sounded like.
    scratch: Cues,
}

impl Soundscape {
    /// One simulation tick happened: `before` became `after`. Called from the
    /// tick loop, for every tick, predicted or not.
    pub fn observe(&mut self, before: &sim::World, after: &sim::World) {
        if after.frame <= self.sounded_to {
            return;
        }
        sound::cues(before, after, &mut self.scratch);
        for cue in self.scratch.iter() {
            self.pending.push((after.frame, *cue));
        }
    }

    /// The world was put back to an earlier frame on purpose (`[`): what
    /// comes after it is new again.
    pub fn rewound_to(&mut self, frame: u32) {
        self.sounded_to = self.sounded_to.min(frame);
        self.pending.retain(|(f, _)| *f <= frame);
    }

    /// A fresh fight from the top: nothing has sounded yet.
    pub fn restart(&mut self, frame: u32) {
        self.sounded_to = frame;
        self.pending.clear();
    }
}

/// The ears: on the camera, a head's width apart.
#[derive(Component)]
pub struct Ears;

/// Put the listener on the camera, once it exists.
pub fn setup(mut commands: Commands, cameras: Query<Entity, Added<crate::MainCamera>>) {
    for camera in &cameras {
        commands
            .entity(camera)
            .insert((SpatialListener::new(0.3), Ears));
    }
}

/// Positions are in metres and the arena is thirty of them across, with the
/// camera a dozen back from the fight. Rodio's spatial sink attenuates by
/// distance from one unit, so metres are scaled down to keep the fight
/// audible from where the camera is, and the fall-off below is the one the
/// ear gets instead.
const SPATIAL_SCALE: f32 = 0.08;

/// How loud a cue is at a distance from the ears: full to eight metres, then
/// down to a quarter at forty.
fn falloff(distance: f32) -> f32 {
    if distance <= 8.0 {
        1.0
    } else {
        (1.0 - (distance - 8.0) / 32.0 * 0.75).max(0.25)
    }
}

/// Sound the pending cues: one source each, at its place, despawned when it
/// has played.
pub fn play(
    mut commands: Commands,
    mut scape: ResMut<Soundscape>,
    mut sources: ResMut<Assets<AudioSource>>,
    settings: Res<crate::settings::Settings>,
    ears: Query<&GlobalTransform, With<Ears>>,
) {
    if scape.pending.is_empty() {
        return;
    }
    let at_ears = ears.single().map(|t| t.translation()).unwrap_or(Vec3::ZERO);
    let master = settings.volume;
    let pending = std::mem::take(&mut scape.pending);
    // Many sources in one tick (a pack, a landing on a crowd) are capped, so
    // a busy frame is loud rather than a wall.
    let mut budget = 12;
    for (frame, cue) in pending {
        scape.sounded_to = scape.sounded_to.max(frame);
        if budget == 0 || master <= 0.0 {
            continue;
        }
        budget -= 1;
        let samples = cue.patch.render();
        let bytes = sound::wav::encode(&samples);
        let handle = sources.add(AudioSource {
            bytes: bytes.into(),
        });
        let at = Vec3::new(cue.at[0], cue.at[1], cue.at[2]);
        let gain = falloff(at.distance(at_ears)) * master;
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Despawn,
                volume: bevy::audio::Volume::Linear(gain),
                spatial: true,
                spatial_scale: Some(bevy::audio::SpatialScale::new(SPATIAL_SCALE)),
                ..PlaybackSettings::DESPAWN
            },
            Transform::from_translation(at),
            GlobalTransform::from_translation(at),
        ));
    }
}

/// **The roar of a waterfall, a bed**: two looping players -- the whole roar
/// and the far one, the same noise with the top taken off -- whose volumes
/// are set each frame from [`sound::roar_bed`], and whose place is set from
/// [`sound::roar_heading`]: this only keeps them playing and turns numbers
/// into volumes and a position. The loop is rendered once (both renderings
/// from one render), the first frame the world is in a place with a fall, and
/// the handles are kept; leaving despawns the players and coming back spawns
/// them again without rendering. Volume and place are functions of the world
/// shown and the ears, nothing remembered, so a rollback does not pop it.
///
/// **It is heard from where the fall is.** The players are spatial sources
/// at a fixed [`ROAR_OFFSET`] from the ears, in the direction of the fall, so
/// the mixer pans them and, the distance never changing, adds nothing of its
/// own to the loudness: with [`ROAR_SCALE`] the emitter is under one unit
/// from the ears, where rodio's inverse-square fall-off is clamped away.
#[derive(Resource, Default)]
pub struct Roaring {
    /// The near and far renderings, once made.
    loops: Option<[Handle<AudioSource>; 2]>,
}

/// One of the bed's two players; `far` is the dull one.
#[derive(Component)]
pub struct RoarPlayer {
    far: bool,
}

/// The widest fall the loop is rendered for, metres: the great fall's.
const GREAT_FALL: f32 = 36.0;

/// How far from the ears the roar is placed, metres, toward the fall.
const ROAR_OFFSET: f32 = 2.0;

/// The mixer's metres-to-units scale for the roar: 2 m is 0.8 of a unit.
const ROAR_SCALE: f32 = 0.4;

/// **Where to put a source so the mixer pans it the way it really is.**
/// Rodio 0.20's pan is the wrong way round -- a source on the listener's left
/// comes out louder on the right (`a_roar_on_the_left_is_heard_on_the_left`
/// asks the mixer itself) -- so the roar is placed at the mirror image of its
/// direction across the listener's own left-right axis, which the mixer
/// then pans correctly. `turn` is the listener's rotation. (The one-shot
/// cues, placed at their true places, are panned backwards by the same
/// fault; they are left as they are.)
fn as_panned(turn: Quat, toward: Vec3) -> Vec3 {
    let mut local = turn.inverse() * toward;
    local.x = -local.x;
    turn * local
}

/// Keep the roar going, set its two volumes and put it toward the fall.
pub fn roar(
    mut commands: Commands,
    mut bed: ResMut<Roaring>,
    mut sources: ResMut<Assets<AudioSource>>,
    sim: Res<crate::Sim>,
    settings: Res<crate::settings::Settings>,
    ears: Query<&GlobalTransform, With<Ears>>,
    mut players: Query<(
        Entity,
        &RoarPlayer,
        Option<&mut SpatialAudioSink>,
        &mut Transform,
        &mut GlobalTransform,
    )>,
) {
    // The ears in the world's own frame: the renderer draws the map off the
    // place's origin.
    let origin = sim.cur.map_origin();
    let (turn, ears) = ears
        .single()
        .map(|t| {
            let (_, turn, at) = t.to_scale_rotation_translation();
            (turn, at)
        })
        .unwrap_or((Quat::IDENTITY, Vec3::ZERO));
    let at = [
        ears.x + origin.x.to_f32_for_render(),
        ears.y + origin.y.to_f32_for_render(),
        ears.z + origin.z.to_f32_for_render(),
    ];
    let now = sound::roar_bed(&sim.cur, at);
    if now.gain <= 0.0 {
        for (e, ..) in &players {
            commands.entity(e).despawn();
        }
        return;
    }
    // The same master volume every cue has. Held or paused, the roar goes
    // on: it is the world's sound.
    let volume = |far: bool| {
        let mix = if far { 1.0 - now.bright } else { now.bright };
        now.gain * mix * settings.volume
    };
    // Toward the fall, a fixed way off; on the sheet itself, in the ears.
    let toward = sound::roar_heading(&sim.cur, at).map_or(Vec3::ZERO, Vec3::from_array);
    let place = ears + as_panned(turn, toward) * ROAR_OFFSET;
    if players.is_empty() {
        let loops = bed.loops.get_or_insert_with(|| {
            sound::patch::roar_loops(GREAT_FALL).map(|samples| {
                sources.add(AudioSource {
                    bytes: sound::wav::encode(&samples).into(),
                })
            })
        });
        for far in [false, true] {
            commands.spawn((
                AudioPlayer::new(loops[far as usize].clone()),
                PlaybackSettings {
                    mode: bevy::audio::PlaybackMode::Loop,
                    volume: bevy::audio::Volume::Linear(volume(far)),
                    spatial: true,
                    spatial_scale: Some(bevy::audio::SpatialScale::new(ROAR_SCALE)),
                    ..PlaybackSettings::LOOP
                },
                RoarPlayer { far },
                Transform::from_translation(place),
                GlobalTransform::from_translation(place),
            ));
        }
        return;
    }
    for (_, player, sink, mut local, mut global) in &mut players {
        *local = Transform::from_translation(place);
        *global = GlobalTransform::from_translation(place);
        if let Some(mut sink) = sink {
            sink.set_volume(bevy::audio::Volume::Linear(volume(player.far)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_sounded_once() {
        let mut scape = Soundscape::default();
        let a = sim::World::with_classes([sim::Class::Champion; 2]);
        let mut b = a.clone();
        b.advance([
            sim::Input::aimed(sim::Input::SPACE, 0),
            sim::Input::default(),
        ]);
        scape.observe(&a, &b);
        let first = scape.pending.len();
        assert!(first > 0, "a jump makes a sound");
        // Played.
        for (f, _) in scape.pending.drain(..) {
            scape.sounded_to = scape.sounded_to.max(f);
        }
        // Re-simulated after a rollback: silent.
        scape.observe(&a, &b);
        assert!(scape.pending.is_empty());
        // Rewound on purpose and stepped again: heard again.
        scape.rewound_to(a.frame);
        scape.observe(&a, &b);
        assert_eq!(scape.pending.len(), first);
    }

    #[test]
    fn the_falloff_is_full_close_and_never_silent() {
        assert_eq!(falloff(2.0), 1.0);
        assert!(falloff(20.0) < 1.0 && falloff(20.0) > 0.25);
        assert_eq!(falloff(100.0), 0.25);
    }
    /// What the roar's direction depends on: a source on the listener's left
    /// must come out of the left channel. Asked of the mixer itself, with the
    /// ears and the distance the roar uses, since a pan the wrong way round
    /// would send a walker away from the goal.
    #[test]
    fn a_roar_on_the_left_is_heard_on_the_left() {
        use rodio::Source;
        use rodio::buffer::SamplesBuffer;
        let ears = (Vec3::new(-0.15, 0.0, 0.0), Vec3::new(0.15, 0.0, 0.0));
        let side = |x: f32| {
            let one = SamplesBuffer::new(1, 44_100, vec![1.0f32; 64]);
            let at = (as_panned(Quat::IDENTITY, Vec3::new(x, 0.0, -1.0).normalize())
                * ROAR_OFFSET
                * ROAR_SCALE)
                .to_array();
            let mut s = rodio::source::Spatial::new(
                one,
                at,
                (ears.0 * ROAR_SCALE).to_array(),
                (ears.1 * ROAR_SCALE).to_array(),
            );
            let (l, r) = (s.next().unwrap(), s.next().unwrap());
            let _ = s.channels();
            (l, r)
        };
        let (l, r) = side(-1.0);
        assert!(l > r, "a source on the left: left {l}, right {r}");
        let (l, r) = side(1.0);
        assert!(r > l, "a source on the right: left {l}, right {r}");
    }
}
