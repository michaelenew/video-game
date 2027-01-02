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
    if sim::targetcourses::recruit_cuts(slug).is_some() {
        // The Recruit's run reacts to where it is (no list of legs): its
        // presses are the recording of the run itself.
        let n = COURSES.iter().position(|c| c.slug == slug).unwrap();
        let ran = hunt::course::run(n, hunt::course::Skill::Good, 60 * 90);
        return ran.inputs.iter().map(|i| i.bits).collect();
    }
    let steps = gauntlet(slug, section)
        .or_else(|| hunt::course_plans::script(slug))
        .expect("a script for the part");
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
        for k in 0..c.sections.len().max(1) {
            let down = presses(c.slug, c.class, k as u8);
            for hint in c.hints(k as u8) {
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

/// **The good run reaches where each movement hint ends**: in that part, the
/// runner's feet come within the hint's reach of its point, which is when the
/// game takes the hint down.
#[test]
fn the_good_run_reaches_where_every_movement_hint_is_done() {
    use sim::targets::Until;
    for (n, c) in COURSES.iter().enumerate() {
        let ran = hunt::course::run(n, hunt::course::Skill::Good, 60 * 90);
        let mut w = sim::World::yard([c.class], n);
        let mut reached: Vec<(u8, Vec<(i32, i32)>)> = Vec::new();
        for input in &ran.inputs {
            let part = w.standing_course().map_or(0, |s| s.section);
            let p = w.players[0].pos;
            let at = (
                (p.x.raw() as i64 * 100 / 65536) as i32,
                (p.z.raw() as i64 * 100 / 65536) as i32,
            );
            match reached.last_mut() {
                Some((k, feet)) if *k == part => feet.push(at),
                _ => reached.push((part, vec![at])),
            }
            w.advance([*input]);
        }
        for k in 0..c.sections.len().max(1) {
            for hint in c.hints(k as u8) {
                let Until::Reached { at, within } = hint.until else {
                    continue;
                };
                let near = reached.iter().any(|(p, feet)| {
                    *p as usize == k
                        && feet.iter().any(|f| {
                            let (dx, dz) = ((f.0 - at.0) as i64, (f.1 - at.1) as i64);
                            dx * dx + dz * dz <= (within as i64).pow(2)
                        })
                });
                assert!(
                    near,
                    "{} part {k}: the good run never reaches \"{}\"'s end",
                    c.slug, hint.name
                );
            }
        }
    }
}
