//! The Underfall's lures reach the side channel and nothing else: never a
//! reply, never a wake.

use play::Session;
use sim::V3;
use sim::fixed::Fx;
use sim::underfall::lures::Cue;

fn start() -> Session {
    let mut s = Session::new();
    s.run("start underfall champion");
    s
}

fn here(s: &Session, dx: f32, dz: f32) -> V3 {
    let w = s.world();
    let p = w.players[0].pos.add(w.map_origin());
    let fx = |v: Fx, d: f32| Fx::from_raw(v.raw() + (d * 65536.0) as i32);
    V3::new(fx(p.x, dx), p.y, fx(p.z, dz))
}

#[test]
fn the_real_list_never_speaks_in_a_reply() {
    // The real list may hold cues (the wreck's); none of it is ever said.
    play::set_test_cues(None);
    let mut s = start();
    let mut said = String::new();
    for _ in 0..5 {
        said += &s.run("step 60");
    }
    assert!(!said.contains("lure"), "{said}");
    // Aside, a lure line names a real cue and nothing else.
    let names: Vec<_> = sim::underfall::lures::cues()
        .iter()
        .map(|c| c.name)
        .collect();
    for l in s.take_side().iter().filter(|l| l.contains("lure")) {
        assert!(names.iter().any(|n| l.ends_with(n)), "{l}");
    }
}

#[test]
fn reached_and_seen_fire_once_each_and_only_aside() {
    let mut s = start();
    // One cue under the feet, one a long way off, one ahead in every
    // direction (at least one of them is where the camera looks).
    let mut list = vec![Cue {
        name: "under-foot",
        at: here(&s, 0.0, 0.0),
        reach: Fx::from_raw(2 * 65536),
    }];
    let far = Fx::from_raw(1 << 16);
    for (name, dx, dz) in [
        ("n", 0.0, 12.0),
        ("s", 0.0, -12.0),
        ("e", 12.0, 0.0),
        ("w", -12.0, 0.0),
    ] {
        list.push(Cue {
            name,
            at: here(&s, dx, dz),
            reach: far,
        });
    }
    play::set_test_cues(Some(Box::leak(list.into_boxed_slice())));
    let mut said = String::new();
    let mut side = Vec::new();
    for _ in 0..6 {
        said += &s.run("step 30");
        side.extend(s.take_side());
    }
    play::set_test_cues(None);
    assert!(!said.to_lowercase().contains("lure"), "{said}");
    let count = |k: &str| side.iter().filter(|l| l.contains(k)).count();
    assert_eq!(count("lure reached: under-foot"), 1, "{side:?}");
    assert_eq!(
        count("lure reached:"),
        1,
        "only the one underfoot: {side:?}"
    );
    let seen = count("lure seen:");
    assert!((1..=4).contains(&seen), "something is on screen: {side:?}");
    for n in ["n", "s", "e", "w", "under-foot"] {
        assert!(count(&format!("lure seen: {n}")) <= 1, "{side:?}");
    }
    let first = side.iter().find(|l| l.contains("under-foot")).unwrap();
    assert!(first.starts_with('f'), "{first}");
}
