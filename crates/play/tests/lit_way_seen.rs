//! With `--way stakes` (the default is none, as the game's), the screen-only tester is shown the lit way (the stakes and the crest's
//! banner) the game draws, and the camp start opens looking along it, as the
//! game's opening look does (`game::camp::guidance::opening_yaw`). Without
//! either, a blind walk of the new beginning cannot say whether the way leads
//! anyone: the first two (2027-01-02) walked east and never saw it.
use play::Session;

fn lit() {
    eye::set_way_marks(true);
}

#[test]
fn the_camp_start_opens_looking_along_the_lit_way_and_tells_it() {
    lit();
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
    lit();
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

#[test]
fn with_the_plate_held_the_way_back_ends_in_a_banner_over_the_hunters() {
    lit();
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    s.run("start recruit_hunter champion");
    // Away from the hunters, plate in hand.
    // Out on the road, just camp-side of the crest, plate in hand.
    let mut away = s.world().harrow_saddle();
    away.x = away.x.add(sim::Fx::from_int(70));
    s.world_mut().players[0].pos = away;
    let hunters = s.world().harrow_way_back(0).expect("the way back is lit");
    // Facing the first light (the road winds; the hunters may be off the look).
    let first = s.world().harrow_hunt_way(0).into_iter().flatten().next();
    let d = first.unwrap_or(hunters).sub(away);
    let yaw =
        d.z.to_f32_for_render()
            .atan2(d.x.to_f32_for_render())
            .to_degrees()
            .rem_euclid(360.0);
    s.run(&format!("look {yaw:.0} 0"));
    s.run("step 40");
    let text = s.run("obs");
    assert!(text.contains("a lit stake"), "{text}");
    // And close to the camp, looking at where the way ends, the banner is
    // over the hunters (far off, the camp's own rise may stand in front).
    let mut near = hunters;
    near.x = near.x.add(sim::Fx::from_int(25));
    s.world_mut().players[0].pos = near;
    s.run("look 180 0");
    s.run("step 40");
    let text = s.run("obs");
    assert!(
        text.contains("a tall banner over the camp's hunters"),
        "{text}"
    );
}

#[test]
fn the_east_arrival_opens_looking_down_over_the_camp_as_the_game_does() {
    lit();
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    let text = s.run("start recruit_arrival recruit");
    // West, 0.22 rad (12.6 degrees) down, as `guidance::opening_yaw` and `RISE_PITCH`.
    assert!(text.contains("look 177/-13"), "{text}");
    // The camp's figures are in the first view, far enough to be figures, not props.
    assert!(text.contains("the captain, who teaches"), "{text}");
    assert!(
        text.contains("a hunter in a cloak and scarf standing still"),
        "{text}"
    );
    assert!(!text.contains("a long bright sword"), "{text}");
}
