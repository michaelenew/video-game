//! `look at` a landmark by name or a place by its numbers: only a landmark
//! that has been on the screen, and no height of ground that has not.

use play::{Landmark, Session, set_test_landmarks};

fn mark(name: &'static str, x: f32, z: f32, top: f32) -> Landmark {
    Landmark {
        name,
        foot: [x, 1.0, z],
        half: 0.0,
        top,
    }
}

/// The `yaw/pitch` of a `look` reply.
fn look_of(r: &str) -> (i32, i32) {
    let w = r
        .lines()
        .find_map(|l| l.strip_prefix("look "))
        .unwrap_or_else(|| panic!("no look: {r}"));
    let (a, p) = w
        .split_whitespace()
        .next()
        .unwrap()
        .split_once('/')
        .unwrap();
    (a.parse().unwrap(), p.parse().unwrap())
}

#[test]
fn a_seen_landmark_is_looked_at_and_an_unseen_one_is_no_name() {
    let mut s = Session::new();
    s.run("start underfall champion");
    set_test_landmarks(Some(vec![
        mark("lid hole", -76.0, 164.0, 150.0),
        mark("hidden", -31.0, -200.0, 2.0),
    ]));
    s.run("look 111; step 30; obs");
    s.run("look 111 0; step 30");
    let at = s.run("look at lid hole");
    let unseen = s.run("look at hidden");
    let none = s.run("look at nothing");
    set_test_landmarks(None);
    let (_, pitch) = look_of(&at);
    // Its middle, 75 m up over its foot: the look goes up.
    assert!(pitch > 0, "{at}");
    assert_eq!(unseen.replace("hidden", "nothing"), none);
    assert!(none.contains("error no_target"), "{none}");
}

#[test]
fn a_place_by_its_numbers_is_looked_at() {
    let mut s = Session::new();
    s.run("start underfall champion");
    // Due +z of nowhere in particular: a far place never seen is looked at level.
    let r = s.run("look at 500 900");
    assert_eq!(look_of(&r).1, 0, "{r}");
    let me = s.world().players[0].pos;
    let o = s.world().map_origin();
    let x = me.x.to_f32_for_render() + o.x.to_f32_for_render();
    let z = me.z.to_f32_for_render() + o.z.to_f32_for_render();
    s.run("step 60");
    let r = s.run(&format!("look at {x:.1},{:.1}", z + 6.0));
    let (yaw, pitch) = look_of(&r);
    assert!((yaw - 90).abs() <= 2, "{r}");
    assert!(pitch < 0, "{r}");
}
