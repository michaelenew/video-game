//! What the water costs a frame, measured: `cargo test --release -p sim --test
//! water_cost -- --ignored --nocapture`. The Underfall's Lip step (the spawn,
//! a fighter standing and walking, the herd far off) and a swimmer in the
//! lake, in nanoseconds a frame on the thread's CPU time, best of a few. Run
//! alternately against a build without the water to see what it adds.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};

fn cpu_ns() -> u128 {
    #[repr(C)]
    struct Timespec {
        s: i64,
        ns: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(id: i32, tp: *mut Timespec) -> i32;
    }
    let mut t = Timespec { s: 0, ns: 0 };
    // CLOCK_THREAD_CPUTIME_ID
    unsafe { clock_gettime(3, &mut t) };
    t.s as u128 * 1_000_000_000 + t.ns as u128
}

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn per_frame(mut w: World, frames: u32) -> u128 {
    let mut best = u128::MAX;
    for _ in 0..5 {
        let mut run = w.clone();
        let from = cpu_ns();
        for f in 0..frames {
            let keys = if f % 120 < 90 { Input::W } else { 0 };
            run.advance([Input::looking_at(keys, 4000, 0), Input::new(0)]);
        }
        std::hint::black_box(run.checksum());
        best = best.min((cpu_ns() - from) / frames as u128);
        w = w.clone();
    }
    best
}

#[test]
#[ignore]
fn the_lip_step_and_a_swimmer() {
    let lip = per_frame(world(Class::Champion), 600);
    let mut w = world(Class::Champion);
    let y = w
        .terrain()
        .ground_under(V3::new(Fx::ZERO, Fx::from_int(60), Fx::from_int(420)));
    w.players[0].pos = V3::new(Fx::ZERO, y, Fx::from_int(420));
    let swim = per_frame(w, 600);
    println!("COST lip step {lip} ns/frame, a swimmer in the lake {swim} ns/frame");
}
