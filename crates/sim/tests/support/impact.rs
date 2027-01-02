//! Unit fixtures for the private impact rules in state/impact.rs.

use super::*;
use crate::{Class, V3};

fn blow(speed: Fx) -> Hit {
    Hit {
        damage: 1,
        hitstun: 20,
        blockstun: 0,
        knockback: speed,
        launch: Fx::ZERO,
        grabs: 0,
        by: super::super::QUARRY,
        dir: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
        blocked: false,
        parried: false,
        interrupts: true,
        floors: true,
    }
}

#[test]
fn exact_force_boundaries_do_not_round_down() {
    let p = Player::new(Class::Champion);
    let strength = |v| Fall::from_hit(&p, &blow(v), Fx::ONE).map(|f| f.strength);
    let unit = Fx::from_raw(1);
    let threshold = Fx::from_int(12);
    let forced = Fx::from_int(48);
    assert_eq!(strength(threshold.sub(unit)), None);
    assert_eq!(strength(threshold), Some(0));
    assert_eq!(strength(threshold.add(unit)), Some(0));
    assert_eq!(strength(forced.sub(unit)), Some(15));
    assert_eq!(strength(forced), Some(16));
    assert_eq!(strength(forced.add(unit)), Some(16));
    let mut enormous = blow(Fx::MAX);
    enormous.hitstun = u16::MAX;
    assert!(Fall::from_hit(&p, &enormous, Fx::ONE).unwrap().strength >= 16);
}

fn tick(p: &mut Player, jump: bool) {
    p.action = p
        .step_impact(Input::default(), jump, Underfoot::CLEAR)
        .unwrap();
}

#[test]
fn the_prone_window_and_the_rise_spend_exactly_their_frame_counts() {
    let mut p = Player::new(Class::Champion);
    p.grounded = true;
    p.land_impact();
    for _ in 0..p.impact.air_lock() / 2 {
        assert_eq!(
            p.impact_recovery(),
            ImpactRecovery::Prone { can_recover: false }
        );
        tick(&mut p, false);
    }
    for left in (1..=Fall::prone_window()).rev() {
        assert_eq!(p.action.frames_left(), left);
        assert_eq!(
            p.impact_recovery(),
            ImpactRecovery::Prone { can_recover: true }
        );
        if left == 1 {
            let mut last_chance = p;
            tick(&mut last_chance, true);
            assert_eq!(last_chance.action, Action::Free);
        }
        tick(&mut p, false);
    }
    for left in (1..=oven::scalar(Scalar::ImpactRise) as u16).rev() {
        assert_eq!(p.action.frames_left(), left);
        assert_eq!(p.impact_recovery(), ImpactRecovery::Rising);
        tick(&mut p, false);
    }
    assert_eq!(p.action, Action::Free);
}

#[test]
fn one_tick_phases_transition_on_their_first_tick() {
    let mut p = Player::new(Class::Champion);
    for phase in [Phase::Floor, Phase::Rise, Phase::Air] {
        p.impact.phase = phase;
        p.stun_total = 1;
        p.action = Action::HitStun { left: 1 };
        tick(&mut p, false);
        if phase == Phase::Floor {
            assert_eq!(p.impact_recovery(), ImpactRecovery::Rising);
        } else {
            assert_eq!(p.action, Action::Free);
        }
    }
}
fn flat_world(class: Class) -> crate::World {
    let mut world = crate::World::with_classes([class, Class::Champion]);
    world.players[0].pos = V3::new(Fx::from_int(-6), Fx::ZERO, Fx::from_int(8));
    world.advance([Input::default(); 2]);
    assert!(world.players[0].grounded);
    world
}

#[test]
fn forced_flights_reach_flat_ground_before_the_cliff_failsafe() {
    for class in crate::class::ALL_CLASSES {
        for health_divisor in [1, 4] {
            let mut world = flat_world(class);
            let p = &mut world.players[0];
            p.health /= health_divisor;
            let mut hit = blow(Fx::from_int(30));
            hit.by = 1;
            hit.launch = Fx::from_int(30);
            hit.hitstun = 60;
            // Hold the horizontal coordinate fixed to measure a full
            // arc to level ground for each class and health swell.
            hit.dir = V3::ZERO;
            super::super::apply_hit(p, hit);
            assert!(p.impact.strength >= 16);
            assert!(p.stun_total <= 180);
            let mut landed = false;
            for _ in 0..180 {
                world.advance([Input::default(); 2]);
                match world.players[0].impact_recovery() {
                    ImpactRecovery::Airborne { can_recover: false } => (),
                    ImpactRecovery::Prone { .. } => {
                        landed = true;
                        break;
                    }
                    other => panic!(
                        "{class:?} at 1/{health_divisor} health recovered above the floor: {other:?}"
                    ),
                }
            }
            assert!(landed);
        }
    }
}

#[test]
fn an_air_hammer_replaces_the_tumble_and_the_ground_collects_the_spike() {
    let mut world = flat_world(Class::Champion);
    let p = &mut world.players[0];
    super::super::apply_hit(p, blow(Fx::from_int(48)));
    assert!(matches!(
        p.impact_recovery(),
        ImpactRecovery::Airborne { .. }
    ));
    p.pos.y = Fx::from_int(2);
    let mut spike = blow(Fx::ZERO);
    spike.launch = Fx::from_int(-20);
    super::super::apply_hit(p, spike);
    assert_eq!(p.impact_recovery(), ImpactRecovery::None);
    assert_eq!(p.vel.y, spike.launch);
    assert_eq!(p.slam, spike.launch.abs());
    let before = p.health;
    for _ in 0..30 {
        world.advance([Input::default(); 2]);
        if world.players[0].grounded {
            break;
        }
    }
    let p = &world.players[0];
    assert!(p.grounded && p.health < before);
    assert!(matches!(p.action, Action::Stagger { .. }));
}

#[test]
fn losing_footing_releases_the_floor_pose_and_the_action_lock() {
    for phase in [Phase::Floor, Phase::Rise] {
        let mut world = flat_world(Class::Champion);
        let p = &mut world.players[0];
        // Prior snapshot reported support. On this tick collision finds
        // the floor well below the feet, as when a supporting stone ends.
        p.pos.y = Fx::from_int(3);
        p.impact.phase = phase;
        p.stun_total = 10;
        p.action = Action::HitStun { left: 8 };
        world.advance([Input::default(); 2]);
        let p = &world.players[0];
        assert!(!p.grounded);
        assert_eq!(p.impact_recovery(), ImpactRecovery::None);
        assert_eq!(p.action, Action::Free);
        assert_eq!(p.hurt_height(), t::body_height());
    }
}

#[test]
fn a_fighter_just_off_a_fall_cannot_be_floored_until_back_on_their_feet() {
    let mut p = Player::new(Class::Champion);
    let hit = blow(Fx::from_int(48));
    assert!(
        Fall::from_hit(&p, &hit, Fx::ONE).is_some(),
        "the control falls"
    );
    p.impact = Fall::wary();
    assert!(
        Fall::from_hit(&p, &hit, Fx::ONE).is_none(),
        "wary: a wound only"
    );
    // Free in the air does not end it; a grounded, free frame does.
    p.grounded = false;
    p.action = Action::Free;
    p.settle_wariness();
    assert!(p.impact.wary);
    p.grounded = true;
    p.action = Action::HitStun { left: 3 };
    p.settle_wariness();
    assert!(p.impact.wary, "stunned on the floor is not actionable");
    p.action = Action::Free;
    p.settle_wariness();
    assert!(!p.impact.wary);
    assert!(Fall::from_hit(&p, &hit, Fx::ONE).is_some());
}
