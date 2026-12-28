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
//!
//! **`tell walk` is told by selection too** (the owner, 2026-12-28; the coordinator's order): per
//! half second the walk is looked at, and only what *changed in a way a walker notices* is told.
//! The bands are the second block of constants below ([`EMPTY`] onward):
//!
//! | what is told on a walk            | when                                             |
//! | --------------------------------- | ------------------------------------------------ |
//! | a landmark                        | first seen, or gone from the screen for good ([`LOST_FOR_GOOD`] s and never back); NEVER told again for coming back after the look swung |
//! | a landmark's pay-off              | it is [`DOUBLED`] times nearer than when last told, or fills the screen's height |
//! | a creature that turned to face her, came on, or ran | told when it is within [`NEAR_NEW`] m, big ([`BIG_OVER_HER`] times her height), or a kind that picks fights; else only counted |
//! | something new                     | within [`NEAR_NEW`] m for the first time; a kind first in view that is big or picks fights |
//! | what lies in the way              | a box within [`BLOCK_BESIDE`] m of her line in the next [`BLOCK_AHEAD`] m, taller than [`BLOCK_STEP`] m |
//! | the ground                        | a change to water, climb or descent; her pace only when under [`SLOW`] of her free pace |
//! | a long empty stretch              | over [`EMPTY`] s with nothing new                |
//! | the look swinging                 | counted ([`LOOK_SWUNG`] degrees between looks), never told and never new |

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

/// Seconds with nothing new, over which a walk's stretch is a long empty one.
pub const EMPTY: f32 = 10.0;
/// Seconds a landmark is off the screen, and never back, before it is lost for good.
pub const LOST_FOR_GOOD: f32 = 10.0;
/// A body this near (metres, flat) for the first time is something new.
pub const NEAR_NEW: f32 = 40.0;
/// A creature is big when its length or height is over this many of her heights.
pub const BIG_OVER_HER: f32 = 1.5;
/// A kind that picks fights or lies in wait is told at a distance when it is at least this many
/// of her heights (a smaller one is told when it is within [`NEAR_NEW`]).
pub const HUNTER_FROM: f32 = 1.0;
/// A landmark has paid off when its distance is this many times less than when last told.
pub const DOUBLED: f32 = 2.0;
/// How far ahead of her along her way a block is looked for, metres.
pub const BLOCK_AHEAD: f32 = 15.0;
/// A block this near her line (metres, sideways) is in her way.
pub const BLOCK_BESIDE: f32 = 3.0;
/// A block lower than this over her feet is stepped on, not gone round.
pub const BLOCK_STEP: f32 = 1.0;
/// Seconds before the same block is told again.
pub const BLOCK_AGAIN: f32 = 5.0;
/// Her pace is told when under this share of her free pace.
pub const SLOW: f32 = 0.8;
/// The look turned further than this between two looks (degrees) is a swing, counted not told.
pub const LOOK_SWUNG: f32 = 45.0;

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
