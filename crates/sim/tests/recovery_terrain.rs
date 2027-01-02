//! A real Champion hammer hit on a defender standing against terrain: a wall,
//! a ledge it is driven off, a rim it can catch, the water. Each reaction
//! starts with a connected attack. Run with `--nocapture` for the frame
//! numbers, measured from contact (the step in which the damage lands).
//!
//! Also: a light poke never floors anybody, and its hit-stun stays within the
//! move table's figure plus the swell the victim's lost health buys.

use std::sync::Mutex;

use sim::arena::ArenaId;
use sim::class::ALL_CLASSES;
use sim::math::atan2_turns;
use sim::moves::{self, champion as champion_moves};
use sim::oven::{Knob, MoveField};
use sim::state::{Action, ImpactRecovery};
use sim::{Class, Fx, Input, V3, World, tuning as t, valley};

const EAST: u16 = 0;
const WEST: u16 = 1 << 15;

// The Oven overlays a world's match edits on a shared store each tick.
static OVEN: Mutex<()> = Mutex::new(());

fn step(world: &mut World) {
    world.advance([Input::aimed(0, WEST), Input::aimed(0, EAST)]);
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn tenths(v: i32) -> Fx {
    Fx::ratio(v, 10)
}

fn is_free(w: &World) -> bool {
    w.players[0].action.actionable() && w.players[0].impact_recovery() == ImpactRecovery::None
}

fn is_prone(w: &World) -> bool {
    matches!(w.players[0].impact_recovery(), ImpactRecovery::Prone { .. })
}

/// What happened to the defender after a hammer hit, in frames from contact.
#[derive(Debug, Default)]
struct Tape {
    contact: u32,
    prone: Option<u32>,
    free: Option<u32>,
    /// First frame after contact the defender could act, prone or not.
    acts: Option<u32>,
    /// First frame a ledge was held.
    caught: Option<u32>,
    /// First frame the defender swam.
    swimming: Option<u32>,
    /// First frame the reaction was over while still off the floor.
    cleared_aloft: Option<u32>,
    /// Was the reaction an airborne one at any time?
    was_airborne: bool,
    start: V3,
    end: V3,
    lowest: Fx,
}

/// The attacker throws the grounded hammer until it lands, then the tape runs
/// for `span` frames with nobody touching anything.
fn hammer_tape(world: &mut World, span: u32) -> Tape {
    let health = world.players[0].health;
    let mut landed = false;
    for f in 0..200 {
        // A tap, not a hold: a held hammer is the charged shockwave.
        let tap = if f == 0 { Input::MIDDLE } else { 0 };
        world.advance([Input::aimed(0, WEST), Input::aimed(tap, EAST)]);
        if world.players[0].health < health {
            landed = true;
            break;
        }
    }
    assert!(landed, "the hammer never landed");
    let mut tape = Tape {
        contact: world.frame,
        start: world.players[0].pos,
        lowest: world.players[0].pos.y,
        ..Tape::default()
    };
    for _ in 0..span {
        let p = &world.players[0];
        let at = world.frame - tape.contact;
        if is_prone(world) {
            tape.prone.get_or_insert(at);
        }
        if matches!(p.impact_recovery(), ImpactRecovery::Airborne { .. }) {
            tape.was_airborne = true;
        }
        if p.ledge.is_some() {
            tape.caught.get_or_insert(at);
        }
        if sim::water::afloat(p, &world.terrain()) {
            tape.swimming.get_or_insert(at);
        }
        if tape.was_airborne && !p.grounded && is_free(world) {
            tape.cleared_aloft.get_or_insert(at);
        }
        if is_free(world) {
            tape.acts.get_or_insert(at);
        }
        if is_free(world) && tape.prone.is_some() {
            tape.free.get_or_insert(at);
        }
        tape.lowest = tape.lowest.min(p.pos.y);
        step(world);
    }
    tape.end = world.players[0].pos;
    tape
}

fn set_hammer(world: &mut World, lift: Fx, shove: Fx) {
    let launch = Knob::Move(
        Class::Champion,
        champion_moves::HAMMER_GROUND as usize,
        MoveField::Launch,
    );
    let knock = Knob::Move(
        Class::Champion,
        champion_moves::HAMMER_GROUND as usize,
        MoveField::Knockback,
    );
    assert!(world.edits.set(launch.cell(), lift.raw()));
    assert!(world.edits.set(knock.cell(), shove.raw()));
}

/// Proving ground, attacker 1.2 m west of the defender, both standing at
/// height `y` and let settle.
fn proving(defender_x: Fx, z: Fx, y: Fx) -> World {
    let mut w = World::with_classes([Class::Champion, Class::Champion]);
    w.players[0].pos = V3::new(defender_x, y, z);
    w.players[1].pos = V3::new(defender_x.sub(tenths(12)), y, z);
    for _ in 0..20 {
        step(&mut w);
    }
    w
}

#[test]
fn a_wall_stops_the_thrown_defender_and_still_leaves_a_prone_window() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut w = proving(tenths(132), m(8), Fx::ZERO);
    let tape = hammer_tape(&mut w, 200);
    println!(
        "wall: x {:?} -> {:?} ({:.2} -> {:.2} m), prone +{:?}, can act +{:?}",
        tape.start.x,
        tape.end.x,
        tape.start.x.to_f32_for_render(),
        tape.end.x.to_f32_for_render(),
        tape.prone,
        tape.free
    );
    // Thrown east, it stops against the wall at about 13.5 m rather than
    // passing it, and is not let out early for having nowhere to go.
    assert!(
        tape.end.x.to_f32_for_render() < 13.8,
        "the wall did not stop it: x {:?}",
        tape.end.x
    );
    assert!(tape.end.x.raw() >= tape.start.x.raw());
    let prone = tape.prone.expect("it never went prone against the wall");
    let free = tape.free.expect("it never got up");
    assert!(free > prone, "no window between prone and free");
}

#[test]
fn a_ledge_descent_lands_prone_and_can_act() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    // The low platform's east edge; the defender stands 0.2 m short of the
    // rim probed at x 8.8.
    let mut w = proving(tenths(88), m(0), tenths(15));
    let top = w.players[0].pos.y;
    assert!(
        w.players[0].grounded && top.raw() > 0,
        "not on the platform"
    );
    let tape = hammer_tape(&mut w, 240);
    println!(
        "ledge descent: x {:.2} -> {:.2}, y {:.2} -> {:.2} (lowest {:.2}), prone +{:?}, can act +{:?}",
        tape.start.x.to_f32_for_render(),
        tape.end.x.to_f32_for_render(),
        top.to_f32_for_render(),
        tape.end.y.to_f32_for_render(),
        tape.lowest.to_f32_for_render(),
        tape.prone,
        tape.free
    );
    assert!(
        tape.lowest.raw() < top.raw(),
        "it did not leave the platform's top"
    );
    let drop = top.sub(tape.end.y).to_f32_for_render();
    assert!(drop > 0.5, "it did not fall: dropped {drop:.2} m");
    assert!(w.players[0].grounded, "it never came to rest");
    let prone = tape.prone.expect("it never landed prone");
    let free = tape.free.expect("it never got up after the fall");
    assert!(free > prone);
}

#[test]
fn a_tumbling_defender_catches_the_rim_and_the_catch_clears_the_reaction() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut w = World::versus_in([Class::Champion, Class::Champion], ArenaId::RANGE);
    let at = V3::new(tenths(228), m(12), m(0));
    w.players[0].pos = at;
    w.players[1].pos = V3::new(at.x.sub(tenths(12)), m(12), m(0));
    for p in &mut w.players {
        p.grounded = true;
    }
    set_hammer(&mut w, m(9), tenths(32));
    for _ in 0..2 {
        step(&mut w);
    }
    let tape = hammer_tape(&mut w, 200);
    println!(
        "catch: caught +{:?}, cleared while aloft +{:?}, prone +{:?}, end y {:.2}",
        tape.caught,
        tape.cleared_aloft,
        tape.prone,
        tape.end.y.to_f32_for_render()
    );
    assert!(tape.was_airborne, "the hit did not launch it");
    let caught = tape.caught.expect("it never caught the rim");
    assert!(
        tape.end.y.to_f32_for_render() > 6.0,
        "it fell to the floor instead of holding on: y {:?}",
        tape.end.y
    );
    // Once it holds the rim the reaction is over.
    assert!(
        tape.prone.is_none(),
        "it still went prone after catching the rim"
    );
    assert_ne!(
        w.players[0].impact_recovery(),
        ImpactRecovery::Airborne { can_recover: false }
    );
    assert!(caught < 120);
}

fn water_hit(x: Fx) -> (Tape, World) {
    assert!(t::water_fight(), "fighting while swimming is on as built");
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        2,
    );
    // The valley's places are peaceful; the Range's heave line is what makes
    // a place a fight without touching the lake or its water.
    w.heave.line = sim::heave::RANGE_LINE;
    assert!(w.pvp(), "the fighters cannot hurt each other");
    let terrain = w.terrain();
    let z = m(405);
    let ax = x.sub(tenths(12));
    let floor = |x: Fx| terrain.relief_at(sim::atlas::lower_land(x, z));
    w.players[0].pos = V3::new(x, floor(x), z);
    w.players[1].pos = V3::new(ax, floor(ax), z);
    w.players[0].vel = V3::ZERO;
    w.players[1].vel = V3::ZERO;
    for _ in 0..3 {
        step(&mut w);
    }
    let tape = hammer_tape(&mut w, 240);
    (tape, w)
}

#[test]
fn a_hit_on_the_water_bank_never_leaves_the_fighter_stuck_prone() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    // x -19 is the bank probed (1.4 m of water); x -15 is over 2 m.
    for (x, must_swim) in [(m(-19), false), (m(-15), true)] {
        let (tape, w) = water_hit(x);
        println!(
            "water at x {:.0}: acts +{:?}, swimming +{:?}, prone +{:?}, x {:.2} -> {:.2}, y {:.2} -> {:.2}",
            x.to_f32_for_render(),
            tape.acts,
            tape.swimming,
            tape.prone,
            tape.start.x.to_f32_for_render(),
            tape.end.x.to_f32_for_render(),
            tape.start.y.to_f32_for_render(),
            tape.end.y.to_f32_for_render(),
        );
        assert!(tape.prone.is_none(), "stuck prone in the water");
        let acts = tape.acts.expect("control never returned in the water");
        assert!(acts < 90, "control came back only at +{acts}");
        assert!(is_free(&w), "control did not last");
        if must_swim {
            assert!(tape.swimming.is_some(), "the hit never put it in the water");
        }
    }
}

// ---------------------------------------------------------------------------
// Light pokes keep their rhythm
// ---------------------------------------------------------------------------

/// The button that throws a class's light attack.
fn light_button(class: Class) -> u16 {
    match class {
        Class::Elementalist => moves::elementalist::keys::WEAK_PUSH,
        _ => Input::LEFT,
    }
}

fn yaw_at(from: V3, to: V3) -> u16 {
    (atan2_turns(to.z.sub(from.z), to.x.sub(from.x)).raw() & 0xFFFF) as u16
}

/// The swell's own ceiling on a table stun: `base * (1 + swell_hitstun)`.
fn swell_ceiling(base: u16) -> i32 {
    Fx::from_int(i32::from(base))
        .mul(Fx::ONE.add(t::swell_hitstun()))
        .to_int()
        + 1
}

#[test]
fn light_pokes_never_floor_and_keep_their_stun_within_the_table() {
    let _oven = OVEN.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(ALL_CLASSES.len(), 6);
    let mut failures = Vec::new();
    // Every class's left-click poke; the Elementalist's Bolt goes through
    // fighters without hurting them (`tests/beam.rs`), so it is measured to
    // hit nobody, and her Fire pillar tap -- the weakest of hers that does
    // hit a fighter -- is measured beside it, for the record, not asserted.
    let mut entries: Vec<(Class, u16, bool, &str)> = ALL_CLASSES
        .iter()
        .map(|c| (*c, light_button(*c), *c != Class::Elementalist, ""))
        .collect();
    entries.push((
        Class::Elementalist,
        Input::MIDDLE,
        false,
        " (fire pillar, info)",
    ));
    for (class, button, must_hit, note) in entries {
        let table = moves::table(class);
        let mut largest = 0u16;
        let mut hits = 0u32;
        let mut floored = 0u32;
        for (label, hurt) in [("full", 1), ("quarter", 4)] {
            let mut w = World::with_classes([Class::Champion, class]);
            let y = w.players[0].pos.y;
            let home = V3::new(m(-6), y, m(8));
            let front = V3::new(m(-6).add(tenths(15)), y, m(8));
            w.players[1].pos = home;
            w.players[0].pos = front;
            let start = w.players[0].health / hurt;
            w.players[0].health = start;
            let mut last_kind = None;
            for _ in 0..(10 * sim::TICK_HZ) {
                // The duel goes on: the defender is put back in front of the
                // attacker when he has been shoved out of reach and is free.
                if is_free(&w) && w.players[0].pos.sub(w.players[1].pos).flat_len() > tenths(25) {
                    w.players[0].pos = V3::new(front.x, w.players[0].pos.y, front.z);
                    w.players[0].vel = V3::ZERO;
                }
                let aim = yaw_at(w.players[1].pos, w.players[0].pos);
                // One click each time the attacker is free, released at once
                // (a held click is a charge or a hold for some classes).
                let press = if w.players[1].action.actionable() && w.players[1].frozen == 0 {
                    button
                } else {
                    0
                };
                if let Some(k) = w.players[1].action.attack_kind() {
                    last_kind = Some(k);
                }
                let before = w.players[0].health;
                // The crosshair on the defender's chest, as a player aims.
                let (me, them) = (&w.players[1], &w.players[0]);
                let chest = V3::new(them.pos.x, them.pos.y.add(tenths(12)), them.pos.z);
                let pitch = sim::aim::look_onto(me.pos, aim, me.aloft, me.clear, chest);
                w.advance([Input::aimed(0, WEST), Input::looking_at(press, aim, pitch)]);
                if w.players[0].health < before {
                    hits += 1;
                    let kind = w.players[1].action.attack_kind().or(last_kind);
                    let p = &w.players[0];
                    let recovery = p.impact_recovery();
                    let stun = match p.action {
                        Action::HitStun { left } => left,
                        _ => 0,
                    };
                    largest = largest.max(stun);
                    if recovery != ImpactRecovery::None {
                        floored += 1;
                    }
                    if recovery != ImpactRecovery::None && must_hit {
                        failures.push(format!(
                            "{class:?} {kind:?} at {label} health FLOORED the defender: \
                             {recovery:?}, hitstun {stun}, vel {:?}",
                            p.vel
                        ));
                    }
                    if let Some(k) = kind {
                        let base = table[k as usize].hitstun;
                        if i32::from(stun) > swell_ceiling(base) {
                            failures.push(format!(
                                "{class:?} {} at {label} health: stun {stun} over table {base} \
                                 plus swell ({})",
                                table[k as usize].name,
                                swell_ceiling(base)
                            ));
                        }
                    }
                    w.players[0].health = start;
                }
            }
        }
        println!(
            "{class:?}{note}: {hits} damaging frames in two 10 s duels, {floored} floored, \
             largest stun {largest}f, poke table stun {}f",
            table[0].hitstun
        );
        if must_hit {
            assert!(hits > 0, "{class:?} never landed a light hit");
        } else if note.is_empty() {
            assert_eq!(hits, 0, "{class:?}'s Bolt hurt a fighter");
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
