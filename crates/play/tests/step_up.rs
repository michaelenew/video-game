//! **The two camps in the rig**: at the top of the climb (`start underfall top
//! novice`) the blind tester sees the people, hears the captain out and leaves
//! with him, a Recruit still; in Harrowgate a camp hunter takes the plate, and
//! that is the class (2027-01-02). Then the lessons a class is given.

use play::Session;

#[test]
fn the_top_start_hears_the_captain_out_and_leaves_as_a_recruit() {
    let mut s = Session::new();
    let opening = s.run("start underfall top novice");
    assert!(!opening.contains("expedition"), "{opening}");
    assert!(
        !opening.contains(sim::underfall::orders::SPEAKER),
        "{opening}"
    );
    let leave = sim::underfall::camp::LEAVE;
    assert!(!s.run("obs").contains(leave));
    let tape = s.tape();
    assert!(!tape.events.is_empty(), "the start is on the tape");
    // Sight of a distant animal can interrupt the approach.
    let mut past = s.run("go -49.7 574.5 30s");
    if !past.contains("says Relief captain") {
        past.push_str(&s.run("go -49.7 574.5 30s"));
    }
    // No choice at a hunter of the summit, and no leaving before he is done.
    let early = s.run("take");
    assert!(early.starts_with("error"), "{early}");
    assert!(!s.run("obs").contains(leave));
    let rested = s.run("step 1200");
    let seen = format!("{past}\n{rested}\n{}", s.run("obs"));
    assert!(seen.contains("Where's the rest of your column?"), "{seen}");
    let report = seen.find("Recruit: \"Maren was bleeding").expect(&seen);
    let dispatch = seen.find("Relief captain: \"Rope crew").expect(&seen);
    assert!(report < dispatch, "{seen}");
    assert!(seen.contains(leave), "{seen}");
    assert!(!seen.contains("Become the"), "{seen}");
    let went = s.run("take");
    assert!(went.contains("reaches Harrowgate"), "{went}");
    assert_eq!(s.world().arena, sim::arena::ArenaId::YARD);
    assert_eq!(s.world().players[0].class, sim::Class::Recruit);
    assert!(s.world().harrow_hunt_laid());
    assert!(s.world().standing_course().is_none());
    // The first crossing stands on the east rise, far from the camp's
    // people: what follows is the camp itself, from the bend where the hunt
    // road begins (`start recruit_camp`).
    let rise = s.run("obs");
    assert!(
        !rise.contains("loot ") && !rise.contains("wreck the"),
        "the wreck is two days behind: {rise}"
    );
    let mut s = Session::new();
    s.run("start recruit_camp");
    // The bend's opening look is along the lit way; the camp's people are told when the look
    // comes round to them.
    s.run("look 316 0");
    s.run("step 20");
    let sight = s.run("obs");
    assert!(sight.contains("The camp's Champion stands"), "{sight}");
    // The captain has a course for a Recruit: `first_cuts`, from the teacher's
    // mark (the captain stands beside it, 3 m south of the time board).
    assert!(sight.contains("Training teacher"), "{sight}");
    let walk = s.run("go -27.5 -6 30s");
    assert!(walk.contains("offers a practice course"), "{walk}");
    let begun = s.run("take");
    let course = s.world().standing_course().expect("the course stands");
    assert_eq!(course.course.slug, "first_cuts", "{begun}");
    let mut s = Session::new();
    s.run("start recruit_camp");
    // A hunter's mark without the plate offers nothing.
    let bare = s.run("go -55.5 0 30s; take");
    assert!(
        bare.contains("nothing_near") && !bare.contains("plate"),
        "{bare}"
    );
    assert_eq!(s.world().players[0].class, sim::Class::Recruit);
}

#[test]
fn the_class_taken_at_a_camp_hunter_is_given_its_lessons() {
    let mut s = Session::new();
    s.run("start recruit_hunter elementalist");
    let yes = s.run("take");
    assert!(yes.contains("You become the Elementalist."), "{yes}");
    let kit = s.run("kit");
    assert!(kit.contains("Elementalist"), "{kit}");
    assert!(!kit.contains("Novice"), "{kit}");
    let sight = s.run("obs");
    assert!(sight.contains("Training teacher"), "{sight}");
    // The flash holds the hands for its first second.
    s.run("step 90");
    let walk = s.run("go -27.5 -6 30s");
    let obs = s.run("obs");
    assert!(obs.contains("offers a practice course"), "{walk}\n{obs}");
    let lesson = s.run("take");
    assert!(s.world().standing_course().is_some(), "{lesson}");
    s.run("take again");
    assert!(s.world().standing_course().is_some());
    s.run("take previous");
    assert!(s.world().standing_course().is_none());
    assert!(s.world().harrow_hunt_laid());
}

#[test]
fn the_reaver_can_see_the_offer_and_walk_back_through_lessons_to_camp() {
    let mut s = Session::new();
    let opening = s.run("start harrowgate reaver");
    // The opening look is along the lit way (the game's), so look round to see the teacher.
    s.run("look round");
    assert!(!opening.contains("offers a practice course"), "{opening}");
    let then = s.world().frame;
    let far = s.run("use");
    assert!(far.contains("nothing to use within reach"), "{far}");
    assert_eq!(s.world().frame, then);

    let offer = s.run("go -27.5 -8.5");
    assert!(offer.contains("offers a practice course"), "{offer}");
    assert!(offer.contains("`take` or `use`"), "{offer}");
    assert!(!offer.contains("view: nothing"), "{offer}");
    let first = s.run("use");
    assert!(
        first.contains("The cut") && first.contains("woke: time"),
        "{first}"
    );
    assert!(!first.contains("offers a practice course"), "{first}");
    assert!(
        first.contains("`take previous` to return to camp"),
        "{first}"
    );

    let next = s.run("take");
    assert!(next.contains("The blades"), "{next}");
    assert!(
        next.contains("`take previous` 2 times to return to camp"),
        "{next}"
    );
    let frame = s.world().frame;
    let hint = s.run("take leave");
    assert!(hint.contains("`take previous` 2 times"), "{hint}");
    assert_eq!(s.world().frame, frame);
    let back = s.run("use previous");
    assert!(back.contains("The cut"), "{back}");
    assert_eq!(s.world().frame, frame + 1);

    // West through the fence opening. Walking away leaves the hunt paused.
    let crossed = s.run("look 180 0; raw w 140");
    assert!(crossed.contains("Still in practice"), "{crossed}");
    assert!(!crossed.contains("Cut each target"), "{crossed}");
    let quiet = s.run("step 1");
    assert!(
        !quiet.contains("practice") && !quiet.contains("take previous"),
        "{quiet}"
    );
    assert!(s.run("obs").contains("return to camp"));
    let left = s.run("take leave");
    // Back at the camp the look is along the lit way again (the game's), so
    // the board is told when the look comes round to it.
    s.run("look 317 0");
    s.run("step 40");
    let seen = format!("{left}\n{}", s.run("obs"));
    assert!(seen.contains("Training teacher"), "{seen}");
    assert!(!left.contains("take previous"), "{left}");
    assert!(s.world().standing_course().is_none());
    assert!(s.world().bred.on);

    let tape = s.tape();
    let mut books = regions::Ledger::for_tape(&tape, &tape.world().unwrap(), false);
    let end = tape.play(&mut books, |_, _, _| {}).unwrap();
    assert_eq!(tape.matched(&end), Some(true));
}

#[test]
fn the_practice_board_distinguishes_a_miss_a_knock_and_a_counted_blow() {
    let mut s = Session::new();
    s.run("start harrowgate champion");
    s.run("look round");
    s.run("go -27.5 -8.5");
    let trial = s.run("use; take; take; take; take; look 0 0; step 30");
    assert!(
        trial.contains("c0 target") && trial.contains("left button lit"),
        "{trial}"
    );
    assert!(!trial.contains("gnat"), "{trial}");

    let miss = s.run("raw mmb 1; step 65");
    assert!(!miss.contains("rocks on its pin"), "{miss}");
    s.run("raw w 37; step 20");
    let knock = s.run("raw mmb 1; step 65");
    assert_eq!(
        knock.matches("c0 target rocks on its pin").count(),
        1,
        "{knock}"
    );
    assert_eq!(s.world().critters[0].health, 3);
    let cut = s.run("raw lmb 1; step 30");
    assert!(!cut.contains("rocks on its pin"), "{cut}");
    assert!(cut.contains("you hit c0 target"), "{cut}");
    assert_eq!(s.world().critters[0].health, 2);
}
