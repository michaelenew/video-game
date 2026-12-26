//! **The Reaver's marks popping** (2026-12-26, the owner: "The reaver's marks
//! need to pop in sequence, one number each in very rapid succession to give
//! that waterfall effect, and the 5th needs to be a ! Number to show it's
//! special, needs to do more damage than the others").
//!
//! A finisher that spends marks lands its own blow at its own worth, and what
//! the marks add lands after it, a mark at a time, `tuning::mark_pop_gap`
//! frames apart, lowest mark first. Each is worth what that mark adds to the
//! cash-in (`shadow::cash_multiple`), so each is worth more than the one
//! before, and the mark that filled the tally is worth
//! `tuning::mark_pop_fifth` of its share and is [`Pop::special`].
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

use crate::fixed::Fx;
use crate::shadow;
use crate::state::{MAX_PLAYERS, World};
use crate::tuning as t;

/// Cash-ins that can be popping at once. A blow that catches two bodies, or
/// two Reavers on one, each take their own place; they are gone in a third of
/// a second. A fifth while four are popping takes its marks in its one blow.
pub const MAX_POPS: usize = 4;

/// One cash-in's marks, on their way out. Eight bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pop {
    /// What the spent marks add together.
    pub total: u16,
    /// The Reaver's seat.
    pub by: u8,
    /// The body: a seat, or [`MAX_PLAYERS`] and a creature's slot.
    pub on: u8,
    /// The lowest mark spent and the highest, counted from one. `last` of
    /// nought is an empty place.
    first: u8,
    last: u8,
    /// The mark that pops next; past `last` on the frame the last one did.
    next: u8,
    /// Frames until it does.
    clock: u8,
}

/// What the mark `j` adds to a cash-in, as a multiple of the blow.
fn weight(j: u8) -> Fx {
    let share = shadow::cash_multiple(j).sub(shadow::cash_multiple(j.saturating_sub(1)));
    if shadow::full_tally(j) {
        share.mul(t::mark_pop_fifth())
    } else {
        share
    }
}

impl Pop {
    /// The cash-in of a blow worth `own` by itself and `full` with all of
    /// `marks` behind it at today's multiple, `pays` of the bonus paid, `kept`
    /// of the marks left on the body. `None` when no mark is spent.
    pub fn new(
        by: usize,
        on: usize,
        own: i32,
        full: i32,
        marks: u8,
        kept: u8,
        pays: Fx,
    ) -> Option<Pop> {
        if kept >= marks {
            return None;
        }
        let mut total = (full - own).max(0);
        // What the mark that fills the tally is worth over its share.
        let cap = t::mark_cap();
        if marks >= cap {
            let share =
                shadow::cash_multiple(cap).sub(shadow::cash_multiple(cap.saturating_sub(1)));
            let over = weight(cap).sub(share).mul(pays);
            total += Fx::from_int(own).mul(over).to_int().max(0);
        }
        Some(Pop {
            total: total.min(u16::MAX as i32) as u16,
            by: by as u8,
            on: on as u8,
            first: kept + 1,
            last: marks,
            next: kept + 1,
            // One over the gap: it is stepped on the frame it is made.
            clock: (t::mark_pop_gap() + 1).min(u8::MAX as u16) as u8,
        })
    }

    pub(crate) fn hash_into(&self, mut put: impl FnMut(u32)) {
        put(u32::from(self.total) | u32::from(self.by) << 16 | u32::from(self.on) << 24);
        put(u32::from_le_bytes([
            self.first, self.last, self.next, self.clock,
        ]));
    }

    pub fn empty(&self) -> bool {
        self.last == 0
    }

    /// Whether there is a mark still to pop.
    pub fn pending(&self) -> bool {
        !self.empty() && self.next <= self.last
    }

    /// What has gone by the time mark `k` has popped.
    fn gone(&self, k: u8) -> i32 {
        let sum = |to: u8| {
            (self.first..=to)
                .map(|j| weight(j).raw() as i64)
                .sum::<i64>()
        };
        let all = sum(self.last);
        if k < self.first || all <= 0 {
            return 0;
        }
        (self.total as i64 * sum(k.min(self.last)) / all) as i32
    }

    /// What mark `k`'s pop is worth.
    pub fn worth(&self, k: u8) -> i32 {
        self.gone(k) - self.gone(k.saturating_sub(1))
    }

    /// **Is mark `k`'s a special number**: the mark that filled the tally.
    pub fn special(k: u8) -> bool {
        shadow::full_tally(k)
    }

    /// The lowest mark this cash-in spent, for counting a pop's place in it.
    pub fn first(&self) -> u8 {
        self.first
    }

    /// The mark that popped on the frame just stepped, if one did.
    pub fn popped(&self) -> Option<u8> {
        let gap = t::mark_pop_gap();
        (!self.empty() && self.next > self.first && u16::from(self.clock) == gap)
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
        let on = usize::from(pop.on);
        if on < MAX_PLAYERS {
            if self.players[on].health > 0 {
                self.players[on].wound(worth);
            }
        } else if let Some(beast) = self.monsters[on - MAX_PLAYERS].as_mut() {
            beast.take_extra(worth);
        }
    }

    /// Forget what was popping on the creatures: they are gone.
    pub(crate) fn drop_pops_on_creatures(&mut self) {
        for p in self.pops.iter_mut() {
            if usize::from(p.on) >= MAX_PLAYERS {
                *p = Pop::default();
            }
        }
    }

    /// Forget what was popping on a fighter made anew.
    pub(crate) fn drop_pops_on(&mut self, seat: usize) {
        for p in self.pops.iter_mut() {
            if usize::from(p.on) == seat {
                *p = Pop::default();
            }
        }
    }
}
