//! Run the surface search (`breed::surface`) and write its table.
//!
//!     cargo run --release -p sim --bin surface               # write crates/sim/src/breed/bred_surface.rs
//!     cargo run --release -p sim --bin surface -- --dry [--rounds N] [--seed N]
//!
//! Deterministic, like `generate`; `tests/surface.rs` holds what the table must
//! be. `docs/world/creatures/generator/surface.md`.

use sim::breed::search::decimal;
use sim::breed::surface;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cfg = surface::CONFIG;
    let dry = args.iter().any(|a| a == "--dry");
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
    let t = Instant::now();
    let found = surface::search(&cfg);
    println!(
        "{} bodies in {:.1} s",
        found.len(),
        t.elapsed().as_secs_f32()
    );
    for f in &found {
        println!(
            "{:<28} threat {} total {} | {}",
            f.cell.name(),
            decimal(f.threat, 2),
            decimal(f.total, 2),
            f.description
        );
    }
    if !dry {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/breed/bred_surface.rs");
        std::fs::write(path, surface::emit(&found)).expect("write bred_surface.rs");
        println!("wrote {path}");
    }
}
