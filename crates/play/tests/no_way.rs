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

#[test]
fn with_the_plate_held_and_no_way_nothing_points_the_way_back() {
    eye::set_way_marks(false);
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    s.run("start recruit_hunter champion");
    let mut away = s.world().harrow_saddle();
    away.x = away.x.add(sim::Fx::from_int(40));
    s.world_mut().players[0].pos = away;
    for yaw in (0..360).step_by(30) {
        s.run(&format!("look {yaw} 0"));
        s.run("step 30");
        let text = s.run("obs");
        assert!(!text.contains("glowing marker"), "{yaw}: {text}");
        assert!(!text.contains("a lit stake"), "{yaw}: {text}");
        assert!(!text.contains("banner"), "{yaw}: {text}");
    }
}

#[test]
fn recruit_plate_starts_with_the_plate_on_the_herds_ground() {
    eye::set_way_marks(false);
    let mut s = Session::new();
    s.set_screen(true);
    let text = s.run("start recruit_plate recruit");
    assert!(
        text.contains("the Recruit with the plate, on the herd's ground"),
        "{text}"
    );
    let w = s.world();
    assert_eq!(w.bred.first_hunt, sim::breed::world::FirstHunt::HarrowPlate);
    assert!(w.players[0].pos.x.to_f32_for_render() < -150.0);
    assert!(!s.run("help").contains("recruit_plate"));
}
