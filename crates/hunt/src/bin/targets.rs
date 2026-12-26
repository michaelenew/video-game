//! **The challenge courses' tuning report** (`hunt::course_report`,
//! `docs/world/first-hour/courses-method.md`).
//!
//!     cargo run --release -p hunt --bin targets
//!     cargo run --release -p hunt --bin targets -- champion
//!     cargo run --release -p hunt --bin targets -- --quick
//!     cargo run --release -p hunt --bin targets -- --trace 1
//!     cargo run --release -p hunt --bin targets -- --tapes /some/dir
//!
//! A word narrows it to the courses whose class or name holds it; `--quick`
//! runs a sixth of the shaky runs.

use hunt::course::{Skill, run};
use hunt::course_report::{PERSON_GUESS, RUNS, Row, STRENGTHS};
use sim::replay::class_slug;
use sim::targetcourses::COURSES;

fn seconds(frames: u32) -> String {
    let cs = frames as u64 * 100 / sim::TICK_HZ as u64;
    format!("{}.{:02}", cs / 100, cs % 100)
}

fn show(t: Option<u32>) -> String {
    t.map_or("--".to_string(), seconds)
}

fn trace(n: usize, beginner: bool) {
    let c = &COURSES[n];
    let ran = run(
        n,
        if beginner {
            Skill::Beginner
        } else {
            Skill::Good
        },
        60 * 120,
    );
    println!("{} {}: {}", class_slug(c.class), c.slug, show(ran.time));
    let mut w = sim::World::yard([c.class], n);
    let mut last = String::new();
    for (f, input) in ran.inputs.iter().enumerate() {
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--trace") {
        let n = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(0);
        trace(n, args.iter().any(|a| a == "--new"));
        return;
    }
    // `--tapes <dir>`: the good runner's run of each course, to be played
    // back in the game (`--replay`).
    if let Some(i) = args.iter().position(|a| a == "--tapes") {
        let dir = std::path::PathBuf::from(args.get(i + 1).map_or(".", |s| s.as_str()));
        for (n, c) in COURSES.iter().enumerate() {
            let ran = run(n, Skill::Good, 60 * 90);
            let name = format!("{}-{}.tape", class_slug(c.class), c.slug);
            if let Err(why) = std::fs::write(dir.join(&name), ran.tape.to_text()) {
                println!("{name}: {why}");
            }
        }
        return;
    }
    let runs = if args.iter().any(|a| a == "--quick") {
        RUNS / 6
    } else {
        RUNS
    };
    let wanted: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    println!(
        "Shaky hands, {runs} runs each: {}",
        STRENGTHS
            .map(|(name, level, wrong)| {
                let h = hunt::course_report::hands(level, wrong);
                format!(
                    "{name} (slop {} frames, look off {:.1} deg, wrong button {}%)",
                    h.slop,
                    h.aim as f32 * 360.0 / 65536.0,
                    h.wrong
                )
            })
            .join(", ")
    );
    println!("Each shaky cell: finished, middle time, fastest-slowest.");
    println!(
        "person? is a GUESS at a first clear: clean times {}.{:02}.",
        PERSON_GUESS / 100,
        PERSON_GUESS % 100
    );
    println!(
        "{:28} {:>6} {:>6} {:>7}  {:>26} {:>26} {:>26}  medals gold/silver/bronze   bars 1234",
        "course", "clean", "hunter", "person?", "light", "middle", "beginner"
    );
    for (n, c) in COURSES.iter().enumerate() {
        let name = format!("{} {}", class_slug(c.class), c.slug);
        if !wanted.is_empty() && !wanted.iter().any(|w| name.contains(w.as_str())) {
            continue;
        }
        let row = Row::of(n, runs);
        let shaky: Vec<String> = row
            .shaky
            .iter()
            .map(|s| {
                format!(
                    "{}/{} {} {}-{}",
                    s.finished(),
                    s.runs,
                    show(s.middle()),
                    show(s.best()),
                    show(s.worst())
                )
            })
            .collect();
        let medals = row.medals().map(show).join("/");
        let bars: String = row
            .bars()
            .iter()
            .map(|&ok| if ok { '.' } else { 'X' })
            .collect();
        println!(
            "{name:28} {:>6} {:>6} {:>7}  {:>26} {:>26} {:>26}  {medals:26}  {bars} {}",
            show(row.clean),
            seconds(c.hunter()),
            show(row.clean.map(|t| t * PERSON_GUESS / 100)),
            shaky[0],
            shaky[1],
            shaky[2],
            if row.bars().iter().all(|&b| b) {
                "PASS"
            } else {
                "FAIL"
            },
        );
        let refused: Vec<String> = row
            .refusals
            .iter()
            .map(|r| match r.spread.middle() {
                Some(t) => format!("{} {}", r.name, seconds(t)),
                None if r.spread.finished() > 0 => {
                    format!("{} {}/{}", r.name, r.spread.finished(), r.spread.runs)
                }
                None => format!("{} fails", r.name),
            })
            .collect();
        println!("{:28} refusing: {}", "", refused.join(", "));
        if c.class == sim::Class::DualMage {
            println!(
                "{:28} her burn on a beginner's first clear: {} of {} health",
                "",
                row.burn,
                sim::tuning::health_of(c.class)
            );
        }
        if row.medals_out_of_order() {
            println!(
                "{:28} MEDALS OUT OF ORDER: the clean runner is not the fastest",
                ""
            );
        }
        // The one good run the table's hunter's time comes from.
        let once = run(n, Skill::Good, 60 * 90).time;
        if once.is_some_and(|t| t != c.measured) {
            println!(
                "{:28} the table says {} frames and one good run takes {}",
                "",
                c.measured,
                once.unwrap_or(0)
            );
        }
    }
}
