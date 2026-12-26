//! **The tuning report of the challenge courses**
//! (`docs/world/first-hour/courses-method.md`): who can finish each course,
//! how long it takes them, what medals follow and whether it passes the
//! page's bars. Driven by the course's table; no code is a course's own.
//!
//! **The shaky hands are the duel's levels** (`crate::duel::Level`): how far
//! a press is from its moment is that level's `slop`, how far the look is off
//! a quarter of its largest aim error (that one is a shot's spread, not a
//! hand's on a still target), and a share of presses land on the wrong
//! button. Each run is seeded, so the report says the same thing twice.

use sim::targetcourses::COURSES;
use sim::targets::{self, Course};

use crate::course::{Hands, Runner, Skill, Way};
use crate::duel::Level;

/// **A guess** at how many times the clean run a person takes to clear a
/// course the first time, in hundredths. The first evening of people says.
pub const PERSON_GUESS: u32 = 250;

/// Runs a strength of shaking.
pub const RUNS: u32 = 30;
/// Runs of each way of refusing the lesson.
pub const REFUSALS: u32 = 3;
/// The longest a course may take a beginner, and the longest any run goes.
pub const LIMIT: u32 = 60 * 90;

/// The three strengths, lightest first.
pub const STRENGTHS: [(&str, Level, u16); 3] = [
    ("light", Level::Normal, 2),
    ("middle", Level::Easy, 6),
    ("beginner", Level::Beginner, 12),
];

pub fn hands(level: Level, wrong: u16) -> Hands {
    let skill = level.skill();
    Hands {
        slop: skill.slop.max(0) as u16,
        // Turns in 16.16 are the wire's units.
        aim: (skill.aim_error.raw() / 4).max(0) as u16,
        wrong,
    }
}

/// One run: the course's time if it was finished inside `limit` frames.
pub fn time(
    number: usize,
    skill: Skill,
    hands: Hands,
    way: Way,
    seed: u32,
    limit: u32,
) -> Option<u32> {
    let course = targets::course(number);
    let mut w = sim::World::yard([course.class], number);
    let mut runner = Runner::new(0, skill).seeded(seed);
    runner.hands = hands;
    runner.way = way;
    for _ in 0..limit {
        let input = runner.input(&w);
        w.advance([input]);
        if let Some(t) = w.standing_course().and_then(|s| s.time) {
            return Some(t);
        }
    }
    None
}

/// What her two bars being out of level would have burned off her over one
/// run, by the Oven's own rule (`sim::dual`).
fn burned(number: usize, hands: Hands, seed: u32) -> i32 {
    let course = targets::course(number);
    if course.class != sim::Class::DualMage {
        return 0;
    }
    let mut w = sim::World::yard([course.class], number);
    let mut runner = Runner::new(0, Skill::Good).seeded(seed);
    runner.hands = hands;
    let mut burned = sim::Fx::ZERO;
    for _ in 0..LIMIT {
        let input = runner.input(&w);
        w.advance([input]);
        if let sim::class::Mechanic::Meter { dark, light, .. } = w.players[0].mechanic {
            let excess = dark
                .sub(light)
                .abs()
                .sub(sim::Fx::from_int(sim::tuning::meter_band()));
            if excess.raw() > 0 {
                let rate = sim::tuning::burn_gain()
                    .mul(excess)
                    .min(sim::tuning::burn_cap());
                burned = burned.add(rate.div(sim::Fx::from_int(sim::TICK_HZ as i32)));
            }
        }
        if w.standing_course().is_some_and(|s| s.time.is_some()) {
            break;
        }
    }
    burned.to_int()
}

/// `n` runs, on every core there is, in the order of their seeds.
fn many(
    number: usize,
    skill: Skill,
    hands: Hands,
    way: Way,
    n: u32,
    limit: u32,
) -> Vec<Option<u32>> {
    let cores = std::thread::available_parallelism().map_or(1, |c| c.get()) as u32;
    let mut out = vec![None; n as usize];
    for chunk in out.chunks_mut(cores as usize).enumerate() {
        let (k, chunk) = chunk;
        std::thread::scope(|scope| {
            for (j, slot) in chunk.iter_mut().enumerate() {
                let seed = k as u32 * cores + j as u32 + 1;
                scope.spawn(move || *slot = time(number, skill, hands, way, seed, limit));
            }
        });
    }
    out
}

/// The fastest of `n` practised runs: `slop` frames of difference, and
/// targets taken in other orders.
fn practised(number: usize, slop: u16, n: u32) -> Option<u32> {
    let hands = Hands {
        slop,
        ..Hands::default()
    };
    (1..=n)
        .filter_map(|seed| {
            let course = targets::course(number);
            let mut w = sim::World::yard([course.class], number);
            let mut runner = Runner::new(0, Skill::Good).seeded(seed * 31 + slop as u32);
            runner.hands = hands;
            runner.roam = 80;
            for _ in 0..LIMIT {
                let input = runner.input(&w);
                w.advance([input]);
                if let Some(t) = w.standing_course().and_then(|s| s.time) {
                    return Some(t);
                }
            }
            None
        })
        .min()
}

/// What a crowd of runs came to.
#[derive(Clone, Debug)]
pub struct Spread {
    pub runs: u32,
    /// The finished ones' times, fastest first.
    pub times: Vec<u32>,
}

impl Spread {
    fn of(all: Vec<Option<u32>>) -> Spread {
        let runs = all.len() as u32;
        let mut times: Vec<u32> = all.into_iter().flatten().collect();
        times.sort_unstable();
        Spread { runs, times }
    }

    pub fn finished(&self) -> u32 {
        self.times.len() as u32
    }

    /// The middle run's time, the unfinished ones counted as slowest.
    pub fn middle(&self) -> Option<u32> {
        self.times
            .get((self.runs as usize).saturating_sub(1) / 2)
            .copied()
    }

    pub fn best(&self) -> Option<u32> {
        self.times.first().copied()
    }

    pub fn worst(&self) -> Option<u32> {
        self.times.last().copied()
    }
}

/// A way of refusing the lesson, and how it went.
#[derive(Clone, Debug)]
pub struct Refusal {
    pub name: &'static str,
    pub spread: Spread,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub course: &'static Course,
    pub clean: Option<u32>,
    pub shaky: [Spread; 3],
    pub refusals: Vec<Refusal>,
    /// Health the Dual mage's burn would cost on a beginner's first clear,
    /// the middle run: nought for anybody else. The yard puts her health
    /// back, so she never pays it there.
    pub burn: i32,
}

/// The ways of not doing what `course` asks.
pub fn refusals_of(course: &Course) -> Vec<(&'static str, Way)> {
    let mut asked = [false; 3];
    for target in course.targets {
        for mark in target.marks {
            if let Some(click) = mark.click {
                asked[click as usize] = true;
            }
        }
    }
    let mut out = Vec::new();
    for (k, name) in ["only left", "only middle", "only right"]
        .into_iter()
        .enumerate()
    {
        // A button that is all the course asks for is not a refusal.
        if asked != std::array::from_fn(|j| j == k) {
            out.push((name, Way::Only(k)));
        }
    }
    out.push(("never the one asked", Way::Other));
    out.push(("mashing", Way::Mash));
    out.push(("no timing", Way::Untimed));
    out
}

impl Row {
    /// The course judged, with `runs` of each shaking strength.
    pub fn of(number: usize, runs: u32) -> Row {
        let course = &COURSES[number];
        // **The best that can be done**: the good runner's one run, or the
        // fastest of many more with a practised hand's few frames of
        // difference and other orders through the field, which one greedy
        // run does not find.
        let once = time(number, Skill::Good, Hands::default(), Way::Right, 0, LIMIT);
        let clean = once.map(|t| {
            [1, 2, 4]
                .into_iter()
                .filter_map(|slop| practised(number, slop, runs.max(10)))
                .fold(t, u32::min)
        });
        let shaky = STRENGTHS.map(|(_, level, wrong)| {
            Spread::of(many(
                number,
                Skill::Good,
                hands(level, wrong),
                Way::Right,
                runs,
                LIMIT,
            ))
        });
        // Twice the hunter's time is the bar, so no refusal is run past it.
        let limit = (course.hunter() * 2 + 1).min(LIMIT);
        let refusals = refusals_of(course)
            .into_iter()
            .map(|(name, way)| Refusal {
                name,
                spread: Spread::of(many(
                    number,
                    Skill::Good,
                    Hands::default(),
                    way,
                    REFUSALS,
                    limit,
                )),
            })
            .collect();
        let beginner = hands(STRENGTHS[2].1, STRENGTHS[2].2);
        let mut burns: Vec<i32> = (1..=runs)
            .map(|seed| burned(number, beginner, seed))
            .collect();
        burns.sort_unstable();
        let burn = burns.get(burns.len() / 2).copied().unwrap_or(0);
        Row {
            course,
            burn,
            clean,
            shaky,
            refusals,
        }
    }

    /// Gold, silver, bronze, in frames; finishing at all is done.
    pub fn medals(&self) -> [Option<u32>; 3] {
        [
            self.clean.map(|t| t * 11 / 10),
            self.shaky[0].middle(),
            self.shaky[2].middle(),
        ]
    }

    /// Gold, silver and bronze are not in that order: the clean runner is
    /// not the fastest there is on this course, and the medals say nothing.
    pub fn medals_out_of_order(&self) -> bool {
        match self.medals() {
            [Some(g), Some(s), Some(b)] => g > s || s > b,
            _ => true,
        }
    }

    /// The refusals that got through in good time.
    pub fn got_through(&self) -> Vec<&'static str> {
        self.refusals
            .iter()
            .filter(|r| r.spread.finished() > 0)
            .map(|r| r.name)
            .collect()
    }

    /// The page's four bars. A course of one section has nothing for the
    /// fourth to say, and the first's three tries are its one.
    pub fn bars(&self) -> [bool; 4] {
        [
            self.shaky[2].middle().is_some_and(|t| t <= LIMIT),
            self.clean.is_some(),
            self.got_through().is_empty(),
            true,
        ]
    }
}
