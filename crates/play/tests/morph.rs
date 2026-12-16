//! Systems morph cuts X and Y, played through the rig: the morph is found in
//! the wreck, it is fed once, and then refused until its rule is met.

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
fn x_eats_by_the_clock() {
    let mut s = Session::new();
    s.run("start underfall morph-x; look 270; step 10");
    let obs = s.run("obs");
    assert!(obs.contains("limp blob"), "found in the wreck: {obs}");
    assert!(!obs.contains("\nmorph "), "not at heel yet: {obs}");
    walk(&mut s, &ROUND);
    let obs = s.run("obs");
    assert!(obs.contains("nosing at your pack"), "it asks: {obs}");
    assert!(s.run("feed 1").contains("the morph eats"));
    let obs = s.run("obs");
    assert!(obs.contains("not looking at your pack"), "{obs}");
    for _ in 0..4 {
        assert!(
            s.run("feed 1").contains("turns its head"),
            "spam is refused"
        );
    }
    s.run("step 1800");
    assert!(s.run("feed 1").contains("the morph eats"), "later, it eats");
}

#[test]
fn y_is_a_cage_that_a_part_opens_and_blood_feeds() {
    let mut s = Session::new();
    s.run("start underfall morph-y; look 270; step 10");
    let obs = s.run("obs");
    assert!(obs.contains("part "), "parts in the wreck: {obs}");
    walk(&mut s, &ROUND);
    let obs = s.run("obs");
    assert!(obs.contains("rattling"), "the cage answers a part: {obs}");
    let fed = s.run("feed 1");
    assert!(fed.contains("The bars give way"), "{fed}");
    assert!(fed.contains("sharper"), "a tooth lends an edge: {fed}");
    assert!(s.run("morph").contains("1 meals"));
    s.run("step 7200");
    assert!(
        s.run("feed 1").contains("sniffs"),
        "waiting is not what it wants"
    );
}
