//! Systems morph cuts X and Y: when the morph eats, and what a meal lends.

use sim::appetite::{Appetite, Lent, Rule, Virtue, virtue_of};
use sim::breed::cross::TrophyKind;
use sim::keep::Refusal;
use sim::tuning as t;

#[test]
fn the_first_meal_is_free_in_both_rules() {
    for rule in [Rule::Clock, Rule::Blood] {
        assert_eq!(Appetite::new(rule).ask(0), Ok(()));
    }
}

#[test]
fn spamming_easy_parts_is_one_meal_on_the_clock() {
    let mut a = Appetite::new(Rule::Clock);
    a.ate(100);
    // Hitting things in between buys nothing on a clock.
    a.bled(10_000);
    for f in [101, 500, 100 + t::morph_meal_gap() as u32 - 1] {
        assert_eq!(a.ask(f), Err(Refusal::Eating));
    }
    assert_eq!(a.ask(100 + t::morph_meal_gap() as u32), Ok(()));
}

#[test]
fn spamming_easy_parts_is_one_meal_in_blood() {
    let mut a = Appetite::new(Rule::Blood);
    a.ate(100);
    // Waiting buys nothing in blood.
    assert_eq!(a.ask(100 + 1_000_000), Err(Refusal::Eating));
    a.bled(t::morph_blood() - 1);
    assert_eq!(a.ask(200), Err(Refusal::Eating));
    a.bled(1);
    assert_eq!(a.ask(200), Ok(()));
    a.ate(200);
    assert_eq!(a.ask(201), Err(Refusal::Eating), "a meal spends the blood");
}

#[test]
fn a_hide_is_a_ward_and_a_weapon_an_edge_and_they_lapse() {
    assert_eq!(virtue_of(TrophyKind::Plate), Virtue::Ward);
    assert_eq!(virtue_of(TrophyKind::Fang), Virtue::Edge);
    let ward = Lent::of(TrophyKind::Plate, 10);
    assert_eq!(ward.turned(11, 100), t::morph_ward());
    assert_eq!(ward.extra(11, 100), 0);
    let edge = Lent::of(TrophyKind::Fang, 10);
    assert_eq!(edge.extra(11, 100), t::morph_edge());
    assert_eq!(edge.turned(11, 100), 0);
    let end = 10 + t::morph_virtue() as u32;
    assert_eq!(ward.turned(end, 100), 0);
    assert_eq!(edge.extra(end, 100), 0);
}
