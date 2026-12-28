//! Systems morph cut Z: when the morph eats (after the hunt), how its hunger
//! reads on the way, and what a meal lends.

use sim::appetite::{Appetite, Lent, Virtue, virtue_of};
use sim::breed::cross::TrophyKind;
use sim::keep::Refusal;
use sim::oven::{Scalar, set_scalar};
use sim::tuning as t;

#[test]
fn the_first_meal_is_free() {
    assert_eq!(Appetite::new().ask(), Ok(()));
}

/// **Shipped, every feeding counts** (the owner, 2026-12-28: feeding must
/// never do nothing): `MorphFight` is 0, so it is always hungry. The rule of
/// the hunt (it eats again only after `MorphFight` seconds fought) is still
/// there for a tuner who turns the knob up; one test, because the knob is the
/// process's.
#[test]
fn every_feeding_counts_and_the_hunt_rule_holds_when_the_knob_is_up() {
    assert_eq!(t::morph_fight(), 0, "shipped: it is always hungry");
    let mut a = Appetite::new();
    for _ in 0..5 {
        a.ate();
        assert_eq!(a.ask(), Ok(()), "a meal never spends the appetite");
        assert_eq!(a.step(), t::morph_steps());
    }
    set_scalar(Scalar::MorphFight, 30);
    // Waiting is not in it at all: there is no clock to ask.
    let mut a = Appetite::new();
    a.ate();
    assert_eq!(a.ask(), Err(Refusal::Eating));
    a.fought_for(t::morph_fight() - 1);
    assert_eq!(a.ask(), Err(Refusal::Eating));
    a.fought_for(1);
    assert_eq!(a.ask(), Ok(()));
    a.ate();
    assert_eq!(a.ask(), Err(Refusal::Eating), "a meal spends the blood");

    // Hunger rises in steps from nothing to eating.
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
