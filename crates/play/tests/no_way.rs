//! `play --way none` is the game's `--way none`: no lit stakes, no banner and
//! no way-back marks in the tester's picture, and the opening look still faces
//! the road. (Its own test binary: the switch is process-wide.)
use play::Session;

#[test]
fn no_stakes_no_banner_and_the_opening_still_faces_the_road() {
    eye::set_way_marks(false);
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    let text = s.run("start recruit_camp recruit");
    assert!(!text.contains("a lit stake"), "{text}");
    assert!(!text.contains("a tall banner"), "{text}");
    // The same opening look as with the way lit (170 degrees).
    assert!(text.contains("look 170/0"), "{text}");
    // The camp's own things stay: the captain and the veterans.
    s.run("look 316 0");
    let camp = s.run("obs");
    assert!(camp.contains("a veteran hunter"), "{camp}");
}
