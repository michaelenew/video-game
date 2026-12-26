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
    Beginner,
}

/// **Hands that shake** (`courses-method.md`): how far a press is from when
/// it was meant, how far the look is off, and how often the wrong button
/// goes down. Nought all round is the good player's.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Hands {
    /// Frames early or late, at most.
    pub slop: u16,
    /// The most the look is off by, in the wire's units (65536 a turn).
    pub aim: u16,
    /// Percent of presses on another button.
    pub wrong: u16,
}

/// **Whether the runner does what the course teaches**, or refuses it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Way {
    #[default]
    Right,
    /// Nothing but this click (0 left, 1 middle, 2 right), however asked.
    Only(usize),
    /// Some other click than the one asked, every time.
    Other,
    /// The right click, at no particular moment, never held, never jumped.
    Untimed,
    /// Buttons hammered at whatever is nearest.
    Mash,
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
const REHEARSE: u16 = 180;
/// How long a button is held to its end.
const HELD: u16 = 40;

/// A second press inside one gesture, for the classes whose blows are two:
/// when, which button, for how long, and whether it is aimed at the floor.
#[derive(Clone, Copy, Debug)]
pub struct Then {
    pub at: u16,
    pub button: u16,
    pub hold: u16,
    pub floor: bool,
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
    /// Aimed at the floor under the target, not its middle.
    pub floor: bool,
    /// Aimed at the farthest one standing, to take everything on the way.
    pub through: bool,
    pub then: Option<Then>,
}

impl Gesture {
    /// The plain press of `button`, at once.
    pub const fn tap(button: u16) -> Gesture {
        Gesture {
            jump: false,
            rush: false,
            button,
            at: 0,
            hold: 2,
            walk: false,
            floor: false,
            through: false,
            then: None,
        }
    }

    /// The last frame any button of it is down.
    fn ends(&self) -> u16 {
        self.then
            .map_or(0, |t| t.at + t.hold)
            .max(self.at + self.hold)
    }

    /// Is it aimed at the floor on frame `f`?
    fn low(&self, f: u16) -> bool {
        match self.then {
            Some(t) if f >= t.at => t.floor,
            _ => self.floor,
        }
    }

    fn bits(&self, f: u16) -> u16 {
        let mut bits = 0;
        if self.jump && f < 14 {
            bits |= Input::SPACE;
        }
        if self.rush && f < 2 {
            bits |= Input::MECHANIC;
        }
        if f >= self.at && f < self.at + self.hold {
            bits |= self.button;
        }
        if self.walk && f < self.at {
            bits |= Input::W;
        }
        if let Some(t) = self.then
            && f >= t.at
            && f < t.at + t.hold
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
    pub hands: Hands,
    pub way: Way,
    /// How far the look is off for the press under way.
    off: (i16, i16),
    /// Percent of targets taken second nearest first: how a practised run
    /// tries another order.
    pub roam: u32,
    /// The seed it was given, for that.
    first: u32,
}

/// Where target `i` is aimed at: its middle.
fn middle(w: &World, i: usize) -> V3 {
    w.critters[i].body(w.critters.sp()).middle()
}

/// The look that puts the crosshair on target `i` from where the runner is.
fn look_at(w: &World, who: usize, i: usize) -> (u16, i16) {
    look(w, who, middle(w, i))
}

/// The standing target farthest from the runner.
fn farthest(w: &World, who: usize) -> usize {
    let p = w.players[who].pos;
    (0..w.critters.len())
        .filter(|&i| w.critters[i].alive())
        .max_by_key(|&i| w.critters[i].pos.sub(p).flat_len().raw())
        .unwrap_or(0)
}

/// The floor under target `i`.
fn under(w: &World, i: usize) -> V3 {
    let mut at = w.critters[i].pos;
    at.y = w.terrain().ground_under(at);
    at
}

/// The look that puts the crosshair on `to`.
fn look(w: &World, who: usize, to: V3) -> (u16, i16) {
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
            hands: Hands::default(),
            way: Way::Right,
            off: (0, 0),
            roam: 0,
            first: 0,
        }
    }

    /// Another run of the same player: its hands shake differently.
    pub fn seeded(mut self, seed: u32) -> Runner {
        self.seed = 0x9E37_79B9 ^ seed.wrapping_mul(0x2545_F491);
        self.first = self.seed;
        for _ in 0..4 {
            self.roll(2);
        }
        self
    }

    /// Up to `n` either way.
    fn about(&mut self, n: u16) -> i32 {
        if n == 0 {
            return 0;
        }
        self.roll(2 * n as u32 + 1) as i32 - n as i32
    }

    /// **The gesture as these hands throw it**: the rehearsal knew what
    /// would land; this is what goes to the buttons.
    fn spoil(&mut self, mut g: Gesture) -> Gesture {
        let h = self.hands;
        let button = BUTTONS.iter().position(|&b| b == g.button).unwrap_or(0);
        if h.slop > 0 {
            // Late by the slop on the average, so that it can be early too.
            g.at = (g.at as i32 + h.slop as i32 + self.about(h.slop)).max(0) as u16;
            g.hold = (g.hold as i32 + self.about(h.slop)).max(2) as u16;
        }
        if let Some(t) = &mut g.then {
            if h.slop > 0 {
                t.at = (t.at as i32 + h.slop as i32 + self.about(h.slop)).max(0) as u16;
            }
        }
        if h.wrong > 0 && self.roll(100) < h.wrong as u32 {
            g.button = BUTTONS[(button + 1 + self.roll(2) as usize) % 3];
        }
        self.off = (self.about(h.aim) as i16, self.about(h.aim) as i16);
        // Who refuses the lesson presses one thing.
        if matches!(self.way, Way::Only(_) | Way::Other | Way::Untimed) {
            g.then = None;
        }
        match self.way {
            Way::Right | Way::Mash => {}
            Way::Only(k) => g.button = BUTTONS[k % 3],
            Way::Other => g.button = BUTTONS[(button + 1 + self.roll(2) as usize) % 3],
            Way::Untimed => {
                g.at = self.roll(45) as u16;
                g.hold = 2;
                g.jump = false;
                g.rush = false;
            }
        }
        g
    }

    /// The look as it goes out: off by what these hands are off by.
    fn shaken(&self, mut input: Input) -> Input {
        input.aim = input.aim.wrapping_add(self.off.0 as u16);
        input.pitch = input.pitch.wrapping_add(self.off.1);
        input
    }

    /// **Hammering**: a button or another every few frames, jumping now and
    /// then, at whatever is nearest.
    fn mash(&mut self, w: &World, i: usize) -> Input {
        let (aim, pitch) = look_at(w, self.who, i);
        let p = &w.players[self.who];
        let to = w.critters[i].pos.sub(p.pos);
        let mut bits = 0;
        if to.flat_len().raw() > Fx::from_int(2).raw() {
            bits |= Input::W;
        }
        if w.frame % 10 < 3 {
            bits |= BUTTONS[(w.frame / 10 * 7).wrapping_add(self.seed) as usize % 3];
        }
        if (w.frame / 45).wrapping_add(self.seed).is_multiple_of(3) && w.frame % 45 < 10 {
            bits |= Input::SPACE;
        }
        Input::looking_at(bits, aim, pitch)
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
        let up: Vec<usize> = (0..w.critters.len())
            .filter(|&i| w.critters[i].alive())
            .collect();
        match self.skill {
            Skill::Beginner => up.first().copied(),
            Skill::Good => up.into_iter().min_by_key(|&i| {
                let c = &w.critters[i];
                let flat = V3::new(c.pos.x.sub(p.pos.x), Fx::ZERO, c.pos.z.sub(p.pos.z));
                let high = c.pos.y.sub(p.pos.y).max(Fx::ZERO);
                // One begun is one to finish.
                let begun = w
                    .standing_course()
                    .and_then(|s| s.course.targets.get(c.role as usize))
                    .is_some_and(|t| c.health < t.blows as i16);
                let mut base = flat.flat_len().add(high).add(high).raw();
                if self.roam > 0 {
                    // The same for a target all run through.
                    let mix = self
                        .first
                        .wrapping_add(c.role as u32 + 1)
                        .wrapping_mul(0x9E37_79B1);
                    base += base / 100 * ((mix >> 16) % (self.roam + 1)) as i32;
                }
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
        let good = self.skill == Skill::Good;
        for button in buttons {
            let plain = Gesture::tap(button);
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
                for at in [10, 24] {
                    out.push(Gesture {
                        hold: HELD,
                        at,
                        walk: true,
                        ..plain
                    });
                }
            }
            if matches!(mark.using, Use::Takeoff | Use::Any) {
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
                for at in [10, 18, 26] {
                    out.push(Gesture {
                        jump: true,
                        at,
                        ..plain
                    });
                }
            }
            if good && matches!(mark.using, Use::Any | Use::Tap) {
                out.push(Gesture {
                    rush: true,
                    at: 6,
                    ..plain
                });
            }
        }
        // The same again at the floor under it, for what comes up from there.
        let low: Vec<Gesture> = out
            .iter()
            .filter(|g| !g.walk)
            .map(|g| Gesture { floor: true, ..*g })
            .collect();
        out.extend(low);
        out.extend(crate::course_plans::gestures(class, mark));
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
            // A storm or a lance is still on its way with her hands free.
            let slow = w.players[self.who].class == Class::DualMage && f < g.ends() + 60;
            if idle && !slow && f > g.ends() + 4 {
                break;
            }
            // Found, and nothing more coming soon.
            if found.mine && f > found.frame + 30 {
                break;
            }
        }
        found
    }

    fn press(&self, w: &World, g: Gesture, i: usize, f: u16) -> Input {
        let at = if g.through { farthest(w, self.who) } else { i };
        let to = if g.low(f) {
            under(w, at)
        } else {
            middle(w, at)
        };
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
                let input = self.press(w, g, i, f);
                return self.shaken(input);
            }
        }
        let Some(i) = self.choose(w) else {
            return Input::default();
        };
        if self.way == Way::Mash {
            return self.mash(w, i);
        }
        let (want, pitch) = look_at(w, self.who, i);
        // Another target: take it in, and turn to it.
        if i != self.at {
            self.at = i;
            self.wait = match self.skill {
                Skill::Good => GOOD_LOOK,
                Skill::Beginner => NEW_LOOK.0 + self.roll(NEW_LOOK.1 as u32) as u16,
            };
        }
        let turn = match self.skill {
            Skill::Good => GOOD_TURN,
            Skill::Beginner => NEW_TURN,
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
        if far.raw() < Fx::from_int(14).raw() && w.frame.is_multiple_of(3) {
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
                if self.skill == Skill::Beginner {
                    break;
                }
            }
            if let Some((_, mut g)) = best {
                self.gestures += 1;
                if self.skill == Skill::Beginner && self.gestures % 3 == 2 {
                    let k = BUTTONS.iter().position(|&b| b == g.button).unwrap_or(0);
                    g.button = BUTTONS[(k + 1 + self.roll(2) as usize) % 3];
                }
                let g = self.spoil(g);
                self.doing = Some((g, i, 1));
                let input = self.press(w, g, i, 0);
                return self.shaken(input);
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
        if w.frame.is_multiple_of(20) {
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
                bits |= if (self.stuck / 4).is_multiple_of(2) {
                    Input::A
                } else {
                    Input::D
                };
            }
        }
        if self.skill == Skill::Good
            && self.stuck == 0
            && now.course.class == Class::Champion
            && far.raw() > Fx::from_int(9).raw()
            && w.frame.is_multiple_of(8)
        {
            bits |= Input::MECHANIC;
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
