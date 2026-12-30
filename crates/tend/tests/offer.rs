//! Play an actual offer at the wreck and watch the approach and departure.
use sim::{Class, Fx, Input, V3, World, arena::ArenaId, input::Travel};
use tend::{
    Kept,
    walk::{Mood, Word},
};

fn offer() -> (World, Kept) {
    let mut w = World::versus_in([Class::Recruit; 2], ArenaId::UNDERFALL).seated(1);
    let mut k = Kept::waiting(&w, false);
    w.players[0].pos = k.home.add(V3::new(Fx::from_int(1), Fx::ZERO, Fx::ZERO));
    let before = w.clone();
    w.advance([Input::default().travelling(Travel::BEFRIEND)]);
    let _ = k.tick(&before, &w, before.players[0].health);
    assert!(k.free(&w));
    assert!(k.walker.greeting().is_some());
    assert!(k.at.sub(k.home).flat_len() < Fx::ratio(1, 10));
    (w, k)
}

#[test]
fn leaves_the_wagon_nuzzles_once_and_settles_beside_you() {
    let (mut w, mut k) = offer();
    let mut contacts = 0;
    for _ in 0..3 * sim::TICK_HZ {
        let before = w.clone();
        w.advance([Input::default()]);
        let _ = k.tick(&before, &w, before.players[0].health);
        if k.word_of_mood == Some(Word::Nuzzles) {
            contacts += 1;
            assert!(k.at.sub(w.players[0].pos).flat_len() < Fx::ONE);
        }
    }
    assert_eq!(contacts, 1);
    assert!(k.walker.greeting().is_none());
    assert!(k.at.sub(w.players[0].pos).flat_len() < Fx::from_int(4));
    assert!(k.morph_text(&w).contains("hunter combat"));
}

#[test]
fn a_hunt_interrupts_the_offer_without_losing_the_companion() {
    let (mut w, mut k) = offer();
    let before = w.clone();
    w.frame += 1;
    let m = w.monsters[0].as_mut().unwrap();
    m.pos = w.players[0].pos;
    m.health = 1000;
    m.brain.grace = 0;
    m.own[0] = 1;
    let _ = k.tick(&before, &w, before.players[0].health);
    assert_eq!(k.walker.mood, Mood::Hiding);
    assert!(k.walker.greeting().is_none());
    assert!(k.free(&w));
}
