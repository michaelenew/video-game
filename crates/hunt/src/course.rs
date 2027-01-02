//! **Scripted runners of the challenge courses** (`sim::targets`): a good
//! one, whose time is the hunter's time, and a beginner.
//!
//! Neither is written for a course. Each reads the course's table and what is
//! on the screen (which targets stand, what each asks, where the runner is),
//! aims with `aim::look_onto`, and presses buttons. What it knows of its own
//! reach it learns the way a player's hands know it: it **rehearses** a
//! handful of gestures on a copy of the world and does the one that lands
//! soonest. When none lands it goes nearer. So a new course, or another
//! class's, needs nothing here.
//!
//! **Honest hands.** The good one stops to take in what is in front of it,
//! and turns its look no faster than a mouse is flicked, so that its time is
//! one a person can beat with practice rather than a tool-assisted one.
//!
//! The beginner takes the targets in the table's order, stops to look before
//! each gesture, walks, takes the first thing that would work, and every few
//! gestures presses the wrong button.

use sim::input::{Input, Travel};
use sim::replay::Tape;
use sim::state::{Action, World};
use sim::targets::{self, Mark, Use};
use sim::{Class, Fx, V3};

/// Who is running.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skill {
    Good,
    /// The timing walker: walks, jumps and taps, and nothing of the class's own.
    Beginner,
    /// **Test only**: a beginner allowed what a click plus something gives
    /// (takeoffs, held and air blows, the class's runs and the Reaver's dash)
    /// and no ability: every basic course is one it finishes.
    Able,
}

/// The mouse buttons, as the clicks lie: left, middle, right.
const BUTTONS: [u16; 3] = [Input::LEFT, Input::MIDDLE, Input::RIGHT];

/// Frames to take in the next target, and the fastest the look turns (the
/// wire's units a frame: 65536 is a whole turn).
const GOOD_LOOK: u16 = 14;
const GOOD_TURN: i32 = 1400;
const NEW_LOOK: (u16, u16) = (45, 40);
const NEW_TURN: i32 = 600;

/// The longest a rehearsal runs.
const REHEARSE: u16 = 110;
/// How long a button is held to its end.
const HELD: u16 = 40;

/// A second press inside one gesture, for a blow that takes two.
#[derive(Clone, Copy, Debug)]
pub struct Then {
    pub at: u16,
    pub button: u16,
}

/// One thing to do with the hands: jump or not, which button and when, for
/// how long, and whether to keep walking.
#[derive(Clone, Copy, Debug)]
pub struct Gesture {
    pub jump: bool,
    pub rush: bool,
    pub button: u16,
    pub at: u16,
    pub hold: u16,
    pub walk: bool,
    /// The first press is aimed at the floor under the target.
    pub floor: bool,
    /// Aimed at the farthest one standing, to take everything on the way.
    pub through: bool,
    pub then: Option<Then>,
    /// A press first, on nothing that matters: what a beat is kept from.
    pub lead: bool,
}

impl Gesture {
    /// The last frame any button of it is down.
    fn ends(&self) -> u16 {
        self.then.map_or(0, |t| t.at + 2).max(self.at + self.hold)
    }

    fn bits(&self, f: u16) -> u16 {
        let mut bits = 0;
        if self.jump && f < 14 {
            bits |= Input::SPACE;
        }
        if self.rush && f < 2 {
            bits |= Input::MECHANIC;
        }
        if (self.lead && f < 2) || (f >= self.at && f < self.at + self.hold) {
            bits |= self.button;
        }
        if self.walk && f < self.at {
            bits |= Input::W;
        }
        if let Some(t) = self.then
            && f >= t.at
            && f < t.at + 2
        {
            bits |= t.button;
        }
        bits
    }
}

pub struct Runner {
    who: usize,
    skill: Skill,
    seed: u32,
    /// The gesture under way, the target it is at, and its frame.
    doing: Option<(Gesture, usize, u16)>,
    /// Frames to stand and look.
    wait: u16,
    gestures: u32,
    /// Where it was a while ago, for noticing a wall.
    was: V3,
    stuck: u16,
    hop: u16,
    /// Where it is looking, and at which target it last was.
    aim: u16,
    at: usize,
    /// Frames into a script, and the part and failure count it began in: a
    /// new part, or a send-back, starts that part's script again.
    played: u16,
    part: (u8, u16),
    /// Where the Recruit's `first_cuts` run has got to.
    cuts: Cuts,
}

/// **The Recruit's run of `first_cuts` or `up`**, played off the course's own
/// script (`sim::targetcourses::recruit_cuts`: the yard's Recruit is bare-handed),
/// which reacts to where the runner is and so is a small driver rather than a
/// list of legs: the target it is on, the frame it jumped and the frame it
/// struck.
#[derive(Clone, Copy, Default)]
struct Cuts {
    target: usize,
    jumped: Option<u16>,
    struck: Option<u16>,
}

/// The most the look turns in a frame, the wire's units: what a flick of a
/// mouse is (the same bound `tests/first_cuts.rs` holds the script to).
const CUTS_TURN: i32 = 1400;

/// Where target `i` is aimed at: its middle.
fn middle(w: &World, i: usize) -> V3 {
    w.critters[i].body(w.critters.sp()).middle()
}

/// The look that puts the crosshair on target `i` from where the runner is.
fn look_at(w: &World, who: usize, i: usize) -> (u16, i16) {
    look(w, who, middle(w, i))
}

/// The look that puts the crosshair on `to`.
pub(crate) fn look(w: &World, who: usize, to: V3) -> (u16, i16) {
    let p = &w.players[who];
    let d = to.sub(p.pos);
    let aim = crate::turns_to_aim(sim::math::atan2_turns(d.z, d.x));
    let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, to);
    (aim, pitch)
}

/// Blows left on every target.
fn blows(w: &World) -> i32 {
    w.critters
        .iter()
        .map(|c| if c.alive() { c.health as i32 } else { 0 })
        .sum()
}

/// What rehearsing a gesture found.
struct Found {
    /// Blows it took off targets.
    took: i32,
    /// The frame the last of them came.
    frame: u16,
    /// The one aimed at lost a blow.
    mine: bool,
}

impl Runner {
    pub fn new(who: usize, skill: Skill) -> Runner {
        Runner {
            who,
            skill,
            seed: 0x9E37_79B9,
            doing: None,
            wait: 20,
            gestures: 0,
            was: V3::ZERO,
            stuck: 0,
            hop: 0,
            aim: 0,
            at: usize::MAX,
            played: 0,
            part: (0, 0),
            cuts: Cuts::default(),
        }
    }

    /// This frame of the Recruit's `first_cuts` script: walk at the target,
    /// jump and strike as its cut says.
    fn first_cuts(&mut self, w: &World) -> Input {
        let now = self.played;
        self.played += 1;
        let who = self.who;
        let course = w.standing_course().expect("a course stands").course;
        let mut cuts = self.cuts;
        while cuts.target < course.targets.len() && !w.critters[cuts.target].alive() {
            cuts = Cuts {
                target: cuts.target + 1,
                ..Cuts::default()
            };
        }
        let Some(target) = course.targets.get(cuts.target) else {
            self.cuts = cuts;
            return Input::default();
        };
        let cut =
            sim::targetcourses::recruit_cuts(course.slug).expect("a course of cuts")[cuts.target];
        let p = &w.players[who];
        let cm = |v: i32| Fx::ratio(v, 100);
        let [tx, ty, tz] = target.at;
        let (dx, dz) = (cm(tx).sub(p.pos.x), cm(tz).sub(p.pos.z));
        let apart = dx
            .mul(dx)
            .add(dz.mul(dz))
            .sqrt()
            .mul(Fx::from_int(100))
            .to_int();
        let mut bits = Input::W;
        if cut.after > 0 && apart <= cut.jump && cuts.jumped.is_none() {
            cuts.jumped = Some(now);
        }
        if let Some(j) = cuts.jumped
            && u32::from(now - j) < cut.hold
        {
            bits |= Input::SPACE;
        }
        let due = match (cut.after, cuts.jumped) {
            (0, _) => apart <= cut.swing,
            (after, Some(j)) => u32::from(now - j) >= after,
            (_, None) => false,
        };
        if due && cuts.struck.is_none_or(|s| now - s >= 30) {
            cuts.struck = Some(now);
            bits |= Input::LEFT;
        }
        let want = crate::turns_to_aim(sim::math::atan2_turns(dz, dx));
        let off = want.wrapping_sub(self.aim) as i16 as i32;
        self.aim = self
            .aim
            .wrapping_add(off.clamp(-CUTS_TURN, CUTS_TURN) as u16);
        let mid = V3::new(cm(tx), cm(ty + target.size[1] / 2), cm(tz));
        let pitch = sim::aim::look_onto_closely(p.pos, self.aim, p.aloft, p.clear, mid);
        self.cuts = cuts;
        Input::looking_at(bits, self.aim, pitch)
    }

    fn roll(&mut self, n: u32) -> u32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 16) % n
    }

    /// Which target to go for: the nearest, height counted twice; a beginner
    /// takes them as the table lists them.
    fn choose(&self, w: &World) -> Option<usize> {
        let p = &w.players[self.who];
        let now = w.standing_course()?;
        let up: Vec<usize> = (0..w.critters.len())
            .filter(|&i| w.critters[i].alive())
            .filter(|&i| {
                now.course
                    .targets
                    .get(w.critters[i].role as usize)
                    .is_none_or(|t| !t.wrong())
            })
            .collect();
        match self.skill {
            Skill::Beginner | Skill::Able => up.first().copied(),
            Skill::Good => up.into_iter().min_by_key(|&i| {
                let c = &w.critters[i];
                let flat = V3::new(c.pos.x.sub(p.pos.x), Fx::ZERO, c.pos.z.sub(p.pos.z));
                let high = c.pos.y.sub(p.pos.y).max(Fx::ZERO);
                // One begun is one to finish.
                let begun = w
                    .standing_course()
                    .and_then(|s| s.course.targets.get(c.role as usize))
                    .is_some_and(|t| c.health < t.blows as i16);
                let base = flat.flat_len().add(high).add(high).raw();
                if begun { base / 4 } else { base }
            }),
        }
    }

    /// Is target `i` partly broken and closing up again?
    fn mending(&self, w: &World, i: usize) -> bool {
        w.critters[i].alive() && w.critters[i].timer > 0
    }

    fn mark_of(&self, w: &World, i: usize) -> Mark {
        let c = &w.critters[i];
        w.standing_course()
            .and_then(|s| s.course.targets.get(c.role as usize))
            .map_or(Mark::STRAW, |t| t.asks(c.health))
    }

    /// The gestures that might answer a mark, the plainest first.
    fn gestures(&self, class: Class, mark: Mark) -> Vec<Gesture> {
        let mut out = Vec::new();
        let buttons: Vec<u16> = match mark.click {
            Some(c) => vec![BUTTONS[c as usize]],
            None => BUTTONS.to_vec(),
        };
        // **Every class's walker makes the blows a target asks for** (tap,
        // held, in the air) and moves by walking and jumping only: no takeoff
        // (a jump and a click as one move), no run-through of a held third,
        // no spear jump, no dash, no class gesture.
        let walker = self.skill == Skill::Beginner;
        if mark.using == Use::Beat {
            // When to press is found by trying: the beat is a stretch of it.
            for button in buttons {
                for at in (0..56).step_by(2) {
                    out.push(Gesture {
                        jump: false,
                        rush: false,
                        button,
                        at,
                        hold: 2,
                        walk: false,
                        floor: false,
                        through: false,
                        then: None,
                        lead: false,
                    });
                }
                // With no string running: throw one, then the beat of it.
                for at in (16..72).step_by(2) {
                    out.push(Gesture {
                        jump: false,
                        rush: false,
                        button,
                        at,
                        hold: 2,
                        walk: false,
                        floor: false,
                        through: false,
                        then: None,
                        lead: true,
                    });
                }
            }
            return out;
        }
        for button in buttons {
            let plain = Gesture {
                jump: false,
                rush: false,
                button,
                at: 0,
                hold: 2,
                walk: false,
                floor: false,
                through: false,
                then: None,
                lead: false,
            };
            if matches!(mark.using, Use::Any | Use::Tap) {
                out.push(plain);
                for at in [8, 16, 28] {
                    out.push(Gesture {
                        at,
                        walk: true,
                        ..plain
                    });
                }
            }
            // The held ones only where one is asked: finding what a
            // finisher reaches is left for a person to beat the time with.
            if matches!(mark.using, Use::Held) {
                out.push(Gesture {
                    hold: HELD,
                    ..plain
                });
                for at in [10, 24].into_iter().filter(|_| !walker) {
                    out.push(Gesture {
                        hold: HELD,
                        at,
                        walk: true,
                        ..plain
                    });
                }
            }
            if matches!(mark.using, Use::Takeoff | Use::Any) && !walker {
                out.push(Gesture {
                    jump: true,
                    ..plain
                });
                for at in [12, 22] {
                    out.push(Gesture {
                        jump: true,
                        at,
                        walk: true,
                        ..plain
                    });
                }
            }
            if matches!(mark.using, Use::Air | Use::Any) {
                for at in [10, 18, 26].into_iter().filter(|&at| !walker || at > 14) {
                    out.push(Gesture {
                        jump: true,
                        at,
                        ..plain
                    });
                }
            }
        }
        if !walker {
            out.extend(crate::course_plans::gestures(class, mark));
        }
        out
    }

    /// Do `g` at target `i` on a copy of the world and see what it takes.
    fn rehearse(&self, world: &World, g: Gesture, i: usize) -> Found {
        let mut w = world.clone();
        let before = blows(&w);
        let mine = w.critters[i].health;
        let mut found = Found {
            took: 0,
            frame: 0,
            mine: false,
        };
        let failures = |w: &World| w.standing_course().map_or(0, |s| s.failures);
        let failed_before = failures(&w);
        for f in 0..REHEARSE {
            let input = self.press(&w, g, i, f);
            self.step(&mut w, input);
            let now = before - blows(&w);
            if now > found.took {
                found.took = now;
                found.frame = f;
            }
            found.mine |= w.critters[i].health < mine;
            let p = &w.players[self.who];
            let idle = matches!(p.action, Action::Free)
                && p.grounded
                && w.effects.iter().all(Option::is_none);
            // A lance is still on its way with her hands free.
            let slow = p.class == Class::DualMage && f < g.ends() + 60;
            if idle && !slow && f > g.ends() + 4 {
                break;
            }
            // A gesture that fails the section is no good.
            if failures(&w) > failed_before {
                found.mine = false;
                break;
            }
            // Found, and nothing more coming soon.
            if found.mine && f > found.frame + 40 {
                break;
            }
        }
        found
    }

    fn press(&self, w: &World, g: Gesture, i: usize, f: u16) -> Input {
        let i = if g.through {
            let from = w.players[self.who].pos;
            (0..w.critters.len())
                .filter(|&k| w.critters[k].alive())
                .max_by_key(|&k| w.critters[k].pos.sub(from).flat_len().raw())
                .unwrap_or(i)
        } else {
            i
        };
        let mut to = middle(w, i);
        if g.floor && g.then.is_none_or(|t| f < t.at) {
            to.y = w.terrain().ground_under(w.critters[i].pos);
        }
        let (aim, pitch) = look(w, self.who, to);
        Input::looking_at(g.bits(f), aim, pitch)
    }

    fn step(&self, w: &mut World, input: Input) {
        let mut wire = [Input::default(); sim::state::MAX_PLAYERS];
        wire[self.who] = input;
        w.advance(wire);
    }

    /// This frame's input.
    pub fn input(&mut self, w: &World) -> Input {
        let Some(now) = w.standing_course() else {
            return Input::default();
        };
        if now.time.is_some() {
            return Input::default();
        }
        if self.skill == Skill::Good
            && let Some(script) = crate::course_plans::champion::script(
                now.course.slug,
                now.section,
                now.failures > 0,
            )
        {
            let part = if now.course.sections.is_empty() {
                (0, 0)
            } else {
                (now.section, now.failures)
            };
            if self.part != part {
                self.part = part;
                self.played = 0;
            }
            let f = self.played;
            self.played += 1;
            return script.input(f, &mut self.aim);
        }
        // The gauntlet's parts: each its own script, again after a send-back.
        if self.skill == Skill::Good
            && let Some(script) = crate::course_plans::gauntlet(now.course.slug, now.section)
        {
            if self.part != (now.section, now.failures) {
                self.part = (now.section, now.failures);
                self.played = 0;
            }
            let input = crate::course_plans::play(script, self.played as u32, w, self.who);
            self.played += 1;
            return input;
        }
        // The Recruit's first course is played off the course's own script.
        if self.skill == Skill::Good && sim::targetcourses::recruit_cuts(now.course.slug).is_some()
        {
            return self.first_cuts(w);
        }
        // The good runner of a course with a script plays the script.
        if self.skill == Skill::Good
            && let Some(script) = crate::course_plans::script(now.course.slug)
        {
            let input = crate::course_plans::play(script, self.played as u32, w, self.who);
            self.played += 1;
            return input;
        }
        if let Some((g, i, f)) = self.doing {
            let done = !w.critters[i].alive() && f >= g.at + 2;
            let p = &w.players[self.who];
            let over = f > g.ends() + 2 && matches!(p.action, Action::Free) && p.grounded;
            // A blow landed: the next can be thrown out of this one.
            // And a beginner who sees one closing up again presses on.
            let hurry = self.skill == Skill::Good || self.mending(w, i);
            let next = hurry && f > g.ends() && w.players[self.who].hit_used;
            if done || over || next || f >= REHEARSE {
                self.doing = None;
            } else {
                self.doing = Some((g, i, f + 1));
                return self.press(w, g, i, f);
            }
        }
        let Some(i) = self.choose(w) else {
            return Input::default();
        };
        let (want, pitch) = look_at(w, self.who, i);
        // Another target: take it in, and turn to it.
        if i != self.at {
            self.at = i;
            self.wait = match self.skill {
                Skill::Good => GOOD_LOOK,
                Skill::Beginner | Skill::Able => NEW_LOOK.0 + self.roll(NEW_LOOK.1 as u32) as u16,
            };
        }
        let turn = match self.skill {
            Skill::Good => GOOD_TURN,
            Skill::Beginner | Skill::Able => NEW_TURN,
        };
        let off = want.wrapping_sub(self.aim) as i16 as i32;
        self.aim = self.aim.wrapping_add(off.clamp(-turn, turn) as u16);
        let aim = self.aim;
        if self.wait > 0 || off.abs() > turn {
            self.wait = self.wait.saturating_sub(1);
            return Input::looking_at(0, aim, pitch);
        }
        let p = w.players[self.who];
        let flat = V3::new(
            w.critters[i].pos.x.sub(p.pos.x),
            Fx::ZERO,
            w.critters[i].pos.z.sub(p.pos.z),
        );
        let far = flat.flat_len();
        // In reach of something? Looked at every few frames.
        if far.raw() < Fx::from_int(14).raw() && w.frame % 3 == 0 {
            let mark = self.mark_of(w, i);
            let mut best: Option<(i32, Gesture)> = None;
            for g in self.gestures(now.course.class, mark) {
                let found = self.rehearse(w, g, i);
                if !found.mine {
                    continue;
                }
                let score = found.took * 40 - found.frame as i32;
                if best.is_none_or(|(b, _)| score > b) {
                    best = Some((score, g));
                }
                if self.skill != Skill::Good {
                    break;
                }
            }
            if let Some((_, mut g)) = best {
                self.gestures += 1;
                if self.skill != Skill::Good && self.gestures % 3 == 2 {
                    let k = BUTTONS.iter().position(|&b| b == g.button).unwrap_or(0);
                    g.button = BUTTONS[(k + 1 + self.roll(2) as usize) % 3];
                }
                self.doing = Some((g, i, 1));
                return self.press(w, g, i, 0);
            }
        }
        // Nearer, then -- and from right under a high one, back off and come
        // again, since a rising blow needs the ground to rise from.
        let mut bits = 0;
        let high = w.critters[i].pos.y.sub(p.pos.y).raw() > Fx::from_int(3).raw();
        if high && far.raw() < Fx::from_int(5).raw() && (w.frame / 90) % 2 == 1 {
            bits |= Input::S;
        } else if far.raw() > Fx::ratio(12, 10).raw() {
            bits |= Input::W;
        }
        if w.frame % 20 == 0 {
            let moved = p.pos.sub(self.was).flat_len();
            self.stuck = if moved.raw() < Fx::ONE.raw() && bits != 0 {
                self.stuck + 1
            } else {
                0
            };
            self.was = p.pos;
        }
        if self.stuck > 0 {
            // Up and over, going sideways if up was not enough.
            self.hop = (self.hop + 1) % 40;
            if self.hop < 14 {
                bits |= Input::SPACE;
            }
            if self.stuck > 2 {
                bits |= if (self.stuck / 4) % 2 == 0 {
                    Input::A
                } else {
                    Input::D
                };
            }
        }
        Input::looking_at(bits, aim, pitch)
    }
}

/// How one run went.
pub struct Ran {
    /// The course's time, in frames, if it was finished.
    pub time: Option<u32>,
    /// Frames the world was stepped.
    pub frames: u32,
    pub tape: Tape,
    pub world: World,
    /// Every input, in order.
    pub inputs: Vec<Input>,
}

/// Run course `number` with a runner of this skill, for at most `limit`
/// frames, recording it.
pub fn run(number: usize, skill: Skill, limit: u32) -> Ran {
    let course = targets::course(number);
    let mut w = World::yard([course.class], number);
    let mut tape = Tape::begin(&w, "hunt::course");
    let mut runner = Runner::new(0, skill);
    let mut frames = 0;
    let mut inputs = Vec::new();
    while frames < limit && w.standing_course().is_some_and(|s| s.time.is_none()) {
        let input = runner.input(&w);
        debug_assert_eq!(input.travel, Travel::NONE);
        inputs.push(input);
        tape.record(w.frame, [input]);
        w.advance([input]);
        frames += 1;
    }
    tape.finish(&w);
    Ran {
        time: w.standing_course().and_then(|s| s.time),
        frames,
        tape,
        world: w,
        inputs,
    }
}
