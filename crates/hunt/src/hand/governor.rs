//! **The governor: what a reflex wants, as a hand could send it.**
//!
//! [`super::audit_inputs`] says after the fact what no hand could have done.
//! This is the same rule kept *by construction*: it sits between what a
//! reflex wants (one [`Input`] a frame, however the reflex came by it) and
//! what is sent to the world, and it cannot send what the audit would
//! charge. Every limit it enforces is the audit's own constant
//! ([`super::MIN_HOLD`] and the rest): one source of truth, so a limit
//! changed there is changed here.
//!
//! What it does, by what it is given:
//!
//! * **A button the reflex raises and drops** is kept down at least
//!   [`MIN_HOLD`] frames (a one-frame press becomes a two-frame one) and
//!   kept up [`MIN_GAP`] before it goes down again.
//! * **A press that would break a rate** (per button in a burst or a
//!   second, all actions in a second, or the chord of a frame) is
//!   **delayed, not dropped**: a held want waits as long as it takes; a
//!   *tap* (a want raised and dropped again before the press could go) is
//!   remembered for [`PENDING`] frames and sent when the caps allow. Past
//!   that it is dropped and counted ([`Governor::dropped`]): a hand that
//!   mashed too fast and then lands a swing a second late has done a thing
//!   nobody meant, and a stale attack is worse than none. Delaying never
//!   makes a press earlier, so the reaction delay is not touched.
//! * **A movement key** is let go only after the want has been off for
//!   [`RELEASE_LAG`] frames. A reflex that re-derives its four keys from a
//!   direction every frame drops W for a frame as the direction crosses an
//!   octant; a hand does not. The hold, the gap and the rates apply to it as
//!   to any button. And since the look lags the want (below), the keys the
//!   reflex pressed against *its* look are pressed again against the look
//!   that was sent, the way `class::rekey` does for a flick.
//! * **The look** slews toward the wanted yaw and pitch: the fastest it may
//!   go at each frame is the speed limit, or the speed from which it can
//!   still stop on the target within the acceleration limit, whichever is
//!   less. It never snaps; it overshoots only if the want itself moves away
//!   faster than a hand could follow.
//!
//! It is plain `Copy` data, fixed-size, with no loop over anything but
//! sixteen buttons and a short search: no allocation, deterministic.
//! `Input`'s other fields (`travel`, `tune`) pass through.

use sim::Input;
use sim::state::Player;

use super::{
    ACTION_PRESSES, BURST_PRESSES, BURST_WINDOW, CHORD, MIN_GAP, MIN_HOLD, MOVEMENT, PITCH_ACCEL,
    PITCH_SPEED, SECOND, SUSTAINED_PRESSES, YAW_ACCEL, YAW_SPEED,
};

/// **How long a tap may wait for the caps to let it through: 10 frames
/// (a sixth of a second).** Late enough to ride out a burst cap, early enough
/// that the press is still the one the reflex meant.
pub const PENDING: u8 = 10;

/// **Frames a movement want must stay off before the key is let go: 2.**
/// A direction that wobbles across an octant for a frame is not a change of
/// mind; two frames is the shortest a finger leaves a key anyway.
pub const RELEASE_LAG: u8 = 2;

/// Presses remembered per button: the sustained cap is the longest.
const HISTORY: usize = SUSTAINED_PRESSES as usize;

/// One button's state.
#[derive(Clone, Copy, PartialEq)]
struct Key {
    /// Frames it has been in its present state (down, or up), the present
    /// frame not counted.
    run: u32,
    /// Frames the reflex has wanted it off while it is down, in a row.
    off: u8,
    /// Remaining frames a tap may wait to be sent; 0 for none.
    pending: u8,
    /// Whether it was wanted last frame.
    wanted: bool,
    /// Frames of the last presses, most recent first.
    presses: [u32; HISTORY],
    count: u8,
}

const REST: Key = Key {
    run: u32::MAX / 2,
    off: 0,
    pending: 0,
    wanted: false,
    presses: [0; HISTORY],
    count: 0,
};

/// See the module comment.
#[derive(Clone, Copy, PartialEq)]
pub struct Governor {
    keys: [Key; 16],
    /// What it sent last: the look and the buttons.
    sent: Input,
    yaw_rate: i32,
    pitch_rate: i32,
    /// How many frames it has governed.
    frame: u32,
    /// New action presses in each of the last [`SECOND`] frames, and their
    /// sum.
    ring: [u8; SECOND],
    sum: i32,
    /// Taps given up on, presses that had to wait for a cap, and frames the
    /// look was behind where the reflex wanted it, in all.
    pub dropped: u32,
    pub delayed: u32,
    pub behind: u32,
}

impl Default for Governor {
    fn default() -> Self {
        Governor::new()
    }
}

impl Governor {
    pub fn new() -> Governor {
        Governor {
            keys: [REST; 16],
            sent: Input::default(),
            yaw_rate: 0,
            pitch_rate: 0,
            frame: 0,
            ring: [0; SECOND],
            sum: 0,
            dropped: 0,
            delayed: 0,
            behind: 0,
        }
    }

    /// What was sent last.
    pub fn sent(&self) -> Input {
        self.sent
    }

    /// One frame: the reflex's wish in, a hand's input out. `me` is read for
    /// the carry the walking keys are pressed against.
    pub fn step(&mut self, me: &Player, want: Input) -> Input {
        let mut out = want;
        // The look first: the keys are pressed against where it ended up.
        // On the first frame it is the baseline, where the look already is.
        if self.frame > 0 {
            let (yaw, rate) = slew(
                self.sent.aim as i32,
                want.aim as i32,
                self.yaw_rate,
                YAW_SPEED,
                YAW_ACCEL,
                true,
            );
            let (pitch, prate) = slew(
                self.sent.pitch as i32,
                want.pitch as i32,
                self.pitch_rate,
                PITCH_SPEED,
                PITCH_ACCEL,
                false,
            );
            out.aim = yaw as u16;
            out.pitch = pitch.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            self.yaw_rate = rate;
            self.pitch_rate = prate;
            if out.aim != want.aim || out.pitch != want.pitch {
                self.behind += 1;
            }
        }
        // The walking keys, against the look that was sent.
        let mut wish = want.bits;
        if out.aim != want.aim {
            wish = (wish & !MOVEMENT) | crate::class::rekey(me, want, out.aim);
        }

        // The buttons: actions first, so a chord that is too wide delays
        // the walk rather than the dodge.
        let now = self.frame;
        let slot = now as usize % SECOND;
        // The window is this frame and the 59 before it.
        let window = self.sum - self.ring[slot] as i32;
        let mut bits = 0u16;
        let mut new_actions = 0;
        let mut new_all = 0;
        for pass in 0..2 {
            for b in 0..16 {
                let bit = 1u16 << b;
                let moving = bit & MOVEMENT != 0;
                if moving != (pass == 1) {
                    continue;
                }
                let want_down = wish & bit != 0;
                let down = self.sent.bits & bit != 0;
                let key = &mut self.keys[b];
                let tapped = want_down && !key.wanted;
                key.wanted = want_down;
                if down {
                    // Let go when wanted off (a walking key, for a moment)
                    // and held long enough.
                    key.off = if want_down {
                        0
                    } else {
                        key.off.saturating_add(1)
                    };
                    let lag = if moving { RELEASE_LAG } else { 1 };
                    if key.off >= lag && key.run >= MIN_HOLD as u32 {
                        key.run = 1;
                        key.off = 0;
                    } else {
                        bits |= bit;
                        key.run += 1;
                    }
                    continue;
                }
                key.off = 0;
                if tapped && !moving {
                    key.pending = PENDING;
                }
                let mut press = false;
                if want_down || key.pending > 0 {
                    let rested = key.run >= MIN_GAP as u32;
                    let burst = rate_ok(key, now, BURST_PRESSES as usize, BURST_WINDOW as u32);
                    let second = rate_ok(key, now, SUSTAINED_PRESSES as usize, SECOND as u32);
                    let total = moving || window + new_actions < ACTION_PRESSES;
                    let chord = new_all < CHORD;
                    press = rested && burst && second && total && chord;
                    if !press && tapped {
                        self.delayed += 1;
                    }
                }
                if press {
                    bits |= bit;
                    key.run = 1;
                    key.pending = 0;
                    key.count = (key.count + 1).min(HISTORY as u8);
                    key.presses.copy_within(0..HISTORY - 1, 1);
                    key.presses[0] = now;
                    new_all += 1;
                    if !moving {
                        new_actions += 1;
                    }
                } else {
                    key.run = key.run.saturating_add(1);
                    if key.pending > 0 && !want_down {
                        key.pending -= 1;
                        if key.pending == 0 {
                            self.dropped += 1;
                        }
                    }
                }
            }
        }
        out.bits = bits;

        // The books of the second.
        self.sum += new_actions - self.ring[slot] as i32;
        self.ring[slot] = new_actions as u8;
        self.sent = out;
        self.frame = self.frame.wrapping_add(1);
        out
    }
}

/// May a press go at `now` without making more than `cap` presses inside the
/// last `span` frames (this one counted)?
fn rate_ok(key: &Key, now: u32, cap: usize, span: u32) -> bool {
    // The cap-th most recent press must be out of the window already.
    let held = cap - 1;
    (key.count as usize) <= held || now.wrapping_sub(key.presses[held]) >= span
}

/// **The fastest rate from which the look can still stop on the target**:
/// the largest `v`, up to `cap`, for which running `v, v - a, v - 2a ...`
/// down to nothing covers no more than `dist`.
fn stoppable(dist: i32, a: i32, cap: i32) -> i32 {
    let (mut lo, mut hi) = (0, cap.min(dist));
    while lo < hi {
        let v = (lo + hi + 1) / 2;
        let k = v / a;
        if (k + 1) * v - a * k * (k + 1) / 2 <= dist {
            lo = v;
        } else {
            hi = v - 1;
        }
    }
    lo
}

/// One axis of the look: where it goes, and at what rate, given where it is,
/// where it is wanted and how it was moving. `wrap` is a turn that wraps
/// (yaw); pitch does not.
fn slew(at: i32, to: i32, rate: i32, speed: i32, accel: i32, wrap: bool) -> (i32, i32) {
    let err = if wrap {
        (to.wrapping_sub(at) as u16 as i16) as i32
    } else {
        to - at
    };
    let want = err.signum() * stoppable(err.abs(), accel, speed);
    let rate = want.clamp(rate - accel, rate + accel).clamp(-speed, speed);
    let next = at + rate;
    (if wrap { next & 0xFFFF } else { next }, rate)
}
