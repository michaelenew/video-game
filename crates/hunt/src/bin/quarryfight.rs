//! Play the scripted hunter against the quarry's tail, and say how it goes.
//!
//! **This is the opening's tail, not the first hunt's animal** (bred kind 65, Harrowgate): for that
//! use `bredfight --kind 65`. The two were mistaken on 2027-01-02; the tail's tables are identical
//! with knockdown on or off (docs/context/creatures/first-hunt-knockdown.md).
//!
//!     cargo run --release -p hunt --bin quarryfight
//!     cargo run --release -p hunt --bin quarryfight -- --class champion --fights 4
//!     cargo run --release -p hunt --bin quarryfight -- --ambush --fights 1
//!
//! A row is a class played one way: `beginner` and `normal`
//! (`hunt::duel::Level`), `plan` (as well as the plan can), and `heedless`
//! (the plan, which never dodges, jumps or steps aside). Each fight is a seed
//! and a starting distance, up to `--limit` frames (180 s).
//!
//! `--crew` sends all five that move at it at once, friendly fire off, and
//! says how it went and who fell; `--crew 2` sends two, the classes taken in
//! turn. Whose blow did what is not said: the simulation keeps no such count,
//! and it cannot be read off from outside. `--more 40` and `--hastes 20` try
//! what each hunter after the first adds, in hundredths. `--times 3` gives the tail three times its
//! health and each plate three times its worth, to ask what a crew's animal
//! would need; it changes nothing that is committed. `--line` fights it on the
//! trial line, where the ground breaks over it, and not on the flat;
//! `--swapped` starts them on either as they start on the other.

use hunt::duel::Level;
use hunt::quarry::{self, CrewFight, Fight, How};
use sim::oven::Scalar;

const STANDOFFS: [i32; 4] = [14, 20, 28, 36];

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn main() {
    if let Some(times) = arg("--times").and_then(|n| n.parse::<i32>().ok()) {
        for knob in [Scalar::QuarryHealth, Scalar::QuarryPlateTakes] {
            let raw = sim::oven::scalar(knob);
            sim::oven::set_scalar(knob, raw * times);
        }
    }
    // Shares, in hundredths, tried without being committed.
    for (flag, knob) in [
        ("--more", Scalar::QuarryMore),
        ("--hastes", Scalar::QuarryHastes),
    ] {
        if let Some(n) = arg(flag).and_then(|n| n.parse::<i64>().ok()) {
            sim::oven::set_scalar(knob, (n * 65536 / 100) as i32);
        }
    }
    // `--set QuarryShock=5.5`: any knob, tried without being committed; a
    // whole number for a count, with a point for a length or a share.
    let args: Vec<String> = std::env::args().collect();
    for pair in args.windows(2).filter(|w| w[0] == "--set") {
        let (name, value) = pair[1].split_once('=').expect("--set Name=value");
        let knob = *Scalar::ALL
            .iter()
            .find(|k| format!("{k:?}") == name)
            .expect("no such knob");
        let raw = match value.parse::<i32>() {
            Ok(n) => n,
            Err(_) => (value.parse::<f64>().expect("a number") * 65536.0) as i32,
        };
        sim::oven::set_scalar(knob, raw);
    }
    let fights: u32 = arg("--fights").and_then(|n| n.parse().ok()).unwrap_or(20);
    let limit: u32 = arg("--limit")
        .and_then(|n| n.parse().ok())
        .unwrap_or(60 * 180);
    let only = arg("--class").map(|n| n.to_lowercase());
    let line = args.iter().any(|a| a == "--line");
    let swapped = args.iter().any(|a| a == "--swapped");
    let ambush = args.iter().any(|a| a == "--ambush");
    if ambush && (line || swapped) {
        eprintln!("The ambush has its own ground and formation. Omit --line and --swapped.");
        std::process::exit(2);
    }
    let players: [(&str, How); 5] = [
        (
            "beginner",
            How {
                by: Some(Level::Beginner.skill()),
                heedless: false,
                line,
                swapped,
                ambush,
            },
        ),
        (
            "normal",
            How {
                by: Some(Level::Normal.skill()),
                heedless: false,
                line,
                swapped,
                ambush,
            },
        ),
        (
            "expert",
            How {
                by: Some(Level::Expert.skill()),
                heedless: false,
                line,
                swapped,
                ambush,
            },
        ),
        (
            "plan",
            How {
                line,
                swapped,
                ambush,
                ..How::default()
            },
        ),
        (
            "heedless",
            How {
                by: None,
                heedless: true,
                line,
                swapped,
                ambush,
            },
        ),
    ];
    if std::env::args().any(|a| a == "--crew") {
        let crew = arg("--crew").and_then(|n| n.parse().ok()).unwrap_or(5);
        crews(crew, &players, fights, limit);
        return;
    }
    println!(
        "| class | player | won | lost | unfinished | s (all fights) | taken | dealt | plates off | cracked, still on | swings | hits | dodges / jumps | downed | down s | hurt by: burst, slam body, shake, sweep, thrown earth and trees |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for class in sim::class::MOVERS {
        if only
            .as_ref()
            .is_some_and(|n| !class.name().to_lowercase().contains(n))
        {
            continue;
        }
        for (name, how) in players {
            let all: Vec<Fight> = (0..fights)
                .map(|k| {
                    let at = STANDOFFS[k as usize % STANDOFFS.len()];
                    quarry::play(class, how, k / STANDOFFS.len() as u32, at, limit)
                })
                .collect();
            let n = all.len().max(1) as f32;
            let mean = |f: fn(&Fight) -> f32| all.iter().map(f).sum::<f32>() / n;
            let won = all.iter().filter(|f| f.won).count();
            let lost = all.iter().filter(|f| f.lost).count();
            let total: i32 = all.iter().map(|f| f.taken).sum();
            let share = |i: usize| 100 * all.iter().map(|f| f.from[i]).sum::<i32>() / total.max(1);
            println!(
                "| {} | {name} | {won} | {lost} | {} | {:.0} | {:.0} | {:.0} | {:.1} | {:.1} | {:.0} | {:.0} | {:.0} / {:.0} | {:.2} | {:.1} | {}%, {}%, {}%, {}%, {}% |",
                class.name(),
                all.len() - won - lost,
                mean(|f| f.frames as f32 / 60.0),
                mean(|f| f.taken as f32),
                mean(|f| f.dealt as f32),
                mean(|f| f.broken as f32),
                mean(|f| f.cracked as f32),
                mean(|f| f.swings as f32),
                mean(|f| f.landed as f32),
                mean(|f| f.dodges as f32),
                mean(|f| f.jumps as f32),
                mean(|f| f.downed as f32),
                mean(|f| f.down_frames as f32 / 60.0),
                share(0),
                share(1),
                share(2),
                share(3),
                share(4),
            );
        }
    }
}

/// The crew's hunts, a table of fights and one of who fell in them.
fn crews(crew: usize, players: &[(&str, How)], fights: u32, limit: u32) {
    let crew = crew.clamp(1, 5);
    let all: Vec<(&str, Vec<CrewFight>)> = players
        .iter()
        .map(|&(name, how)| {
            let played = (0..fights)
                .map(|k| {
                    let at = STANDOFFS[k as usize % STANDOFFS.len()];
                    let seed = k / STANDOFFS.len() as u32;
                    quarry::play_crew(crew, k as usize, how, seed, at, limit)
                })
                .collect();
            (name, played)
        })
        .collect();
    println!(
        "| crew of {crew} | won | lost | unfinished | s (all) | s (won) | plates off | dealt | down at the end of a win | most blows running at one | hurt by: burst, slam body, shake, sweep, roll, thrown earth and trees |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    let mean = |v: &mut dyn Iterator<Item = f32>| {
        let (mut sum, mut n) = (0.0, 0);
        for x in v {
            (sum, n) = (sum + x, n + 1);
        }
        sum / n.max(1) as f32
    };
    let down = |f: &CrewFight| f.fell.iter().flatten().count() as f32;
    for (name, played) in &all {
        let won = played.iter().filter(|f| f.won).count();
        let lost = played.iter().filter(|f| f.lost).count();
        let total: i32 = played.iter().flat_map(|f| f.from).sum();
        let share = |i: usize| 100 * played.iter().map(|f| f.from[i]).sum::<i32>() / total.max(1);
        println!(
            "| {name} | {won} | {lost} | {} | {:.0} | {:.0} | {:.1} | {:.0} | {:.1} | {} | {}%, {}%, {}%, {}%, {}%, {}% |",
            played.len() - won - lost,
            mean(&mut played.iter().map(|f| f.frames as f32 / 60.0)),
            mean(
                &mut played
                    .iter()
                    .filter(|f| f.won)
                    .map(|f| f.frames as f32 / 60.0)
            ),
            mean(&mut played.iter().map(|f| f.broken as f32)),
            mean(&mut played.iter().map(|f| f.dealt as f32)),
            mean(&mut played.iter().filter(|f| f.won).map(down)),
            played.iter().map(|f| f.running).max().unwrap_or(0),
            share(0),
            share(1),
            share(2),
            share(3),
            share(4),
            share(5),
        );
    }
    if crew < 5 {
        return;
    }
    println!();
    println!("| crew | class | fell, of the fights | at (s, mean) | share of the blows aimed |");
    println!("|---|---|---|---|---|");
    for (name, played) in &all {
        let aimed: u32 = played.iter().flat_map(|f| f.at).sum();
        for (i, class) in quarry::CREW.iter().enumerate() {
            println!(
                "| {name} | {} | {} | {:.0} | {}% |",
                class.name(),
                played.iter().filter(|f| f.fell[i].is_some()).count(),
                mean(
                    &mut played
                        .iter()
                        .filter_map(|f| f.fell[i])
                        .map(|f| f as f32 / 60.0)
                ),
                100 * played.iter().map(|f| f.at[i]).sum::<u32>() / aimed.max(1),
            );
        }
    }
}
