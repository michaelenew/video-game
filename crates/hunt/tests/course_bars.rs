//! **The bars of `courses-method.md`, held for every course on the build**
//! (`hunt::course_report`): a change to a class that breaks a course is
//! noticed here. A sixth of the report's runs, so that it is quick; the
//! report itself is `cargo run --release -p hunt --bin targets`.

use hunt::course_report::{RUNS, Row};
use sim::replay::class_slug;
use sim::targetcourses::COURSES;

/// **Courses known to fail a bar**, with the bar's number (1 to 4) and why.
/// A line here is a course still to be put right, not an excuse: take it out
/// when it passes.
const KNOWN: &[(&str, usize, &str)] = &[(
    "champion sword",
    3,
    "one section and no way to fail yet: mashing gets through in under twice the hunter's time",
)];

#[test]
fn every_course_holds_the_bars() {
    let mut wrong = Vec::new();
    for (n, c) in COURSES.iter().enumerate() {
        let name = format!("{} {}", class_slug(c.class), c.slug);
        let row = Row::of(n, RUNS / 6);
        // Gold, silver and bronze stand in that order.
        if row.clean.is_some() && row.medals_out_of_order() {
            wrong.push(format!("{name}: medals {:?}", row.medals()));
        }
        for (bar, ok) in row.bars().into_iter().enumerate() {
            let known = KNOWN.iter().any(|&(k, b, _)| k == name && b == bar + 1);
            if ok == known {
                wrong.push(format!(
                    "{name}: bar {} {}",
                    bar + 1,
                    if ok { "passes now" } else { "fails" }
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
