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
    /// In the air rather than on the floor: where on the body it sits.
    pub in_air: bool,
}

/// The cue for a fighter, or `None` unless its recovery window is open.
/// `open_for` is `Player::recovery_open_for`; `impact` is
/// `Player::impact_recovery`. Both must agree for a cue to exist.
pub fn of(impact: ImpactRecovery, open_for: Option<u16>) -> Option<Cue> {
    match (impact, open_for) {
        (ImpactRecovery::Airborne { can_recover: true }, Some(age)) => {
            Some(Cue { age, in_air: true })
        }
        (ImpactRecovery::Prone { can_recover: true }, Some(age)) => {
            Some(Cue { age, in_air: false })
        }
        _ => None,
    }
}

impl Cue {
    /// The ring's brightness: on at full and held, the same on every frame
    /// of the window.
    pub fn ring(&self) -> f32 {
        1.0
    }

    /// The ring's radius in metres: the same on every frame of the window,
    /// wide enough to be read round a body lying down.
    pub fn ring_radius(&self) -> f32 {
        0.8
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
        _ if of(impact, open_for).is_some() => BODY_OPEN,
        _ => BODY_DOWN,
    }
}
