//! **What the Novice can reach, and what only a mover can** (the owner,
//! 2026-12-19, "Up, and just out of reach"; `docs/world/underfall-sections.md`).
//!
//! The first levels reward going up, and show climbs the Novice cannot make
//! yet. That needs two gaps, in the Novice's own units and the movers':
//!
//! - **a Novice-tier gap**, at most [`TIER_SHARE`] percent of what the Novice
//!   clears, so a person who misjudges by a metre still makes it, and every
//!   mover does too;
//! - **an out-of-reach gap**, at least [`OUT_SHARE`] percent of what the
//!   Novice clears (so it is visibly, not marginally, past it) and at most
//!   [`MOVER_SHARE`] percent of what a named mover clears.
//!
//! A gap here is two flat stands, `rise` metres apart in height and `run`
//! metres apart edge to edge, the lower one a stand of [`RUN_UP`] metres of
//! run-up (a course stand is 3 m deep; a run-up of a whole runway is not
//! what a person has on a tread). The body is the real one, played in the
//! lab off a runway: a running jump, space held, with and without the
//! airdodge at every third frame, and the fight's own `Arena::resolve`
//! decides whether it lands on the top ([`sim::envelope::lands`]) or catches
//! the edge at its hands ([`sim::envelope::widest_caught`]).
//!
//! **The Novice** is the Champion's body with the Novice's kit
//! (`salvage::Carry::novice`): bare hands change what the clicks do, not the
//! feet, and the test asserts that the kit changes nothing about a jump.
//!
//! The numbers a course builder uses are [`NOVICE_TIER`] and [`OUT_OF_REACH`];
//! both are checked against the measurements, not against each other.

use sim::arena::{self, cm};
use sim::class::{Class, MOVERS};
use sim::envelope::{self as e, Extra, Path};
use std::sync::{Arc, Mutex, OnceLock};

use sim::{Fx, Input, V3};

/// Metres of run-up a tread gives: a 3 m stand, a body's radius off its edge.
const RUN_UP: i32 = 250;

/// The Novice-tier gap is at most this share of the Novice's own reach.
const TIER_SHARE: i64 = 80;
/// The out-of-reach gap is at least this share of the Novice's reach.
const OUT_SHARE: i64 = 120;
/// ... and at most this share of the chosen mover's.
const MOVER_SHARE: i64 = 85;

/// A gap between two flat stands: the upper one `rise` over the lower, its
/// near edge `run` from the lower one's, both in centimetres.
#[derive(Clone, Copy, Debug)]
struct Gap {
    rise: i32,
    run: i32,
}

/// **The rule's Novice-tier gap**: a rise of 3.0 m over a run of 4.5 m, edge
/// to edge. The Novice lands up to 4.0 m (a held jump) and, at 3.0 m up,
/// across 6.1 m: this is 75 % and 74 % of those. Every mover lands it (the
/// Blood mage the least: 6.2 m across at 3.0 m up).
const NOVICE_TIER: Gap = Gap {
    rise: 300,
    run: 450,
};

/// **The rule's out-of-reach gap**: 7.6 m up, 3.0 m across. The Novice, with
/// the catch at its hands (6.25 m), cannot; the Dual mage can with her spring
/// (9.25 m caught, 7.25 m landed), and her plain jump with the catch nearly
/// (8.25 m, so 7.6 m is 92 % of it: not the one the margin is held against).
const OUT_OF_REACH: Gap = Gap {
    rise: 760,
    run: 300,
};
/// The mover the out-of-reach margin is held against, with the tool it uses:
/// the Dual mage's spring (both clicks in the air).
const MAKER: Class = Class::DualMage;

/// **The absurd**: 14 m up. No plain jump of any class, spring and catch
/// included, gets within 4 m of it; it is the Elementalist's stone
/// (a column 25.9 m, `envelope::stone_apexes`) and the Dual mage's ascension
/// that are made for it, and nothing else on foot.
const ABSURD: Gap = Gap {
    rise: 1400,
    run: 300,
};

fn novice_world() -> sim::World {
    let mut w = e::lab(Class::Champion);
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}

/// A running jump off the runway's edge from `run_up` cm back, space pressed
/// the frame before the edge and held, `extra` done in the air: the feet
/// each frame after takeoff, relative to the edge.
fn jump_from(class: Class, novice: bool, run_up: i32, extra: Extra) -> Path {
    let mut w = if novice {
        novice_world()
    } else {
        e::lab(class)
    };
    let (edge, top, z) = arena::lab::RUNWAY;
    let (edge, top, z) = (cm(edge), cm(top), cm(z));
    e::stand(&mut w, V3::new(edge.sub(cm(run_up)), top, z));
    let tier = matches!(extra, Extra::SecondJump(_) | Extra::SecondJumpBlink(..));
    let mut path = Vec::new();
    let mut jumped_on: Option<u32> = None;
    for f in 0..900u32 {
        if tier {
            e::set_bars(&mut w, Fx::from_int(80));
        }
        let p = w.players[0];
        let step = p.vel.x.mul(sim::DT);
        if jumped_on.is_none() && p.pos.x.add(step).raw() >= edge.raw() {
            jumped_on = Some(f);
        }
        let mut bits = Input::W;
        if let Some(j) = jumped_on {
            bits |= air_buttons(extra, f - j);
        }
        e::tick(&mut w, e::ahead(bits));
        if let Some(j) = jumped_on {
            if f > j {
                let at = w.players[0].pos;
                path.push(V3::new(at.x.sub(edge), at.y.sub(top), Fx::ZERO));
                if at.y.raw() < top.sub(Fx::from_int(20)).raw() || f - j > 400 {
                    break;
                }
            }
        }
    }
    path
}

/// What is held in the air `after` frames from the takeoff: space for the
/// whole hop, the airdodge on its frame, or -- the Dual mage's spring -- both
/// clicks on theirs (as `sim::envelope` plays it).
fn air_buttons(extra: Extra, after: u32) -> u16 {
    let sustain = sim::tuning::jump_hold_frames() as u32;
    match extra {
        Extra::Nothing => Input::SPACE,
        Extra::Airdodge(k) => Input::SPACE | if after == k { Input::SHIFT } else { 0 },
        Extra::SecondJump(k) | Extra::SecondJumpBlink(k, _) => {
            if after <= sustain {
                Input::SPACE
            } else if after == k {
                Input::LEFT | Input::RIGHT
            } else {
                0
            }
        }
    }
}

/// Every plain and airdodged jump of a body from `run_up` cm back; and, for
/// the Dual mage with `spring`, every spring out of the air as well. Kept: a
/// path is played once per (body, run-up, tool).
fn paths(class: Class, novice: bool, run_up: i32, spring: bool) -> Vec<Path> {
    type Key = (Class, bool, i32, bool);
    // Whoever asks while it is being played waits for it: the tests run side
    // by side, and each played the same jumps for itself.
    type Played = Arc<OnceLock<Vec<Path>>>;
    static KEPT: Mutex<Vec<(Key, Played)>> = Mutex::new(Vec::new());
    let key = (class, novice, run_up, spring);
    let mine = {
        let mut kept = KEPT.lock().unwrap();
        match kept.iter().find(|(k, _)| *k == key) {
            Some((_, v)) => v.clone(),
            None => {
                let v = Played::default();
                kept.push((key, v.clone()));
                v
            }
        }
    };
    mine.get_or_init(|| {
        let mut v: Vec<Path> = (1..60u32)
            .step_by(3)
            .map(|k| jump_from(class, novice, run_up, Extra::Airdodge(k)))
            .collect();
        v.push(jump_from(class, novice, run_up, Extra::Nothing));
        if spring {
            v.extend(
                (19..64u32)
                    .step_by(3)
                    .map(|k| jump_from(class, novice, run_up, Extra::SecondJump(k))),
            );
        }
        v
    })
    .clone()
}

/// The widest run (cm) a body clears at `rise` (cm): landed on the top, or
/// caught at the hands -- `None` if neither at the smallest gap.
fn clears(paths: &[Path], rise: i32) -> Option<i32> {
    let r = cm(rise);
    let landed = e::widest(paths, r).map(e::to_cm);
    let caught = e::widest_caught(paths, r).map(e::to_cm);
    landed.max(caught)
}

/// The widest run (cm) a body *lands* on, no catch: a tread stood on.
fn lands(paths: &[Path], rise: i32) -> Option<i32> {
    e::widest(paths, cm(rise)).map(e::to_cm)
}

/// The highest rise (cm, in 25 cm steps) a body gets a run of `run` cm at,
/// by `how`: scanned down from 16 m, so the first that clears is the answer
/// (each ask replays the lab's bench a few thousand times, so it is not
/// scanned up through every rise).
fn height_at(paths: &[Path], run: i32, how: fn(&[Path], i32) -> Option<i32>) -> i32 {
    (0..=1600)
        .rev()
        .step_by(25)
        .find(|&rise| how(paths, rise).is_some_and(|w| w >= run))
        .unwrap_or(0)
}

/// **Does this body make this gap**, by the real jump and the real
/// collision: landed on the upper stand, or caught on its edge?
fn makes(class: Class, novice: bool, spring: bool, gap: Gap) -> bool {
    clears(&paths(class, novice, RUN_UP, spring), gap.rise).is_some_and(|w| w >= gap.run)
}

fn bodies() -> Vec<(&'static str, Class, bool)> {
    std::iter::once(("Novice", Class::Champion, true))
        .chain(MOVERS.iter().map(|&c| (c.name(), c, false)))
        .collect()
}

#[test]
#[ignore = "prints the measurements the plan quotes; two minutes"]
fn measure_everything() {
    println!("run-up {RUN_UP} cm; widest run (cm) caught-or-landed / landed, at rise 0..8 m");
    for (name, class, novice) in bodies() {
        for spring in [false, true] {
            if spring && class != MAKER {
                continue;
            }
            let ps = paths(class, novice, RUN_UP, spring);
            print!("{name:>14}{}", if spring { " +spring" } else { "" });
            for rise in (0..=800).step_by(100) {
                print!(
                    " {}/{}",
                    clears(&ps, rise).unwrap_or(-1),
                    lands(&ps, rise).unwrap_or(-1)
                );
            }
            println!();
            println!(
                "{:>14}   highest rise at run 1 m: landed {} caught {}; at 3.5 m: landed {} caught {}",
                "",
                height_at(&ps, 100, lands),
                height_at(&ps, 100, clears),
                height_at(&ps, 350, lands),
                height_at(&ps, 350, clears)
            );
        }
    }
    let (vault_up, vault_far) = e::vault();
    let (single, double, draft, stone) = e::stone_apexes();
    let (range, dash, dash_apex) = e::reaver_chain();
    println!(
        "vault apex {} far {}; stone apex single {} double {} updraft {} stone {}; reaver send {} dash jump {} apex {}; rush {}; dual blink {:?}",
        e::metres(vault_up),
        e::metres(vault_far),
        e::metres(single),
        e::metres(double),
        e::metres(draft),
        e::metres(stone),
        e::metres(range),
        e::metres(dash),
        e::metres(dash_apex),
        e::metres(e::rush()),
        e::dual_blink()
    );
}

/// The kit changes what a click does, not what the feet do.
#[test]
fn the_novice_jumps_as_the_champion_does() {
    let (n, c) = (
        paths(Class::Champion, true, RUN_UP, false),
        paths(Class::Champion, false, RUN_UP, false),
    );
    for rise in [0, 200, 400, 600] {
        assert_eq!(clears(&n, rise), clears(&c, rise), "at {rise} cm");
        assert_eq!(lands(&n, rise), lands(&c, rise), "landed at {rise} cm");
    }
}

/// **A Novice-tier gap**: at most 80 % of what the Novice lands (its height,
/// and its width at that height), landed by the Novice and by every mover.
#[test]
fn a_novice_tier_gap_is_made_by_the_novice_and_every_mover() {
    let novice = paths(Class::Champion, true, RUN_UP, false);
    let (up, across) = (
        height_at(&novice, 100, lands),
        lands(&novice, NOVICE_TIER.rise).expect("the Novice lands it"),
    );
    println!(
        "Novice lands up to {up} cm, and {across} cm across at {} cm up",
        NOVICE_TIER.rise
    );
    assert!(NOVICE_TIER.rise as i64 * 100 <= TIER_SHARE * up as i64);
    assert!(NOVICE_TIER.run as i64 * 100 <= TIER_SHARE * across as i64);
    for (name, class, is_novice) in bodies() {
        let ps = paths(class, is_novice, RUN_UP, false);
        let w = lands(&ps, NOVICE_TIER.rise).unwrap_or(0);
        assert!(
            w >= NOVICE_TIER.run,
            "{name} lands only {w} cm across at {} up",
            NOVICE_TIER.rise
        );
        assert!(makes(class, is_novice, false, NOVICE_TIER), "{name}");
    }
}

/// **An out-of-reach gap**: at least 120 % of what the Novice gets up to at
/// all (landed or caught at the hands), at most 85 % of what the Dual mage
/// gets up to with her spring; the Novice fails it, she makes it.
#[test]
fn an_out_of_reach_gap_is_failed_by_the_novice_and_made_by_the_dual_mage() {
    let novice = paths(Class::Champion, true, RUN_UP, false);
    let tool = paths(MAKER, false, RUN_UP, true);
    let (novice_top, maker_top) = (
        height_at(&novice, 100, clears),
        height_at(&tool, 100, clears),
    );
    println!("Novice up to {novice_top} cm; {MAKER:?} with her spring up to {maker_top} cm");
    assert!(OUT_OF_REACH.rise as i64 * 100 >= OUT_SHARE * novice_top as i64);
    assert!(OUT_OF_REACH.rise as i64 * 100 <= MOVER_SHARE * maker_top as i64);
    assert!(
        !makes(Class::Champion, true, false, OUT_OF_REACH),
        "the Novice makes it"
    );
    // Not at any run, either: it is a height.
    assert!(clears(&novice, OUT_OF_REACH.rise).is_none());
    assert!(
        makes(MAKER, false, true, OUT_OF_REACH),
        "the Dual mage misses it"
    );
    // And it is a gap landed on, not only caught, by the movers' tools where
    // the stands allow: the Dual mage's spring lands within a metre of it.
    let landed = height_at(&tool, 100, lands);
    println!("{MAKER:?} lands up to {landed} cm with the spring");
    assert!(landed + 100 >= OUT_OF_REACH.rise);
}

/// **The absurd**: no class's plain jump, airdodge, catch or the Dual mage's
/// spring reaches it, nor comes within 4 m.
#[test]
fn the_absurd_gap_is_beyond_every_jump() {
    for (name, class, is_novice) in bodies() {
        let tool = paths(class, is_novice, RUN_UP, class == MAKER);
        let top = height_at(&tool, 100, clears);
        assert!(top + 400 <= ABSURD.rise, "{name} gets up to {top} cm");
        assert!(!makes(class, is_novice, class == MAKER, ABSURD), "{name}");
    }
}
