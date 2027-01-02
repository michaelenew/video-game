//! **"You can act now", on the body** (`docs/context/intent/recovery.md`: the
//! defender should be able to tell when they can act again, with no words).
//!
//! A fighter floored by a heavy blow has a window, in the air and again on
//! the ground, in which an input is answered (`Player::recovery_open_for`).
//! What says so is, first, **the body**: the prone fighter lies flat until the
//! window opens and then gathers to rise (`play::impact_pose`, `GATHER`); in
//! the air the knees tuck. This module is the picture's second voice, and it
//! is steady by design -- a ring that shrank or dimmed reads as a countdown,
//! and a reader waits for it (the second blind read, 2027-01-02):
//!
//! - a **ring** round the body that snaps on at full strength on the frame the
//!   window opens and stays exactly as it is until the window closes: nothing
//!   about it changes with time, because nothing is being counted down;
//! - a **lit rim** on the body of a fighter who is thrown or down, so it is
//!   not lost in an animal's shadow ([`body`]): a steady level while
//!   the fighter cannot act, brighter while the window is open.
//!
//! A fighter who is free has neither. Both are read off
//! `Player::impact_recovery` and `recovery_open_for`, which are in the
//! snapshot, and nothing else -- no clock of the renderer's, so a rollback
//! moves nothing. The game draws them (`game::recovery_cue`); this is which,
//! how bright and how wide, as pure functions so they can be tested.

use sim::state::ImpactRecovery;

/// What is drawn for one fighter on one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// Frames since the window opened, 0 on the first. Nothing drawn depends
    /// on it; it is kept for what wants to know.
    pub age: u16,
    /// How many frames the window lasts in all, so the last has `age + 1 ==
    /// span`. `Player::recovery_open_for() + action.frames_left()` is that,
    /// for the prone window and the air one alike.
    pub span: u16,
    /// In the air rather than on the floor: where on the body it sits.
    pub in_air: bool,
}

/// The cue for a fighter, or `None` unless its recovery window is open.
/// `open_for` is `Player::recovery_open_for`; `impact` is
/// `Player::impact_recovery`; `left` is `Player::action.frames_left()` (the
/// frames of the fall still to run, this one included). All must agree for a
/// cue to exist.
pub fn of(impact: ImpactRecovery, open_for: Option<u16>, left: u16) -> Option<Cue> {
    let span = |age: u16| age.saturating_add(left).max(1);
    match (impact, open_for) {
        (ImpactRecovery::Airborne { can_recover: true }, Some(age)) => Some(Cue {
            age,
            span: span(age),
            in_air: true,
        }),
        (ImpactRecovery::Prone { can_recover: true }, Some(age)) => Some(Cue {
            age,
            span: span(age),
            in_air: false,
        }),
        _ => None,
    }
}

/// The ring's radius as the window opens, and on its last frame.
pub const RING_WIDE: f32 = 1.4;
pub const RING_SNUG: f32 = 0.45;

impl Cue {
    /// The ring's brightness: on at full and held, the same on every frame
    /// of the window. It closes; it never fades.
    pub fn ring(&self) -> f32 {
        1.0
    }

    /// How far through the window this frame is: 0 on the first, 1 on the last.
    pub fn progress(&self) -> f32 {
        let last = self.span.saturating_sub(1).max(1);
        (self.age.min(last) as f32 / last as f32).clamp(0.0, 1.0)
    }

    /// The ring's radius in metres: [`RING_WIDE`] on the frame the window
    /// opens, shrinking by the same step every frame to [`RING_SNUG`], round
    /// a body, on the last.
    pub fn ring_radius(&self) -> f32 {
        RING_WIDE + (RING_SNUG - RING_WIDE) * self.progress()
    }
}

/// How lit the body's rim is while the fighter is thrown or down and cannot
/// act, and while the window is open: the level is the cue, so a fighter
/// lying in the dark is found, and found brighter once they can act.
pub const BODY_DOWN: f32 = 0.6;
pub const BODY_OPEN: f32 = 1.1;

/// How much the body's rim is lit, 0 for a fighter who is free.
pub fn body(impact: ImpactRecovery, open_for: Option<u16>) -> f32 {
    match impact {
        ImpactRecovery::None => 0.0,
        _ if of(impact, open_for, 1).is_some() => BODY_OPEN,
        _ => BODY_DOWN,
    }
}
