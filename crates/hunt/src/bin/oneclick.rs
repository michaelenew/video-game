//! **A class with one click, then two, against one small thing**
//! (`hunt::oneclick`, `docs/world/first-hour/one-click.md`).
//!
//!     cargo run --release -p hunt --bin oneclick                 (the table)
//!     cargo run --release -p hunt --bin oneclick -- --kind 4     (another bred row)
//!     cargo run --release -p hunt --bin oneclick -- --seeds 5 --class champion
//!     cargo run --release -p hunt --bin oneclick -- --learn      (what each click does)
//!     cargo run --release -p hunt --bin oneclick -- --meter      (the Dual mage's bars)
//!     cargo run --release -p hunt --bin oneclick -- --sizes      (how tall the bred rows are)
//!
//! `--clicks L,LM` asks for those sets rather than the first and the first two
//! of `sim::moves::click_order`; `--health 1,2` how many times the animal's
//! own health it has.

use hunt::duel::Level;
use hunt::oneclick::{self, Foe, Pattern, Run, set_name};
use sim::moves::{CLICK_LEFT, CLICK_MIDDLE, CLICK_RIGHT};
use sim::{Class, Input, World};

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn flag(name: &str) -> bool {
    std::env::args().any(|a| a == name)
}

fn parse_set(s: &str) -> u8 {
    s.chars().fold(0, |set, c| {
        set | match c.to_ascii_uppercase() {
            'L' => CLICK_LEFT,
            'M' => CLICK_MIDDLE,
            'R' => CLICK_RIGHT,
            _ => 0,
        }
    })
}

fn show_patterns(p: &[Pattern]) {
    for p in p {
        let b = oneclick::BUTTONS
            .iter()
            .find(|b| b.0 == p.button)
            .unwrap()
            .2;
        println!(
            "      {b} held {:2}f at the {:6}: {:2}..{:2} m, {:3} damage, first at {:3}f, busy {:3}f",
            p.hold,
            if p.low { "feet" } else { "middle" },
            p.near,
            p.far,
            p.damage,
            p.hit_at,
            p.busy
        );
    }
}

fn median(mut v: Vec<u32>) -> Option<u32> {
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

fn row(runs: &[Run]) -> String {
    let n = runs.len() as f32;
    let won = runs.iter().filter(|r| r.won).count();
    let died = runs.iter().filter(|r| r.died).count();
    let secs = median(runs.iter().filter(|r| r.won).map(|r| r.frames).collect())
        .map_or("-".into(), |f| format!("{:.0}", f as f32 / 60.0));
    let lost = runs
        .iter()
        .map(|r| r.lost as f32 * 100.0 / r.full.max(1) as f32)
        .sum::<f32>()
        / n;
    let own = runs
        .iter()
        .map(|r| r.own as f32 * 100.0 / r.full.max(1) as f32)
        .sum::<f32>()
        / n;
    let hits = runs.iter().map(|r| r.hits as f32).sum::<f32>() / n;
    let own = if own >= 0.5 {
        format!(" ({own:.0}% own)")
    } else {
        String::new()
    };
    format!(
        "{won:2}/{:<2} | {died:2} | {secs:>4} | {lost:3.0}%{own} | {hits:4.1}",
        runs.len()
    )
}

/// The Dual mage with one click against a body that stands still: the bars
/// and her health as time goes, then left alone.
fn meter() {
    for (name, button, hold) in [
        ("dark, tapped", Input::LEFT, 2u32),
        ("dark, held", Input::LEFT, 100_000),
        ("dark, held and let go", Input::LEFT, 90),
    ] {
        println!("{name}: click for 40 s on nothing, then hands off for 40 s");
        let mut w = World::with_classes([Class::DualMage; 2]);
        w.players[1].health = 0;
        w.players[0].kit = sim::salvage::Carry::graduate(CLICK_LEFT);
        let full = w.players[0].health;
        for f in 0..4800u32 {
            let pressing = f < 2400
                && match hold {
                    2 => f % 30 < 2,
                    90 => f % 150 < 90,
                    _ => true,
                };
            let bits = if pressing { button } else { 0 };
            w.advance([Input::new(bits), Input::default()]);
            if f % 240 == 239 {
                let p = &w.players[0];
                let (dark, light) = sim::dual::bars(p).expect("a Dual mage");
                println!(
                    "   {:3} s: dark {:3} light {:3}, health {}/{full}",
                    (f + 1) / 60,
                    dark.to_int(),
                    light.to_int(),
                    p.health
                );
            }
        }
    }
}

fn main() {
    if flag("--meter") {
        meter();
        return;
    }
    if flag("--sizes") {
        for kind in 0..sim::breed::world::KINDS {
            let (len, top) = sim::breed::world::size_of(kind);
            println!(
                "row {kind:2}: {:.2} m long, {:.2} m high, health {}, {}",
                len.raw() as f32 / 65536.0,
                top.raw() as f32 / 65536.0,
                sim::breed::world::health_of(kind),
                sim::breed::bred::TABLE[kind].description
            );
        }
        return;
    }
    let seeds: u32 = arg("--seeds").and_then(|n| n.parse().ok()).unwrap_or(20);
    let classes: Vec<Class> = sim::class::MOVERS
        .into_iter()
        .filter(|c| {
            arg("--class").is_none_or(|n| c.name().to_lowercase().contains(&n.to_lowercase()))
        })
        .collect();
    let kind: usize = arg("--kind")
        .and_then(|n| n.parse().ok())
        .unwrap_or(oneclick::FLASHER);
    // `--health 1,2`: the animal's health, so many times over.
    let foes: Vec<Foe> = arg("--health")
        .unwrap_or("1,2".into())
        .split(',')
        .filter_map(|n| n.parse().ok())
        .map(|health| Foe { kind, health })
        .collect();
    println!(
        "| class | clicks | against | player | won | died | secs (median win) | health lost | hits |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for class in classes {
        let sets: Vec<u8> = match arg("--clicks") {
            Some(s) => s.split(',').map(parse_set).collect(),
            None => vec![
                sim::moves::first_clicks(class, 1),
                sim::moves::first_clicks(class, 2),
            ],
        };
        for set in sets {
            let patterns = oneclick::learn(class, set);
            if flag("--learn") {
                println!("{} {}:", class.name(), set_name(set));
                show_patterns(&patterns);
                continue;
            }
            for &foe in &foes {
                for level in [Level::Beginner, Level::Normal] {
                    let runs: Vec<Run> = (0..seeds)
                        .map(|seed| oneclick::play(class, set, &patterns, foe, level, seed))
                        .collect();
                    println!(
                        "| {} | {} | {} | {} | {} |",
                        class.name(),
                        set_name(set),
                        foe.name(),
                        level.name(),
                        row(&runs)
                    );
                }
            }
        }
    }
}
