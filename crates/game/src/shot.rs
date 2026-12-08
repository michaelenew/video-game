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
}

pub struct ShotPlugin;

impl Plugin for ShotPlugin {
    fn build(&self, app: &mut App) {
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
        if rig.frames.is_empty() && rig.idle.is_none() && rig.open.is_none() {
            return;
        }
        app.insert_resource(rig).add_systems(Last, take);
    }
}

fn take(
    mut commands: Commands,
    mut rig: ResMut<Rig>,
    count: Res<FrameCount>,
    st: Res<stream::Stream>,
    hold: Res<crate::opening::Hold>,
    mut exit: EventWriter<AppExit>,
) {
    let n = count.0;
    if let Some(at) = rig.quit_at {
        if n >= at {
            exit.write(AppExit::Success);
        }
        return;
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
        if st.is_settled() {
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
