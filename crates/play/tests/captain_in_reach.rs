//! **Whether the captain's gesture could have fired in the four blind walks**
//! (2027-01-02, `docs/context/first-hour/evidence-captain-round.md`). The game
//! draws it (`game::camp::captain`: a Recruit, the Harrowgate hunt laid, no
//! course standing, within 8 m); the walkers read the tester's picture
//! (`eye`), which had no such thing, so it could not be in their words whatever
//! the game drew. The conditions held from the first frame of the arrival
//! (laid, a Recruit, 115 m off), and at the board. The picture now tells it
//! while they hold.
use play::Session;

fn stand_at_the_board(s: &mut Session, away: f32) {
    let t = sim::harrow::TEACHER;
    stand_on(s, t.x - 120 + (away * 100.0) as i32, t.z);
}

fn stand_on(s: &mut Session, x: i32, z: i32) {
    let w = s.world_mut();
    let mut p = sim::V3::new(sim::arena::cm(x), sim::Fx::from_int(12), sim::arena::cm(z))
    .sub(w.map_origin());
    p.y = w.terrain().ground_under(p);
    w.players[0].pos = p;
}

#[test]
fn the_conditions_hold_from_the_arrival_and_the_tester_is_told_at_the_board() {
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    let text = s.run("start recruit_arrival recruit");
    // At the first frame: a Recruit, laid, no course, the captain 115 m off.
    let w = s.world();
    assert!(w.players[0].class == sim::Class::Recruit);
    assert!(w.bred.first_hunt == sim::breed::world::FirstHunt::HarrowLaid);
    assert!(w.standing_course().is_none());
    assert!(text.contains("the captain, who teaches"), "{text}");
    assert!(!text.contains("pointing you to the hunt"), "{text}");
    // Beside the board (5 m east of the captain, facing him): told.
    stand_at_the_board(&mut s, 5.0);
    s.run("look 180 0");
    s.run("step 5");
    let text = s.run("obs");
    assert!(text.contains("pointing you to the hunt"), "{text}");
    // Past 14 m (out of reach, 8 m) it is not told.
    stand_at_the_board(&mut s, 12.0);
    s.run("look 180 0");
    s.run("step 5");
    let text = s.run("obs");
    assert!(text.contains("the captain, who teaches"), "{text}");
    assert!(!text.contains("pointing you to the hunt"), "{text}");
}

/// **The "you died" at the captain** (walk 4, frame 26195, `take` with the bar
/// at eight tenths, no enemy near): not a death. `world::downed_by` read a rise
/// of health with a move of over a metre as being stood up again at the gate,
/// and a lesson's start (`take` at the board) does both, whole, from wherever
/// the fighter stood -- whenever the herd was still awake (it says nothing with
/// no quarry about), as it was after the fight.
#[test]
fn a_take_at_the_board_with_the_herd_awake_is_no_death() {
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    s.run("start recruit_hunt recruit");
    // Out at the herd (the walks met it near -223, 51), so that it is awake.
    stand_on(&mut s, -22300, 5100);
    s.run("step 30");
    assert!(s.world().bred.slot_of(sim::breed::homes::FIRST_HUNT).is_some());
    let full = s.world().players[0].health;
    s.world_mut().players[0].health = full * 8 / 10;
    stand_at_the_board(&mut s, 1.0);
    s.run("look 180 0");
    let text = s.run("take");
    assert!(text.contains("First cuts"), "the lesson began: {text}");
    assert!(!text.contains("you died"), "{text}");
    // Leaving it is no fall either.
    s.world_mut().players[0].health = full * 8 / 10;
    let text = s.run("take previous");
    assert!(!text.contains("you died"), "{text}");
}
