//! Play the scripted hunter against one of the Underfall's bred creatures.
//!
//!     cargo run --release -p hunt --bin bredfight -- --kind 10
//!     cargo run --release -p hunt --bin bredfight -- --kind 3 --repeats 5 --class champion
//!     cargo run --release -p hunt --bin bredfight          (the three: 3, 8, 10)
//!
//! `--kind` is a row of `sim::breed::bred::TABLE` (0 to 11 are the Underfall's
//! dozen). Prints, per fight, how it ended, how long it took, the damage each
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
        None => vec![3, 8, 10],
    };
    let repeats: u32 = arg("--repeats").and_then(|n| n.parse().ok()).unwrap_or(1);
    let limit: u32 = arg("--limit")
        .and_then(|n| n.parse().ok())
        .unwrap_or(60 * 120);
    for kind in kinds {
        let row = &sim::breed::bred::TABLE[kind];
        println!("kind {kind}: {}", row.description);
        for seed in 0..repeats {
            let f = bred::play(kind, class, seed, limit);
            println!(" {} seed {seed}:", f.class);
            show(&f);
        }
    }
}
