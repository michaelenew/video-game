//! **What is unusual about a beat: the bands.** (The owner, 2026-12-28: the
//! rig reads "very mechanical", "a novel it is not".)
//!
//! A person telling a run says only what was unusual about a beat. The
//! default narration tells, for each beat, what she did and then only the
//! measurements that fall outside a normal band; `--detail` tells every one
//! of them. The bands are all here, in one place, each with the number the
//! owner can change. They are first guesses and are not tuned.
//!
//! | what is told                      | when                                             |
//! | --------------------------------- | ------------------------------------------------ |
//! | where a target sat on the screen  | its middle is over [`OFF_CENTRE`] of the width from the screen's middle |
//! | a target's size                   | a speck (at or under `--px`) or under [`crate::screen::SMALL_SHARE`] of the screen's height |
//! | time in clear view before a press | under [`SEEN_TOO_LITTLE`] frames (a quarter second) |
//! | clear view at all                 | not in clear view until after the press, or at no look before it |
//! | the hint bar or her own body      | covers over [`COVERED`] of a target             |
//! | struck from outside               | the gap is over [`OUTSIDE_SLACK`] metres past the target's half-width (any flagged gap) |
//! | the weapon's tip off the target   | over [`TIP_OFF`] of the screen's width from its middle |
//! | a wait (a pause, standing, a walk with nothing new) | longer than the course's own median pause ([`wait_over`]); [`WAIT_FALLBACK_SECS`] with fewer than [`WAIT_MIN_PAUSES`] |
//! | a verb                            | its first use, a use unlike the others, the closing use, or off the sheet (told already by `hooks`) |
//! | a blow that struck nothing        | always told                                     |

use sim::TICK_HZ;

/// A target is off-centre when its middle is more than this share of the
/// screen's width from the screen's middle (one third).
pub const OFF_CENTRE: f32 = 1.0 / 3.0;

/// A target seen for less than this many frames before the press is "seen
/// for too little" (a quarter of a second).
pub const SEEN_TOO_LITTLE: u32 = TICK_HZ / 4;

/// The hint bar or the fighter's own body covers more than this share of a
/// target when it is told (a third).
pub const COVERED: f32 = 1.0 / 3.0;

/// How many metres a blow may end outside what it struck before it is told
/// as struck from outside its volume or reach.
pub const OUTSIDE_SLACK: f32 = 0.05;

/// The weapon's tip is told when it is farther than this share of the
/// screen's width from the target's middle (a quarter).
pub const TIP_OFF: f32 = 0.25;

/// A wait is told when it is longer than the course's median pause; with
/// fewer than [`WAIT_MIN_PAUSES`] pauses to take a median of, longer than
/// this many seconds.
pub const WAIT_FALLBACK_SECS: f32 = 1.0;
pub const WAIT_MIN_PAUSES: usize = 3;

/// Is a target whose middle sits `across` of the way across the screen
/// (0 to 1) off-centre?
pub fn off_centre(across: f32) -> bool {
    (across - 0.5).abs() > OFF_CENTRE
}

/// The length in frames a wait must pass to be told, from the lengths of
/// the run's own told pauses: their median, or one second with too few.
pub fn wait_over(pauses: &[u32]) -> f32 {
    if pauses.len() < WAIT_MIN_PAUSES {
        return WAIT_FALLBACK_SECS * TICK_HZ as f32;
    }
    let mut v = pauses.to_vec();
    v.sort_unstable();
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2] as f32
    } else {
        (v[n / 2 - 1] + v[n / 2]) as f32 * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_of_the_screen_is_not_off_centre_and_the_edge_is() {
        assert!(!off_centre(0.5) && !off_centre(0.8));
        assert!(off_centre(0.9) && off_centre(0.1));
    }

    #[test]
    fn a_wait_is_longer_than_the_median_or_a_second() {
        assert_eq!(wait_over(&[30, 90]), 60.0);
        assert_eq!(wait_over(&[30, 40, 90]), 40.0);
        assert_eq!(wait_over(&[30, 40, 50, 90]), 45.0);
    }
}
