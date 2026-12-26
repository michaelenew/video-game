//! Run the creature generator's search and bake its table.
//!
//!     cargo run --release -p sim --bin generate               # write crates/sim/src/breed/bred.rs
//!     cargo run --release -p sim --bin generate -- --print    # also print both dozens
//!     cargo run --release -p sim --bin generate -- --dry [--rounds N] [--seed N]
//!                                                              # search and print, write nothing
//!
//! The search (`breed::search`) is deterministic: the same command writes the
//! same file on every machine. `tests/generate.rs` fails if the committed
//! file is not what this writes. See
//! `docs/world/creatures/generator/first-proof.md`.

use sim::breed::School;
use sim::breed::habitat::PLACES;
use sim::breed::search::{self, Config, decimal};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cfg = search::CONFIG;
    let dry = args.iter().any(|a| a == "--dry");
    let print = dry || args.iter().any(|a| a == "--print");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--rounds" => {
                cfg.rounds = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(cfg.rounds);
                i += 1;
            }
            "--seed" => {
                cfg.seed = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(cfg.seed);
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    let Config { seed, rounds } = cfg;
    let started = Instant::now();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let out = search::run_on(&cfg, threads);
    let took = started.elapsed();
    let s = out.stats;
    println!(
        "seed {seed}, {rounds} rounds: {} candidates ({} duplicates, {} not worth measuring, {} over budget); cells filled {} / {} of 150; wanted cells filled {} / {}; {} ms",
        s.candidates,
        s.duplicates,
        s.spared,
        s.overflowed,
        s.filled[0],
        s.filled[1],
        s.wanted[0],
        s.wanted[1],
        took.as_millis()
    );
    println!(
        "kinds chosen: {} in the Underfall, {} in the Great Wood; kept {} and {} of at most {}",
        s.found[0],
        s.found[1],
        s.kept[0],
        s.kept[1],
        sim::breed::habitat::MAX_KINDS
    );
    println!(
        "the Underfall's table was re-stocked in {} rounds, {} kinds the ecology lets die put back for ones it carries",
        s.restocked.0, s.restocked.1
    );
    for (p, place) in PLACES.iter().enumerate() {
        let mine: Vec<_> = out
            .entries
            .iter()
            .filter(|e| e.place == p && e.name.is_empty())
            .collect();
        let mut line = String::new();
        for school in School::ALL.iter().skip(1) {
            let n = mine
                .iter()
                .filter(|e| e.genome.organ.primary() == *school)
                .count();
            if n > 0 {
                line.push_str(&format!(" {} {n}", school.name()));
            }
        }
        let accents = mine
            .iter()
            .filter(|e| e.genome.organ.accent() != School::None)
            .count();
        println!(
            "{}: {} kinds, magical:{} (with an accent: {accents})",
            place.name,
            mine.len(),
            line
        );
    }
    if print {
        for e in &out.entries {
            println!(
                "{:<10} {:<24} fit {} plaus {} reads {} total {}  [{}] {}{}",
                PLACES[e.place].name,
                if e.name.is_empty() {
                    e.cell.name()
                } else {
                    format!("{} {}", e.name, e.cell.name())
                },
                decimal(e.score.fit, 2),
                decimal(e.score.plausible, 2),
                decimal(e.score.reads, 2),
                decimal(e.score.total, 2),
                sim::breed::shape::Plan::of(&e.genome).name(),
                e.description,
                if e.want.is_empty() { "" } else { "  [wanted]" }
            );
        }
    }
    if dry {
        return;
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/breed/bred.rs");
    std::fs::write(path, search::emit(&out))
        .unwrap_or_else(|e| panic!("could not write {path}: {e}"));
    println!("crates/sim/src/breed/bred.rs");
}
