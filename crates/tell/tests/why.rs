//! Why a course run failed, and the one change that would have fixed it.

use hunt::course::{Skill, run};
use sim::input::Input;
use tell::why::{self, Kind};

/// A good run of a course with every jump moved by `by` frames: a handmade
/// failure. (A copy; the recorded tape is not touched.)
fn handmade(slug: &str, bit: u16, by: i32) -> sim::replay::Tape {
    let n = sim::targets::named(slug).expect("a course");
    let ran = run(n, Skill::Good, 60 * 90);
    assert!(ran.time.is_some(), "the good run finishes {slug}");
    why::shifted(&ran.tape, 0, bit, by)
}

#[test]
fn a_run_that_did_not_fail_says_nothing_of_failure() {
    let n = sim::targets::named("sword").unwrap();
    let ran = run(n, Skill::Good, 60 * 90);
    assert!(ran.time.is_some());
    assert!(why::appendix(&ran.tape, 0).is_none());
    assert!(why::failures(&ran.tape, 0).unwrap().is_empty());
    // And a tape that is not a course says nothing either.
    let text = tell::hooks::narrate(&ran.tape, &tell::narrate::Options::default()).unwrap();
    assert!(!text.contains("Why it failed"), "{text}");
}

#[test]
fn a_jump_moved_late_is_told_with_its_cause_and_the_fix_is_found_and_works() {
    // Scan the handmade tapes of the courses with a drop: the first fall
    // that is a fall (not the tape running out) must have a cause that is
    // early, late, short or the wrong way, with its numbers, and where a
    // single press fixes it, putting that press back must carry the run
    // past the frame it fell on.
    let mut checked = 0;
    for slug in ["crossing", "zip"] {
        for by in [20, -8, -12] {
            let tape = handmade(slug, Input::SPACE, by);
            let told = why::failures(&tape, 0).unwrap();
            let Some(first) = told.iter().find(|t| {
                matches!(
                    t.kind,
                    Kind::TooEarly | Kind::TooLate | Kind::TooShort | Kind::WrongDirection
                ) && t.fix.found
            }) else {
                continue;
            };
            assert!(first.cause.starts_with("She fell at"), "{}", first.cause);
            assert!(first.cause.contains(" m"), "{}", first.cause);
            assert!(!first.fix.sentence.is_empty());
            let fell = why::first_fall(&tape, 0).unwrap().unwrap();
            let fixed = why::with_fix(&tape, 0, &first.fix).expect("a fix to put back");
            // The same tape with the change put back does not fall there.
            let after = why::first_fall(&fixed, 0).unwrap();
            assert!(
                after.is_none_or(|f| f > fell),
                "{slug} {by}: fell at {fell}, the fix `{}` falls at {after:?}",
                first.fix.sentence
            );
            checked += 1;
            eprintln!("{slug} jump {by:+}: {:?}: {}", first.kind, first.text());
            // It is a function of the tape: told twice, told the same.
            assert_eq!(
                why::appendix(&tape, 0),
                why::appendix(&tape, 0),
                "{slug} {by}"
            );
        }
    }
    assert!(checked >= 1, "no handmade tape fell with a fix found");
}

#[test]
fn a_run_out_of_time_says_how_many_seconds_it_lost() {
    let n = sim::targets::named("sword").unwrap();
    // The beginner given too few frames: the limit comes first.
    let ran = run(n, Skill::Beginner, 60 * 12);
    let told = why::failures(&ran.tape, 0).unwrap();
    let last = told.last().expect("a run that ran out of time");
    assert_eq!(last.kind, Kind::RanOutOfTime);
    assert!(last.cause.contains("targets left"), "{}", last.cause);
    assert!(
        last.cause.contains(" s against the quickest")
            || last.cause.contains("nothing on the verb sheet quicker"),
        "{}",
        last.cause
    );
}

#[test]
fn the_why_subcommand_runs() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_tell"))
        .args(["why", "sword", "--skill", "beginner", "--limit", "600"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.starts_with("Why it failed"), "{text}");
}
