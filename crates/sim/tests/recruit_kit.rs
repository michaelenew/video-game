//! The Recruit's kit (`docs/world/first-hour/class-advancement.md`, commit 1):
//! a class of its own that nothing uses yet, and is exactly what a Novice has
//! today -- the stick, a jump, a dodge and one click, the Champion's first cut.

use sim::class::{ALL_CLASSES, KITTED, MOVERS, ROTATION};
use sim::moves::{self, champion, recruit};
use sim::tuning as t;
use sim::{Class, Fx, Input, V3, World};

fn at(x: i32, z: i32) -> V3 {
    V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z))
}

/// A fighter of `class` alone in the open, facing +X, with a far-off partner.
fn seat(class: Class) -> World {
    let mut w = World::with_classes([class, Class::Champion]);
    w.players[0].pos = at(-6, 8);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    w.players[1].pos = at(11, -10);
    w
}

fn run(w: &mut World, frames: u32, bits: u16) {
    for _ in 0..frames {
        w.advance([Input::looking_at(bits, 0, 0), Input::default()]);
    }
}

#[test]
fn the_recruit_is_the_seventh_number_and_no_other_moved() {
    assert_eq!(Class::Bulwark as u8, 0);
    assert_eq!(Class::Champion as u8, 1);
    assert_eq!(Class::ShadowReaver as u8, 2);
    assert_eq!(Class::Elementalist as u8, 3);
    assert_eq!(Class::BloodMage as u8, 4);
    assert_eq!(Class::DualMage as u8, 5);
    assert_eq!(Class::Recruit as u8, 6);
}

#[test]
fn the_recruit_is_on_no_list_a_player_chooses_from() {
    // The wire carries a class in three bits and seven is "ready".
    assert_eq!(ALL_CLASSES.len(), 6);
    assert!(!ALL_CLASSES.contains(&Class::Recruit));
    assert!(!ROTATION.contains(&Class::Recruit));
    assert!(!MOVERS.contains(&Class::Recruit));
    // The tables with a row per class walk the six and the Recruit.
    assert_eq!(KITTED.len(), 7);
    assert_eq!(KITTED[6], Class::Recruit);
    assert_eq!(Class::Recruit.name(), "Recruit");
}

#[test]
fn the_recruits_one_click_is_the_champions_first_cut() {
    assert_eq!(moves::slots(Class::Recruit), 1);
    assert_eq!(moves::table(Class::Recruit).len(), 1);
    let (r, c) = (
        moves::get(Class::Recruit, recruit::SWORD),
        moves::get(Class::Champion, champion::SWORD_GROUND),
    );
    assert_eq!(
        (r.startup, r.active, r.recovery, r.damage),
        (c.startup, c.active, c.recovery, c.damage)
    );
    assert_eq!(
        (r.reach, r.radius, r.hitstun, r.blockstun, r.knockback),
        (c.reach, c.radius, c.hitstun, c.blockstun, c.knockback)
    );
    assert_eq!(
        moves::shape(Class::Recruit, recruit::SWORD),
        moves::shape(Class::Champion, champion::SWORD_GROUND)
    );
    // Left is the cut; the other two buttons are nothing.
    let clicks = moves::clicks(Class::Recruit);
    assert_eq!(clicks[0].kind, Some(recruit::SWORD));
    assert_eq!((clicks[1].kind, clicks[2].kind), (None, None));
    assert_eq!(moves::ability(Class::Recruit), None);
    assert_eq!(moves::on_e(Class::Recruit), None);
}

#[test]
fn the_recruit_throws_the_cut_on_left_and_nothing_on_the_others() {
    let mut w = seat(Class::Recruit);
    run(&mut w, 3, 0);
    run(&mut w, 1, Input::LEFT);
    assert_eq!(w.players[0].action.attack_kind(), Some(recruit::SWORD));
    for button in [Input::MIDDLE, Input::RIGHT] {
        let mut w = seat(Class::Recruit);
        run(&mut w, 6, button);
        assert_eq!(w.players[0].action.attack_kind(), None);
    }
}

#[test]
fn the_recruits_jump_dodge_body_and_weight_are_the_champions() {
    assert_eq!(t::health_of(Class::Recruit), t::health_of(Class::Champion));
    assert_eq!(
        t::weight_of(Class::Recruit).raw(),
        t::weight_of(Class::Champion).raw()
    );
    let (m, n) = (Class::Recruit.mobility(), Class::Champion.mobility());
    assert_eq!(
        (
            m.jump.raw(),
            m.gravity.raw(),
            m.fall_cap.raw(),
            m.air_speed.raw()
        ),
        (
            n.jump.raw(),
            n.gravity.raw(),
            n.fall_cap.raw(),
            n.air_speed.raw()
        )
    );
    // The same inputs from the same place carry both over the same path.
    for bits in [
        Input::SPACE,
        Input::SHIFT | Input::A,
        Input::SHIFT | Input::W,
    ] {
        let (mut r, mut c) = (seat(Class::Recruit), seat(Class::Champion));
        for _ in 0..40 {
            run(&mut r, 1, bits);
            run(&mut c, 1, bits);
            assert_eq!(r.players[0].pos, c.players[0].pos, "bits {bits:#x}");
        }
        assert!(
            r.players[0].pos != at(-6, 8),
            "the Recruit did not move on {bits:#x}"
        );
    }
}
