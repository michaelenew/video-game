//! Systems cut A: the Novice's kit is two pure functions and a few numbers.

use sim::Input;
use sim::novice::{Armour, Broke, Gear, Kit, Weapon};

#[test]
fn a_novice_has_one_click_and_nothing_else() {
    let mut k = Kit::default();
    let all = 0xFFFF;
    let (bits, _) = k.press(all);
    for gone in [Input::RIGHT, Input::MIDDLE, Input::SPECIAL, Input::MECHANIC] {
        assert_eq!(bits & gone, 0);
    }
    assert_ne!(bits & Input::LEFT, 0);
    assert_ne!(bits & Input::SPACE, 0);
}

#[test]
fn a_weapon_changes_what_the_click_is_and_wears_out() {
    let mut k = Kit::default();
    assert_eq!(k.take(Gear::Weapon(Weapon::Spear)), None);
    let (bits, _) = k.press(Input::LEFT);
    assert_eq!(bits, Input::RIGHT);
    let mut broke = None;
    for _ in 0..100 {
        k.press(0);
        broke = broke.or(k.press(Input::LEFT).1);
    }
    assert_eq!(broke, Some(Broke::Weapon(Weapon::Spear)));
    assert_eq!(k.weapon, None);
    assert_eq!(k.press(Input::LEFT).0, Input::LEFT);
}

#[test]
fn armour_turns_a_share_and_gives_out() {
    let mut k = Kit::default();
    assert_eq!(k.soak(100), (0, None));
    k.take(Gear::Armour(Armour::Mail));
    assert_eq!(k.soak(100).0, 50);
    let mut gone = None;
    for _ in 0..100 {
        gone = gone.or(k.soak(100).1);
    }
    assert_eq!(gone, Some(Broke::Armour(Armour::Mail)));
    assert_eq!(k.armour, None);
}

#[test]
fn mail_keeps_the_next_dodge_away() {
    let mut k = Kit::default();
    k.take(Gear::Armour(Armour::Mail));
    assert_ne!(k.press(Input::SHIFT).0 & Input::SHIFT, 0);
    k.press(0);
    assert_eq!(k.press(Input::SHIFT).0 & Input::SHIFT, 0);
    let mut k = Kit::default();
    k.take(Gear::Armour(Armour::Jerkin));
    k.press(Input::SHIFT);
    k.press(0);
    assert_ne!(k.press(Input::SHIFT).0 & Input::SHIFT, 0);
}
