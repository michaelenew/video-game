//! `do goto` judges a goal however far off it is. The reach grid was at most
//! 220 cells a side (550 m), and past that it waved the goal through
//! ("could not judge: carry on"), so a goal 600 m off behind a face was
//! walked at for minutes before `stuck`. A far goal gets coarser cells instead.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn stand(s: &mut Session, x: i32, z: i32) {
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::from_int(x).sub(o.x),
        Fx::from_int(12),
        Fx::from_int(z).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    s.stand_at(x as f32, y.to_f32_for_render(), z as f32);
    s.run("step 2");
}

#[test]
fn far_goals_behind_water_and_a_face_are_refused_at_once() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, 294, 530);
    // From this bank, the route to 300,-50 now meets deep water. The western
    // approach still tests a cliff. Both span more than 550 m on one axis.
    let before = s.world().frame;
    for (x, reason) in [(300, "deep water ("), (-200, "a face ")] {
        let r = s.run(&format!("do goto {x} -50 60s"));
        assert!(r.starts_with("error not_walkable"), "{r}");
        assert!(r.contains(reason), "{r}");
        assert!(!r.contains("woke:"), "no time spent: {r}");
        assert_eq!(s.world().frame, before, "{r}");
    }
}

#[test]
fn a_far_goal_that_can_be_walked_to_is_still_walked() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, 294, 530);
    s.run("wake -new -seen -heard");
    let r = s.run("do goto -100 0 1s");
    assert!(!r.contains("error"), "{r}");
}

#[test]
fn a_long_way_back_up_arrives_or_says_what_shuts_it() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, -81, 52);
    s.run("wake -new -seen -heard -windup -hit");
    let r = s.run("do goto -21 24 150s");
    // Looking for its steps a jump up and not 2 m (2026-12-24), it gets there; should it not,
    // it says why.
    if r.contains("woke: arrived") {
        let w = s.world();
        let y = w.players[0].pos.y.add(w.map_origin().y).to_f32_for_render();
        assert!(y > 42.0, "arrived under the ledge, at y {y}: {r}");
        return;
    }
    let why = r
        .lines()
        .find(|l| l.starts_with("woke: stuck"))
        .unwrap_or_else(|| panic!("not stuck: {}", r.lines().last().unwrap_or("")));
    // Every edge is a hold since 2026-12-23, and the climb takes it up to the
    // wreck's terrace, where it ends on having no landing left to try.
    assert!(
        why.contains("no nearer the goal") || why.contains("no way on from here"),
        "{why}"
    );
    // **Round 11**: the walker now climbs the terraces' stairs (`goto` counts
    // the climb to a goal above it, `path::PER_CLIMB`) and ends this walk on
    // the first terrace, from where the grid sees the way on: the stuck line
    // then says no more than that it is stuck. What it must not do is say
    // nothing when the grid says the goal is shut from where the walker is.
    if !why.contains("-- from here walking stops") {
        let again = s.run("do goto -21 24 1s");
        assert!(
            !again.contains("error not_walkable"),
            "the grid says shut from here, and the stuck line did not: {why} / {again}"
        );
    }
}
