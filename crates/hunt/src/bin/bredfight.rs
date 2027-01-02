//! Play the scripted hunter against one of the Underfall's bred creatures.
//!
//!     cargo run --release -p hunt --bin bredfight -- --kind 10
//!     cargo run --release -p hunt --bin bredfight -- --kind 3 --repeats 5 --class champion
//!     cargo run --release -p hunt --bin bredfight          (the three: 3, 4, 20)
//!     cargo run --release -p hunt --bin bredfight -- --kind 0,1,2,...,28   (every kind: `fights.md`, round three)
//!
//! `--from 18,24,30` starts the fighter that many metres off, a fight each;
//! `--flesh off` fights the plan's tubes (`sim::breed::build::flesh`);
//! `--by beginner|easy|normal|hard|expert` plays as well as that person would
//! (`hunt::duel::Level`), not as well as the plan can; `--knows` backs out of
//! what is answered by being out of its range, where the plan dodges it;
//! `--walks` never dodges, but walks aside and jumps; `--crowd` leaves every
//! other kind of the place alive where it lives, and it fights what comes;
//! `--reach` prints what a level swing and a level shot meet of each, no fight.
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
    if f.kind == sim::breed::homes::FIRST_HUNT {
        println!(
            "  openings used {} of {} offered, longest stretch with no warning and no opening {:.1} s, guarded {:.1} s of {:.1} s",
            f.openings,
            f.offered,
            f.longest_dead as f32 / 60.0,
            f.guarded_frames as f32 / 60.0,
            f.frames as f32 / 60.0
        );
        println!(
            "  damage taken while open {}; frill down {:.1} s, {} swings thrown in it",
            f.open_damage,
            f.open_frames as f32 / 60.0,
            f.open_swings
        );
    }
    println!(
        "  floored {} times, {:.1} s down",
        f.downed,
        f.down_frames as f32 / 60.0
    );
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
        "  the fighter: {} swings, {} blows landed on it, {} dodges; {} others killed, at most {} round it",
        f.swings, f.hits_dealt, f.dodges, f.others, f.round_it
    );
    let (moves, n) = sim::breed::world::moves_of(f.kind);
    for (k, hurt, part, off, doing) in &f.blows {
        println!(
            "  struck by {:?} for {hurt}: {}, {:.2} m off, {doing}",
            moves[*k].map_or(sim::breed::build::MoveKind::Bite, |m| m.kind),
            part.replace(' ', "_"),
            off.raw() as f32 / 65536.0
        );
    }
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

/// What is there to hit at a fighter's own chest height (half its own, for
/// one shorter than that), all round it: how far
/// out from its middle a level line meets it, from each side, and how
/// broad it is to a level shot from each. Asked of the game's own
/// `aim::first_along`, of the creature awake and standing.
fn reach(kinds: &[usize]) {
    use sim::aim::{self, Path, Targets};
    use sim::{Fx, Input, V3};
    const BEARINGS: i32 = 16;
    const STEP: i32 = 20;
    for &kind in kinds {
        let mut w = sim::World::bred_hunt([sim::Class::Champion; 2], kind, 24);
        let slot = (0..240).find_map(|_| {
            w.advance([Input::default(); 2]);
            w.bred.slot_of(kind)
        });
        let Some(slot) = slot else {
            println!("kind {kind}: did not wake");
            continue;
        };
        let live = w.bred.live[slot];
        let at = live.pos();
        let ground = w.terrain();
        let stones = sim::stones::gather(&w.players);
        let scene = w.scene(&stones, &ground);
        // A swing dips to meet what is shorter than a fighter: its middle.
        let height =
            sim::tuning::cast_height().min(sim::breed::world::size_of(kind).1.mul(Fx::ratio(1, 2)));
        let far = Fx::from_int(15);
        // Straight at it from `far` off, `aside` metres to one side.
        let meets = |bearing: i32, aside: Fx, girth: Fx| -> Option<Fx> {
            let turn = Fx::ratio(bearing, BEARINGS).add(live.facing());
            let (c, s) = (sim::fixed::cos_turns(turn), sim::fixed::sin_turns(turn));
            let mid = V3::new(
                at.x.sub(s.mul(aside)),
                at.y.add(height),
                at.z.add(c.mul(aside)),
            );
            let from = V3::new(mid.x.add(c.mul(far)), mid.y, mid.z.add(s.mul(far)));
            let to = V3::new(mid.x.sub(c.mul(far)), mid.y, mid.z.sub(s.mul(far)));
            let met = aim::first_along(
                Path { from, to },
                girth,
                0,
                &scene,
                Targets::none().quarry(true),
            );
            match met {
                Some(aim::Contact::Bred { .. }) => met.map(|m| far.sub(m.dist())),
                _ => None,
            }
        };
        let f = |x: Fx| x.raw() as f32 / 65536.0;
        println!("kind {kind}:");
        for (side, first) in [
            ("ahead", 0),
            ("its right", 4),
            ("behind", 8),
            ("its left", 12),
        ] {
            // That bearing and one either side of it.
            let near = [first - 1, first, first + 1];
            let out: Vec<f32> = near
                .iter()
                .filter_map(|&b| meets(b, Fx::ZERO, Fx::ZERO).map(f))
                .collect();
            let broad = near
                .iter()
                .map(|&b| {
                    (-6 * STEP..=6 * STEP)
                        .filter(|&k| meets(b, Fx::ratio(k, STEP), Fx::ZERO).is_some())
                        .count() as f32
                        / STEP as f32
                })
                .sum::<f32>()
                / near.len() as f32;
            println!(
                "  from {side:9}: a level line at its middle meets it {:.2} m out ({} of 3 lines); a level shot has {broad:.2} m of it to hit",
                out.iter().sum::<f32>() / out.len().max(1) as f32,
                out.len()
            );
        }
    }
}

fn main() {
    // `--novice` fights as the Recruit (spear from the wreck, no class): the
    // crossing's fighter, whatever `--class` says.
    let class = if std::env::args().any(|a| a == "--novice") {
        sim::Class::Recruit
    } else {
        arg("--class")
            .map(|n| hunt::class::named_or_exit(&n))
            .unwrap_or(sim::Class::Champion)
    };
    let kinds: Vec<usize> = match arg("--kind") {
        Some(k) => k.split(',').filter_map(|s| s.trim().parse().ok()).collect(),
        None => vec![3, 4, 20],
    };
    // `--set ImpactThreshold=9999.0`: any knob, tried without being committed;
    // a whole number is a raw value, a point makes it a length or a share.
    let argv: Vec<String> = std::env::args().collect();
    for pair in argv.windows(2).filter(|w| w[0] == "--set") {
        let (name, value) = pair[1].split_once('=').expect("--set Name=value");
        let knob = *sim::oven::Scalar::ALL
            .iter()
            .find(|k| format!("{k:?}") == name)
            .expect("no such knob");
        let raw = match value.parse::<i32>() {
            Ok(n) => n,
            Err(_) => (value.parse::<f64>().expect("a number") * 65536.0) as i32,
        };
        sim::oven::set_scalar(knob, raw);
    }
    if arg("--flesh").as_deref() == Some("off") {
        sim::oven::set_scalar(sim::oven::Scalar::BredFlesh, 0);
    }
    if std::env::args().any(|a| a == "--reach") {
        reach(&kinds);
        return;
    }
    if std::env::args().any(|a| a == "--m5") {
        m5(&kinds);
        return;
    }
    let recruit = std::env::args().any(|a| a == "--novice");
    // `--by beginner|easy|normal|hard|expert`: played as well as that person
    // would (`hunt::duel::Level`), not as the plan can.
    let by = arg("--by").map(|n| {
        hunt::duel::Level::ALL
            .into_iter()
            .find(|l| l.name() == n)
            .unwrap_or_else(|| panic!("--by {n}: no such player"))
            .skill()
    });
    let flag = |n: &str| std::env::args().any(|a| a == n);
    let how = bred::How {
        recruit,
        by,
        // `--knows`: backs out of what is answered by being out of range.
        knows: flag("--knows"),
        // `--window`: thrusts only in its recoveries, and keeps its distance between.
        window: flag("--window"),
        // `--stand 8`: walks to 8 m off it and stands there, never dodging or swinging.
        hold: arg("--stand").and_then(|n| n.parse().ok()),
        // `--walks`: never dodges, but walks aside and jumps.
        walks: flag("--walks"),
        // `--crowd`: everything else that lives there is alive too.
        crowd: flag("--crowd"),
    };
    let repeats: u32 = arg("--repeats").and_then(|n| n.parse().ok()).unwrap_or(1);
    let limit: u32 = arg("--limit")
        .and_then(|n| n.parse().ok())
        .unwrap_or(60 * 120);
    let standoffs: Vec<i32> = arg("--from")
        .map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect())
        .unwrap_or(vec![24]);
    for kind in kinds {
        let row = &sim::breed::bred::TABLE[sim::breed::world::row_of(kind)];
        println!("kind {kind}: {}", row.description);
        for seed in 0..repeats {
            for &standoff in &standoffs {
                let f = bred::play_from(kind, class, how, seed, limit, standoff);
                println!(" {} seed {seed} from {standoff} m:", f.class);
                show(&f);
            }
        }
    }
}
