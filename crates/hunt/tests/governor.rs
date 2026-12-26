//! **The governor holds whatever it is given** (`hunt::hand::Governor`), and
//! costs nothing a frame: no allocation, and a few hundred nanoseconds.
//!
//! The first group feeds it inputs no hand could send -- every button
//! flickering at random, the look set to a new place every frame -- and the
//! audit (`hunt::hand::audit_inputs`) finds nothing in what comes out. The
//! hunts themselves, governed, are in `tests/hand.rs`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use hunt::hand::{self, Governor, Rule};
use sim::species::SpeciesId;
use sim::{Class, Input, World};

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

/// A small deterministic generator: the tests must repeat.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 >> 8
    }
}

/// What a machine might want: any buttons, any look, this frame.
fn wild(rng: &mut Rng, mode: u32) -> Input {
    let bits = match mode {
        // Every button its own coin, every frame.
        0 => (rng.next() & 0xFFFF) as u16,
        // A few at a time, mashed.
        1 => (1u16 << (rng.next() % 16)) | (1u16 << (rng.next() % 16)),
        // Walking keys flickering about one direction.
        _ => {
            let keys = [Input::W, Input::A, Input::S, Input::D];
            let mut b = Input::W;
            if rng.next() % 2 == 0 {
                b |= keys[1 + (rng.next() % 3) as usize];
            }
            b
        }
    };
    let aim = (rng.next() & 0xFFFF) as u16;
    let pitch = (rng.next() % 20_000) as i16 - 10_000;
    Input::looking_at(bits, aim, pitch)
}

fn me() -> sim::state::Player {
    World::hunt_of([Class::Champion; 2], SpeciesId::RIDGEBACK).players[0]
}

#[test]
fn nothing_a_machine_wants_gets_through() {
    let me = me();
    for mode in 0..3 {
        let mut gov = Governor::new();
        let mut rng = Rng(0x1234_5678 ^ mode);
        let sent: Vec<Input> = (0..6_000)
            .map(|_| gov.step(&me, wild(&mut rng, mode)))
            .collect();
        let found = hand::audit_inputs(&sent, 0);
        assert!(
            found.is_empty(),
            "mode {mode}: {} findings, first {:?}",
            found.len(),
            found.iter().take(5).map(|v| v.line()).collect::<Vec<_>>()
        );
        // And it let a good deal through: a governor that sends nothing is
        // trivially a hand.
        let pressed = sent.iter().filter(|i| i.bits != 0).count();
        assert!(pressed > 600, "mode {mode}: only {pressed} frames pressed");
    }
}

#[test]
fn a_one_frame_tap_becomes_a_press_and_is_not_lost() {
    let me = me();
    let mut gov = Governor::new();
    let mut sent = Vec::new();
    for f in 0..40 {
        let want = if f == 10 { Input::MIDDLE } else { 0 };
        sent.push(gov.step(&me, Input::new(want)));
    }
    let down = sent.iter().filter(|i| i.bits & Input::MIDDLE != 0).count();
    assert_eq!(down, hand::MIN_HOLD as usize);
    assert_eq!(gov.dropped, 0);
}

#[test]
fn a_press_past_a_cap_is_delayed_until_it_may_go() {
    // Twenty one-frame taps of one button on every third frame: far past the
    // burst and the second. A tap that comes while one is already waiting is
    // the same wish and joins it; the rest are sent late. None breaks a rule,
    // and the button is not starved: it is sent about as often as the caps
    // allow (four in a third of a second, seven in a second).
    let me = me();
    let mut gov = Governor::new();
    let mut sent = Vec::new();
    for f in 0..240 {
        let want = if f % 3 == 0 && f < 60 { Input::LEFT } else { 0 };
        sent.push(gov.step(&me, Input::new(want)));
    }
    assert!(hand::audit_inputs(&sent, 0).is_empty());
    assert!(gov.delayed > 0, "the caps never held a press");
    let presses = sent
        .windows(2)
        .filter(|p| p[1].bits & Input::LEFT != 0 && p[0].bits & Input::LEFT == 0)
        .count() as u32
        + (sent[0].bits & Input::LEFT != 0) as u32;
    assert!(
        (5..=9).contains(&presses),
        "{presses} sent, {} dropped",
        gov.dropped
    );
}

#[test]
fn the_look_turns_and_arrives() {
    let me = me();
    let mut gov = Governor::new();
    let mut sent = Vec::new();
    // Face a long way off, hold, and come back across the seam.
    for f in 0..90 {
        let to = if f < 45 { 40_000u16 } else { 3_000 };
        sent.push(gov.step(&me, Input::looking_at(0, to, 0)));
    }
    assert!(hand::audit_inputs(&sent, 0).is_empty());
    assert_eq!(sent[44].aim, 40_000, "arrived within 45 frames");
    assert_eq!(sent[89].aim, 3_000);
    assert!(gov.behind > 0);
}

#[test]
fn it_is_deterministic() {
    let me = me();
    let run = || {
        let mut gov = Governor::new();
        let mut rng = Rng(99);
        (0..2_000)
            .map(|_| gov.step(&me, wild(&mut rng, 0)))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_frame_allocates_nothing_and_costs_next_to_nothing() {
    let me = me();
    let mut gov = Governor::new();
    let mut rng = Rng(5);
    let wants: Vec<Input> = (0..20_000).map(|i| wild(&mut rng, i % 3)).collect();
    let before = ALLOCATIONS.with(|n| n.get());
    let start = std::time::Instant::now();
    let mut sink = 0u32;
    for want in &wants {
        sink = sink.wrapping_add(gov.step(&me, *want).bits as u32);
    }
    let took = start.elapsed();
    let after = ALLOCATIONS.with(|n| n.get());
    eprintln!(
        "governor: {:.0} ns a frame over {} frames ({sink})",
        took.as_nanos() as f64 / wants.len() as f64,
        wants.len()
    );
    assert_eq!(after - before, 0, "the governor touched the heap");
    // A budget that only catches a change of kind (see `sim/tests/budget.rs`):
    // 20 microseconds a frame is a hundredth of a sixteenth of a frame's
    // eighth.
    assert!(took.as_micros() < 20 * wants.len() as u128, "{took:?}");
    let _ = Rule::ALL;
}
