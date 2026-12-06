//! A scripted session: start the tier-one fight, set an intent, be woken,
//! save the tape, and the tape comes back out of the hunter's judge as the
//! same final state.

use play::Session;
use sim::replay::Tape;

fn tape_path(name: &str) -> String {
    std::env::temp_dir()
        .join(format!("play-a-{name}-{}.tape", std::process::id()))
        .to_string_lossy()
        .into_owned()
}

#[test]
fn a_session_saves_a_tape_that_replays_to_the_same_end() {
    let mut s = Session::new();
    let first = s.run("start gnawers champion");
    assert!(first.contains("started gnawers"), "{first}");
    assert!(
        first.contains("gnawer"),
        "the pack is on the screen: {first}"
    );

    // An intent runs until something wakes the agent, and says which.
    let woke = s.run("do auto 30s");
    assert!(woke.contains("woke:"), "{woke}");
    assert!(
        ["hit", "windup", "new", "kill", "cap", "dead", "won", "done"]
            .iter()
            .any(|e| woke.contains(&format!("woke: {e}"))),
        "{woke}"
    );

    // Raw buttons for a stretch, and the reflex layer's own pieces.
    let swing = s.run("look at near; raw w+lmb 20");
    assert!(
        swing.contains("+20f") || swing.contains("f woke"),
        "{swing}"
    );
    let again = s.run("do attack near 5s");
    assert!(again.contains("woke:"), "{again}");

    // Play on to an end, or a minute.
    s.run("wake -windup -new -kill -hit");
    for _ in 0..8 {
        let r = s.run("do auto 20s");
        if r.contains("won") || r.contains("dead") || r.contains("over") {
            break;
        }
    }

    let path = tape_path("session");
    let said = s.run(&format!("save {path}"));
    assert!(said.contains("saved"), "{said}");
    let text = std::fs::read_to_string(&path).expect("the tape was written");
    let _ = std::fs::remove_file(&path);
    let tape = Tape::from_text(&text).expect("the tape parses");
    assert_eq!(tape.len(), s.world().frame as usize);

    // The hunter's judge, fed from the books, reaches the frame and hash the
    // session ended on.
    let judged = hunt::replay::judge(&tape).expect("the start rebuilds");
    assert_eq!(
        judged.matched,
        Some(true),
        "{}",
        judged.render(&tape, false)
    );
    assert_eq!(judged.end.frame, s.world().frame);
    assert_eq!(judged.end.state_checksum(), s.world().state_checksum());
    assert!(judged.report.is_some(), "the creature's report is there");
}

#[test]
fn what_is_behind_the_camera_is_not_listed() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    let ahead = s.run("obs");
    assert!(ahead.contains("gnawer"), "{ahead}");
    // Turn right round: the pack is behind the camera.
    let behind = s.run("look +180; obs");
    assert!(
        !behind
            .lines()
            .any(|l| l.starts_with('c') && l.contains("gnawer")),
        "{behind}"
    );
    assert!(behind.contains("view: nothing"), "{behind}");
}

#[test]
fn a_hall_has_tasks_and_replays_too() {
    let mut s = Session::new();
    let first = s.run("start hall champion");
    assert!(first.contains("hall room 1/"), "{first}");
    let task = s.run("task");
    assert!(task.contains("[ ]"), "{task}");
    // Hit the dummy until a task is ticked, or a few seconds pass.
    let r = s.run("do attack near 6s");
    assert!(r.contains("woke:"), "{r}");
    // Walking on ticks off the jump task on the way; carry on until the
    // next room.
    for _ in 0..6 {
        let on = s.run("do next 20s");
        assert!(on.contains("woke:"), "{on}");
        if on.contains("in room 2") {
            break;
        }
    }
    assert!(
        s.run("obs").contains("hall room 2/"),
        "walked into the next room"
    );
    let tape = s.tape();
    let judged = hunt::replay::judge(&tape).expect("the start rebuilds");
    assert_eq!(
        judged.matched,
        Some(true),
        "{}",
        judged.render(&tape, false)
    );
}

#[test]
fn help_teaches_every_command() {
    let mut s = Session::new();
    let help = s.run("help");
    for word in [
        "start",
        "list",
        "obs",
        "step",
        "raw",
        "do",
        "look",
        "wake",
        "save",
        "score",
        "kit",
        "approach",
        "attack",
        "auto",
        "circle-left",
        "retreat",
        "dodge",
        "windup",
        "task",
    ] {
        assert!(help.contains(word), "help does not teach `{word}`");
    }
    assert!(s.run("list").contains("gnawers(1)"));
    assert!(s.run("step 5").contains("no scenario"));
}

#[test]
fn a_replayed_log_is_the_same_game() {
    let script = [
        "start gnawers champion",
        "do auto 4s",
        "look +30",
        "raw w 40",
        "do attack near 3s",
    ];
    let mut a = Session::new();
    for l in script {
        a.run(l);
    }
    let mut b = Session::new();
    for l in script {
        b.run(l);
    }
    assert_eq!(a.world().state_checksum(), b.world().state_checksum());
    assert_eq!(a.tape().to_text(), b.tape().to_text());
}
