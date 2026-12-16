//! Systems cut C: the Novice's kit is pure functions and a few numbers, and
//! the one thing that reaches the world is a word on the wire.

use sim::input::{Destination, Travel};
use sim::salvage::{Armour, Broke, Carry, Piece, Refused, Weapon};
use sim::state::World;
use sim::{Class, Input};

fn mended_world(hurt_to: i32) -> World {
    let mut w = World::new();
    w.players[0].health = hurt_to;
    w
}

#[test]
fn a_novice_has_one_click_and_nothing_else() {
    let mut c = Carry::default();
    let bits = c.press(0xFFFF);
    for gone in [Input::RIGHT, Input::MIDDLE, Input::SPECIAL, Input::MECHANIC] {
        assert_eq!(bits & gone, 0);
    }
    assert_ne!(bits & Input::LEFT, 0);
    assert_ne!(bits & Input::SPACE, 0);
}

#[test]
fn bare_hands_are_slow_and_a_weapon_is_not() {
    // Holding the click sends one swing, then none until the rest is out.
    let mut c = Carry::default();
    let rest = sim::tuning::salvage_hand_rest();
    let sent = (0..rest * 3)
        .filter(|_| c.press(Input::LEFT) & Input::LEFT != 0)
        .count();
    assert_eq!(sent, 3, "one swing in {rest} frames");
    // A weapon in hand is not slowed: the click is its button, every frame.
    let mut c = Carry::default();
    c.take(Piece::Weapon(Weapon::Spear)).unwrap();
    assert_eq!(c.press(Input::LEFT), Input::RIGHT);
    assert_eq!(c.press(Input::LEFT), Input::RIGHT);
}

#[test]
fn a_weapon_wears_by_blows_that_land_not_by_swings() {
    let mut c = Carry::default();
    c.take(Piece::Weapon(Weapon::Maul)).unwrap();
    for _ in 0..1000 {
        assert_eq!(c.press(Input::LEFT), Input::MIDDLE);
    }
    assert_eq!(c.weapon, Some(Weapon::Maul), "whiffs cost nothing");
    let mut broke = None;
    for _ in 0..sim::tuning::salvage_maul_blows() {
        broke = broke.or(c.landed_blow());
    }
    assert_eq!(broke, Some(Broke::Weapon(Weapon::Maul)));
    assert_eq!(c.weapon, None);
}

#[test]
fn a_full_slot_is_set_down_and_the_kit_says_what_it_would_set_down() {
    let mut c = Carry::default();
    let spear = Piece::Weapon(Weapon::Spear);
    let maul = Piece::Weapon(Weapon::Maul);
    assert_eq!(c.would_set_down(maul), None);
    assert_eq!(c.take(spear), Ok(None));
    assert_eq!(c.would_set_down(maul), Some(spear));
    assert_eq!(c.take(maul), Ok(Some(spear)));
    assert_eq!(c.would_set_down(Piece::Salve), None);
}

#[test]
fn armour_turns_a_share_and_gives_out_and_mail_keeps_the_dodge_away() {
    let mut c = Carry::default();
    assert_eq!(c.soak(100), (0, None));
    c.take(Piece::Armour(Armour::Mail)).unwrap();
    assert_eq!(c.soak(100).0, sim::tuning::salvage_mail_soak());
    let mut gone = None;
    for _ in 0..1000 {
        gone = gone.or(c.soak(100).1);
    }
    assert_eq!(gone, Some(Broke::Armour(Armour::Mail)));
    assert_eq!(c.armour, None);

    let mut c = Carry::default();
    c.take(Piece::Armour(Armour::Mail)).unwrap();
    assert_ne!(c.press(Input::SHIFT) & Input::SHIFT, 0);
    c.press(0);
    assert_eq!(c.press(Input::SHIFT) & Input::SHIFT, 0);
    let mut c = Carry::default();
    c.take(Piece::Armour(Armour::Jerkin)).unwrap();
    c.press(Input::SHIFT);
    c.press(0);
    assert_ne!(c.press(Input::SHIFT) & Input::SHIFT, 0);
}

#[test]
fn salves_are_carried_up_to_a_number_and_do_not_lapse() {
    let mut c = Carry::default();
    for _ in 0..sim::tuning::salvage_salve_carry() {
        assert_eq!(c.take(Piece::Salve), Ok(None));
    }
    assert_eq!(c.take(Piece::Salve), Err(Refused::Full));
    for _ in 0..100_000 {
        c.press(0);
    }
    assert_eq!(c.salves, sim::tuning::salvage_salve_carry());
    assert!(c.drink());
}

#[test]
fn the_mend_word_is_a_word_and_not_a_credit() {
    assert_eq!(Travel::MEND.destination(), Some(Destination::Mend));
    // Every creature's credit still reads as its credit.
    for s in sim::species::all() {
        let t = Travel::credit(s.id);
        assert_eq!(t.destination(), Some(Destination::Credit(s.id)));
        assert_ne!(t, Travel::MEND);
    }
}

#[test]
fn the_world_mends_the_sender_by_the_oven_and_no_further() {
    let heals = sim::tuning::salvage_salve_heals();
    let full = mended_world(0).players[0].full_health();
    let ask = Input::default().travelling(Travel::MEND);
    // Hurt: mends by the amount.
    let mut w = mended_world(full - heals - 100);
    w.advance([ask, Input::default()]);
    assert_eq!(w.players[0].health, full - 100);
    // Nearly whole: capped at full.
    let mut w = mended_world(full - 10);
    w.advance([ask, Input::default()]);
    assert_eq!(w.players[0].health, full);
    // Down: not stood up by a pot.
    let mut w = mended_world(0);
    w.advance([ask, Input::default()]);
    assert_eq!(w.players[0].health, 0);
    // Only the sender's seat.
    let mut w = mended_world(full - 200);
    w.players[1].health = full - 200;
    w.advance([Input::default(), ask]);
    assert_eq!(w.players[0].health, full - 200);
    assert!(w.players[1].health > full - 200);
    let _ = Class::Champion;
}
