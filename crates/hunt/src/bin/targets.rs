//! **The challenge courses, run**: the good scripted player's time, the
//! hunter's time made from it, and a beginner's.
//!
//!     cargo run --release -p hunt --bin targets
//!     cargo run --release -p hunt --bin targets -- --trace 1
//!
//! `--save DIR` writes each good run as a replay the game plays back
//! (`--replay`), and `wrong.replay`: the first sword target hammered.

use hunt::course::{Skill, run};
use sim::targetcourses::COURSES;

fn seconds(frames: u32) -> String {
    let cs = frames as u64 * 100 / sim::TICK_HZ as u64;
    format!("{}.{:02}", cs / 100, cs % 100)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let trace: Option<usize> = args
        .iter()
        .position(|a| a == "--trace")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok());
    let save: Option<&String> = args
        .iter()
        .position(|a| a == "--save")
        .and_then(|i| args.get(i + 1));
    if let Some(dir) = save {
        let _ = std::fs::write(format!("{dir}/wrong.replay"), wrong());
    }
    println!("course      good   hunter  beginner   (frames good)");
    for (n, c) in COURSES.iter().enumerate() {
        let good = run(n, Skill::Good, 60 * 90);
        let new = run(n, Skill::Beginner, 60 * 240);
        if let Some(dir) = save {
            let _ = std::fs::write(format!("{dir}/{}.replay", c.slug), good.tape.to_text());
        }
        let show = |t: Option<u32>| t.map_or("--".to_string(), seconds);
        println!(
            "{:8} {:>7} {:>8} {:>9}   {}",
            c.slug,
            show(good.time),
            seconds(c.hunter()),
            show(new.time),
            good.time.unwrap_or(0),
        );
        if trace == Some(n) {
            let mut w = sim::World::yard([c.class], n);
            let mut last = String::new();
            let shown = if args.iter().any(|a| a == "--new") {
                &new
            } else {
                &good
            };
            for (f, input) in shown.inputs.iter().enumerate() {
                w.advance([*input]);
                let left: Vec<i16> = w
                    .critters
                    .iter()
                    .take(c.targets.len())
                    .map(|t| t.health)
                    .collect();
                let p = &w.players[0];
                let line = format!("{left:?}");
                if line != last || f % 240 == 0 {
                    println!(
                        "  {f:5} {line} at ({:.1}, {:.1}, {:.1}) {:?}",
                        p.pos.x.to_f32_for_render(),
                        p.pos.y.to_f32_for_render(),
                        p.pos.z.to_f32_for_render(),
                        p.action
                    );
                    last = line;
                }
            }
        }
    }
}

/// Walk up to the sword course's first target and hit it with the hammer:
/// the replay of a wrong blow being answered.
fn wrong() -> String {
    use sim::input::Input;
    let mut w = sim::World::yard([sim::Class::Champion], 0);
    let mut tape = sim::replay::Tape::begin(&w, "hunt::targets");
    let mut pressed = 0;
    for _ in 0..360 {
        let p = w.players[0];
        let to = w.critters[0].body(w.critters.sp()).middle();
        let d = to.sub(p.pos);
        let aim = hunt::turns_to_aim(sim::math::atan2_turns(d.z, d.x));
        let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, to);
        let near =
            sim::V3::new(d.x, sim::Fx::ZERO, d.z).flat_len().raw() < sim::Fx::ratio(18, 10).raw();
        let bits = if !near {
            Input::W
        } else {
            pressed += 1;
            if (30..33).contains(&pressed) {
                Input::MIDDLE
            } else {
                0
            }
        };
        let input = Input::looking_at(bits, aim, pitch);
        tape.record(w.frame, [input]);
        w.advance([input]);
    }
    tape.finish(&w);
    tape.to_text()
}
