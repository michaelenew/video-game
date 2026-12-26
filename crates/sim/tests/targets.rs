//! **Break the targets** (`sim::targets`): every move strikes one, only the
//! runner's counts, what a mark asks, the clock, the restart.

use sim::class::{Mechanic, Shadow};
use sim::critter::{Critter, is};
use sim::input::Input;
use sim::state::{Action, Player, World};
use sim::targets::{self, PROBE};
use sim::{Class, Fx, V3};

/// A yard with nothing in it but one straw target `metres` ahead of a fighter
/// of `class` on the start mark, facing +X.
fn probe(class: Class, metres: i32, lift: i32) -> World {
    let mut w = World::yard([class], 0);
    for c in w.critters.iter_mut() {
        *c = Critter::EMPTY;
    }
    let p = &mut w.players[0];
    let at = V3::new(Fx::from_int(-6), Fx::ZERO, Fx::from_int(-2));
    let health = sim::tuning::health_of(class);
    *p = Player {
        pos: at,
        facing: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
        health,
        ..Player::new(class)
    };
    if let Mechanic::Shadow(_) = p.mechanic {
        p.mechanic = Mechanic::Shadow(Shadow::attending(p.pos, p.facing));
    }
    let foot = V3::new(
        at.x.add(Fx::from_int(metres)),
        Fx::ratio(lift, 100),
        at.z,
    );
    w.critters[0] = targets::stand_one(foot, [80, 150], PROBE, 1);
    w
}

fn pitch_to(w: &World, point: V3) -> i16 {
    let p = &w.players[0];
    sim::aim::look_onto_closely(p.pos, 0, p.aloft, p.clear, point)
}

/// Press `slot` with the crosshair on `point` and say whether the target
/// broke.
fn throws(class: Class, slot: u8, metres: i32, lift: i32, on_foot: bool) -> bool {
    let mut w = probe(class, metres, lift);
    for _ in 0..2 {
        w.advance([Input::looking_at(0, 0, 0)]);
    }
    let body = w.critters[0].body(w.critters.sp());
    let point = if on_foot { body.foot } else { body.middle() };
    let look = Input::looking_at(0, 0, pitch_to(&w, point));
    w.press(0, slot, look);
    for _ in 0..300 {
        w.advance([look]);
        if w.critters[0].state == is::DEAD {
            return true;
        }
        let busy = !matches!(w.players[0].action, Action::Free);
        let lingering = w.effects.iter().any(Option::is_some)
            || w.bolts.iter().any(Option::is_some)
            || w.gusts.iter().any(Option::is_some)
            || w.debris.iter().any(Option::is_some);
        if !busy && !lingering {
            return false;
        }
    }
    false
}

const DISTANCES: [i32; 8] = [1, 2, 3, 4, 6, 8, 10, 14];

/// **Every attacking move of every mover strikes a plain target** wherever it
/// would strike a fighter: no move was touched to make it so.
#[test]
fn every_attacking_move_of_every_mover_strikes_a_target() {
    let mut failed = Vec::new();
    let mut untried = Vec::new();
    for class in sim::class::MOVERS {
        for slot in 0..sim::moves::slots(class) as u8 {
            let m = sim::moves::get(class, slot);
            let attacks =
                m.damage > 0 || sim::effects::EffectKind::from_code(m.effect).is_some();
            if !attacks {
                continue;
            }
            // On the floor, and hanging: a drive upward is aimed up.
            if [0, 250, 450].iter().any(|&lift| {
                DISTANCES.iter().any(|&d| {
                    throws(class, slot, d, lift, false) || throws(class, slot, d, lift, true)
                })
            }) {
                continue;
            }
            let fighter = DISTANCES.iter().any(|&d| {
                sim::critcheck::fighter_trial(class, slot, Fx::from_int(d))
            });
            let row = format!("{} {} ({slot})", class.name(), m.name);
            if fighter {
                failed.push(row);
            } else {
                untried.push(row);
            }
        }
    }
    println!("strikes nobody from a standing press, target or fighter: {untried:#?}");
    assert!(
        failed.is_empty(),
        "these strike a fighter and not a target: {failed:#?}"
    );
}
