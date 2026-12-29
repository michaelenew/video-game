//! Approach the attack site by hauling the sledge on the authored trail.
use sim::{
    Fx, World,
    math::wide_flat_dist,
    replay::{Tape, Unfed},
    scene::{RECRUIT, SHOWN, column},
};

#[test]
fn the_crew_brings_the_cart_to_the_ambush() {
    let mut w = column::world();
    let mut tape = Tape::begin(&w, "column");
    let start = w.cart.pos;
    let attack = World::bowl_intro(SHOWN);
    assert!(w.players[RECRUIT].pos.x > start.x);
    while w.frame < 3600 && !column::arrived(&w) {
        let command = column::hands(&w);
        tape.record(w.frame, command);
        w.advance(command);
        assert_eq!(w.cart.hauling, attack.cart.hauling);
        assert!(w.players.iter().all(|p| p.health > 0));
    }
    println!(
        "arrived {} {:?} {:?}",
        w.frame, w.cart.pos, w.players[RECRUIT].pos
    );
    assert!(column::arrived(&w));
    assert!(wide_flat_dist(start, w.cart.pos) > Fx::from_int(260));
    assert!(wide_flat_dist(attack.cart.pos, w.cart.pos) < Fx::from_int(3));
    assert!(wide_flat_dist(attack.players[RECRUIT].pos, w.players[RECRUIT].pos) < Fx::from_int(3));
    tape.finish(&w);
    let text = tape.to_text();
    let restored = Tape::from_text(&text).unwrap();
    let end = restored.play(&mut Unfed, |_, _, _| {}).unwrap();
    assert_eq!(restored.matched(&end), Some(true));
    if let Some(path) = std::env::var_os("COLUMN_TAPE") {
        std::fs::write(path, text).unwrap();
    }
}
