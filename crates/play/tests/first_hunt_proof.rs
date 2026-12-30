//! A staged endpoint for the text rig. The joined tell journey starts at
//! the wake and verifies the whole tape including these two Take inputs.
use play::Session;
use sim::{Input, arena::ArenaId, breed::world::FirstHunt, input::Travel, salvage::Carry};

#[test]
fn take_lifts_and_shows_the_plate_without_feeding_the_morph() {
    let mut session = Session::new();
    session.run("start underfall morph champion");
    session.run("step 10");
    let w = session.world_mut();
    w.players[0].kit = Carry::GRADUATED;
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    w.bred.first_hunt = FirstHunt::HarrowWon;
    w.players[0].pos = w.harrow_plate().unwrap();
    let saw = session.run("obs");
    assert!(saw.contains("loose plate"), "{saw}");
    let companion = session.run("morph");
    assert!(
        !companion.contains("hunger") && !companion.contains("grown"),
        "{companion}"
    );
    assert!(!saw.contains("hunger") && !saw.contains("grown"), "{saw}");
    let took = session.run("take");
    assert!(took.contains("lift the quarry plate"), "{took}");
    assert_eq!(session.world().bred.first_hunt, FirstHunt::HarrowPlate);
    let at = session.world().harrow_witness();
    session.world_mut().players[0].pos = at;
    let saw = session.run("obs");
    assert!(saw.contains("show the plate"), "{saw}");
    let handed = session.run("take");
    assert!(handed.contains("cuts a notch"), "{handed}");
    assert_eq!(session.world().bred.first_hunt, FirstHunt::HarrowNotched);
    assert!(session.world().morphs[0].has);
}
