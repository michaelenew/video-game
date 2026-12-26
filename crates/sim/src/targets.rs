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
//! **A course is one or more sections**, a section a wave of targets
//! ([`Section`], by number): where it sends you back to, what it teaches and
//! what fails it. [`World::section_failed`] is the one place "has it failed,
//! and why" is asked. Failing stands the runner on the section's checkpoint in
//! that frame, fresh, its targets whole; the clock runs on. See
//! `docs/world/first-hour/courses-method.md`.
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
/// Frame the section's first blow landed, plus one.
const MEMO_FIRST: usize = 2;
/// Frame the section stood up, the run under way, plus one.
const MEMO_STOOD: usize = 3;
/// A blow that fails the section, waiting for the frame's end: the [`Why`]'s
/// code, and which target.
const MEMO_BLOW: usize = 4;
const MEMO_BLOW_AT: usize = 5;
/// The last failure: its [`Why`]'s code and the frame it came, plus one.
const MEMO_WHY: usize = 6;
const MEMO_FAILED: usize = 7;
/// What a [`PROBE`] asks for; nought is straw.
const MEMO_PROBE: usize = 8;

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
    /// Pressed on the beat: the Champion's true link.
    Beat,
    /// Never: the wrong one.
    Never,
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

    /// **The wrong one**: not to be struck, by anything. Striking it fails
    /// the section, and it is not one of the targets to break.
    pub const WRONG: Mark = Mark {
        click: None,
        using: Use::Never,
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
            Use::Beat,
            Use::Never,
            Use::Lit,
        ];
        Mark::of(click, using[(code / 8) as usize % using.len()])
    }

    /// Does a blow made as `blow` answer it, `beat` if it was pressed on the
    /// beat?
    pub fn takes(self, blow: Option<(Click, Use)>, beat: bool) -> bool {
        if self.using == Use::Never {
            return false;
        }
        let Some(click) = self.click else {
            return true;
        };
        blow.is_some_and(|(c, u)| {
            c == click
                && match self.using {
                    Use::Any => true,
                    Use::Beat => beat,
                    asked => asked == u,
                }
        })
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

    /// Is it the wrong one, not to be struck?
    pub fn wrong(&self) -> bool {
        self.marks.first() == Some(&Mark::WRONG)
    }

    /// Is it asked different things in turn?
    pub fn in_order(&self) -> bool {
        self.marks.windows(2).any(|w| w[0] != w[1])
    }
}

/// **What fails a section.** The wrong one ([`Mark::WRONG`]) needs no entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fail {
    /// Not all broken within this many frames of the section's first blow.
    Slow(u16),
    /// Not all broken within this many frames of the section standing up:
    /// something shutting.
    Shut(u16),
    /// Standing lower than this, in centimetres: a fall.
    Fell(i32),
    /// Standing outside this rectangle of the floor, (x, z) centimetres: off
    /// the lane.
    Off { lo: (i32, i32), hi: (i32, i32) },
    /// A blow that does not answer the mark it lands on.
    Order,
}

/// Why a section failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Slow = 1,
    Shut,
    Fell,
    Wrong,
    Order,
}

impl Why {
    const ALL: [Why; 5] = [Why::Slow, Why::Shut, Why::Fell, Why::Wrong, Why::Order];

    fn of(code: i32) -> Option<Why> {
        Why::ALL.into_iter().find(|w| *w as i32 == code)
    }
}

/// **One section of a course**: the targets of the wave with its number.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// The checkpoint, and the point faced there, in centimetres (x, z).
    pub at: (i32, i32),
    pub face: (i32, i32),
    /// The one line of what it teaches.
    pub line: &'static str,
    /// One thought explained, a sentence or two in plain words, for where
    /// there is a nuance worth it; empty otherwise. Read standing on the
    /// checkpoint, gone with the first step; the clock waits for nobody.
    pub why: &'static str,
    pub fails: &'static [Fail],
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
    /// What each wave of targets is as a section, by its number. A wave with
    /// none cannot fail and sends nobody anywhere; a course with none is one
    /// section, from the start mark, and `line` is what it says.
    pub sections: &'static [Section],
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

    /// Where a failure in wave `wave` stands the runner, and which way: its
    /// section's checkpoint, or the last one before it, or the start.
    pub fn checkpoint(&self, wave: u8) -> (V3, V3) {
        let (at, face) = self
            .sections
            .iter()
            .take(wave as usize + 1)
            .last()
            .map_or((self.start, self.face), |s| (s.at, s.face));
        let at = V3::new(cm(at.0), Fx::ZERO, cm(at.1));
        let to = V3::new(cm(face.0), Fx::ZERO, cm(face.1));
        (at, to.sub(at).normalized())
    }

    /// The line to show while wave `wave` stands.
    pub fn says(&self, wave: u8) -> &'static str {
        self.sections
            .get(wave as usize)
            .map_or(self.line, |s| s.line)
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
    /// Was it pressed on the beat?
    pub beat: bool,
}

impl By {
    /// The ground, a creature, a cart's iron: nobody's blow.
    pub const NOBODY: By = By {
        who: NOBODY,
        class: Class::Champion,
        slot: u8::MAX,
        beat: false,
    };

    pub const fn of(who: u8, class: Class, slot: u8) -> By {
        By {
            who,
            class,
            slot,
            beat: false,
        }
    }

    /// The same, pressed on the beat or not.
    pub const fn on_beat(self, beat: bool) -> By {
        By { beat, ..self }
    }

    /// Does this blow answer `mark`?
    pub fn answers(self, mark: Mark) -> bool {
        let blow = mark_of(self.class, self.slot);
        if mark.using == Use::Lit {
            return self.slot & LIT != 0 && blow.map(|(click, _)| click) == mark.click;
        }
        mark.takes(blow, self.beat)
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
pub(crate) fn struck(pack: &mut Pack, critters: &mut Critters, i: usize, by: By) -> bool {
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
    let asks = mark;
    if !by.answers(mark) {
        c.perch[2] = t::target_shake();
        // The wrong one, or a section that takes no wrong blow: it fails,
        // at the end of this frame.
        let why = if asks == Mark::WRONG {
            Some(Why::Wrong)
        } else {
            course
                .sections
                .get(target.wave as usize)
                .is_some_and(|s| s.fails.contains(&Fail::Order))
                .then_some(Why::Order)
        };
        if let Some(why) = why {
            pack.memo[MEMO_BLOW] = why as i32;
            pack.memo[MEMO_BLOW_AT] = i as i32;
        }
        return false;
    }
    c.health -= 1;
    c.slot = t::target_blow_gap();
    // One that mends counts down to being whole; one that does not counts
    // up, the frames since this blow (`World::target_since_blow`).
    c.timer = if target.mend > 0 { target.mend } else { 1 };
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
    /// The section under way: the lowest wave with anything left to break.
    pub section: u8,
    /// How many times a section has failed this run.
    pub failures: u16,
    /// The last failure and the frames since.
    pub failed: Option<(Why, u32)>,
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
        let breakable = || {
            course
                .targets
                .iter()
                .zip(self.critters.iter())
                .filter(|(t, c)| !t.wrong() && c.state != is::DEAD)
        };
        let failed = Why::of(memo[MEMO_WHY])
            .map(|why| (why, self.frame.saturating_sub(memo[MEMO_FAILED] as u32 - 1)));
        Some(Standing {
            section: breakable().map(|(t, _)| t.wave).min().unwrap_or(u8::MAX),
            failures: run.falls,
            failed,
            number,
            course,
            runner,
            clock: run.clock(self.frame),
            started: run.started > 0,
            time: run.finished().then_some(run.time),
            left: breakable().count(),
        })
    }

    /// **Stand course `number` up, from nothing**, with `runner` on its mark:
    /// every fighter fresh, everything anybody had out taken back, the
    /// targets whole, the clock at nought. The frame counter goes on.
    pub(crate) fn stand_course(&mut self, number: usize, runner: usize) {
        let number = number % COURSES.len();
        let course = course(number);
        let runner = runner.min(MAX_PLAYERS - 1);
        self.clear_the_yard();
        self.course = [crate::course::Run::default(); MAX_PLAYERS];
        self.phase = Phase::Fighting;
        let arena = self.arena();
        for i in 0..MAX_PLAYERS {
            if i == runner {
                self.stand_fresh(i, course.class, course.start_at(), course.facing());
            } else {
                // A watcher, behind the start.
                let mark = &arena.spawns.versus[1];
                let aside = V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(-2 * i as i32));
                let class = self.players[i].class;
                self.stand_fresh(i, class, mark.at.add(aside), mark.facing);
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
            self.critters[i] = whole(target, i);
        }
        self.stand_the_wave();
        self.park_absent();
    }

    /// Take back everything anybody has out.
    fn clear_the_yard(&mut self) {
        self.effects = [None; crate::effects::MAX_EFFECTS];
        self.bolts = [None; crate::bolt::MAX_BOLTS];
        self.debris = [None; crate::debris::MAX_DEBRIS];
        self.gusts = [None; crate::gust::MAX_GUSTS];
        self.ground = crate::ground::NONE;
        self.ground_held = 0;
    }

    /// Fighter `i` as `class`, fresh, on the floor at `at`.
    fn stand_fresh(&mut self, i: usize, class: Class, at: V3, facing: V3) {
        let at = V3::new(at.x, self.arena().ground_under(at), at.z);
        let p = &mut self.players[i];
        let wins = p.rounds_won;
        *p = Player {
            pos: at,
            facing,
            rounds_won: wins,
            ..Player::new(class)
        };
        if let Mechanic::Shadow(_) = p.mechanic {
            p.mechanic = Mechanic::Shadow(crate::class::Shadow::attending(p.pos, p.facing));
        }
    }

    /// **Frames since target `k` last took a blow that counted**, for one
    /// that does not mend; `None` if it has taken none, mends, or is no
    /// target. Kept in the critter's `timer`, which such a one leaves unused.
    pub fn target_since_blow(&self, k: usize) -> Option<u16> {
        let now = self.standing_course()?;
        let c = self.critters.get(k)?;
        let target = now.course.targets.get(c.role as usize)?;
        (c.has(flag::TARGET) && target.mend == 0 && c.timer > 0).then(|| c.timer.saturating_sub(2))
    }

    /// **The section's time**: frames left and frames in all, while the
    /// section under way has a clock that runs out; nothing otherwise. A
    /// [`Fail::Slow`] one is full until its first blow.
    pub fn section_time(&self) -> Option<(u32, u32)> {
        let now = self.standing_course()?;
        if now.time.is_some() {
            return None;
        }
        let memo = self.pack.as_ref()?.memo;
        let since = |stamp: i32| match stamp {
            0 => 0,
            at => self.frame.saturating_sub(at as u32 - 1),
        };
        let section = now.course.sections.get(now.section as usize)?;
        section
            .fails
            .iter()
            .filter_map(|f| match *f {
                Fail::Slow(n) => Some((n as u32, since(memo[MEMO_FIRST]))),
                Fail::Shut(n) => Some((n as u32, since(memo[MEMO_STOOD]))),
                _ => None,
            })
            .map(|(all, gone)| (all.saturating_sub(gone), all))
            .min()
    }

    /// **Has the section under way failed, and why**, and which target did
    /// it if one did. The one place it is asked.
    pub fn section_failed(&self) -> Option<(Why, Option<usize>)> {
        let now = self.standing_course()?;
        if now.time.is_some() {
            return None;
        }
        let memo = self.pack.as_ref()?.memo;
        if let Some(why) = Why::of(memo[MEMO_BLOW]) {
            return Some((why, Some(memo[MEMO_BLOW_AT] as usize)));
        }
        let section = now.course.sections.get(now.section as usize)?;
        let p = &self.players[now.runner];
        let out = self.section_time().is_some_and(|(left, _)| left == 0);
        section.fails.iter().find_map(|f| {
            let why = match *f {
                Fail::Slow(_) => (out && memo[MEMO_FIRST] > 0).then_some(Why::Slow),
                Fail::Shut(_) => (out && memo[MEMO_STOOD] > 0).then_some(Why::Shut),
                Fail::Fell(below) => {
                    (p.grounded && p.pos.y.raw() < cm(below).raw()).then_some(Why::Fell)
                }
                Fail::Off { lo, hi } => {
                    let inside = p.pos.x.raw() >= cm(lo.0).raw()
                        && p.pos.x.raw() <= cm(hi.0).raw()
                        && p.pos.z.raw() >= cm(lo.1).raw()
                        && p.pos.z.raw() <= cm(hi.1).raw();
                    (p.grounded && !inside).then_some(Why::Fell)
                }
                Fail::Order => None,
            };
            why.map(|w| (w, None))
        })
    }

    /// **Back to the checkpoint**, in one frame: the runner fresh on it, the
    /// section's targets whole, what did it shaking; the clock runs on.
    fn go_back(&mut self, why: Why, culprit: Option<usize>) {
        let Some(now) = self.standing_course() else {
            return;
        };
        let (at, facing) = now.course.checkpoint(now.section);
        self.clear_the_yard();
        self.stand_fresh(now.runner, now.course.class, at, facing);
        for (i, target) in now.course.targets.iter().take(MAX_CRITTERS).enumerate() {
            if target.wave != now.section {
                continue;
            }
            let mut c = whole(target, i);
            c.state = is::PROWL;
            c.clock = self.critters[i].clock;
            if culprit.is_none_or(|k| k == i) {
                c.perch[2] = t::target_shake();
            }
            self.critters[i] = c;
        }
        let run = &mut self.course[now.runner];
        run.falls = run.falls.saturating_add(1);
        let frame = self.frame;
        if let Some(pack) = self.pack.as_mut() {
            pack.memo[MEMO_FIRST] = 0;
            pack.memo[MEMO_STOOD] = frame as i32 + 1;
            pack.memo[MEMO_BLOW] = 0;
            pack.memo[MEMO_WHY] = why as i32;
            pack.memo[MEMO_FAILED] = frame as i32 + 1;
        }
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
            .filter(|(t, c)| !t.wrong() && c.state != is::DEAD)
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
            // A wrong one goes with its section, unburst.
            if target.wrong() && target.wave < wave && c.state == is::PROWL {
                c.state = is::DEAD;
                c.clock = u16::MAX;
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
        let Some(mut pack) = self.pack else { return };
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
                    struck(&mut pack, &mut self.critters, i, By::of(who, class, slot));
                }
            }
        }
        // A blow that fails a section is noted in it.
        self.pack = Some(pack);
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
        let stamp = frame as i32 + 1;
        let run = &mut self.course[now.runner];
        if run.started == 0 && inputs[now.runner].bits != 0 {
            run.started = frame.saturating_add(1).max(1);
            if let Some(pack) = self.pack.as_mut() {
                pack.memo[MEMO_STOOD] = stamp;
            }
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
            if target.mend == 0 {
                if c.timer > 0 {
                    c.timer = c.timer.saturating_add(1);
                }
            } else if c.alive() && c.timer > 0 && c.health < target.blows as i16 {
                c.timer -= 1;
                if c.timer == 0 {
                    c.health = target.blows as i16;
                }
            }
        }
        self.what_touches_the_targets(now.runner);
        // The section: done, or failed, or begun.
        let Some(after) = self.standing_course() else {
            return;
        };
        if after.section != now.section {
            // Done: on to the next, its clocks at nought.
            if let Some(pack) = self.pack.as_mut() {
                pack.memo[MEMO_FIRST] = 0;
                pack.memo[MEMO_STOOD] = if now.started { stamp } else { 0 };
                pack.memo[MEMO_BLOW] = 0;
            }
            self.course[now.runner].reached = after.section.min(targets.len() as u8);
        } else {
            let begun = targets
                .iter()
                .zip(self.critters.iter())
                .any(|(t, c)| t.wave == now.section && !t.wrong() && c.health < t.blows as i16);
            if begun
                && let Some(pack) = self.pack.as_mut()
                && pack.memo[MEMO_FIRST] == 0
            {
                pack.memo[MEMO_FIRST] = stamp;
            }
            if let Some((why, culprit)) = self.section_failed() {
                self.go_back(why, culprit);
                return;
            }
        }
        self.stand_the_wave();
        let done = self.standing_course().is_some_and(|s| s.left == 0);
        let run = &mut self.course[now.runner];
        if !run.finished() && done {
            run.started = run.started.max(1);
            run.time = run.clock(frame).max(1);
        }
    }
}

/// Target `i` of a course as it is before it has stood up.
fn whole(target: &Target, i: usize) -> Critter {
    let [x, y, z] = target.at;
    Critter {
        state: is::EMPTY,
        ..stand_one(
            V3::new(cm(x), cm(y), cm(z)),
            target.size,
            i as u8,
            target.blows,
        )
    }
}
