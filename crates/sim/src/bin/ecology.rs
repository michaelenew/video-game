//! Run the ecology of the generator's places and bake where each kind lives.
//!
//!     cargo run --release -p sim --bin ecology              # write the baked table, the data and the tables
//!     cargo run --release -p sim --bin ecology -- --dry     # run and print, write nothing
//!
//! Writes `crates/sim/src/breed/ecology_baked.rs` (what `homes` reads),
//! `docs/world/creatures/generator/ecology/{underfall,wood}.json` (what
//! `scripts/ecology-sheet.py` draws) and `.../ecology/tables.md` (the tables
//! of `docs/world/creatures/generator/ecology.md`). The run is
//! deterministic: the same command writes the same files on every machine.
//! `tests/ecology.rs` fails if the committed table is not what this writes.

use sim::breed::ecology::{EDGE, FOOD_NAMES, Model, PLAN, bite};
use sim::breed::ecology_bake::{Baked, emit, rows_of, run_all};
use sim::breed::ecology_place::{Placement, Source, field};
use sim::breed::habitat::Feeding;
use std::fmt::Write;
use std::time::Instant;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn short(m: &Model, j: usize) -> String {
    format!(
        "{}{:02}{}",
        if m.place == 0 { "U" } else { "W" },
        j,
        if m.members[j].row.is_none() { "m" } else { "" }
    )
}

fn json(b: &Baked, p: usize) -> String {
    let rep = &b.reports[p];
    let m = &rep.model;
    let pl = &b.placements[p];
    let mut o = String::new();
    let _ = write!(
        o,
        "{{\n \"place\": \"{}\",\n \"nodes\": [\n",
        if p == 0 { "Underfall" } else { "Great Wood" }
    );
    for (i, mem) in m.members.iter().enumerate() {
        let t = &mem.traits;
        let (died, cause) = match &mem.died {
            Some((s, c)) if !rep.lives(i) => (*s as i64, m.cause_words(c)),
            _ => (-1, String::new()),
        };
        let _ = writeln!(
            o,
            "  {{\"id\": {i}, \"name\": \"{}\", \"cell\": \"{}\", \"feeding\": \"{}\", \"band\": \"{}\", \"mutant\": {}, \"lives\": {}, \"count\": {}, \"died\": {died}, \"cause\": \"{}\", \"len\": {}, \"den\": [{}, {}], \"feed\": [{}, {}], \"radius\": {}, \"haunt\": \"{:?}\"}}{}",
            short(m, i),
            t.cell.name(),
            t.cell.feeding.name(),
            t.cell.band.name(),
            mem.row.is_none(),
            rep.lives(i),
            rep.settled(i),
            esc(&cause),
            t.len,
            pl[i].den.0,
            pl[i].den.1,
            pl[i].feed.0,
            pl[i].feed.1,
            pl[i].radius,
            pl[i].haunt,
            if i + 1 < m.members.len() { "," } else { "" }
        );
    }
    o.push_str(" ],\n \"edges\": [\n");
    let mut first = true;
    for i in 0..m.members.len() {
        for j in 0..m.members.len() {
            if m.bite[i][j] >= EDGE
                && let Ok(bt) = bite(&m.members[i].traits, &m.members[j].traits, &m.hab)
            {
                if !first {
                    o.push_str(",\n");
                }
                first = false;
                let _ = write!(
                    o,
                    "  {{\"from\": {i}, \"to\": {j}, \"ease\": {}, \"why\": \"{}\"}}",
                    bt.ease,
                    esc(bt.why)
                );
            }
        }
    }
    o.push_str("\n ],\n \"base\": [\n");
    let mut first = true;
    for i in 0..m.members.len() {
        let mut rows: Vec<(String, i64)> = (0..3)
            .filter(|&f| m.base[i][f] > 0)
            .map(|f| (FOOD_NAMES[f].to_string(), m.base[i][f]))
            .collect();
        if m.carrion[i] > 0 {
            rows.push(("carrion".to_string(), m.carrion[i]));
        }
        for (food, ease) in rows {
            if !first {
                o.push_str(",\n");
            }
            first = false;
            let _ = write!(
                o,
                "  {{\"node\": {i}, \"food\": \"{food}\", \"ease\": {ease}}}"
            );
        }
    }
    o.push_str("\n ],\n \"spots\": [");
    for (n, s) in b.grounds[p].spots.iter().enumerate() {
        if n > 0 {
            o.push(',');
        }
        let _ = write!(o, "[{},{},{}]", s.x, s.z, if s.wet { 1 } else { 0 });
    }
    o.push_str("],\n \"giants\": [");
    if p == 1 {
        for (n, g) in sim::arena::wood::GIANTS.iter().enumerate() {
            if n > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{}]", g.x / 100, g.z / 100, g.radius / 100);
        }
    }
    o.push_str("],\n \"fields\": [");
    let sources: &[Source] = if p == 0 {
        &[Source::Mat, Source::Spill]
    } else {
        &[Source::Grass, Source::Litter]
    };
    for (n, s) in b.grounds[p].spots.iter().enumerate() {
        if n > 0 {
            o.push(',');
        }
        let _ = write!(
            o,
            "[{}]",
            sources
                .iter()
                .map(|k| field(*k, s).to_string())
                .collect::<Vec<_>>()
                .join(",")
        );
    }
    o.push_str("]\n}\n");
    o
}

fn tables(b: &Baked, ms: [u128; 2]) -> String {
    let mut o = String::new();
    for p in 0..2 {
        let rep = &b.reports[p];
        let m = &rep.model;
        let pl: &Vec<Placement> = &b.placements[p];
        let alive = |j: usize| rep.lives(j);
        let rows = rows_of(p).len();
        let kept = (0..rows).filter(|&i| rep.lives(i)).count();
        let _ = writeln!(
            o,
            "### {}\n",
            if p == 0 {
                "The Underfall"
            } else {
                "The Great Wood"
            }
        );
        let _ = writeln!(
            o,
            "Model run: {} seasons, {} ms. Kept {kept} of {rows} table rows, {} died out, {} mutants came in ({} alive at the end), {} died-out kinds had no mutant found.\n",
            rep.seasons,
            ms[p],
            rows - kept,
            rep.replacements.len(),
            rep.replacements
                .iter()
                .filter(|r| rep.lives(r.member))
                .count(),
            rep.failures.len()
        );
        o.push_str("| Kind | Diet | Eats | Eaten by | Settled count | Den | Feeding ground | Fate |\n|---|---|---|---|---|---|---|---|\n");
        for i in 0..m.members.len() {
            let t = &m.members[i].traits;
            let mut eats_s: Vec<String> = (0..m.members.len())
                .filter(|&j| alive(j) && m.bite[i][j] >= 200)
                .take(4)
                .map(|j| short(m, j))
                .collect();
            if t.cell.feeding != Feeding::Hunt {
                for f in 0..3 {
                    if m.base[i][f] >= 250 {
                        eats_s.push(FOOD_NAMES[f].to_string());
                    }
                }
                if m.carrion[i] > 0 {
                    eats_s.push("carrion".to_string());
                }
            }
            let by: Vec<String> = (0..m.members.len())
                .filter(|&q| alive(q) && m.bite[q][i] >= 200)
                .take(4)
                .map(|q| short(m, q))
                .collect();
            let fate = if rep.lives(i) {
                if m.members[i].row.is_none() {
                    let r = rep
                        .replacements
                        .iter()
                        .find(|r| r.member == i)
                        .expect("a replacement");
                    format!(
                        "mutant of {} (season {}), replaces {}",
                        short(m, r.parent),
                        r.season,
                        short(m, r.replaces)
                    )
                } else {
                    "kept".to_string()
                }
            } else {
                let (s, c) = m.members[i].died.as_ref().expect("a death");
                format!("died out, season {s}: {}", m.cause_words(c))
            };
            let _ = writeln!(
                o,
                "| {} | {} | {} | {} | {} | ({}, {}): {} | ({}, {}), r {} m: {} | {} |",
                m.name(i),
                t.cell.feeding.name(),
                if eats_s.is_empty() {
                    "nothing".to_string()
                } else {
                    eats_s.join(", ")
                },
                if by.is_empty() {
                    "-".to_string()
                } else {
                    by.join(", ")
                },
                if rep.lives(i) { rep.settled(i) } else { 0 },
                pl[i].den.0,
                pl[i].den.1,
                pl[i].dens_at,
                pl[i].feed.0,
                pl[i].feed.1,
                pl[i].radius,
                pl[i].feeds_on,
                fate
            );
        }
        o.push('\n');
    }
    o
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dry = args.iter().any(|a| a == "--dry");
    if args.iter().any(|a| a == "--spots") {
        let g = sim::breed::ecology_place::Ground::underfall();
        let dry = g.spots.iter().filter(|s| !s.wet && s.wall.is_none());
        println!(
            "{} spots: dry {}, not shore {}, not tight {}, both {}",
            g.spots.len(),
            dry.clone().count(),
            dry.clone().filter(|s| !s.shore).count(),
            dry.clone().filter(|s| !s.tight).count(),
            dry.filter(|s| !s.shore && !s.tight).count()
        );
        return;
    }
    let started = Instant::now();
    let b = run_all(&PLAN);
    let took = started.elapsed();
    println!(
        "ecology run: seed {}, {} seasons, cap {} a place: {} ms",
        PLAN.seed,
        PLAN.seasons,
        PLAN.cap,
        took.as_millis()
    );
    #[allow(clippy::needless_range_loop)]
    for p in 0..2 {
        let rep = &b.reports[p];
        let rows = rows_of(p).len();
        let kept = (0..rows).filter(|&i| rep.lives(i)).count();
        println!(
            "  {}: {} rows, {} kept, {} died out, {} mutants ({} alive), {} with none found",
            if p == 0 { "Underfall" } else { "Great Wood" },
            rows,
            kept,
            rows - kept,
            rep.replacements.len(),
            rep.replacements
                .iter()
                .filter(|r| rep.lives(r.member))
                .count(),
            rep.failures.len()
        );
    }
    let per = [took.as_millis() / 2; 2];
    if dry {
        print!("{}", tables(&b, per));
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let baked = root.join("src/breed/ecology_baked.rs");
    std::fs::write(&baked, emit(&b)).expect("write the baked table");
    println!("wrote {}", baked.display());
    let docs = root.join("../../docs/world/creatures/generator/ecology");
    std::fs::create_dir_all(&docs).expect("the doc directory");
    for (p, name) in ["underfall", "wood"].iter().enumerate() {
        std::fs::write(docs.join(format!("{name}.json")), json(&b, p)).expect("write the data");
    }
    std::fs::write(docs.join("tables.md"), tables(&b, per)).expect("write the tables");
    println!("wrote {}", docs.display());
}
