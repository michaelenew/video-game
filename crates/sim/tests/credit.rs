//! **The count of what each seat has dealt** (`World::dealt`), for the
//! player's own running total: held against the health that went.

use sim::class::ALL_CLASSES;
use sim::pops::Pop;
use sim::shadow;
use sim::tuning as t;
use sim::{Class, Fx, Input, V3, World};

/// What `seat` was counted for between two worlds.
fn counted(was: &World, now: &World, seat: usize) -> i32 {
    i32::from(now.dealt[seat].wrapping_sub(was.dealt[seat]))
}

/// A hand that presses everything, the same every time.
fn mash(f: u32, seed: u32) -> Input {
    let roll = (f / 7).wrapping_mul(2654435761).wrapping_add(seed * 977) >> 8;
    let buttons = [
        Input::LEFT,
        Input::RIGHT,
        Input::MIDDLE,
        Input::MECHANIC,
        Input::SPECIAL,
        Input::SPACE,
        Input::SHIFT,
        Input::W,
    ];
    let mut bits = buttons[(roll % 8) as usize];
    if roll & 0x100 != 0 {
        bits |= buttons[((roll >> 9) % 8) as usize];
    }
    if f % 7 > 3 {
        bits = 0;
    }
    Input::looking_at(bits | Input::W * u16::from(f % 120 < 40), 0, -1500)
}

/// Every class at another player standing there: all he loses is counted to
/// her, and nothing to him.
#[test]
fn what_a_fighter_loses_is_what_the_other_is_counted_for() {
    for class in ALL_CLASSES {
        for seed in 0..3 {
            let mut w = World::with_classes([class, Class::Bulwark]);
            w.players[0].pos = V3::new(Fx::from_int(-3), Fx::ZERO, Fx::ZERO);
            w.players[1].pos = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
            let (mut lost, mut said) = (0, 0);
            for f in 0..900 {
                let was = w.clone();
                w.advance([mash(f, seed), Input::default()]);
                if was.players[1].health <= 0 {
                    break;
                }
                lost += (was.players[1].health - w.players[1].health).max(0);
                said += counted(&was, &w, 0);
                assert_eq!(counted(&was, &w, 1), 0, "{class:?} seed {seed} frame {f}");
            }
            assert_eq!(said, lost, "{class:?} seed {seed}");
        }
    }
}

/// And at a creature.
#[test]
fn what_a_creature_loses_is_what_the_hunter_is_counted_for() {
    for class in ALL_CLASSES {
        for seed in 0..3 {
            let mut w = World::hunt([class]);
            w.players[0].pos = V3::new(Fx::from_int(-6), Fx::ZERO, Fx::ZERO);
            let (mut lost, mut said) = (0, 0);
            for f in 0..900 {
                let was = w.clone();
                w.advance([mash(f, seed)]);
                let health = |w: &World| w.monsters[0].map_or(0, |m| m.health);
                if health(&was) <= 0 || was.players[0].health <= 0 {
                    break;
                }
                lost += (health(&was) - health(&w)).max(0);
                said += counted(&was, &w, 0);
            }
            assert_eq!(said, lost, "{class:?} seed {seed}");
        }
    }
}

/// Two on one body: each is counted their own.
#[test]
fn two_players_on_one_body_are_counted_apart() {
    let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark, Class::ShadowReaver]);
    w.pops[0] = Pop::new(0, 1, 2, 0).unwrap();
    w.pops[1] = Pop::new(2, 1, 3, 0).unwrap();
    let was = w.clone();
    for _ in 0..30 {
        w.advance([Input::default(); 3]);
    }
    assert_eq!(counted(&was, &w, 0), 2 * t::mark_pop_worth());
    assert_eq!(counted(&was, &w, 2), 3 * t::mark_pop_worth());
    assert_eq!(counted(&was, &w, 1), 0);
}

/// Pops land after the finisher is over, and after her class has changed:
/// they are still hers. A dead body takes nothing and counts nothing.
#[test]
fn pops_that_outlive_the_finisher_are_still_hers() {
    let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark]);
    w.pops[0] = Pop::new(0, 1, 2, 0).unwrap();
    w.players[0].class = Class::Champion;
    let was = w.clone();
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    assert_eq!(counted(&was, &w, 0), 2 * t::mark_pop_worth());
    let mut dead = was.clone();
    dead.players[1].health = 0;
    let before = dead.clone();
    for _ in 0..30 {
        dead.advance([Input::default(); 2]);
    }
    assert_eq!(counted(&before, &dead, 0), 0);
}

/// Her shadow's copy is hers too, out where she is not.
#[test]
fn the_shadows_copy_is_counted_to_her() {
    let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark]);
    w.players[0].pos = V3::new(Fx::from_int(-4), Fx::ZERO, Fx::ZERO);
    w.players[1].pos = V3::new(Fx::from_int(-3), Fx::ZERO, Fx::ZERO);
    for _ in 0..10 {
        w.advance([Input::default(); 2]);
    }
    shadow::mark(&mut w.players[1]);
    let was = w.clone();
    for f in 0..60 {
        let bits = if f < 2 { Input::LEFT } else { 0 };
        w.advance([Input::looking_at(bits, 0, 0), Input::default()]);
    }
    let lost = was.players[1].health - w.players[1].health;
    assert!(lost > 0);
    assert_eq!(counted(&was, &w, 0), lost);
}

/// The count is for the picture: it is not in the checksum.
#[test]
fn the_count_is_not_in_the_checksum() {
    let mut w = World::new();
    let sum = w.state_checksum();
    w.dealt[0] = 9;
    assert_eq!(w.state_checksum(), sum);
}
