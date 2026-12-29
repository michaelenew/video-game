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
//! Event patches render on demand. The long beds for the waterfall and
//! fracturing earth are prepared during loading to keep impacts responsive.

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
    /// Where things went into water, for `crate::splash` to draw: taken from
    /// the same cues, so a crossing is drawn exactly as often as it is heard.
    pub marks: view::splash::Marks,
}

impl Soundscape {
    /// One simulation tick happened: `before` became `after`. Called from the
    /// tick loop, for every tick, predicted or not.
    pub fn observe(&mut self, before: &sim::World, after: &sim::World) {
        // A clock wound back is a fight begun again.
        if after.frame < before.frame {
            self.marks.clear();
        }
        if after.frame <= self.sounded_to {
            return;
        }
        for seat in 0..sim::state::MAX_PLAYERS {
            if let Some(entry) = view::splash::hand_entry(before, after, seat) {
                self.marks.add(entry);
            }
            if let Some(ring) = view::splash::stirred(before, after, seat) {
                self.marks.add(ring);
            }
        }
        sound::cues(before, after, &mut self.scratch);
        for cue in self.scratch.iter() {
            self.pending.push((after.frame, *cue));
            if let Some(mark) = mark(after, cue) {
                self.marks.add(mark);
            }
        }
    }

    /// A sound this game has seen for itself on `frame` (its own morph's
    /// meals and refusals, which no world transition holds): what it sounds
    /// like is still `sound::cue`'s.
    pub fn say(&mut self, frame: u32, patch: sound::patch::Patch, at: Vec3) {
        self.pending.push((
            frame,
            Cue {
                patch,
                at: [at.x, at.y, at.z],
            },
        ));
    }

    /// The world was put back to an earlier frame on purpose (`[`): what
    /// comes after it is new again.
    pub fn rewound_to(&mut self, frame: u32) {
        self.sounded_to = self.sounded_to.min(frame);
        self.pending.retain(|(f, _)| *f <= frame);
        self.marks.rewound_to(frame);
    }

    /// A fresh fight from the top: nothing has sounded yet.
    pub fn restart(&mut self, frame: u32) {
        self.sounded_to = frame;
        self.pending.clear();
        self.marks.clear();
    }
}

/// A splash's cue as the mark the picture keeps, in the map's coordinates.
fn mark(world: &sim::World, cue: &Cue) -> Option<view::splash::Mark> {
    use sound::patch::{Patch, SplashKind};
    let Patch::Splash(s) = cue.patch else {
        return None;
    };
    let o = world.map_origin();
    let o = [o.x, o.y, o.z].map(|v| v.to_f32_for_render());
    let at = [cue.at[0] + o[0], cue.at[1] + o[1], cue.at[2] + o[2]];
    Some(view::splash::Mark {
        kind: match s.kind {
            SplashKind::Shot => view::splash::Kind::Shot,
            SplashKind::Spent => view::splash::Kind::Spent,
            SplashKind::Dive => view::splash::Kind::Dive,
        },
        born: world.frame,
        at,
        surface: at[1] + s.depth,
        travel: s.travel,
    })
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

// Foley has its own material-dependent distance curve, including sources
// beyond arena scale. Avoid a second inverse-square loss inside the bowl.
const OUTDOOR_SCALE: f32 = 0.006;

/// Sound the pending cues: one source each, at its place, despawned when it
/// has played.
pub fn play(
    mut commands: Commands,
    mut scape: ResMut<Soundscape>,
    mut sources: ResMut<Assets<AudioSource>>,
    settings: Res<crate::settings::Settings>,
    ears: Query<&GlobalTransform, (With<Ears>, Without<RoarPlayer>)>,
) {
    if scape.pending.is_empty() {
        return;
    }
    let (turn, at_ears) = listener(&ears);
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
        let gain = cue.gain(at.distance(at_ears)) * master;
        let scale = if matches!(cue.patch, sound::Patch::Foley(_)) {
            OUTDOOR_SCALE
        } else {
            SPATIAL_SCALE
        };
        let at = at_ears + as_panned(turn, at - at_ears);
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Despawn,
                volume: bevy::audio::Volume::Linear(gain),
                spatial: true,
                spatial_scale: Some(bevy::audio::SpatialScale::new(scale)),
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

/// The listener's rotation and place; no turn, at the origin, if there is
/// none yet.
fn listener(ears: &Query<&GlobalTransform, (With<Ears>, Without<RoarPlayer>)>) -> (Quat, Vec3) {
    ears.single()
        .map(|t| {
            let (_, turn, at) = t.to_scale_rotation_translation();
            (turn, at)
        })
        .unwrap_or((Quat::IDENTITY, Vec3::ZERO))
}

/// **Where to put a source so the mixer pans it the way it really is.**
/// Rodio 0.20.1's `Spatial` gives the *farther* ear the larger gain, so a
/// source on the listener's left comes out louder on the right. This mirrors
/// a direction across the listener's own left-right axis, which the mixer
/// then pans correctly; distance is unchanged, so no loudness moves. Every
/// spatial source in the game goes through it, the one-shot cues and the
/// roar alike. `turn` is the listener's rotation.
///
/// **If a later rodio fixes its ears, `every_source_is_heard_on_its_own_side`
/// fails -- that is the signal to delete this mirror** (and make
/// `as_panned` the identity), not to fix the test.
fn as_panned(turn: Quat, toward: Vec3) -> Vec3 {
    let mut local = turn.inverse() * toward;
    local.x = -local.x;
    turn * local
}

/// Render the roar's two loops into the sound assets, if they are not
/// already.
fn render_roar(bed: &mut Roaring, sources: &mut Assets<AudioSource>) {
    bed.loops.get_or_insert_with(|| {
        sound::patch::roar_loops(GREAT_FALL).map(|samples| {
            sources.add(AudioSource {
                bytes: sound::wav::encode(&samples).into(),
            })
        })
    });
}

/// **Render the roar while the game loads**, beside the other startup work,
/// so no frame of a fight pays for it (about 50 ms, on the desktop and the
/// browser alike). Not done for a muted game: [`roar`] makes it if the volume
/// comes up.
pub fn prepare_roar(
    mut bed: ResMut<Roaring>,
    mut sources: ResMut<Assets<AudioSource>>,
    settings: Res<crate::settings::Settings>,
) {
    if settings.volume > 0.0 {
        sound::foley::prepare();
        render_roar(&mut bed, &mut sources);
    }
}

/// Keep the roar going, set its two volumes and put it toward the fall.
pub fn roar(
    mut commands: Commands,
    mut bed: ResMut<Roaring>,
    mut sources: ResMut<Assets<AudioSource>>,
    sim: Res<crate::Sim>,
    settings: Res<crate::settings::Settings>,
    ears: Query<&GlobalTransform, (With<Ears>, Without<RoarPlayer>)>,
    mut players: Query<(
        Entity,
        &RoarPlayer,
        Option<&mut SpatialAudioSink>,
        &mut Transform,
        &mut GlobalTransform,
    )>,
) {
    // The ears in the world's own frame. The renderer draws the map off the
    // place's origin; for the Underfall that origin is zero today, so this
    // shift changes nothing there, and it keeps the roar right if a place
    // with a fall is ever put elsewhere on a map.
    let origin = sim.cur.map_origin();
    let (turn, ears) = listener(&ears);
    let at = [
        ears.x + origin.x.to_f32_for_render(),
        ears.y + origin.y.to_f32_for_render(),
        ears.z + origin.z.to_f32_for_render(),
    ];
    let now = sound::roar_bed(&sim.cur, at);
    // Muted, as the one-shot cues are: nothing is rendered or spawned.
    if now.gain <= 0.0 || settings.volume <= 0.0 {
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
        render_roar(&mut bed, &mut sources);
        let Some(loops) = bed.loops.as_ref() else {
            return;
        };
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
        use sound::cue::falloff;
        assert_eq!(falloff(2.0), 1.0);
        assert!(falloff(20.0) < 1.0 && falloff(20.0) > 0.25);
        assert_eq!(falloff(100.0), 0.25);
    }
    /// Which channel a source comes out of, asked of the mixer itself
    /// (`rodio::source::Spatial`, what Bevy's spatial sink is), for the
    /// roar's place and for a one-shot cue's, with the listener facing
    /// straight on and turned a quarter. **Rodio 0.20.1 gives the farther ear
    /// the larger gain**; `as_panned` mirrors that. If this fails after a
    /// rodio bump, the mixer was fixed: remove the mirror.
    #[test]
    fn every_source_is_heard_on_its_own_side() {
        use rodio::buffer::SamplesBuffer;
        let ears = (Vec3::new(-0.15, 0.0, 0.0), Vec3::new(0.15, 0.0, 0.0));
        // The channels a source at `toward` (relative to a listener turned
        // by `turn`), `metres` away, comes out of at `scale`.
        let heard = |turn: Quat, toward: Vec3, metres: f32, scale: f32| {
            let one = SamplesBuffer::new(1, 44_100, vec![1.0f32; 64]);
            let at = as_panned(turn, toward.normalize()) * metres;
            let ear = |e: Vec3| (turn * e * scale).to_array();
            let mut s =
                rodio::source::Spatial::new(one, (at * scale).to_array(), ear(ears.0), ear(ears.1));
            (s.next().unwrap(), s.next().unwrap())
        };
        for turn in [
            Quat::IDENTITY,
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        ] {
            // The listener's left and right, in the world.
            let (left, right) = (
                turn * Vec3::new(-1.0, 0.0, -1.0),
                turn * Vec3::new(1.0, 0.0, -1.0),
            );
            for (metres, scale) in [
                (ROAR_OFFSET, ROAR_SCALE),
                (12.0, SPATIAL_SCALE),
                (30.0, SPATIAL_SCALE),
                (80., OUTDOOR_SCALE),
            ] {
                let (l, r) = heard(turn, left, metres, scale);
                assert!(l > r, "on the left at {metres} m: left {l}, right {r}");
                let (l, r) = heard(turn, right, metres, scale);
                assert!(r > l, "on the right at {metres} m: left {l}, right {r}");
            }
        }
    }
}
