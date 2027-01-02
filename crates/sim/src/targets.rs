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
//! `docs/context/first-hour/courses.md`.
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
use crate::targetcourses::{COURSES, HUNTER_PERCENT, SILVER_PERCENT};
use crate::tuning as t;

/// The species the targets' pack is filed under: the dev pack, none of whose
/// own behaviour a target uses.
const PACK_OF: SpeciesId = SpeciesId::GNATS;

/// Which words of the pack's memo are whose.
const MEMO_COURSE: usize = 0;
const MEMO_RUNNER: usize = 1;
/// Frame the section's first blow landed, plus one.
const MEMO_FIRST: usize = 2;
/// A blow that fails the section, waiting for the frame's end: the [`Why`]'s
/// code, and which target.
const MEMO_BLOW: usize = 4;
const MEMO_BLOW_AT: usize = 5;
/// The last failure: its [`Why`]'s code and the frame it came, plus one.
const MEMO_WHY: usize = 6;
const MEMO_FAILED: usize = 7;

/// Is this the yard the courses are run in?
pub fn is_yard(arena: ArenaId) -> bool {
    arena == ArenaId::YARD
}

/// Each previous lesson keypress goes back one course of this job.
/// From its first course the same press takes the hunter back to camp.
pub fn steps_to_camp(world: &World) -> Option<usize> {
    if !world.harrow_hunt_laid() {
        return None;
    }
    let here = world.standing_course()?;
    Some(
        COURSES[..=here.number]
            .iter()
            .filter(|c| c.class == here.course.class)
            .count(),
    )
}

/// Whether the teacher has a lesson for fighter `who`'s class: every class
/// with courses does, the Recruit's first (`first_cuts`) included.
pub fn has_lesson(world: &World, who: usize) -> bool {
    let class = world.players[who].class;
    COURSES.iter().any(|course| course.class == class)
}

/// Whether fighter `who` is inside the Harrowgate teacher's marked spot.
/// The game uses this same test to show and send the contextual prompt.
pub fn near_teacher(world: &World, who: usize) -> bool {
    if !crate::harrow::is(world.arena) || !world.harrow_hunt_laid() || !world.is_present(who) {
        return false;
    }
    let origin = world.map_origin();
    let teacher = V3::new(
        cm(crate::harrow::TEACHER.x),
        Fx::ZERO,
        cm(crate::harrow::TEACHER.z),
    )
    .sub(origin);
    let delta = world.players[who].pos.sub(teacher);
    let radius = cm(crate::harrow::TEACHER.radius);
    delta.x.raw().abs() <= radius.raw() && delta.z.raw().abs() <= radius.raw()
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
    /// Held on the third link of a string: the Champion's finisher, not a
    /// held first or second.
    Third,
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
                    // A held third is a held link too.
                    Use::Held => matches!(u, Use::Held | Use::Third),
                    asked => asked == u,
                }
        })
    }
}

/// **What a move is, as a mark asks**: which click, used how. `None` for a
/// move no click throws.
///
/// The Champion's grid says it for every one of his moves; a class with no
/// courses yet is read by its three clicks, tapped, until its courses ask for
/// more.
pub fn mark_of(class: Class, slot: u8) -> Option<(Click, Use)> {
    let held = slot & HELD != 0;
    let slot = slot & !(HELD | LIT);
    let click = |k: u8| match k {
        0 => Click::Left,
        1 => Click::Middle,
        _ => Click::Right,
    };
    if class == Class::Champion {
        if slot as usize >= champion::COUNT || slot == champion::BEAR {
            return None;
        }
        let using = if champion::is_grand(slot) {
            Use::Third
        } else if champion::is_full(slot) {
            Use::Held
        } else if champion::is_aerial(slot) {
            Use::Air
        } else if champion::is_takeoff(slot) {
            Use::Takeoff
        } else {
            Use::Tap
        };
        return Some((click(champion::weapon(slot)), using));
    }
    if class == Class::ShadowReaver {
        use moves::reaver;
        // The shadow's copy of a swing carries the swing's own slot, so it is
        // that swing.
        let (k, using) = match slot {
            reaver::REAVE => (0, Use::Tap),
            reaver::PLUNGE => (0, Use::Air),
            reaver::GALLOWS => (0, Use::Takeoff),
            reaver::SHURIKEN => (1, Use::Tap),
            reaver::FAN => (1, Use::Air),
            reaver::TUMBLE => (1, Use::Takeoff),
            reaver::SEND => (2, Use::Tap),
            reaver::WHIRL => (2, Use::Air),
            reaver::RISING_WHIRL => (2, Use::Takeoff),
            _ => return None,
        };
        return Some((click(k), using));
    }
    if class == Class::Elementalist {
        use moves::elementalist as e;
        let (k, using) = match slot {
            RAISE => (0, Use::Tap),
            SLOT_COMMITTED => (0, Use::Held),
            e::LANDFALL => (0, Use::Air),
            e::EARTH_JUMP => (0, Use::Takeoff),
            // A broken stone's pieces are the stone, however it was broken.
            SHARD => (0, Use::Any),
            SLOT_SPECIAL => (1, Use::Tap),
            e::FIRE_CARPET => (1, Use::Air),
            e::FIRE_FOUNTAIN => (1, Use::Takeoff),
            e::AIR_BALL => (2, Use::Tap),
            e::GALE => (2, Use::Air),
            e::UPDRAFT => (2, Use::Takeoff),
            _ => return None,
        };
        return Some((click(k), if held { Use::Held } else { using }));
    }
    if class == Class::BloodMage {
        use moves::blood;
        let (k, using) = match slot {
            blood::REND => (0, Use::Tap),
            blood::CLAW | blood::RIP => (0, Use::Held),
            blood::RISING_REND => (0, Use::Takeoff),
            blood::BLACK_SPIKE => (1, Use::Tap),
            blood::RISING_SPIKE => (1, Use::Takeoff),
            // What a spike left standing, lashing on its own.
            blood::LASH => (1, Use::Any),
            blood::SWEEP => (2, Use::Tap),
            blood::CAST => (2, Use::Held),
            // A plant the scythe reaped.
            blood::THORNS => (2, Use::Any),
            blood::RISING_REAP => (2, Use::Takeoff),
            _ => return None,
        };
        return Some((click(k), using));
    }
    if class == Class::DualMage {
        use moves::dual;
        // Her autos are the same move in the air as on the floor: height is
        // what asks for the jump.
        let (k, using) = match slot {
            dual::DARK_AUTO => (0, Use::Tap),
            dual::STORM => (0, Use::Held),
            dual::CHAIN | dual::YANK => (1, Use::Tap),
            dual::FLURRY_DASH => (1, Use::Held),
            dual::LIGHT_AUTO => (2, Use::Tap),
            dual::LANCE => (2, Use::Held),
            _ => return None,
        };
        return Some((click(k), using));
    }
    if class == Class::Recruit {
        // **One stroke**, whichever hand holds it: bare, the spear or the
        // maul is remapped to the left click (`salvage::Carry::press`), so the
        // blow thrown is the Champion's link of that weapon, on the floor or
        // in the air alike. Every one of them is the left click, tapped.
        if slot as usize >= champion::COUNT || slot == champion::BEAR {
            return None;
        }
        return Some((Click::Left, Use::Tap));
    }
    moves::clicks(class)
        .iter()
        .position(|c| c.kind == Some(slot))
        .map(|k| (click(k as u8), Use::Tap))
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

/// What a finishing time earns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Medal {
    Gold,
    Silver,
    Bronze,
}

impl Medal {
    pub fn name(self) -> &'static str {
        match self {
            Medal::Gold => "gold",
            Medal::Silver => "silver",
            Medal::Bronze => "bronze",
        }
    }
}

// ---------------------------------------------------------------------------
// What a part shows before it needs a move
// ---------------------------------------------------------------------------

/// **One input of a move, as it is drawn**: a mouse button, held or not, or a
/// key by its cap's name, or a mark between two.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Click(Click),
    /// The button held down.
    Hold(Click),
    /// A key by the name on its cap: `Space`, `Shift`, `W`.
    Key(&'static str),
    /// The key tapped, not held.
    Tap(&'static str),
    /// A key that counts only at the end of a ride (the Dual mage's jump from
    /// the chain): drawn dark, **pale from `ready` frames before the ride's
    /// end** so there is time to react, and bright while a press counts
    /// (`dual::jump_window_open`, the jump's own rule). See [`window_light`].
    Window(&'static str, u8),
    /// "then": what follows is pressed after, not with.
    Then,
}

impl Glyph {
    /// The wire's bit for it, which the good script presses (`hunt`'s test
    /// holds every hint to it). None for a `Then`.
    pub fn bit(self) -> Option<u16> {
        use crate::input::Input;
        match self {
            Glyph::Click(Click::Left) | Glyph::Hold(Click::Left) => Some(Input::LEFT),
            Glyph::Click(Click::Middle) | Glyph::Hold(Click::Middle) => Some(Input::MIDDLE),
            Glyph::Click(Click::Right) | Glyph::Hold(Click::Right) => Some(Input::RIGHT),
            Glyph::Key("Space") | Glyph::Window("Space", _) => Some(Input::SPACE),
            Glyph::Key("Shift") => Some(Input::SHIFT),
            Glyph::Key("W") | Glyph::Tap("W") => Some(Input::W),
            Glyph::Key(_) | Glyph::Tap(_) | Glyph::Window(..) | Glyph::Then => None,
        }
    }
}

/// How a windowed key is lit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Light {
    /// Nothing to do yet, or the ride is over.
    Dark,
    /// Get ready: the window is coming.
    Ready,
    /// A press counts now.
    Bright,
}

/// **How a windowed key is lit**: `open` is whether a press counts now
/// (`dual::jump_window_open`), `haul` the frames the ride has left, `ready` the
/// glyph's lead. Pure, so a test can hold it.
pub fn window_light(ready: u8, haul: u16, open: bool) -> Light {
    if open {
        Light::Bright
    } else if haul > 0 && haul <= ready as u16 {
        Light::Ready
    } else {
        Light::Dark
    }
}

/// **When a hint is done**, and goes: the move has been made once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Until {
    /// The runner's feet have been within `within` centimetres of this floor
    /// point (x, z), at any height: the jump has landed on the far side, the
    /// dash has arrived. `hunt`'s test holds it to the good run.
    Reached { at: (i32, i32), within: i32 },
    /// This target of the course's table is broken: a blow's own end.
    Broken(u8),
}

/// **A move a part needs that no target's mark says** (the spear jump's
/// forward, the Reaver's dash to her shadow): its name and its inputs, and
/// when it is done. `hunt`'s test holds each to the good script's presses and
/// to the good run's reaching it.
#[derive(Clone, Copy, Debug)]
pub struct Hint {
    pub name: &'static str,
    pub inputs: &'static [Glyph],
    pub until: Until,
    /// The target of the course's table it comes before: hints are shown one
    /// at a time, in this order, a blow's own at its target's place.
    pub before: u8,
}

/// **What a blow needs that a plain click does not**, read from the target's
/// own mark: a plain instruction for it, and its inputs.
#[derive(Clone, Copy, Debug)]
pub struct Needs {
    pub name: &'static str,
    pub inputs: &'static [Glyph],
}

impl Mark {
    /// What this mark asks of a `class`: none for a click tapped or any use,
    /// which the move tiles already show, and none where the class has no
    /// move that answers it.
    pub fn needs(self, class: Class) -> Option<Needs> {
        use self::Click::{Left, Middle, Right};
        use Glyph::{Hold, Key, Then};
        let click = self.click?;
        // A beat is the tapped move again.
        let asked = if self.using == Use::Beat {
            Use::Tap
        } else {
            self.using
        };
        (0..moves::slots(class) as u8)
            .find(|&slot| mark_of(class, slot) == Some((click, asked)))?;
        let champion = class == Class::Champion;
        let (name, inputs): (&'static str, &'static [Glyph]) = match (self.using, click) {
            (Use::Air, Left) => (
                if champion {
                    "Jump, then cut in the air"
                } else {
                    "Jump, then attack in the air"
                },
                &[Key("Space"), Then, Glyph::Click(Left)],
            ),
            (Use::Air, Middle) => (
                if champion {
                    "Jump, then slam in the air"
                } else {
                    "Jump, then attack in the air"
                },
                &[Key("Space"), Then, Glyph::Click(Middle)],
            ),
            (Use::Air, Right) => (
                if champion {
                    "Jump, then thrust in the air"
                } else {
                    "Jump, then attack in the air"
                },
                &[Key("Space"), Then, Glyph::Click(Right)],
            ),
            (Use::Takeoff, Left) => ("Attack as you jump", &[Key("Space"), Glyph::Click(Left)]),
            (Use::Takeoff, Middle) => ("Attack as you jump", &[Key("Space"), Glyph::Click(Middle)]),
            (Use::Takeoff, Right) => ("Attack as you jump", &[Key("Space"), Glyph::Click(Right)]),
            (Use::Held, Left) => (
                if champion {
                    "Hold the sword"
                } else {
                    "Hold the attack"
                },
                &[Hold(Left)],
            ),
            (Use::Held, Middle) => (
                if champion {
                    "Hold the hammer"
                } else {
                    "Hold the attack"
                },
                &[Hold(Middle)],
            ),
            (Use::Held, Right) => (
                if champion {
                    "Hold the spear"
                } else {
                    "Hold the attack"
                },
                &[Hold(Right)],
            ),
            (Use::Third, Left) => (
                "Tap twice, then hold the sword",
                &[
                    Glyph::Click(Left),
                    Then,
                    Glyph::Click(Left),
                    Then,
                    Hold(Left),
                ],
            ),
            (Use::Third, Middle) => (
                "Tap twice, then hold the hammer",
                &[
                    Glyph::Click(Middle),
                    Then,
                    Glyph::Click(Middle),
                    Then,
                    Hold(Middle),
                ],
            ),
            (Use::Third, Right) => (
                "Tap twice, then hold the spear",
                &[
                    Glyph::Click(Right),
                    Then,
                    Glyph::Click(Right),
                    Then,
                    Hold(Right),
                ],
            ),
            (Use::Beat, Left) => (
                "Press again on the beat",
                &[Glyph::Click(Left), Then, Glyph::Click(Left)],
            ),
            (Use::Beat, Middle) => (
                "Press again on the beat",
                &[Glyph::Click(Middle), Then, Glyph::Click(Middle)],
            ),
            (Use::Beat, Right) => (
                "Press again on the beat",
                &[Glyph::Click(Right), Then, Glyph::Click(Right)],
            ),
            _ => return None,
        };
        Some(Needs { name, inputs })
    }
}

/// **What fails a section.** The wrong one ([`Mark::WRONG`]) needs no entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fail {
    /// Not all broken within this many frames of the section's first blow.
    Slow(u16),
    /// His feet are lower than this many centimetres while the section
    /// stands: a drop that sends him back to its checkpoint.
    Below(u16),
}

/// Why a section failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Slow = 1,
    Wrong,
    Fell,
}

impl Why {
    const ALL: [Why; 3] = [Why::Slow, Why::Wrong, Why::Fell];

    fn of(code: i32) -> Option<Why> {
        Why::ALL.into_iter().find(|w| *w as i32 == code)
    }
}

/// **What to say after a part goes wrong**, one table for every course: the
/// instruction names the move *that part* needs, in the class's own words,
/// and says nothing the game does not do. Keyed by course slug, part and why;
/// what is not here gets [`says_after`]'s plain default. `crates/sim/tests/
/// targets.rs` holds every part with a fall line to an entry of its own that
/// names no other class's move.
const SAYS_AFTER: [(&str, u8, Why, &str); 8] = [
    (
        "crossing",
        1,
        Why::Fell,
        "You touched the ground. Use a spear jump to cross the gap.",
    ),
    (
        "ride",
        1,
        Why::Fell,
        "You fell. Run, then press Space and the right button together to fly across the gap.",
    ),
    (
        "climb",
        1,
        Why::Fell,
        "You fell. Sweep the top with the right button so it bleeds, then raise a spike from it with the middle button.",
    ),
    (
        "span",
        1,
        Why::Fell,
        "You fell. Jump, then hold the middle button to ride the chain across the gap.",
    ),
    (
        "zip",
        0,
        Why::Fell,
        "You fell. Hold the right button to cast the scythe at the far top, tap the left button to zip, then press Space as you arrive.",
    ),
    (
        "chain_jump",
        1,
        Why::Fell,
        "You fell. Hold the middle button to ride the chain, then press Space as you arrive.",
    ),
    (
        "dash_jump",
        2,
        Why::Slow,
        "You ran out of time. Dash to your shadow and press Space as you arrive.",
    ),
    (
        "structure",
        0,
        Why::Slow,
        "The stones were not high enough. Raise two stones, then press Space as they rise.",
    ),
];

/// The words for `why` after part `part` of the course `slug`.
pub fn says_after(slug: &str, part: u8, why: Why) -> &'static str {
    SAYS_AFTER
        .iter()
        .find(|(s, p, w, _)| *s == slug && *p == part && *w == why)
        .map(|e| e.3)
        .unwrap_or(match why {
            Why::Slow => {
                "You ran out of time for this part. Keep hitting, and do not stop between blows."
            }
            Why::Wrong => {
                "You hit the crossed target. Break only the others, and leave it standing."
            }
            Why::Fell => "You touched the ground. Cross the gap with the move the bar shows.",
        })
}

/// Is there a table entry of its own for this?
pub fn has_own_says(slug: &str, part: u8, why: Why) -> bool {
    SAYS_AFTER
        .iter()
        .any(|(s, p, w, _)| *s == slug && *p == part && *w == why)
}

/// **One section of a course**: the targets of the wave with its number.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// The checkpoint, and the point faced there, in centimetres (x, z).
    pub at: (i32, i32),
    pub face: (i32, i32),
    /// The one line of what it teaches.
    pub line: &'static str,
    pub fails: &'static [Fail],
    /// The moves the part needs that no mark says (see [`Hint`]).
    pub hints: &'static [Hint],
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
    /// [`HUNTER_PERCENT`], so that a second or third try beats it. It is the
    /// bronze medal's.
    pub fn hunter(&self) -> u32 {
        self.measured * HUNTER_PERCENT / 100
    }

    /// **The medal times**, in frames: gold the good player's own, silver and
    /// bronze slower by [`SILVER_PERCENT`] and [`HUNTER_PERCENT`].
    pub fn medal_times(&self) -> [u32; 3] {
        [
            self.measured,
            self.measured * SILVER_PERCENT / 100,
            self.hunter(),
        ]
    }

    /// **The medal a finishing time earns**: the best one whose time it is at
    /// or under, or none.
    pub fn medal(&self, time: u32) -> Option<Medal> {
        let [gold, silver, bronze] = self.medal_times();
        match time {
            t if t <= gold => Some(Medal::Gold),
            t if t <= silver => Some(Medal::Silver),
            t if t <= bronze => Some(Medal::Bronze),
            _ => None,
        }
    }

    /// **The hints of part `section`**: its own entries, or a course with no
    /// parts' (`targetcourses::bare_hints`).
    pub fn hints(&self, section: u8) -> &'static [Hint] {
        match self.sections.get(section as usize) {
            Some(part) => part.hints,
            None if self.sections.is_empty() => crate::targetcourses::bare_hints(self.slug),
            None => &[],
        }
    }

    /// **The target a hint is for**: the first of part `part`'s targets, in the
    /// table's order, that still stands and is not the crossed one. The bar
    /// shows only the hint for this one -- never a later target's -- and none
    /// if it needs none.
    pub fn next_target(&self, part: u8, stands: impl Fn(usize) -> bool) -> Option<usize> {
        let in_part = |t: &Target| t.wave == part && !t.wrong();
        let mut at = self.targets.iter().enumerate();
        at.find(|(i, t)| in_part(t) && stands(*i)).map(|(i, _)| i)
    }

    /// Where a failure in wave `wave` stands the runner, and which way: its
    /// section's checkpoint, or the last one before it, or the start.
    pub fn checkpoint(&self, wave: u8) -> (V3, V3) {
        let reached = (wave as usize + 1).min(self.sections.len());
        let (at, face) = self.sections[..reached]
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
    let asks = target.asks(c.health);
    if !by.answers(asks) {
        // **One that has only just stood up** is not answered back: the
        // blow that met it was already on its way to something else.
        if c.clock < t::target_shake() as u16 {
            return false;
        }
        c.perch[2] = t::target_shake();
        // The wrong one fails its section, at the end of this frame.
        if asks == Mark::WRONG {
            pack.memo[MEMO_BLOW] = Why::Wrong as i32;
            pack.memo[MEMO_BLOW_AT] = i as i32;
        }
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
    /// **A free arrival at the hunters' camp**: Harrowgate is the first
    /// encounter's field, not a target course. Keep the yard's course word
    /// from `hunt_in`, but leave no targets or active clock on this trip.
    pub(crate) fn stand_harrowgate(
        &mut self,
        classes: [Class; MAX_PLAYERS],
        at: crate::harrow::Spot,
    ) {
        self.clear_the_yard();
        self.pack = None;
        self.critters = crate::critter::Critters::NONE;
        self.course = [crate::course::Run::default(); MAX_PLAYERS];
        self.phase = Phase::Fighting;
        for (i, class) in classes.into_iter().enumerate() {
            self.stand_on_camp_road(i, class, at);
        }
        self.park_absent();
    }

    /// One seat on a marked spot of the road, facing west: the east rise on a
    /// first arrival, the bend after a defeat, a restart or a reload.
    pub(crate) fn stand_on_camp_road(&mut self, i: usize, class: Class, spot: crate::harrow::Spot) {
        let aside = cm(spot.radius).mul(Fx::from_int(i as i32));
        let at = V3::new(cm(spot.x), Fx::ZERO, cm(spot.z).add(aside)).sub(self.map_origin());
        let kit = self.players[i].kit.kept_through_death();
        self.stand_fresh(i, class, at, V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO));
        self.players[i].kit = kit;
    }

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
        let kits = self.players.map(|player| player.kit);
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
            self.players[i].kit = kits[i];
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

    /// **The section's time**: frames left and frames in all, while the
    /// section under way has a clock that runs out; nothing otherwise. A
    /// [`Fail::Slow`] one is full until its first blow.
    pub fn section_time(&self) -> Option<(u32, u32)> {
        let now = self.standing_course()?;
        if now.time.is_some() {
            return None;
        }
        let memo = self.pack.as_ref()?.memo;
        let section = now.course.sections.get(now.section as usize)?;
        let gone = match memo[MEMO_FIRST] {
            0 => 0,
            at => self.frame.saturating_sub(at as u32 - 1),
        };
        section
            .fails
            .iter()
            .filter_map(|f| match *f {
                Fail::Slow(n) => Some(((n as u32).saturating_sub(gone), n as u32)),
                Fail::Below(_) => None,
            })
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
        // A drop: his feet below the line the section keeps.
        let section = now.course.sections.get(now.section as usize)?;
        let fell = section.fails.iter().any(|f| match *f {
            Fail::Below(h) => self.players[now.runner].pos.y.raw() < cm(h as i32).raw(),
            Fail::Slow(_) => false,
        });
        if fell {
            return Some((Why::Fell, None));
        }
        let out = self.section_time().is_some_and(|(left, _)| left == 0);
        (out && memo[MEMO_FIRST] > 0).then_some((Why::Slow, None))
    }

    /// **Back to the checkpoint** of section `section`, in one frame: the
    /// runner fresh on it, its targets whole, what did it shaking; the clock
    /// runs on.
    fn go_back(&mut self, section: u8, why: Why, culprit: Option<usize>) {
        let Some(now) = self.standing_course() else {
            return;
        };
        let (at, facing) = now.course.checkpoint(section);
        self.clear_the_yard();
        self.stand_fresh(now.runner, now.course.class, at, facing);
        for (i, target) in now.course.targets.iter().take(MAX_CRITTERS).enumerate() {
            if target.wave != section {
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
            // The existing course words are also the small, local lesson at
            // Harrowgate: X at the teacher starts this fighter's first course.
            // This is deliberately scoped to the camp and its teacher, so a
            // course word sent in another place has no new meaning.
            for (i, input) in wire.iter_mut().enumerate() {
                if !self.is_present(i)
                    || input.travel.destination() != Some(Destination::Course(CourseWord::Next))
                {
                    continue;
                }
                if !near_teacher(self, i) {
                    continue;
                }
                let class = self.players[i].class;
                if let Some(number) = COURSES.iter().position(|course| course.class == class) {
                    input.travel = Travel::NONE;
                    self.stand_course(number, i);
                    // The first hunt is paused while the lesson is under way;
                    // its creatures and state stay in the world for the return.
                    self.bred.on = false;
                }
                return;
            }
            return;
        };
        let under_way = now.started && now.time.is_none();
        let n = COURSES.len();
        let story_courses = self.harrow_hunt_laid();
        let first_for_class = || {
            COURSES
                .iter()
                .position(|course| course.class == now.course.class)
        };
        let previous_for_class = || {
            COURSES[..now.number]
                .iter()
                .rposition(|course| course.class == now.course.class)
        };
        let next_for_class = || {
            COURSES
                .iter()
                .enumerate()
                .skip(now.number + 1)
                .find_map(|(i, course)| (course.class == now.course.class).then_some(i))
                .or_else(first_for_class)
        };
        let mut asked = None;
        for (i, input) in wire.iter_mut().enumerate() {
            let destination = input.travel.destination();
            let number = match destination {
                Some(Destination::Restart) => now.number,
                Some(Destination::Course(CourseWord::Again)) => now.number,
                Some(Destination::Course(CourseWord::Next)) if story_courses => {
                    next_for_class().unwrap_or(now.number)
                }
                Some(Destination::Course(CourseWord::Previous)) if story_courses => {
                    previous_for_class().unwrap_or(now.number)
                }
                Some(Destination::Course(CourseWord::Next)) => (now.number + 1) % n,
                Some(Destination::Course(CourseWord::Previous)) => (now.number + n - 1) % n,
                _ => continue,
            };
            input.travel = Travel::NONE;
            if asked.is_none() && self.is_present(i) && (i == now.runner || !under_way) {
                asked = Some((number, i, destination));
            }
        }
        if let Some((number, runner, destination)) = asked {
            if self.harrow_hunt_laid()
                && first_for_class() == Some(now.number)
                && destination == Some(Destination::Course(CourseWord::Previous))
            {
                let mut classes = [Class::Recruit; MAX_PLAYERS];
                for (i, player) in self.players.iter().enumerate() {
                    classes[i] = player.class;
                }
                self.bred.on = true;
                self.stand_harrowgate(classes, crate::harrow::ROAD);
            } else {
                self.stand_course(number, runner);
            }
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
        // A ball half again the size it was raised at has been held.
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
        // **A blow on the crossed one is its own section's**, whatever else
        // the same blow broke: asked before the section can be done with.
        if let Some((why, Some(k))) = self.section_failed() {
            self.go_back(targets[k].wave, why, Some(k));
            return;
        }
        // The section: done, or failed, or begun. Done comes first: a last
        // blow on the frame the time runs out is inside it.
        let Some(after) = self.standing_course() else {
            return;
        };
        // Against the section the run was last in, not the one `now` saw:
        // the blow that cleared it has already landed by then.
        let cleared = after.section.min(targets.len() as u8);
        if cleared != self.course[now.runner].reached {
            // Done: on to the next, its clocks at nought.
            if let Some(pack) = self.pack.as_mut() {
                pack.memo[MEMO_FIRST] = 0;
                pack.memo[MEMO_BLOW] = 0;
            }
            self.course[now.runner].reached = cleared;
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
                self.go_back(now.section, why, culprit);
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
