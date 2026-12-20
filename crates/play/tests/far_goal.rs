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

/// [`stand`], at a place that is not a whole number of metres.
fn stand_at_a_fraction(s: &mut Session, x: f32, z: f32) {
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::ratio((x * 100.0) as i32, 100).sub(o.x),
        Fx::from_int(12),
        Fx::ratio((z * 100.0) as i32, 100).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    s.stand_at(x, y.to_f32_for_render(), z);
    s.run("step 2");
}

#[test]
fn a_goal_580_m_off_behind_a_face_is_refused_at_once() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, 294, 530);
    let r = s.run("do goto 300 -50 60s");
    assert!(r.contains("error not_walkable"), "{r}");
    assert!(r.contains("a face"), "{r}");
    assert!(!r.contains("woke:"), "no time spent: {r}");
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
fn a_goto_that_ends_stuck_says_what_shuts_it_from_there() {
    let mut s = Session::new();
    s.run("start underfall novice");
    // **Round 10:** this began at (-81, 52), 9 m under the second terrace,
    // and the walker's way from there, to the plain and on, ended "no nearer
    // the goal". The scramble that is the way back from the plain
    // (`underfall::scramble`, at x -72 to -64) stands beside that start now
    // and the walker's way changes; it begins on the third terrace instead,
    // from where the plain and the face are the walker's way as they were.
    stand_at_a_fraction(&mut s, -31.4, 65.3);
    s.run("wake -new -seen -heard -windup -hit");
    let r = s.run("do goto -21 24 150s");
    let why = r
        .lines()
        .find(|l| l.starts_with("woke: stuck"))
        .unwrap_or_else(|| panic!("not stuck: {}", r.lines().last().unwrap_or("")));
    assert!(why.contains("no nearer the goal"), "{why}");
    assert!(why.contains("-- from here walking stops"), "{why}");
}
