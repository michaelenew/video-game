//! The `landmarks:` line: the large things of the Underfall the walker's
//! screen shows (`aim::in_view` from the walker's own eye), and nothing that
//! is behind terrain.

use play::{Landmark, Session, set_test_landmarks};

fn start() -> Session {
    let mut s = Session::new();
    s.run("start underfall champion");
    s
}

/// The `landmarks:` line of a reply, if it has one.
fn landmarks_line(reply: &str) -> Option<&str> {
    reply.lines().find(|l| l.starts_with("landmarks:"))
}

/// Turn to `yaw` degrees and let the hand arrive, then ask what is seen.
fn look_and_observe(s: &mut Session, yaw: i32) -> String {
    s.run(&format!("look {yaw}"));
    s.run("step 30");
    s.run("obs")
}

#[test]
fn from_the_wake_spot_facing_the_fall_it_is_named() {
    let mut s = start();
    let r = look_and_observe(&mut s, 90);
    let line = landmarks_line(&r).unwrap_or_else(|| panic!("no landmarks line: {r}"));
    assert!(line.contains("waterfall d5"), "{line}");
    assert!(line.contains("waterfall d570 ahead"), "{line}");
    // Rounded to ten metres, in the words the other lines use.
    assert!(!line.contains("d567"), "{line}");
}

#[test]
fn facing_away_it_is_not_named() {
    let mut s = start();
    let r = look_and_observe(&mut s, 270);
    assert!(!r.contains("waterfall"), "{r}");
    assert!(!r.contains("landmarks:"), "{r}");
}

#[test]
fn a_thing_behind_terrain_is_not_named() {
    // The crag stands from z 600 to 640 across the walker's way; a mark
    // behind it is hidden, the same mark in front of it is not.
    let mut s = start();
    let list = vec![
        Landmark {
            name: "behind",
            foot: [-68.0, -3.0, 660.0],
            half: 0.0,
            top: 2.0,
        },
        Landmark {
            name: "front",
            foot: [-68.0, -3.0, 300.0],
            half: 0.0,
            top: 2.0,
        },
    ];
    set_test_landmarks(Some(list));
    let r = look_and_observe(&mut s, 90);
    set_test_landmarks(None);
    let line = landmarks_line(&r).unwrap_or_else(|| panic!("no landmarks line: {r}"));
    assert!(line.contains("front d"), "{line}");
    assert!(!line.contains("behind"), "{line}");
}
