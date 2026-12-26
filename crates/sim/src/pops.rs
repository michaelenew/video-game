//! **The Reaver's marks popping** (2026-12-26, the owner: "The reaver's marks
//! need to pop in sequence, one number each in very rapid succession to give
//! that waterfall effect, and the 5th needs to be a ! Number to show it's
//! special, needs to do more damage than the others").
//!
//! A finisher that spends marks lands its own blow at its own worth, and the
//! marks pop after it, one at a time, `tuning::mark_pop_gap` frames apart.
//!
//! **A mark is a small fixed number, the same each time** (the owner,
//! 2026-12-26: "Make marks a small fixed number, same each time. The popped
//! marks will power abilities, and I don't want to overburden the mechanic
//! right now or over-incentivize going for the most damaging finisher every
//! time"): `tuning::mark_pop_worth`, whatever blow spent it, and
//! `tuning::mark_pop_fifth` for the fifth of a cash-in, which is
//! [`Pop::special`]. Nothing of the blow's own damage is in it. A pop meets
//! the body as any damage does -- a creature takes the Reaver's worth on a
//! creature (`tuning::creature_worth`), a ward or armour its share -- and not
//! the part it was spent on, so the number differs between bodies and never
//! between pops or finishers on one.
//!
//! **Each pop is an event of its own**: on the frame it lands, `World::pops`
//! says whose it is ([`Pop::by`]), on whom ([`Pop::on`]) and which mark
//! ([`Pop::popped`]). "A popped mark powers an ability" can hang on that;
//! nothing does yet.
//!
//! # A pop is not a blow. This is the one place that says so
//!
//! A pop takes health and does nothing else: no hitstun, no freeze, no
//! strain, poise or flinch on a creature, no waking, no meter, no leech, no
//! momentum lost, no landed hit. Everything a cash-in does to a body besides
//! its health -- the stagger, the freeze, a creature's flinch, a leg broken --
//! is done by the finisher's own blow, at the size of the whole cash-in. A
//! fighter takes a pop through `Player::wound` (a ward or armour turns its
//! share), a creature through `Monster::take_extra`, and nothing else in the
//! game may apply one.
//!
//! The marks were spent when the blow landed, so the pops land whatever the
//! body does after: a guard, a dodge or an untouchable frame does not stop
//! them. On a body already dead they take nothing and are still counted out,
//! to be shown. The damage is the Reaver's in `by`.
//!
//! Critters and the dozen never carry marks, so there is nothing of theirs
//! here.

use crate::class::Class;
use crate::shadow;
use crate::state::{MAX_PLAYERS, World};
use crate::tuning as t;

/// Cash-ins that can be popping at once. A blow that catches two bodies, or
/// two Reavers on one, each take their own place; they are gone in a third of
/// a second. A fifth while four are popping takes its marks in its one blow.
pub const MAX_POPS: usize = 4;

/// One cash-in's marks, on their way out. Four bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pop {
    /// The Reaver's seat in the low half, and the body in the high: a seat,
    /// or [`MAX_PLAYERS`] and a creature's slot.
    who: u8,
    /// The lowest mark spent in the low half and the highest in the high,
    /// counted from one. Nought is an empty place.
    span: u8,
    /// The mark that pops next; past the last on the frame the last one did.
    next: u8,
    /// Frames until it does.
    clock: u8,
}

impl Pop {
    /// The marks `marks` less the `kept` of them, for Reaver `by` on body
    /// `on`. `None` when no mark is spent.
    pub fn new(by: usize, on: usize, marks: u8, kept: u8) -> Option<Pop> {
        let marks = marks.min(15);
        (kept < marks).then(|| Pop {
            who: by as u8 | (on as u8) << 4,
            span: (kept + 1) | marks << 4,
            next: kept + 1,
            // One over the gap: it is stepped on the frame it is made.
            clock: (t::mark_pop_gap() + 1).min(u8::MAX as u16) as u8,
        })
    }

    /// The Reaver's seat.
    pub fn by(&self) -> usize {
        usize::from(self.who & 15)
    }

    /// The body it is popping on.
    pub fn on(&self) -> usize {
        usize::from(self.who >> 4)
    }

    /// The lowest mark this cash-in spent, for counting a pop's place in it.
    pub fn first(&self) -> u8 {
        self.span & 15
    }

    fn last(&self) -> u8 {
        self.span >> 4
    }

    pub(crate) fn hash_into(&self, mut put: impl FnMut(u32)) {
        put(u32::from_le_bytes([
            self.who, self.span, self.next, self.clock,
        ]));
    }

    pub fn empty(&self) -> bool {
        self.span == 0
    }

    /// Whether there is a mark still to pop.
    pub fn pending(&self) -> bool {
        !self.empty() && self.next <= self.last()
    }

    /// Before the body has had its say: what the mark is worth.
    fn raw(&self, k: u8) -> i32 {
        if k < self.first() || k > self.last() {
            0
        } else if self.special(k) {
            t::mark_pop_fifth()
        } else {
            t::mark_pop_worth()
        }
    }

    /// What mark `k`'s pop is worth on the body it is on.
    pub fn worth(&self, k: u8) -> i32 {
        let raw = self.raw(k);
        if raw > 0 && self.on() >= MAX_PLAYERS {
            t::creature_worth(Class::ShadowReaver, raw)
        } else {
            raw
        }
    }

    /// Every pop of this cash-in together, on its body.
    pub fn total(&self) -> i32 {
        (self.first()..=self.last()).map(|k| self.worth(k)).sum()
    }

    /// The same before the body's say: what a blow with no place to pop them
    /// from takes with it.
    pub fn raw_total(&self) -> i32 {
        (self.first()..=self.last()).map(|k| self.raw(k)).sum()
    }

    /// **Is mark `k`'s a special number**: the fifth of the marks this
    /// cash-in spends -- as many as a full tally holds.
    pub fn special(&self, k: u8) -> bool {
        k >= self.first() && shadow::full_tally(k - self.first() + 1)
    }

    /// The mark that popped on the frame just stepped, if one did.
    pub fn popped(&self) -> Option<u8> {
        let gap = t::mark_pop_gap();
        (!self.empty() && self.next > self.first() && u16::from(self.clock) == gap)
            .then(|| self.next - 1)
    }
}

impl World {
    /// **Is there a place for another cash-in**, with `queued` already on
    /// their way to one? With none, the blow takes its marks whole, as it did
    /// before there were pops: nothing is held back and nothing is cut short.
    pub(crate) fn room_to_pop(&self, queued: usize) -> bool {
        self.pops.iter().filter(|p| !p.pending()).count() > queued
    }

    /// Set a cash-in popping, in a place [`World::room_to_pop`] found.
    pub(crate) fn set_popping(&mut self, pop: Pop) {
        if let Some(free) = self.pops.iter_mut().find(|p| !p.pending()) {
            *free = pop;
        }
    }

    /// Run every cash-in's clock one frame: the one place a pop is dealt.
    pub(crate) fn step_pops(&mut self) {
        for i in 0..MAX_POPS {
            if !self.pops[i].pending() {
                self.pops[i] = Pop::default();
                continue;
            }
            self.pops[i].clock = self.pops[i].clock.saturating_sub(1);
            if self.pops[i].clock == 0 {
                self.pop_one(i);
                self.pops[i].clock = t::mark_pop_gap().min(u8::MAX as u16) as u8;
            }
        }
    }

    fn pop_one(&mut self, at: usize) {
        let pop = self.pops[at];
        let worth = pop.worth(pop.next);
        self.pops[at].next += 1;
        let on = pop.on();
        if on < MAX_PLAYERS {
            if self.players[on].health > 0 {
                crate::credit::seen(pop.by(), self.players[on].wound(worth));
            }
        } else if let Some(beast) = self.monsters[on - MAX_PLAYERS].as_mut() {
            crate::credit::seen(pop.by(), beast.take_extra(worth));
        }
    }

    /// Forget what was popping on the creatures: they are gone.
    pub(crate) fn drop_pops_on_creatures(&mut self) {
        for p in self.pops.iter_mut() {
            if p.on() >= MAX_PLAYERS {
                *p = Pop::default();
            }
        }
    }

    /// Forget what was popping on a fighter made anew.
    pub(crate) fn drop_pops_on(&mut self, seat: usize) {
        for p in self.pops.iter_mut() {
            if p.on() == seat {
                *p = Pop::default();
            }
        }
    }
}
