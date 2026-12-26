//! **What the quarry's tail costs a frame** (`sim::breed::quarry`), against
//! the same plain with nothing on it, held under the budget `tests/budget.rs`
//! sets: one advance in a forty-eighth of a frame, a rollback burst of twelve
//! in a quarter of one.
//!
//!     cargo test --release -p sim --test quarry_cost -- --nocapture
//!
//! As `tests/bred_cost.rs`: the two are run turn about, and the median is
//! reported, in the thread's CPU time. Five fighters, a full crew, swinging;
//! their health is kept up so that the fight goes on, and the tail's so that
//! it does not die.

use sim::breed::quarry::{Doing, Tail};
use sim::state::World;
use sim::{Input, TICK_HZ};

#[path = "clock/frame_clock.rs"]
mod frame_clock;

const FRAME_NS: u128 = 1_000_000_000 / TICK_HZ as u128;
const FRAMES: u32 = 900;
const RUNS: usize = 5;

fn script(frame: u32) -> [Input; 5] {
    std::array::from_fn(|i| {
        let bits = match (frame + 17 * i as u32) % 120 {
            0..=29 => Input::W,
            30..=44 => Input::LEFT,
            45..=64 => Input::A,
            65..=74 => Input::LEFT | Input::W,
            75..=99 => Input::D | Input::SHIFT,
            _ => Input::S,
        };
        Input::looking_at(bits, ((frame * 5) % 400) as u16, -300)
    })
}

/// The crew on the plain, with the tail up or with nothing there.
fn scene(with: bool) -> World {
    let mut w = World::quarry_hunt(sim::class::MOVERS, 20, 1);
    // Up and about.
    for _ in 0..200 {
        w.advance([Input::default(); 5]);
    }
    w.bred.on = with;
    w
}

fn step(w: &mut World, f: u32) {
    for p in w.players.iter_mut().take(5) {
        p.health = 1000;
    }
    w.bred.live[0].health = sim::tuning::quarry_health() as i16;
    // With nothing on the plain the hunt is over at once; kept going, so that
    // both are a fight.
    w.phase = sim::state::Phase::Fighting;
    w.advance(script(f));
}

fn median(v: &mut [u128]) -> u128 {
    v.sort();
    v[v.len() / 2]
}

#[test]
fn a_frame_with_the_tail_up_is_inside_the_budget() {
    let (mut off, mut on) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    let (mut slams, mut sweeps) = (0, 0);
    for _ in 0..RUNS {
        for with in [false, true] {
            let mut w = scene(with);
            let t = frame_clock::now();
            for f in 0..FRAMES {
                step(&mut w, f);
                if with {
                    let tail = Tail::of(&w.bred.live[0]);
                    slams += (tail.doing() == Doing::Slam && tail.frame() == 1) as u32;
                    sweeps += (tail.doing() == Doing::Sweep && tail.frame() == 1) as u32;
                }
            }
            let per = t.elapsed_ns() / FRAMES as u128;
            let snap = w.clone();
            let t = frame_clock::now();
            for _ in 0..50 {
                let mut r = snap.clone();
                for f in 0..12 {
                    step(&mut r, f);
                }
            }
            let burst = t.elapsed_ns() / 50;
            let into = if with { &mut on } else { &mut off };
            into.0.push(per);
            into.1.push(burst);
        }
    }
    let (a, b) = (median(&mut off.0), median(&mut on.0));
    let (c, d) = (median(&mut off.1), median(&mut on.1));
    println!("blows begun: {slams} slams, {sweeps} sweeps");
    println!("one advance, nothing there: {a} ns");
    println!(
        "one advance, the tail up:   {b} ns (of {} ns)",
        FRAME_NS / 48
    );
    println!("12-frame burst, nothing:    {c} ns");
    println!(
        "12-frame burst, the tail:   {d} ns (of {} ns)",
        FRAME_NS / 4
    );
    assert!(slams + sweeps > 0, "it never struck: not a fight");
    // A debug build is not what is shipped.
    if !cfg!(debug_assertions) {
        assert!(b < FRAME_NS / 48, "one advance takes {b} ns");
        assert!(d < FRAME_NS / 4, "a rollback burst takes {d} ns");
    }
}
