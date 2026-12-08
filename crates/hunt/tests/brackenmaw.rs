//! **The Brackenmaw against the scripted hunter** (the governed hand): the
//! numbers the page holds its fight to (`docs/world/creatures/brackenmaw.md`,
//! "The fight in one line, and its number"):
//!
//! - at least 65 percent of the hits the fighter lands come from the
//!   Brackenmaw's left half;
//! - at least a quarter of the hits the fighter takes land while it is on the
//!   left half;
//! - wins about two in three, a won fight of two to four minutes.
//!
//! Printed with `cargo test --release -p hunt --test brackenmaw -- --nocapture`;
//! the asserts are only that the measurement ran and the fight resolves.

use hunt::{Outcome, plans};
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, World};

/// Seeds the fight is played over.
const SEEDS: u32 = 24;
const BUDGET: u32 = 36_000;

#[derive(Default)]
struct Tally {
    runs: u32,
    won: u32,
    died: u32,
    unresolved: u32,
    won_frames: Vec<u32>,
    dealt: u32,
    dealt_left: u32,
    taken: u32,
    taken_left: u32,
}

/// Is the fighter on the creature's left half?
fn on_left(w: &World, who: usize) -> bool {
    let m = w.monsters[0].unwrap();
    let to = w.players[who].pos.sub(m.pos);
    let right = sim::V3::from_turns(m.yaw.add(sim::math::QUARTER_TURN));
    to.dot(right).raw() < 0
}

fn measure(class: Class, governed: bool) -> Tally {
    let card = plans::card(SpeciesId::BRACKENMAW).expect("a plan");
    let mut t = Tally::default();
    for seed in 1..=SEEDS {
        let mut last: Option<(i32, i32)> = None;
        let report = hunt::play_card_in_with(
            card,
            None,
            0,
            [class; MAX_PLAYERS],
            1,
            BUDGET,
            seed.wrapping_mul(2_654_435_761) | 1,
            governed,
            |w| {
                let beast = w.monsters[0].unwrap();
                let now = (beast.health, w.players[0].health);
                if let Some(was) = last {
                    if now.0 < was.0 {
                        t.dealt += 1;
                        t.dealt_left += on_left(w, 0) as u32;
                    }
                    if now.1 < was.1 {
                        t.taken += 1;
                        t.taken_left += on_left(w, 0) as u32;
                    }
                }
                last = Some(now);
            },
        );
        t.runs += 1;
        match report.outcome {
            Outcome::Killed(f) => {
                t.won += 1;
                t.won_frames.push(f);
            }
            Outcome::Died => t.died += 1,
            Outcome::Unresolved => t.unresolved += 1,
        }
    }
    t
}

fn share(a: u32, b: u32) -> f64 {
    if b == 0 {
        0.0
    } else {
        100.0 * a as f64 / b as f64
    }
}

fn print(name: &str, t: &Tally) {
    let secs = |f: u32| f as f64 / 60.0;
    let mean = if t.won_frames.is_empty() {
        0.0
    } else {
        secs(t.won_frames.iter().sum::<u32>() / t.won_frames.len() as u32)
    };
    println!(
        "{name}: {} runs, won {} ({:.0}%), died {}, unresolved {}; won fight {:.0}s on average",
        t.runs,
        t.won,
        share(t.won, t.runs),
        t.died,
        t.unresolved,
        mean
    );
    println!(
        "  hits landed {} , {:.0}% from its left half (target 65%)",
        t.dealt,
        share(t.dealt_left, t.dealt)
    );
    println!(
        "  hits taken {} , {:.0}% on its left half (target 25%)",
        t.taken,
        share(t.taken_left, t.taken)
    );
}

#[test]
fn the_governed_hunter_against_the_brackenmaw() {
    let t = measure(Class::Champion, true);
    print("Champion, governed hand", &t);
    assert_eq!(t.runs, SEEDS);
    assert_eq!(t.unresolved, 0, "every fight ends");
}

#[test]
fn the_ungoverned_hunter_for_comparison() {
    let t = measure(Class::Champion, false);
    print("Champion, plain hunter", &t);
    assert_eq!(t.unresolved, 0, "every fight ends");
}
