//! Play the scripted hunter against one of the Underfall's bred creatures.
//!
//!     cargo run --release -p hunt --bin bredfight -- --kind 10
//!     cargo run --release -p hunt --bin bredfight -- --kind 3 --repeats 5 --class champion
//!     cargo run --release -p hunt --bin bredfight          (the three: 3, 4, 20)
//!     cargo run --release -p hunt --bin bredfight -- --kind 0,1,2,...,28   (every kind: `fights.md`, round three)
//!
//! `--kind` is a row of `sim::breed::bred::TABLE` (0 to `world::KINDS - 1`, 28
//! as of round four, are the Underfall's). Prints, per fight, how it ended, how long it took, the damage each
//! way and what became of every move the creature began (`hunt::bred`).

use hunt::bred::{self, Fight};

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn show(f: &Fight) {
    let outcome = match (f.killed, f.died) {
        (Some(k), _) => format!("WON at frame {k} ({:.1} s)", k as f32 / 60.0),
        (_, Some(d)) => format!("LOST at frame {d} ({:.1} s)", d as f32 / 60.0),
        _ => format!(
            "UNRESOLVED after {} frames ({:.1} s)",
            f.frames,
            f.frames as f32 / 60.0
        ),
    };
    println!("  {outcome}; woke at {:?}", f.woke_at);
    println!(
        "  damage: creature {} -> {} (dealt {}), fighter {} -> {} (taken {})",
        f.creature_health.0,
        f.creature_health.1,
        f.creature_health.0 - f.creature_health.1,
        f.fighter_health.0,
        f.fighter_health.1,
        f.fighter_health.0 - f.fighter_health.1,
    );
    println!(
        "  its moves begun {}: reactable {}, begun with the fighter in its way {}, landed {}, answered (in the way, reactable, did not land) {}",
        f.starts, f.reactable, f.aimed_at_me, f.landed, f.answered
    );
    println!(
        "  the fighter: {} swings, {} blows landed on it, {} dodges",
        f.swings, f.hits_dealt, f.dodges
    );
    let (moves, n) = sim::breed::world::moves_of(f.kind);
    match f.first.and_then(|k| moves[k]) {
        Some(m) => println!("  opened with: {:?}", m.kind),
        None => println!("  opened with: nothing"),
    }
    for (k, (begun, landed)) in f.by_move.iter().enumerate().take(n) {
        let m = moves[k].unwrap();
        println!(
            "    {:10} startup {:3} active {:3} recovery {:3} damage {:3} reach {:5.1}: begun {begun}, landed {landed}",
            format!("{:?}", m.kind),
            m.startup,
            m.active,
            m.recovery,
            m.damage,
            m.reach.raw() as f32 / 65536.0
        );
    }
}

/// **M5, size against the whole kit** (`docs/design/monster-design.md`): how
/// tall each creature stands and where its soft places are, against what the
/// five movers reach -- standing, and at the top of their full hop.
fn m5(kinds: &[usize]) {
    let w = sim::World::with_classes([sim::Class::Champion; 2]);
    let chest = sim::tuning::cast_height();
    println!(
        "M5: heights in metres; a mover's chest is {:.2} m up on the floor and its hop adds the apex",
        chest.raw() as f32 / 65536.0
    );
    for class in sim::class::MOVERS {
        let hw = sim::World::with_classes([class; 2]);
        let poke = sim::moves::get(class, sim::state::SLOT_POKE);
        println!(
            "  {:14} apex {:.2} m, chest at the top of a hop {:.2} m, poke reaches {:.1} m",
            class.name(),
            hunt::jump_apex(class).raw() as f32 / 65536.0,
            hunt::jump_apex(class).add(chest).raw() as f32 / 65536.0,
            sim::state::live_reach(&hw.players[0], &poke).raw() as f32 / 65536.0
        );
    }
    let _ = w;
    for &kind in kinds {
        let (len, top) = sim::breed::world::size_of(kind);
        let (soft, at) = sim::breed::world::soft_places(kind);
        let low = sim::class::MOVERS
            .iter()
            .filter(|c| hunt::jump_apex(**c).add(chest).raw() < top.raw())
            .map(|c| c.name())
            .collect::<Vec<_>>();
        println!(
            "  kind {kind}: {:.2} m long, {:.2} m high, {} soft place(s){}; out of reach of a hop's chest for: {}",
            len.raw() as f32 / 65536.0,
            top.raw() as f32 / 65536.0,
            soft,
            if soft > 0 {
                format!(" (highest {:.2} m)", at.raw() as f32 / 65536.0)
            } else {
                String::new()
            },
            if low.is_empty() {
                "none".to_string()
            } else {
                low.join(", ")
            }
        );
    }
}

fn main() {
    let class = arg("--class")
        .and_then(|n| {
            sim::class::ALL_CLASSES
                .iter()
                .copied()
                .find(|c| c.name().to_lowercase().contains(&n.to_lowercase()))
        })
        .unwrap_or(sim::Class::Champion);
    let kinds: Vec<usize> = match arg("--kind") {
        Some(k) => k.split(',').filter_map(|s| s.trim().parse().ok()).collect(),
        None => vec![3, 4, 20],
    };
    if std::env::args().any(|a| a == "--m5") {
        m5(&kinds);
        return;
    }
    let novice = std::env::args().any(|a| a == "--novice");
    let repeats: u32 = arg("--repeats").and_then(|n| n.parse().ok()).unwrap_or(1);
    let limit: u32 = arg("--limit")
        .and_then(|n| n.parse().ok())
        .unwrap_or(60 * 120);
    for kind in kinds {
        let row = &sim::breed::bred::TABLE[kind];
        println!("kind {kind}: {}", row.description);
        for seed in 0..repeats {
            let f = bred::play_as(kind, class, novice, seed, limit);
            println!(" {} seed {seed}:", f.class);
            show(&f);
        }
    }
}
