//! **The Meadow on the ledger** (`sim::meadow`, `regions::Ledger::meadow`):
//! every driver keeps the books, and the books keep the Meadow -- stepped for
//! every confirmed frame, in order, off the tape's worlds, however far the
//! head has run ahead -- so a driver makes a frame with `Ledger::advance`
//! and nothing else.

#[path = "../../sim/tests/meadow_script/mod.rs"]
mod meadow_script;

use meadow_script::*;
use regions::Ledger;
use sim::Input;
use sim::meadow::Meadow;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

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

/// Two seats' inputs as the ledger's tape keeps them, one per seat.
fn seats(sc: &Scenario, f: u32) -> [Input; sim::state::MAX_PLAYERS] {
    let mut all = [Input::default(); sim::state::MAX_PLAYERS];
    all[0] = sc.input(0, f);
    all[1] = sc.input(1, f);
    all
}

/// One frame the way the local driver makes it, the books kept at once.
fn local(ledger: &mut Ledger, w: &mut sim::World, sc: &Scenario) {
    let inputs = seats(sc, w.frame);
    ledger.record(w, inputs);
    ledger.advance(w, inputs);
    sc.warp(w);
    ledger.confirm_through(w.frame, w);
}

/// What a ledger-driven run of a scenario makes: every frame's checksum, and
/// the Meadow at the end. `behind` is how many frames the Meadow's confirmed
/// frame trails the head.
fn run(sc: &Scenario, frames: u32, behind: u32) -> (Vec<u64>, sim::World, Ledger) {
    let (mut w, _) = world();
    let mut ledger = Ledger::new(&w, 0, false);
    ledger.begin(&w);
    let mut sums = Vec::new();
    for _ in 0..frames {
        let inputs = seats(sc, w.frame);
        ledger.record(&w, inputs);
        ledger.advance(&mut w, inputs);
        // The script moves the walker at the end of a frame, so the frame
        // confirmed (off the tape or in hand) is the one it left.
        sc.warp(&mut w);
        ledger.confirm_through(w.frame.saturating_sub(behind), &w);
        sums.push(w.checksum());
    }
    ledger.confirm_through(w.frame, &w);
    (sums, w, ledger)
}

#[test]
fn the_ledger_keeps_the_meadow_as_the_reference_does() {
    let (w0, _) = world();
    let sc = Scenario::new(2, 6_000, &w0);
    let (_, _, mref, st) = reference(&sc, 6_000, |_, _| {});
    assert!(st.promoted > 0 && st.demoted > 0);
    let (_, _, ledger) = run(&sc, 6_000, 0);
    // The Meadow reads the confirmed world: the same here as in a run with no
    // books, which feed the crowd field and so differ in what it hears.
    assert_eq!(ledger.meadow().digest(), mref.digest());
    assert_eq!((ledger.meadow().late, ledger.meadow().violations), (0, 0));
}

/// **The head runs ahead of what is confirmed**, as online it always does:
/// the world makes frames on the Meadow's reports while the Meadow is eight
/// frames behind it, and the same frames come out.
#[test]
fn a_meadow_behind_the_head_makes_the_same_frames() {
    let (w0, _) = world();
    let sc = Scenario::new(4, 6_000, &w0);
    let (sums, wend, ledger) = run(&sc, 6_000, 0);
    for behind in [1u32, 8, 12] {
        let (s, w, l) = run(&sc, 6_000, behind);
        let first = sums.iter().zip(&s).position(|(a, b)| a != b);
        assert_eq!(first, None, "behind {behind}: frames differ");
        assert_eq!(w, wend);
        assert_eq!(
            l.meadow().digest(),
            ledger.meadow().digest(),
            "behind {behind}"
        );
        assert_eq!((l.meadow().late, l.meadow().violations), (0, 0));
    }
}

/// **A lineup that restarts at an earlier frame goes on with the Meadow it
/// had there** (a newcomer seated: `net::drop_in`), and what a newcomer is
/// sent is that same Meadow.
#[test]
fn a_restart_at_an_earlier_frame_has_that_frames_meadow() {
    let (w0, _) = world();
    let sc = Scenario::new(3, 6_000, &w0);
    // The reference's Meadow at every frame, and its worlds.
    let mut at: Vec<(sim::World, u64)> = Vec::new();
    let _ = reference(&sc, 4_000, |w, m| at.push((w.clone(), m.digest())));
    let (mut w, _) = world();
    let mut ledger = Ledger::new(&w, 0, false);
    ledger.begin(&w);
    let mut picked = 0;
    for _ in 0..4_000 {
        local(&mut ledger, &mut w, &sc);
        // A frame with hand-overs on its records, ten frames back.
        let f = w.frame.saturating_sub(10);
        let in_flight = ledger.meadow_at(f).is_some_and(|m| {
            m.animals[..m.n]
                .iter()
                .any(|a| a.aux != 0 && matches!(a.tier, 1 | 3))
        });
        if in_flight && picked < 12 {
            picked += 1;
            let (wf, digest) = &at[f as usize - 1];
            assert_eq!(wf.frame, f);
            assert_eq!(ledger.meadow_at(f).unwrap().digest(), *digest);
            // What a newcomer is sent, and takes.
            let mut cp = Vec::new();
            ledger.meadow_at(f).unwrap().checkpoint(&mut cp);
            let theirs = Meadow::from_checkpoint(&cp).unwrap();
            let mut joiner = Ledger::new(wf, 1, false);
            joiner.begin(wf);
            assert!(joiner.install_meadow(theirs));
            assert_eq!(joiner.meadow().digest(), *digest);
            // And a continuing peer's restart at that frame.
            let mut mine = Ledger::new(wf, 0, false);
            mine.begin(wf);
            assert_ne!(
                mine.meadow().digest(),
                *digest,
                "a fresh Meadow was the same: not a test"
            );
            // The continuing peer: a ledger that has run on past it, begun
            // again at that frame.
            let mut again = ledger_clone_at(&sc, f);
            again.begin(wf);
            assert_eq!(again.meadow().digest(), *digest, "restart at {f}");
        }
    }
    assert!(
        picked >= 6,
        "only {picked} frames with a hand-over in flight"
    );
    // A Meadow of another frame is refused.
    let wf = &at[100].0;
    let mut joiner = Ledger::new(wf, 1, false);
    joiner.begin(wf);
    let mut cp = Vec::new();
    ledger.meadow().checkpoint(&mut cp);
    assert!(!joiner.install_meadow(Meadow::from_checkpoint(&cp).unwrap()));
}

/// A ledger that has played the scenario to `frame`, as a continuing peer's.
fn ledger_clone_at(sc: &Scenario, frame: u32) -> Ledger {
    let (mut w, _) = world();
    let mut ledger = Ledger::new(&w, 0, false);
    ledger.begin(&w);
    while w.frame < frame + 12 {
        local(&mut ledger, &mut w, sc);
    }
    ledger
}

/// **The books keep the Meadow without a heap**: a frame made and confirmed
/// through the ledger -- the tape, the ring of Meadows, the step, the reports
/// -- allocates nothing, with herds coming in and going back inside the loop.
#[test]
fn a_frame_through_the_ledger_allocates_nothing() {
    let (w0, _) = world();
    let sc = Scenario::new(5, 10_000, &w0);
    let (mut w, _) = world();
    let mut ledger = Ledger::new(&w, 0, false);
    ledger.begin(&w);
    // The tape fills its slots the first time round.
    for _ in 0..100 {
        local(&mut ledger, &mut w, &sc);
    }
    let before = ALLOCATIONS.with(|n| n.get());
    for _ in 0..10_000 {
        local(&mut ledger, &mut w, &sc);
    }
    let n = ALLOCATIONS.with(|n| n.get()) - before;
    let m = ledger.meadow();
    println!(
        "allocations over 10,000 ledger frames ({} promotions, {} demotions): {n}",
        m.promoted, m.demoted
    );
    assert!(m.promoted > 0 && m.demoted > 0);
    assert_eq!(n, 0);
}

/// **Every reader sees the herd from the start**: a ledger begun (or just
/// made) at frame 0 already holds its Meadow, and `Meadow::records` lists
/// every animal, on the ground, the same ones the rule calls records.
#[test]
fn a_new_ledger_has_its_meadow_open_and_records_lists_the_herd() {
    let (w, _) = world();
    let ledger = Ledger::new(&w, 0, false);
    let m = ledger.meadow();
    assert!(m.live && m.through == w.frame);
    let seen: Vec<_> = m.records(&w).collect();
    assert_eq!(seen.len(), m.n);
    for s in &seen {
        assert_eq!(s.hp, 100);
        assert_eq!(s.pos.y, w.terrain().ground_under(s.pos));
    }
}
