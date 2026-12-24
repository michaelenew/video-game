//! **What drawing the sleepers costs** (`sim::breed::world::Pool::body_of`):
//! every kind of a place is a body in the picture, awake or resting, so each
//! picture works out where all of them stand. Held to the view's eighth of a
//! frame and to its rule that the path from snapshot to screen does not
//! allocate. The boxes are posed only for a body that has changed (`game::wild`),
//! which is the awake ones; posing every one of them is printed beside it.

use sim::arena::ArenaId;
use sim::beast::MAX_PARTS;
use sim::breed::world::{self, PartBox};
use sim::{Class, Input, V3, World};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::Instant;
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

const VIEW_BUDGET_US: f64 = 1_000_000.0 / sim::TICK_HZ as f64 / 8.0;

fn best_us(rounds: u32, mut body: impl FnMut()) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let from = Instant::now();
        for _ in 0..rounds {
            body();
        }
        best = best.min(from.elapsed().as_secs_f64() * 1e6 / rounds as f64);
    }
    best
}

fn picture(arena: ArenaId, checkpoint: Option<u8>) {
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        arena,
        checkpoint,
        1,
    );
    w.advance([Input::default()]);
    let origin = w.map_origin();
    let kinds = world::drawn_in(arena);
    let mut out = vec![Mite::default(); MAX_MITES];
    let blank = PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    };
    let mut boxes = [blank; MAX_PARTS];
    let mut bodies = 0;
    let standing = |bodies: &mut usize| {
        let ground = w.terrain();
        *bodies = kinds
            .clone()
            .filter_map(|k| w.bred.body_of(k, w.frame as i32, origin, &ground, false))
            .count();
    };
    standing(&mut bodies);
    assert!(bodies > 20, "{bodies} bodies");
    let stood = best_us(200, || standing(&mut bodies));
    let mut members = 0;
    let swarms = best_us(100, || members = mites(&w, &w.terrain(), &mut out));
    let mut parts = 0;
    let posed = best_us(50, || {
        let ground = w.terrain();
        parts = kinds
            .clone()
            .filter_map(|k| w.bred.body_of(k, w.frame as i32, origin, &ground, false))
            .map(|l| world::boxes(&l, w.frame as i32, origin, &mut boxes))
            .sum();
    });
    println!(
        "{bodies} bodies stood in {stood:.1} us a picture, {members} members of their swarms in {swarms:.1} us; \
         every body posed, {parts} boxes, {posed:.1} us"
    );
    assert!(
        stood + swarms <= VIEW_BUDGET_US,
        "{:.0} us a picture, over an eighth of a frame",
        stood + swarms
    );
    let before = ALLOCATIONS.with(Cell::get);
    for _ in 0..100 {
        standing(&mut bodies);
        mites(&w, &w.terrain(), &mut out);
    }
    assert_eq!(ALLOCATIONS.with(Cell::get), before, "a picture allocated");
}

#[test]
fn every_body_of_the_underfall_fits_the_view_budget() {
    picture(ArenaId::UNDERFALL, None);
}

#[test]
fn every_body_of_the_great_wood_fits_the_view_budget() {
    picture(ArenaId::WOOD, Some(0));
}
