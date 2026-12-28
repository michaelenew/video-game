//! **Class advancement: the one table a class changes by** (the owner,
//! 2026-12-27: "the progression is not arbitrary"; the plan is
//! `docs/world/first-hour/class-advancement.md`).
//!
//! A seat goes from one class to another in the game's own course only if a
//! row of [`ADVANCES`] says it may: it is *this* class, going to *that* one,
//! *here*, and what the body keeps is the row's. [`World::advance_class`] is the
//! only thing that does it. A subclass is one more row: from the class to its
//! subclass, where the game puts the step.
//!
//! What is not an advancement, and is stated where it stands (the sites are
//! held by `tests/advance.rs`): choosing a class before a fight, Tab and the
//! pickers (`World::recast`), joining a fight (`World::seat_join`), a hall's
//! dummy, and a Recruit's waking (`World::woken`) are starts and developer
//! tools, not progression.

use crate::class::{Class, MOVERS};
use crate::salvage::Carry;
use crate::state::World;
use crate::tuning as t;

/// Where a seat must stand for a row to hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    /// The top of the Underfall's climb, on the lid or the broken rock
    /// (`underfall::step_up::at_the_stop`).
    UnderfallStop,
}

/// What the body keeps across a row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keeps {
    /// Where it stands, which way it faces, its wins, its share of health
    /// (a change is not a heal) and its morph; what it carried (weapon,
    /// armour, salves) stays behind.
    BodyAndMorph,
}

/// One step: `from` becomes `to` at `at`, keeping `keeps`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Advance {
    pub from: Class,
    pub to: Class,
    pub at: Where,
    pub keeps: Keeps,
}

const fn first(to: Class) -> Advance {
    Advance {
        from: Class::Recruit,
        to,
        at: Where::UnderfallStop,
        keeps: Keeps::BodyAndMorph,
    }
}

/// **Every advancement there is.** The Recruit's first class, to each of the
/// movers, at the top of the climb.
pub const ADVANCES: [Advance; MOVERS.len()] = [
    first(MOVERS[0]),
    first(MOVERS[1]),
    first(MOVERS[2]),
    first(MOVERS[3]),
    first(MOVERS[4]),
];

/// The row that takes `from` to `to`, if there is one.
pub fn row(from: Class, to: Class) -> Option<&'static Advance> {
    ADVANCES.iter().find(|a| a.from == from && a.to == to)
}

impl World {
    /// Is seat `i` standing where `at` is?
    fn is_at(&self, i: usize, at: Where) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        match at {
            Where::UnderfallStop => {
                crate::underfall::is(self.arena)
                    && crate::underfall::step_up::at_the_stop(
                        p.pos.add(self.map_origin()),
                        t::salvage_top_reach(),
                    )
            }
        }
    }

    /// **May seat `i` advance to `to` now**: alive and on its feet, and a row
    /// takes its class to `to` where it stands.
    pub fn may_advance(&self, i: usize, to: Class) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        p.health > 0 && p.grounded && row(p.class, to).is_some_and(|a| self.is_at(i, a.at))
    }

    /// **May seat `i` advance to anything now**: there is a row from its
    /// class that holds where it stands. What the game asks to offer the step.
    pub fn can_advance(&self, i: usize) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        ADVANCES
            .iter()
            .any(|a| a.from == p.class && self.may_advance(i, a.to))
    }

    /// **Seat `i` advances to `to`** (`Destination::Become`), or nothing
    /// happens: no row allows it from here. The only place the game changes a
    /// class by progression. What was carried stays behind
    /// ([`Carry::GRADUATED`]); the rest is the row's `keeps`.
    pub fn advance_class(&mut self, i: usize, to: Class) -> bool {
        if !self.may_advance(i, to) {
            return false;
        }
        let Some(a) = row(self.players[i].class, to) else {
            return false;
        };
        match a.keeps {
            Keeps::BodyAndMorph => self.recast_in_place(i, to),
        }
        self.players[i].kit = Carry::GRADUATED;
        true
    }
}
