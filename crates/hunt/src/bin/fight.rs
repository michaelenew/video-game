//! Play a scripted hunt and report on it.
//!
//!     cargo run -p hunt --bin fight
//!     cargo run -p hunt --bin fight -- --class bulwark --trace --repeats 5
//!     cargo run -p hunt --bin fight -- --species ridgeback
//!     cargo run -p hunt --bin fight -- --temper 3 --repeats 10
//!     cargo run -p hunt --bin fight -- --species hornback --arena crossing
//!     cargo run -p hunt --bin fight -- --species mireback --gamble
//!
//! Any species with a plan (`crates/hunt/src/plans/`); the Ridgeback by
//! default. `--temper <n>` fights it at a temper (`sim::temper`), as tuned by
//! default. `--arena <name>` fights it somewhere other than its own arena:
//! the Hornback's crossing is `--arena crossing`. `--gamble` plays the card's
//! second plan, the one that takes a risk the first will not (the Mireback's
//! `swallow_greed`), where it has one.
//!
//! `--novice [gear]` puts the first hunter in a Novice's kit
//! (`sim::salvage`), bare-handed or in what it took from the wreck, comma
//! separated: `--novice spear,jerkin`. It plays the class's own card, and
//! drinks no salves.
//!
//! `--hand` holds the hunters' reflexes to what a hand could send
//! (`hunt::hand::Governor`): no key flicker, no one-frame press, a look that
//! turns rather than snaps.
//!
//! The point is not the outcome. It is the eight or nine numbers underneath
//! it, which are what turn "the fight feels off" into a thing you can point at.

use hunt::{Outcome, play_card_dressed};
use sim::salvage::{Armour, Carry, Piece, Weapon};

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn has(flag: &str) -> bool {
    std::env::args().any(|a| a == flag)
}

/// The Recruit's kit `--novice` asks for; none at all without it.
fn kit() -> Option<Carry> {
    if !has("--novice") {
        return None;
    }
    let mut kit = Carry::NONE;
    let gear = arg("--novice").filter(|g| !g.starts_with("--"));
    for name in gear.iter().flat_map(|g| g.split(',')) {
        let piece = match name {
            "spear" => Piece::Weapon(Weapon::Spear),
            "maul" => Piece::Weapon(Weapon::Maul),
            "jerkin" => Piece::Armour(Armour::Jerkin),
            "mail" => Piece::Armour(Armour::Mail),
            _ => {
                eprintln!("a Novice's gear is spear, maul, jerkin or mail, not {name}");
                std::process::exit(2);
            }
        };
        let _ = kit.take(piece);
    }
    Some(kit)
}

fn main() {
    // `--flesh-off`: the plan's tubes (`sim::breed::build::flesh`).
    if std::env::args().any(|a| a == "--flesh-off") {
        sim::oven::set_scalar(sim::oven::Scalar::BredFlesh, 0);
    }
    // `--knob <id>=<raw>`, as often as wanted: the fight with a number moved,
    // nothing kept. The ids are the comments in the tuned files.
    let args: Vec<String> = std::env::args().collect();
    for set in args.windows(2).filter(|a| a[0] == "--knob") {
        let (id, raw) = set[1].rsplit_once('=').unwrap_or((&set[1], ""));
        let knob = sim::oven::all_knobs().into_iter().find(|k| k.id() == id);
        match (knob, raw.parse()) {
            (Some(k), Ok(raw)) => k.set_raw(raw),
            _ => {
                eprintln!("--knob <id>=<raw>: no knob, or no number, in {}", set[1]);
                std::process::exit(2);
            }
        }
    }
    let class = arg("--class")
        .and_then(|n| {
            sim::class::ALL_CLASSES
                .iter()
                .copied()
                .find(|c| c.name().to_lowercase().contains(&n.to_lowercase()))
        })
        .unwrap_or(sim::Class::Champion);
    let species = match arg("--species") {
        Some(name) => match sim::species::named(&name) {
            Some(s) if hunt::plans::card(s.id).is_some() => s.id,
            _ => {
                eprintln!("no species with a hunter plan is called {name}");
                std::process::exit(2);
            }
        },
        None => sim::species::SpeciesId::RIDGEBACK,
    };
    let arena = arg("--arena").map(|name| match sim::arena::named(&name) {
        Some(a) => a.id,
        None => {
            eprintln!("no arena is called {name}");
            std::process::exit(2);
        }
    });
    let temper: u8 = arg("--temper")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
        .min(sim::temper::HIGHEST);
    let repeats: u32 = arg("--repeats").and_then(|n| n.parse().ok()).unwrap_or(1);
    let partners: usize = arg("--hunters").and_then(|n| n.parse().ok()).unwrap_or(1);
    let limit: u32 = arg("--frames")
        .and_then(|n| n.parse().ok())
        .unwrap_or(72_000);
    let seed: u32 = arg("--seed")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0x2545_F491);

    if has("--shore") {
        return shore(class, repeats, limit.min(36_000), seed, !has("--alone"));
    }

    let mut card = hunt::plans::card(species).expect("checked above");
    if has("--gamble") {
        match card.gamble {
            // A card lives for the program; this one is made once.
            Some(plan) => card = Box::leak(Box::new(hunt::plans::Card { plan, ..*card })),
            None => {
                eprintln!(
                    "{} has no second plan to gamble with",
                    card.species.get().name
                );
                std::process::exit(2);
            }
        }
    }

    let mut killed = 0;
    let mut total = 0u32;
    // Across the runs: the four windows, what the hunters kept, what was
    // unanswerable, and every move's thrown and landed.
    let mut windows = [0f32; 5];
    let mut kept = 0i32;
    let mut kept_won = 0i32;
    let mut unanswerable = 0u32;
    let mut thrown = [0u32; sim::species::MAX_MOVES];
    let mut landed = [0u32; sim::species::MAX_MOVES];
    let mut names: Vec<&'static str> = Vec::new();
    // What the hunters did with their class, over every run (`hunt::class`).
    let mut uses = hunt::Uses::default();
    for run in 0..repeats.max(1) {
        let report = play_card_dressed(
            card,
            arena,
            temper,
            [class; sim::state::MAX_PLAYERS],
            partners,
            limit,
            seed.wrapping_add(run.wrapping_mul(0x9E37_79B9)),
            has("--hand"),
            kit(),
            |_| {},
        );
        if repeats == 1 {
            println!("{}", report.render());
            if has("--trace") {
                println!("{}", report.trace());
            }
        } else {
            println!(
                "  run {run}: {:?} in {:.0}s, {} rides, {} topples, {} unanswerable, {} health left",
                report.outcome,
                report.frames as f32 / 60.0,
                report.rides,
                report.topples,
                report.unanswerable,
                report.health_left
            );
        }
        if let Outcome::Killed(f) = report.outcome {
            killed += 1;
            total += f;
            kept_won += report.health_left;
        }
        for (t, w) in [
            hunt::report::Threat::Threatening,
            hunt::report::Threat::PokeOnly,
            hunt::report::Threat::Skilled,
            hunt::report::Threat::WalkUp,
            hunt::report::Threat::Guarded,
        ]
        .iter()
        .zip(windows.iter_mut())
        {
            *w += report.threat_share(*t);
        }
        kept += report.health_left;
        unanswerable += report.unanswerable;
        for k in 0..report.species.moves.len() {
            thrown[k] += report.starts[k];
            landed[k] += report.landed[k];
        }
        names = report.species.moves.iter().map(|m| m.name).collect();
        uses.add(&report.uses);
    }
    if repeats > 1 {
        println!(
            "\n  {killed}/{repeats} hunts won{}",
            if killed > 0 {
                format!(", mean {:.0}s", total as f32 / killed as f32 / 60.0)
            } else {
                String::new()
            }
        );
        let n = repeats.max(1) as f32;
        println!(
            "  windows: threatening {:.0}%  poke {:.0}%  way in {:.0}%  walk up {:.0}%",
            windows[0] / n * 100.0,
            windows[1] / n * 100.0,
            windows[2] / n * 100.0,
            windows[3] / n * 100.0
        );
        // The fifth band, for a creature with a guard (the Mantis).
        if windows[4] > 0.0 {
            println!("  guarded {:.0}%", windows[4] / n * 100.0);
        }
        println!(
            "  health left: {:.0} a hunt, {:.0} a win;  unanswerable: {unanswerable}",
            kept as f32 / n,
            if killed > 0 {
                kept_won as f32 / killed as f32
            } else {
                0.0
            }
        );
        let moves: Vec<String> = names
            .iter()
            .enumerate()
            .map(|(k, name)| format!("{name} {}/{}", landed[k], thrown[k]))
            .collect();
        println!("  landed/thrown: {}", moves.join(", "));
        let class: Vec<String> = uses
            .lines(class)
            .iter()
            .map(|(what, n, _)| format!("{what} {n}"))
            .collect();
        if !class.is_empty() {
            println!("  the class, over the runs: {}", class.join(", "));
        }
    }
}

/// `--shore`: the Brackenmaw on the Underfall's shore as the game has it
/// (`hunt::shore`); `--alone`, with the place's other animals taken out.
fn shore(class: sim::Class, repeats: u32, limit: u32, seed: u32, others: bool) {
    use hunt::shore::{End, SHE, hunt};
    let at = arg("--at")
        .and_then(|a| {
            let (x, z) = a.split_once(',')?;
            Some((x.parse().ok()?, z.parse().ok()?))
        })
        .unwrap_or(SHE);
    let mut wading = 0u64;
    let mut n = [0u32; 4];
    let (mut frames, mut left, mut gave_up, mut afloat) = (0u64, 0i64, 0, 0u64);
    let (mut by_it, mut by_none) = (0i64, 0i64);
    let mut kinds: Vec<(u8, i64, u32)> = Vec::new();
    for run in 0..repeats.max(1) {
        let s = hunt(
            class,
            kit(),
            seed.wrapping_add(run.wrapping_mul(0x9E37_79B9)),
            others,
            limit,
            at,
        );
        if has("--each") {
            println!("  run {run}: {s:?}");
        }
        n[s.end as usize] += 1;
        frames += u64::from(s.frames);
        afloat += u64::from(s.afloat);
        wading += u64::from(s.wading);
        left += i64::from(s.left);
        gave_up += s.gave_up;
        by_it += i64::from(s.by_it);
        by_none += i64::from(s.by_none);
        for (k, lost) in s.by_others.into_iter().filter(|(_, l)| *l > 0) {
            match kinds.iter_mut().find(|x| x.0 == k) {
                Some(x) => (x.1, x.2) = (x.1 + i64::from(lost), x.2 + 1),
                None => kinds.push((k, i64::from(lost), 1)),
            }
        }
    }
    let of = f64::from(repeats.max(1));
    println!(
        "  {}/{} hunts won ({} killed, the rest sent home beaten), {} died, {} open; mean {:.0}s, {:.0} health left",
        n[End::Killed as usize] + n[End::SentHome as usize],
        repeats,
        n[End::Killed as usize],
        n[End::Died as usize],
        n[End::Open as usize],
        frames as f64 / 60.0 / of,
        left as f64 / of
    );
    println!(
        "  a hunt: it gave a chase up {:.1} times; afloat {:.0}% of it, water past the knee {:.0}%",
        f64::from(gave_up) / of,
        afloat as f64 * 100.0 / frames.max(1) as f64,
        wading as f64 * 100.0 / frames.max(1) as f64
    );
    println!(
        "  health lost a hunt: to it {:.0}, to nothing near (falls, her own magic) {:.0}, to others {:.0}",
        by_it as f64 / of,
        by_none as f64 / of,
        kinds.iter().map(|k| k.1).sum::<i64>() as f64 / of
    );
    kinds.sort_by_key(|k| -k.1);
    for (kind, lost, hunts) in kinds {
        let (len, _) = sim::breed::world::size_of(kind as usize);
        println!(
            "    bred kind {kind}, {:.1} m long: {lost} in all, in {hunts} hunts",
            len.to_f32_for_render()
        );
    }
}
