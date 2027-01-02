//! The binary's subcommands, run as the owner runs them.

use std::process::Command;

fn tell(args: &[&str]) -> (String, String, bool) {
    let out = Command::new(env!("CARGO_BIN_EXE_tell"))
        .args(args)
        .output()
        .expect("runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

#[test]
fn verbs_prints_the_sheet_of_a_class() {
    let (out, _, ok) = tell(&["verbs", "dual"]);
    assert!(ok);
    assert!(out.starts_with("Verb sheet for the Dual mage"), "{out}");
    assert!(out.lines().count() >= 7, "{out}");
}

#[test]
fn verbs_names_the_classes_when_given_none() {
    let (_, err, ok) = tell(&["verbs", "wizard"]);
    assert!(!ok);
    assert!(err.contains("not a class"), "{err}");
}

#[test]
fn body_reads_a_seed_and_a_cast_name() {
    let (out, _, ok) = tell(&["body", "33:5"]);
    assert!(ok);
    assert!(out.contains("at the shoulder"), "{out}");
    let (out, _, ok) = tell(&["body", "Ridgeback"]);
    assert!(ok);
    assert!(out.contains("Height"), "{out}");
    let (_, err, ok) = tell(&["body", "nothing"]);
    assert!(!ok);
    assert!(err.contains("neither a cast creature"), "{err}");
}

#[test]
fn course_runs_and_takes_the_switches() {
    let (out, _, ok) = tell(&["course", "champion", "1", "--no-help", "--run-by", "bot"]);
    assert!(ok);
    assert!(out.contains("a bot's run"), "{out}");
    assert!(!out.contains("Help counted"), "{out}");
    let (_, err, ok) = tell(&["course", "champion", "1", "--run-by", "nobody"]);
    assert!(!ok);
    assert!(err.contains("--run-by"), "{err}");
}

#[test]
fn reader_prompt_takes_a_profile_and_puts_it_first() {
    let dir = std::env::temp_dir().join(format!("tell-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (i, n) = (dir.join("intent.txt"), dir.join("narration.txt"));
    std::fs::write(&i, "A heavy blow.").unwrap();
    std::fs::write(&n, "At 1 s they struck it.").unwrap();
    let (i, n) = (i.to_str().unwrap(), n.to_str().unwrap());
    let (out, _, ok) = tell(&["reader-prompt", i, n, "--profile", "heavy"]);
    assert!(ok);
    assert!(out.contains("TARGET PROFILE") && out.contains("heavy and committed"));
    assert!(out.find("TARGET PROFILE").unwrap() < out.find("INTENT\n").unwrap());
    let (_, err, ok) = tell(&["reader-prompt", i, n, "--profile", "zzz"]);
    assert!(!ok && err.contains("no profile"), "{err}");
    // The old checklist still works with no profile.
    let list = dir.join("list.txt");
    std::fs::write(&list, "heavy: freeze frames").unwrap();
    let (out, _, ok) = tell(&["reader-prompt", i, n, "--checklist", list.to_str().unwrap()]);
    assert!(ok && out.contains("heavy: freeze frames") && !out.contains("TARGET PROFILE"));
}

#[test]
fn compare_ranks_two_narrations_or_one_against_the_intent() {
    let dir = std::env::temp_dir().join(format!("tell-cmp-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p.to_str().unwrap().to_string()
    };
    let (a, b, i) = (
        f("a.txt", "Version A."),
        f("b.txt", "Version B."),
        f("i.txt", "Heavy."),
    );
    let (out, _, ok) = tell(&[
        "reader-prompt",
        "--compare",
        &a,
        &b,
        "--kind",
        "course",
        "--profile",
        "exact",
    ]);
    assert!(ok);
    assert!(out.contains("Version A.") && out.contains("Version B."));
    assert!(
        out.contains("CHECKLIST (course)")
            && out.contains("12. Is there more than one line through, and are the risk")
    );
    assert!(out.contains("TARGET PROFILE") && out.contains("exact controls"));
    let (out, _, ok) = tell(&["reader-prompt", "--compare", &a, "--intent", &i]);
    assert!(ok && out.contains("Heavy.") && out.contains("CHECKLIST (moment)"));
    let (_, err, ok) = tell(&["reader-prompt", "--compare", &a]);
    assert!(!ok && err.contains("two narrations"), "{err}");
}

#[test]
fn journey_requires_a_camp_hunters_class() {
    let (_, err, ok) = tell(&["journey", "recruit"]);
    assert!(!ok && err.contains("five camp hunters' classes"), "{err}");
}

#[test]
#[ignore = "plays the full climb, class choice, lesson and hunt twice in release mode"]
fn journey_reaches_a_kill_and_replays_the_saved_inputs() {
    let path = std::env::temp_dir().join(format!("story-{}.replay", std::process::id()));
    let (out, err, ok) = tell(&["journey", "champion", "--save", path.to_str().unwrap()]);
    assert!(ok, "{err}");
    println!("{out}");
    for event in [
        "wake in the Underfall",
        "go with the column, still a Recruit",
        "I fall",
        "My attack lands in an opening",
        "The quarry falls",
        "I take the loose plate",
        "I become the Champion.",
        "cuts the first notch",
        "The last target breaks",
        "I feed one part.",
        "Reloads matched at camp arrival, victory, plate and class.",
        "Replay from the start matched",
    ] {
        assert!(out.contains(event), "{event} missing in {out}");
    }
    let saved = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    sim::replay::Tape::from_text(&saved).unwrap();
}
