//! Approach the attack site by hauling the sledge on the authored trail.
use sim::{
    Fx, World,
    math::wide_flat_dist,
    replay::{Tape, Unfed},
    scene::{DACE, GUNNERS, RECRUIT, SHOWN, column},
};

#[test]
fn the_crew_brings_the_cart_to_the_ambush() {
    haul(column::world(), 260, false);
}

#[test]
fn last_bend_reaches_the_same_attack() {
    haul(column::approach(), 40, true);
}

fn haul(mut w: World, metres: i32, short: bool) {
    let mut tape = Tape::begin(&w, "column");
    let start = w.cart.pos;
    let mut clearance = Fx::from_int(30);
    let attack = World::bowl_intro(SHOWN);
    assert!(w.players[RECRUIT].pos.x > start.x);
    while w.frame < 3600 && !column::arrived(&w) {
        let command = column::hands(&w);
        tape.record(w.frame, command);
        w.advance(command);
        assert_eq!(w.cart.hauling, attack.cart.hauling);
        let nose = w.cart.at(sim::cart_shape::NOSE);
        clearance = clearance.min(wide_flat_dist(nose, w.players[DACE].pos));
        assert!(w.players.iter().all(|p| p.health > 0));
    }
    println!(
        "arrived {} {:?} {:?}",
        w.frame, w.cart.pos, w.players[RECRUIT].pos
    );
    assert!(column::arrived(&w));
    assert!(wide_flat_dist(start, w.cart.pos) > Fx::from_int(metres));
    assert!(wide_flat_dist(attack.cart.pos, w.cart.pos) < Fx::from_int(3));
    assert!(wide_flat_dist(attack.players[RECRUIT].pos, w.players[RECRUIT].pos) < Fx::from_int(3));
    if short {
        // Looking past the front rail made a pass through the prow
        // appear to be mere occlusion. Verify the actual routes.
        println!(
            "Dace clearance {clearance:?}, heading {:?}",
            w.cart.axes().0
        );
        assert!(clearance > Fx::from_int(4));
        assert!(w.cart.axes().0.x < Fx::ratio(-99, 100));
        assert!(wide_flat_dist(attack.cart.pos, w.cart.pos) < Fx::ratio(3, 2));
        for i in 0..w.players.len() {
            if i == RECRUIT {
                continue;
            }
            let delta = wide_flat_dist(attack.players[i].pos, w.players[i].pos);
            println!("Seat {i} misses its mark by {delta:?}");
            let tolerance = if GUNNERS.contains(&i) {
                Fx::ONE
            } else {
                Fx::ratio(3, 10)
            };
            assert!(delta < tolerance, "seat {i} jumps at cut");
        }
    }
    tape.finish(&w);
    let text = tape.to_text();
    let restored = Tape::from_text(&text).unwrap();
    let end = restored.play(&mut Unfed, |_, _, _| {}).unwrap();
    assert_eq!(restored.matched(&end), Some(true));
    if short && let Some(path) = std::env::var_os("COLUMN_TAPE") {
        std::fs::write(path, text).unwrap();
    }
}
