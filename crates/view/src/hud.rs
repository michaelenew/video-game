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
    if p.kit.is_novice() {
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

/// Whether the Champion's momentum, tempo and `Hit:` pips are this fighter's
/// to see. A recruit is a Champion's body and has been taught none of it.
/// Dev mode keeps them.
pub fn champion_meters(p: &Player, dev: bool) -> bool {
    matches!(p.mechanic, Mechanic::Forms { .. }) && (dev || !p.kit.is_novice())
}

/// **The small line over the tiles**, only what is true now: something in
/// reach to take, a salve held; and the two things the old readout said that
/// no tile or bar does -- what the Blood mage's vessel holds and the weight on
/// the Bulwark's shield. In a versus match, how far a blow launches you.
pub fn line(w: &World, seat: usize, versus: bool) -> String {
    let p = &w.players[seat];
    let mut parts = Vec::new();
    if p.kit.is_novice() {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn recruit() -> World {
        let mut w = World::new();
        w.players[0].class = Class::Champion;
        w.players[0].mechanic = Class::Champion.starting_mechanic();
        w.players[0].kit = sim::salvage::Carry::novice();
        assert!(w.players[0].kit.is_novice());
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
        w.players[0].kit = sim::salvage::Carry::NONE;
        assert!(champion_meters(&w.players[0], false));
        assert_eq!(tiles(&w, 0)[3].unwrap().name, "Rush");
    }

    #[test]
    fn the_line_says_only_what_is_true() {
        assert_eq!(line(&recruit(), 0, false), "");
    }
}
