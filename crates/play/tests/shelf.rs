//! **`start shelf <class>`**: the Underfall with the Shelf's lures, the fighter
//! standing on the roof at the climb-out, looking west.

use play::Session;

#[test]
fn the_shelf_starts_on_the_roof_facing_west() {
    let mut s = Session::new();
    let said = s.run("start shelf champion");
    assert!(said.contains("started place shelf"), "{said}");
    assert!(s.run("list").contains("start shelf"));
    let w = s.world();
    let o = w.map_origin();
    let p = w.players[0].pos.add(o);
    let m = |v: sim::fixed::Fx| v.raw() as f32 / 65536.0;
    assert!((m(p.x) + 24.0).abs() < 0.1 && (m(p.z) - 574.0).abs() < 0.1);
    assert!((m(p.y) - 190.0).abs() < 0.1, "{}", m(p.y));
    assert!(w.players[0].facing.x.raw() < 0 && w.players[0].facing.z.raw() == 0);
    s.run("step 2s");
    let y = m(s.world().players[0].pos.add(s.world().map_origin()).y);
    assert!((y - 190.0).abs() < 1.0, "fell to {y}");
}

/// A reply's `round` line for one bearing.
fn bearing<'a>(round: &'a str, name: &str) -> &'a str {
    round
        .lines()
        .find(|l| l.trim_start().starts_with(&format!("{name}:")))
        .unwrap_or_else(|| panic!("no {name} in {round}"))
}

#[test]
fn the_roof_is_ground_and_the_mountain_is_in_view_from_the_climb_out() {
    let mut s = Session::new();
    s.run("start shelf champion");
    let obs = s.run("obs");
    assert!(
        obs.contains("mountain d"),
        "the mountain is not named: {obs}"
    );
    let round = s.run("look round");
    let ahead = bearing(&round, "ahead");
    assert!(!ahead.contains("no ground in view"), "{ahead}");
}

#[test]
fn a_walk_west_over_the_roof_is_accepted_and_arrives() {
    let mut s = Session::new();
    s.run("start shelf champion");
    // A wake (a thing coming into view) ends a leg; the walker goes on.
    let mut said = String::new();
    for _ in 0..8 {
        said = s.run("go 20s -80 574");
        assert!(!said.contains("deep water"), "{said}");
        assert!(!said.contains("cannot"), "{said}");
        if said.contains("arrived") {
            break;
        }
    }
    assert!(said.contains("arrived"), "{said}");
    let w = s.world();
    let p = w.players[0].pos.add(w.map_origin());
    let m = |v: sim::fixed::Fx| v.raw() as f32 / 65536.0;
    assert!(
        (m(p.x) + 80.0).abs() < 6.0 && (m(p.y) - 190.0).abs() < 6.0,
        "at {},{} y{}: {said}",
        m(p.x),
        m(p.z),
        m(p.y)
    );
}
