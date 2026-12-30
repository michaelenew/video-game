//! **The shot rig's render-side hooks**: pictures taken from inside the
//! game, on the render frame and the stream's state rather than on the
//! simulation's frame number.
//!
//! `SHOT_FRAME=N` stops the *simulation* at frame N, and says nothing about
//! whether the world had been drawn by then: the valley is streamed in by
//! render frames (`crate::stream`), so a picture at "frame 60" may be the
//! world still assembling. These two say it plainly:
//!
//! - `SHOT_RENDER=1,10,30 SHOT_OUT=target/p` saves `target/p_0001.png`, ...
//!   on those render frames (counted from the first one drawn), then exits.
//!   It is how "how many frames until the picture is final" is measured.
//! - `SHOT_IDLE=target/p.png` saves the first frame on which the stream has
//!   nothing left to build and the opening hold is over (and
//!   `SHOT_IDLE_EXTRA` more frames, default 8, for the pipelines the last
//!   boxes asked for), logs which frame that was, and exits. A picture taken
//!   so is a picture of the finished world, never of one assembling.
//!
//! - `SHOT_OPEN=target/p.png` saves the second frame after the opening's
//!   cover lifts (`crate::opening`): the first picture a new player sees,
//!   logged with the render frame it was.
//!
//! - `SHOT_FILM=from,to,step` stops the simulation on every `step`th frame
//!   from `from` to `to` in turn, holds each for a few pictures with the
//!   frame's number as the window's title, then goes on, and exits after the
//!   last: whoever films reads the title and grabs the screen, so a film's
//!   pictures are of the frames asked for whatever the machine's speed. Not
//!   `Screenshot`, which leaves out what egui paints (the creatures' bars,
//!   the numbers of a hit).
//!
//! - `SHOT_REC=from,to,step SHOT_OUT=target/p` films at the game's own pace
//!   however slowly it draws: every picture is `step` sixtieths of a second
//!   on from the last, and every `step`th simulation frame from `from` to `to`
//!   is saved as `target/p_00123.png`. Unlike `SHOT_FILM` the picture is
//!   never stopped, so the camera and effects move between saved frames as
//!   they do in play. These are Bevy screenshots. They omit egui, even
//!   when the native HUD is visible. Check damage numbers, HP bars and
//!   dialogue with SHOT_FILM and scripts/film-window.sh on X11.
//!
//! - `SHOT_PLACES='x,z[,y][@yaw,pitch];x,z...' SHOT_OUT=target/p` pictures
//!   **several places in one start of the game** (2026-12-27): it stands player
//!   one at each in turn, as `SHOT_AT` does (and `@yaw,pitch`, radians, turns the
//!   look there), waits `SHOT_PLACE_FRAMES` render frames (default 40, for the
//!   land to stream in and the camera to settle), saves `target/p_place1.png`,
//!   `target/p_place2.png`, ..., and exits. Use `DEMO=0`. **Not a fresh start's
//!   picture**: the second place is drawn after the first (what is drawn, the
//!   time of day), so a hand-over picture is taken from a start of its own.
//!   `scripts/places.sh` runs it.
//!
//! All are for a scripted run; neither does anything unless asked for.

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::{platform, stream};

#[derive(Resource, Default)]
struct Rig {
    frames: Vec<u32>,
    out: String,
    idle: Option<String>,
    open: Option<String>,
    lifted_for: u32,
    extra: u32,
    settled_for: u32,
    saved: bool,
    quit_at: Option<u32>,
    film: Option<(u32, u32, u32)>,
    filmed: Option<u32>,
    rec: Option<(u32, u32, u32)>,
    recorded: Option<u32>,
    /// `SHOT_PLACES`: where to stand, and the look there if one was given.
    places: Vec<(String, Option<(f32, f32)>)>,
    place_every: u32,
}

/// `x,z[,y][@yaw,pitch;...]` -> the places, each a `SHOT_AT` spec and its look.
fn places_of(list: &str) -> Vec<(String, Option<(f32, f32)>)> {
    list.split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('@') {
            Some((at, look)) => {
                let mut n = look.split(',').filter_map(|v| v.trim().parse::<f32>().ok());
                (at.to_string(), n.next().zip(n.next()))
            }
            None => (p.to_string(), None),
        })
        .collect()
}

/// A `SHOT_STAND` body as its number: `U12`, `12` a row (1 + the row); `11:3`,
/// `F11.3` a fresh body (33 + 1 + six to a seed + the index).
fn stand_of(spec: &str) -> Option<i32> {
    // `S05` is the surface table's sixth body (picks 52 to 75).
    if let Some(n) = spec.trim().strip_prefix(['S', 's']) {
        return n.parse::<i32>().ok().map(|i| 52 + i);
    }
    let s = spec.trim().trim_start_matches(['U', 'u']);
    if let Some(f) = s.strip_prefix(['F', 'f']) {
        return stand_of(&f.replace('.', ":"));
    }
    match s.split_once(':') {
        Some((seed, i)) => {
            let seed: i32 = seed.parse().ok()?;
            let i: i32 = i.parse().ok()?;
            Some(34 + (seed - 11) / 11 * 6 + i)
        }
        None => s.parse::<i32>().ok().map(|r| r + 1),
    }
}

pub struct ShotPlugin;

impl Plugin for ShotPlugin {
    fn build(&self, app: &mut App) {
        // `SHOT_BASE=1` is the build before the slope work (2026-12-12): the
        // slope band, the camera's floor behind and the one slope limit off,
        // for a before picture from the same tree. A picture's hook only, as `SHOT_AT` is.
        if platform::env("SHOT_BASE").is_some() {
            sim::oven::set_scalar(sim::oven::Scalar::SlopeBand, 0);
            sim::oven::set_scalar(sim::oven::Scalar::SlopeRound, 0);
            sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
            sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
            sim::oven::set_view(sim::oven::ViewKnob::EyeRiseShare, 0);
        }
        // **`SHOT_STAND=<body>`** stands a body of the generator's in the first
        // hunt's quarry's place (`SHOT_STAND1..3` the small ones'), still, for
        // pictures: `U12` or `12` a baked row, `11:3` or `F11.3` a fresh body
        // (seed 11, 22 or 33, index 0 to 5). `SHOT_STAND_LEN=5` brings it to
        // that many metres. See `scripts/stand-line-up.sh`.
        for (name, knob) in [
            ("SHOT_STAND", sim::oven::Scalar::BredStand),
            ("SHOT_STAND1", sim::oven::Scalar::BredStand1),
            ("SHOT_STAND2", sim::oven::Scalar::BredStand2),
            ("SHOT_STAND3", sim::oven::Scalar::BredStand3),
        ] {
            if let Some(n) = platform::env(name).and_then(|v| stand_of(&v)) {
                sim::oven::set_scalar(knob, n);
            }
        }
        // `SHOT_FLESH=0` draws the plan's boxes, with no flesh (the picture before flesh).
        if let Some(n) = platform::env_parsed::<i32>("SHOT_FLESH") {
            sim::oven::set_scalar(sim::oven::Scalar::BredFlesh, n);
        }
        // `SHOT_NOSE_HORN=1` gives a collared body a third horn, on the nose.
        if let Some(n) = platform::env_parsed::<i32>("SHOT_NOSE_HORN") {
            sim::oven::set_scalar(sim::oven::Scalar::BredNoseHorn, n);
        }
        // `SHOT_COLLAR_LEAN=139` (thousandths of a turn) and `SHOT_COLLAR_ROOT=800`
        // (thousandths): a collar leaned back and rooted at the skull, for pictures.
        if let Some(n) = platform::env_parsed::<i32>("SHOT_COLLAR_LEAN") {
            sim::oven::set_scalar(sim::oven::Scalar::BredCollarLean, n * 65536 / 1000);
        }
        if let Some(n) = platform::env_parsed::<i32>("SHOT_COLLAR_ROOT") {
            sim::oven::set_scalar(sim::oven::Scalar::BredCollarRoot, n * 65536 / 1000);
        }
        // `SHOT_COLLAR=0` is the frill swept back into fans (the before picture).
        if let Some(n) = platform::env_parsed::<i32>("SHOT_COLLAR") {
            sim::oven::set_scalar(sim::oven::Scalar::BredCollar, n);
        }
        if let Some(n) = platform::env_parsed::<i32>("SHOT_STAND_LEN") {
            sim::oven::set_scalar(sim::oven::Scalar::BredStandLength, n);
        }
        // `SHOT_NOWATER=1` is the build before the water (2026-12-20): no
        // slowing and no swimming, whatever the depth, for a before picture
        // from the same tree.
        if platform::env("SHOT_NOWATER").is_some() {
            sim::oven::set_scalar(sim::oven::Scalar::WaterKnee, i32::MAX);
            sim::oven::set_scalar(sim::oven::Scalar::WaterWaist, i32::MAX);
            sim::oven::set_scalar(sim::oven::Scalar::WaterSwimFrom, i32::MAX);
            sim::oven::set_scalar(sim::oven::Scalar::WaterSwimSpeed, 1 << 16);
            sim::oven::set_scalar(sim::oven::Scalar::WaterWaistSlow, 1 << 16);
        }
        // `SHOT_SHARE=0.25` sets how much of the eye's distance a rise may be
        // (2026-12-15), for pictures of one value against another.
        if let Some(share) = platform::env_parsed::<f32>("SHOT_SHARE") {
            sim::oven::set_view(
                sim::oven::ViewKnob::EyeRiseShare,
                (share * 65536.0).round() as i32,
            );
        }
        let mut rig = Rig {
            out: platform::env("SHOT_OUT").unwrap_or_else(|| "target/shot".into()),
            idle: platform::env("SHOT_IDLE"),
            open: platform::env("SHOT_OPEN"),
            extra: platform::env_parsed("SHOT_IDLE_EXTRA").unwrap_or(8),
            ..Rig::default()
        };
        if let Some(list) = platform::env("SHOT_RENDER") {
            rig.frames = list
                .split(',')
                .filter_map(|n| n.trim().parse().ok())
                .collect();
        }
        if let Some(list) = platform::env("SHOT_PLACES") {
            rig.places = places_of(&list);
            rig.place_every = platform::env_parsed("SHOT_PLACE_FRAMES")
                .unwrap_or(40)
                .max(2);
        }
        if let Some(spec) = platform::env("SHOT_FILM") {
            let mut n = spec.split(',').map(|x| x.trim().parse::<u32>().ok());
            if let (Some(Some(from)), Some(Some(to))) = (n.next(), n.next()) {
                rig.film = Some((from, to, n.next().flatten().unwrap_or(1).max(1)));
            }
        }
        if let Some(spec) = platform::env("SHOT_REC") {
            let mut n = spec.split(',').map(|x| x.trim().parse::<u32>().ok());
            if let (Some(Some(from)), Some(Some(to))) = (n.next(), n.next()) {
                rig.rec = Some((from, to, n.next().flatten().unwrap_or(1).max(1)));
                // As many frames a picture as are skipped, so none is drawn
                // to be thrown away.
                let step = rig.rec.map_or(1, |r| u64::from(r.2));
                app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    std::time::Duration::from_nanos(16_666_667 * step),
                ));
            }
        }
        if rig.frames.is_empty()
            && rig.idle.is_none()
            && rig.open.is_none()
            && rig.film.is_none()
            && rig.rec.is_none()
            && rig.places.is_empty()
        {
            return;
        }
        app.insert_resource(rig).add_systems(Last, take);
    }
}

/// Pictures a filmed frame is held for: long enough to be grabbed from
/// outside on a renderer drawing a few a second.
const FILM_HOLD: u32 = 10;

#[allow(clippy::too_many_arguments)] // a Bevy system
fn take(
    mut window: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
    mut commands: Commands,
    mut rig: ResMut<Rig>,
    count: Res<FrameCount>,
    st: Res<stream::Stream>,
    hold: Res<crate::opening::Hold>,
    mut sim: ResMut<crate::Sim>,
    mut look: ResMut<crate::Look>,
    mut exit: EventWriter<AppExit>,
) {
    let n = count.0;
    if let Some(at) = rig.quit_at {
        if n >= at {
            exit.write(AppExit::Success);
        }
        return;
    }
    if let Some((from, to, step)) = rig.film {
        let want = *rig.filmed.get_or_insert(from);
        if sim.cur.frame < want {
            sim.stop_at = Some(want);
        } else {
            rig.lifted_for += 1;
            if rig.lifted_for == 2
                && let Ok(mut w) = window.single_mut()
            {
                w.title = format!("Arena film {want}");
                platform::log(&format!("shot: film {want}"));
            }
            if rig.lifted_for >= FILM_HOLD {
                rig.lifted_for = 0;
                if want + step > to {
                    exit.write(AppExit::Success);
                } else {
                    rig.filmed = Some(want + step);
                    sim.stop_at = Some(want + step);
                    sim.paused = false;
                }
            }
        }
    }
    if let Some((from, to, step)) = rig.rec {
        let frame = sim.cur.frame;
        if frame >= from && rig.recorded.is_none_or(|last| frame >= last + step) {
            rig.recorded = Some(frame);
            let path = format!("{}_{frame:05}.png", rig.out);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
        if frame >= to {
            rig.quit_at = Some(n + 40);
        }
    }
    // Several places in one start: stood on the first at render frame 1, and a
    // picture `place_every` frames on; the next place the frame after that, so
    // the picture never holds a place half-moved to.
    if !rig.places.is_empty() {
        let every = rig.place_every;
        let k = (n.saturating_sub(1) / every) as usize;
        if n >= 1 && (n - 1) % every == 0 && k < rig.places.len() {
            let (spec, at) = rig.places[k].clone();
            crate::shot_at_seat(&mut sim.cur, 0, &spec);
            if let Some((yaw, pitch)) = at {
                (look.yaw, look.pitch) = (yaw, pitch);
            }
        }
        if n >= every && n % every == 0 {
            let k = (n / every) as usize;
            if k <= rig.places.len() {
                let path = format!("{}_place{k}.png", rig.out);
                platform::log(&format!("shot: place {k} at render frame {n}"));
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path));
                if k == rig.places.len() {
                    rig.quit_at = Some(n + 20);
                }
            }
        }
    }
    if rig.frames.contains(&n) {
        let path = format!("{}_{n:04}.png", rig.out);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        if rig.frames.iter().all(|&f| f <= n) && rig.idle.is_none() {
            rig.quit_at = Some(n + 20);
        }
    }
    if let Some(path) = rig.open.clone() {
        if hold.lifted() {
            rig.lifted_for += 1;
            if rig.lifted_for == 3 {
                platform::log(&format!(
                    "shot: first presented frame is render frame {}",
                    n - 2
                ));
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path));
                rig.quit_at = Some(n + 20);
            }
        }
    }
    if let Some(path) = rig.idle.clone() {
        // "Nothing left to build" is true before the world has begun to be
        // built, which gave a black frame at the default extra: on a map
        // the opening's cover has to have lifted as well, as the page says.
        let opened = !sim.cur.valley.on || hold.lifted();
        if st.is_settled() && opened {
            rig.settled_for += 1;
        } else {
            rig.settled_for = 0;
        }
        if !rig.saved && rig.settled_for > rig.extra {
            rig.saved = true;
            platform::log(&format!("shot: stream idle at render frame {n}"));
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            rig.quit_at = Some(n + 20);
        }
    }
}
