//! Systems morph cut Z, played through the rig: the morph is caged in the
//! wreck, a part frees it, and it is refused until the hunt -- and says so.

use play::Session;

/// Walk to each place in turn (a pickup wakes a `goto`, so ask again).
fn walk(s: &mut Session, to: &[(f32, f32)]) {
    for (x, z) in to {
        for _ in 0..3 {
            s.run(&format!("do goto {x} {z}"));
        }
    }
}

const ROUND: [(f32, f32); 7] = [
    (-24.0, 6.8),
    (-27.0, 3.8),
    (-35.0, 4.8),
    (-25.0, -3.2),
    (-36.0, -2.2),
    (-30.0, 1.8),
    (-30.0, 1.8),
];

#[test]
fn z_is_a_cage_that_a_part_opens_and_the_hunt_feeds() {
    let mut s = Session::new();
    s.run("start underfall morph; look 270; step 10");
    let obs = s.run("obs");
    assert!(obs.contains("part "), "parts in the wreck: {obs}");
    walk(&mut s, &ROUND);
    let obs = s.run("obs");
    assert!(obs.contains("rattling"), "the cage answers a part: {obs}");
    let fed = s.run("feed 1");
    assert!(fed.contains("The bars give way"), "{fed}");
    assert!(fed.contains("sharper"), "a tooth lends an edge: {fed}");
    assert!(s.run("morph").contains("1 meals"));
    let obs = s.run("obs");
    assert!(obs.contains("hunger 0 of 4"), "it reads sated: {obs}");
    s.run("step 7200");
    let no = s.run("feed 1");
    assert!(no.contains("not hungry yet"), "says which refusal: {no}");
    assert!(no.contains("hunger 0 of 4"), "and how far: {no}");
    assert!(
        s.run("obs").contains("hunger 0 of 4"),
        "waiting raises nothing"
    );
}

#[test]
fn the_old_name_is_the_same_thing() {
    let mut s = Session::new();
    s.run("start underfall morph-y; look 270; step 10");
    assert!(s.run("obs").contains("cage"));
}
