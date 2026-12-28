//! Fair and punishing, as numbers, for the mechanic courses.

use hunt::course::{Skill, run};
use sim::input::Input;
use tell::{fair, why};

#[test]
fn a_handmade_failing_tape_gives_one_row_with_the_right_counts() {
    let mut checked = false;
    for slug in ["crossing", "zip"] {
        let n = sim::targets::named(slug).unwrap();
        let good = run(n, Skill::Good, 60 * 90).tape;
        for by in [20, -8, -12] {
            let tape = why::shifted(&good, 0, Input::SPACE, by);
            let told = why::failures(&tape, 0).unwrap();
            if told.is_empty() {
                continue;
            }
            let r = fair::row(slug, "handmade", &tape, 0).unwrap();
            assert_eq!(r.failures, told.len());
            assert_eq!(r.fixed, told.iter().filter(|t| t.fix.found).count());
            assert_eq!(r.named + r.unsearched, r.failures);
            let (mean, median, worst) = r.redo.unwrap();
            assert!(worst >= median && worst >= mean && mean > 0.0);
            let max = told.iter().map(|t| t.redo).fold(0.0, f64::max);
            assert_eq!(worst, max);
            if let Some(w) = r.narrowest {
                assert!(w >= 1);
            }
            let text = fair::table(std::slice::from_ref(&r));
            assert_eq!(text.lines().count(), 2, "{text}");
            checked = true;
        }
    }
    assert!(checked, "no handmade tape failed");
}

#[test]
fn a_run_with_no_failure_prints_zero_failures_and_no_division() {
    let n = sim::targets::named("sword").unwrap();
    let ran = run(n, Skill::Good, 60 * 90);
    let r = fair::row("sword", "good skill run", &ran.tape, 0).unwrap();
    assert_eq!((r.failures, r.named, r.unsearched, r.fixed), (0, 0, 0, 0));
    assert!(r.redo.is_none() && r.narrowest.is_none());
    let text = fair::table(&[r]);
    assert!(text.contains("| 0 |"), "{text}");
    assert!(!text.contains("NaN") && !text.contains("inf"), "{text}");
}

#[test]
fn it_is_a_function_of_the_tape() {
    let a = fair::fair(Some("zip"), Some(Skill::Good)).unwrap();
    let b = fair::fair(Some("zip"), Some(Skill::Good)).unwrap();
    assert_eq!(a, b);
    assert!(fair::fair(Some("nothing"), None).is_err());
    assert_eq!(fair::slugs_for("dual").unwrap(), ["span", "chain_jump"]);
}

#[test]
fn the_subcommand_runs() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_tell"))
        .args(["fair", "zip", "--skill", "good"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.starts_with("course | source"), "{text}");
}
