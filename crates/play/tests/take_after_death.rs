//! A Novice who dies wakes a Novice (`Carry::kept_through_death`: the weapon
//! in hand, the armour on and the salves are kept): the wreck's loot is still
//! offered beside them and `take` still takes a piece. `no_kit` is for a seat
//! that is not a Novice, which is not this one.
//!
//! This test used to say the opposite (the loot not offered, `take` refused
//! `no_kit`): that pinned a bug -- the wake rebuilt the seat with no kit --
//! which the sim now fixes.

use play::Session;

#[test]
fn after_a_death_the_novice_still_takes_the_loot() {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -windup -hit -new -seen");
    // Before: standing by a piece, it is offered and taken.
    let mut r = String::new();
    for _ in 0..20 {
        r = s.run("do goto -38 31 30s");
        if r.contains("woke: arrived") || r.contains("error") {
            break;
        }
    }
    assert!(r.contains("woke: arrived"), "{r}");
    let obs = s.run("obs");
    assert!(obs.contains("(take)"), "{obs}");
    assert!(s.run("take").contains("taking the"), "take works first");
    // Die, wake, walk back to the wreck.
    s.world_mut().players[0].health = 0;
    for _ in 0..3 {
        s.run("raw - 120");
    }
    assert!(
        s.world().players[0].class == sim::Class::Recruit,
        "a Novice who dies wakes a Novice"
    );
    for _ in 0..20 {
        r = s.run("do goto -38 31 30s");
        if r.contains("woke: arrived") || r.contains("error") {
            break;
        }
    }
    let obs = s.run("obs");
    assert!(obs.contains("loot "), "the wreck is listed: {obs}");
    assert!(!obs.contains("no kit"), "{obs}");
    assert!(
        obs.contains("(take"),
        "a piece beside them is offered: {obs}"
    );
    let t = s.run("take");
    assert!(t.contains("taking the"), "{t}");
    assert!(!t.starts_with("error"), "{t}");
}
