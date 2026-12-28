//! **The five mechanic courses each need the mechanic they teach**: each
//! course's own script (`hunt::course::Runner`, the good run) is played with
//! the taught input withheld, and the part it belongs to must not be done.
//! "Testing a finished course is fine" (the owner, 2026-12-28); nothing is
//! searched for -- the script is the course's, with one input taken out.
//!
//! One row a course, naming the kind of gate:
//!
//! - **hard**: without it the part is never completed, within the time given;
//! - **clock**: it can be done but is too slow, and the part sends her back;
//! - **reward**: it completes, and misses gold by the margin stated.
//!
//! A control run first: with nothing withheld the script finishes at its good
//! time, so a row's failure is the withheld input's and not the harness's.

use hunt::course::{Runner, Skill};
use sim::input::Input;
use sim::{World, targets};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Gate {
    Hard,
    Clock,
    #[allow(dead_code)]
    Reward,
}

struct Row {
    slug: &'static str,
    gate: Gate,
    /// What is taken out of the script.
    withheld: &'static str,
    /// Which part it belongs to, and how many frames the run is given.
    part: u8,
    frames: u32,
    /// The mask: the input as the script made it, and what is left.
    mask: fn(&World, &mut Held, Input) -> Input,
}

/// How long each button has been held, for a mask that turns holds to taps.
#[derive(Default)]
struct Held([u32; 3]);

const ROWS: [Row; 5] = [
    Row {
        slug: "chain_jump",
        gate: Gate::Hard,
        withheld: "Space during the second part (the jump as the ride arrives)",
        part: 1,
        frames: 1500,
        mask: |w, _, i| {
            if part(w) == 1 {
                without(i, Input::SPACE)
            } else {
                i
            }
        },
    },
    Row {
        slug: "structure",
        gate: Gate::Hard,
        withheld: "the stones (every left click)",
        part: 0,
        frames: 1500,
        mask: |_, _, i| without(i, Input::LEFT),
    },
    Row {
        slug: "finisher",
        gate: Gate::Hard,
        withheld: "the hold on the third link (every hold becomes a tap)",
        part: 0,
        frames: 1500,
        mask: |_, held, i| taps(held, i),
    },
    Row {
        slug: "zip",
        gate: Gate::Hard,
        withheld: "the left tap that zips, in the first part",
        part: 0,
        frames: 1500,
        mask: |w, _, i| {
            if part(w) == 0 {
                without(i, Input::LEFT)
            } else {
                i
            }
        },
    },
    Row {
        slug: "dash_jump",
        gate: Gate::Clock,
        withheld: "Space in the third part (the jump as she arrives at the shadow)",
        part: 2,
        frames: 2400,
        mask: |w, _, i| {
            if part(w) == 2 {
                without(i, Input::SPACE)
            } else {
                i
            }
        },
    },
];

fn part(w: &World) -> u8 {
    w.standing_course().map_or(0, |s| s.section)
}

fn without(mut i: Input, bits: u16) -> Input {
    i.bits &= !bits;
    i
}

/// A press is two frames: a button held longer is let go.
fn taps(held: &mut Held, mut i: Input) -> Input {
    for (n, bit) in [Input::LEFT, Input::MIDDLE, Input::RIGHT]
        .into_iter()
        .enumerate()
    {
        if i.bits & bit != 0 {
            held.0[n] += 1;
            if held.0[n] > 2 {
                i.bits &= !bit;
            }
        } else {
            held.0[n] = 0;
        }
    }
    i
}

struct Ran {
    time: Option<u32>,
    sent_back: u16,
    part: u8,
}

fn play(slug: &str, frames: u32, mask: Option<&Row>) -> Ran {
    let n = targets::named(slug).unwrap();
    let c = targets::course(n);
    let mut w = World::yard([c.class], n);
    let mut runner = Runner::new(0, Skill::Good);
    let mut held = Held::default();
    for _ in 0..frames {
        let mut input = runner.input(&w);
        if let Some(row) = mask {
            input = (row.mask)(&w, &mut held, input);
        }
        w.advance([input]);
        if w.standing_course().is_some_and(|s| s.time.is_some()) {
            break;
        }
    }
    let s = w.standing_course().unwrap();
    Ran {
        time: s.time,
        sent_back: s.failures,
        part: s.section,
    }
}

#[test]
fn each_mechanic_course_needs_what_it_teaches() {
    for row in &ROWS {
        let course = targets::course(targets::named(row.slug).unwrap());
        let control = play(row.slug, 1500, None);
        let good = control
            .time
            .unwrap_or_else(|| panic!("{}: the script finishes", row.slug));
        assert_eq!(
            control.sent_back, 0,
            "{}: the script is never sent back",
            row.slug
        );
        assert!(
            good <= course.medal_times()[0],
            "{}: gold is its good time",
            row.slug
        );
        let ran = play(row.slug, row.frames, Some(row));
        println!(
            "{:11} {:?}: without {} -> finished {:?}, sent back {}, still in part {} after {} frames (good {} frames)",
            row.slug, row.gate, row.withheld, ran.time, ran.sent_back, ran.part, row.frames, good
        );
        match row.gate {
            Gate::Hard => assert!(
                ran.time.is_none() && ran.part <= row.part,
                "{}: finished or got past part {} without {}",
                row.slug,
                row.part,
                row.withheld
            ),
            // Too slow: the part's clock sends her back, over and over.
            Gate::Clock => assert!(
                ran.time.is_none() && ran.sent_back >= 1,
                "{}: without {} she was sent back {} times (the part's clock ran out)",
                row.slug,
                row.withheld,
                ran.sent_back
            ),
            Gate::Reward => {
                let gold = course.medal_times()[0];
                let t = ran.time.expect("a reward gate finishes");
                assert!(
                    t > gold + gold / 4,
                    "{}: {t} frames does not miss gold {gold} by a quarter",
                    row.slug
                );
            }
        }
    }
}
