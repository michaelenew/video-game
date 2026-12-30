//! Every reply that ran time in a fight says, in plain words: your hp when it
//! changed, each blow taken (with its source: `ev hit`), each blow dealt with
//! what the body has left (`ev dealt`), and a kill or a death in one line.

use play::Session;

fn gnawers() -> Session {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("wake -windup -new");
    s
}

#[test]
fn a_blow_dealt_names_the_body_and_what_it_has_left() {
    let mut s = gnawers();
    s.run("do approach near 4s");
    let r = s.run("do attack near 3s");
    let line = r
        .lines()
        .find(|l| l.contains(" dealt "))
        .unwrap_or_else(|| panic!("no dealt line: {r}"));
    assert!(line.contains("you hit c"), "{line}");
    assert!(line.contains("gnawer for "), "{line}");
    assert!(line.contains(", hp "), "{line}");
    assert!(r.contains("\n  you: landed"), "{r}");
}

#[test]
fn a_kill_is_one_plain_line_and_the_attack_is_done_not_stuck() {
    let mut s = gnawers();
    s.run("wake +kill");
    s.run("do approach c0 4s");
    let mut killed = String::new();
    for _ in 0..8 {
        let r = s.run("do attack c0 8s");
        if r.contains("you killed c0") {
            killed = r;
            break;
        }
    }
    assert!(!killed.is_empty(), "c0 was never killed");
    let line = killed.lines().find(|l| l.contains(" kill ")).unwrap();
    assert!(line.contains("you killed c0 gnawer (it is dead"), "{line}");
    assert!(
        killed.contains("you: ") && killed.contains("you killed c0 gnawer"),
        "{killed}"
    );
    // Attacking the dead one again says so, not "lost sight of it".
    let again = s.run("do attack c0 3s");
    assert!(!again.contains("lost sight"), "{again}");
    assert!(
        again.contains("c0 is dead") || again.contains("error no_target"),
        "{again}"
    );
}

#[test]
fn hp_lost_is_told_with_the_hits_taken() {
    let mut s = gnawers();
    s.run("wake +hit");
    let mut r = String::new();
    for _ in 0..30 {
        r = s.run("do wait near 5s");
        if r.contains(" hit ") {
            break;
        }
    }
    assert!(r.contains(" hit -"), "never hit: {r}");
    let you = r
        .lines()
        .find(|l| l.starts_with("  you: "))
        .unwrap_or_else(|| panic!("no `you:` line: {r}"));
    assert!(you.contains("hp ") && you.contains("/1000 (was "), "{you}");
    assert!(you.contains("took "), "{you}");
}

#[test]
fn a_quiet_stretch_has_no_fight_line() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    let r = s.run("step 10");
    assert!(!r.contains("  you: "), "{r}");
}

#[test]
fn kit_reports_clicks_including_instant_actions_without_advertising_key_abilities() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    assert!(!s.run("kit").contains("Rush"));
    for key in ["q", "e", "f", "r", "side1", "side2"] {
        assert!(s.run(&format!("raw {key} 10")).contains("bad_key"));
    }
    for (class, key, name) in [
        ("bulwark", "rmb", "Guard"),
        ("elementalist", "lmb", "Raise"),
    ] {
        s.run(&format!("start gnawers {class}"));
        let kit = s.run("kit");
        let mut matching = kit
            .lines()
            .filter(|line| line.split_whitespace().next() == Some(key));
        assert!(
            matching.next().is_some_and(|line| line.contains(name)),
            "{kit}"
        );
        assert!(matching.next().is_none(), "{kit}");
    }
    let kit = s.run("kit");
    for name in ["Fire pillar", "Air ball"] {
        assert!(kit.contains(name), "{kit}");
    }
    for name in ["Bolt", "Cataclysm"] {
        assert!(!kit.contains(name), "{kit}");
    }
}

#[test]
fn a_fresh_elementalist_can_fight_without_already_having_built_anything() {
    let mut s = Session::new();
    s.run("start gnawers elementalist");
    s.run("wake -windup -new -hit");
    let r = s.run("fight near 4s");
    assert!(
        r.contains("fire pillar")
            && r.lines().any(
                |line| line.trim_start().starts_with("ev ") && line.contains(" dealt you hit ")
            )
            && r.lines()
                .any(|line| line.trim_start().starts_with("you:") && line.contains("landed ")),
        "{r}"
    );
}
