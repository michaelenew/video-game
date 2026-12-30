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
