//! **Break the targets**: a timed course of small bodies to strike.
//!
//! `docs/world/first-hour/plan.md` is the design. A course
//! (`crate::targetcourses`) is a table: a class, a line of teaching, a start
//! and a list of targets. This module is what a course *does*.
//!
//! **A target is a small body** (`crate::critter`), so every move that strikes
//! a gnawer strikes it and no move knows about it. It is marked
//! [`flag::TARGET`]: its box is its own, its pack never thinks for it, and it
//! is never moved. The one question -- does this blow count -- is asked in one
//! place, [`struck`], which `pack::struck` (the door every blow on a small body
//! goes through) hands it to with [`By`]: who threw it, as what, with which
//! move.
//!
//! **What a course keeps**, all of it in the snapshot and none of it new
//! bytes: which course and who is running it in the pack's memo, the clock in
//! the runner's [`crate::course::Run`], and each target's state in its
//! critter. Of a [`Critter`] a target reads:
//!
//! | Field | Is |
//! | --- | --- |
//! | `role` | which target of the course |
//! | `health` | blows left |
//! | `timer` | frames before a mending one is whole again |
//! | `slot` | frames before it takes another blow |
//! | `perch` | its width and height in centimetres, and frames of shake left |
//! | `clock` | frames since it stood up, or since it broke |
//! | `state` | `EMPTY` not up yet, `PROWL` standing, `DEAD` broken |

use crate::arena::{ArenaId, cm};
use crate::class::{Class, MAX_STRUCTURES, Mechanic};
use crate::critter::{Body, Critter, Critters, MAX_CRITTERS, flag, is};
use crate::effects::EffectKind;
use crate::fixed::Fx;
use crate::input::{CourseWord, Destination, Input, Travel};
use crate::math::V3;
use crate::moves::{self, champion};
use crate::pack::{self, Pack};
use crate::species::SpeciesId;
use crate::state::{MAX_PLAYERS, NOBODY, Phase, Player, SLOT_COMMITTED, SLOT_SPECIAL, World};
use crate::stones::{self, Phase as Stands};
use crate::targetcourses::{COURSES, HUNTER_PERCENT};
use crate::tuning as t;

/// The species the targets' pack is filed under: the dev pack, none of whose
/// own behaviour a target uses.
const PACK_OF: SpeciesId = SpeciesId::GNATS;

/// Which words of the pack's memo are whose.
const MEMO_COURSE: usize = 0;
const MEMO_RUNNER: usize = 1;
/// What a [`PROBE`] asks for; nought is straw.
const MEMO_PROBE: usize = 2;

/// Is this the yard the courses are run in?
pub fn is_yard(arena: ArenaId) -> bool {
    arena == ArenaId::YARD
}

// ---------------------------------------------------------------------------
// What a target asks for
// ---------------------------------------------------------------------------

/// Which click: left, middle, right, as the mouse lies under the hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Click {
    Left,
    Middle,
    Right,
}

/// Which use of a click.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use {
    Any,
    /// The button tapped, feet on the floor.
    Tap,
    /// Held to its end.
    Held,
    /// Thrown in the air.
    Air,
    /// Thrown leaving the floor.
    Takeoff,
    /// **On fire**: a blow of this click that has caught light. A burning
    /// gust, for the Elementalist's wind.
    Lit,
}

/// **One mark**: what a blow must be to count.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mark {
    /// `None` is straw: anything.
    pub click: Option<Click>,
    pub using: Use,
}

impl Mark {
    pub const STRAW: Mark = Mark {
        click: None,
        using: Use::Any,
    };

    pub const fn of(click: Click, using: Use) -> Mark {
        Mark {
            click: Some(click),
            using,
        }
    }

    /// The mark as a number, for a probe's to be kept in the pack's memo.
    fn code(self) -> i32 {
        self.click
            .map_or(0, |c| 1 + c as i32 + 8 * self.using as i32)
    }

    fn from_code(code: i32) -> Mark {
        let click = match code % 8 {
            1 => Click::Left,
            2 => Click::Middle,
            3 => Click::Right,
            _ => return Mark::STRAW,
        };
        let using = [
            Use::Any,
            Use::Tap,
            Use::Held,
            Use::Air,
            Use::Takeoff,
            Use::Lit,
        ];
        Mark::of(click, using[(code / 8) as usize % using.len()])
    }

    /// Does a blow made as `blow` answer it?
    pub fn takes(self, blow: Option<(Click, Use)>) -> bool {
        let Some(click) = self.click else {
            return true;
        };
        blow.is_some_and(|(c, u)| c == click && (self.using == Use::Any || self.using == u))
    }
}

/// **What a move is, as a mark asks**: which click, used how. `None` for a
/// move no click throws. `slot` may carry [`HELD`] and [`LIT`], or be one of
/// the two things that are no move: [`RAISE`] and [`SHARD`].
///
/// A class whose air move is its floor one (the Blood mage, the Dual mage's
/// autos) has no `Use::Air` of its own: height is what asks for the jump.
pub fn mark_of(class: Class, slot: u8) -> Option<(Click, Use)> {
    use Click::{Left, Middle, Right};
    use Use::{Air, Any, Held, Takeoff, Tap};
    use moves::{blood, dual, elementalist as e, reaver};
    let held = slot & HELD != 0;
    let slot = slot & !(HELD | LIT);
    let found = match class {
        Class::Champion => {
            if slot as usize >= champion::COUNT || slot == champion::BEAR {
                return None;
            }
            let using = if champion::is_full(slot) {
                Held
            } else if champion::is_aerial(slot) {
                Air
            } else if champion::is_takeoff(slot) {
                Takeoff
            } else {
                Tap
            };
            let click = [Left, Middle, Right][champion::weapon(slot).min(2) as usize];
            (click, using)
        }
        // The shadow's copy of a swing carries the swing's own slot, so it
        // is that swing.
        Class::ShadowReaver => match slot {
            reaver::REAVE => (Left, Tap),
            reaver::PLUNGE => (Left, Air),
            reaver::GALLOWS => (Left, Takeoff),
            reaver::SHURIKEN => (Middle, Tap),
            reaver::FAN => (Middle, Air),
            reaver::TUMBLE => (Middle, Takeoff),
            reaver::SEND => (Right, Tap),
            reaver::WHIRL => (Right, Air),
            reaver::RISING_WHIRL => (Right, Takeoff),
            _ => return None,
        },
        Class::Elementalist => match slot {
            RAISE => (Left, Tap),
            SLOT_COMMITTED => (Left, Held),
            e::LANDFALL => (Left, Air),
            e::EARTH_JUMP => (Left, Takeoff),
            // A broken stone's pieces are the stone, however it was broken.
            SHARD => (Left, Any),
            SLOT_SPECIAL => (Middle, Tap),
            e::FIRE_CARPET => (Middle, Air),
            e::FIRE_FOUNTAIN => (Middle, Takeoff),
            e::AIR_BALL => (Right, Tap),
            e::GALE => (Right, Air),
            e::UPDRAFT => (Right, Takeoff),
            _ => return None,
        },
        Class::BloodMage => match slot {
            blood::REND => (Left, Tap),
            blood::CLAW | blood::RIP => (Left, Held),
            blood::RISING_REND => (Left, Takeoff),
            blood::BLACK_SPIKE => (Middle, Tap),
            blood::RISING_SPIKE => (Middle, Takeoff),
            // What a spike left standing, lashing on its own.
            blood::LASH => (Middle, Any),
            blood::SWEEP => (Right, Tap),
            blood::CAST => (Right, Held),
            // A plant the scythe reaped.
            blood::THORNS => (Right, Any),
            blood::RISING_REAP => (Right, Takeoff),
            _ => return None,
        },
        Class::DualMage => match slot {
            dual::DARK_AUTO => (Left, Tap),
            dual::STORM => (Left, Held),
            dual::LIGHT_AUTO => (Right, Tap),
            dual::LANCE => (Right, Held),
            dual::CHAIN | dual::YANK => (Middle, Tap),
            dual::FLURRY_DASH => (Middle, Held),
            _ => return None,
        },
        Class::Bulwark => moves::clicks(class)
            .iter()
            .position(|c| c.kind == Some(slot))
            .map(|k| ([Left, Middle, Right][k], Tap))?,
    };
    Some(if held { (found.0, Held) } else { found })
}

// ---------------------------------------------------------------------------
// The tables
// ---------------------------------------------------------------------------

/// One target of a course.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// Where the middle of its foot is, in centimetres: x, the height of its
    /// underside, z. Above the floor it hangs there.
    pub at: [i32; 3],
    /// Its width and its height, in centimetres.
    pub size: [i32; 2],
    /// What breaks it, a blow at a time: the first blow must answer the
    /// first, and past the end the last is asked again.
    pub marks: &'static [Mark],
    /// How many blows.
    pub blows: u8,
    /// Frames without a counted blow before it is whole again; zero never.
    pub mend: u16,
    /// Which wave it stands up in: when every target of the waves before is
    /// broken.
    pub wave: u8,
}

impl Target {
    /// The mark the next blow must answer, with `left` blows to go.
    pub fn asks(&self, left: i16) -> Mark {
        let done = (self.blows as i16 - left).max(0) as usize;
        self.marks
            .get(done.min(self.marks.len().saturating_sub(1)))
            .copied()
            .unwrap_or(Mark::STRAW)
    }

    /// Is it asked different things in turn?
    pub fn in_order(&self) -> bool {
        self.marks.windows(2).any(|w| w[0] != w[1])
    }
}

/// One course.
#[derive(Clone, Copy, Debug)]
pub struct Course {
    /// What `--course` takes.
    pub slug: &'static str,
    pub name: &'static str,
    pub class: Class,
    /// The one line on the screen: what breaks these, and the button.
    pub line: &'static str,
    /// Where the runner stands and the point she faces, in centimetres
    /// (x, z).
    pub start: (i32, i32),
    pub face: (i32, i32),
    pub targets: &'static [Target],
    /// The scripted good player's frames (`hunt::course`, held by a test):
    /// what the hunter's time is made from.
    pub measured: u32,
}

impl Course {
    /// **The hunter's time**, in frames: the good player's, slower by
    /// [`HUNTER_PERCENT`], so that a second or third try beats it.
    pub fn hunter(&self) -> u32 {
        self.measured * HUNTER_PERCENT / 100
    }

    pub fn start_at(&self) -> V3 {
        V3::new(cm(self.start.0), Fx::ZERO, cm(self.start.1))
    }

    pub fn facing(&self) -> V3 {
        let to = V3::new(cm(self.face.0), Fx::ZERO, cm(self.face.1));
        to.sub(self.start_at()).normalized()
    }
}

/// The number a target is given that is in no course: straw, one blow. For
/// a harness that stands one up where it likes.
pub const PROBE: u8 = u8::MAX;

/// What [`PROBE`] is.
const STRAW: Target = Target {
    at: [0, 0, 0],
    size: [80, 120],
    marks: &[Mark::STRAW],
    blows: 1,
    mend: 0,
    wave: 0,
};

/// Course `k`, wrapping.
pub fn course(k: usize) -> &'static Course {
    &COURSES[k % COURSES.len()]
}

/// The number of the course named, if one is.
pub fn named(slug: &str) -> Option<usize> {
    COURSES
        .iter()
        .position(|c| c.slug.eq_ignore_ascii_case(slug))
}

// ---------------------------------------------------------------------------
// The blow
// ---------------------------------------------------------------------------

/// **Who threw a blow at a small body, as what, with which move**: what a
/// target asks before it counts it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct By {
    pub who: u8,
    pub class: Class,
    pub slot: u8,
}

impl By {
    /// The ground, a creature, a cart's iron: nobody's blow.
    pub const NOBODY: By = By {
        who: NOBODY,
        class: Class::Champion,
        slot: u8::MAX,
    };

    pub const fn of(who: u8, class: Class, slot: u8) -> By {
        By { who, class, slot }
    }

    /// Does this blow answer `mark`?
    pub fn answers(self, mark: Mark) -> bool {
        let blow = mark_of(self.class, self.slot);
        if mark.using == Use::Lit {
            return self.slot & LIT != 0 && blow.map(|(click, _)| click) == mark.click;
        }
        mark.takes(blow)
    }
}

/// On a blow's `slot`: the button was held for it, where the move itself does
/// not say (the fire pillar's Strike, a grown Air ball).
pub const HELD: u8 = 0x40;
/// On a blow's `slot`: it is on fire.
pub const LIT: u8 = 0x80;
/// A stone coming out of the floor under something: the earth click's tap,
/// which is no move.
pub const RAISE: u8 = 0x3F;
/// A piece of a broken stone.
pub const SHARD: u8 = 0x3E;

/// The frames a target's shake has left.
pub fn shaking(c: &Critter) -> i16 {
    c.perch[2]
}

/// A target's box: square, `perch` wide and tall, standing on its foot.
pub fn body(c: &Critter) -> Body {
    Body {
        foot: c.pos,
        cos: Fx::ONE,
        sin: Fx::ZERO,
        half_len: cm(c.perch[0] as i32 / 2),
        half_wid: cm(c.perch[0] as i32 / 2),
        height: cm(c.perch[1] as i32),
    }
}

/// **A blow on target `i`: does it count?** The one place it is asked.
///
/// Nobody but the runner's counts. A blow that answers the target's mark
/// takes one of its blows and breaks it at the last; one that does not does
/// nothing but shake it.
pub(crate) fn struck(pack: &Pack, critters: &mut Critters, i: usize, by: By) -> bool {
    let course = course(pack.memo[MEMO_COURSE] as usize);
    let c = &mut critters[i];
    if !c.alive() || by.who as i32 != pack.memo[MEMO_RUNNER] || c.slot > 0 {
        return false;
    }
    let target = course.targets.get(c.role as usize).unwrap_or(&STRAW);
    let mark = if c.role == PROBE {
        Mark::from_code(pack.memo[MEMO_PROBE])
    } else {
        target.asks(c.health)
    };
    if !by.answers(mark) {
        c.perch[2] = t::target_shake();
        return false;
    }
    c.health -= 1;
    c.slot = t::target_blow_gap();
    c.timer = target.mend;
    c.perch[2] = 0;
    if c.health <= 0 {
        c.health = 0;
        c.state = is::DEAD;
        c.clock = 0;
    }
    true
}

/// **For a harness**: stand target 0 asking for `mark` alone, run `play`,
/// and say whether it broke. The one target asked about is a [`PROBE`], so
/// this changes what a probe asks and nothing else.
pub fn watched(w: &mut World, mark: Mark, play: impl FnOnce(&mut World)) -> bool {
    if let Some(pack) = w.pack.as_mut() {
        pack.memo[MEMO_PROBE] = mark.code();
    }
    play(w);
    w.critters[0].state == is::DEAD
}

/// **A target stood up by itself**, `size` centimetres at `at`, with the
/// number `role` of the course under way, or [`PROBE`].
pub fn stand_one(at: V3, size: [i32; 2], role: u8, blows: u8) -> Critter {
    Critter {
        pos: at,
        health: blows as i16,
        role,
        slot: 0,
        state: is::PROWL,
        flags: flag::TARGET,
        perch: [size[0] as i16, size[1] as i16, 0],
        ..Critter::EMPTY
    }
}

// ---------------------------------------------------------------------------
// The world's half
// ---------------------------------------------------------------------------

/// Where a run stands, for whoever draws it or plays it.
#[derive(Clone, Copy, Debug)]
pub struct Standing {
    pub number: usize,
    pub course: &'static Course,
    pub runner: usize,
    /// Frames on the clock.
    pub clock: u32,
    pub started: bool,
    /// The run's time, once the last target is broken.
    pub time: Option<u32>,
    /// Targets not yet broken, up or still to come.
    pub left: usize,
}

impl World {
    /// **A yard with course `number` standing in it**, its runner on the
    /// mark: what `--course` starts.
    pub fn yard<const N: usize>(classes: [Class; N], number: usize) -> World {
        let mut w = World::versus_in(classes, ArenaId::YARD);
        w.stand_course(number, 0);
        w
    }

    /// The course under way, if this is the yard.
    pub fn standing_course(&self) -> Option<Standing> {
        if !is_yard(self.arena) {
            return None;
        }
        let memo = self.pack.as_ref()?.memo;
        let number = memo[MEMO_COURSE] as usize % COURSES.len();
        let runner = (memo[MEMO_RUNNER] as usize).min(MAX_PLAYERS - 1);
        let course = course(number);
        let run = self.course[runner];
        Some(Standing {
            number,
            course,
            runner,
            clock: run.clock(self.frame),
            started: run.started > 0,
            time: run.finished().then_some(run.time),
            left: self
                .critters
                .iter()
                .take(course.targets.len())
                .filter(|c| c.state != is::DEAD)
                .count(),
        })
    }

    /// **Stand course `number` up, from nothing**, with `runner` on its mark:
    /// every fighter fresh, everything anybody had out taken back, the
    /// targets whole, the clock at nought. The frame counter goes on.
    pub(crate) fn stand_course(&mut self, number: usize, runner: usize) {
        let number = number % COURSES.len();
        let course = course(number);
        let runner = runner.min(MAX_PLAYERS - 1);
        self.effects = [None; crate::effects::MAX_EFFECTS];
        self.bolts = [None; crate::bolt::MAX_BOLTS];
        self.debris = [None; crate::debris::MAX_DEBRIS];
        self.gusts = [None; crate::gust::MAX_GUSTS];
        self.ground = crate::ground::NONE;
        self.ground_held = 0;
        self.course = [crate::course::Run::default(); MAX_PLAYERS];
        self.phase = Phase::Fighting;
        let arena = self.arena();
        for (i, p) in self.players.iter_mut().enumerate() {
            let (class, wins) = (p.class, p.rounds_won);
            let class = if i == runner { course.class } else { class };
            let (at, facing) = if i == runner {
                (course.start_at(), course.facing())
            } else {
                // A watcher, behind the start.
                let mark = &arena.spawns.versus[1];
                let aside = V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(-2 * i as i32));
                (mark.at.add(aside), mark.facing)
            };
            *p = Player {
                pos: V3::new(at.x, arena.ground_under(at), at.z),
                facing,
                rounds_won: wins,
                ..Player::new(class)
            };
            if let Mechanic::Shadow(_) = p.mechanic {
                p.mechanic = Mechanic::Shadow(crate::class::Shadow::attending(p.pos, p.facing));
            }
        }
        let mut pack = Pack::new(PACK_OF, V3::ZERO);
        pack.mood = pack::mood::CALM;
        pack.memo[MEMO_COURSE] = number as i32;
        pack.memo[MEMO_RUNNER] = runner as i32;
        self.pack = Some(pack);
        self.critters = Critters {
            species: PACK_OF,
            all: [Critter::EMPTY; MAX_CRITTERS],
        };
        for (i, target) in course.targets.iter().take(MAX_CRITTERS).enumerate() {
            let [x, y, z] = target.at;
            self.critters[i] = Critter {
                state: is::EMPTY,
                ..stand_one(
                    V3::new(cm(x), cm(y), cm(z)),
                    target.size,
                    i as u8,
                    target.blows,
                )
            };
        }
        self.stand_the_wave();
        self.park_absent();
    }

    /// Stand up the lowest wave that has anything left in it.
    fn stand_the_wave(&mut self) {
        let Some(memo) = self.pack.as_ref().map(|p| p.memo) else {
            return;
        };
        let targets = course(memo[MEMO_COURSE] as usize).targets;
        let Some(wave) = targets
            .iter()
            .zip(self.critters.iter())
            .filter(|(_, c)| c.state != is::DEAD)
            .map(|(t, _)| t.wave)
            .min()
        else {
            return;
        };
        for (i, target) in targets.iter().take(MAX_CRITTERS).enumerate() {
            let c = &mut self.critters[i];
            if target.wave == wave && c.state == is::EMPTY {
                c.state = is::PROWL;
                c.clock = 0;
            }
        }
    }

    /// **The yard's words off the wire**, before anything else reads it: the
    /// restart, the next course, the one before. The runner's are obeyed; a
    /// watcher's only when no run is under way, and it makes them the runner.
    pub(crate) fn hear_the_yard(&mut self, wire: &mut [Input; MAX_PLAYERS]) {
        let Some(now) = self.standing_course() else {
            return;
        };
        let under_way = now.started && now.time.is_none();
        let n = COURSES.len();
        let mut asked = None;
        for (i, input) in wire.iter_mut().enumerate() {
            let number = match input.travel.destination() {
                Some(Destination::Restart) => now.number,
                Some(Destination::Course(CourseWord::Again)) => now.number,
                Some(Destination::Course(CourseWord::Next)) => (now.number + 1) % n,
                Some(Destination::Course(CourseWord::Previous)) => (now.number + n - 1) % n,
                _ => continue,
            };
            input.travel = Travel::NONE;
            if asked.is_none() && self.is_present(i) && (i == now.runner || !under_way) {
                asked = Some((number, i));
            }
        }
        if let Some((number, runner)) = asked {
            self.stand_course(number, runner);
        }
    }

    /// **What strikes a target without being a blow** anywhere else: the
    /// Elementalist's stone coming out of the floor under it (Raise, the
    /// earth jump's, Landfall's), and her Air ball rolling into it, grown or
    /// not. Neither hurts a fighter, and both are the click doing what it
    /// does.
    fn what_touches_the_targets(&mut self, runner: usize) {
        use moves::elementalist as e;
        let class = self.players[runner].class;
        let Some(pack) = self.pack else { return };
        if class != Class::Elementalist {
            return;
        }
        let who = runner as u8;
        let field = stones::gather(&self.players);
        let stones = field
            .iter()
            .enumerate()
            .filter(|(k, _)| k / MAX_STRUCTURES == runner)
            .filter_map(|(_, s)| *s)
            .filter(|s| s.phase() == Stands::Erupting || (s.aloft && s.vel.y.raw() > 0))
            .map(|s| {
                let slot = if s.aloft {
                    e::EARTH_JUMP
                } else if s.erupt != V3::ZERO {
                    e::LANDFALL
                } else {
                    RAISE
                };
                (s.at, s.radius(), s.standing_height(), slot)
            });
        // A ball twice the size it was raised at has been held.
        let grown = t::air_ball_radius_tap().mul(Fx::ratio(3, 2));
        let balls = self
            .effects
            .iter()
            .flatten()
            .filter(|b| b.kind == EffectKind::AirBall && b.owner == who && b.reach.raw() > 0)
            .map(|b| {
                let mut slot = e::AIR_BALL;
                if b.reach.raw() > grown.raw() {
                    slot |= HELD;
                }
                if b.lit() {
                    slot |= LIT;
                }
                (b.pos, b.reach, b.reach.add(b.reach), slot)
            });
        for (at, radius, height, slot) in stones.chain(balls) {
            for i in 0..MAX_CRITTERS {
                let c = self.critters[i];
                if c.alive()
                    && c.body(self.critters.sp())
                        .touched_by_column(at, radius, height)
                {
                    struck(&pack, &mut self.critters, i, By::of(who, class, slot));
                }
            }
        }
    }

    /// **One frame of the yard**, after everything has moved and struck: the
    /// clock starts on the runner's first press and stops with the last
    /// target; the targets' own clocks run; the next wave stands up; and
    /// nobody is ever hurt.
    pub(crate) fn step_the_yard(&mut self, inputs: &[Input; MAX_PLAYERS]) {
        let Some(now) = self.standing_course() else {
            return;
        };
        for p in self.players.iter_mut() {
            if p.health > 0 {
                p.health = p.full_health();
            }
        }
        let frame = self.frame;
        let run = &mut self.course[now.runner];
        if run.started == 0 && inputs[now.runner].bits != 0 {
            run.started = frame.saturating_add(1).max(1);
        }
        let targets = now.course.targets;
        for (i, target) in targets.iter().take(MAX_CRITTERS).enumerate() {
            let c = &mut self.critters[i];
            if c.state == is::EMPTY {
                continue;
            }
            c.clock = c.clock.saturating_add(1);
            c.slot = c.slot.saturating_sub(1);
            c.perch[2] = (c.perch[2] - 1).max(0);
            if c.alive() && c.timer > 0 && c.health < target.blows as i16 {
                c.timer -= 1;
                if c.timer == 0 {
                    c.health = target.blows as i16;
                }
            }
        }
        self.what_touches_the_targets(now.runner);
        self.stand_the_wave();
        let run = &mut self.course[now.runner];
        if !run.finished()
            && self
                .critters
                .iter()
                .take(targets.len())
                .all(|c| c.state == is::DEAD)
        {
            run.started = run.started.max(1);
            run.time = run.clock(frame).max(1);
        }
    }
}
