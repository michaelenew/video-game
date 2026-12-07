//! The Lakestilts, stage 2 (`docs/world/creatures/lakestilts.md`): the herd
//! living before it is fought. It stands on the ground; its heads go down in
//! turns and the sentinel's on a rhythm nobody can pin; its young are kept
//! inside; and a fighter seen, a blow on a wader or a loud move startles it
//! into an Alert, two seconds of ripple, and a bolt away from the startler.
//!
//! Also here, because a species that is added to the world is added to every
//! frame: that a frame of the herd allocates nothing, that two runs of it
//! agree bit for bit, and what it costs, printed (`cargo test --test
//! lakestilts -- --nocapture`, and with `--release`).

use sim::arena::ArenaId;
use sim::critter::{Critters, MAX_CRITTERS, flag, is};
use sim::fixed::Fx;
use sim::math::V3;
use sim::pack;
use sim::species::SpeciesId;
use sim::species::lakestilts::{self as l, Knob, Mood};
use sim::state::Action;
use sim::{Class, Input, World};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::Instant;

// ---------------------------------------------------------------------------
// Counting what a frame allocates
// ---------------------------------------------------------------------------

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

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

fn bump() {
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

// ---------------------------------------------------------------------------
// A herd to look at
// ---------------------------------------------------------------------------

/// The herd on the low meadow, one hunter, who has not moved.
fn herd() -> World {
    let mut w = World::hunt_in(
        [Class::Champion; 2],
        [Some(SpeciesId::LAKESTILTS), None],
        ArenaId::HORNBACK,
    );
    w.players[1].health = 0;
    w
}

fn idle() -> [Input; 2] {
    [Input::default(); 2]
}

fn keep_up(w: &mut World) {
    w.players[0].health = w.players[0].full_health();
}

fn metres(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}

fn adults(w: &World) -> Vec<usize> {
    (0..MAX_CRITTERS)
        .filter(|i| w.critters[*i].alive() && w.critters[*i].kind == l::ADULT)
        .collect()
}

fn young(w: &World) -> Vec<usize> {
    (0..MAX_CRITTERS)
        .filter(|i| w.critters[*i].alive() && w.critters[*i].kind == l::YOUNG)
        .collect()
}

fn sentinel(w: &World) -> usize {
    (0..MAX_CRITTERS)
        .find(|i| w.critters[*i].has(flag::LEADER))
        .expect("a sentinel")
}

fn mood(w: &World) -> Mood {
    l::mood(&w.pack.expect("a pack"))
}

fn middle(w: &World) -> V3 {
    let ids: Vec<usize> = (0..MAX_CRITTERS)
        .filter(|i| w.critters[*i].alive())
        .collect();
    let n = ids.len() as i32;
    let sum = ids.iter().fold(V3::ZERO, |a, i| a.add(w.critters[*i].pos));
    V3::new(
        sum.x.div(Fx::from_int(n)),
        Fx::ZERO,
        sum.z.div(Fx::from_int(n)),
    )
}

fn flat(a: V3, b: V3) -> f32 {
    metres(a.sub(b).flat_len())
}

/// Put the one hunter somewhere, standing, with nothing in the way.
fn stand_at(w: &mut World, at: V3) {
    w.players[0].pos = V3::new(at.x, Fx::ZERO, at.z);
    w.players[0].vel = V3::ZERO;
}

/// A point `d` metres from `from`, along `yaw` (sixteen bits of a turn).
fn along(from: V3, yaw: u16, d: i32) -> V3 {
    from.add(V3::from_turns(Fx::from_raw(yaw as i32)).scale(Fx::from_int(d)))
}

// ---------------------------------------------------------------------------
// Living
// ---------------------------------------------------------------------------

#[test]
fn it_is_one_species_of_seven_adults_and_three_young_with_the_sentinel_first() {
    let w = herd();
    assert_eq!(w.critters.species, SpeciesId::LAKESTILTS);
    assert_eq!(SpeciesId::LAKESTILTS.0, 14);
    assert_eq!(adults(&w).len(), 7);
    assert_eq!(young(&w).len(), 3);
    let s = sentinel(&w);
    assert_eq!(
        w.critters[s].kind,
        l::ADULT,
        "the sentinel is an adult with a job"
    );
    assert_eq!(s, 0, "the first adult mustered");
    assert_eq!(
        sim::species::named("lakestilts").map(|s| s.id),
        Some(SpeciesId::LAKESTILTS)
    );
    // Crowns: the adult 3.6 m, the sentinel 3.8 m, the young 1.8 m.
    let at = |i: usize| metres(w.critters[i].body(w.critters.sp()).height);
    assert!((at(1) - 3.6).abs() < 0.02, "adult crown {}", at(1));
    assert!((at(s) - 3.8).abs() < 0.02, "sentinel crown {}", at(s));
    assert!((at(young(&w)[0]) - 1.8).abs() < 0.02);
}

#[test]
fn it_stands_on_the_ground_for_twelve_hundred_frames() {
    let mut w = herd();
    let s = sentinel(&w);
    let b = w.arena.get().bounds;
    let mut sentinel_down = Vec::new();
    let mut downs = 0;
    let mut was_down = false;
    let mut since = 0u32;
    for f in 0..1200 {
        w.advance(idle());
        keep_up(&mut w);
        assert_eq!(mood(&w), Mood::Calm, "frame {f}: nobody has come near");
        for i in 0..MAX_CRITTERS {
            let c = &w.critters[i];
            if i < 10 {
                assert!(c.alive(), "frame {f}: body {i} is alive");
            } else {
                assert!(!c.present());
            }
            if !c.present() {
                continue;
            }
            // (The first frames, a body settles its last centimetre onto the floor.)
            assert!(
                f < 12 || !c.has(flag::AIRBORNE),
                "frame {f}: body {i} is on the ground"
            );
            assert!(
                c.pos.y.raw().abs() < Fx::from_int(1).raw(),
                "frame {f}: body {i} stands on the floor, at {}",
                metres(c.pos.y)
            );
            assert!(
                c.pos.x.raw() >= b.lo_x.raw()
                    && c.pos.x.raw() <= b.hi_x.raw()
                    && c.pos.z.raw() >= b.lo_z.raw()
                    && c.pos.z.raw() <= b.hi_z.raw(),
                "frame {f}: body {i} is inside the place"
            );
        }
        // Never every adult with its head down at once.
        let drinking = adults(&w)
            .iter()
            .filter(|i| **i != s && l::head_is_down(&w.critters[**i]))
            .count();
        assert!(drinking <= 3, "frame {f}: {drinking} of six heads are down");
        downs = downs.max(drinking);
        // The sentinel's spans.
        let now = l::head_is_down(&w.critters[s]);
        since += 1;
        if now != was_down {
            sentinel_down.push((was_down, since));
            since = 0;
            was_down = now;
        }
    }
    assert!(downs >= 1, "somebody drinks");
    // Its head went down and up on spans inside the page's: three to nine
    // seconds down, two to seven up, never up for more than eight -- and not
    // the same twice running.
    let spans = &sentinel_down[1..];
    assert!(spans.len() >= 3, "the sentinel's head moved: {spans:?}");
    for (down, frames) in spans {
        let seconds = *frames as f32 / 60.0;
        if *down {
            assert!((3.0..=9.1).contains(&seconds), "down {seconds}");
        } else {
            assert!((1.9..=8.0).contains(&seconds), "up {seconds}");
        }
    }
    let mut distinct: Vec<u32> = spans.iter().map(|s| s.1).collect();
    distinct.sort();
    distinct.dedup();
    assert!(distinct.len() >= 3, "the rhythm is irregular: {spans:?}");
}

#[test]
fn the_crown_is_the_head_it_rises_and_drops_in_twelve_frames() {
    let mut w = herd();
    let s = sentinel(&w);
    let sp = w.critters.sp();
    let crown = |w: &World| metres(w.critters[s].body(sp).height);
    // Wait for the sentinel's head to go down, frame by frame.
    let mut heights = Vec::new();
    let mut seen_down = false;
    for _ in 0..3000 {
        w.advance(idle());
        keep_up(&mut w);
        heights.push(crown(&w));
        if l::head_is_down(&w.critters[s]) {
            seen_down = true;
        }
        if seen_down && !l::head_is_down(&w.critters[s]) && heights.len() > 40 {
            break;
        }
    }
    assert!(seen_down);
    let lowest = heights.iter().cloned().fold(f32::MAX, f32::min);
    let highest = heights.iter().cloned().fold(0.0, f32::max);
    assert!((lowest - 1.2).abs() < 0.02, "head down: crown {lowest}");
    assert!((highest - 3.8).abs() < 0.02, "head up: crown {highest}");
    // No jump between two frames is more than a twelfth of the way.
    let step = (3.8 - 1.2) / 12.0 + 0.02;
    for pair in heights.windows(2) {
        assert!((pair[1] - pair[0]).abs() <= step, "{pair:?}");
    }
}

#[test]
fn the_young_are_kept_inside() {
    let mut w = herd();
    for _ in 0..1200 {
        w.advance(idle());
        keep_up(&mut w);
    }
    let centre = middle(&w);
    let s = sentinel(&w);
    let mean = |ids: Vec<usize>| {
        ids.iter()
            .map(|i| flat(w.critters[*i].pos, centre))
            .sum::<f32>()
            / ids.len() as f32
    };
    let young = mean(young(&w));
    let ring = mean(adults(&w).into_iter().filter(|i| *i != s).collect());
    assert!(
        young < ring,
        "young {young} m from the middle, adults {ring}"
    );
}

// ---------------------------------------------------------------------------
// The startle
// ---------------------------------------------------------------------------

/// Start from the herd with a fighter standing 25 m off, to the west, and run
/// a little so heads and dice have settled.
fn quiet_herd() -> World {
    let mut w = herd();
    for _ in 0..60 {
        w.advance(idle());
    }
    w
}

/// The nearest adult to a point.
fn nearest_adult(w: &World, to: V3) -> usize {
    *adults(w)
        .iter()
        .min_by_key(|i| w.critters[**i].pos.sub(to).flat_len().raw())
        .unwrap()
}

#[test]
fn a_loud_move_within_ten_metres_startles_it_and_it_bolts_away() {
    let mut w = quiet_herd();
    let centre = middle(&w);
    let sp = w.critters.sp();
    // A fighter standing 9 m from the nearest adult, on the east side of the
    // herd (so it runs west, where the meadow is long), dodges: a dash is loud.
    let from = V3::new(centre.x.add(Fx::from_int(14)), Fx::ZERO, centre.z);
    let a = nearest_adult(&w, from);
    let near = w.critters[a].pos;
    let at = V3::new(near.x, Fx::ZERO, near.z.sub(Fx::from_int(9)));
    stand_at(&mut w, at);
    let before: Vec<V3> = (0..MAX_CRITTERS).map(|i| w.critters[i].pos).collect();
    w.players[0].action = Action::Dodge { left: 20 };
    w.advance(idle());
    keep_up(&mut w);
    assert_eq!(mood(&w), Mood::Alert, "the first sign");
    for i in adults(&w).into_iter().chain(young(&w)) {
        assert!(!l::head_is_down(&w.critters[i]), "every head is up");
        assert!(
            metres(w.critters[i].body(sp).height) > 1.7,
            "head up means the crown is up"
        );
    }
    // Two seconds of ripple, still: nobody has moved more than a step.
    for _ in 0..(l::knob(Knob::RippleFrames) - 2) {
        w.advance(idle());
        keep_up(&mut w);
    }
    assert_eq!(mood(&w), Mood::Alert);
    for i in 0..10 {
        assert!(
            flat(w.critters[i].pos, before[i]) < 2.0,
            "body {i} stands through the ripple"
        );
    }
    // Then the bolt, away from the startler.
    let startler = w.players[0].pos;
    let was: Vec<f32> = (0..10).map(|i| flat(w.critters[i].pos, startler)).collect();
    for _ in 0..6 {
        w.advance(idle());
        keep_up(&mut w);
    }
    assert_eq!(mood(&w), Mood::Bolting);
    let mut peak = 0.0f32;
    for _ in 0..600 {
        w.advance(idle());
        keep_up(&mut w);
        let d = flat(middle(&w), startler);
        peak = peak.max(d);
    }
    assert!(peak > 22.0, "the herd ran: {peak} m from the startler");
    for i in 0..10 {
        let now = flat(w.critters[i].pos, startler);
        assert!(now > was[i] + 10.0, "body {i}: {} -> {now}", was[i]);
    }
    assert_eq!(mood(&w), Mood::Uneasy, "settled back, not trusting it");
    for _ in 0..(l::knob(Knob::UneasyFrames) + 60) {
        w.advance(idle());
        keep_up(&mut w);
    }
    assert_eq!(mood(&w), Mood::Calm);
}

#[test]
fn a_fighter_seen_by_an_adult_with_its_head_up_bolts_the_herd() {
    let mut w = quiet_herd();
    // Find an adult with its head up and stand in front of it, 12 m off.
    let a = adults(&w)
        .into_iter()
        .find(|i| !l::head_is_down(&w.critters[*i]))
        .expect("an adult with its head up");
    let c = w.critters[a];
    let at = along(c.pos, c.yaw, 12);
    // Clear of the herd's other bodies is not needed: bodies do not block sight.
    stand_at(&mut w, V3::new(at.x, Fx::ZERO, at.z));
    let mut first = None;
    for f in 0..120 {
        w.advance(idle());
        keep_up(&mut w);
        if mood(&w) == Mood::Alert && first.is_none() {
            first = Some(f);
        }
    }
    assert!(first.is_some(), "seen at 12 m, in its field, head up");
    assert!(first.unwrap() < 10, "seen within a few looks: {first:?}");
    // And two seconds later it runs.
    for _ in 0..(l::knob(Knob::RippleFrames) + 10) {
        w.advance(idle());
        keep_up(&mut w);
    }
    assert!(matches!(mood(&w), Mood::Bolting | Mood::Uneasy));
}

#[test]
fn a_fighter_watching_quietly_from_the_edge_startles_nothing() {
    let mut w = quiet_herd();
    let centre = middle(&w);
    let a = nearest_adult(&w, centre);
    let c = w.critters[a];
    // Out past sixteen metres of every adult, in front of them, standing.
    let far = along(centre, c.yaw, 24);
    stand_at(&mut w, V3::new(far.x, Fx::ZERO, far.z));
    for _ in 0..1200 {
        w.advance(idle());
        keep_up(&mut w);
        let near = adults(&w)
            .iter()
            .map(|i| flat(w.critters[*i].pos, w.players[0].pos))
            .fold(f32::MAX, f32::min);
        assert!(near > 16.0, "the watcher is past sixteen metres: {near}");
        assert_eq!(mood(&w), Mood::Calm);
    }
}

#[test]
fn walking_up_to_a_herd_that_has_not_seen_you_is_not_loud() {
    // From behind: in the blind sector the herd takes a moment to turn its
    // neck, and walking is not loud. At the least it is not startled at once.
    let mut w = quiet_herd();
    let a = sentinel(&w);
    let c = w.critters[a];
    let behind = along(c.pos, c.yaw.wrapping_add(1 << 15), 14);
    stand_at(&mut w, V3::new(behind.x, Fx::ZERO, behind.z));
    let mut alert_at = None;
    for f in 0..200 {
        w.advance(idle());
        keep_up(&mut w);
        if mood(&w) != Mood::Calm && alert_at.is_none() {
            alert_at = Some(f);
        }
    }
    // Seen, but not at once: a long neck turns slowly.
    if let Some(f) = alert_at {
        assert!(
            f + 1 >= l::knob(Knob::BlindFrames) - 6,
            "a flank approach costs the herd a moment: seen at {f}"
        );
    }
}

#[test]
fn a_blow_on_a_wader_bolts_the_herd_and_a_blow_on_the_sentinel_only_alarms_it() {
    // A blow on an adult that is not the sentinel.
    let mut w = quiet_herd();
    let s = sentinel(&w);
    let target = adults(&w).into_iter().find(|i| *i != s).unwrap();
    // The hunter is out of sight, far off behind a solid corner of the place.
    let c = w.critters[target];
    stand_at(
        &mut w,
        V3::new(c.pos.x, Fx::ZERO, c.pos.z.add(Fx::from_int(-40))),
    );
    let hit = |w: &mut World, i: usize| {
        pack::hurt(
            &mut w.pack,
            &mut w.critters,
            i,
            10,
            V3::ZERO,
            Fx::ZERO,
            Fx::ZERO,
        )
    };
    assert_eq!(hit(&mut w, target), 10);
    w.advance(idle());
    assert_eq!(mood(&w), Mood::Alert);
    for _ in 0..(l::knob(Knob::RippleFrames) + 6) {
        w.advance(idle());
        keep_up(&mut w);
    }
    assert_eq!(
        mood(&w),
        Mood::Bolting,
        "a wader other than the sentinel was struck"
    );

    // A blow on the sentinel, which survives.
    let mut w = quiet_herd();
    let s = sentinel(&w);
    let c = w.critters[s];
    stand_at(
        &mut w,
        V3::new(c.pos.x, Fx::ZERO, c.pos.z.add(Fx::from_int(-40))),
    );
    assert!(hit(&mut w, s) > 0);
    w.advance(idle());
    assert_eq!(mood(&w), Mood::Alert);
    let mut bolted = false;
    for _ in 0..(l::knob(Knob::AlertFrames) + 30) {
        w.advance(idle());
        keep_up(&mut w);
        bolted |= mood(&w) == Mood::Bolting;
    }
    assert!(
        !bolted,
        "the sentinel calls the alarm; the herd does not bolt"
    );
    assert_eq!(mood(&w), Mood::Uneasy);
}

#[test]
fn it_comes_back_to_the_near_rim_when_the_lake_has_been_quiet() {
    let mut w = quiet_herd();
    let home = w.pack.unwrap().home;
    let centre = middle(&w);
    let from = V3::new(centre.x, Fx::ZERO, centre.z.add(Fx::from_int(-14)));
    let a = nearest_adult(&w, from);
    let near = w.critters[a].pos;
    stand_at(
        &mut w,
        V3::new(near.x, Fx::ZERO, near.z.sub(Fx::from_int(9))),
    );
    w.players[0].action = Action::Dodge { left: 20 };
    for _ in 0..(l::knob(Knob::RippleFrames) + 900) {
        w.advance(idle());
        keep_up(&mut w);
    }
    let far = w.pack.unwrap().home;
    assert!(flat(far, home) > 10.0, "it drinks at the far water now");
    // The hunter leaves; the lake goes quiet.
    stand_at(
        &mut w,
        V3::new(Fx::from_int(-20), Fx::ZERO, Fx::from_int(0)),
    );
    for _ in 0..(l::knob(Knob::ReturnFrames) + 1500) {
        w.advance(idle());
        keep_up(&mut w);
    }
    assert!(flat(w.pack.unwrap().home, home) < 1.0, "home again");
    let sp = w.critters.sp();
    let _ = sp;
    let c = middle(&w);
    assert!(flat(c, home) < 6.0, "the herd is back: {} m", flat(c, home));
}

// ---------------------------------------------------------------------------
// What it costs the frame
// ---------------------------------------------------------------------------

/// A scripted run to look at: the hunter walks in toward the herd, so the
/// sight test, the loud test and the bolt all run.
fn script(frames: u32) -> Vec<[Input; 2]> {
    (0..frames)
        .map(|f| {
            let bits = if f % 600 < 300 { Input::W } else { 0 };
            [
                Input {
                    bits,
                    ..Input::default()
                },
                Input::default(),
            ]
        })
        .collect()
}

#[test]
fn a_frame_of_the_herd_allocates_nothing() {
    let mut w = herd();
    // Warm: the first frames lay the herd out.
    for _ in 0..30 {
        w.advance(idle());
    }
    // Quiet, then startled, then bolting: every branch of the frame.
    let script = script(900);
    let quiet = allocations_during(|| {
        for inputs in &script {
            w.advance(*inputs);
        }
    });
    w.players[0].action = Action::Dodge { left: 20 };
    let startled = allocations_during(|| {
        for _ in 0..600 {
            w.advance(idle());
        }
    });
    assert_eq!(
        (quiet, startled),
        (0, 0),
        "a frame of the herd went to the heap"
    );
}

#[test]
fn two_runs_of_the_herd_agree_bit_for_bit() {
    let run = || {
        let mut w = herd();
        let mut sums = Vec::new();
        for (f, inputs) in script(1500).into_iter().enumerate() {
            if f == 700 {
                w.players[0].action = Action::Dodge { left: 20 };
            }
            w.advance(inputs);
            if f % 100 == 0 {
                sums.push(w.checksum());
            }
        }
        sums.push(w.checksum());
        sums
    };
    assert_eq!(run(), run());
    // And a snapshot copied mid-run resumes exactly: what a rollback does.
    let mut a = herd();
    for inputs in script(400) {
        a.advance(inputs);
    }
    let mut b = a.clone();
    for inputs in script(600) {
        a.advance(inputs);
        b.advance(inputs);
    }
    assert_eq!(a.checksum(), b.checksum());
}

/// Nanoseconds one `World::advance` costs, the best of a few runs of a script.
fn per_step(build: &dyn Fn() -> World, script: &[[Input; 2]]) -> u128 {
    let mut best = u128::MAX;
    for _ in 0..5 {
        let mut w = build();
        let started = Instant::now();
        for inputs in script {
            w.advance(*inputs);
        }
        std::hint::black_box(w.checksum());
        best = best.min(started.elapsed().as_nanos() / script.len() as u128);
    }
    best
}

/// The per-step cost of `World::advance` with and without the full herd (ten
/// bodies), against the Hornback herd (nine bodies) as the precedent,
/// printed: the herd quiet (the hunter stands), and the hunter walking in on
/// it, which makes the herd look, startle, ripple and bolt. Not an assertion
/// about a clock beyond a catastrophe; the budget test is that, and this is
/// the number the herd is added to (`docs/world/budgets/frame.md`).
#[test]
fn what_the_herd_costs_a_step() {
    let with = || herd();
    let without = || {
        let mut w = herd();
        w.pack = None;
        w.critters = Critters::NONE;
        w
    };
    let hornback = || {
        let mut w = World::hunt_in(
            [Class::Champion; 2],
            [Some(SpeciesId::HORNBACK), None],
            ArenaId::HORNBACK,
        );
        w.players[1].health = 0;
        w
    };
    let quiet = vec![idle(); 600];
    let walking: Vec<[Input; 2]> = (0..600)
        .map(|f| {
            let bits = if f < 400 { Input::W } else { 0 };
            [
                Input {
                    bits,
                    aim: 0,
                    ..Input::default()
                },
                Input::default(),
            ]
        })
        .collect();
    let profile = if cfg!(debug_assertions) {
        "dev"
    } else {
        "release"
    };
    let mut worst_share = 0;
    for (what, script) in [("quiet", &quiet), ("walking in and startled", &walking)] {
        let (a, b, h) = (
            per_step(&with, script),
            per_step(&without, script),
            per_step(&hornback, script),
        );
        worst_share = worst_share.max(a.saturating_sub(b));
        println!(
            "lakestilts cost [{profile}, {what}]: advance with the full herd (10 bodies) {a} ns, \
             without {b} ns, the herd's share {} ns; the Hornback herd (9 bodies) {h} ns",
            a.saturating_sub(b)
        );
    }
    // Not a timing assertion beyond a catastrophe: half the step budget.
    let budget = 1_000_000_000u128 / 60 / 48;
    assert!(
        worst_share < budget / 2,
        "the herd takes {worst_share} ns of a {budget} ns step"
    );
}

#[test]
fn nothing_is_left_standing_that_is_not_a_critter() {
    // The herd is a pack and nothing else: no creature body in the world.
    let w = herd();
    assert!(w.monsters.iter().all(|m| m.is_none()));
    assert_eq!(w.critters.iter().filter(|c| c.present()).count(), 10);
    assert!(w.critters.iter().all(|c| c.state != is::DEAD));
}

#[test]
fn a_struck_wader_leaves_its_flinch_and_runs_with_the_herd() {
    let mut w = quiet_herd();
    let s = sentinel(&w);
    let target = adults(&w).into_iter().find(|i| *i != s).unwrap();
    let c = w.critters[target];
    stand_at(
        &mut w,
        V3::new(c.pos.x, Fx::ZERO, c.pos.z.add(Fx::from_int(-40))),
    );
    // A blow past the flinch threshold, that it survives.
    let dealt = pack::hurt(
        &mut w.pack,
        &mut w.critters,
        target,
        200,
        V3::ZERO,
        Fx::ZERO,
        Fx::ZERO,
    );
    assert_eq!(dealt, 200);
    assert_eq!(w.critters[target].state, is::FLINCH);
    let flinch = sim::critter::stat(
        w.critters.sp(),
        l::ADULT,
        sim::critter::CritterField::FlinchFrames,
    );
    let start = w.critters[target].pos;
    let mut left_at = None;
    for f in 0..(l::knob(Knob::RippleFrames) + 600) {
        w.advance(idle());
        keep_up(&mut w);
        if left_at.is_none() && w.critters[target].state == is::PROWL {
            left_at = Some(f);
        }
    }
    let left = left_at.expect("it left its flinch");
    assert!(
        left <= flinch + 30,
        "flinch is {flinch} frames, it was in it for {left}"
    );
    assert!(
        flat(w.critters[target].pos, start) > 10.0,
        "it ran with the herd"
    );
}
