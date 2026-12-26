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
