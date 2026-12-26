//! **The skill knob: a clumsier hand for the bot**, seeded, from 100 (what the bot always was:
//! every hop the rehearsal found, made as rehearsed) down to 0 (a player who is bad at this).
//!
//! The round 12 walks could not tell us whether a person can *make* the hops of a course, only
//! whether the course can be found: the bot never mistimes a jump. This puts back what a person
//! gets wrong, and only there -- **through the inputs, after the plan and before the hand
//! governor** (`hunt::hand`, which every input already goes through). The planner still rehearses
//! with a perfect hand on its cloned worlds (it is the bot's idea of what is possible, as a
//! player's is of what looks possible); what is *played* is the clumsy one, so a hop that was
//! rehearsed whole can come up short, and the bot finds itself on the wrong stone and plans again,
//! as a person does. Nothing in `sim` knows.
//!
//! What goes wrong, with `c = (100 - skill) / 100`:
//!
//! * **heading**: the way faced wanders off the planned heading, a slow drift (a random walk
//!   pulled back to nothing) of up to `HEADING_DEG * c` degrees either side;
//! * **a late jump**: the press comes `1..=LATE * c` frames after the edge, with chance
//!   `LATE_P * c` -- the body has run on;
//! * **a short hold**: the jump is let go after `3..=17` frames (a hop's full height wants it held),
//!   with chance `SHORT_P * c`;
//! * **a missed run-up**: the stick is let go for `3..=11` frames as the jump is pressed (the run
//!   is lost), with chance `LOSE_P * c`.
//!
//! All of it is drawn from a xorshift generator seeded by the tool's `seed` and the frame a run
//! began on, so **a run is reproducible and is a function of the world it starts from**: the same
//! seed from the same place plays the same way, however the session got there (a `fork` included).
//! At 100 the generator is never touched and the bot is byte for byte what it was.

use sim::Input;

/// Degrees either side the heading may wander at skill 0.
const HEADING_DEG: f32 = 14.0;
/// The longest a jump press is late at skill 0, frames.
const LATE: f32 = 10.0;
/// The chance of a late press at skill 0.
const LATE_P: f32 = 0.7;
/// The chance of a short hold at skill 0.
const SHORT_P: f32 = 0.5;
/// The chance of a lost run-up at skill 0.
const LOSE_P: f32 = 0.4;

/// What the tool is set to: `skill <0..100> [seed <n>]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skill {
    /// 100 is the perfect hand, 0 the clumsiest.
    pub level: u8,
    pub seed: u32,
}

impl Default for Skill {
    fn default() -> Self {
        Skill {
            level: 100,
            seed: 0,
        }
    }
}

impl Skill {
    /// `skill`'s words: a level and an optional `seed <n>`.
    pub(crate) fn parse(words: &[&str]) -> Result<(Option<u8>, Option<u32>), String> {
        let mut level = None;
        let mut seed = None;
        let mut i = 0;
        while i < words.len() {
            if words[i] == "seed" {
                let n = words
                    .get(i + 1)
                    .and_then(|w| w.parse::<u32>().ok())
                    .ok_or("seed wants a whole number")?;
                seed = Some(n);
                i += 2;
            } else {
                let n = words[i].parse::<u32>().ok().filter(|n| *n <= 100).ok_or(
                    "skill is a whole number from 0 (clumsiest) to 100 (the bot as it was)",
                )?;
                level = Some(n as u8);
                i += 1;
            }
        }
        Ok((level, seed))
    }
}

/// A run's hand: the generator and what a mistake in progress is doing.
#[derive(Clone, Debug, Default)]
pub(crate) struct Clumsy {
    rng: u64,
    /// The heading's drift, in the wire's sixteenths of a turn.
    err: f32,
    prev_jump: bool,
    /// Frames the press is still to be held back.
    late: i32,
    /// Frames since the press went through.
    held: i32,
    /// Let go of the jump after this many frames.
    cut: Option<i32>,
    /// Frames the stick is still let go of.
    lose: i32,
}

impl Clumsy {
    /// The hand for a run that begins on `frame`.
    pub(crate) fn for_run(skill: Skill, frame: u32) -> Clumsy {
        let mut c = Clumsy {
            rng: (u64::from(skill.seed) << 32 | u64::from(frame))
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ 0xD1B5_4A32_D192_ED03,
            ..Clumsy::default()
        };
        for _ in 0..4 {
            c.next();
        }
        c
    }

    fn next(&mut self) -> u64 {
        let mut x = self.rng | 1;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// An integer in `lo..=hi`.
    fn between(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.unit() * (hi - lo + 1) as f32) as i32
    }

    /// What this hand does with the input the plan wants this frame.
    pub(crate) fn apply(&mut self, skill: u8, mut input: Input) -> Input {
        if skill >= 100 {
            return input;
        }
        let c = f32::from(100 - skill) / 100.0;
        // Heading: a drift pulled back toward the plan.
        let sd = c * HEADING_DEG / 360.0 * 65536.0;
        self.err += (self.unit() * 2.0 - 1.0) * sd * 0.385 - self.err / 40.0;
        self.err = self.err.clamp(-3.0 * sd, 3.0 * sd);
        input.aim = (i32::from(input.aim) + self.err.round() as i32) as u16;
        // Jump.
        let want = input.bits & Input::SPACE != 0;
        if want && !self.prev_jump {
            self.held = 0;
            self.late = if self.unit() < LATE_P * c {
                self.between(1, (LATE * c).ceil().max(1.0) as i32)
            } else {
                0
            };
            self.cut = (self.unit() < SHORT_P * c).then(|| self.between(3, 17));
            self.lose = if self.unit() < LOSE_P * c {
                self.between(3, 11)
            } else {
                0
            };
        }
        self.prev_jump = want;
        if want {
            if self.late > 0 {
                self.late -= 1;
                input.bits &= !Input::SPACE;
            } else {
                self.held += 1;
                if self.cut.is_some_and(|k| self.held > k) {
                    input.bits &= !Input::SPACE;
                }
            }
            if self.lose > 0 {
                self.lose -= 1;
                input.bits &= !Input::W;
            }
        }
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_perfect_hand_changes_nothing() {
        let mut h = Clumsy::for_run(Skill::default(), 5);
        let i = Input::looking_at(Input::W | Input::SPACE, 1234, 0);
        for _ in 0..50 {
            assert_eq!(h.apply(100, i), i);
        }
    }

    #[test]
    fn the_same_seed_and_frame_make_the_same_mistakes() {
        let run = |seed: u32, frame: u32| {
            let mut h = Clumsy::for_run(Skill { level: 40, seed }, frame);
            (0..200)
                .map(|f| {
                    let bits = Input::W | if f > 20 { Input::SPACE } else { 0 };
                    let o = h.apply(40, Input::looking_at(bits, 1000, 0));
                    (o.bits, o.aim)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(3, 100), run(3, 100));
        assert_ne!(run(3, 100), run(4, 100));
        assert_ne!(run(3, 100), run(3, 101));
    }

    #[test]
    fn a_clumsier_hand_is_wronger() {
        let off = |skill: u8| {
            let mut sum = 0i64;
            for seed in 0..20 {
                let mut h = Clumsy::for_run(Skill { level: skill, seed }, 7);
                for _ in 0..300 {
                    let o = h.apply(skill, Input::looking_at(Input::W, 1000, 0));
                    sum += i64::from((i32::from(o.aim) - 1000).abs());
                }
            }
            sum
        };
        assert!(off(0) > off(50) && off(50) > off(90) && off(100) == 0);
    }
}
