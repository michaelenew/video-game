//! **The camp at the top of the climb in the rig** (`start underfall top
//! novice`): the blind tester sees the people, walks up to a hunter, is asked
//! once, may walk away, and takes a class.

use play::Session;

#[test]
fn the_top_start_reaches_a_hunter_and_take_twice_takes_the_class() {
    let mut s = Session::new();
    let opening = s.run("start underfall top novice");
    assert!(!opening.contains("expedition"), "{opening}");
    assert!(
        !opening.contains(sim::underfall::orders::SPEAKER),
        "{opening}"
    );
    let far = s.run("obs");
    assert!(
        !far.contains("`take` to choose"),
        "offered from afar: {far}"
    );
    let tape = s.tape();
    assert!(!tape.events.is_empty(), "the start is on the tape");
    // The captain first, who is in the way, then the Elementalist.
    // Sight of a distant animal can interrupt the approach.
    let mut past = s.run("go -49.7 574.5 30s");
    if !past.contains("says Relief captain") {
        past.push_str(&s.run("go -49.7 574.5 30s"));
    }
    // The view first: he hails after the breath, or when walked up to.
    let rested = s.run("step 800");
    let walked = s.run("go -63 582 30s");
    let seen = format!("{past}\n{rested}\n{walked}\n{}", s.run("obs"));
    assert!(seen.contains("Where's the rest of your column?"), "{seen}");
    let report = seen.find("Recruit: \"Maren was bleeding").expect(&seen);
    let dispatch = seen.find("Relief captain: \"Rope crew").expect(&seen);
    assert!(report < dispatch, "{seen}");
    assert!(seen.contains("before the Elementalist"), "{seen}");
    let no = s.run("take bulwark");
    assert!(no.starts_with("error"), "{no}");
    let asked = s.run("take");
    assert!(asked.contains("Become the Elementalist?"), "{asked}");
    let yes = s.run("take");
    assert!(yes.contains("you are the Elementalist now"), "{yes}");
    assert!(yes.contains("We move before dark."), "{yes}");
    assert!(yes.contains("Harrowgate"), "{yes}");
    assert!(s.world().harrow_hunt_laid());
    assert!(s.world().standing_course().is_none());
    let kit = s.run("kit");
    assert!(kit.contains("Elementalist"), "{kit}");
    assert!(!kit.contains("Novice"), "{kit}");
    let sight = s.run("obs");
    assert!(sight.contains("Training teacher"), "{sight}");
    let walk = s.run("go -27.5 -8.5 30s");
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
    assert!(!opening.contains("offers a practice course"), "{opening}");
    let far = s.run("use");
    assert!(far.contains("nothing to use within reach"), "{far}");
    assert_eq!(s.world().frame, 0);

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
    assert!(left.contains("Training teacher"), "{left}");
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
