//! **"You can act now", on the body** (`docs/context/intent/recovery.md`: the
//! defender should be able to tell when they can act again, with no words).
//!
//! A fighter floored by a heavy blow has a window, in the air and again on
//! the ground, in which an input is answered (`Player::recovery_open_for`).
//! The picture says so in two parts, both read off that one number and
//! nothing else -- no clock of the renderer's, so a rollback moves nothing:
//!
//! - a **flash**, a pale ring thrown out from the body in the first
//!   [`FLASH_FRAMES`] after the window opens, the moment of the opening;
//! - a **rim**, a thin pale ring held round the body for as long as it is
//!   open, breathing slowly, which goes when the window does.
//!
//! A fighter who cannot act (`can_recover` false, or not fallen) has
//! neither. The game draws it (`game::recovery_cue`); this is which of the
//! two, how bright, how wide, as pure functions so they can be tested.

use sim::state::ImpactRecovery;

/// How long the flash lasts, in simulation frames.
pub const FLASH_FRAMES: u16 = 14;

/// What is drawn for one fighter on one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// Frames since the window opened, 0 on the first.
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
    /// How far through the flash, 0 to 1; 1 once it is over.
    pub fn flash_t(&self) -> f32 {
        (f32::from(self.age) / f32::from(FLASH_FRAMES)).min(1.0)
    }

    /// The flash's brightness, 1 at the moment of opening down to 0.
    pub fn flash(&self) -> f32 {
        let t = self.flash_t();
        (1.0 - t) * (1.0 - t)
    }

    /// The flash ring's radius in metres: out fast, then slowing.
    pub fn flash_radius(&self) -> f32 {
        let t = self.flash_t();
        0.35 + 1.1 * (1.0 - (1.0 - t) * (1.0 - t))
    }

    /// The rim's brightness while open: steady, breathing about a third
    /// over a second and a half.
    pub fn rim(&self) -> f32 {
        0.55 + 0.2 * (f32::from(self.age) * std::f32::consts::TAU / 90.0).sin()
    }

    /// The rim's radius in metres: close round the body.
    pub fn rim_radius(&self) -> f32 {
        0.62
    }
}
