//! **The top of the climb in the rig** (`start underfall top novice`): the
//! blind tester can see the rock, read what it offers, decline, and take a
//! class.

use play::Session;

#[test]
fn the_top_start_offers_a_class_and_take_takes_it() {
    let mut s = Session::new();
    let opening = s.run("start underfall top novice");
    assert!(!opening.contains("expedition"), "{opening}");
    assert!(!opening.contains("Senior hunter"), "{opening}");
    let far = s.run("obs");
    assert!(!far.contains("take <class>"), "offered from afar: {far}");
    let tape = s.tape();
    assert!(!tape.events.is_empty(), "the start is on the tape");
    let walked = s.run("go -28 567 30s");
    let offer = s.run("take");
    assert!(offer.contains("take <class>"), "{walked}\n{offer}");
    assert!(offer.contains("Elementalist"), "{offer}");
    let no = s.run("take bulwark");
    assert!(no.starts_with("error"), "{no}");
    let yes = s.run("take elementalist");
    assert!(yes.contains("you are the Elementalist now"), "{yes}");
    let kit = s.run("kit");
    assert!(kit.contains("Elementalist"), "{kit}");
    assert!(!kit.contains("Novice"), "{kit}");
}
