//! A fresh selection and a player actually walking into camp must agree.
use sim::{Class, Input, World, arena::ArenaId, input::Travel, morph_seat::WRECK, underfall::camp};
use sim::{Fx, V3, wreck};
use tend::Kept;

#[test]
fn a_live_summit_handoff_leaves_wreck_parts_behind() {
    let mut w = World::versus_in([Class::Recruit; 2], ArenaId::UNDERFALL).seated(1);
    let mut kept = Kept::wake(&w, false);
    w.advance([Input::default().travelling(kept.word())]);
    assert!(w.morphs[0].put(WRECK[0]));
    w.advance([Input::default().travelling(Travel::feed(WRECK[0]))]);
    assert_eq!(w.morphs[0].meals, 1);
    // Up to the captain, and his exchange heard out (`wreck::Camp::leave`).
    w.players[0].pos = camp::at(camp::CAPTAIN.at)
        .add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO))
        .sub(w.map_origin());
    let mut talk = wreck::Camp::wake(&w);
    talk.word();
    for _ in 0..camp::DONE + 60 {
        if talk.can_leave(&w) {
            break;
        }
        w.advance([Input::default()]);
        talk.hear(&w);
    }
    assert!(talk.leave(&w));
    let travel = talk.word();
    let before = w.clone();
    w.advance([Input::default()]);
    let _ = kept.tick(&before, &w, before.players[0].health);
    assert!(!kept.ground.is_empty());
    let summit = w.clone();
    w.advance([Input::default().travelling(travel)]);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.players[0].class, Class::Recruit);
    let _ = kept.tick(&summit, &w, summit.players[0].health);
    assert!(kept.ground.is_empty());
    assert!(!kept.pending());
    assert!(kept.walker.placed);
    assert_eq!(kept.seat(&w).morph, summit.morphs[0].morph);
    assert_eq!(kept.seat(&w).meals, 1);
}
