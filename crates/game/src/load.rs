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
//!    stand-in is made only for one whose file has not come by the time it is
//!    all that is left ([`WAIT`]).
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

/// How long a creature's file is waited for, once nothing else is left to
/// build, before its stand-in is grown, in seconds.
const WAIT: f32 = 8.0;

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
    /// Since when the creatures' files are all that may still be coming.
    waiting: Option<Instant>,
    /// Nothing is covering the build: wait for nothing.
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
            self.waiting = None;
        }
        self.resting = !wanted;
    }

    /// Whether the land may be streamed: the grown bodies are in.
    pub fn bodies_grown(&self) -> bool {
        self.resting || matches!(self.stage, Stage::Creatures | Stage::Done)
    }

    /// Whether a file still on its way is to be waited for no longer.
    pub fn out_of_patience(&self) -> bool {
        self.at_once
            || self
                .waiting
                .is_some_and(|t| t.elapsed().as_secs_f32() > WAIT)
    }
}

pub struct LoadPlugin;

impl Plugin for LoadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Loading>().add_systems(PreUpdate, step);
    }
}

/// Build the next piece, or with no cover up, all that is left.
fn step(world: &mut World) {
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
        while !world.resource::<Loading>().done() {
            next(world);
        }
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
            if !at_once {
                if !world.resource::<crate::stream::Stream>().is_opened() {
                    return false;
                }
                world
                    .resource_mut::<Loading>()
                    .waiting
                    .get_or_insert_with(Instant::now);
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
        assert!(!l.at_once && !l.covered && !l.out_of_patience());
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
}
