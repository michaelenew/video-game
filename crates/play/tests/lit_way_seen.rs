//! The screen-only tester is shown the lit way (the stakes and the crest's
//! banner) the game draws, and the camp start opens looking along it, as the
//! game's opening look does (`game::camp::guidance::opening_yaw`). Without
//! either, a blind walk of the new beginning cannot say whether the way leads
//! anyone: the first two (2027-01-02) walked east and never saw it.
use play::Session;

#[test]
fn the_camp_start_opens_looking_along_the_lit_way_and_tells_it() {
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    let text = s.run("start recruit_camp recruit");
    assert!(text.contains("a lit stake"), "{text}");
    assert!(text.contains("a tall banner on the crest"), "{text}");
    // Facing elsewhere it is not in view (it is a thing in the world).
    let text = s.run("look 300 0");
    assert!(!text.contains("a lit stake"), "{text}");
}

#[test]
fn the_way_is_gone_once_the_crest_is_passed() {
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    let text = s.run("start recruit_hunt recruit");
    assert!(
        text.contains("a lit stake"),
        "still lit at the hunter's old spot: {text}"
    );
    let mut past = s.world().harrow_saddle();
    past.x = past.x.sub(sim::Fx::from_int(3));
    s.world_mut().players[0].pos = past;
    let text = s.run("look round");
    assert!(!text.contains("a lit stake"), "{text}");
    assert!(!text.contains("a tall banner"), "{text}");
}
