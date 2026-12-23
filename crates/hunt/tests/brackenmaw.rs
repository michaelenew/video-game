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

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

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
    /// Health it lost to the fighter, over every run.
    harm: u64,
    /// Frames fought, over every run.
    frames: u64,
    /// Health the fighter lost, over every run.
    hurt: u64,
}

/// Is the fighter on the creature's left half?
fn on_left(w: &World, who: usize) -> bool {
    let m = w.monsters[0].unwrap();
    let to = w.players[who].pos.sub(m.pos);
    let right = sim::V3::from_turns(m.yaw.add(sim::math::QUARTER_TURN));
    to.dot(right).raw() < 0
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.runs += o.runs;
        self.won += o.won;
        self.died += o.died;
        self.unresolved += o.unresolved;
        self.won_frames.extend(o.won_frames);
        self.dealt += o.dealt;
        self.dealt_left += o.dealt_left;
        self.taken += o.taken;
        self.taken_left += o.taken_left;
        self.harm += o.harm;
        self.frames += o.frames;
        self.hurt += o.hurt;
    }
}

/// Every seed, over as many threads as there are cores: each fight is its own
/// world, and the tallies add up in any order.
fn measure(class: Class, governed: bool) -> Tally {
    let next = AtomicU32::new(1);
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut t = Tally::default();
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..hands)
            .map(|_| {
                scope.spawn(|| {
                    let mut t = Tally::default();
                    loop {
                        let seed = next.fetch_add(1, Ordering::Relaxed);
                        if seed > SEEDS {
                            return t;
                        }
                        fight(class, governed, seed, &mut t);
                    }
                })
            })
            .collect();
        for h in running {
            t.add(h.join().expect("a fight ran"));
        }
    });
    t
}

/// The Champion under the governed hand, measured once: two tests read it.
fn champion_governed() -> &'static Tally {
    static TALLY: OnceLock<Tally> = OnceLock::new();
    TALLY.get_or_init(|| measure(Class::Champion, true))
}

/// One fight, tallied.
fn fight(class: Class, governed: bool, seed: u32, t: &mut Tally) {
    let card = plans::card(SpeciesId::BRACKENMAW).expect("a plan");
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
            t.frames += 1;
            if let Some(was) = last {
                if now.0 < was.0 {
                    t.dealt += 1;
                    t.harm += (was.0 - now.0) as u64;
                    t.dealt_left += on_left(w, 0) as u32;
                }
                if now.1 < was.1 {
                    t.taken += 1;
                    t.hurt += (was.1 - now.1) as u64;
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
    let t = champion_governed();
    print("Champion, governed hand", t);
    assert_eq!(t.runs, SEEDS);
    assert_eq!(t.unresolved, 0, "every fight ends");
}

#[test]
fn the_ungoverned_hunter_for_comparison() {
    let t = measure(Class::Champion, false);
    print("Champion, plain hunter", &t);
    assert_eq!(t.unresolved, 0, "every fight ends");
}

/// **Every mover against it**, the same hand: the band the classes sit in.
/// Printed, not asserted (the fight's numbers live in the feel log).
#[test]
fn every_mover_against_the_brackenmaw() {
    println!(
        "class | won | died | unresolved | won fight s | hits | mean a hit | from left | fight s | dealt/s | taken/s"
    );
    for class in sim::class::MOVERS {
        let own;
        let t = if class == Class::Champion {
            champion_governed()
        } else {
            own = measure(class, true);
            &own
        };
        let secs = if t.won_frames.is_empty() {
            0.0
        } else {
            t.won_frames.iter().sum::<u32>() as f64 / t.won_frames.len() as f64 / 60.0
        };
        let mean = if t.dealt == 0 {
            0.0
        } else {
            t.harm as f64 / t.dealt as f64
        };
        println!(
            "{class:?} | {:.0}% | {} | {} | {secs:.0} | {} | {mean:.0} | {:.0}% | {:.0} | {:.1} | {:.1}",
            share(t.won, t.runs),
            t.died,
            t.unresolved,
            t.dealt,
            share(t.dealt_left, t.dealt),
            t.frames as f64 / 60.0 / t.runs as f64,
            t.harm as f64 * 60.0 / t.frames.max(1) as f64,
            t.hurt as f64 * 60.0 / t.frames.max(1) as f64,
        );
        assert_eq!(t.runs, SEEDS);
        // It once clawed for minutes at the last place it saw her while she
        // stood out of its sight; now it noses her out (`nose_out`).
        assert_eq!(t.unresolved, 0, "{class:?}: every fight ends");
        // The Dual mage's hand once threw nothing from the moment both her
        // bars were full (`hands_level` refused the pair of majors `punch`
        // asked for): 1.7 a second, where the others land tens.
        if class == Class::DualMage {
            assert!(
                t.harm * 60 / t.frames.max(1) >= 15,
                "the Dual mage's hand throws her majors"
            );
        }
    }
}

/// **It can be beaten where it lives**: every number of it was once set in its
/// own arena, and on the shore, where a Novice meets it, the same script won
/// none of forty (`docs/world/creatures/shore-hunt.md`). Loose on purpose: at
/// this writing the Champion wins four in five there and a bare-handed Novice
/// two in five.
#[test]
fn it_can_be_beaten_on_the_shore() {
    use hunt::shore::{End, SHE, hunt};
    for (who, kit) in [
        ("the Champion", sim::salvage::Carry::NONE),
        ("a bare-handed Novice", sim::salvage::Carry::novice()),
    ] {
        let won = (1..=16u32)
            .filter(|seed| {
                let seed = seed.wrapping_mul(2_654_435_761) | 1;
                let s = hunt(Class::Champion, kit, seed, true, BUDGET, SHE);
                matches!(s.end, End::Killed | End::SentHome)
            })
            .count();
        println!("{who} on the shore: {won} of 16");
        assert!(won >= 3, "{who} won {won} of 16 on the shore");
    }
}
