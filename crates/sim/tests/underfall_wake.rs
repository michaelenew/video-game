//! **A fighter who is down on the Underfall stands back up and can move**
//! (found by a blind walker through `play`, 2026-12-16: killed by the
//! Brackenmaw, woken at the spawn with full health, and then frozen -- every
//! key, jump, dodge and `goto` answered "no way on", for 300 frames). The
//! round-over pause ran out, the fighter was stood back on the spawn, and the
//! phase was left at `RoundOver { left: 0 }`, so every following frame did
//! the same again and nothing else ran.

use sim::arena::ArenaId;
use sim::replay::Start;
use sim::{Class, Input, World};

/// `start underfall champion` in `play`: the place on its own, with its
/// hunt under way.
fn world() -> World {
    Start {
        classes: [Class::Champion; sim::state::MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
    }
    .tidied()
    .world()
}

#[test]
#[ignore = "fails: the Underfall's lost-hunt arm in World::advance leaves Phase::RoundOver { left: 0 } (see the finding in docs/world/systems); un-ignore with the one-line fix"]
fn a_death_to_the_brackenmaw_wakes_a_body_that_walks() {
    let mut w = world();
    let idle = [Input::new(0); 2];
    // Stand in front of the Brackenmaw and do nothing until it kills you
    // (what the blind walker did).
    let beast = w
        .monsters
        .iter()
        .flatten()
        .next()
        .expect("the Brackenmaw")
        .pos;
    w.players[0].pos = beast.add(sim::V3::new(
        sim::Fx::from_int(2),
        sim::Fx::ZERO,
        sim::Fx::ZERO,
    ));
    let mut died = false;
    for _ in 0..6000 {
        w.advance(idle);
        if w.players[0].health <= 0 {
            died = true;
            break;
        }
    }
    assert!(died, "the Brackenmaw killed it");
    // The pause, and a good while after it.
    for _ in 0..600 {
        w.advance(idle);
    }
    assert!(w.players[0].health > 0, "stood back up");
    assert!(
        matches!(w.phase, sim::state::Phase::Fighting),
        "the round is on again, not {:?}",
        w.phase
    );
    let from = w.players[0].pos;
    let mut walk = idle;
    walk[0] = Input::new(Input::W);
    for _ in 0..60 {
        w.advance(walk);
    }
    let moved = w.players[0].pos.sub(from);
    assert!(
        moved.x.abs().raw() + moved.z.abs().raw() > 65536,
        "it walked: {moved:?}"
    );
}
