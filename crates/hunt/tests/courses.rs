//! **The scripted runners on every challenge course**: the good one finishes,
//! the same every time, its recording plays back to the same time, and the
//! hunter's time still comes from what it does.

use hunt::course::{Skill, run};
use sim::replay::Tape;
use sim::targetcourses::COURSES;

#[test]
fn the_good_runner_finishes_every_course_the_same_every_time() {
    for (n, c) in COURSES.iter().enumerate() {
        let one = run(n, Skill::Good, 60 * 90);
        let two = run(n, Skill::Good, 60 * 90);
        let time = one
            .time
            .unwrap_or_else(|| panic!("{} was not finished", c.slug));
        assert_eq!(Some(time), two.time, "{}", c.slug);
        // The script is not sent back: a send-back would hide a route that
        // only works by being put somewhere.
        let failures = one.world.standing_course().map_or(0, |s| s.failures);
        assert_eq!(failures, 0, "{} is sent back", c.slug);
        assert!(time < c.hunter(), "{}: {time} frames", c.slug);
        // The good time is the gold one: the script's own run earns it.
        assert_eq!(
            c.medal(time),
            Some(sim::targets::Medal::Gold),
            "{}: {time} frames against {} measured",
            c.slug,
            c.measured
        );
        // The table's time is a measurement: measure again if a move moved.
        assert!(
            time.abs_diff(c.measured) * 10 <= c.measured,
            "{} takes {time} frames and the table says {}",
            c.slug,
            c.measured
        );
    }
}

#[test]
fn a_recording_plays_back_to_the_same_time() {
    for (n, c) in COURSES.iter().enumerate() {
        let ran = run(n, Skill::Good, 60 * 90);
        let text = ran.tape.to_text();
        let tape = Tape::from_text(&text).expect("the tape reads");
        let end = tape
            .play(&mut sim::replay::Unfed, |_, _, _| {})
            .expect("the tape plays");
        assert_eq!(tape.matched(&end), Some(true), "{}", c.slug);
        let again = end.standing_course().expect("the yard");
        assert_eq!(again.number, n);
        assert_eq!(again.time, ran.time, "{}", c.slug);
    }
}

#[test]
fn a_beginner_finishes_too_and_slower() {
    // Not the hard ones, the ones in sections: a first try is meant to be
    // sent back, again and again.
    for (n, c) in COURSES
        .iter()
        .enumerate()
        .filter(|(_, c)| c.sections.is_empty())
    {
        let new = run(n, Skill::Beginner, 60 * 120);
        // Every class's walker has no takeoff, no spear jump and no dash: what only
        // they reach, he need not finish.
        let Some(time) = new.time else {
            continue;
        };
        assert!(
            time > c.hunter(),
            "{}: a first try beats the hunter",
            c.slug
        );
    }
}

#[test]
fn a_runner_allowed_a_click_plus_something_finishes_every_basic_course() {
    // Walk, jump, any blow a target asks for (held, in the air, by takeoff),
    // what a class's clicks carry her by and the Reaver's dash to her shadow;
    // no ability (`course::gestures` never presses one). Not the hard ones.
    for (n, c) in COURSES
        .iter()
        .enumerate()
        .filter(|(_, c)| c.sections.is_empty())
    {
        let able = run(n, Skill::Able, 60 * 120);
        assert!(
            able.time.is_some(),
            "{} was not finished by the able runner",
            c.slug
        );
    }
}
