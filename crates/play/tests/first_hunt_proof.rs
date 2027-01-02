//! A staged endpoint for the text rig. The joined tell journey starts at
//! the wake and verifies the whole tape including these two Take inputs.
use play::Session;
use sim::arena::{ArenaId, cm};
use sim::{Class, Fx, Input, V3, breed::world::FirstHunt, input::Travel};

#[test]
fn take_lifts_the_plate_and_hands_it_over_for_the_class_without_feeding_the_morph() {
    let mut session = Session::new();
    session.run("start underfall novice morph");
    session.run("step 10");
    let w = session.world_mut();
    w.morphs[0] = sim::morph_seat::MorphSeat::unformed(0);
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.players[0].class, Class::Recruit);
    w.bred.first_hunt = FirstHunt::HarrowWon;
    w.players[0].pos = w.harrow_plate().unwrap();
    let saw = session.run("obs");
    assert!(saw.contains("loose plate"), "{saw}");
    assert!(!saw.contains("hunger") && !saw.contains("grown"), "{saw}");
    let took = session.run("take");
    assert!(took.contains("lift the quarry plate"), "{took}");
    assert_eq!(session.world().bred.first_hunt, FirstHunt::HarrowPlate);
    // The road's hunter takes nothing now: the camp's five do.
    let at = session.world().harrow_witness();
    session.world_mut().players[0].pos = at;
    let road = session.run("take");
    assert!(road.contains("nothing_near"), "{road}");
    assert_eq!(session.world().bred.first_hunt, FirstHunt::HarrowPlate);
    let mark = sim::harrow::camp::hunter_of(Class::DualMage).unwrap().mark;
    let w = session.world_mut();
    let at = V3::new(cm(mark.x), Fx::from_int(1), cm(mark.z)).sub(w.map_origin());
    w.players[0].pos = at;
    let saw = session.run("step 30; obs");
    assert!(saw.contains("before the camp's Dual mage"), "{saw}");
    let handed = session.run("take");
    let class = handed.find("You become the Dual mage.").expect(&handed);
    let notch = handed.find("cuts a notch").expect(&handed);
    assert!(class < notch, "{handed}");
    assert_eq!(session.world().players[0].class, Class::DualMage);
    assert_eq!(session.world().bred.first_hunt, FirstHunt::HarrowNotched);
    assert!(session.world().morphs[0].has);
}

/// The tape of a start plays back to the same end.
fn replays(s: &Session) {
    let tape = s.tape();
    let mut books = regions::Ledger::for_tape(&tape, &tape.world().unwrap(), false);
    let end = tape.play(&mut books, |_, _, _| {}).unwrap();
    assert_eq!(tape.matched(&end), Some(true));
}

#[test]
fn recruit_hunter_is_one_take_from_the_class_and_says_so_once() {
    for class in sim::class::MOVERS {
        let mut s = Session::new();
        let slug = sim::replay::class_slug(class);
        let text = s.run(&format!("start recruit_hunter {slug}"));
        assert!(
            text.contains("started the Recruit at the hunter with the plate (frame 0)"),
            "{text}"
        );
        assert_eq!(s.world().players[0].class, Class::Recruit);
        assert_eq!(s.world().at_camp_hunter(0), Some(class));
        assert!(
            text.contains(&format!(
                "before the camp's {}: \"X  Hand over\"",
                class.name()
            )),
            "{text}"
        );
        let other = sim::class::MOVERS
            .into_iter()
            .find(|c| *c != class)
            .unwrap();
        let no = s.run(&format!("take {}", sim::replay::class_slug(other)));
        assert!(no.contains("not_offered"), "{no}");
        assert_eq!(s.world().frame, 0);
        let yes = s.run("take");
        let line = format!("You become the {}.", class.name());
        assert!(yes.contains(&line), "{yes}");
        assert_eq!(s.world().became(0), Some(class), "the same frame");
        assert!(yes.contains("cuts a notch"), "{yes}");
        // Only on the frame it happens.
        assert!(!s.run("step 30").contains("You become the"));
        replays(&s);
    }
    let mut s = Session::new();
    assert!(s.run("start recruit_hunter").starts_with("error"));
    assert!(s.run("start recruit_hunter bulwark").starts_with("error"));
}

#[test]
fn the_screen_only_tester_hands_the_plate_over_too() {
    let mut s = Session::new();
    s.set_screen(true);
    let text = s.run("start recruit_hunter reaver");
    assert!(text.contains("before the camp's Shadow Reaver"), "{text}");
    let yes = s.run("take");
    assert!(yes.contains("You become the Shadow Reaver."), "{yes}");
    assert!(yes.contains("cuts a notch"), "{yes}");
}

#[test]
fn recruit_camp_is_the_summits_arrival_with_the_spear() {
    for line in ["start recruit_camp", "start recruit_camp recruit"] {
        let mut s = Session::new();
        let text = s.run(line);
        assert!(
            text.contains("started the Recruit in camp (frame 0)"),
            "{text}"
        );
        assert_eq!(s.tape().start, sim::harrow::start::recruit_camp_start());
        assert_eq!(s.world().players[0].class, Class::Recruit);
        assert_eq!(s.world().bred.first_hunt, FirstHunt::HarrowLaid);
        assert!(!s.world().morphs[0].has);
        assert!(!text.contains("splintered boards"), "{text}");
        assert!(text.contains("held spear"), "{text}");
        // The opening look is along the lit way (the game's), not at the
        // hunters: they are told when the look comes round to them.
        s.run("look 316 0");
        let round = s.run("obs");
        assert!(round.contains("The camp's Champion stands"), "{round}");
        s.run("step 10");
        replays(&s);
    }
}

/// `go` until it says arrived, looking round when the goal is out of sight.
fn go(s: &mut Session, goal: &str) {
    let mut next = goal;
    for _ in 0..40 {
        let said = s.run(next);
        let wake = said.lines().rev().find(|l| l.starts_with("woke:"));
        match wake.unwrap_or("") {
            w if w.starts_with("woke: arrived") => return,
            w if w.starts_with("woke: unseen") => {
                s.run("look round");
                next = goal;
            }
            w if w.starts_with("woke: dead") => panic!("{said}"),
            _ => next = "go on 120s",
        }
    }
    panic!("never got to {goal}");
}

/// **The placed Recruit is the one who walked**: the whole way from the wake by
/// the public commands -- the spear, the climb, the captain, the road out of
/// camp -- ends at the roadside hunter with the same kit and the same hunt.
#[test]
fn recruit_hunt_is_what_the_whole_road_brings_to_the_hunter() {
    let mut walked = Session::new();
    walked.pilot(true);
    // Story's own start: a creature waits by the wagon, and is left there.
    walked.run("start underfall novice morph");
    walked.run("wake new=off");
    walked.run("look round");
    go(&mut walked, "go -41 32 15s");
    walked.run("raw w 10");
    let took = walked.run("take spear");
    assert!(took.contains("took the guard's spear"), "{took}");
    let wagons = walked.run("gear");
    walked.run("look round");
    go(&mut walked, "go waterfall 120s");
    let a = sim::underfall::layout::APRON;
    go(
        &mut walked,
        &format!("go {} {} 15s", a.x as f32 / 100., a.z as f32 / 100.),
    );
    let up = (0..12).any(|_| walked.run("climb course 90s").contains("out on the lid"));
    assert!(up, "the climb");
    let (x, z) = sim::underfall::camp::CAPTAIN.at;
    go(
        &mut walked,
        &format!("go {} {} 30s", x as f32 / 100., z as f32 / 100.),
    );
    let leave = sim::underfall::camp::LEAVE;
    assert!((0..90).any(|_| walked.run("step 30; obs").contains(leave)));
    walked.run("take");
    let at = sim::harrow::proof::WATCH;
    go(
        &mut walked,
        &format!("go {} {} 60s", at.x as f32 / 100., at.z as f32 / 100.),
    );

    let mut placed = Session::new();
    placed.run("start recruit_hunt");
    let (w, p) = (walked.world(), placed.world());
    for s in [w, p] {
        let gap = s.harrow_witness().sub(s.players[0].pos).flat_len();
        assert!(gap < Fx::from_int(4), "at the hunter");
    }
    assert_eq!(w.arena, p.arena);
    assert_eq!(w.players[0].class, p.players[0].class);
    assert_eq!(w.players[0].kit, p.players[0].kit);
    assert_eq!(w.players[0].health, p.players[0].health);
    assert_eq!(format!("{:?}", w.bred), format!("{:?}", p.bred));
    assert_eq!(wagons, placed.run("gear"), "the wagon's own spear");
}

#[test]
fn recruit_hunt_replays_and_the_screen_only_tester_is_told_the_spear() {
    let mut s = Session::new();
    s.set_screen(true);
    let text = s.run("start recruit_hunt recruit");
    assert!(text.contains("a guard's spear in hand (frame 1"), "{text}");
    assert!(text.contains("held a guard's spear"), "{text}");
    assert!(text.contains("look 180/0"), "{text}");
    assert!(
        !text.contains("Over the rise"),
        "no hunter says it any more: {text}"
    );
    assert!(s.run("gear").contains("a guard's spear"));
    assert!(!s.run("help").contains("recruit_hunt"));
    s.run("raw w 60");
    replays(&s);
    let back = sim::replay::Tape::from_text(&s.tape().to_text()).unwrap();
    assert_eq!(back.start.arena, Some(ArenaId::UNDERFALL));
}

#[test]
fn the_wounded_starts_are_recruit_hunt_with_part_of_the_bar_gone() {
    for (name, word, left) in [
        ("half", "half", 500),
        ("quarter", "a quarter", 250),
        ("tenth", "a tenth", 100),
    ] {
        wounded(name, word, left);
    }
}

fn wounded(name: &str, word: &str, left: i32) {
    let mut s = Session::new();
    s.set_screen(true);
    let text = s.run(&format!("start recruit_hunt_{name} recruit"));
    assert!(
        text.contains(&format!("a guard's spear in hand, at {word} health (frame")),
        "{text}"
    );
    assert!(!s.run("list").contains("recruit_hunt"));
    assert!(text.contains("look 180/0"), "{text}");
    assert!(!s.run("help").contains("recruit_hunt"));
    assert!(!s.run("score").contains(&format!("{word} health")));
    // The armed start, waited as many frames as the fall took.
    let mut whole = Session::new();
    whole.run("start recruit_hunt");
    let wait = s.world().frame - whole.world().frame;
    whole.run(&format!("step {wait}"));
    let mut w = whole.world().clone();
    let h = s.world();
    assert_eq!((w.players[0].health, h.players[0].health), (1000, left));
    assert_ne!(w.state_checksum(), h.state_checksum());
    w.players[0].health = h.players[0].health;
    // ... and the clocks that remember the last flight, which was the fall.
    let (p, q) = (&mut w.players[0], &h.players[0]);
    p.rise.lifted = q.rise.lifted;
    (p.air_frames, p.since_landed) = (q.air_frames, q.since_landed);
    assert_eq!(w.state_checksum(), h.state_checksum(), "but for the fall");
    // The fall is on the tape, so a reader of it sees the same bar.
    replays(&s);
}

/// **Felled**: stood up whole on the camp road with the spear, told why in the
/// game's own line, looking down the road back, and the animal whole again.
#[test]
fn a_recruit_felled_in_the_hunt_is_told_why_and_looks_back_down_the_road() {
    let mut s = Session::new();
    s.run("start recruit_hunt_half");
    let kind = sim::breed::homes::FIRST_HUNT;
    let mut fell = String::new();
    for _ in 0..1000 {
        // Walk up to it and stand there, never answering.
        let w = s.world();
        let near = w.bred.slot_of(kind).is_some_and(|i| {
            let gap = w.bred.live[i].pos().sub(w.players[0].pos).flat_len();
            gap < Fx::from_int(4)
        });
        let keys = if near { "step 10" } else { "raw w 10" };
        let look = s.run("look at b65");
        let look = if look.starts_with("error") {
            "look 180 0; "
        } else {
            ""
        };
        let said = s.run(&format!("{look}{keys}"));
        if said.contains("you stand up on the camp road") {
            fell = said;
            break;
        }
    }
    assert!(fell.contains("you died"), "{fell}");
    assert!(fell.contains("then strike while it is spent"), "{fell}");
    let w = s.world();
    assert_eq!(w.players[0].health, 1000);
    assert_eq!(w.players[0].class, Class::Recruit);
    assert!(w.players[0].kit.weapon().is_some());
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
    let me = w.players[0].pos.add(w.map_origin());
    let road = sim::harrow::ARRIVAL;
    let gap = V3::new(cm(road.x), me.y, cm(road.z)).sub(me).flat_len();
    assert!(gap < Fx::from_int(8), "on the road: {gap:?}");
    let obs = s.run("step 5; obs");
    assert!(
        obs.contains(" look 15") || obs.contains(" look 16"),
        "{obs}"
    );
    if let Some(i) = s.world().bred.slot_of(kind) {
        let full = sim::breed::world::health_of(kind);
        assert_eq!(i32::from(s.world().bred.live[i].health), full);
    }
}

#[test]
fn recruit_hunt_bare_looks_over_the_rise_from_the_roadside_hunters_feet() {
    let mut s = Session::new();
    let text = s.run("start recruit_hunt_bare recruit");
    assert!(
        text.contains("started the Recruit at the roadside hunter, bare-handed (frame 0)"),
        "{text}"
    );
    assert!(text.contains("held bare hands"), "{text}");
    let w = s.world();
    assert_eq!(w.players[0].class, Class::Recruit);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
    let gap = w.harrow_witness().sub(w.players[0].pos).flat_len();
    assert!(gap < Fx::from_int(3));
    assert!(text.contains("look 180/0"), "{text}");
    assert!(
        !text.contains("Over the rise"),
        "no hunter says it any more: {text}"
    );
    assert!(!s.run("help").contains("recruit_hunt"));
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
    assert!(text.contains("look 180/0"), "over the rise: {text}");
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
    assert!(!heard.contains("Over the rise"), "{heard}");
    let hunt = s.world().bred.first_hunt;
    assert_eq!(hunt, FirstHunt::HarrowLaid);
}

#[test]
fn harrowgate_hunt_is_not_in_help_and_take_is_as_in_camp() {
    let mut s = Session::new();
    s.run("start harrowgate_hunt champion");
    s.run("step 70");
    // The hunter speaks by being near; `take` is for the plate where it lies.
    assert!(s.run("take").contains("nothing_near"));
    assert!(!s.run("help").contains("harrowgate_hunt"));
}
