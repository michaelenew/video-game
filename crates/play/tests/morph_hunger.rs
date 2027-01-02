//! The morph's hunger rule, when the Oven's `MorphFight` is turned up from
//! the shipped 0 (where every feeding counts, `morph.rs`): it eats again only
//! after the hunt. Its own file: the knob is the process's, and every test
//! here sets it to the same value.

use play::Session;
use sim::oven::{Scalar, set_scalar};

fn walk(s: &mut Session, to: &[(f32, f32)]) {
    for (x, z) in to {
        for _ in 0..8 {
            s.run(&format!("do goto {x} {z}"));
        }
    }
}

/// The three teeth, the feather and the chitin.
const ROUND: [(f32, f32); 6] = [
    (-34.0, 82.0),
    (-33.0, 84.0),
    (-42.0, 83.0),
    (-41.0, 80.0),
    (-39.0, 83.0),
    (-36.0, 82.0),
];

#[test]
fn a_part_is_eaten_then_refused_until_the_hunt_and_it_says_so() {
    set_scalar(Scalar::MorphFight, 30);
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall morph; look 116; step 10");
    let obs = s.run("obs");
    assert!(obs.contains("part "), "parts in the wreck: {obs}");
    walk(&mut s, &ROUND);
    let fed = s.run("feed 1");
    assert!(fed.contains("cut deeper"), "a tooth lends an edge: {fed}");
    assert!(s.run("morph").contains("1 meals"));
    let obs = s.run("obs");
    assert!(obs.contains("sated (0 of 4)"), "it reads sated: {obs}");
    s.run("step 7200");
    let no = s.run("feed 1");
    assert!(no.contains("not hungry yet"), "says which refusal: {no}");
    assert!(no.contains("hunger 0 of 4"), "and how far: {no}");
    assert!(
        s.run("obs").contains("sated (0 of 4)"),
        "waiting raises nothing"
    );
}

/// Cut H, then M: a whole fight with the herd is not a meal every ten
/// seconds -- the first meal and at most one more.
#[test]
fn a_herd_fight_is_a_meal_or_so_not_one_every_ten_seconds() {
    set_scalar(Scalar::MorphFight, 30);
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall morph champion; look 116; step 10");
    walk(&mut s, &ROUND);
    s.run("feed tooth");
    for _ in 0..4 {
        s.run("do goto -5 110 30s");
    }
    for _ in 0..30 {
        s.run("do attack c8 5s");
        s.run("do attack c7 5s");
        s.run("feed tooth");
        s.run("feed horn");
        s.run("feed feather");
        s.run("feed talon");
    }
    let morph = s.run("morph");
    let meals: u32 = morph
        .split("morph: ")
        .nth(1)
        .and_then(|r| r.split(" meals").next())
        .and_then(|r| r.rsplit(", ").next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap();
    assert!((1..=2).contains(&meals), "{morph}");
}

#[test]
fn obs_shows_the_hunger_word_and_step_of_a_free_morph() {
    set_scalar(Scalar::MorphFight, 30);
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall morph; look 116; step 10");
    walk(&mut s, &ROUND);
    assert!(s.run("feed 1").contains("The morph"));
    let obs = s.run("obs");
    let line = obs
        .lines()
        .find(|l| l.starts_with("morph d"))
        .unwrap_or_else(|| panic!("a morph line in obs: {obs}"));
    assert!(line.contains("sated (0 of 4)"), "{line}");
}
