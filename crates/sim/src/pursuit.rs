//! **How a chase ends** (the blind walks, 2026-12-17): one rule, for every
//! creature that goes after a fighter, and nothing in it about any one animal.
//!
//! A creature that has hunted a fighter for four minutes and re-found them at
//! two metres after every escape is not an apex animal, it is a chore. So a
//! chase is something with an end, and the end is the same for the generated
//! creatures (`breed::brain`) and the hand-written ones (the Brackenmaw): each
//! keeps a [`Pursuit`], asks it every frame, and does what it says.
//!
//! **It gives up** -- breaks off, goes home or back to its business -- when
//! any of three things is true:
//!
//! | Why | When |
//! | --- | --- |
//! | [`Why::TooFar`] | the quarry, or it, is beyond the leash from its home |
//! | [`Why::TooLong`] | the chase has gone on longer than its stamina |
//! | [`Why::Ceiling`] | the whole chase has gone on longer than its ceiling, blows or no |
//! | [`Why::SensesLost`] | it has not sensed the quarry for longer than its memory |
//!
//! **Landing a blow refreshes the stamina** ([`Pursuit::landed`]) and nothing
//! else does, but not the ceiling: seeing the quarry resets only the memory, because a chase that
//! the quarry can keep alive by staying in sight would never end. After giving
//! up there is a **cool-down** ([`Terms::cooldown`]) in which it cannot begin
//! another chase ([`Pursuit::begin`] does nothing), so it does not re-find the
//! fighter the moment it stops.
//!
//! **A bare-handed fighter's way out** is the third row: sight is asked through
//! [`crate::aim::sight_clear`] (by the creature's perception filter), so a
//! fighter who gets something solid between them and it, and stays out of its
//! senses for its memory, is lost; and the other two are there for one who
//! cannot -- run far enough, or long enough, and it stops.
//!
//! The state is three counters (six bytes; the cool-down's doubles as the
//! ceiling's clock while a chase is on), kept in the snapshot by whoever
//! holds it ([`crate::monster::Monster::pursuit`], the bred pool's `Lean`). It
//! holds **no position**: the leash is from the creature's home, a fixed point
//! of the map. Every magnitude is a [`Terms`] its species reads off the Oven.

use crate::fixed::Fx;
use crate::math::{self, V3};

/// What a species' pursuit is made of, in frames and metres.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Terms {
    /// How far from home the chase may go, in the floor plane.
    pub leash: Fx,
    /// How long a chase lasts, frames, before it has to land a blow.
    pub stamina: i32,
    /// How long out of its senses before the quarry is lost, frames.
    pub memory: i32,
    /// How long after giving up before it may begin another, frames.
    pub cooldown: i32,
    /// **The hard ceiling**: how long a whole chase may last, frames, however
    /// many blows it lands. Nothing lifts it.
    pub ceiling: i32,
}

/// Why it gave up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    TooFar,
    TooLong,
    /// The whole chase reached its ceiling ([`Terms::ceiling`]).
    Ceiling,
    SensesLost,
}

/// A creature's pursuit: three clocks. Nothing running is the default, and
/// what is default is not hashed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pursuit {
    /// Frames the chase has gone on since it began or last landed a blow;
    /// nought is no chase.
    pub chase: u16,
    /// Frames since it last sensed the quarry, while chasing.
    pub unseen: u16,
    /// While no chase is on: frames left before it may chase again. **While one
    /// is on it is the whole chase's clock** (the cool-down cannot be running
    /// then, so the field is free), which a landed blow does not reset: the
    /// ceiling, in no extra byte.
    pub cool: u16,
}

impl Pursuit {
    pub const NONE: Pursuit = Pursuit {
        chase: 0,
        unseen: 0,
        cool: 0,
    };

    /// Is a chase on?
    pub fn chasing(&self) -> bool {
        self.chase > 0
    }

    /// Is it in its cool-down, bound to ignore the fighter it gave up on?
    pub fn cooling(&self) -> bool {
        self.chase == 0 && self.cool > 0
    }

    /// **It sets off after somebody**: begins a chase if none is on, unless it
    /// is in its cool-down.
    pub fn begin(&mut self) {
        if self.chase == 0 && self.cool == 0 {
            self.chase = 1;
            self.unseen = 0;
        }
    }

    /// **It is no longer after anybody** for some other reason (it went home
    /// hurt, say): the chase is over, with no cool-down.
    pub fn stand_down(&mut self) {
        if self.chase > 0 {
            self.cool = 0;
        }
        self.chase = 0;
        self.unseen = 0;
    }

    /// **It senses the quarry now**: its memory starts over. Not its stamina.
    pub fn sensed(&mut self) {
        self.unseen = 0;
    }

    /// **A blow landed**: the one thing that gives a chase more time.
    pub fn landed(&mut self) {
        if self.chase > 0 {
            self.chase = 1;
        }
    }

    /// Whether `quarry` or `me` is out past the leash from `home`.
    pub fn beyond_leash(t: &Terms, home: V3, me: V3, quarry: V3) -> bool {
        math::wide_flat_dist(home, me) > t.leash || math::wide_flat_dist(home, quarry) > t.leash
    }

    /// **A frame of it**: the clocks run, and it says why it gives up, if it
    /// does. `far` is [`Pursuit::beyond_leash`], asked by the caller because
    /// only it knows where home is and where it believes the quarry is. On
    /// giving up the chase is over and the cool-down begins.
    pub fn step(&mut self, t: &Terms, far: bool) -> Option<Why> {
        if self.chase == 0 {
            self.cool = self.cool.saturating_sub(1);
            return None;
        }
        self.cool = self.cool.saturating_add(1);
        self.chase = self.chase.saturating_add(1);
        self.unseen = self.unseen.saturating_add(1);
        let why = if far {
            Some(Why::TooFar)
        } else if self.cool as i32 > t.ceiling {
            Some(Why::Ceiling)
        } else if self.chase as i32 > t.stamina {
            Some(Why::TooLong)
        } else if self.unseen as i32 > t.memory {
            Some(Why::SensesLost)
        } else {
            None
        };
        if why.is_some() {
            self.chase = 0;
            self.unseen = 0;
            self.cool = t.cooldown.clamp(1, u16::MAX as i32) as u16;
        }
        why
    }
}
