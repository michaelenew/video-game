//! A second heavy blow must never deny every answer to the first. For each
//! class as defender (the Recruit too) against the Champion's grounded hammer, this measures
//! when each answer (wait, jump, roll four ways, air recovery) first works and
//! what the attacker's follow-up hammer, started on every frame from contact,
//! does to it: a new knockdown (K), a wound only (w) or a miss (-).
//! Run with `--nocapture` for the table. Frames are counted from contact H,
//! the frame the first blow's damage lands (the world after that step).

use std::sync::Mutex;

use sim::math::atan2_turns;
use sim::moves::champion as champion_moves;
use sim::state::{Action, ImpactRecovery};
use sim::{Class, Fx, Input, V3, World};

const WEST: u16 = 1 << 15;
const SPAN: u32 = 200;
const S_MAX: u32 = 120;
/// Frames after the attacker's wind-up begins that a defender takes to react.
const REACTION: u32 = 12;

static OVEN: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, PartialEq, Debug)]
enum Answer {
    Wait,
    Jump,
    Air,
    Roll(&'static str, u16),
    /// Once free, answer the attacker's wind-up (not a recovery answer).
    React(&'static str, u16, u32),
}

const ANSWERS: [Answer; 9] = [
    Answer::Wait,
    Answer::Jump,
    Answer::Air,
    Answer::Roll("roll-toward", Input::SHIFT | Input::W),
    Answer::Roll("roll-away", Input::SHIFT | Input::S),
    Answer::Roll("roll-left", Input::SHIFT | Input::A),
    Answer::Roll("roll-right", Input::SHIFT | Input::D),
    Answer::React("free:guard", Input::RIGHT, 30),
    Answer::React("free:dodge-back", Input::SHIFT | Input::S, 1),
];

fn name(a: Answer) -> &'static str {
    match a {
        Answer::Wait => "wait",
        Answer::Jump => "jump",
        Answer::Air => "air-jump",
        Answer::Roll(n, _) | Answer::React(n, ..) => n,
    }
}

fn buttons(a: Answer) -> u16 {
    match a {
        Answer::Wait => 0,
        Answer::Jump | Answer::Air => Input::SPACE,
        Answer::Roll(_, b) => b,
        Answer::React(..) => 0,
    }
}

fn yaw_at(from: V3, to: V3) -> u16 {
    (atan2_turns(to.z.sub(from.z), to.x.sub(from.x)).raw() & 0xFFFF) as u16
}

fn step(world: &mut World, victim: u16, attacker: u16) {
    let yaw = yaw_at(world.players[1].pos, world.players[0].pos);
    world.advance([Input::aimed(victim, WEST), Input::aimed(attacker, yaw)]);
}

/// The hammer lands on a defender 1.2 m away; returns the world just after
/// the damaging step. `hurt` divides the defender's health.
fn first_blow(class: Class, hurt: i32) -> World {
    let mut world = World::with_classes([class, Class::Champion]);
    let y = world.players[0].pos.y;
    let z = Fx::from_int(8);
    let x = Fx::from_int(-6);
    world.players[1].pos = V3::new(x, y, z);
    world.players[0].pos = V3::new(x.add(Fx::ratio(6, 5)), y, z);
    for _ in 0..2 {
        step(&mut world, 0, 0);
    }
    world.players[0].health /= hurt;
    let health = world.players[0].health;
    for _ in 0..200 {
        if world.players[0].health < health {
            return world;
        }
        step(&mut world, 0, Input::MIDDLE);
    }
    panic!("{class:?} was never hit");
}

fn is_free(w: &World) -> bool {
    w.players[0].action.actionable() && w.players[0].impact_recovery() == ImpactRecovery::None
}

/// The answer's own test of having worked, one step after the press.
fn worked(a: Answer, w: &World) -> bool {
    let p = &w.players[0];
    match a {
        Answer::Wait => is_free(w),
        Answer::Jump => is_free(w) && !p.grounded,
        Answer::Air => is_free(w) && !p.grounded,
        Answer::Roll(..) => matches!(p.action, Action::Dodge { .. }),
        Answer::React(..) => false,
    }
}

/// First delay from contact at which pressing the answer works.
fn first_act(base: &World, a: Answer) -> Option<u32> {
    let mut w = base.clone();
    if matches!(a, Answer::React(..)) {
        return first_act(base, Answer::Wait);
    }
    for k in 0..SPAN {
        let mut t = w.clone();
        step(&mut t, buttons(a), 0);
        let airborne = matches!(
            w.players[0].impact_recovery(),
            ImpactRecovery::Airborne { .. }
        );
        let fits = match a {
            Answer::Air => airborne,
            Answer::Jump | Answer::Roll(..) => {
                matches!(w.players[0].impact_recovery(), ImpactRecovery::Prone { .. })
            }
            Answer::Wait | Answer::React(..) => true,
        };
        if fits && worked(a, &t) {
            return Some(k);
        }
        step(&mut w, 0, 0);
    }
    None
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cell {
    Miss,
    Wound,
    Knock,
}

fn ch(c: Cell) -> char {
    match c {
        Cell::Miss => '-',
        Cell::Wound => 'w',
        Cell::Knock => 'K',
    }
}

/// The defender answers at delay `k`; the attacker walks at the defender and
/// starts his hammer at delay `s`. What the second blow does.
fn follow_up(base: &World, a: Answer, k: u32, s: u32) -> (Cell, u32, String) {
    let mut w = base.clone();
    let mut started = false;
    let mut began = u32::MAX;
    for i in 0..(s + 90) {
        let mut vb = if i == k { buttons(a) } else { 0 };
        if let Answer::React(_, b, hold) = a {
            if i >= began.saturating_add(REACTION) && i < began.saturating_add(REACTION + hold) {
                vb = b;
            }
        }
        let near = w.players[0].pos.sub(w.players[1].pos).flat_len() <= Fx::ratio(3, 2);
        let ab = if started {
            0
        } else if i >= s {
            Input::MIDDLE
        } else if near {
            0
        } else {
            Input::W
        };
        let health = w.players[0].health;
        let before = w.players[0].impact_recovery();
        let attacker_free = w.players[1].action.actionable() && w.players[1].frozen == 0;
        let left = w.players[0].action.frames_left();
        step(&mut w, vb, ab);
        if ab == Input::MIDDLE
            && attacker_free
            && w.players[1].action.attack_kind() == Some(champion_moves::HAMMER_GROUND)
        {
            started = true;
            began = i;
        }
        if w.players[0].health < health {
            let now = w.players[0].impact_recovery();
            let fresh = matches!(now, ImpactRecovery::Airborne { .. })
                && (!matches!(before, ImpactRecovery::Airborne { .. })
                    || w.players[0].action.frames_left() > left);
            let cell = if fresh { Cell::Knock } else { Cell::Wound };
            return (cell, i, format!("{before:?}").chars().take(4).collect());
        }
    }
    (Cell::Miss, 0, String::new())
}

#[test]
fn a_second_heavy_blow_never_denies_every_answer() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for class in [
        Class::Champion,
        Class::ShadowReaver,
        Class::BloodMage,
        Class::DualMage,
        Class::Elementalist,
        Class::Bulwark,
        // The first hunt is fought by the Recruit: bare hands, no armour.
        Class::Recruit,
    ] {
        for (label, hurt) in [("full", 1), ("half", 2)] {
            let base = first_blow(class, hurt);
            let h = base.frame;
            let strength = format!("{:?}", base.players[0].impact_recovery());
            println!("\n== {class:?} defender, health {label}: contact H=frame {h}, {strength}");
            let mut safe = Vec::new();
            let mut rows: Vec<(Answer, Vec<Cell>)> = Vec::new();
            for a in ANSWERS {
                let Some(k) = first_act(&base, a) else {
                    println!("  {:<12} never available", name(a));
                    continue;
                };
                let full: Vec<(Cell, u32, String)> = (0..=S_MAX / 2)
                    .map(|s| follow_up(&base, a, k, s * 2))
                    .collect();
                let row: Vec<Cell> = full.iter().map(|f| f.0).collect();
                let first_hit = row.iter().position(|c| *c != Cell::Miss).map(|i| i * 2);
                let first_ko = row.iter().position(|c| *c == Cell::Knock).map(|i| i * 2);
                let line: String = row.iter().map(|c| ch(*c)).collect();
                println!(
                    "  {:<12} acts +{k:<3} first hit s={first_hit:?} first K s={first_ko:?} |{line}|",
                    name(a)
                );
                if let Some(f) = full.iter().find(|f| f.0 != Cell::Miss) {
                    println!(
                        "      earliest hit lands at +{} while defender was {}",
                        f.1, f.2
                    );
                }
                rows.push((a, row));
            }
            // The attacker's earliest start that lands on anyone who waits;
            // a blow thrown within 10 frames of it is "as early as he can".
            let s0 = rows[0]
                .1
                .iter()
                .position(|c| *c != Cell::Miss)
                .map_or(0, |i| i as u32 * 2);
            let mut extra = Vec::new();
            for (a, row) in &rows {
                let hit = (s0..=s0 + 10).any(|s| row[(s / 2) as usize] == Cell::Knock);
                if !hit {
                    if matches!(a, Answer::React(..)) {
                        extra.push(name(*a));
                    } else {
                        safe.push(name(*a));
                    }
                }
            }
            println!(
                "  attacker's earliest landing start s0={s0}; free-play answers also safe there: {extra:?}"
            );
            if safe.is_empty() {
                failures.push(format!("{class:?} at {label} health"));
            }
            println!(
                "  recovery answers with no knockdown from a blow started in [s0, s0+10]: {safe:?}"
            );
        }
    }
    assert!(failures.is_empty(), "every answer denied: {failures:?}");
}
