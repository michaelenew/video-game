//! **When the morph eats, and what a meal lends** (systems morph cuts X and
//! Y, `docs/world/systems/morph-x.md`, `morph-y.md`).
//!
//! The morph is kept by its player's own game, outside the `World`
//! (`crate::keep`); so is this. An [`Appetite`] is a few integers that a
//! feeding input and the frames since decide, so both machines that saw the
//! same inputs agree on it without ever having been asked to hold it.
//!
//! Two rules for *when*, one struct: [`Rule::Clock`] (X) will not eat again
//! until a while has passed, whatever was done in between; [`Rule::Blood`]
//! (Y) will not eat again until the one feeding it has hurt something.
//! Either way the first meal is free, and either way spamming easy parts
//! gets one meal and a row of refusals.
//!
//! [`Lent`] is Y's other half: a meal's virtue, lent to the fighter for a
//! while -- a hide part is a ward, anything else an edge.

use crate::breed::cross::TrophyKind;
use crate::keep::Refusal;
use crate::tuning as t;

/// Which rule says when it eats.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rule {
    /// Cut X: a stretch of time after each meal.
    Clock,
    /// Cut Y: blood drawn since each meal.
    Blood,
}

/// A morph's hunger.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Appetite {
    pub rule: Rule,
    /// The frame of the last meal; none before the first.
    pub fed_at: Option<u32>,
    /// Damage dealt to creatures since the last meal.
    pub blood: i32,
}

impl Appetite {
    pub fn new(rule: Rule) -> Appetite {
        Appetite {
            rule,
            fed_at: None,
            blood: 0,
        }
    }

    /// Would it eat on `frame`?
    pub fn hungry(&self, frame: u32) -> bool {
        match self.fed_at {
            None => true,
            Some(at) => match self.rule {
                Rule::Clock => frame.saturating_sub(at) as i64 >= t::morph_meal_gap() as i64,
                Rule::Blood => self.blood >= t::morph_blood(),
            },
        }
    }

    /// Whether it eats on `frame`: `Refusal::Eating` is the answer when not.
    pub fn ask(&self, frame: u32) -> Result<(), Refusal> {
        if self.hungry(frame) {
            Ok(())
        } else {
            Err(Refusal::Eating)
        }
    }

    /// It ate on `frame`.
    pub fn ate(&mut self, frame: u32) {
        self.fed_at = Some(frame);
        self.blood = 0;
    }

    /// The one feeding it dealt `damage` to a creature.
    pub fn bled(&mut self, damage: i32) {
        if damage > 0 {
            self.blood = self.blood.saturating_add(damage);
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
