//! **Could a hand have done this?** An audit of a tape, not of the code that
//! wrote it.
//!
//! The rule is the world-engagement plan's (§4b): *a reflex may only do what
//! a hand could.* It keeps the reaction delay ([`crate::REACTION`]), a cap on
//! inputs a second, and aim that arrives over time rather than snapping.
//! Without it a tester tunes the world for a machine, and a person loads
//! something unfair. A promise in a doc comment is not a check, so this is
//! the check: it reads what any session leaves behind -- the stream of
//! per-frame inputs, [`sim::replay::Tape`] or a plain slice -- and says,
//! frame by frame, what no human at a keyboard and mouse could have sent.
//! It cannot be fooled by how the hunter's code is organised, because it
//! never looks at the hunter's code.
//!
//! Two layers, because one of the rules needs a world and the rest do not:
//!
//! * **Mechanical** ([`audit_inputs`]): from the inputs alone -- how fast a
//!   button is pressed, how briefly it is held, how many go down at once, how
//!   fast and how sharply the look turns. Decided exactly.
//! * **Reaction** ([`audit_tape`]): the tape is replayed (the simulation is
//!   deterministic, so every frame's world comes back), every creature
//!   wind-up start is found, and defensive presses that land inside the
//!   reaction delay after one are counted against what chance would give.
//!
//! ## What reaction can and cannot decide
//!
//! "This input is a response to that event" is not decidable from a tape:
//! causes are not on it. What *is* decidable is its contrapositive. An input
//! at frame `j` of a hunter that sees through a delay of [`REACTION`] frames
//! is computed from the world at `j - REACTION` or older, so a wind-up that
//! first shows in the world at frame `e` cannot have caused an input before
//! `e + REACTION`. A defensive press inside `[e, e + REACTION)` is therefore
//! a coincidence or a prediction. One is a coincidence; a hand that is
//! answering *too many* of them in that window, beyond what its overall
//! rate of defensive presses would put there by chance, is predicting --
//! or reading the world at the present, which is the thing the rule is for.
//! That is a one-sided sliding test ([`EARLY_SIGMAS`], [`NULL_SHIFTS`]): the
//! same wind-ups slid along the tape are what chance gives. Presses
//! that an *earlier* wind-up's answer could explain are excused. It is sound
//! (it does not flag a hand that waits its reaction time) and weak (a
//! hand that anticipates only now and then passes).
//!
//! Not decidable, and not attempted: a *first* response to a hit taken or
//! to something coming into view (no event is on the tape for a person to
//! have been late to), anticipation of an attack *before* it starts, and
//! whether an aim is *accurate* beyond what a human can reach.
//!
//! ## These are test-harness numbers, not feel numbers
//!
//! They measure a hand; they do not tune the game. They live here, in the
//! measuring crate, for the reason `lib.rs` gives for `REACTION`: the Oven
//! is for what a player feels, `crates/sim/tests/knobs.rs` reads only
//! `crates/sim/src`, and `hunt` has no knob guard to comply with. Each
//! limit is a named constant with its reason; none is derived from what the
//! existing hunters do.

mod governor;
pub use governor::Governor;

use sim::replay::Tape;
use sim::state::MAX_PLAYERS;
use sim::{Class, Input};

use crate::REACTION;

/// Frames in a second: the unit every human figure below is converted at.
pub const FPS: i32 = 60;

/// One turn, in the wire's units: yaw and pitch are 1/65536 of a turn.
const TURN: i32 = 65_536;

/// Degrees, in the wire's units. `deg(30)` is what a frame's yaw may move.
const fn deg(d: i32) -> i32 {
    d * TURN / 360
}

// ---------------------------------------------------------------------------
// The limits
// ---------------------------------------------------------------------------

/// **Shortest a button stays down: 2 frames (33 ms).** The fastest a finger
/// taps a switch is about 40 ms of travel and dwell; sampled at 60 Hz that is
/// two frames at least. A press that is down for one frame is a software
/// press: it is what a loop sends by raising and dropping a flag, and it is
/// what the Champion's hands send to make a held weapon "a string".
pub const MIN_HOLD: i32 = 2;

/// **Shortest a button stays up between two presses: 2 frames (33 ms).** A
/// finger has to leave the switch and come back; a held key that drops for
/// one frame and returns is a flicker no hand makes. With [`MIN_HOLD`] this
/// makes a four-frame period, 15 a second, the ceiling for one finger on one
/// button -- the top of what tapping tests record for a single finger.
pub const MIN_GAP: i32 = 2;

/// **Presses of one button in any [`BURST_WINDOW`]: 4.** Jitter and butterfly
/// clicking reaches 10 to 14 a second for a moment; four in a third of a
/// second is 12 a second, inside the very top of that.
pub const BURST_PRESSES: i32 = 4;
/// A third of a second, in frames.
pub const BURST_WINDOW: usize = 20;

/// **Presses of one button in any second: 7.** What a person keeps up for a
/// second at a time on one button -- the ordinary rate of a rhythm player's
/// finger -- with a margin over the 4 or 5 a second a fight's fastest string
/// asks.
pub const SUSTAINED_PRESSES: i32 = 7;

/// **Presses of every attack, ability and jump button together, in any
/// second: 12.** Alternating buttons beats the per-button cap (A B A B at 30
/// a second is 15 on each), and a player makes about one decision a quarter
/// second even when they are hammering, with the hands splitting it. 12 is
/// double the three or four moves a second a fight's busiest stretch is made
/// of. Movement keys are not counted (they are held, and the hold and gap
/// rules catch their flicker).
pub const ACTION_PRESSES: i32 = 12;

/// **Buttons that go down on the same frame: 3.** Fingers do not land inside
/// one sixtieth of a second of each other unless they are one chord. Three
/// new keys on a frame is dodge-and-jump-and-forward; four is a program.
pub const CHORD: i32 = 3;

/// The window of [`ACTION_PRESSES`] and [`SUSTAINED_PRESSES`]: one second.
pub const SECOND: usize = FPS as usize;

/// **Yaw speed: 30 degrees a frame (1800 a second).** A fast wrist flick of a
/// mouse turns a first-person camera about 180 degrees in 100 to 150 ms; that
/// is 1200 to 1800 degrees a second at its fastest moment. Past that is not a
/// larger flick but a different device. A teleport is a delta far beyond it.
pub const YAW_SPEED: i32 = deg(30);

/// **Yaw acceleration: 12 degrees a frame, every frame.** The change in the
/// turn rate from one frame to the next. An arm takes some 60 ms to get a
/// mouse from rest to the top of a flick, and stopping is as gradual: the
/// bell-shaped speed of a human aiming movement of 90 to 180 degrees peaks at
/// about 20 to 30 degrees a frame after six to ten frames, which is under
/// 8 a frame squared. 12 is half as much again, for the ballistic stop at
/// the end of a flick. It is what a reversal at speed (a snap one way and
/// back the next frame) breaks, and what a bot that sets the look
/// outright every frame breaks.
pub const YAW_ACCEL: i32 = deg(12);

/// **Pitch speed: 20 degrees a frame.** The same bell as yaw, two thirds as
/// fast: vertical aim is the forearm and the wrist at the end of their reach,
/// and a look is clamped to a little under a quarter turn either way, so
/// there is less of it to travel. A judgement, argued in the report: yaw's
/// number scaled by the usual two-to-three ratio for vertical.
pub const PITCH_SPEED: i32 = deg(20);

/// **Pitch acceleration: 8 degrees a frame**, yaw's, at the same ratio.
pub const PITCH_ACCEL: i32 = deg(8);

/// **Confidence of the reaction test: two sigmas, and at least
/// [`EARLY_MIN`] early presses.** A hand that anticipates twice in a
/// hundred wind-ups is a hand; one that is early on a fifth of them is not.
/// One-sided: only *more* early answers than chance give are a charge.
pub const EARLY_SIGMAS: i32 = 2;

/// Fewest early defensive presses to bring a charge at all. Two are a
/// coincidence in any fight with a few dodges in it.
pub const EARLY_MIN: u32 = 3;

/// How many slides of the wind-ups along the tape make the chance
/// baseline: enough for a mean and a spread, few enough to be cheap.
pub const NULL_SHIFTS: usize = 40;

/// **How long an answer to an earlier wind-up may still be on its way, in
/// frames after that wind-up's reaction time: 30.** A press this late may be
/// the hunter finishing its answer to the *previous* move of a chain, and is
/// excused from the reaction test. Generous, so the test errs towards not
/// charging a hand.
pub const EXCUSE: usize = 30;

// ---------------------------------------------------------------------------
// What is reported
// ---------------------------------------------------------------------------

/// The rule a violation breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rule {
    /// A button released sooner than [`MIN_HOLD`] after it went down.
    Hold,
    /// A button pressed again sooner than [`MIN_GAP`] after it came up.
    Gap,
    /// More than [`BURST_PRESSES`] presses of one button in [`BURST_WINDOW`].
    Burst,
    /// More than [`SUSTAINED_PRESSES`] presses of one button in a second.
    Sustained,
    /// More than [`ACTION_PRESSES`] action presses, all buttons, in a second.
    Total,
    /// More than [`CHORD`] buttons going down on one frame.
    Chord,
    /// Yaw moved faster than [`YAW_SPEED`] in a frame.
    YawSpeed,
    /// Yaw's rate changed by more than [`YAW_ACCEL`] in a frame.
    YawAccel,
    /// Pitch moved faster than [`PITCH_SPEED`] in a frame.
    PitchSpeed,
    /// Pitch's rate changed by more than [`PITCH_ACCEL`] in a frame.
    PitchAccel,
    /// A defensive press inside the reaction delay after a wind-up, in a
    /// tape where there are more of them than chance allows.
    EarlyDefence,
}

impl Rule {
    pub const ALL: [Rule; 11] = [
        Rule::Hold,
        Rule::Gap,
        Rule::Burst,
        Rule::Sustained,
        Rule::Total,
        Rule::Chord,
        Rule::YawSpeed,
        Rule::YawAccel,
        Rule::PitchSpeed,
        Rule::PitchAccel,
        Rule::EarlyDefence,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Rule::Hold => "hold",
            Rule::Gap => "gap",
            Rule::Burst => "burst",
            Rule::Sustained => "sustained",
            Rule::Total => "total",
            Rule::Chord => "chord",
            Rule::YawSpeed => "yaw-speed",
            Rule::YawAccel => "yaw-accel",
            Rule::PitchSpeed => "pitch-speed",
            Rule::PitchAccel => "pitch-accel",
            Rule::EarlyDefence => "early-defence",
        }
    }

    /// Is the measure an angle, in wire units?
    fn angular(self) -> bool {
        matches!(
            self,
            Rule::YawSpeed | Rule::YawAccel | Rule::PitchSpeed | Rule::PitchAccel
        )
    }

    /// The limit, as the table prints it.
    pub fn limit(self) -> String {
        let d = |u: i32| format!("{:.0} deg/frame", u as f32 * 360.0 / TURN as f32);
        match self {
            Rule::Hold => format!(">= {MIN_HOLD} frames down"),
            Rule::Gap => format!(">= {MIN_GAP} frames up"),
            Rule::Burst => format!("<= {BURST_PRESSES} presses / {BURST_WINDOW} frames / button"),
            Rule::Sustained => format!("<= {SUSTAINED_PRESSES} presses / second / button"),
            Rule::Total => format!("<= {ACTION_PRESSES} action presses / second"),
            Rule::Chord => format!("<= {CHORD} new buttons on a frame"),
            Rule::YawSpeed => format!("<= {}", d(YAW_SPEED)),
            Rule::YawAccel => format!("<= {} change", d(YAW_ACCEL)),
            Rule::PitchSpeed => format!("<= {}", d(PITCH_SPEED)),
            Rule::PitchAccel => format!("<= {} change", d(PITCH_ACCEL)),
            Rule::EarlyDefence => format!(
                "chance + {EARLY_SIGMAS} sigma (>= {EARLY_MIN}) inside {REACTION} frames of a wind-up"
            ),
        }
    }

    /// The reason, in a sentence: what a hand cannot do.
    pub fn why(self) -> &'static str {
        match self {
            Rule::Hold => {
                "a finger cannot tap a switch in under ~40 ms; a one-frame press is software"
            }
            Rule::Gap => {
                "a finger must leave the switch and return; a held key that drops a frame is a flicker"
            }
            Rule::Burst => "jitter-clicking tops out at 10-14 a second for a moment",
            Rule::Sustained => "one finger keeps up ~6-8 a second for a second at a time",
            Rule::Total => {
                "alternating buttons beats the per-button cap; a player decides ~4 moves a second"
            }
            Rule::Chord => {
                "fingers do not land within a frame of each other unless they are a chord of three"
            }
            Rule::YawSpeed => {
                "a wrist flick peaks near 1800 degrees a second; a larger delta is a teleport"
            }
            Rule::YawAccel => {
                "an arm takes ~60 ms to reach flick speed and as long to stop; no snap, no reversal at speed"
            }
            Rule::PitchSpeed => {
                "vertical aim is slower than horizontal, and clamped short of a quarter turn"
            }
            Rule::PitchAccel => "as yaw's, at vertical's ratio",
            Rule::EarlyDefence => {
                "an input cannot answer a wind-up sooner than the reaction delay: too many early is prediction"
            }
        }
    }
}

/// One thing no hand could have done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Violation {
    /// The frame it happened on: the world's frame number, the one the
    /// tape's `first_frame` counts from.
    pub frame: u32,
    pub rule: Rule,
    /// Which button, for a rule about one; zero for the look.
    pub button: u16,
    /// What was measured and the limit it broke, in the rule's own units
    /// (frames, presses, wire units of angle). For [`Rule::EarlyDefence`],
    /// the lag after the wind-up and [`REACTION`].
    pub measured: i32,
    pub limit: i32,
}

impl Violation {
    fn new(frame: u32, rule: Rule, button: u16, measured: i32, limit: i32) -> Violation {
        Violation {
            frame,
            rule,
            button,
            measured,
            limit,
        }
    }

    /// One line: what, where and by how much.
    pub fn line(&self) -> String {
        let show = |v: i32| {
            if self.rule.angular() {
                format!("{:.1} deg", v as f32 * 360.0 / TURN as f32)
            } else {
                v.to_string()
            }
        };
        let button = if self.button == 0 {
            String::new()
        } else {
            format!(" [{}]", button_name(self.button))
        };
        format!(
            "frame {:>6}  {:<13}{}  {} vs limit {}",
            self.frame,
            self.rule.name(),
            button,
            show(self.measured),
            show(self.limit)
        )
    }
}

/// A button's name, for a line.
pub fn button_name(bit: u16) -> &'static str {
    match bit {
        Input::LEFT => "left",
        Input::RIGHT => "right",
        Input::SPECIAL => "Q",
        Input::SHIFT => "shift",
        Input::W => "W",
        Input::A => "A",
        Input::S => "S",
        Input::D => "D",
        Input::SPACE => "space",
        Input::CROUCH => "crouch",
        Input::MECHANIC => "E",
        Input::MIDDLE => "middle",
        Input::SIDE_A => "side-a",
        Input::SIDE_B => "side-b",
        Input::KEY_F => "F",
        Input::KEY_R => "R",
        _ => "?",
    }
}

/// The four movement keys: held, not pressed, so they are outside the
/// per-second action counts (the hold and gap rules still apply to them).
const MOVEMENT: u16 = Input::W | Input::A | Input::S | Input::D;

/// Every button, one bit each.
fn bits() -> impl Iterator<Item = u16> {
    (0..16).map(|b| 1u16 << b)
}

/// Which presses are **defensive** for a class: the dodge and the duck for
/// everyone, and the guard where there is one (the Bulwark's right click).
pub fn defensive(class: Class) -> u16 {
    let guard = if class == Class::Bulwark {
        Input::RIGHT
    } else {
        0
    };
    Input::SHIFT | Input::CROUCH | guard
}

// ---------------------------------------------------------------------------
// The mechanical audit
// ---------------------------------------------------------------------------

/// Every violation of the mechanical rules in one seat's inputs, in frame
/// order. `first` is the world frame the first input is for. The first
/// frame is the baseline: what was already held then, and where the look
/// already was, are the state the audit starts from.
pub fn audit_inputs(inputs: &[Input], first: u32) -> Vec<Violation> {
    let mut out = Vec::new();
    let n = inputs.len();
    if n == 0 {
        return out;
    }
    let at = |i: usize| first.wrapping_add(i as u32);

    // Buttons: edges, holds, gaps and the rates.
    for bit in bits() {
        // `down_since` is when it went down (None: down since before the
        // tape, or never); `up_since` when it came up (None: not seen up).
        let mut down_since: Option<usize> = None;
        let mut up_since: Option<usize> = None;
        let mut was = inputs[0].bits & bit != 0;
        let mut pressed: Vec<usize> = Vec::new();
        for (i, input) in inputs.iter().enumerate().skip(1) {
            let now = input.bits & bit != 0;
            if now && !was {
                if let Some(up) = up_since {
                    let gap = (i - up) as i32;
                    if gap < MIN_GAP {
                        out.push(Violation::new(at(i), Rule::Gap, bit, gap, MIN_GAP));
                    }
                }
                down_since = Some(i);
                pressed.push(i);
                let recent = |w: usize| pressed.iter().filter(|p| i - **p < w).count() as i32;
                if recent(BURST_WINDOW) > BURST_PRESSES {
                    let m = recent(BURST_WINDOW);
                    out.push(Violation::new(at(i), Rule::Burst, bit, m, BURST_PRESSES));
                }
                if recent(SECOND) > SUSTAINED_PRESSES {
                    let m = recent(SECOND);
                    out.push(Violation::new(
                        at(i),
                        Rule::Sustained,
                        bit,
                        m,
                        SUSTAINED_PRESSES,
                    ));
                }
            } else if !now && was {
                if let Some(down) = down_since {
                    let held = (i - down) as i32;
                    if held < MIN_HOLD {
                        out.push(Violation::new(at(i), Rule::Hold, bit, held, MIN_HOLD));
                    }
                }
                up_since = Some(i);
            }
            was = now;
        }
    }

    // Presses all together: the action total, and chords.
    let edges = |i: usize, mask: u16| -> u16 {
        if i == 0 {
            0
        } else {
            inputs[i].bits & !inputs[i - 1].bits & mask
        }
    };
    let mut recent_actions: std::collections::VecDeque<i32> = Default::default();
    for i in 0..n {
        let new = edges(i, u16::MAX).count_ones() as i32;
        if new > CHORD {
            out.push(Violation::new(at(i), Rule::Chord, 0, new, CHORD));
        }
        let actions = edges(i, !MOVEMENT).count_ones() as i32;
        recent_actions.push_back(actions);
        if recent_actions.len() > SECOND {
            recent_actions.pop_front();
        }
        let total: i32 = recent_actions.iter().sum();
        // On the frame a press takes it over, not every frame it stays over.
        if actions > 0 && total > ACTION_PRESSES {
            out.push(Violation::new(at(i), Rule::Total, 0, total, ACTION_PRESSES));
        }
    }

    // The look: speed and acceleration, in wire units, yaw wrapped.
    let mut yaw_rate = 0;
    let mut pitch_rate = 0;
    for i in 1..n {
        let dy = inputs[i].aim.wrapping_sub(inputs[i - 1].aim) as i16 as i32;
        let dp = inputs[i].pitch as i32 - inputs[i - 1].pitch as i32;
        if dy.abs() > YAW_SPEED {
            out.push(Violation::new(
                at(i),
                Rule::YawSpeed,
                0,
                dy.abs(),
                YAW_SPEED,
            ));
        }
        if i > 1 && (dy - yaw_rate).abs() > YAW_ACCEL {
            let m = (dy - yaw_rate).abs();
            out.push(Violation::new(at(i), Rule::YawAccel, 0, m, YAW_ACCEL));
        }
        if dp.abs() > PITCH_SPEED {
            let m = dp.abs();
            out.push(Violation::new(at(i), Rule::PitchSpeed, 0, m, PITCH_SPEED));
        }
        if i > 1 && (dp - pitch_rate).abs() > PITCH_ACCEL {
            let m = (dp - pitch_rate).abs();
            out.push(Violation::new(at(i), Rule::PitchAccel, 0, m, PITCH_ACCEL));
        }
        yaw_rate = dy;
        pitch_rate = dp;
    }

    out.sort_by_key(|v| (v.frame, v.rule));
    out
}

// ---------------------------------------------------------------------------
// The audit of a tape: the same, and the reaction
// ---------------------------------------------------------------------------

/// What auditing one seat of a tape found.
#[derive(Clone, Debug, Default)]
pub struct Audit {
    pub seat: usize,
    pub class: Option<Class>,
    /// Frames of input audited.
    pub frames: usize,
    /// Every violation, mechanical and reaction, in frame order.
    pub violations: Vec<Violation>,
    /// Creature wind-ups (and unannounced starts) seen on the replay.
    pub windups: u32,
    /// Defensive presses at all, and the ones inside the reaction delay
    /// after a wind-up that no earlier wind-up's answer excuses.
    pub defensive: u32,
    pub early: u32,
    /// How many early ones chance alone would put there, and how many it
    /// would take to be charged.
    pub expected_early: f32,
    pub allowed_early: f32,
}

impl Audit {
    pub fn clean(&self) -> bool {
        self.violations.is_empty()
    }

    pub fn count(&self, rule: Rule) -> usize {
        self.violations.iter().filter(|v| v.rule == rule).count()
    }

    /// Per rule: how many, the first and the worst.
    pub fn render(&self) -> String {
        let mut out = format!(
            "seat {} ({}): {} frames, {} wind-ups, {} defensive presses, {} early (chance {:.1}, allowed {:.1}) -- {}\n",
            self.seat,
            self.class.map_or("?", |c| c.name()),
            self.frames,
            self.windups,
            self.defensive,
            self.early,
            self.expected_early,
            self.allowed_early,
            if self.clean() {
                "a hand could have done it".to_string()
            } else {
                format!("{} violations", self.violations.len())
            }
        );
        for rule in Rule::ALL {
            let of: Vec<&Violation> = self.violations.iter().filter(|v| v.rule == rule).collect();
            let Some(first) = of.first() else { continue };
            // The worst is the furthest over the limit; for the two rules
            // that are floors it is the furthest under.
            let worst = of
                .iter()
                .copied()
                .max_by_key(|v| (v.measured - v.limit).abs())
                .unwrap_or(first);
            out.push_str(&format!(
                "  {:<13} x{:<6} first: {}\n                       worst: {}\n",
                rule.name(),
                of.len(),
                first.line(),
                worst.line()
            ));
            // Which buttons, for a rule about buttons: where to look.
            let mut by: Vec<(u16, usize)> = Vec::new();
            for v in of.iter().filter(|v| v.button != 0) {
                match by.iter_mut().find(|(b, _)| *b == v.button) {
                    Some((_, n)) => *n += 1,
                    None => by.push((v.button, 1)),
                }
            }
            by.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            if !by.is_empty() {
                let list: Vec<String> = by
                    .iter()
                    .map(|(b, n)| format!("{} {n}", button_name(*b)))
                    .collect();
                out.push_str(&format!("                       on: {}\n", list.join(", ")));
            }
        }
        out
    }
}

/// Audit one seat of a tape: the mechanical rules on its inputs, then the
/// tape replayed to find every creature's wind-up and the reaction rule.
/// `Err` when the tape's start does not rebuild (`Tape::world`).
pub fn audit_tape(tape: &Tape, seat: usize) -> Result<Audit, String> {
    let seat = seat.min(MAX_PLAYERS - 1);
    let inputs: Vec<Input> = tape.frames.iter().map(|f| f[seat]).collect();
    let class = tape.start.classes.get(seat).copied();
    let mut audit = Audit {
        seat,
        class,
        frames: inputs.len(),
        violations: audit_inputs(&inputs, tape.first_frame),
        ..Audit::default()
    };

    // Replay for the wind-ups. The same feed as `replay::judge`, because a
    // fight made any other way is not the fight the tape describes.
    let mut books = regions::Ledger::for_tape(tape, &tape.world()?, false);
    let mut starts: Vec<u32> = Vec::new();
    tape.play(&mut books, |before, _, after| {
        if before.players[seat].health <= 0 {
            return;
        }
        let begins = |d: sim::monster::Doing| {
            matches!(
                d,
                sim::monster::Doing::Startup { .. } | sim::monster::Doing::Active { .. }
            )
        };
        for (b, a) in before.monsters.iter().zip(after.monsters.iter()) {
            let (Some(b), Some(a)) = (b, a) else { continue };
            if begins(a.doing) && (!begins(b.doing) || a.doing.attacking() != b.doing.attacking()) {
                starts.push(after.frame);
            }
        }
    })?;
    starts.sort_unstable();
    audit.windups = starts.len() as u32;
    reaction(&mut audit, &inputs, tape.first_frame, &starts, class);
    audit.violations.sort_by_key(|v| (v.frame, v.rule));
    Ok(audit)
}

/// The reaction rule, on its own: `starts` are the world frames on which a
/// wind-up first shows, `inputs` the seat's, `first` the frame of the first.
pub fn reaction(
    audit: &mut Audit,
    inputs: &[Input],
    first: u32,
    starts: &[u32],
    class: Option<Class>,
) {
    let mask = defensive(class.unwrap_or(Class::Champion));
    let presses: Vec<usize> = (1..inputs.len())
        .filter(|k| inputs[*k].bits & !inputs[*k - 1].bits & mask != 0)
        .collect();
    audit.defensive = presses.len() as u32;
    if starts.is_empty() || inputs.is_empty() {
        return;
    }
    let frames: Vec<u32> = presses.iter().map(|k| first + *k as u32).collect();
    let n = inputs.len() as u32;

    let mut sorted = starts.to_vec();
    sorted.sort_unstable();
    let early = early_presses(&frames, &sorted);
    // The wind-ups that were answered early, once each however many presses.
    let mut hit: Vec<u32> = early.iter().map(|(_, e)| *e).collect();
    hit.dedup();
    audit.early = hit.len() as u32;

    // **What chance gives**, measured rather than modelled: the same
    // wind-ups slid along the same tape by an unrelated number of frames
    // (round the end), counted the same way. A hand that dodges every
    // fourteenth frame is early for everything whatever the creature does,
    // and so is its null. Presses that cluster, or repeat, are in the null
    // exactly as they are in the tape.
    let mut nulls: Vec<f32> = Vec::new();
    if n as usize > NULL_SHIFTS * 4 {
        for i in 1..=NULL_SHIFTS as u32 {
            let slide = i * n / (NULL_SHIFTS as u32 + 1);
            let mut slid: Vec<u32> = sorted
                .iter()
                .map(|e| first + (e - first + slide) % n)
                .collect();
            slid.sort_unstable();
            let mut hits: Vec<u32> = early_presses(&frames, &slid)
                .iter()
                .map(|(_, e)| *e)
                .collect();
            hits.dedup();
            nulls.push(hits.len() as f32);
        }
    }
    let mean = nulls.iter().sum::<f32>() / nulls.len().max(1) as f32;
    let var =
        nulls.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / nulls.len().max(1) as f32;
    audit.expected_early = mean;
    audit.allowed_early = mean + (EARLY_SIGMAS as f32 * var.sqrt()).max(1.0);

    if audit.early >= EARLY_MIN && audit.early as f32 > audit.allowed_early {
        for (frame, e) in early {
            audit.violations.push(Violation::new(
                frame,
                Rule::EarlyDefence,
                0,
                (frame - e) as i32,
                REACTION as i32,
            ));
        }
    }
}

/// The warning a press on frame `press` is too soon to answer: the first of
/// `starts` in `(press - REACTION, press]`. The rule itself, for one press; what
/// excuses one is [`early_presses`]'s (`play --sight screen` records them all).
pub fn too_soon(press: u32, starts: &[u32]) -> Option<u32> {
    starts
        .iter()
        .copied()
        .find(|e| press >= *e && press - *e < REACTION as u32)
}

/// Every defensive press (by world frame) that lands in `[e, e + REACTION)`
/// of a wind-up at `e` and that no *earlier* wind-up's answer explains, with
/// the wind-up. `starts` is sorted.
fn early_presses(presses: &[u32], starts: &[u32]) -> Vec<(u32, u32)> {
    let mut early = Vec::new();
    for &frame in presses {
        let Some(e) = too_soon(frame, starts) else {
            continue;
        };
        let explained = starts.iter().any(|e0| {
            *e0 < e && frame >= *e0 + REACTION as u32 && frame < *e0 + (REACTION + EXCUSE) as u32
        });
        if !explained {
            early.push((frame, e));
        }
    }
    early
}

/// Audit every seat that played: those the tape's start names that pressed
/// anything.
pub fn audit_seats(tape: &Tape) -> Result<Vec<Audit>, String> {
    let played = (tape.start.seats as usize).clamp(1, MAX_PLAYERS);
    (0..played)
        .filter(|s| tape.frames.iter().any(|f| f[*s] != Input::default()))
        .map(|s| audit_tape(tape, s))
        .collect()
}

/// The limits, as a table: rule, limit, reason.
pub fn table() -> String {
    let mut out = String::new();
    for rule in Rule::ALL {
        out.push_str(&format!(
            "{:<13} {:<62} {}\n",
            rule.name(),
            rule.limit(),
            rule.why()
        ));
    }
    out
}
