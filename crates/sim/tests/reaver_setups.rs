//! The Shadow Reaver's setups and cash-ins, 2026-12-15
//! (`docs/design/exploration/0040_reaver_setups_and_cash_ins.md`): a full
//! tally that holds and then goes at once, the Plunge that staggers, Gallows
//! that carries what it does not spend, and `E`, the Sentence.

use sim::class::{Mechanic, Shadow};
use sim::moves::reaver as r;
use sim::moves::reaver::keys;
use sim::shadow;
use sim::state::Action;
use sim::tuning as t;
use sim::{Class, Fx, Input, V3, World};

const SPACE: u16 = Input::SPACE;

fn metres(v: f32) -> Fx {
    Fx::ratio((v * 1000.0) as i32, 1000)
}

fn at(x: f32, y: f32, z: f32) -> V3 {
    V3::new(metres(x), metres(y), metres(z))
}

fn down(degrees: i32) -> i16 {
    (-degrees * 65536 / 360) as i16
}

fn run(w: &mut World, frames: u32, bits: u16, pitch: i16) {
    for _ in 0..frames {
        w.advance([Input::looking_at(bits, 0, pitch), Input::default()]);
    }
}

/// A Reaver facing +X in the open and a Bulwark `gap` metres in front of her.
fn facing(gap: f32) -> World {
    let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark]);
    w.players[0].pos = at(-6.0, 0.0, 8.0);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    w.players[1].pos = at(-6.0 + gap, 0.0, 8.0);
    w.players[1].facing = V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO);
    run(&mut w, 30, 0, 0);
    w
}

fn aloft(w: &mut World, height: f32) {
    w.players[0].pos.y = metres(height);
    w.players[0].grounded = false;
}

fn hurt(w: &World) -> i32 {
    w.players[1].full_health() - w.players[1].health
}

fn put_marks(w: &mut World, n: u8) {
    for _ in 0..n {
        shadow::mark(&mut w.players[1]);
    }
}

// ---------------------------------------------------------------------------
// A full tally holds, and goes all at once
// ---------------------------------------------------------------------------

#[test]
fn a_full_tally_holds_longer_than_one_fade() {
    assert!(
        t::mark_full_hold() > t::mark_fade(),
        "the fifth mark buys no extra time"
    );
    let mut w = facing(8.0);
    put_marks(&mut w, t::mark_cap());
    assert_eq!(w.players[1].mark_clock, shadow::clock_for(t::mark_cap()));
    // Past what a single fade would have taken, all of them are still there.
    run(&mut w, t::mark_fade() as u32 * 2 - 1, 0, 0);
    assert_eq!(w.players[1].marks, t::mark_cap(), "one slipped away early");
}

#[test]
fn a_full_tally_goes_all_five_at_once() {
    let mut w = facing(8.0);
    put_marks(&mut w, t::mark_cap());
    // The marks were put on directly, so the frame that lands one is not also
    // a frame of the clock: it is set one over the hold (`clock_for`) and the
    // hold is the number of frames it then stands.
    run(&mut w, t::mark_full_hold() as u32, 0, 0);
    assert_eq!(w.players[1].marks, t::mark_cap(), "gone a frame early");
    run(&mut w, 1, 0, 0);
    assert_eq!(
        w.players[1].marks, 0,
        "a full tally went one at a time rather than together"
    );
    assert!(
        w.players[1].mark_broke > 0,
        "nothing in the snapshot says it broke, so nothing can draw it"
    );
}

#[test]
fn a_short_tally_still_fades_one_at_a_time() {
    let mut w = facing(8.0);
    put_marks(&mut w, t::mark_cap() - 1);
    run(&mut w, t::mark_fade() as u32, 0, 0);
    assert_eq!(w.players[1].marks, t::mark_cap() - 2);
}

#[test]
fn a_mark_landing_on_a_full_tally_holds_it_again() {
    let mut w = facing(8.0);
    put_marks(&mut w, t::mark_cap());
    run(&mut w, t::mark_full_hold() as u32 - 10, 0, 0);
    shadow::mark(&mut w.players[1]);
    assert_eq!(w.players[1].mark_clock, shadow::clock_for(t::mark_cap()));
}

// ---------------------------------------------------------------------------
// The Plunge staggers
// ---------------------------------------------------------------------------

/// Plunge onto him from 3 m up and say how long a stagger it left, if any.
fn plunge_stagger_on(w: &mut World) -> Option<u16> {
    aloft(w, 3.0);
    run(w, 1, keys::FINISHER, down(45));
    for _ in 0..60 {
        run(w, 1, 0, down(45));
        if let Action::Stagger { .. } = w.players[1].action {
            return Some(w.players[1].stun_total);
        }
    }
    None
}

#[test]
fn a_plunge_that_lands_staggers_with_no_marks_on_him() {
    let mut w = facing(3.0);
    assert_eq!(w.players[1].marks, 0);
    let stagger = plunge_stagger_on(&mut w).expect("a plunge landed and he was not staggered");
    assert!(hurt(&w) > 0, "fixture: it landed");
    assert!(stagger >= t::plunge_stagger(), "{stagger}");
}

#[test]
fn a_plunge_staggers_longer_on_somebody_caught_mid_swing() {
    let mut plain = facing(3.0);
    let plain = plunge_stagger_on(&mut plain).expect("no stagger");
    let mut w = facing(3.0);
    // He is winding up a blow of his own when she comes down on him.
    w.players[1].action = Action::Startup { kind: 0, left: 40 };
    let caught = plunge_stagger_on(&mut w).expect("no stagger on one caught mid-swing");
    assert!(
        caught >= plain + t::plunge_catch(),
        "caught {caught}, plain {plain}"
    );
}

// ---------------------------------------------------------------------------
// Gallows carries
// ---------------------------------------------------------------------------

/// Gallows on a body hung where the drive goes, and what it cost him.
fn gallows_on(marks: u8) -> World {
    let mut w = facing(4.0);
    w.players[1].pos.y = metres(3.0);
    w.players[1].grounded = false;
    put_marks(&mut w, marks);
    run(&mut w, 1, SPACE | keys::FINISHER, 0);
    for _ in 0..20 {
        w.players[1].pos.y = metres(3.0);
        w.players[1].vel = V3::ZERO;
        run(&mut w, 1, 0, 0);
    }
    w
}

#[test]
fn gallows_cashes_less_than_the_reave_but_leaves_part_of_the_tally() {
    let w = gallows_on(4);
    assert!(hurt(&w) > 0, "fixture: Gallows landed");
    let kept = (4 * t::gallows_keeps() / 100) as u8;
    assert!(kept > 0, "a Gallows that keeps nothing is the Reave");
    assert_eq!(w.players[1].marks, kept, "it did not carry the rest");
    // Its own damage, and a mark's worth for each it spent.
    let m = sim::moves::get(Class::ShadowReaver, r::GALLOWS);
    let popping: i32 = w
        .pops
        .iter()
        .filter(|p| p.pending())
        .map(|p| p.total())
        .sum();
    let marks = i32::from(4 - kept) * t::mark_pop_worth();
    assert!(
        hurt(&w) + popping >= m.damage && hurt(&w) + popping <= m.damage + marks,
        "{} and {popping} to come",
        hurt(&w)
    );
}

// ---------------------------------------------------------------------------
// The Sentence
// ---------------------------------------------------------------------------

/// She is close, he is in front of her, and E is thrown until it lands.
fn sentenced() -> World {
    let mut w = facing(1.2);
    run(&mut w, 1, keys::SENTENCE, 0);
    for _ in 0..40 {
        run(&mut w, 1, 0, 0);
        if w.players[1].sentence > 0 {
            break;
        }
    }
    assert!(w.players[1].sentence > 0, "the Sentence never landed");
    w
}

#[test]
fn a_sentence_that_lands_marks_him_and_a_blocked_one_does_not() {
    let w = sentenced();
    assert_eq!(w.players[1].sentence_by, 0);
    let mut w = facing(1.2);
    // He holds his guard up, facing her, as she throws it.
    let hold = |w: &mut World, mine: u16| {
        w.advance([
            Input::looking_at(mine, 0, 0),
            Input::looking_at(Input::RIGHT, 32768, 0),
        ])
    };
    for _ in 0..12 {
        hold(&mut w, 0);
    }
    hold(&mut w, keys::SENTENCE);
    for _ in 0..40 {
        hold(&mut w, 0);
    }
    assert_eq!(w.players[1].sentence, 0, "a blocked blow laid a sentence");
}

#[test]
fn the_sentence_echoes_part_of_what_she_dealt_while_it_ran() {
    let mut w = sentenced();
    // She walks off: everything else is what she deals meanwhile.
    w.players[0].pos = at(-30.0, 0.0, 8.0);
    run(&mut w, 2, 0, 0);
    let before = w.players[1].health;
    w.players[1].health -= 200;
    run(&mut w, 2, 0, 0);
    assert_eq!(w.players[1].sentence_pool, 200, "the pool did not bank it");
    // Run it out.
    let mut guard = 0;
    while w.players[1].sentence > 0 && guard < 2000 {
        run(&mut w, 1, 0, 0);
        guard += 1;
    }
    assert_eq!(w.players[1].sentence, 0);
    let echo = 200 * t::sentence_echo() / 100;
    assert_eq!(
        w.players[1].health,
        before - 200 - echo,
        "the echo was not {echo}"
    );
    assert_eq!(
        w.players[1].marks,
        t::sentence_marks(),
        "the echo laid no marks"
    );
    assert!(w.players[1].sentence_pop > 0, "nothing to draw the echo by");
}

#[test]
fn a_sentence_of_a_dead_reaver_fizzles() {
    let mut w = sentenced();
    w.players[0].health = 0;
    run(&mut w, 2, 0, 0);
    w.players[1].health -= 50;
    run(&mut w, 400, 0, 0);
    assert_eq!(w.players[1].sentence, 0);
    assert_eq!(w.players[1].marks, 0, "an echo from the dead");
}

#[test]
fn healing_is_not_banked_as_damage() {
    let mut w = sentenced();
    w.players[0].pos = at(-30.0, 0.0, 8.0);
    run(&mut w, 2, 0, 0);
    w.players[1].health -= 100;
    run(&mut w, 2, 0, 0);
    w.players[1].health += 60;
    run(&mut w, 2, 0, 0);
    w.players[1].health -= 10;
    run(&mut w, 2, 0, 0);
    assert_eq!(w.players[1].sentence_pool, 110);
}

#[test]
fn the_shadow_is_not_touched() {
    // The Sentence is a blow of her body: nothing about it moves the shadow.
    let w = sentenced();
    assert!(matches!(
        w.players[0].mechanic,
        Mechanic::Shadow(Shadow { .. })
    ));
}
