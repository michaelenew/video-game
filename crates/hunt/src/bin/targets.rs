//! **The challenge courses, run**: the good scripted player's time, the
//! hunter's time made from it, and a beginner's.
//!
//!     cargo run --release -p hunt --bin targets
//!     cargo run --release -p hunt --bin targets -- --trace 1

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
    println!("course      good   hunter  beginner   (frames good)");
    for (n, c) in COURSES.iter().enumerate() {
        let good = run(n, Skill::Good, 60 * 90);
        let new = run(n, Skill::Beginner, 60 * 240);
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
