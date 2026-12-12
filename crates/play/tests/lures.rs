//! The Underfall's lure lines (`lures.rs`): `lure reached:` when the feet
//! satisfy a cue's own `reached`, `lure seen:` when its point is on the
//! screen. Positions come from the modules, never written here.

use play::Session;
use sim::underfall::{lures_a, lures_b, lures_c};

/// The side channel's lines of one kind (`f<frame> ` stripped), after asking
/// that the reply itself carries none.
fn lines(s: &mut Session, r: &str, what: &str) -> Vec<String> {
    assert!(!r.contains("lure"), "a reply names a lure: {r}");
    s.take_side()
        .into_iter()
        .map(|l| l.split_once(' ').unwrap().1.to_string())
        .filter(|l| l.starts_with(&format!("lure {what}: ")))
        .collect()
}

fn cues() -> Vec<(&'static str, [f32; 3])> {
    let a = lures_a::spots()[0];
    let b = lures_b::CUES[2];
    let c = lures_c::finds()[0];
    vec![
        (
            a.id,
            [a.x as f32 / 100.0, a.top as f32 / 100.0, a.z as f32 / 100.0],
        ),
        (b.id, [b.at.0 as f32, b.at.1 as f32, b.at.2 as f32]),
        (c.name, [c.x as f32, c.up as f32, c.z as f32]),
    ]
}

#[test]
fn each_kind_of_cue_is_reached_once() {
    for scn in ["underfall", "underfall_walk"] {
        for (name, p) in cues() {
            let mut s = Session::new();
            s.run(&format!("start {scn} champion"));
            s.stand_at(p[0], p[1], p[2]);
            let r = s.run("step 3");
            let got = lines(&mut s, &r, "reached");
            assert!(
                got.contains(&format!("lure reached: {name}")),
                "{scn} {name}: {r}"
            );
            let again = s.run("step 30");
            assert!(
                lines(&mut s, &again, "reached").is_empty(),
                "{name} once: {again}"
            );
        }
    }
}

#[test]
fn a_cue_in_view_is_seen_once_and_one_behind_is_not() {
    let (name, p) = cues()[1];
    let mut s = Session::new();
    s.run("start underfall champion");
    // Stand off the cue, and look at it, then away.
    s.stand_at(p[0] - 12.0, p[1], p[2]);
    s.run("look 180; step 12");
    let away = s.run("step 12");
    assert!(
        lines(&mut s, &away, "seen")
            .iter()
            .all(|l| !l.contains(name)),
        "{away}"
    );
    let r = s.run("look 0; step 24");
    let seen: Vec<_> = lines(&mut s, &r, "seen")
        .into_iter()
        .filter(|l| l.ends_with(name))
        .collect();
    assert_eq!(seen.len(), 1, "{r}");
    let again = s.run("look 180; step 12; look 0; step 24");
    assert!(
        lines(&mut s, &again, "seen")
            .iter()
            .all(|l| !l.ends_with(name)),
        "{again}"
    );
}

#[test]
fn lures_never_wake_and_never_help() {
    let mut s = Session::new();
    assert!(!s.run("wake").contains("lure"));
    assert!(s.run("wake +lure").contains("error"), "no lure event");
    assert!(!play::HELP.contains("lure"));
    let (_, p) = cues()[1];
    s.run("start underfall champion");
    s.stand_at(p[0], p[1], p[2]);
    let r = s.run("step 3");
    assert!(!r.contains("lure"), "{r}");
    assert!(!s.take_side().is_empty(), "the side channel has it");
}
