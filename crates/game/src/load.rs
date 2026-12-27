//! **The load, a few pieces a frame, under the opening's cover.**
//!
//! What a start builds used to be built in its first frame, which a browser
//! draws nothing during: the page stood still for the better part of a minute
//! and offered to be closed. So the dear things are built a few to a frame
//! ([`FRAME_MS`]) while the cover is up (`crate::opening`), which says how far along it is, and the
//! first view of the land is streamed the same way (`crate::stream`, after the
//! bodies here). With no cover to hide behind -- an arena fought on alone --
//! everything is built in the first frame, as it was.
//!
//! In order:
//! 1. The bodies grown from a species' table, a grid a frame
//!    (`crate::brackenmaw`, `crate::waders`).
//! 2. The first view of the land.
//! 3. The bodies of the creatures that have a formed one on disk
//!    (`crate::grown::model_of`): the file is what is drawn, so the grown
//!    stand-in is made only for one whose file has not come in as long as a
//!    cover waits for anything (`view::opening::AT_MOST`).
//!
//! **Those files are asked for when they can be wanted**: not by a start in
//! the Underfall, which has none of those creatures, but as soon as a place
//! that may show one is come to, or a screen that leads to one is up. A place
//! come to before its creature's file is in goes under the cover until it is
//! (`crate::opening`), a hunt too.
//!
//! **A course wants none of it** ([`wanted`]): its yard has targets and no
//! creature, and it is where a new player comes in. The stages wait there
//! undone, and are run when a place that wants them is come to, under the
//! cover that goes up for it.

use bevy::ecs::system::IntoSystem;
use bevy::platform::time::Instant;
use bevy::prelude::*;

/// How long a frame under the cover goes on building, in milliseconds: few
/// frames, each still short enough that a browser does not call the page
/// unresponsive. A piece is never cut, so a frame may run one piece over.
const FRAME_MS: f32 = 400.0;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Stage {
    #[default]
    Brackenmaw,
    Waders,
    Creatures,
    Done,
}

#[derive(Resource, Default)]
pub struct Loading {
    stage: Stage,
    /// The first frame builds nothing: it is the one that puts the cover up.
    covered: bool,
    /// How many pieces are built.
    pub pieces: u32,
    /// Whether the creatures' files have been asked for.
    asked: bool,
    /// Since when the world in hand has been short of a creature's body.
    waiting: Option<Instant>,
    /// Nothing is covering the build: build all there is in one frame.
    at_once: bool,
    /// The last call for stand-ins grew one, and may have more to grow.
    pub grew: bool,
    /// The world in hand has no use for what is left: nothing is built, and
    /// nothing waits for it.
    resting: bool,
}

/// Has a place any use for the creatures' bodies?
fn wanted(arena: sim::arena::ArenaId) -> bool {
    !sim::targets::is_yard(arena)
}

/// May any of the creatures whose body is a file wake in this place of a map,
/// on any frame? The valley's; not the Underfall's, nor a yard's.
pub fn may_wake_any(arena: sim::arena::ArenaId) -> bool {
    wanted(arena) && !sim::underfall::is(arena)
}

impl Loading {
    /// Whether there is nothing left to build that the world in hand wants.
    pub fn done(&self) -> bool {
        self.resting || self.stage == Stage::Done
    }

    /// The world in hand wants the bodies, or does not. Coming from a place
    /// that did not is a start: the cover is new, and so is the patience.
    fn look(&mut self, wanted: bool) {
        if self.resting && wanted {
            self.covered = false;
            self.at_once = false;
        }
        self.resting = !wanted;
    }

    /// Whether the land may be streamed: the grown bodies are in.
    pub fn bodies_grown(&self) -> bool {
        self.resting || matches!(self.stage, Stage::Creatures | Stage::Done)
    }

    /// Whether the world in hand is short of a creature's body (`lacks`).
    /// The stage that brings them is run again if it was done with.
    fn short_of(&mut self, lacks: bool) {
        if !lacks {
            self.waiting = None;
            return;
        }
        self.waiting.get_or_insert_with(Instant::now);
        if self.stage == Stage::Done && !self.given_up() {
            self.stage = Stage::Creatures;
            self.covered = false;
            self.at_once = false;
        }
    }

    /// Whether a file still on its way is to be waited for no longer.
    pub fn given_up(&self) -> bool {
        self.waiting
            .is_some_and(|t| t.elapsed().as_secs_f32() > view::opening::AT_MOST)
    }
}

pub struct LoadPlugin;

impl Plugin for LoadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Loading>().add_systems(PreUpdate, step);
    }
}

/// Ask for the creatures' files once they can be wanted, and see whether the
/// world in hand is waiting for one.
fn creatures(world: &mut World) {
    use crate::front::Screen;
    let arena = world.resource::<crate::Sim>().cur.arena;
    let leads_to_one = world
        .get_resource::<crate::front::Front>()
        .and_then(crate::front::Front::screen)
        .is_some_and(|s| {
            matches!(
                s,
                Screen::Hunts | Screen::More | Screen::Friends | Screen::Everything
            )
        });
    if !world.resource::<Loading>().asked && (leads_to_one || may_wake_any(arena)) {
        run(world, crate::beast::ask_for_models);
        world.resource_mut::<Loading>().asked = true;
    }
    let lacks = world
        .get_resource::<crate::beast::Bodies>()
        .is_some_and(|b| crate::beast::lacks_bodies(&world.resource::<crate::Sim>().cur, b));
    world.resource_mut::<Loading>().short_of(lacks);
}

/// Build the next piece, or with no cover up, all that is left.
fn step(world: &mut World) {
    creatures(world);
    if world.resource::<Loading>().stage == Stage::Done {
        return;
    }
    let wanted = wanted(world.resource::<crate::Sim>().cur.arena);
    world.resource_mut::<Loading>().look(wanted);
    if !wanted {
        return;
    }
    let covered = world.resource::<crate::Sim>().cur.valley.on
        && !world.resource::<crate::opening::Hold>().lifted();
    if !covered {
        world.resource_mut::<Loading>().at_once = true;
        // Until it is done, or all that is left is a file on its way.
        while next(world) {}
        return;
    }
    let mut loading = world.resource_mut::<Loading>();
    if !loading.covered {
        loading.covered = true;
        return;
    }
    let began = Instant::now();
    while next(world) && began.elapsed().as_secs_f32() * 1000.0 < FRAME_MS {}
}

/// Whether the stage's system says it has no more to do.
fn run<M>(world: &mut World, system: impl IntoSystem<(), bool, M> + 'static) -> bool {
    // A system of ours that cannot run is a bug, and skipping it would leave
    // the cover up for ever: take the stage as done, and say so.
    world.run_system_cached(system).unwrap_or_else(|e| {
        crate::platform::log(&format!("load: a stage could not run: {e}"));
        true
    })
}

/// Build the next piece; false when there is none to build this frame.
fn next(world: &mut World) -> bool {
    let (stage, at_once) = {
        let l = world.resource::<Loading>();
        (l.stage, l.at_once)
    };
    let (done, then) = match stage {
        Stage::Brackenmaw => (run(world, crate::brackenmaw::setup), Stage::Waders),
        Stage::Waders => (run(world, crate::waders::setup), Stage::Creatures),
        Stage::Creatures => {
            if !at_once && !world.resource::<crate::stream::Stream>().is_opened() {
                return false;
            }
            let done = run(world, crate::beast::grow_stand_ins);
            if !done && !world.resource::<Loading>().grew {
                // Waiting for a file: nothing more this frame.
                return false;
            }
            (done, Stage::Done)
        }
        Stage::Done => return false,
    };
    let mut loading = world.resource_mut::<Loading>();
    loading.pieces += 1;
    loading.grew = false;
    if done {
        loading.stage = then;
    }
    !loading.done()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::ArenaId;

    #[test]
    fn a_course_builds_no_creature_and_the_next_place_builds_them_all() {
        assert!(!wanted(ArenaId::YARD));
        for id in [ArenaId::UNDERFALL, ArenaId::HEARTH, ArenaId::RANGE] {
            assert!(wanted(id), "{id:?}");
        }
        let mut l = Loading::default();
        l.look(false);
        assert!(l.done() && l.bodies_grown(), "a course waits for nothing");
        assert_eq!(l.stage, Stage::default(), "and has built nothing");
        // As if the course had been opened with no cover up.
        l.at_once = true;
        l.look(true);
        assert!(!l.done() && !l.bodies_grown(), "the next place waits");
        assert!(!l.at_once && !l.covered && !l.given_up());
        // Looked at again part way, it goes on where it was.
        l.covered = true;
        l.stage = Stage::Waders;
        l.look(true);
        assert!(l.covered && l.stage == Stage::Waders);
        // And one that is done stays so, there and back.
        l.stage = Stage::Done;
        l.look(false);
        l.look(true);
        assert!(l.done());
    }

    #[test]
    fn neither_a_course_nor_the_underfall_waits_for_a_creatures_file() {
        use sim::arena::ArenaId;
        assert!(!may_wake_any(ArenaId::YARD), "it is on a map of its own");
        assert!(!may_wake_any(sim::underfall::START));
        assert!(may_wake_any(ArenaId::HEARTH));
    }

    #[test]
    fn a_place_short_of_a_creature_runs_its_stage_again() {
        let mut l = Loading {
            stage: Stage::Done,
            covered: true,
            at_once: true,
            ..Loading::default()
        };
        l.short_of(false);
        assert!(l.done());
        l.short_of(true);
        assert!(!l.done() && !l.covered && !l.at_once && !l.given_up());
        assert_eq!(l.stage, Stage::Creatures);
        // Waited for as long as a cover waits, and no longer.
        l.waiting = Instant::now().checked_sub(std::time::Duration::from_secs(21));
        assert!(l.given_up());
        l.stage = Stage::Done;
        l.short_of(true);
        assert!(l.done(), "a body that cannot be had is not tried for ever");
        l.short_of(false);
        assert!(!l.given_up());
    }
}
