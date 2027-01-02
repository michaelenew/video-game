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

use crate::breed::world::FirstHunt;
use crate::class::{Class, MOVERS};
use crate::salvage::Carry;
use crate::state::World;

/// Where a seat must stand for a row to hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    /// Before the hunter of the class it goes to, at Harrowgate's camp
    /// (`harrow::camp::HUNTERS`: the mark's radius, [`World::at_camp_hunter`]),
    /// **holding the first hunt's plate**: handing it over is the choice, and
    /// it is the notch too. Only that class's hunter.
    Camp,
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
        at: Where::Camp,
        keeps: Keeps::BodyAndMorph,
    }
}

/// **Every advancement there is.** The Recruit's first class, to each of the
/// movers, at Harrowgate's camp with the plate of the first hunt.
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
    /// A Recruit in the pit and a graduate on the road change class only
    /// through the advancement table. A practice start is still freely cast.
    pub fn progression_class(&self, seat: usize) -> bool {
        self.players.get(seat).is_some_and(|p| {
            p.kit.is_graduated()
                || (p.class == Class::Recruit
                    && (crate::underfall::is(self.arena) || crate::harrow::is(self.arena)))
        })
    }

    /// **Whose hunter seat `i` stands before** at Harrowgate's camp: on its
    /// feet and alive, within the radius of that hunter's mark, **holding
    /// the plate** ([`FirstHunt::HarrowPlate`]) -- and only for a seat that has
    /// a way on from a hunter (a row of the table), so a hunter has nothing to
    /// say to a seat that has stepped up already, or to one with no plate.
    pub fn at_camp_hunter(&self, i: usize) -> Option<Class> {
        let p = self.players.get(i)?;
        if p.health <= 0
            || !p.grounded
            || !ADVANCES
                .iter()
                .any(|a| a.from == p.class && a.at == Where::Camp)
            || !crate::harrow::is(self.arena)
            || self.standing_course().is_some()
            || self.bred.first_hunt != FirstHunt::HarrowPlate
        {
            return None;
        }
        crate::harrow::camp::hunter_at(p.pos.add(self.map_origin()))
    }

    /// Is seat `i` where a row's `at` holds, for `to`?
    fn is_at(&self, i: usize, at: Where, to: Class) -> bool {
        match at {
            Where::Camp => self.at_camp_hunter(i) == Some(to),
        }
    }

    /// **May seat `i` advance to `to` now**: alive and on its feet, and a row
    /// takes its class to `to` where it stands.
    pub fn may_advance(&self, i: usize, to: Class) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        p.health > 0 && p.grounded && row(p.class, to).is_some_and(|a| self.is_at(i, a.at, to))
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

    /// **Seat `i` advances to `to`** (`Destination::Become`, or X at a camp
    /// hunter: `World::taken`), or nothing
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
        // The plate handed over is the notch: the same act (`harrow::proof`).
        if a.at == Where::Camp {
            self.bred.first_hunt = FirstHunt::HarrowNotched;
        }
        // The moment itself: a flash the whole class list shares, set here
        // and nowhere else (`tuning::becoming_length`).
        self.players[i].becoming = crate::tuning::becoming_length();
        true
    }

    /// **Is seat `i` becoming**, and how far along: `(elapsed, length)` in
    /// frames, for the renderer's flash and the sound. `None` when it is not
    /// (which is always, but for the length of an advancement). The class it
    /// became is `players[i].class`. Used for nothing else.
    pub fn becoming(&self, i: usize) -> Option<(u16, u16)> {
        let left = self.players.get(i)?.becoming as u16;
        let length = crate::tuning::becoming_length() as u16;
        (left > 0).then(|| (length.saturating_sub(left), length))
    }

    /// **The one-frame cue**: the class seat `i` has just become, on the frame
    /// `advance_class` said so and on no other (what `sound::cue` reads).
    pub fn became(&self, i: usize) -> Option<Class> {
        let p = self.players.get(i)?;
        (p.becoming != 0 && p.becoming == crate::tuning::becoming_length()).then_some(p.class)
    }

    /// Has seat `i` no hands yet: the first `tuning::becoming_lock` frames.
    pub(crate) fn hands_full(&self, i: usize) -> bool {
        self.becoming(i)
            .is_some_and(|(elapsed, _)| elapsed < crate::tuning::becoming_lock() as u16)
    }
}
