//! The spot check: `prepare` writes the readers' world and the questions;
//! `score` says how far three readers agree and how far they are right.

use std::process::Command;
use tell::spotcheck::{answers_of, normal, questions_from_text, score_texts};

/// A hand-made questions file: a name (two spellings), a count, a time with
/// a tolerance, "none", and one question split on purpose.
const QUESTIONS: &str = r#"{
  "questions": [{
    "id": "Q1", "text": "Which broke target 3?", "kind": "exact",
    "answer": "Meteor or shockwave", "accepted": ["meteor", "shockwave"], "read": "test"
  }, {
    "id": "Q2", "text": "How many struck nothing?", "kind": "exact",
    "answer": "3", "accepted": [], "number": 3, "tolerance": 0, "read": "test"
  }, {
    "id": "Q3", "text": "Longest pause?", "kind": "exact",
    "answer": "0.6", "accepted": [], "number": 0.6, "tolerance": 0.1, "read": "test"
  }, {
    "id": "Q4", "text": "Quicker thing?", "kind": "exact",
    "answer": "none", "accepted": ["none"], "read": "test"
  }, {
    "id": "Q5", "text": "Engaging or lackluster?", "kind": "split",
    "answer": "no single answer", "accepted": ["engaging", "lackluster"],
    "read": "none", "why": "taste"
  }]
}"#;

const SIZES: (usize, usize) = (4000, 4400);

#[test]
fn three_readers_who_agree_and_are_right_score_full() {
    let a = "Q1: Meteor\nQ2: 3\nQ3: 0.6 s\nQ4: none\nQ5: engaging\n";
    let b = "Q1: the meteor\nQ2: 3\nQ3: 0.6\nQ4: None.\nQ5: Engaging\n";
    let c = "**Q1:** Meteor\n- Q2: 3 moves\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let s = score_texts(QUESTIONS, SIZES, [a, b, c]).unwrap();
    assert_eq!((s.agreed, s.total), (5, 5), "{}", s.report);
    assert_eq!((s.right, s.exact), (4, 4), "{}", s.report);
    assert!(s.report.contains("agreement 5 of 5"), "{}", s.report);
    assert!(s.report.contains("correct 4 of 4"), "{}", s.report);
}

#[test]
fn one_dissenter_breaks_agreement_and_correctness_of_that_question() {
    let a = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let b = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let c = "Q1: Hammer\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let s = score_texts(QUESTIONS, SIZES, [a, b, c]).unwrap();
    assert_eq!(s.agreed, 4, "{}", s.report);
    assert_eq!(s.right, 3, "{}", s.report);
    assert!(s.report.contains("A: Meteor | B: Meteor | C: Hammer"));
    assert!(s.report.contains("correct: 2 of 3"), "{}", s.report);
    assert!(s.report.contains("exact questions to look at: Q1"));
}

#[test]
fn a_time_within_the_tolerance_agrees_and_outside_does_not() {
    let near = "Q1: Meteor\nQ2: 3\nQ3: 0.5\nQ4: none\nQ5: engaging\n";
    let mid = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let far = "Q1: Meteor\nQ2: 3\nQ3: 0.9\nQ4: none\nQ5: engaging\n";
    let s = score_texts(QUESTIONS, SIZES, [near, mid, mid]).unwrap();
    assert_eq!(s.agreed, 5, "{}", s.report);
    let s = score_texts(QUESTIONS, SIZES, [near, mid, far]).unwrap();
    assert_eq!(s.agreed, 4, "{}", s.report);
    assert_eq!(s.right, 3, "{}", s.report);
}

#[test]
fn a_split_question_is_scored_for_agreement_only() {
    let a = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let c = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: lackluster\n";
    let s = score_texts(QUESTIONS, SIZES, [a, a, c]).unwrap();
    // The dissent is on the split question: agreement drops, correctness
    // does not, and the question is listed apart.
    assert_eq!((s.agreed, s.total), (4, 5), "{}", s.report);
    assert_eq!((s.right, s.exact), (4, 4), "{}", s.report);
    assert!(
        s.report.contains("Q5 did not agree (taste)"),
        "{}",
        s.report
    );
    assert!(s.report.contains("split on purpose"), "{}", s.report);
}

#[test]
fn a_missing_answer_is_wrong_and_disagrees() {
    let a = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let short = "Q1: Meteor\n";
    let s = score_texts(QUESTIONS, SIZES, [a, a, short]).unwrap();
    assert_eq!(s.agreed, 1, "{}", s.report);
    assert!(s.report.contains("(no answer)"), "{}", s.report);
}

#[test]
fn the_questions_file_round_trips_and_answers_read_through_marks() {
    let qs = questions_from_text(QUESTIONS).unwrap();
    assert_eq!(qs.len(), 5);
    assert!(qs[4].split && qs[4].why == "taste");
    assert_eq!(qs[2].number, Some((0.6, 0.1)));
    let again = tell::spotcheck::questions_to_text(&qs);
    assert_eq!(questions_from_text(&again).unwrap(), qs);
    assert_eq!(normal("The Air hammer (the move)."), "air hammer");
    let got = answers_of("**Q1:** Meteor\n* q2: 3\nnot an answer\nQ10: x");
    assert_eq!(got[0], ("Q1".to_string(), "Meteor".to_string()));
    assert_eq!(got[1], ("Q2".to_string(), "3".to_string()));
    assert_eq!(got[2].0, "Q10");
}

fn tell(args: &[&str]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_tell"))
        .args(args)
        .output()
        .expect("runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

#[test]
fn prepare_writes_the_three_files_and_the_prompt_holds_only_the_account_and_the_questions() {
    let dir = std::env::temp_dir().join(format!("tell-spot-{}", std::process::id()));
    let d = dir.to_str().unwrap();
    let (out, err, code) = tell(&["spotcheck", "prepare", "champion", "2", "--out", d]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("questions.json"), "{out}");
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
    let (narration, prompt, qs) = (
        read("narration.txt"),
        read("prompt.txt"),
        read("questions.json"),
    );
    let list = questions_from_text(&qs).unwrap();
    assert!(list.len() >= 6, "{qs}");
    assert!(list.iter().any(|q| q.split && !q.why.is_empty()), "{qs}");
    assert!(list.iter().all(|q| q.split || !q.read.is_empty()));
    // The prompt is the fixed lines, the narration, and the questions.
    assert!(prompt.contains(narration.trim_end()));
    for q in &list {
        assert!(prompt.contains(&format!("{}: {}", q.id, q.text)));
    }
    let header = prompt.split("ACCOUNT\n").next().unwrap();
    assert!(!header.to_lowercase().contains("simulation"), "{header}");
    // The known answers are not in the prompt as answers.
    assert!(!prompt.contains("questions.json") && !prompt.contains("accepted"));
    // The same run, scored with its own known answers as the three readers.
    let known: String = list
        .iter()
        .filter(|q| !q.split)
        .map(|q| format!("{}: {}\n", q.id, q.answer.split(" or ").next().unwrap()))
        .collect::<String>()
        + &format!("Q{}: engaging\n", list.len());
    for n in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(dir.join(n), &known).unwrap();
    }
    let f = |n: &str| dir.join(n).to_str().unwrap().to_string();
    let (out, err, code) = tell(&[
        "spotcheck",
        "score",
        d,
        &f("a.txt"),
        &f("b.txt"),
        &f("c.txt"),
        "--min-agreement",
        "1",
        "--min-correct",
        "1",
    ]);
    assert_eq!(code, Some(0), "{out}{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_score_below_a_threshold_exits_non_zero_after_printing_the_report() {
    let dir = std::env::temp_dir().join(format!("tell-spot-low-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("questions.json"), QUESTIONS).unwrap();
    let good = "Q1: Meteor\nQ2: 3\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    let bad = "Q1: Hammer\nQ2: 9\nQ3: 0.6\nQ4: none\nQ5: engaging\n";
    for (n, t) in [("a.txt", good), ("b.txt", good), ("c.txt", bad)] {
        std::fs::write(dir.join(n), t).unwrap();
    }
    let d = dir.to_str().unwrap();
    let f = |n: &str| dir.join(n).to_str().unwrap().to_string();
    let args = [
        "spotcheck",
        "score",
        d,
        &f("a.txt"),
        &f("b.txt"),
        &f("c.txt"),
    ];
    let (out, _, code) = tell(&args);
    assert_eq!(code, Some(0), "no threshold, no failure: {out}");
    let mut strict = args.to_vec();
    strict.extend(["--min-agreement", "0.9"]);
    let (out, _, code) = tell(&strict);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("agreement 3 of 5") && out.contains("BELOW --min-agreement"),
        "{out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
