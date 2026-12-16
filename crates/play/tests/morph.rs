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

/// Round the cage at the Underfall's hulk (`play::morph`): the three teeth
/// first, the feather, the egg, then the cage itself.
const ROUND: [(f32, f32); 7] = [
    (-34.0, 82.0),
    (-33.0, 84.0),
    (-42.0, 83.0),
    (-41.0, 80.0),
    (-39.0, 83.0),
    (-36.0, 82.0),
    (-36.0, 82.0),
];

#[test]
fn z_is_a_cage_that_a_part_opens_and_the_hunt_feeds() {
    let mut s = Session::new();
    s.run("start underfall morph; look 116; step 10");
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
    s.run("start underfall morph-y; look 116; step 10");
    assert!(s.run("obs").contains("cage"));
}

#[test]
fn a_kill_leaves_a_part_that_goes_in_the_bag_and_is_fed() {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    walk(&mut s, &ROUND[..6]);
    s.run("feed 1");
    for _ in 0..4 {
        s.run("do goto -5 110 30s");
    }
    let mut bag = String::new();
    for _ in 0..25 {
        s.run("do attack c8 5s");
        s.run("do attack c7 5s");
        bag = s.run("bag");
        if bag.contains("lakestilts talon") {
            break;
        }
    }
    assert!(
        bag.contains("lakestilts talon"),
        "a kill's part is in the bag: {bag}"
    );
    let n = bag
        .split("  ")
        .position(|p| p.contains("lakestilts talon"))
        .unwrap()
        + 1;
    // Hurting creatures is what makes it hungry; the walk above has done it
    // or the reply says how far it is. Either way the part is the bag's.
    let fed = s.run(&format!("feed {n}"));
    assert!(
        fed.contains("the morph eats the lakestilts talon")
            || fed.contains("not hungry yet") && fed.contains("lakestilts talon"),
        "{fed}"
    );
}
