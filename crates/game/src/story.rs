//! The menu Story choice replays the recorded attack. A direct novice
//! start (including a restart after the fall) still opens in the pit.
pub mod feed;

use crate::{Look, Playback, Sim, front, platform};
use bevy::prelude::*;
use bevy_egui::egui;
use sim::replay::Tape;

const MARCH: &str = include_str!("../../../docs/world/intro/scene/column.replay");
const MARCH_TRACK: &str = include_str!("../../../docs/world/intro/scene/column.track");
const MARCH_LINES: &str = include_str!("../../../docs/world/intro/scene/column.srt");
const RECORDING: &str = include_str!("../../../docs/world/intro/scene/bowl.replay");
const TRACK: &str = include_str!("../../../docs/world/intro/scene/bowl.track");
const LINES: &str = include_str!("../../../docs/world/intro/scene/bowl.srt");

pub fn active(sim: &Sim) -> bool {
    sim.playing.as_ref().is_some_and(|p| p.story)
}

pub fn begin(sim: &mut Sim, look: &mut Look) {
    play(sim, look, MARCH);
}

fn play(sim: &mut Sim, look: &mut Look, recording: &str) {
    match Tape::from_text(recording).and_then(|t| t.world().map(|w| (t, w))) {
        Ok((tape, w)) if w.roof_intact() => {
            let mut opts = platform::Options::default();
            opts.set("scene", "bowl");
            crate::open_world(sim, look, &opts, w);
            sim.ledger = regions::Ledger::for_tape(&tape, &sim.cur, crate::dev_mode());
            sim.playing = Some(Playback {
                tape,
                at: 0,
                story: true,
            });
            platform::log("story: recording started");
        }
        _ => {
            platform::log(
                "The opening recording is incompatible with this build. Entering the pit.",
            );
            enter_pit(sim, look);
        }
    }
}

fn approaching(sim: &Sim) -> bool {
    sim.playing
        .as_ref()
        .is_some_and(|p| p.tape.start.scene == Some(sim::replay::Scene::Approach))
}

/// Only a complete, verified march queues the second take. An invalid
/// recording should never strand a player with the wrong controls.
pub fn next(sim: &mut Sim, look: &mut Look) {
    let matched = sim
        .playing
        .as_ref()
        .is_some_and(|p| p.tape.matched(&sim.cur) == Some(true));
    if matched && approaching(sim) && sim::scene::column::arrived(&sim.cur) {
        play(sim, look, RECORDING);
        return;
    }
    if !matched || !sim.cur.into_the_pit() {
        platform::log("Opening replay diverged. Loading a fresh Recruit.");
    }
    enter_pit(sim, look);
}

pub fn enter_pit(sim: &mut Sim, look: &mut Look) {
    crate::open(sim, look, &front::settings_for(front::Pick::Play));
    if recruit_ready(sim) {
        platform::log("story: recruit ready");
    }
}

/// A solo Recruit who can play on is open: the wreck's camp memory is there,
/// the class is the Recruit's, the world is the Underfall's and the opening is
/// over. The morph is optional (owner: wake alone, offer a hand at the wreck),
/// so its presence is not asked; the page test waits for this line.
pub fn recruit_ready(sim: &Sim) -> bool {
    sim.playing.is_none()
        && sim.camp.is_some()
        && sim.cur.arena == sim::arena::ArenaId::UNDERFALL
        && sim.cur.is_present(0)
        && sim.cur.players[0].class == sim::Class::Recruit
}

pub fn eye(sim: &Sim) -> Option<(Vec3, Vec3)> {
    if !active(sim) {
        return None;
    }
    type Track = Vec<(Vec3, Vec3)>;
    static SHOTS: std::sync::OnceLock<Option<Track>> = std::sync::OnceLock::new();
    static ROAD: std::sync::OnceLock<Option<Track>> = std::sync::OnceLock::new();
    let (track, data) = if approaching(sim) {
        (&ROAD, MARCH_TRACK)
    } else {
        (&SHOTS, TRACK)
    };
    track
        .get_or_init(|| crate::parse_track(data))
        .as_ref()?
        .get(sim.cur.frame as usize)
        .copied()
}

fn millis(t: &str) -> Option<u32> {
    let mut fields = t.split([':', ',']).map(|s| s.parse::<u32>().ok());
    Some(
        ((fields.next()?? * 60 + fields.next()??) * 60 + fields.next()??) * 1000
            + fields.next()??,
    )
}

fn caption(lines: &'static str, frame: u32) -> Option<(&'static str, &'static str)> {
    let now = frame * 1000 / 60;
    lines.split("\n\n").find_map(|cue| {
        let mut lines = cue.lines().skip(1);
        let (start, end) = lines.next()?.split_once(" --> ")?;
        (millis(start)?..millis(end)?)
            .contains(&now)
            .then_some((lines.next()?, lines.next()?))
    })
}

pub fn dialogue(ctx: &egui::Context, sim: &Sim) {
    let lines = if approaching(sim) { MARCH_LINES } else { LINES };
    let screen = ctx.screen_rect();
    let k = (screen.height() / 760.)
        .min(screen.width() / 940.)
        .clamp(0.4, 1.8);
    let ink = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("story dialogue"),
    ));
    let say = |y: f32, text: &str, size: f32, colour: egui::Color32| {
        let pos = egui::pos2(screen.center().x, screen.bottom() - y * k);
        let font = egui::FontId::proportional(size * k);
        ink.text(
            pos + egui::vec2(1., 2.),
            egui::Align2::CENTER_CENTER,
            text,
            font.clone(),
            egui::Color32::BLACK,
        );
        ink.text(pos, egui::Align2::CENTER_CENTER, text, font, colour);
    };
    if let Some((who, line)) = caption(lines, sim.cur.frame) {
        let strip = egui::Rect::from_center_size(
            egui::pos2(screen.center().x, screen.bottom() - 90. * k),
            egui::vec2(660. * k, 76. * k),
        );
        ink.rect_filled(strip, 4., egui::Color32::from_black_alpha(174));
        say(106., who, 17., egui::Color32::from_rgb(246, 205, 133));
        say(77., line, 24., egui::Color32::WHITE);
    }
    say(24., "Space   ·   Skip opening", 16., egui::Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_recording_ends_at_the_playable_cut() {
        let march = Tape::from_text(MARCH).unwrap();
        assert_eq!(
            crate::parse_track(MARCH_TRACK).unwrap().len(),
            march.len() + 1
        );
        assert_eq!(caption(MARCH_LINES, 240).unwrap().0, "DACE");
        let road = march.play(&mut sim::replay::Unfed, |_, _, _| {}).unwrap();
        assert_eq!(march.matched(&road), Some(true));
        assert!(sim::scene::column::arrived(&road));
        let tape = Tape::from_text(RECORDING).unwrap();
        assert_eq!(crate::parse_track(TRACK).unwrap().len(), tape.len() + 1);
        assert_eq!(caption(LINES, 61).unwrap().0, "DACE");
        assert_eq!(caption(LINES, 3300), None);
        // Pace changes can move the axe shot. Read Maren's order when
        // the first rope actually parts, in the bowl's own time.
        let mut cut = None;
        let end = tape
            .play(&mut sim::replay::Unfed, |_, _, w| {
                if cut.is_none()
                    && w.cart
                        .irons
                        .iter()
                        .any(|i| i.state == sim::cart::IronState::Cut)
                {
                    cut = Some(w.frame);
                }
            })
            .unwrap();
        let frame = cut.expect("the crew cuts a line during the recorded attack");
        assert!(
            matches!(caption(LINES, frame), Some(("MAREN", line)) if line.starts_with("Cut the lines")),
            "Maren's cut order missing on bowl tick {frame}"
        );
        assert_eq!(tape.matched(&end), Some(true));
        assert!(end.into_the_pit());
        let opts = front::settings_for(front::Pick::Play);
        let mut pit = crate::start_world(&opts, crate::Dummy::Idle);
        assert!(crate::camp_for(&opts, &pit).is_some());
        assert!(crate::kept_for(&opts, &pit).is_some());
        assert_eq!(pit.players[0].class, sim::Class::Recruit);
        assert!(!pit.cart.there);
        let start = pit.players[0].pos;
        let walk = sim::Input::new(sim::Input::W);
        for _ in 0..60 {
            pit.advance([walk, sim::Input::default()]);
        }
        assert_ne!(pit.players[0].pos, start);
    }
}
