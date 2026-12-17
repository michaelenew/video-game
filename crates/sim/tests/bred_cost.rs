//! **What the dozen costs a frame** (a measurement, not a gate: the gates are
//! `tests/budget.rs` and `tests/bred_world.rs`).
//!
//!     cargo test --release -p sim --test bred_cost -- --ignored --nocapture
//!
//! The Underfall with a fighter in the middle of the basin, four creatures
//! awake round it and fighting, against the same place with the dozen off
//! (`bred.on` false) and the same fighter, same script. **Interleaved**: each
//! run of one is followed by a run of the other, and the median of the runs is
//! reported, in the thread's CPU time, so another process taking the core is
//! not counted. The rollback burst is twelve frames re-simulated from a
//! snapshot, as `net` does them.

use sim::state::World;
use sim::{Class, Input, V3};

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
unsafe extern "C" {
    fn clock_gettime(clock_id: i32, tp: *mut Timespec) -> i32;
}
fn cpu_ns() -> u128 {
    let mut t = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `t` is a valid timespec; 3 is CLOCK_THREAD_CPUTIME_ID on Linux.
    unsafe { clock_gettime(3, &mut t) };
    t.tv_sec as u128 * 1_000_000_000 + t.tv_nsec as u128
}

fn median(v: &mut [u128]) -> u128 {
    v.sort();
    v[v.len() / 2]
}

const FRAMES: u32 = 600;
const RUNS: usize = 11;

fn script(frame: u32) -> [Input; 2] {
    let bits = match frame % 120 {
        0..=29 => Input::W,
        30..=44 => Input::LEFT,
        45..=64 => Input::A,
        65..=74 => Input::LEFT | Input::W,
        75..=99 => Input::D | Input::SHIFT,
        _ => Input::S,
    };
    [
        Input::looking_at(bits, ((frame * 5) % 400) as u16, -300),
        Input::default(),
    ]
}

/// The fighter in the middle of the basin, the dozen on or off.
fn scene(on: bool) -> World {
    let mut w = World::bred_hunt([Class::Champion; 2], 20, 6);
    w.bred.slain = 0;
    w.bred.on = on;
    let t = w.terrain();
    let (x, z) = (sim::Fx::from_int(0), sim::Fx::from_int(100));
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, sim::Fx::from_int(500), z)), z);
    // A first second for them to wake.
    for f in 0..60 {
        w.advance(script(f));
    }
    w
}

#[test]
#[ignore = "a measurement: see the file's header for how to run it"]
fn what_four_awake_cost_a_frame_and_a_rollback_burst() {
    let (mut off_adv, mut on_adv) = (Vec::new(), Vec::new());
    let (mut off_burst, mut on_burst) = (Vec::new(), Vec::new());
    let mut awake = 0;
    for _ in 0..RUNS {
        for on in [false, true] {
            let mut w = scene(on);
            let t = cpu_ns();
            for f in 60..60 + FRAMES {
                w.advance(script(f));
            }
            let per = (cpu_ns() - t) / FRAMES as u128;
            if on {
                awake = awake.max(w.bred.live.iter().filter(|l| l.alive()).count());
                on_adv.push(per);
            } else {
                off_adv.push(per);
            }
            // A burst: twelve frames from a snapshot, a hundred times over.
            let snap = w.clone();
            let t = cpu_ns();
            for _ in 0..100 {
                let mut r = snap.clone();
                for f in 0..12 {
                    r.advance(script(w.frame + f));
                }
            }
            let burst = (cpu_ns() - t) / 100;
            if on {
                on_burst.push(burst);
            } else {
                off_burst.push(burst);
            }
        }
    }
    let (a, b) = (median(&mut off_adv), median(&mut on_adv));
    let (c, d) = (median(&mut off_burst), median(&mut on_burst));
    println!("creatures alive at the end of a run: up to {awake}");
    println!("one advance, the dozen off: {a} ns");
    println!(
        "one advance, four awake:    {b} ns  (+{} ns, {:.1} us)",
        b as i128 - a as i128,
        (b as i128 - a as i128) as f64 / 1000.0
    );
    println!("12-frame rollback burst, off: {c} ns");
    println!(
        "12-frame rollback burst, on:  {d} ns  (+{} ns, {:.1} us)",
        d as i128 - c as i128,
        (d as i128 - c as i128) as f64 / 1000.0
    );
}
