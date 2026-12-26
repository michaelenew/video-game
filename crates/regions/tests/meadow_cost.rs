//! **What the Meadow costs a frame**, on the Lip, with the Underfall's three
//! herds (`sim::meadow`, decision 0007), against the herd simulated in full
//! as it was before (`underfall::stock_whole`) and against no herd at all.
//! Every variant is driven through the same ledger (`Ledger::record`,
//! `advance`, `confirm_through`), thread CPU time, minimum and median of
//! seven repetitions. Numbers print; what is asserted is only that the
//! Meadow is the cheaper of the two (the budgets are `sim/tests/budget.rs`).
//!
//!   cargo test --release -p regions --test meadow_cost -- --nocapture

#[path = "../../sim/tests/meadow_script/mod.rs"]
mod meadow_script;

use meadow_script::*;
use regions::Ledger;
use sim::state::MAX_PLAYERS;
use sim::{Input, World};

mod clock {
    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock_id: i32, tp: *mut Timespec) -> i32;
    }
    /// Thread CPU time, in nanoseconds, as `sim/tests/budget.rs` counts it.
    pub fn now() -> u128 {
        let mut t = Timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: a valid, writable timespec; CLOCK_THREAD_CPUTIME_ID is 3 on Linux.
        let r = unsafe { clock_gettime(3, &mut t) };
        assert_eq!(r, 0);
        t.tv_sec as u128 * 1_000_000_000 + t.tv_nsec as u128
    }
}

#[derive(Clone, Copy)]
enum Variant {
    NoHerd,
    Today,
    Meadow,
}

const NAMES: [&str; 3] = ["no herd", "today (10 simulated)", "Meadow (3 herds)"];

fn build(v: Variant) -> World {
    match v {
        Variant::NoHerd => world_no_herd(),
        Variant::Today => world_today(),
        Variant::Meadow => world().0,
    }
}

fn seats(sc: Option<&Scenario>, f: u32) -> [Input; MAX_PLAYERS] {
    let mut all = [Input::default(); MAX_PLAYERS];
    if let Some(sc) = sc {
        all[0] = sc.input(0, f);
        all[1] = sc.input(1, f);
    }
    all
}

/// One frame as every driver makes it. Returns (the advance, the books and
/// the Meadow's step) in nanoseconds.
fn frame(w: &mut World, ledger: &mut Ledger, sc: Option<&Scenario>) -> (u128, u128) {
    let inputs = seats(sc, w.frame);
    let t0 = clock::now();
    ledger.record(w, inputs);
    ledger.advance(w, inputs);
    let t1 = clock::now();
    if let Some(sc) = sc {
        sc.warp(w);
    }
    ledger.confirm_through(w.frame, w);
    let t2 = clock::now();
    (t1 - t0, t2 - t1)
}

fn per_frame(v: Variant, frames: u32, sc: Option<&Scenario>) -> (Vec<f64>, Vec<f64>) {
    let (mut adv, mut books) = (Vec::new(), Vec::new());
    for _ in 0..7 {
        let mut w = build(v);
        let mut ledger = Ledger::new(&w, 0, false);
        ledger.begin(&w);
        for _ in 0..60 {
            frame(&mut w, &mut ledger, None);
        }
        let (mut a, mut b) = (0u128, 0u128);
        for _ in 0..frames {
            let (x, y) = frame(&mut w, &mut ledger, sc);
            a += x;
            b += y;
        }
        adv.push(a as f64 / frames as f64);
        books.push(b as f64 / frames as f64);
    }
    (adv, books)
}

fn min_med(v: &[f64]) -> (f64, f64) {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[0], v[v.len() / 2])
}

#[test]
fn what_it_costs_per_advance_on_the_lip() {
    // The advance and the books are timed apart; the books are the same
    // work in every variant but for the Meadow's step, so the Meadow's cost
    // is the sum of the two against the same sum with no herd.
    let mut totals = Vec::new();
    for (k, v) in [Variant::NoHerd, Variant::Today, Variant::Meadow]
        .into_iter()
        .enumerate()
    {
        let (a, b) = per_frame(v, 1200, None);
        let t: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
        let (lo, med) = min_med(&t);
        let (alo, amed) = min_med(&a);
        println!(
            "on the Lip, idle  {:22} advance {:6.2} / {:6.2} us   advance + books {:6.2} / {:6.2} us  (min / median of 7)",
            NAMES[k],
            alo / 1e3,
            amed / 1e3,
            lo / 1e3,
            med / 1e3
        );
        totals.push((lo, med));
    }
    let over = |k: usize| {
        (
            (totals[k].0 - totals[0].0) / 1e3,
            (totals[k].1 - totals[0].1) / 1e3,
        )
    };
    println!(
        "herd on the Lip, over no herd: today {:+.2} / {:+.2} us, Meadow {:+.2} / {:+.2} us (min / median)",
        over(1).0,
        over(1).1,
        over(2).0,
        over(2).1
    );
    assert!(
        totals[2].1 < totals[1].1,
        "the Meadow costs more than the herd it replaces"
    );

    // The walker's script: herds come in and go back, inside the loop.
    let sc = {
        let (w, _) = world();
        Scenario::new(2, 6_000, &w)
    };
    let mut walk = Vec::new();
    for (k, v) in [Variant::NoHerd, Variant::Today, Variant::Meadow]
        .into_iter()
        .enumerate()
    {
        let (a, b) = per_frame(v, 6000, Some(&sc));
        let t: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
        let (lo, med) = min_med(&t);
        println!(
            "the walk (6000 frames, herds in and out) {:22} advance + books {:6.2} / {:6.2} us",
            NAMES[k],
            lo / 1e3,
            med / 1e3
        );
        walk.push((lo, med));
    }
    println!(
        "the walk, over no herd: today {:+.2} / {:+.2} us, Meadow {:+.2} / {:+.2} us",
        (walk[1].0 - walk[0].0) / 1e3,
        (walk[1].1 - walk[0].1) / 1e3,
        (walk[2].0 - walk[0].0) / 1e3,
        (walk[2].1 - walk[0].1) / 1e3
    );
}

/// **A rollback burst**: twelve frames re-run, each saved (checksum and a
/// flat copy), then the books and the Meadow caught up over the twelve.
/// Variants interleaved round by round so a slow stretch hits all alike.
#[test]
fn what_a_rollback_burst_costs() {
    let sc = {
        let (w, _) = world();
        Scenario::new(2, 6_000, &w)
    };
    for (name, start) in [
        ("quiet, on the Lip", 100u32),
        ("walker walking in (herd being promoted)", 330),
        ("walker beside the herd (promoted)", 600),
    ] {
        struct Var {
            snap: World,
            ledger: Ledger,
            burst: Vec<f64>,
        }
        let mut vs: Vec<Var> = [Variant::NoHerd, Variant::Today, Variant::Meadow]
            .into_iter()
            .map(|v| {
                let mut w = build(v);
                let mut ledger = Ledger::new(&w, 0, false);
                ledger.begin(&w);
                while w.frame < start {
                    frame(&mut w, &mut ledger, Some(&sc));
                }
                Var {
                    snap: w,
                    ledger,
                    burst: Vec::new(),
                }
            })
            .collect();
        for _ in 0..200 {
            for v in vs.iter_mut() {
                let mut w = v.snap.clone();
                let mut ring: Vec<World> = Vec::with_capacity(12);
                let t0 = clock::now();
                for _ in 0..12 {
                    let inputs = seats(Some(&sc), w.frame);
                    v.ledger.record(&w, inputs);
                    v.ledger.advance(&mut w, inputs);
                    std::hint::black_box(w.checksum());
                    ring.push(w.clone());
                }
                v.ledger.confirm_through(w.frame, &w);
                let t1 = clock::now();
                v.burst.push((t1 - t0) as f64);
                std::hint::black_box(&ring);
                // The books went on from the burst; put them back for the
                // next round, so each is measured from the same place.
                v.ledger.begin(&v.snap);
            }
        }
        println!("== burst, {name} (frame {start}), 200 rounds; us min / median / p99 / max");
        let base = {
            let mut b = vs[0].burst.clone();
            b.sort_by(|a, b| a.partial_cmp(b).unwrap());
            b
        };
        for (k, v) in vs.iter().enumerate() {
            let mut b = v.burst.clone();
            b.sort_by(|a, b| a.partial_cmp(b).unwrap());
            println!(
                "{:22} 12 frames {:7.1} / {:7.1} / {:7.1} / {:7.1}   over no herd: min {:+7.1} median {:+7.1} max {:+7.1}",
                NAMES[k],
                b[0] / 1e3,
                b[b.len() / 2] / 1e3,
                b[b.len() * 99 / 100] / 1e3,
                b[b.len() - 1] / 1e3,
                (b[0] - base[0]) / 1e3,
                (b[b.len() / 2] - base[base.len() / 2]) / 1e3,
                (b[b.len() - 1] - base[base.len() - 1]) / 1e3,
            );
        }
    }
}
