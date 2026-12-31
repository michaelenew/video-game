//! **What drawing a swarm costs** (`view::wild`): the Underfall's swarms are
//! one record each in the snapshot and many bodies on the screen, so the
//! renderer derives every member each picture. This measures that, with the
//! most that can be awake at once (all four swarms, 432 members), and holds
//! it to the view budget -- an eighth of a frame, shared with everything else
//! `view` does -- and to the rule that the path from snapshot to screen does
//! not allocate.
//!
//! The same thread CPU clock as the frame budgets counts drawing time.
//! What it measures is `World::terrain()` (the ground a member stands on, built
//! once a picture) and `view::wild::mites`: 76 members is the figure the report
//! quotes beside the 220 of the largest.

use sim::breed::bred::TABLE;
use sim::breed::world::{KINDS, LIVE};
use sim::{Class, Input, World};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
#[path = "../../sim/tests/clock/frame_clock.rs"]
mod frame_clock;
use view::wild::{MAX_MITES, Mite, mites};

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const FRAME_NS: u128 = 1_000_000_000 / sim::TICK_HZ as u128;
const VIEW_BUDGET_NS: u128 = FRAME_NS / 8;

fn swarms() -> Vec<usize> {
    (0..KINDS)
        .filter(|&k| TABLE[k].genome.mind.swarm.count > 0)
        .collect()
}

/// A world with a swarm of each given kind awake, one to a slot.
fn awake(kinds: &[usize]) -> World {
    let mut w = World::bred_hunt([Class::Champion; 2], kinds[0], 12);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    for (slot, &kind) in kinds.iter().enumerate().skip(1) {
        let mut other = World::bred_hunt([Class::Champion; 2], kind, 12);
        for _ in 0..90 {
            other.advance([Input::default(); 2]);
        }
        let s = other.bred.slot_of(kind).expect("woke");
        w.bred.live[slot] = other.bred.live[s];
    }
    assert!(w.bred.live.iter().filter(|l| l.alive()).count() >= kinds.len().min(LIVE));
    w
}

fn time(w: &World, rounds: u32) -> (f64, usize) {
    let mut out = vec![Mite::default(); MAX_MITES];
    let mut best = u128::MAX;
    let mut n = 0;
    for _ in 0..5 {
        let t0 = frame_clock::now();
        for _ in 0..rounds {
            let ground = w.terrain();
            n = mites(w, &ground, &mut out);
        }
        best = best.min(t0.elapsed_ns() / rounds as u128);
    }
    (best as f64 / 1000.0, n)
}

#[test]
fn drawing_every_swarm_awake_at_once_fits_the_view_budget() {
    let all = swarms();
    assert!(all.len() <= LIVE);
    let total: usize = all
        .iter()
        .map(|&k| TABLE[k].genome.mind.swarm.count as usize)
        .sum();
    // The pool is the larger of the two places' swarms at once: only one
    // place's creatures are live at a time (`world::kinds_of`).
    let wood: usize = (sim::breed::world::KINDS..sim::breed::world::ALL)
        .map(|k| TABLE[k].genome.mind.swarm.count as usize)
        .sum();
    assert_eq!(
        total.max(wood),
        MAX_MITES,
        "the pool is every swarm of a place at once"
    );
    for &kind in &all {
        let w = awake(&[kind]);
        let (us, n) = time(&w, 200);
        println!(
            "swarm of {} (kind {kind}): {n} members in {us:.1} us a picture",
            TABLE[kind].genome.mind.swarm.count
        );
        assert_eq!(n, TABLE[kind].genome.mind.swarm.count as usize);
    }
    // The figure the report quotes: a swarm of 77, as the brief put it, made
    // of the first swarm's record (the table has 224, 57, 57 and 94).
    {
        let w = awake(&[all[0]]);
        let mut record = sim::breed::world::swarm_of(&w.bred.live[0]).expect("a swarm");
        record.count = 77;
        let mut out = vec![sim::V3::ZERO; 255];
        let ground = w.terrain();
        let mut best = u128::MAX;
        for _ in 0..5 {
            let t0 = frame_clock::now();
            for _ in 0..200 {
                let ground = w.terrain();
                record.fill(w.frame as i32, &ground, &mut out);
            }
            best = best.min(t0.elapsed_ns() / 200);
        }
        let _ = ground;
        println!("a swarm of 77: {:.1} us a picture", best as f64 / 1000.0);
    }
    let w = awake(&all);
    let (us, n) = time(&w, 100);
    println!(
        "all {} swarms: {n} members in {us:.1} us a picture",
        all.len()
    );
    assert_eq!(n, total, "every member of the Underfall's swarms is drawn");
    assert!(n <= MAX_MITES);
    assert!(
        (us * 1000.0) as u128 <= VIEW_BUDGET_NS,
        "{us:.1} us a picture for {n} members, over an eighth of a frame ({} us)",
        VIEW_BUDGET_NS / 1000
    );
}

#[test]
fn drawing_a_swarm_allocates_nothing() {
    let w = awake(&swarms());
    let mut out = vec![Mite::default(); MAX_MITES];
    let ground = w.terrain();
    mites(&w, &ground, &mut out);
    let before = ALLOCATIONS.with(Cell::get);
    for _ in 0..300 {
        mites(&w, &ground, &mut out);
    }
    let n = ALLOCATIONS.with(Cell::get) - before;
    assert_eq!(n, 0, "{n} allocations in 300 pictures of the swarms");
    // And the terrain a picture builds for them.
    let before = ALLOCATIONS.with(Cell::get);
    for _ in 0..300 {
        let ground = w.terrain();
        mites(&w, &ground, &mut out);
    }
    let n = ALLOCATIONS.with(Cell::get) - before;
    println!("{n} allocations in 300 pictures, terrain included");
}

/// **A swarm thins as it is hit**: as many stay up as its health asks, one
/// that is down stays down, and it lies where it was however the swarm goes on.
#[test]
fn a_swarm_thins_as_it_loses_health_and_its_fallen_lie_still() {
    use sim::breed::mind::MAX_SWARM;
    use view::wild::{Lain, struck_off};
    let kind = swarms()[0];
    let count = sim::breed::world::genome_of(kind).mind.swarm.count as usize;
    let full = sim::breed::world::health_of(kind);
    let mut before = [false; MAX_SWARM];
    for health in (0..=full).rev() {
        let mut down = [false; MAX_SWARM];
        struck_off(kind, health, &mut down);
        let up = count - down.iter().filter(|d| **d).count();
        assert_eq!(up, (count * health as usize).div_ceil(full as usize));
        for i in 0..count {
            assert!(!before[i] || down[i], "{i} got up at {health}");
        }
        before = down;
    }

    let mut w = awake(&[kind]);
    let slot = w.bred.slot_of(kind).expect("awake");
    w.bred.live[slot].health /= 2;
    let mut lain = Lain::default();
    let mut out = vec![Mite::default(); MAX_MITES];
    let mut fallen: Vec<(u8, [f32; 3])> = Vec::new();
    for frame in 0..60 {
        w.advance([Input::default(); 2]);
        let ground = w.terrain();
        let n = mites(&w, &ground, &mut out);
        lain.lay(&w, &ground, &mut out[..n]);
        let down = out[..n]
            .iter()
            .filter(|m| m.kind as usize == kind && m.down);
        if frame == 10 {
            fallen = down.map(|m| (m.member, m.at)).collect();
            assert!(!fallen.is_empty());
        } else if frame > 10 {
            for m in down {
                if let Some((_, at)) = fallen.iter().find(|f| f.0 == m.member) {
                    assert_eq!(m.at, *at, "a fallen one moved");
                    assert_eq!(m.over, 2.0);
                }
            }
        }
    }
}
