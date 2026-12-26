//! **A blow that was special** (2026-12-26, the owner: "The champion sweet
//! spot hits need to do a little more damage and have the ! Numbers to show
//! they were special").
//!
//! The simulation says so where the rule is decided, one bit a body, for the
//! frame the blow landed on; the picture never guesses it from a figure. A
//! new case is one line where it is decided:
//! `self.special |= special::fighter(seat);`
//!
//! The Reaver's full tally says it of a pop instead (`pops::Pop::special`).

use crate::breed::world::LIVE;
use crate::critter::MAX_CRITTERS;
use crate::monster::MAX_MONSTERS;
use crate::state::MAX_PLAYERS;

/// The places of the bodies, in this order: the creatures, the critters, the
/// dozen, the fighters.
const CRITTERS_AT: usize = MAX_MONSTERS;
const BRED_AT: usize = CRITTERS_AT + MAX_CRITTERS;
const FIGHTERS_AT: usize = BRED_AT + LIVE;
const _: () = assert!(FIGHTERS_AT + MAX_PLAYERS <= 64);

/// The bit of the body in place `at` of that order.
pub const fn body(at: usize) -> u64 {
    1 << at
}

pub const fn creature(slot: usize) -> u64 {
    body(slot)
}

pub const fn critter(c: usize) -> u64 {
    body(CRITTERS_AT + c)
}

pub const fn bred(slot: usize) -> u64 {
    body(BRED_AT + slot)
}

pub const fn fighter(seat: usize) -> u64 {
    body(FIGHTERS_AT + seat)
}
