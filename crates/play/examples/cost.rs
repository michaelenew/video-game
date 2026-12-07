//! What the play tool costs, measured. Run in release:
//!
//!     cargo run --release -p play --example cost
//!
//! * frames stepped a second through the whole session (hunter, governor,
//!   tape, books, event detection) in a creature fight;
//! * milliseconds an `obs` and an `eye` take (the picture drawn, and the
//!   command with its PNG written), in an arena and in the valley;
//! * whether the simulation's own step allocates: a counting allocator
//!   wraps only `World::advance_with`, and the hunter and the governor
//!   that feed it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use hunt::hand::Governor;
use sim::{Class, Input, World};

struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

fn ms(t: Instant, n: u32) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0 / n as f64
}

fn main() {
    // 1. The whole session, a fight with the hunter running.
    let dir = std::env::temp_dir().join("play-cost-shots");
    let mut s = play::Session::new();
    s.set_shots(&dir);
    s.run("start ridgeback champion");
    s.run("wake -hit -windup -new -kill");
    let t = Instant::now();
    let mut frames = 0;
    while frames < 3000 {
        let before = s.world().frame;
        s.run("do auto 5s");
        let ran = s.world().frame - before;
        if ran == 0 {
            s.run("start ridgeback champion");
            s.run("wake -hit -windup -new -kill");
        }
        frames += ran.max(1);
    }
    println!(
        "session, ridgeback fight, `do auto`: {:.0} frames/s ({frames} frames, {:.3} ms a frame; 60/s is real time)",
        frames as f64 / t.elapsed().as_secs_f64(),
        ms(t, frames)
    );

    // 2. obs, and eye in an arena.
    s.run("start ridgeback champion");
    s.run("do auto 2s");
    let t = Instant::now();
    for _ in 0..200 {
        std::hint::black_box(s.run("obs"));
    }
    let sample = s.run("obs");
    println!(
        "obs (command, ridgeback fight, {} lines): {:.3} ms",
        sample.lines().count(),
        ms(t, 200)
    );
    s.run("start gnawers champion");
    s.run("do auto 2s");
    let t = Instant::now();
    for _ in 0..200 {
        std::hint::black_box(s.run("obs"));
    }
    let sample = s.run("obs");
    println!(
        "obs (command, gnawer pack, {} lines): {:.3} ms",
        sample.lines().count(),
        ms(t, 200)
    );
    s.run("start ridgeback champion");
    s.run("do auto 2s");
    let t = Instant::now();
    for _ in 0..30 {
        std::hint::black_box(s.run("eye"));
    }
    println!(
        "eye 320x180, arena (command: draw + PNG + write): {:.2} ms",
        ms(t, 30)
    );
    let opts = eye::Options::new(320, 180);
    let t = Instant::now();
    for _ in 0..30 {
        std::hint::black_box(eye::draw_with(s.world(), 0, &opts));
    }
    println!("eye 320x180, arena (draw alone): {:.2} ms", ms(t, 30));

    // 3. eye in the valley.
    for place in ["hearth", "commons"] {
        let arena = sim::arena::named(place).expect("an arena");
        let w = World::arrive(
            [Class::Champion],
            sim::valley::Journey::default(),
            arena.id,
            None,
            1,
        );
        let t = Instant::now();
        for _ in 0..30 {
            std::hint::black_box(eye::draw_with(&w, 0, &opts));
        }
        println!(
            "eye 320x180, valley at {place} (draw alone): {:.2} ms",
            ms(t, 30)
        );
    }

    // 4. Allocation: the world's step, hunter and governor outside the count's
    // reach only for what they themselves do (they are counted separately).
    let mut w = World::hunt_of([Class::Champion], sim::species::SpeciesId::RIDGEBACK);
    let card = hunt::plans::card(sim::species::SpeciesId::RIDGEBACK).expect("a plan");
    let mut hunter = hunt::Hunter::of(card, 0, 0x2545_F491, hunt::jump_apex(Class::Champion));
    let mut gov = Governor::new();
    let (mut step_allocs, mut gov_allocs, mut hunter_allocs) = (0, 0, 0);
    let n = 2000;
    for _ in 0..n {
        let a0 = ALLOCS.load(Ordering::Relaxed);
        hunter.watch(&w);
        let want = hunter.act(&w);
        let a1 = ALLOCS.load(Ordering::Relaxed);
        let me = w.players[0];
        let sent = gov.step(&me, want);
        let a2 = ALLOCS.load(Ordering::Relaxed);
        w.advance_with([sent, Input::default()], &[]);
        let a3 = ALLOCS.load(Ordering::Relaxed);
        hunter_allocs += a1 - a0;
        gov_allocs += a2 - a1;
        step_allocs += a3 - a2;
    }
    println!(
        "allocations over {n} frames: World::advance_with {step_allocs}, Governor::step {gov_allocs}, Hunter {hunter_allocs}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
