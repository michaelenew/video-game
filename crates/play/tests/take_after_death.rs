//! A Novice who dies wakes with no kit (the world rebuilds the seat and only
//! the first frame sends the Novice's word): a piece listed beside it is not
//! one `take` will take, and the tool must not say it is.

use play::Session;

#[test]
fn after_a_death_the_loot_is_not_offered_and_take_says_why() {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -windup -hit -new -seen");
    // Before: standing by a piece, it is offered and taken.
    let mut r = String::new();
    for _ in 0..20 {
        r = s.run("do goto -29 92 30s");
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
    for _ in 0..20 {
        r = s.run("do goto -29 92 30s");
        if r.contains("woke: arrived") || r.contains("error") {
            break;
        }
    }
    let obs = s.run("obs");
    assert!(obs.contains("loot "), "the wreck is listed: {obs}");
    assert!(
        !obs.contains("(take"),
        "nothing is offered that cannot be taken: {obs}"
    );
    assert!(obs.contains("no kit"), "{obs}");
    let t = s.run("take");
    assert!(t.starts_with("error no_kit"), "{t}");
}
