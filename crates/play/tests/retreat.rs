//! `do retreat` backs away for a while. It used to end on its first frame with
//! "14m clear": a creature already 14 m off met the stop before any step was
//! taken, so the reply was `ran=0f` and nothing moved.

use play::Session;

/// The distance the observation gives for `c0`, metres.
fn c0_gap(s: &mut Session) -> f32 {
    let obs = s.run("obs");
    let line = obs
        .lines()
        .find(|l| l.starts_with("c0 "))
        .unwrap_or_else(|| panic!("c0 is not on the screen: {obs}"))
        .to_string();
    line.split(" d")
        .nth(1)
        .and_then(|t| t.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no distance in {line}"))
}

#[test]
fn retreat_from_a_creature_runs_and_backs_away() {
    // The pack closes on a player who stands still; a retreat must leave
    // the player further off than standing would (the same deterministic game).
    let mut still = Session::new();
    still.run("start gnawers champion");
    let waited = still.run("do wait c0 1s");
    assert!(!waited.contains("error"), "{waited}");
    let gap_standing = c0_gap(&mut still);

    let mut back = Session::new();
    back.run("start gnawers champion");
    let r = back.run("do retreat c0 1s");
    assert!(!r.contains("error"), "{r}");
    assert!(!r.contains("ran=0f"), "retreat ended at once: {r}");
    assert!(r.contains("woke:"), "{r}");
    let gap_retreat = c0_gap(&mut back);
    assert!(
        gap_retreat > gap_standing + 1.0,
        "retreat did not back away: {gap_retreat} m, standing {gap_standing} m"
    );
}

#[test]
fn retreat_with_no_target_is_an_error_not_a_run() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    let r = s.run("do retreat c99 3s");
    assert!(r.contains("error no_target"), "{r}");
    assert!(r.contains("--"), "the error carries a hint: {r}");
    assert!(!r.contains("woke:"), "nothing ran: {r}");
}
