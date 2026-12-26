//! Scratch: record the tapes a class's courses are filmed from. Not committed.
use hunt::course::{Runner, Skill};
use sim::World;
use sim::input::Input;
use sim::replay::Tape;
use sim::targetcourses::COURSES;

fn still(w: &mut World, tape: &mut Tape, look: Input, frames: u32) {
    for _ in 0..frames {
        tape.record(w.frame, [look]);
        w.advance([look]);
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, class) = (&a[1], &a[2]);
    let mut k = 0;
    for (n, c) in COURSES.iter().enumerate() {
        if sim::replay::class_slug(c.class) != *class {
            continue;
        }
        k += 1;
        let mut w = World::yard([c.class], n);
        let mut tape = Tape::begin(&w, "tastefilm");
        let mut runner = Runner::new(0, Skill::Good);
        let first = Runner::new(0, Skill::Good).input(&w.clone());
        still(
            &mut w,
            &mut tape,
            Input::looking_at(0, first.aim, first.pitch),
            60,
        );
        let mut last = first;
        for _ in 0..60 * 120 {
            if w.standing_course().is_none_or(|s| s.time.is_some()) {
                break;
            }
            last = runner.input(&w);
            tape.record(w.frame, [last]);
            w.advance([last]);
        }
        still(
            &mut w,
            &mut tape,
            Input::looking_at(0, last.aim, last.pitch),
            130,
        );
        tape.finish(&w);
        let t = w.standing_course().and_then(|s| s.time);
        println!("{k} {n} {} {:?} {}", c.slug, t, tape.len());
        std::fs::write(format!("{dir}/{class}_{k}.replay"), tape.to_text()).unwrap();
    }
}
