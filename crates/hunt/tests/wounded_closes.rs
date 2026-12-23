//! **A wounded creature comes on; it does not swing at nobody.** "Wounded
//! animals commit harder" (`Common::HurtAggression`) is a bonus on a move that
//! fits where its target stands, never a reason to throw one that does not
//! (`Monster::appetite`; the feel log, 2026-12-23). Until then the bonus was
//! added whatever the range, so from the first hundredth of its health gone a
//! creature stood and swung at a fighter it could not reach.
//!
//! Every hand-made creature with that knob above nothing, in its own arena on
//! dry land, at half its health, with a fighter standing 25 m off.

use sim::monster::{Doing, MAX_MONSTERS};
use sim::species::{self, Species};
use sim::state::Phase;
use sim::{Class, Input, V3, World, fixed::Fx};

/// What it did about a fighter who stood still out of its reach.
struct Reading {
    /// Moves that do damage begun, and those begun with the place it believes
    /// she is at (`Brain::seen`, which is where she was until it looks again)
    /// past the furthest the move scores at (`ideal_range + range_span`).
    begun: u32,
    at_nobody: u32,
    /// The frame it first stood within 8 m of her.
    arrived: Option<u32>,
}

/// `hurt`: the share of its health it has lost, in hundredths.
fn stand_off(sp: &'static Species, hurt: i32) -> Option<Reading> {
    let mut w = World::hunt_of([Class::Champion; 2], sp.id);
    w.monsters[0]?;
    for slot in 1..MAX_MONSTERS {
        w.monsters[slot] = None;
    }
    w.players[1].health = 0;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    let full = sp.health();
    // Off toward the middle of the arena, so it is not in a wall.
    let at = w.monsters[0]?.pos;
    let middle = V3::ZERO.sub(at);
    let dir = if middle.flat_len() < Fx::ONE {
        V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
    } else {
        V3::new(middle.x, Fx::ZERO, middle.z).normalized()
    };
    let spot = at.add(dir.scale(Fx::from_int(25)));
    let y = w
        .terrain()
        .floor_below(V3::new(spot.x, Fx::from_int(1000), spot.z));
    let spot = V3::new(spot.x, y, spot.z);
    let whole = w.players[0].health;
    let mut out = Reading {
        begun: 0,
        at_nobody: 0,
        arrived: None,
    };
    let mut was = Doing::Prowl;
    for frame in 0..900 {
        w.players[0].pos = spot;
        w.players[0].vel = V3::ZERO;
        w.players[0].health = whole;
        if let Some(it) = w.monsters[0].as_mut() {
            it.health = full - full * hurt / 100;
        }
        w.advance([Input::default(); 2]);
        if !matches!(w.phase, Phase::Fighting) {
            break;
        }
        let it = w.monsters[0]?;
        let gap = sim::math::wide_flat_dist(it.pos, spot);
        if gap <= Fx::from_int(8) && out.arrived.is_none() {
            out.arrived = Some(frame);
        }
        if let Doing::Startup { kind, .. } = it.doing
            && !matches!(was, Doing::Startup { kind: k, .. } if k == kind)
        {
            let a = sp.attack(kind);
            if a.damage > 0 {
                out.begun += 1;
                let aimed = sim::math::wide_flat_dist(it.pos, it.brain.seen);
                // A step's slack: the move was chosen a frame ago.
                if aimed > a.ideal_range.add(a.range_span).add(Fx::ONE) {
                    out.at_nobody += 1;
                }
            }
        }
        was = it.doing;
    }
    Some(out)
}

#[test]
fn a_wounded_creature_does_not_swing_at_a_fighter_out_of_its_reach() {
    let mut read = 0;
    let mut wrong = Vec::new();
    for sp in species::all().filter(|s| s.hurt_aggression() > 0) {
        let (Some(whole), Some(hurt)) = (stand_off(sp, 0), stand_off(sp, 50)) else {
            continue;
        };
        read += 1;
        for (how, r) in [("whole", &whole), ("hurt", &hurt)] {
            println!(
                "{:12} {how:5}: begun {:2}, at nobody {:2}, within 8 m {}",
                sp.name,
                r.begun,
                r.at_nobody,
                r.arrived.map_or("never".to_string(), |f| format!(
                    "after {:.1} s",
                    f as f32 / 60.0
                ))
            );
        }
        // Against itself whole: a creature whose own mind throws a move from
        // out of reach (the Broodmother's screech, her web) does so either way.
        if hurt.at_nobody > whole.at_nobody {
            wrong.push(sp.name);
        }
    }
    assert!(read >= 3, "only {read} creatures read");
    assert!(wrong.is_empty(), "hurt, these swung at nobody: {wrong:?}");
}
