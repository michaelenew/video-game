//! Play the scripted hunter against the quarry's tail, and say how it goes.
//!
//!     cargo run --release -p hunt --bin quarryfight
//!     cargo run --release -p hunt --bin quarryfight -- --class champion --fights 4
//!
//! A row is a class played one way: `beginner` and `normal`
//! (`hunt::duel::Level`), `plan` (as well as the plan can), and `heedless`
//! (the plan, which never dodges, jumps or steps aside). Each fight is a seed
//! and a starting distance, up to `--limit` frames (180 s).

use hunt::duel::Level;
use hunt::quarry::{self, Fight, How};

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
    let fights: u32 = arg("--fights").and_then(|n| n.parse().ok()).unwrap_or(20);
    let limit: u32 = arg("--limit")
        .and_then(|n| n.parse().ok())
        .unwrap_or(60 * 180);
    let only = arg("--class").map(|n| n.to_lowercase());
    let players: [(&str, How); 4] = [
        (
            "beginner",
            How {
                by: Some(Level::Beginner.skill()),
                heedless: false,
            },
        ),
        (
            "normal",
            How {
                by: Some(Level::Normal.skill()),
                heedless: false,
            },
        ),
        ("plan", How::default()),
        (
            "heedless",
            How {
                by: None,
                heedless: true,
            },
        ),
    ];
    println!(
        "| class | player | won | lost | unfinished | s (all fights) | taken | dealt | plates off | cracked, still on | swings | hits | dodges / jumps | hurt by: burst, slam body, shake, sweep |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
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
            let share = |i: usize| {
                100 * all.iter().map(|f| f.from[i]).sum::<i32>() / total.max(1)
            };
            println!(
                "| {} | {name} | {won} | {lost} | {} | {:.0} | {:.0} | {:.0} | {:.1} | {:.1} | {:.0} | {:.0} | {:.0} / {:.0} | {}%, {}%, {}%, {}% |",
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
                share(0),
                share(1),
                share(2),
                share(3),
            );
        }
    }
}
