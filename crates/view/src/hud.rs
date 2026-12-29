//! **What the fight's HUD says**, with no engine in it: the button tiles, who
//! has meters, and the small line of what can be done here. `game` draws it.

use sim::World;
use sim::class::{Class, Mechanic};
use sim::moves;
use sim::state::Player;

/// One button's tile. An empty click has no name and no words: the tile is
/// drawn, with nothing in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tile {
    pub key: &'static str,
    pub name: &'static str,
    pub does: &'static str,
    /// False dims it: the move is held back just now.
    pub ready: bool,
}

/// Left, middle and right, as the mouse lies under the hand, then the key a
/// class must be told about.
pub fn tiles(w: &World, seat: usize) -> [Option<Tile>; 4] {
    let p = &w.players[seat];
    let keys = ["L", "M", "R"];
    let empty = |key| Tile {
        key,
        name: "",
        does: "",
        ready: true,
    };
    if p.class == Class::Recruit {
        let (name, does) = p.kit.click_words();
        return [
            Some(Tile {
                name,
                does,
                ..empty("L")
            }),
            Some(empty("M")),
            Some(empty("R")),
            None,
        ];
    }
    let clicks = moves::clicks(p.class);
    let mut out = [None; 4];
    for (i, c) in clicks.iter().enumerate() {
        let ready = match c.kind {
            Some(kind) => w.move_ready(seat, kind),
            // Raise is always there; the guard wants the shield in hand.
            None => p.class != Class::Bulwark || p.shield().is_some_and(|s| s.in_hand()),
        };
        out[i] = Some(Tile {
            key: keys[i],
            name: c.name,
            does: c.does,
            ready,
        });
    }
    out[3] = moves::key_click(p.class).map(|c| Tile {
        key: "E",
        name: c.name,
        does: c.does,
        ready: matches!(p.mechanic, Mechanic::Forms { recharge: 0, .. }),
    });
    out
}

/// **Under a quarter**: the health bar's low state.
pub fn low(health: i32, full: i32) -> bool {
    health > 0 && health.saturating_mul(4) < full
}

/// Whether the Champion's momentum, tempo and `Hit:` pips are this fighter's
/// to see. A recruit is a Champion's body and has been taught none of it.
/// Dev mode keeps them.
pub fn champion_meters(p: &Player, dev: bool) -> bool {
    matches!(p.mechanic, Mechanic::Forms { .. }) && (dev || p.class != Class::Recruit)
}

/// In Story the class arrives with graduation. A standalone fight
/// starts with that kit available. Courses keep their prescribed moves.
pub fn ability(w: &World, seat: usize) -> Option<&'static str> {
    let p = &w.players[seat];
    if w.standing_course().is_some() || (w.harrow_hunt_laid() && !p.kit.is_graduated()) {
        return None;
    }
    let kind = moves::ability(p.class)?;
    Some(moves::get(p.class, kind).name)
}

/// **The small line over the tiles**, only what is true now: something in
/// reach to take, a salve held; and the two things the old readout said that
/// no tile or bar does -- what the Blood mage's vessel holds and the weight on
/// the Bulwark's shield. In a versus match, how far a blow launches you.
pub fn line(w: &World, seat: usize, versus: bool) -> String {
    let p = &w.players[seat];
    let mut parts = Vec::new();
    if let Some(name) = ability(w, seat) {
        parts.push(format!("[1] {name}"));
    }
    if p.class == Class::Recruit {
        if let Some((_, piece)) = w.piece_within_reach(seat) {
            parts.push(format!("[X] take the {}", piece.name()));
        }
        if p.kit.salves() > 0 {
            parts.push(format!("[Z] salve \u{d7}{}", p.kit.salves()));
        }
    }
    if p.vessel != sim::state::NO_VESSEL {
        parts.push(format!("stored: {}", moves::get(p.class, p.vessel).name));
    }
    if let Mechanic::Shield(s) = p.mechanic {
        parts.push(format!("weight {}", s.weight().to_int()));
    }
    if versus {
        parts.push(format!(
            "launch \u{d7}{:.1}",
            sim::state::launch_scale(p).to_f32_for_render()
        ));
    }
    parts.join("     ")
}

/// **The dodge, told once it is needed** (the owner, 2026-12-24): the teaching
/// animal's flash has landed on a fighter who has not dodged in this game. The
/// line is up for four seconds or until they dodge, once more at the second
/// hit, and then never again. Kept by whoever draws, one for each game opened:
/// it is a line of text, and nothing in the `World` knows of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct DodgeLesson {
    dodged: bool,
    /// A hit still to be answered, while somebody else is speaking.
    due: bool,
    told: u8,
    left: u32,
    frame: u32,
}

impl DodgeLesson {
    pub const WORDS: &'static str = "[Shift] dodge";
    /// Its size at 1280 x 760, and the smallest it is let go: well over the
    /// tiles' own words, for somebody watching an animal and not the tiles.
    pub const SIZE: [f32; 2] = [32.0, 20.0];
    /// Simulated frames it is up for.
    const UP: u32 = 240;
    const TIMES: u8 = 2;

    /// One simulated frame: whether they are dodging in it, and whether the
    /// flash landed on them in it. Every frame, or a hit is missed.
    pub fn frame(&mut self, dodging: bool, landed: bool) {
        self.dodged |= dodging;
        if self.dodged {
            self.due = false;
            self.left = 0;
        } else if landed && self.left == 0 && self.told < Self::TIMES {
            self.due = true;
        }
    }

    /// One picture, of this frame: is it said in it? Not while the line is
    /// hushed, and a hit taken then is answered after.
    pub fn said(&mut self, frame: u32, hushed: bool) -> bool {
        self.left = self.left.saturating_sub(frame.saturating_sub(self.frame));
        self.frame = frame;
        if self.due && !hushed {
            self.due = false;
            self.told += 1;
            self.left = Self::UP;
        }
        self.left > 0 && !hushed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pictures that say it, one in `step` frames, with the flash landing
    /// at each of `hits`, a dodge at `dodge` and the line hushed for `hush`.
    fn told(step: u32, hits: &[u32], dodge: Option<u32>, hush: std::ops::Range<u32>) -> Vec<u32> {
        let mut lesson = DodgeLesson::default();
        let mut said = Vec::new();
        for f in 0..3_000 {
            lesson.frame(dodge == Some(f), hits.contains(&f));
            if f % step == 0 && lesson.said(f, hush.contains(&f)) {
                said.push(f);
            }
        }
        said
    }

    #[test]
    fn the_dodge_is_told_at_two_hits_and_never_again() {
        // The hits fall between pictures on a slow machine.
        for step in [1, 6] {
            let at = told(step, &[295, 895, 1_500], None, 0..0);
            let up = |f: &u32| (295..545).contains(f) || (895..1_145).contains(f);
            assert!(at.iter().all(up), "{at:?}");
            assert_eq!(at.len() as u32, 480 / step);
        }
    }

    #[test]
    fn who_has_dodged_is_not_told() {
        assert_eq!(told(1, &[300, 900], Some(100), 0..0), []);
        let at = told(1, &[300, 900], Some(350), 0..0);
        assert_eq!((at.first(), at.last()), (Some(&300), Some(&349)));
    }

    #[test]
    fn it_waits_for_whoever_is_speaking() {
        let at = told(1, &[300], None, 200..700);
        assert_eq!((at.first(), at.len()), (Some(&700), 240));
    }

    fn recruit() -> World {
        let mut w = World::new();
        w.recruited(0);
        assert_eq!(w.players[0].class, Class::Recruit);
        w
    }

    #[test]
    fn an_empty_click_is_an_empty_tile() {
        let t = tiles(&recruit(), 0);
        assert_eq!(t[0].unwrap().name, "Bare hands");
        for tile in [t[1].unwrap(), t[2].unwrap()] {
            assert_eq!((tile.name, tile.does), ("", ""));
        }
        assert_eq!(t[3], None, "a recruit has no Rush");
    }

    #[test]
    fn a_recruit_has_no_meters_and_a_champion_has() {
        let mut w = recruit();
        assert!(!champion_meters(&w.players[0], false));
        assert!(champion_meters(&w.players[0], true), "dev keeps them");
        w.players[0].class = Class::Champion;
        assert!(champion_meters(&w.players[0], false));
        assert_eq!(tiles(&w, 0)[3].unwrap().name, "Rush");
    }

    #[test]
    fn low_is_under_a_quarter_and_not_down() {
        assert!(!low(250, 1000));
        assert!(low(249, 1000));
        assert!(!low(0, 1000));
    }

    #[test]
    fn the_line_says_only_what_is_true() {
        assert_eq!(line(&recruit(), 0, false), "");
    }
}

#[test]
fn the_named_ability_is_the_move_that_starts_and_takes_time() {
    use sim::{Input, input::Travel};
    for class in [
        Class::Champion,
        Class::DualMage,
        Class::BloodMage,
        Class::ShadowReaver,
        Class::Elementalist,
    ] {
        let mut w = World::with_classes([class, Class::Bulwark]);
        for _ in 0..30 {
            w.advance([Input::default(); 2]);
        }
        assert_eq!(ability(&w, 1), None);
        let name = ability(&w, 0).unwrap();
        assert!(line(&w, 0, true).contains(&format!("[1] {name}")));
        w.advance([
            Input::default().travelling(Travel::ABILITY),
            Input::default(),
        ]);
        let kind = w.players[0].action.attack_kind().unwrap();
        assert_eq!(moves::get(class, kind).name, name);
        let started = w.players[0].action;
        w.advance([
            Input::default().travelling(Travel::ABILITY),
            Input::default(),
        ]);
        assert_ne!(w.players[0].action, started);
        assert_eq!(w.players[0].action.attack_kind(), Some(kind));
    }
    assert_eq!(ability(&World::with_classes([Class::Recruit; 2]), 0), None);
    assert_eq!(ability(&World::yard([Class::Champion; 2], 0), 0), None);
}
