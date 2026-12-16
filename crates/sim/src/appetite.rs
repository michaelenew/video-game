//! **When the morph eats, and what a meal lends** (systems morph cut Z,
//! `docs/world/systems/morph-z.md`).
//!
//! The morph is kept by its player's own game, outside the `World`
//! (`crate::keep`); so is this. An [`Appetite`] is a few integers that a
//! feeding input and the blows struck since decide, so both machines that saw
//! the same inputs agree on it without ever having been asked to hold it.
//!
//! The rule is one: **the morph eats again only after the hunt.** The first
//! meal is free; after it, it will not eat until the one feeding it has dealt
//! `MorphBlood` blows have landed on creatures (what counts as a blow is the
//! game's: `play::morph`). Waiting buys nothing and ten easy parts are one
//! meal and a hunt. What makes the rule legible is that the hunger is
//! readable *on the way*: [`Appetite::step`] says how far up it is, in
//! `MorphSteps` steps, so a refusal can say "not yet, and this far" and a
//! blow that lands can say "it stirred".
//!
//! [`Lent`] is the other half: a meal's virtue, lent to the fighter for a
//! while -- a hide part is a ward, anything else an edge.

use crate::breed::cross::TrophyKind;
use crate::keep::Refusal;
use crate::tuning as t;

/// A morph's hunger.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Appetite {
    /// Whether it has eaten at all; the first meal is free.
    pub fed: bool,
    /// Blows landed on creatures since the last meal (what the game feeds
    /// [`Appetite::bled`]: one for a blow, not a hit point).
    pub blood: i32,
}

impl Default for Appetite {
    fn default() -> Appetite {
        Appetite::new()
    }
}

impl Appetite {
    pub fn new() -> Appetite {
        Appetite {
            fed: false,
            blood: 0,
        }
    }

    /// Would it eat now?
    pub fn hungry(&self) -> bool {
        !self.fed || self.blood >= t::morph_blood()
    }

    /// How far up its hunger is: `0` just after a meal, `MorphSteps` when it
    /// will eat. The same number whether it is read in `obs` or in a reply.
    pub fn step(&self) -> i32 {
        let n = t::morph_steps().max(1);
        if self.hungry() {
            return n;
        }
        (self.blood.max(0) as i64 * n as i64 / t::morph_blood().max(1) as i64) as i32
    }

    /// Whether it eats: `Refusal::Eating` is the answer when not (it is full,
    /// not wary of the part: no part is refused for what it is).
    pub fn ask(&self) -> Result<(), Refusal> {
        if self.hungry() {
            Ok(())
        } else {
            Err(Refusal::Eating)
        }
    }

    /// It ate.
    pub fn ate(&mut self) {
        self.fed = true;
        self.blood = 0;
    }

    /// The one feeding it landed `blows` on creatures.
    pub fn bled(&mut self, blows: i32) {
        if blows > 0 {
            self.blood = self.blood.saturating_add(blows);
        }
    }
}

/// What a meal lends the fighter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Virtue {
    /// A hide: turns a share of every hit taken.
    Ward,
    /// A weapon of the body: a share more of every blow landed.
    Edge,
}

/// The virtue of a trophy: what kind of part it is.
pub fn virtue_of(kind: TrophyKind) -> Virtue {
    match kind {
        TrophyKind::Feather
        | TrophyKind::Plate
        | TrophyKind::Shell
        | TrophyKind::Pelt
        | TrophyKind::Chitin
        | TrophyKind::Quill => Virtue::Ward,
        TrophyKind::Horn
        | TrophyKind::Fang
        | TrophyKind::Beak
        | TrophyKind::Claw
        | TrophyKind::Hoof
        | TrophyKind::Talon
        | TrophyKind::TailTip
        | TrophyKind::Sac
        | TrophyKind::Tooth => Virtue::Edge,
    }
}

/// A virtue in force, until a frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lent {
    pub virtue: Virtue,
    pub until: u32,
}

impl Lent {
    /// What a trophy eaten on `frame` lends.
    pub fn of(kind: TrophyKind, frame: u32) -> Lent {
        Lent {
            virtue: virtue_of(kind),
            until: frame.saturating_add(t::morph_virtue().max(0) as u32),
        }
    }

    pub fn holds(&self, frame: u32) -> bool {
        frame < self.until
    }

    /// Frames left.
    pub fn left(&self, frame: u32) -> u32 {
        self.until.saturating_sub(frame)
    }

    /// Of a hit of `taken`, how much is turned, if this is a ward in force.
    pub fn turned(&self, frame: u32, taken: i32) -> i32 {
        if self.virtue == Virtue::Ward && self.holds(frame) && taken > 0 {
            taken * t::morph_ward() / 100
        } else {
            0
        }
    }

    /// Of a blow of `dealt`, how much more lands, if this is an edge in force.
    pub fn extra(&self, frame: u32, dealt: i32) -> i32 {
        if self.virtue == Virtue::Edge && self.holds(frame) && dealt > 0 {
            dealt * t::morph_edge() / 100
        } else {
            0
        }
    }
}
