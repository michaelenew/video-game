//! Guard test: a simulation frame has to fit inside a frame, several times over.
//!
//! The simulation is not the expensive part of this game and it must stay that
//! way, because it is the part that runs *more than once* per picture. A
//! rendered frame draws once; a rollback re-simulates a whole prediction window
//! -- `net::MAX_ROLLBACK_FRAMES`, twelve at the time of writing -- inside that
//! same 16.7 ms, and saves a snapshot for every one of them. So a cost that
//! looks harmless per frame arrives multiplied, and it arrives exactly when the
//! player is already having a bad time: mid-rollback, which is to say mid-lag.
//!
//! That is what makes a performance rule here a *relationship* rather than a
//! number, in the same sense as `feel.rs`: the simulation may spend a quarter
//! of a frame on a whole rollback burst, and nothing more. Divided across the
//! window, that is a thirty-second of a frame for one advance.
//!
//! Three tests, and the two that do not look at a clock are the load-bearing
//! ones. A wall clock on a shared machine can only be trusted with a wide
//! margin, so [`a_frame_of_simulation_fits_its_budget`] is set to catch a
//! catastrophe -- an accidental quadratic, an unbounded scan, a blocking call
//! -- rather than a slow drift. The drift is caught deterministically instead,
//! by counting what a frame *allocates* and measuring what a snapshot *costs to
//! copy*, neither of which varies with how busy the machine is.

use sim::class::{ALL_CLASSES, Class};
use sim::monster::MAX_MONSTERS;
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Input, TICK_HZ, World};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

#[path = "clock/frame_clock.rs"]
mod frame_clock;

// ---------------------------------------------------------------------------
// The budgets
// ---------------------------------------------------------------------------

/// How long one simulated frame lasts, in nanoseconds. The whole budget.
const FRAME_NS: u128 = 1_000_000_000 / TICK_HZ as u128;

/// What one call to `World::advance` may cost.
///
/// A quarter of the frame for the simulation, divided by the twelve frames a
/// rollback may re-simulate inside one -- see the note on this file. Roughly
/// a third of a millisecond (half of one while the window was eight, until
/// 2026-10-22), against a measured worst case of around fifty microseconds
/// for the heaviest class in a hunt, so there is still most of an order of
/// magnitude in hand. That margin is deliberate and is not slack to be spent:
/// it is what lets this run on a loaded laptop without crying wolf.
const ADVANCE_BUDGET_NS: u128 = FRAME_NS / 48;

/// The most a `World` may weigh.
///
/// Rollback copies one every single frame and keeps a ring of nine, so the
/// snapshot is the one structure in the game whose *size* is a running cost
/// rather than a one-off. Four kilobytes kept the whole ring inside a core's
/// L2 cache, which is what makes a save a memcpy nobody notices.
///
/// About 2.8 KiB since the world gained a second creature slot for the Pair
/// (2026-10-01: 2,856 bytes, from 2,680), and 3,520 bytes since it gained ten
/// critter slots and a pack brain (bestiary P3, 2026-10-01; see
/// `docs/design/critters.md`). **Twenty kilobytes since four fighters**
/// (2026-10-14: 17,808 bytes): two more fighters and everything they throw,
/// and an effect pool of 128 slots where there were twelve -- 12 KiB of it,
/// most of it empty `Option` tags on any given frame. A ring of nine is about
/// 160 KiB, which still sits in the L2 of anything that runs the game.
/// Raising this is a real decision -- it means every frame and every rollback
/// got heavier -- so change it deliberately, the way `knobs.rs` wants a
/// reason, rather than to make a red test green. **Twenty-one since eggs and
/// morphs** (2026-10-18, the owner's call): what each of four seats carries,
/// its morph and where it stands, and what lies on the floor -- about 640
/// bytes -- arrived as the Blood mage's territory took the last of the room.
/// A ring of nine is still under 190 KiB. **Twenty-two since the Blood
/// mage's ground grew** (2026-10-19, the owner's call): forty-eight patches
/// of her territory were full within a minute of play, so a long fight
/// traded old ground for new on every touch; a hundred and twenty-eight is
/// 1,280 bytes more. None of it goes over the network -- a peer is sent
/// inputs -- so its only cost is the copy, and a ring of nine is under 200
/// KiB. **Twenty-six for eight fighter slots** (2026-10-26, the owner's
/// call: exploration 0029, eight to a fight): 2,608 bytes of four more
/// fighters, the pools they fill held at four fighters' worth.
const SNAPSHOT_CAP: usize = 27 * 1024;

/// Frames per timed run. Ten seconds of play, so a move's whole lifecycle --
/// startup, active, recovery, and whatever it leaves on the field -- is inside
/// the measurement many times over.
const FRAMES: u32 = 600;

/// How many times each scenario is timed. The best run wins: noise on a shared
/// machine only ever makes something look slower, never faster, so the minimum
/// is the closest thing to the true cost that a wall clock can offer.
const REPEATS: usize = 3;

/// How many of the dearest readings are taken again, and how many times: see
/// [`a_frame_of_simulation_fits_its_budget`]. About two seconds.
const RETIMED: usize = 5;
const RETIMES: usize = 8;

/// What [`yardstick_ns`] reads on the container the budget table was made on.
const YARDSTICK_NS: u128 = 1_000_000;

// ---------------------------------------------------------------------------
// Counting what a frame allocates
// ---------------------------------------------------------------------------

thread_local! {
    /// Allocations on *this* thread. Thread-local rather than global because
    /// the test harness runs these in parallel, and a counter shared with
    /// whatever else is running would report someone else's work.
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

/// The system allocator, with a tally.
struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// One more allocation on this thread.
///
/// `try_with` rather than `with`: a thread being torn down has already dropped
/// its locals, and a panic from inside the allocator at that point would be a
/// mystery with no connection to the thing it is guarding.
fn bump() {
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Run `body` and say how many times it went to the heap.
fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

// ---------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------

/// A frame of simulation costs a small fraction of the frame it represents.
///
/// Every class, alone in the arena and in a hunt, because the creature roughly
/// triples the work and is the case a versus-only measurement would miss.
///
/// **Measured twice.** The minimum of three quick runs is only the true cost
/// if one of the three found the machine quiet, and on a shared host a slow
/// spell outlasts all three: the same build read 212 to 349 us (2026-12-23).
/// So the dearest [`RETIMED`] of the first pass are timed again,
/// [`RETIMES`] more times each and by turns, which spreads each one's runs
/// over seconds. It can only bring a reading down towards what the code
/// costs, never under it.
///
/// It prints the machine's own speed beside the answer ([`yardstick_ns`]): a
/// host that is slow all through is not something a minimum removes, and
/// without it a slow day looks like a slow change.
#[test]
fn a_frame_of_simulation_fits_its_budget() {
    let script = input_script(FRAMES);
    let time = |class: Class, build: fn(Class) -> World| {
        let mut world = build(class);
        let started = frame_clock::now();
        for inputs in &script {
            world.advance(*inputs);
        }
        // Kept so the optimiser cannot decide the whole match was
        // pointless and delete the thing being measured.
        std::hint::black_box(world.checksum());
        started.elapsed_ns() / script.len() as u128
    };

    let mut yard = yardstick_ns();
    let mut read = Vec::new();
    for class in ALL_CLASSES {
        for (scenario, build) in scenarios() {
            let best = (0..REPEATS).map(|_| time(class, build)).min();
            read.push((best.unwrap_or(u128::MAX), class, scenario, build));
        }
    }
    let dearest_first = |a: &(u128, Class, &str, _), b: &(u128, Class, &str, _)| b.0.cmp(&a.0);
    read.sort_by(dearest_first);
    for _ in 0..RETIMES {
        for (best, class, _, build) in read.iter_mut().take(RETIMED) {
            *best = (*best).min(time(*class, *build));
        }
        yard = yard.min(yardstick_ns());
    }
    read.sort_by(dearest_first);

    for (ns, class, scenario, _) in read.iter().take(RETIMED) {
        println!("  {ns:>7} ns  {class:?} in {scenario}");
    }
    println!(
        "  this machine: the yardstick took {yard} ns, {}% of the {YARDSTICK_NS} it takes where \
         docs/world/budgets/frame.md was measured",
        yard * 100 / YARDSTICK_NS
    );
    let (ns, class, scenario, _) = read[0];
    let where_ = format!("{class:?} in {scenario}");
    println!("worst frame, thread CPU time: {ns} ns ({where_}); budget {ADVANCE_BUDGET_NS} ns");
    assert!(
        ns <= ADVANCE_BUDGET_NS,
        "a simulation frame costs {ns} ns ({where_}), over the {ADVANCE_BUDGET_NS} ns budget.\n\
         That budget is a quarter of a {FRAME_NS} ns frame, shared out across the twelve frames a \
         rollback re-simulates inside one -- so this is not a frame being slightly slow, it is a \
         rollback no longer fitting in the time it has."
    );
}

/// A fixed piece of work that is not the simulation's: the machine's speed,
/// for reading a budget number by. Nothing is judged by it.
fn yardstick_ns() -> u128 {
    let started = frame_clock::now();
    let mut table = [1u64; 4096];
    for i in 0..1_000_000usize {
        let k = (table[i & 4095] as usize ^ i.wrapping_mul(0x9E37)) & 4095;
        table[k] = table[k].wrapping_mul(0x2545_f491_4f6c_dd1d) / 7 + i as u64;
    }
    std::hint::black_box(&table);
    started.elapsed_ns()
}

/// A frame of simulation never goes to the heap.
///
/// `sim` has no dependencies, no I/O and no floating point, and this is the
/// fourth member of that family: no allocation either. It matters for the same
/// reason the others do. An allocator is shared mutable state with a lock and a
/// tail: it is the classic source of a frame that takes a millisecond when the
/// last thousand took ten microseconds, which is exactly the stutter a player
/// reports as framiness rather than as slowness.
///
/// It is also the cheapest possible check, and unlike a clock it gives the same
/// answer on every machine. A `Vec` or a `String` appearing in the step is the
/// thing this catches, on the commit that adds it.
#[test]
fn a_frame_of_simulation_allocates_nothing() {
    let script = input_script(FRAMES);

    for class in ALL_CLASSES {
        for (scenario, build) in scenarios() {
            let mut world = build(class);
            // Built outside the count: constructing a world is allowed to
            // allocate, it is running one that is not.
            let allocations = allocations_during(|| {
                for inputs in &script {
                    world.advance(*inputs);
                }
            });
            assert_eq!(
                allocations, 0,
                "{class:?} in a {scenario} went to the heap {allocations} times over \
                 {FRAMES} frames. A simulation frame must not allocate: see this test's note."
            );
        }
    }
}

/// **The Broodmother's whole fight in the snapshot, run without the heap**: her
/// clocks, the brood at the cap and her floor full are all cells of the
/// `World`, so a copy is flat, it fits, and a minute of it never allocates.
#[test]
fn the_broodmother_fight_fits_the_snapshot_and_does_not_allocate() {
    let script = input_script(FRAMES);
    for class in ALL_CLASSES {
        let mut world = full_hollows(World::hunt_of([class; 2], SpeciesId::BROODMOTHER));
        assert!(std::mem::size_of_val(&world) <= SNAPSHOT_CAP);
        let allocations = allocations_during(|| {
            for inputs in &script {
                world.advance(*inputs);
                let copy = world.clone();
                std::hint::black_box(&copy);
            }
        });
        assert_eq!(
            allocations, 0,
            "{class:?} in the Hollows went to the heap {allocations} times"
        );
    }
}

/// Saving and restoring a frame is a copy, and a small one.
///
/// Two claims. The snapshot fits in [`SNAPSHOT_CAP`], and taking one does not
/// allocate -- which together are what make a save cheap enough to do on every
/// frame without thinking about it. A `World` that grew a heap-backed field
/// would still *work*; it would just quietly put an allocation and a pointer
/// chase into the hot path of the netcode, on both the save and the restore.
#[test]
fn a_snapshot_is_a_small_flat_copy() {
    let size = std::mem::size_of::<World>();
    assert!(
        size <= SNAPSHOT_CAP,
        "a World snapshot is {size} bytes, over the {SNAPSHOT_CAP}-byte cap. \
         Rollback copies one every frame and keeps nine of them, so this is a cost paid \
         continuously rather than once -- see the note on SNAPSHOT_CAP before raising it."
    );

    let script = input_script(120);
    let mut world = World::hunt([Class::ShadowReaver; 2]);
    for inputs in &script {
        world.advance(*inputs);
    }

    let allocations = allocations_during(|| {
        for _ in 0..64 {
            std::hint::black_box(world.clone());
        }
    });
    assert_eq!(
        allocations, 0,
        "cloning a World allocated {allocations} times, so the snapshot is no longer a flat copy."
    );
}

// ---------------------------------------------------------------------------
// The workload
// ---------------------------------------------------------------------------

/// The High Plane's trial line, run until the head is coming up to the
/// fighters.
fn broken_ground(c: Class) -> World {
    let mut w = World::heave_range([c; 2]);
    for _ in 0..360 {
        w.advance([Input::new(0); 2]);
    }
    w
}

/// Every fighter in the valley, stood at a map point of a reach (centimetres).
fn standing_at(c: Class, place: sim::arena::ArenaId, at: (i32, i32)) -> World {
    let mut w = World::arrive(
        [c; 2],
        sim::valley::Journey::default(),
        place,
        Some(0),
        MAX_PLAYERS as u8,
    );
    let o = w.map_origin();
    let ground = w.terrain();
    for (i, p) in w.players.iter_mut().enumerate() {
        let x = sim::arena::cm(at.0 + 150 * i as i32).sub(o.x);
        let z = sim::arena::cm(at.1).sub(o.z);
        let up = sim::V3::new(x, sim::Fx::from_int(1000), z);
        p.pos = sim::V3::new(x, ground.floor_below(up), z);
    }
    w
}

/// A way to set up a match, and what to call it when it is the one over budget.
type Scenario = (&'static str, fn(Class) -> World);

/// The shapes a match comes in, since the creature is most of the work when it
/// is present and none of it when it is not -- and two creatures, the most the
/// world holds, are twice that. The last is the same in the range: the biggest
/// arena and the most solids any arena has, which is what every collision,
/// floor and aiming query walks.
fn scenarios() -> [Scenario; 24] {
    [
        // Ground that breaks (`sim::heave`): the burrower's head still
        // going, and the fighters on what it has broken.
        ("broken ground", broken_ground),
        // The valley, one map of all its places: the Saddle, with every
        // other place's boxes in tiles around it, and a creature's room in it.
        ("the valley's saddle", |c| {
            World::arrive(
                [c; 2],
                sim::valley::Journey::default(),
                sim::arena::ArenaId::SADDLE,
                Some(0),
                MAX_PLAYERS as u8,
            )
        }),
        ("the valley's cliffs", |c| {
            World::arrive(
                [c; 2],
                sim::valley::Journey::default(),
                sim::arena::ArenaId::GALEWING,
                Some(0),
                MAX_PLAYERS as u8,
            )
        }),
        // The two busiest columns of the map since 2026-10-15: the foot of
        // the Spire, with its tower, its dome and its ruins stacked in the
        // tiles over it, and the foot of the Great Wood's Great Tree.
        ("the spire's foot", |c| {
            standing_at(c, sim::arena::ArenaId::SPIRE, (1000, -5300))
        }),
        ("the great tree's foot", |c| {
            standing_at(c, sim::arena::ArenaId::WOOD, (0, -33500))
        }),
        ("versus", |c| World::with_classes([c; 2])),
        // Four on the busiest King of the Hill map (`docs/design/
        // fight-spaces.md`): the most boxes a versus stage has, its drifts
        // raised and its updrafts asked of every body, every frame.
        ("four on the busiest hill map", |c| {
            let busiest = sim::versus::STAGES
                .iter()
                .filter(|s| s.hill.is_some())
                .max_by_key(|s| s.arena.get().solids().len() + 4 * s.drifts.len() + s.vents.len())
                .map_or(sim::arena::ArenaId::QUARRY, |s| s.arena);
            World::versus_in([c; 4], busiest)
        }),
        // Four on the five-point map: the most boxes a fight fought alone
        // may have (`arena::MAX_SOLIDS_FRONT`), every query walking all of
        // them, the line's five points asked of every body every frame.
        ("four on the five-point map", |c| {
            let mut w = World::versus_in([c; 4], sim::arena::ArenaId::KILNWORKS);
            w.front.locked = 0;
            w
        }),
        ("hunt", |c| World::hunt([c; 2])),
        // The Brackenmaw, which looks for its fighters down a line of sight.
        ("the brackenmaw", |c| {
            World::hunt_of([c; 2], SpeciesId::BRACKENMAW)
        }),
        ("two creatures", |c| {
            World::hunt_with([c; 2], [Some(SpeciesId::RIDGEBACK); MAX_MONSTERS])
        }),
        ("two creatures in the range", |c| {
            World::hunt_in(
                [c; 2],
                [Some(SpeciesId::RIDGEBACK); MAX_MONSTERS],
                sim::arena::ArenaId::RANGE,
            )
        }),
        // A pack of small bodies (bestiary P3): the dev pack, every critter
        // slot filled, so the ring, the tokens, the separation pairs and every
        // swing tested against ten boxes are all at their most.
        ("full pack", |c| {
            full_pack(World::hunt_of([c; 2], SpeciesId::GNATS))
        }),
        // The Gnawers in the Commons, every slot filled (their coop pack is
        // ten): the dart's hand-out, the pile-on's call, the latch, the gnaw
        // and the scramble all run on top of the generic pack.
        ("the gnawers' full pack", |c| {
            full_pack(World::hunt_of([c; 2], SpeciesId::GNAWERS))
        }),
        // And a pack with a creature in the fight as well -- the Broodmother's
        // and the Siegeshell's shape -- in the range.
        ("pack and creature in the range", |c| {
            full_pack(World::hunt_in(
                [c; 2],
                [Some(SpeciesId::RIDGEBACK), Some(SpeciesId::GNATS)],
                sim::arena::ArenaId::RANGE,
            ))
        }),
        // The Hornback's herd running a stampede on the crossing: every cow
        // steered down its lane round every lee and every fallen fighter, the
        // swept stop asked of the boulders, the cart standing as a solid.
        ("the herd's stampede on the crossing", |c| {
            herd_running(World::hunt_in(
                [c; 2],
                [Some(SpeciesId::HORNBACK), None],
                sim::arena::ArenaId::HORNBACK_CROSSING,
            ))
        }),
        // Everything the hunt's lore can hold (bestiary P4 to P7): the dev
        // creature in the range, every hazard slot full where the fight is --
        // tar burning and spreading, smoke, a sinkhole, a strand, a vent on
        // its back -- every noise heard, both defended things standing, and
        // its senses asked of both fighters every frame.
        ("full floor in the range", |c| {
            full_floor(World::hunt_in(
                [c; 2],
                [Some(SpeciesId::SENTINEL), None],
                sim::arena::ArenaId::RANGE,
            ))
        }),
        // The Mireback with its whole floor down: every one of its sixteen
        // hazard slots full round the hunters -- tar, fire spreading along
        // it, slag standing, coals -- every brazier and swallow word read.
        ("full mire", |c| {
            full_mire(World::hunt_of([c; 2], SpeciesId::MIREBACK))
        }),
        // The Sandmaw in the Pan, loud: both sinkholes open, every cell of
        // the noise ring full, and its spine, its attention and its fences
        // against the islands walked every frame.
        ("the pan, loud", |c| {
            loud_pan(World::hunt_of([c; 2], SpeciesId::SANDMAW))
        }),
        // The Pair in the Den, both cats coiled for the twin pounce: two rigs
        // posed, and each posed again for its telegraph, every frame.
        ("the den, both coiled", |c| {
            both_coiled(World::hunt_of([c; 2], SpeciesId::PAIR))
        }),
        // The Broodmother at her worst: the brood at its cap round the
        // hunters, every sac held, every hazard slot full -- web patches,
        // strands across the floor, a glob -- and her clocks, guard and legs
        // read every frame.
        ("the hollows, full", |c| {
            full_hollows(World::hunt_of([c; 2], SpeciesId::BROODMOTHER))
        }),
        // The Mantis with its guard up between two hunters: its eyes written
        // and read for both every frame, every blow asked of its guard, its
        // memory and its arc drawn.
        ("the shrine, guarded", |c| {
            guarded_shrine(World::hunt_of([c; 2], SpeciesId::MANTIS))
        }),
        // The Siegeshell at the siege line: forty-four parts, six legs posed
        // procedurally, its parasites all down, its vents on the plates, a
        // stamp on the legs' channel while the beam winds up, and a hunter
        // on the crown -- every floor and wall query walks its shell.
        ("the valley, at the wall", |c| {
            siege_full(World::hunt_of([c; 2], SpeciesId::SIEGESHELL))
        }),
        // **A chase far from home** (exploration 0023): the Upper Meadow's
        // two Ridgebacks after their egg, out on the Bank's road a long way
        // from their range -- every step looked ahead for a way, the land's
        // slopes and the boxes round it asked, the world framed in another
        // place's coordinates.
        ("chase far from home", |c| far_from_home(c)),
    ]
}

/// The Upper Meadow's Ridgebacks out on the road after their egg, which
/// fighter one carries: [`scenarios`]'.
fn far_from_home(c: Class) -> World {
    let r = sim::valley::ranges::RANGES
        .iter()
        .find(|r| r.name == "Upper Meadow")
        .unwrap();
    let mut w = World::arrive(
        [c; 2],
        sim::valley::Journey::default(),
        r.arena,
        Some(0),
        MAX_PLAYERS as u8,
    );
    w.valley.keep.carry_egg(0, SpeciesId::RIDGEBACK);
    // The road down through the Mouth, out of their territory on the Bank
    // (they roam its meadow, road and all, since 2026-10-22); the creatures
    // thirty metres back along it.
    let o = w.map_origin();
    let ground = w.terrain();
    let at = |x: i32, z: i32| {
        let p = sim::V3::new(
            sim::arena::cm(x).sub(o.x),
            sim::Fx::from_int(1000),
            sim::arena::cm(z).sub(o.z),
        );
        sim::V3::new(p.x, ground.floor_below(p), p.z)
    };
    for (i, p) in w.players.iter_mut().enumerate() {
        p.pos = at(21000 - 150 * i as i32, -1700);
    }
    for (k, m) in w.monsters.iter_mut().flatten().enumerate() {
        m.pos = at(24000 + 300 * k as i32, -800);
    }
    for _ in 0..3 {
        w.advance([Input::default(); 2]);
    }
    assert!(w.den().out(), "the creatures are not out of their range");
    w
}

/// The Siegeshell at the siege line with everything in it: [`scenarios`]'.
fn siege_full(mut w: World) -> World {
    use sim::species::siegeshell::{self as ss, fight as f};
    let idle = [Input::default(); 2];
    w.advance(idle);
    if let Some(m) = w.monsters[0].as_mut() {
        // Its head twenty metres short of the wall.
        m.pos.x = sim::Fx::from_int(105);
        m.brain.grace = 0;
        m.doing = sim::monster::Doing::Startup {
            kind: ss::BEAM,
            left: ss::SPECIES.attack(ss::BEAM).startup,
        };
        f::leg::set(
            m,
            f::leg::Channel {
                kind: f::leg::STAMP,
                leg: 0,
                phase: f::leg::STARTUP,
                left: 60,
            },
        );
    }
    let crown = w.monsters[0]
        .as_ref()
        .map(|m| {
            let top = m.sp().shape(ss::CROWN_PART).max;
            m.rig().part_to_world(
                ss::CROWN_PART,
                sim::V3::new(sim::Fx::ZERO, top.y, sim::Fx::ZERO),
            )
        })
        .unwrap_or_default();
    w.players[0].pos = crown;
    w.advance(idle);
    let at = w.monsters[0].as_ref().map(|m| m.pos).unwrap_or_default();
    if let Some(pack) = w.pack.as_mut() {
        while sim::pack::spawn(pack, &mut w.critters, sim::species::gnawers::GNAWER, at, 0)
            .is_some()
        {}
    }
    w
}

/// **The Siegeshell's whole fight in the snapshot, run without the heap**:
/// its two channels, its anchors and ankles, its vents and its parasites are
/// cells of the `World`, so a copy is flat, it fits, and a minute of it never
/// allocates.
#[test]
fn the_siegeshell_fight_fits_the_snapshot_and_does_not_allocate() {
    let script = input_script(FRAMES);
    for class in ALL_CLASSES {
        let mut world = siege_full(World::hunt_of([class; 2], SpeciesId::SIEGESHELL));
        assert!(std::mem::size_of_val(&world) <= SNAPSHOT_CAP);
        let allocations = allocations_during(|| {
            for inputs in &script {
                world.advance(*inputs);
                let copy = world.clone();
                std::hint::black_box(&copy);
                std::hint::black_box(world.marks());
                std::hint::black_box(world.signs());
            }
        });
        assert_eq!(
            allocations, 0,
            "{class:?} in the Last Valley went to the heap {allocations} times"
        );
    }
}

/// The Mantis with its guard up, its prayer over.
fn guarded_shrine(mut w: World) -> World {
    use sim::species::mantis;
    let a = mantis::SPECIES.attack(mantis::GUARD);
    if let Some(m) = w.monsters[0].as_mut() {
        m.brain.grace = 0;
        m.doing = sim::monster::Doing::Active {
            kind: mantis::GUARD,
            left: a.active,
        };
    }
    w
}

/// **The Mantis's whole fight in the snapshot, run without the heap**: its
/// eyes, its memory and its guard are cells of the `World`, so a copy is
/// flat, it fits, and a minute of it never allocates.
#[test]
fn the_mantis_fight_fits_the_snapshot_and_does_not_allocate() {
    let script = input_script(FRAMES);
    for class in ALL_CLASSES {
        let mut world = guarded_shrine(World::hunt_of([class; 2], SpeciesId::MANTIS));
        assert!(std::mem::size_of_val(&world) <= SNAPSHOT_CAP);
        let allocations = allocations_during(|| {
            for inputs in &script {
                world.advance(*inputs);
                let copy = world.clone();
                std::hint::black_box(&copy);
                std::hint::black_box(world.marks());
                std::hint::black_box(world.signs());
            }
        });
        assert_eq!(
            allocations, 0,
            "{class:?} in the Shrine went to the heap {allocations} times"
        );
    }
}

/// Both cats winding up the twin pounce at the first fighter.
fn both_coiled(mut w: World) -> World {
    use sim::species::pair;
    let me = w.players[0].pos;
    for m in w.monsters.iter_mut().flatten() {
        m.brain.seen = me;
        m.brain.grace = 0;
        m.doing = sim::monster::Doing::Startup {
            kind: pair::TWIN,
            left: pair::SPECIES.attack(pair::TWIN).startup,
        };
        m.lob(pair::TWIN);
    }
    w
}

/// The Broodmother's fight with everything in it: [`scenarios`]' last.
fn full_hollows(mut w: World) -> World {
    use sim::hazard::{self, Hazard};
    use sim::species::broodmother::{Knob, fight as f};
    let at =
        |x: i32, z: i32| sim::V3::new(sim::Fx::from_int(x), sim::Fx::ZERO, sim::Fx::from_int(z));
    w.advance([Input::default(); 2]);
    if let Some(pack) = w.pack.as_mut() {
        let cap = Knob::BroodCap.raw().max(0);
        for k in 0..cap {
            sim::pack::spawn(
                pack,
                &mut w.critters,
                sim::species::gnawers::GNAWER,
                at(-8 + (k % 4) * 2, (k / 4) * 3 - 2),
                0,
            );
        }
    }
    let slots = w.lore.layout().hazards as i32;
    for i in 0..slots {
        let (x, z) = (-12 + (i % 4) * 5, (i / 4) * 5 - 7);
        let placed = match i % 3 {
            0 => Hazard::disc(f::PATCH, at(x, z), sim::Fx::from_int(2)),
            1 => Hazard::strand(f::STRAND, at(x, z), at(x + 4, z), sim::Fx::ratio(1, 4)),
            _ => Hazard::disc(f::GLOB, at(x, z), sim::Fx::ONE),
        };
        hazard::place(&mut w.lore, placed);
    }
    w
}

/// The Hornback's bull bellowing now, so the whole herd is about to run.
fn herd_running(mut w: World) -> World {
    use sim::species::hornback as h;
    let idle = [Input::default(); 2];
    for _ in 0..2 {
        w.advance(idle);
    }
    if let Some(pack) = w.pack.as_mut() {
        pack.mood = sim::pack::mood::HUNTING;
        pack.grace = 0;
    }
    if let Some(b) = w.critters.iter().position(|c| c.kind == h::BULL) {
        let bull = &mut w.critters[b];
        bull.state = sim::critter::is::STARTUP;
        bull.act = h::BELLOW;
        bull.timer = 1;
    }
    w
}

/// The Sandmaw's fight with its whole lore in use: two sinkholes and a full
/// ring of noises round the hunters.
fn loud_pan(mut w: World) -> World {
    use sim::hazard::{self, Hazard};
    use sim::noise::{self, NoiseKind};
    use sim::species::sandmaw::fight as f;
    let at =
        |x: i32, z: i32| sim::V3::new(sim::Fx::from_int(x), sim::Fx::ZERO, sim::Fx::from_int(z));
    hazard::place(
        &mut w.lore,
        Hazard::disc(f::SINKHOLE, at(-10, -3), sim::Fx::from_int(3)),
    );
    hazard::place(
        &mut w.lore,
        Hazard::disc(f::SINKHOLE, at(-10, 3), sim::Fx::from_int(3)),
    );
    for i in 0..8 {
        noise::make(
            &mut w.lore,
            NoiseKind::Footfall,
            at(-12 + i, (i % 3) - 1),
            (i % 2) as u8,
            1,
            0,
        );
    }
    w
}

/// Every hazard slot of the Mireback's fight filled round the hunters.
fn full_mire(mut w: World) -> World {
    use sim::hazard::{self, Hazard};
    use sim::species::mireback::fight as f;
    let at =
        |x: i32, z: i32| sim::V3::new(sim::Fx::from_int(x), sim::Fx::ZERO, sim::Fx::from_int(z));
    let r = sim::Fx::from_int(2);
    let kinds = [
        f::TAR,
        f::TAR,
        f::BURNING,
        f::TAR,
        f::SLAG,
        f::TAR,
        f::BURNING,
        f::TAR,
    ];
    for i in 0..16 {
        let kind = kinds[i % kinds.len()];
        let (x, z) = (-16 + (i as i32 % 4) * 4, (i as i32 / 4) * 4 - 6);
        let placed = if i == 15 {
            Hazard::strand(f::COALS, at(x, z), at(x + 4, z), sim::Fx::ONE)
        } else {
            Hazard::disc(kind, at(x, z), r)
        };
        hazard::place(&mut w.lore, placed);
    }
    w
}

/// Every hazard slot of the sentinel's fight filled round the hunters' marks.
fn full_floor(mut w: World) -> World {
    use sim::hazard::{self, Hazard};
    use sim::species::sentinel as s;
    w.lore.set_word(s::word::LAID, 1);
    let at =
        |x: i32, z: i32| sim::V3::new(sim::Fx::from_int(x), sim::Fx::ZERO, sim::Fx::from_int(z));
    let r = sim::Fx::from_int(3);
    let kinds = [
        s::TAR,
        s::BURNING,
        s::TAR,
        s::SMOKE,
        s::SINKHOLE,
        s::SNARE,
        s::TAR,
        s::BURNING,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        hazard::place(
            &mut w.lore,
            Hazard::disc(kind, at(-110 + i as i32 * 3, (i as i32 % 3) * 2 - 2), r),
        );
    }
    hazard::place(
        &mut w.lore,
        Hazard::strand(s::STRAND, at(-112, 6), at(-96, 6), sim::Fx::ONE),
    );
    hazard::place(
        &mut w.lore,
        Hazard::on_part(
            s::VENT,
            0,
            sim::species::ridgeback::RIDGE,
            sim::V3::ZERO,
            sim::Fx::ONE,
        ),
    );
    w
}

/// Every critter slot of a pack fight filled, spawned beside the pack's den.
fn full_pack(mut w: World) -> World {
    let Some(pack) = w.pack.as_mut() else {
        return w;
    };
    let home = pack.home;
    while sim::pack::spawn(pack, &mut w.critters, 0, home, 0).is_some() {}
    w
}

/// Deterministic inputs, seeded rather than clocked -- the same script every
/// run, so two measurements are of the same match and not of two different
/// ones. The same generator the soak uses.
///
/// Random buttons rather than a scripted rotation on purpose: what this is
/// timing is the *worst* thing the simulation can be made to do, and a fight
/// where every ability is thrown constantly and interrupted halfway is a
/// heavier load than one a person would actually play.
fn input_script(frames: u32) -> Vec<[Input; 2]> {
    let mut rng = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    (0..frames)
        .map(|_| {
            std::array::from_fn(|_| {
                let r = next();
                Input {
                    bits: (r & 0x1ff) as u16,
                    aim: (r >> 16) as u16,
                    pitch: ((r >> 32) as i16) / 8,
                    travel: Default::default(),
                    tune: Default::default(),
                }
            })
        })
        .collect()
}

/// **Every frame at the great tree's foot, one by one** (ignored: a reading,
/// not a guard). [`a_frame_of_simulation_fits_its_budget`] keeps the best of
/// three 600-frame *averages*, so a single frame several times the mean is
/// invisible to it -- and at the foot of the Great Tree single frames reach
/// 300-630 us on the line itself, past [`ADVANCE_BUDGET_NS`] (the creature
/// lead's round-3 report, 2026-12-19; docs/world/backlog.md). This prints the
/// mean, the quantiles and a histogram of every frame, every class, three
/// passes: run it on two checkouts, interleaved, to compare them.
///
/// `cargo test --release -p sim --test budget every_frame_at_the_great_tree -- --ignored --nocapture`
#[test]
#[ignore]
fn every_frame_at_the_great_tree() {
    let script = input_script(FRAMES);
    let mut all: Vec<u128> = Vec::new();
    // Each frame is the same work every pass, so the quickest of its passes
    // is the frame without the machine's noise: the worst of those is the
    // worst frame that is the simulation's own.
    let mut quickest = vec![u128::MAX; script.len()];
    let mut worst_quickest = (0u128, 0usize, 0usize);
    for class in ALL_CLASSES {
        quickest.fill(u128::MAX);
        for _ in 0..REPEATS {
            let mut w = standing_at(class, sim::arena::ArenaId::WOOD, (0, -33500));
            for (frame, inputs) in script.iter().enumerate() {
                let t = frame_clock::now();
                w.advance(*inputs);
                let ns = t.elapsed_ns();
                all.push(ns);
                quickest[frame] = quickest[frame].min(ns);
            }
            std::hint::black_box(w.checksum());
        }
        for (frame, ns) in quickest.iter().enumerate() {
            if *ns > worst_quickest.0 {
                worst_quickest = (*ns, class as usize, frame);
            }
        }
    }
    println!(
        "worst frame by its quickest pass: {}us (class {}, frame {})",
        worst_quickest.0 / 1000,
        worst_quickest.1,
        worst_quickest.2
    );
    all.sort_unstable();
    let n = all.len();
    let at = |num: usize, den: usize| all[(n - 1) * num / den] / 1000;
    println!(
        "every frame at the great tree's foot: n={n} mean={}us p50={} p90={} p99={} p99.9={} max={}; budget {}us",
        all.iter().sum::<u128>() / n as u128 / 1000,
        at(1, 2),
        at(9, 10),
        at(99, 100),
        at(999, 1000),
        at(1, 1),
        ADVANCE_BUDGET_NS / 1000,
    );
    let mut line = String::from("bins (us):");
    let mut lo = 0;
    for hi in [50u128, 100, 150, 200, 300, 500, 1000, u128::MAX] {
        let count = all
            .iter()
            .filter(|&&x| x / 1000 >= lo && x / 1000 < hi)
            .count();
        if hi == u128::MAX {
            line += &format!(" [{lo},inf):{count}");
        } else {
            line += &format!(" [{lo},{hi}):{count}");
        }
        lo = hi;
    }
    println!("{line}");
}

// ---------------------------------------------------------------------------
// The sweep: every frame, everywhere
// ---------------------------------------------------------------------------

/// One thing to time: a name, the world it starts from and what is pressed.
struct Case {
    name: String,
    world: World,
    script: Vec<[Input; 2]>,
}

/// Running and jumping: forward most of the time, turning slowly, a jump
/// (held) every second or so, and now and then an attack or the special.
fn running_script(frames: u32) -> Vec<[Input; 2]> {
    (0..frames)
        .map(|f| {
            let mut bits = Input::W;
            if f % 70 < 24 {
                bits |= Input::SPACE;
            }
            match f % 150 {
                40..=47 => bits |= Input::LEFT,
                90..=97 => bits |= Input::SHIFT,
                120..=127 => bits |= Input::SPECIAL,
                _ => {}
            }
            let aim = (f * 90) as u16;
            [
                Input::looking_at(bits, aim, -1200),
                Input::looking_at(0, 0, 0),
            ]
        })
        .collect()
}

/// Fighters of one class on the Underfall or the valley, stood at a map point
/// (centimetres), at `y` if given and on the floor under it if not.
fn stood_at(c: Class, place: sim::arena::ArenaId, x: i32, z: i32, y: Option<i32>) -> World {
    let mut w = World::arrive([c; 2], sim::valley::Journey::default(), place, None, 1);
    let o = w.map_origin();
    let ground = w.terrain();
    let x = sim::arena::cm(x).sub(o.x);
    let z = sim::arena::cm(z).sub(o.z);
    let y = match y {
        Some(y) => sim::arena::cm(y).sub(o.y),
        None => ground.floor_below(sim::V3::new(
            x,
            sim::Fx::from_int(300).min(ground.over_the_lower(x, z).y),
            z,
        )),
    };
    w.players[0].pos = sim::V3::new(x, y, z);
    w
}

fn sweep_cases() -> Vec<Case> {
    use sim::arena::ArenaId;
    use sim::class::MOVERS;
    let mut out = Vec::new();
    let flail = input_script(FRAMES);
    let run = running_script(FRAMES);
    for class in ALL_CLASSES {
        for (scenario, build) in scenarios() {
            out.push(Case {
                name: format!("{scenario} / {class:?}"),
                world: build(class),
                script: flail.clone(),
            });
        }
    }
    // The real places, each mover, running and flailing.
    let course = sim::underfall::course::course();
    let stand = |sort: sim::underfall::course::Sort| {
        course
            .stands
            .iter()
            .find(|s| s.sort == sort)
            .map(|s| (s.at.0, s.at.1, s.top + 100))
    };
    use sim::underfall::course::{LID_TOP, Sort};
    let mut spots: Vec<(&str, ArenaId, i32, i32, Option<i32>)> = vec![
        (
            "lip rail",
            ArenaId::UNDERFALL,
            -1900,
            100 * sim::underfall::lip::edge_z(-19),
            Some(100),
        ),
        ("herd", ArenaId::UNDERFALL, 0, 11500, None),
        ("lake swimming", ArenaId::UNDERFALL, 0, 42000, Some(-50)),
        ("lid", ArenaId::UNDERFALL, -1500, 58500, Some(LID_TOP + 100)),
        ("basin floor", ArenaId::UNDERFALL, 0, 10000, None),
        ("great tree", ArenaId::WOOD, 0, -33500, None),
    ];
    for (name, sort) in [
        ("course lookout", Sort::Lookout),
        ("course boulder", Sort::Boulder),
        ("course spire", Sort::Spire),
        ("course rest", Sort::Rest),
        ("course shelf", Sort::Shelf),
        ("course root", Sort::Root),
    ] {
        match stand(sort) {
            Some((x, z, y)) => spots.push((name, ArenaId::UNDERFALL, x, z, Some(y))),
            None => println!("no stand for {name}"),
        }
    }
    for class in MOVERS {
        // The wake spot, where the world puts you.
        let wake = World::arrive(
            [class; 2],
            sim::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        for (script, how) in [(&run, "run"), (&flail, "flail")] {
            out.push(Case {
                name: format!("wake spot, {how} / {class:?}"),
                world: wake.clone(),
                script: script.clone(),
            });
            for &(name, place, x, z, y) in &spots {
                let mut world = stood_at(class, place, x, z, y);
                if name == "herd" {
                    sim::underfall::stock_whole(&mut world);
                }
                out.push(Case {
                    name: format!("{name}, {how} / {class:?}"),
                    world,
                    script: script.clone(),
                });
            }
        }
    }
    // Every bred creature's home: the four nearest wake round the fighter.
    for (place, arena) in [("underfall", ArenaId::UNDERFALL), ("wood", ArenaId::WOOD)] {
        for k in sim::breed::world::kinds_of(arena) {
            let (x, z) = sim::breed::homes::home(k);
            let class = MOVERS[k % MOVERS.len()];
            out.push(Case {
                name: format!("home {k} ({place}) / {class:?}"),
                world: stood_at(class, arena, x * 100 + 800, z * 100, None),
                script: if k % 2 == 0 {
                    run.clone()
                } else {
                    flail.clone()
                },
            });
        }
    }
    // A swing with the other fighter far off along the crosshair, on the
    // map's diagonal: the longest line a swing asks about.
    for (i, class) in MOVERS.into_iter().enumerate() {
        for far in [60, 150] {
            let mut world = stood_at(class, ArenaId::UNDERFALL, -3000, 10000, None);
            let mut both = World::arrive(
                [class; 2],
                sim::valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                2,
            );
            std::mem::swap(&mut world, &mut both);
            world.players[0].pos = both.players[0].pos;
            let d = sim::Fx::from_int(far * 7 / 10);
            let at = both.players[0].pos;
            let to = sim::V3::new(at.x.add(d), at.y.add(sim::Fx::from_int(40)), at.z.add(d));
            let floor = world.terrain().floor_below(to);
            world.players[1].pos = sim::V3::new(to.x, floor, to.z);
            let aim = Input::QUARTER_TURN / 2 + i as u16;
            let script = (0..FRAMES)
                .map(|f| {
                    let bits = if f % 50 < 6 { Input::LEFT } else { 0 };
                    [
                        Input::looking_at(bits, aim, -300),
                        Input::looking_at(0, 0, 0),
                    ]
                })
                .collect();
            out.push(Case {
                name: format!("swing with a body {far} m off / {class:?}"),
                world,
                script,
            });
        }
    }
    // Every place on the map, and out of every one of its seams.
    for (i, place) in sim::valley::all().enumerate() {
        let class = MOVERS[i % MOVERS.len()];
        let name = place.arena.get().name;
        out.push(Case {
            name: format!("tour of {name} / {class:?}"),
            world: World::arrive(
                [class; 2],
                sim::valley::Journey::default(),
                place.arena,
                Some(0),
                2,
            ),
            script: run.clone(),
        });
        for (s, seam) in place.seams.iter().enumerate() {
            let class = MOVERS[(i + s) % MOVERS.len()];
            let mut world = World::arrive(
                [class; 2],
                sim::valley::Journey::default(),
                place.arena,
                None,
                1,
            );
            let mid = seam.zone.middle();
            let floor = world
                .terrain()
                .ground_under(sim::V3::new(mid.x, seam.zone.max.y, mid.z));
            world.players[0].pos = sim::V3::new(mid.x, floor, mid.z);
            let aim = sim::math::atan2_turns(mid.z, mid.x).raw() as u16;
            let script = (0..FRAMES)
                .map(|f| {
                    let jump = if f % 90 < 20 { Input::SPACE } else { 0 };
                    [
                        Input::looking_at(Input::W | jump, aim, -1500),
                        Input::looking_at(0, 0, 0),
                    ]
                })
                .collect();
            out.push(Case {
                name: format!("crossing from {name} by seam {s} / {class:?}"),
                world,
                script,
            });
        }
    }
    out
}

/// The one call a profiler is told to count (`valgrind --tool=callgrind
/// --collect-atstart=no --toggle-collect='*the_profiled_frame*'`).
#[inline(never)]
fn the_profiled_frame(w: &mut World, inputs: [Input; 2]) {
    w.advance(inputs);
    std::hint::black_box(w);
}

/// The bred homes with the dearest frames of all when each was last read
/// (`every_frame_everywhere`): rock on every side of the ones that lie there.
const CROWDED_HOMES: [usize; 2] = [26, 29];

/// **No second of a fight is over the budget**, where the dearest ones were.
///
/// [`a_frame_of_simulation_fits_its_budget`] takes the mean of a match, and a
/// mean hid this: for a second or two on end at two homes of the Underfall
/// every frame was twice the budget, because a creature that could not go back
/// to rest was asked where it would lie, afresh, each frame (2026-12-26). So
/// this reads frame by frame, each the quickest of its runs, with every class
/// that moves: which of them stands there was never what made it dear.
///
/// One frame in a hundred is let off, being the machine's or a first time.
#[test]
fn no_second_by_a_crowded_home_is_over_budget() {
    const RUNS: usize = 3;
    let mut worst = (0, String::new());
    for home in CROWDED_HOMES {
        let (x, z) = sim::breed::homes::home(home);
        for class in sim::class::MOVERS {
            for (how, script) in [
                ("run", running_script(FRAMES)),
                ("flail", input_script(FRAMES)),
            ] {
                let start = stood_at(
                    class,
                    sim::arena::ArenaId::UNDERFALL,
                    x * 100 + 800,
                    z * 100,
                    None,
                );
                let mut quickest = vec![u128::MAX; script.len()];
                for _ in 0..RUNS {
                    let mut w = start.clone();
                    for (q, inputs) in quickest.iter_mut().zip(&script) {
                        let t = frame_clock::now();
                        w.advance(*inputs);
                        *q = (*q).min(t.elapsed_ns());
                    }
                    std::hint::black_box(w.checksum());
                }
                quickest.sort_unstable();
                let p99 = quickest[(quickest.len() - 1) * 99 / 100];
                worst = worst.max((p99, format!("home {home}, {how}, {class:?}")));
            }
        }
    }
    let (ns, at) = worst;
    println!("ninety-nine frames in a hundred by a crowded home: {ns} ns at most ({at})");
    assert!(
        ns <= ADVANCE_BUDGET_NS,
        "{at}: one frame in a hundred is over {ns} ns; the budget is {ADVANCE_BUDGET_NS} ns"
    );
}

/// **Every frame of every case, timed one by one** (ignored: a reading, not a
/// guard -- docs/world/budgets/frame.md). Each case is run [`SWEEP_RUNS`]
/// times with the same inputs and each frame takes its quickest run, so what
/// is left is the code's cost and not the machine's.
///
/// `cargo test --release -p sim --test budget every_frame_everywhere -- --ignored --nocapture`
///
/// `SWEEP_SUMS=file` writes every case's per-frame `World::checksum`;
/// `SWEEP_ONLY=text` runs only the cases whose name holds it; `SWEEP_FRAME=n`
/// runs the first such case once, to frame `n`, and calls
/// [`the_profiled_frame`] for it.
#[test]
#[ignore]
fn every_frame_everywhere() {
    const SWEEP_RUNS: usize = 5;
    let only = std::env::var("SWEEP_ONLY").ok();
    let one = std::env::var("SWEEP_FRAME")
        .ok()
        .and_then(|n| n.parse::<usize>().ok());
    let mut cases = sweep_cases();
    if let Some(only) = &only {
        cases.retain(|c| c.name.contains(only.as_str()));
    }
    if let Some(n) = one {
        let case = &cases[0];
        let mut w = case.world.clone();
        for inputs in &case.script[..n] {
            w.advance(*inputs);
        }
        the_profiled_frame(&mut w, case.script[n]);
        println!("profiled {} frame {n}", case.name);
        return;
    }
    let mut sums = String::new();
    let mut all: Vec<u128> = Vec::new();
    let mut rows = Vec::new();
    for case in &cases {
        let mut quickest = vec![u128::MAX; case.script.len()];
        let mut first_sums = Vec::new();
        let mut cold = 0;
        for run in 0..SWEEP_RUNS {
            let mut w = case.world.clone();
            for (frame, inputs) in case.script.iter().enumerate() {
                let t = frame_clock::now();
                w.advance(*inputs);
                let ns = t.elapsed_ns();
                quickest[frame] = quickest[frame].min(ns);
                if run == 0 {
                    cold = cold.max(ns);
                    first_sums.push(w.checksum());
                } else {
                    assert_eq!(
                        first_sums[frame],
                        w.checksum(),
                        "{}: frame {frame} differs between runs",
                        case.name
                    );
                }
            }
        }
        for (frame, sum) in first_sums.iter().enumerate() {
            sums += &format!("{}\t{frame}\t{sum:016x}\n", case.name);
        }
        let (at, worst) = quickest
            .iter()
            .copied()
            .enumerate()
            .max_by_key(|&(_, ns)| ns)
            .unwrap();
        let mean = quickest.iter().sum::<u128>() / quickest.len() as u128;
        all.extend_from_slice(&quickest);
        quickest.sort_unstable();
        let p99 = quickest[(quickest.len() - 1) * 99 / 100];
        rows.push((worst, mean, p99, at, cold, case.name.clone()));
    }
    if let Ok(path) = std::env::var("SWEEP_SUMS") {
        std::fs::write(path, sums).unwrap();
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.0));
    println!("worst_us mean_us p99_us frame cold_us case");
    for (worst, mean, p99, at, cold, name) in &rows {
        println!(
            "{:.0} {:.0} {:.0} {at} {:.0} {name}",
            *worst as f64 / 1000.0,
            *mean as f64 / 1000.0,
            *p99 as f64 / 1000.0,
            *cold as f64 / 1000.0
        );
    }
    all.sort_unstable();
    let n = all.len();
    let at = |num: usize, den: usize| all[(n - 1) * num / den] / 1000;
    println!(
        "ALL cases={} frames={n} mean={}us p99={} p99.9={} max={}; over 250us: {}; over 347us: {}",
        rows.len(),
        all.iter().sum::<u128>() / n as u128 / 1000,
        at(99, 100),
        at(999, 1000),
        at(1, 1),
        all.iter().filter(|&&x| x > 250_000).count(),
        all.iter().filter(|&&x| x > ADVANCE_BUDGET_NS).count(),
    );
}

/// **What one save costs against one `advance`** (ignored: a reading, not a
/// guard). A rollback today is a load, then for every frame re-run an
/// `advance` AND a save (clone + checksum, `net::ggrs_glue`). GGRS's sparse
/// saving would keep only the last confirmed frame and re-run `advance`
/// alone from it. This prints the median and the p99 of each part, quiet (a
/// hunt) and crowded (the Underfall's crowded homes), and a rollback of 4,
/// 8 and 12 frames both ways.
///
/// `cargo test --release -p sim --test budget what_a_save_costs -- --ignored --nocapture`
#[test]
#[ignore]
fn what_a_save_costs() {
    fn pct(v: &mut [u128], p: usize) -> u128 {
        v.sort_unstable();
        v[(v.len() - 1) * p / 100]
    }
    let mut cases: Vec<(String, World, Vec<[Input; 2]>)> = vec![(
        "quiet: hunt, Shadow Reaver".into(),
        World::hunt([Class::ShadowReaver; 2]),
        input_script(FRAMES),
    )];
    for home in CROWDED_HOMES {
        let (x, z) = sim::breed::homes::home(home);
        cases.push((
            format!("crowded: Underfall home {home}, Dual mage"),
            stood_at(
                Class::DualMage,
                sim::arena::ArenaId::UNDERFALL,
                x * 100 + 800,
                z * 100,
                None,
            ),
            input_script(FRAMES),
        ));
    }
    for (name, start, script) in cases {
        let (mut adv, mut clone, mut sum, mut load) = (vec![], vec![], vec![], vec![]);
        for _ in 0..3 {
            let mut w = start.clone();
            for inputs in &script {
                let t = frame_clock::now();
                w.advance(*inputs);
                adv.push(t.elapsed_ns());
                let t = frame_clock::now();
                let s = std::hint::black_box(w.clone());
                clone.push(t.elapsed_ns());
                let t = frame_clock::now();
                std::hint::black_box(w.checksum());
                sum.push(t.elapsed_ns());
                let t = frame_clock::now();
                std::hint::black_box(s);
                load.push(t.elapsed_ns());
            }
        }
        let a = pct(&mut adv.clone(), 50);
        let c = pct(&mut clone.clone(), 50);
        let k = pct(&mut sum.clone(), 50);
        let l = pct(&mut load.clone(), 50);
        println!(
            "{name}: advance p50 {a} p99 {} | clone p50 {c} p99 {} | checksum p50 {k} p99 {} | load (clone+move) p50 {l}",
            pct(&mut adv, 99),
            pct(&mut clone, 99),
            pct(&mut sum, 99)
        );
        let save = c + k;
        for n in [4u128, 8, 12] {
            let now = l + n * (a + save);
            let sparse = l + n * a;
            println!(
                "   rollback of {n:2}: now {now} ns, sparse {sparse} ns ({}% of now); one save is {}% of one advance",
                sparse * 100 / now.max(1),
                save * 100 / a.max(1)
            );
        }
    }
    println!(
        "frame {FRAME_NS} ns; one rollback burst gets {} ns",
        FRAME_NS / 4
    );
}

/// **What awake bred animals cost**, one at a time (ignored: a reading). Stands
/// a Dual mage at each Underfall home, counts the records awake after a second,
/// and times `advance` there; the pool is one record per KIND, so "more awake"
/// means more kinds near a fighter at once.
///
/// `cargo test --release -p sim --test budget what_awake_animals_cost -- --ignored --nocapture`
#[test]
#[ignore]
fn what_awake_animals_cost() {
    let script = input_script(FRAMES);
    let mut rows: Vec<(usize, usize, u128, u128, usize)> = vec![];
    for home in 0..sim::breed::world::KINDS {
        let (x, z) = sim::breed::homes::home(home);
        let start = stood_at(
            Class::DualMage,
            sim::arena::ArenaId::UNDERFALL,
            x * 100 + 800,
            z * 100,
            None,
        );
        let mut best = vec![u128::MAX; script.len()];
        let mut awake = 0;
        for _ in 0..2 {
            let mut w = start.clone();
            for (i, (q, inputs)) in best.iter_mut().zip(&script).enumerate() {
                let t = frame_clock::now();
                w.advance(*inputs);
                *q = (*q).min(t.elapsed_ns());
                if i == 120 {
                    awake = (0..sim::breed::world::KINDS)
                        .filter(|&k| w.bred.slot_of(k).is_some())
                        .count();
                }
            }
        }
        best.sort_unstable();
        rows.push((
            home,
            awake,
            best[best.len() / 2],
            best[(best.len() - 1) * 99 / 100],
            0,
        ));
    }
    for (home, awake, p50, p99, _) in &rows {
        println!("home {home}: awake {awake}, advance p50 {p50} p99 {p99} ns");
    }
    println!("budget one advance {ADVANCE_BUDGET_NS} ns");
}
