//! **A hint is held to the good script**: every move a part shows its player
//! beforehand (`sim::targets::Hint`) is one the script of that part presses,
//! its inputs together as the hint draws them, so the lesson cannot drift
//! from what the fastest run does.

use hunt::course_plans::{champion, gauntlet};
use sim::input::Input;
use sim::targetcourses::COURSES;
use sim::targets::Glyph;

/// The bits the good script of part `section` of `slug` has down, frame by
/// frame (a Reaver step's, for its length).
fn presses(slug: &str, class: sim::Class, section: u8) -> Vec<u16> {
    if class == sim::Class::Champion {
        let script = champion::script(slug, section, false).expect("a script for the part");
        let mut aim = 0;
        return (0..900).map(|f| script.input(f, &mut aim).bits).collect();
    }
    let steps = gauntlet(slug, section).expect("a script for the part");
    steps
        .iter()
        .flat_map(|s| std::iter::repeat_n(s.1, s.0 as usize))
        .collect()
}

/// The inputs of a hint in the groups they are pressed together in.
fn groups(inputs: &[Glyph]) -> Vec<u16> {
    inputs
        .split(|g| *g == Glyph::Then)
        .map(|group| group.iter().filter_map(|g| g.bit()).fold(0, |a, b| a | b))
        .collect()
}

#[test]
fn every_hint_is_something_the_good_script_presses_in_that_part() {
    let mut held = 0;
    for c in COURSES.iter() {
        for (k, part) in c.sections.iter().enumerate() {
            let down = presses(c.slug, c.class, k as u8);
            for hint in part.hints {
                assert!((hint.target as usize) < c.targets.len(), "{}", c.slug);
                for group in groups(hint.inputs) {
                    assert!(
                        down.iter().any(|bits| bits & group == group),
                        "{} part {k}: the hint \"{}\" shows {group:#b} together, which the script never presses",
                        c.slug,
                        hint.name
                    );
                }
                held += 1;
            }
        }
    }
    assert!(held > 0, "no hint was held to a script");
    let _ = Input::W;
}
