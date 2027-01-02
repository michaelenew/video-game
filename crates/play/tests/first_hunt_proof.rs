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

#[test]
fn camp_rehearsal_replays_the_same_arrival_as_the_native_game() {
    for class in sim::class::MOVERS {
        let mut s = Session::new();
        let text = s.run(&format!(
            "start harrowgate {}",
            sim::replay::class_slug(class)
        ));
        assert!(s.world().harrow_hunt_laid(), "{text}");
        assert!(s.world().standing_course().is_none());
        assert_eq!(s.world().players[0].class, class);
        assert_eq!(s.tape().start, hunt::bred::harrowgate(class).unwrap());
        let arrival = s.run("step 10");
        assert!(
            !arrival.contains("of 4)") && !arrival.contains("the morph is hungry"),
            "{arrival}"
        );
        let tape = s.tape();
        let mut books = regions::Ledger::for_tape(&tape, &tape.world().unwrap(), false);
        let end = tape.play(&mut books, |_, _, _| {}).unwrap();
        assert_eq!(tape.matched(&end), Some(true));
        assert!(s.world().morphs[0].has);
        assert!(s.world().players[0].kit.is_graduated());
        assert_eq!(s.world().bred.first_hunt, FirstHunt::HarrowLaid);
    }
}

#[test]
fn harrowgate_hunt_stands_by_the_hunter_and_changes_nothing_else() {
    let mut camp = Session::new();
    camp.run("start harrowgate champion");
    let mut s = Session::new();
    let text = s.run("start harrowgate_hunt champion");
    assert!(!text.contains("error"), "{text}");
    let (a, b) = (camp.world(), s.world());
    assert_eq!(a.bred.first_hunt, b.bred.first_hunt);
    assert_eq!(a.harrow_witness(), b.harrow_witness());
    assert_eq!(a.harrow_plate(), b.harrow_plate());
    assert_eq!(format!("{:?}", a.bred), format!("{:?}", b.bred));
    let me = b.players[0].pos;
    assert!(b.harrow_witness().sub(me).flat_len() < sim::Fx::from_int(3));
    assert!(b.players[0].facing.x < sim::Fx::ZERO);
    assert!(s.world().morphs[0].has);
    s.run("step 70");
    let heard = s.run("obs");
    assert!(heard.contains("Over the rise"), "{heard}");
    let hunt = s.world().bred.first_hunt;
    assert_eq!(hunt, FirstHunt::HarrowLaid);
}

#[test]
fn harrowgate_hunt_is_not_in_help_and_take_is_as_in_camp() {
    let mut s = Session::new();
    s.run("start harrowgate_hunt champion");
    s.run("step 70");
    // The hunter speaks by being near; `take` is for the plate and the notch.
    assert!(s.run("take").contains("nothing_near"));
    assert!(!s.run("help").contains("harrowgate_hunt"));
}
