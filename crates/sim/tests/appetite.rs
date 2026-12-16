//! Systems morph cut Z: when the morph eats (after the hunt), how its hunger
//! reads on the way, and what a meal lends.

use sim::appetite::{Appetite, Lent, Virtue, virtue_of};
use sim::breed::cross::TrophyKind;
use sim::keep::Refusal;
use sim::tuning as t;

#[test]
fn the_first_meal_is_free() {
    assert_eq!(Appetite::new().ask(), Ok(()));
}

#[test]
fn spamming_easy_parts_is_one_meal_and_then_the_hunt() {
    let mut a = Appetite::new();
    a.ate();
    // Waiting is not in it at all: there is no clock to ask.
    assert_eq!(a.ask(), Err(Refusal::Eating));
    a.fought_for(t::morph_fight() - 1);
    assert_eq!(a.ask(), Err(Refusal::Eating));
    a.fought_for(1);
    assert_eq!(a.ask(), Ok(()));
    a.ate();
    assert_eq!(a.ask(), Err(Refusal::Eating), "a meal spends the blood");
}

#[test]
fn hunger_rises_in_steps_from_nothing_to_eating() {
    let n = t::morph_steps();
    let mut a = Appetite::new();
    a.ate();
    assert_eq!(a.step(), 0, "just fed");
    let mut last = 0;
    let mut seen = vec![0];
    for _ in 0..t::morph_fight() {
        a.fought_for(1);
        assert!(a.step() >= last, "it never falls while you hunt");
        if a.step() != last {
            seen.push(a.step());
        }
        last = a.step();
    }
    assert_eq!(a.step(), n, "full is the step it eats at");
    assert_eq!(seen, (0..=n).collect::<Vec<_>>(), "every step is seen");
    assert_eq!(a.ask(), Ok(()));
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
