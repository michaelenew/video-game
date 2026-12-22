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
    // The builder's hill stands on the west shore from z 320 to 440
    // (`layout::hill`, round 12; round 9 had it at z 180 to 305, and it stood
    // by the fall before), across the walker's line to a mark at (-178, 427):
    // a mark behind it is hidden, the same kind of mark before it is not.
    let mut s = start();
    let list = vec![
        Landmark {
            name: "behind",
            foot: [-178.0, 1.0, 427.0],
            half: 0.0,
            top: 2.0,
        },
        Landmark {
            name: "front",
            foot: [-76.0, 1.0, 164.0],
            half: 0.0,
            top: 2.0,
        },
    ];
    set_test_landmarks(Some(list));
    let r = look_and_observe(&mut s, 111);
    set_test_landmarks(None);
    let line = landmarks_line(&r).unwrap_or_else(|| panic!("no landmarks line: {r}"));
    assert!(line.contains("front d"), "{line}");
    assert!(!line.contains("behind"), "{line}");
}

/// A session started the way `rig/play-mcp.py` starts it (`--sight both`:
/// picture and scene words) still gets the line: a person recognises a
/// waterfall in the picture, and the line says it in words.
fn start_both() -> (Session, Scratch) {
    let mut s = Session::new();
    // A picture session writes a picture at every look: into a directory of
    // its own, gone when the test is, never into the crate's `shots/`.
    let scratch = Scratch::new();
    s.set_shots(&scratch.0);
    s.set_picture(true);
    s.set_scene_words(true);
    s.run("start underfall champion");
    (s, scratch)
}

/// A directory under the system's temp one, removed on drop.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Scratch {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Scratch(std::env::temp_dir().join(format!("play-landmarks-{}-{n}", std::process::id())))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_picture_session_gets_the_line_when_one_is_on_screen() {
    let (mut s, _shots) = start_both();
    let r = look_and_observe(&mut s, 90);
    let line = landmarks_line(&r).unwrap_or_else(|| panic!("no landmarks line: {r}"));
    assert!(line.contains("waterfall d570 ahead"), "{line}");
}

#[test]
fn a_picture_session_hears_nothing_of_one_off_screen_or_behind_terrain() {
    let (mut s, _shots) = start_both();
    let r = look_and_observe(&mut s, 270);
    assert!(!r.contains("landmarks:"), "{r}");
    let (mut s, _shots) = start_both();
    set_test_landmarks(Some(vec![Landmark {
        name: "behind",
        foot: [-177.0, -3.0, 478.0],
        half: 0.0,
        top: 2.0,
    }]));
    let r = look_and_observe(&mut s, 90);
    set_test_landmarks(None);
    assert!(!r.contains("behind"), "{r}");
}

/// **Which one a name came to**: with several of a name, `go`/`climb` say
/// which, how far and which way -- of the ones the walker has seen, and nothing
/// said of one it has not.
#[test]
fn a_shared_name_says_which_one_it_went_to() {
    let mut s = start();
    let list = vec![
        Landmark {
            name: "crag",
            foot: [-76.0, 1.0, 164.0],
            half: 0.0,
            top: 2.0,
        },
        Landmark {
            name: "crag",
            foot: [-31.0, 1.0, 20.0],
            half: 0.0,
            top: 2.0,
        },
    ];
    set_test_landmarks(Some(list));
    // Looking at the far one only: the near one is behind the walker.
    look_and_observe(&mut s, 111);
    let r = s.run("go crag 2s");
    set_test_landmarks(None);
    let said = r
        .lines()
        .find(|l| l.starts_with("going to crag: the one you saw "))
        .unwrap_or_else(|| panic!("no word on which crag: {r}"));
    assert!(said.contains(" m "), "{said}");
    // Only one crag has been seen, so the reply names no count and no unseen one.
    for hidden in [
        "on the map",
        "has not been on your screen",
        "nearer one",
        " of 2",
    ] {
        assert!(!said.contains(hidden), "leaks `{hidden}`: {said}");
    }
    assert!(
        !r.contains("on the map") && !r.contains("nearer one"),
        "{r}"
    );
}

/// Two crags really seen and a third, nearer than either, never seen: the name
/// comes to the nearest seen one, with no word of the third or of how many.
#[test]
fn several_seen_of_a_name_go_to_the_nearest_of_them() {
    let mut s = start();
    let crag = |x: f32, z: f32| Landmark {
        name: "crag",
        foot: [x, 1.0, z],
        half: 0.0,
        top: 2.0,
    };
    let me = s.world().players[0].pos;
    let o = s.world().map_origin();
    let mx = me.x.to_f32_for_render() + o.x.to_f32_for_render();
    let mz = me.z.to_f32_for_render() + o.z.to_f32_for_render();
    // Behind the walker's look (yaw 111), and close: never on its screen.
    let hidden = crag(mx + 8.0, mz - 20.0);
    set_test_landmarks(Some(vec![crag(-76.0, 164.0), crag(-90.0, 190.0), hidden]));
    let seen = look_and_observe(&mut s, 111);
    let r = s.run("go crag 2s");
    set_test_landmarks(None);
    let line = landmarks_line(&seen).unwrap_or_else(|| panic!("no landmarks line: {seen}"));
    assert_eq!(line.matches("crag d").count(), 2, "both seen: {line}");
    let said = r
        .lines()
        .find(|l| l.starts_with("going to crag: the nearest you have seen, "))
        .unwrap_or_else(|| panic!("no word on which crag: {r}"));
    let far = |x: f32, z: f32| (x - mx).hypot(z - mz);
    let metres: f32 = said
        .split(", ")
        .nth(1)
        .and_then(|w| w.split(' ').find_map(|n| n.parse().ok()))
        .unwrap_or_else(|| panic!("no distance: {said}"));
    let near = far(-76.0, 164.0).min(far(-90.0, 190.0));
    let other = far(-76.0, 164.0).max(far(-90.0, 190.0));
    assert!(
        (metres - near).abs() < (metres - other).abs(),
        "{said}: nearest seen is {near:.0} m, the other {other:.0} m"
    );
    assert!((metres - far(mx + 8.0, mz - 20.0)).abs() > 20.0, "{said}");
    for leak in ["on the map", "has not been", "nearer one", " of 2", " of 3"] {
        assert!(!r.contains(leak), "leaks `{leak}`: {r}");
    }
}
