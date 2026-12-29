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
    let past = s.run("go -44.4 587.1 30s");
    // The view first: he hails after the breath, or when walked up to.
    let rested = s.run("step 200");
    let walked = s.run("go -65.2 583.4 30s");
    let seen = format!("{past}\n{rested}\n{walked}\n{}", s.run("obs"));
    assert!(seen.contains("Where's the rest of your column?"), "{seen}");
    assert!(seen.contains("before the Elementalist"), "{seen}");
    let no = s.run("take bulwark");
    assert!(no.starts_with("error"), "{no}");
    let asked = s.run("take");
    assert!(asked.contains("Become the Elementalist?"), "{asked}");
    let yes = s.run("take");
    assert!(yes.contains("you are the Elementalist now"), "{yes}");
    assert!(yes.contains("We move before dark."), "{yes}");
    let kit = s.run("kit");
    assert!(kit.contains("Elementalist"), "{kit}");
    assert!(!kit.contains("Novice"), "{kit}");
}
