//! **The Thorns** (the Blood mage's ability, `moves::blood::OF_THORNS`):
//! threads lift off the body she points at to her raised hand, she closes her
//! fist and everything stops for a beat, she turns her wrist and it goes back
//! into the wound, and thorns grow up out of the inside of the body.
//!
//! One effect (`effects::EffectKind::Thorns`) with the whole shape worked out
//! from its age. `pos` is the wound on the body, **carried with the body every
//! frame** (`state::thorns`); `home` is a metre out of the wound the way the
//! thorns come, `reach` how big the body is there, `dir` where the wound is on
//! the body in the body's own frame, and `banked` whose body it is
//! ([`Mark`]) and how it has gone.

use crate::effects::Effect;
use crate::tuning as t;

/// Whose body the wound is in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
    Fighter,
    Critter,
    /// A creature of `World::monsters`; [`Mark::part`] is the part.
    Creature,
    /// One of the Underfall's bred animals.
    Bred,
    /// The quarry's tail; [`Mark::part`] is the plate.
    Tail,
}

/// The body she marked, as `banked` keeps it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mark {
    pub body: Body,
    /// The seat, critter, creature or bred slot.
    pub slot: usize,
    pub part: usize,
}

/// `banked`: she never closed her fist on it, and the threads fall.
pub const BROKEN: i32 = 1 << 20;

impl Mark {
    pub fn code(self) -> i32 {
        let body = match self.body {
            Body::Fighter => 1,
            Body::Critter => 2,
            Body::Creature => 3,
            Body::Bred => 4,
            Body::Tail => 5,
        };
        body | (self.slot as i32 & 0xff) << 3 | (self.part as i32 & 0xff) << 11
    }

    pub fn of(code: i32) -> Option<Mark> {
        let body = match code & 7 {
            1 => Body::Fighter,
            2 => Body::Critter,
            3 => Body::Creature,
            4 => Body::Bred,
            5 => Body::Tail,
            _ => return None,
        };
        Some(Mark {
            body,
            slot: (code >> 3 & 0xff) as usize,
            part: (code >> 11 & 0xff) as usize,
        })
    }
}

/// How many quick steps the thorns burst out in.
pub const STEPS: u16 = 3;

impl Effect {
    pub fn thorn_mark(&self) -> Option<Mark> {
        Mark::of(self.banked)
    }

    /// She lost it before her fist closed.
    pub fn thorns_broken(&self) -> bool {
        self.banked & BROKEN != 0
    }

    /// The age on which her fist closes and everything stops.
    pub fn thorns_clench(&self) -> u16 {
        t::thorns_draw().max(1)
    }

    /// The age on which she turns her wrist and it goes back.
    pub fn thorns_turn(&self) -> u16 {
        self.thorns_clench().saturating_add(t::thorns_beat())
    }

    /// The age on which the first thorns are out: the blow.
    pub fn thorns_burst(&self) -> u16 {
        self.thorns_turn().saturating_add(t::thorns_back().max(1))
    }

    /// How many of the burst's steps are out at `age`: nought to [`STEPS`].
    pub fn thorns_grown(&self, age: u16) -> u16 {
        if self.thorns_broken() || age < self.thorns_burst() {
            return 0;
        }
        ((age - self.thorns_burst()) / t::thorns_step().max(1) + 1).min(STEPS)
    }

    /// The age from which they crumble.
    pub fn thorns_release(&self) -> u16 {
        self.life.saturating_sub(t::thorns_crumble())
    }
}

/// The whole of its life, fist closed or not.
pub fn life() -> u16 {
    t::thorns_draw()
        .max(1)
        .saturating_add(t::thorns_beat())
        .saturating_add(t::thorns_back().max(1))
        .saturating_add(t::thorns_stand())
        .saturating_add(t::thorns_crumble())
}
