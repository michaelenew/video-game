//! `feed` reaches only as far as the sim's own `morph_reach`; out of it the
//! refusal says how far the cage is, and within 30 m of the cage `feed` walks
//! there first, as `take` goes to a part.

use play::Session;

/// A morph session that carries a part, standing 17 m or so from the cage.
fn carrying() -> Session {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    for _ in 0..3 {
        s.run("do goto -30 66");
    }
    s.run("take tooth");
    assert!(s.run("bag").contains("1)"), "{}", s.run("bag"));
    s
}

#[test]
fn the_help_says_how_near_the_cage_feed_reaches() {
    let mut s = Session::new();
    s.run("start underfall morph champion");
    let help = s.run("help");
    let reach = sim::tuning::morph_reach().to_f32_for_render();
    assert!(
        help.contains(&format!("within {reach:.0} m of the cage")),
        "{help}"
    );
}

#[test]
fn feed_far_from_the_cage_says_how_far_and_how_near() {
    let mut s = carrying();
    // Back up the slope, more than `feed` will walk for.
    for _ in 0..10 {
        s.run("do goto -10 40");
    }
    let said = s.run("feed 1");
    assert!(said.contains("m off, and feed reaches"), "{said}");
    assert!(said.contains("the cage is 3"), "{said}");
}

#[test]
fn feed_within_30_m_of_the_cage_walks_there_and_feeds() {
    let mut s = carrying();
    // The tooth was picked up beside the cage: step back out of reach.
    for _ in 0..6 {
        s.run("do goto -21 24");
    }
    let said = s.run("feed 1");
    assert!(said.contains("going to the cage"), "{said}");
    assert!(said.contains("the morph eats"), "{said}");
    assert!(!s.run("bag").contains("hornback horn"), "{}", s.run("bag"));
}
