//! There is no egg for the morph in Play (the owner, 2026-12-28: "remove the
//! egg prose from the game"): a part named `egg` is nothing it carries, and a
//! feeding is always eaten (`MorphFight` 0), a trophy before anything else.

use play::Session;

#[test]
fn a_trophy_is_eaten_at_once_and_again_and_no_egg_is_in_the_pack() {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    let mut said = String::new();
    for (x, z) in [(-34.0, 82.0), (-33.0, 84.0), (-42.0, 83.0)] {
        for _ in 0..8 {
            said = s.run(&format!("do goto {x} {z}"));
        }
    }
    let _ = said;
    let bag = s.run("bag");
    assert!(!bag.to_lowercase().contains("egg"), "{bag}");
    let first = s.run("feed 1");
    assert!(first.contains("The morph "), "{first}");
    assert!(!first.to_lowercase().contains("egg"), "{first}");
    let second = s.run("feed 1");
    assert!(
        second.contains("The morph ") && !second.contains("not hungry"),
        "every feeding counts: {second}"
    );
    assert!(s.run("morph").contains("2 meals"));
    let none = s.run("feed egg");
    assert!(none.starts_with("error no_item"), "{none}");
}
