//! **The first hunt's animal rocks in its opening, and at no other time**: a
//! blow that lands in its recovery leans the whole body away and back, more for
//! a heavier blow, and is over within its length.

use sim::breed::homes::FIRST_HUNT;
use sim::breed::world::{self, Live};
use sim::{Class, Input, World};
use view::hits::{ROCK, opening_rock, rock_angle};

/// The animal as the simulation has it, in a move of its kit at `frame`.
fn in_move(index: u8, frame: i16) -> Live {
    let mut w = World::first_hunt([Class::Champion]);
    let mut l = None;
    for _ in 0..600 {
        w.advance([Input::default()]);
        if let Some(s) = w.bred.slot_of(FIRST_HUNT) {
            l = Some(w.bred.live[s]);
            break;
        }
    }
    let mut l = l.expect("the animal wakes");
    l.act = 3;
    l.index = index;
    l.act_a = frame;
    l
}

/// The first move of its kit with a recovery to stand in.
fn move_of() -> (u8, i32, i32, i32) {
    let kit = world::moves_of(FIRST_HUNT).0;
    let (i, m) = kit
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|m| m.recovery > 20).map(|m| (i, m)))
        .expect("a move");
    (i as u8, m.startup, m.active, m.recovery)
}

#[test]
fn nothing_outside_the_opening() {
    let (i, su, ac, _) = move_of();
    // Winding up and striking: not open, no rock, however hard and fresh.
    for frame in [0, (su / 2) as i16, (su + ac / 2) as i16] {
        let l = in_move(i, frame);
        assert!(!world::open(&l));
        assert_eq!(opening_rock(&l, 0.0, 1.0), 0.0, "frame {frame}");
    }
    // Standing, not in a move at all.
    let mut l = in_move(i, (su + ac + 3) as i16);
    l.act = 0;
    assert_eq!(opening_rock(&l, 0.0, 1.0), 0.0);
}

#[test]
fn a_blow_in_the_opening_rocks_by_its_weight_and_is_over_in_time() {
    let (i, su, ac, rec) = move_of();
    let l = in_move(i, (su + ac + 2) as i16);
    assert!(world::open(&l) && rec > 20);
    let light = opening_rock(&l, 0.0, 0.1);
    let heavy = opening_rock(&l, 0.0, 1.0);
    assert!(light > 0.0 && heavy > light, "{light} {heavy}");
    assert!(heavy < 0.5, "capped to a few degrees: {heavy}");
    // Out, then back, to nothing by its length.
    let mut was = rock_angle(1.0, 2.0);
    for ago in 3..ROCK as usize {
        let now = rock_angle(1.0, ago as f32);
        assert!(now <= was, "back, never out again");
        was = now;
    }
    assert_eq!(rock_angle(1.0, ROCK), 0.0);
    assert_eq!(opening_rock(&l, ROCK, 1.0), 0.0);
    assert_eq!(opening_rock(&l, 40.0, 1.0), 0.0);
}

#[test]
fn a_blow_from_before_the_opening_does_not_rock_it() {
    let (i, su, ac, _) = move_of();
    // One frame into the recovery; a blow four frames ago landed in the strike.
    let l = in_move(i, (su + ac + 1) as i16);
    assert_eq!(opening_rock(&l, 4.0, 1.0), 0.0);
    assert!(opening_rock(&l, 0.0, 1.0) > 0.0);
}

#[test]
fn no_other_animal_is_rocked() {
    let (i, su, ac, _) = move_of();
    let mut l = in_move(i, (su + ac + 2) as i16);
    l.kind = (FIRST_HUNT + 1) as u8;
    assert_eq!(opening_rock(&l, 0.0, 1.0), 0.0);
}

#[test]
fn the_opening_rocks_harder_and_longer_than_the_ordinary_recoil() {
    use view::hits::{OPEN_ROCK, OPEN_TURN, opening_turn};
    // 2027-01-02: the ordinary recoil could not be seen at play size; the
    // first hunt's opening turns twice as far (capped at 15 degrees), for
    // 22 frames not 14.
    let heavy = opening_turn(1.0, 0.0);
    assert!(heavy > 0.0 && heavy <= OPEN_TURN, "{heavy}");
    assert!(
        opening_turn(0.1, 2.0) > rock_angle(0.1, 2.0),
        "a light blow shows more"
    );
    assert!(opening_turn(1.0, ROCK + 2.0) > 0.0 && rock_angle(1.0, ROCK + 2.0) == 0.0);
    assert_eq!(opening_turn(1.0, OPEN_ROCK), 0.0);
}
