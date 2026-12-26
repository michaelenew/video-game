//! **A fighter struck shows what a creature struck shows** (`view::hits`):
//! one blow with its striker and amount, a kill, and nothing for what is no
//! blow -- a heal, a respawn, a new round, a rollback, a block, or what a
//! fighter pays himself.

use sim::class::Mechanic;
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, World};
use view::hits::{BODIES, FIGHTERS_AT, Hits, place};

const ONE: usize = FIGHTERS_AT + 1;

/// Two fighters, seat 0 looking along at seat 1, `apart` metres off.
fn duel(classes: [Class; 2], apart: i32) -> World {
    let mut w = World::with_classes(classes);
    let at = w.players[0].pos;
    w.players[1].pos = sim::V3::new(at.x.add(Fx::from_int(apart)), at.y, at.z);
    w.players[1].facing = sim::V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO);
    w
}

/// Run `frames` frames: seat 0 holds `bits` from frame 4 to 8, seat 1 holds
/// `guard` throughout.
fn run(w: &mut World, h: &mut Hits, seat: usize, frames: u32, bits: u16, guard: u16) -> bool {
    let mut warm = false;
    for f in 0..frames {
        let mut all = [Input::default(); MAX_PLAYERS];
        all[0] = Input::aimed(if (4..8).contains(&f) { bits } else { 0 }, 0);
        all[1] = Input::aimed(guard, 0x8000);
        w.advance(all);
        h.frame(w, seat, 60);
        warm |= h.tick() > 0.0;
    }
    warm
}

fn quiet(h: &Hits) {
    for slot in 0..BODIES {
        assert_eq!(h.struck(slot), None, "slot {slot}");
    }
    assert_eq!(h.numbers(0.0).count(), 0);
}

#[test]
fn a_fighter_struck_gives_a_blow_with_its_striker_and_amount() {
    let mut w = duel([Class::Champion; 2], 2);
    let mut h = Hits::default();
    let full = w.players[1].health;
    assert!(run(&mut w, &mut h, 0, 60, Input::LEFT, 0), "crosshair");
    let lost = full - w.players[1].health;
    assert!(lost > 0, "the staging");
    let blow = h.struck(ONE).expect("a blow");
    assert_eq!(blow.amount, lost);
    assert_eq!(blow.by.map(|b| (b.seat, b.effect)), Some((0, None)));
    assert!(!blow.killed && !blow.tick && blow.beast.is_none());
    assert_eq!(h.struck(FIGHTERS_AT), None, "nobody struck himself");
    let n: Vec<_> = h.numbers(0.0).map(|n| (n.slot, n.amount)).collect();
    assert_eq!(n, [(ONE, lost)]);
    // Met on his column, the side of the striker, at the swing's height.
    let at = place(&w, ONE, blow.by).expect("a place").at;
    let p = w.players[1].pos;
    assert!(at[0] < p.x.to_f32_for_render(), "{at:?}");
    let up = at[1] - p.y.to_f32_for_render();
    assert!((0.3..1.8).contains(&up), "{up}");
}

/// The watched seat's own body: the blow is there for it to show, with no
/// number, no total and no warm crosshair.
#[test]
fn your_own_body_has_no_number() {
    let mut w = duel([Class::Champion; 2], 2);
    let mut h = Hits::default();
    let mut warm = false;
    for _ in 0..3 {
        warm |= run(&mut w, &mut h, 1, 40, Input::LEFT, 0);
    }
    assert!(h.struck(ONE).is_some());
    assert!(!warm);
    assert_eq!(h.numbers(0.0).count() + usize::from(h.run().is_some()), 0);
}

#[test]
fn a_thrown_thing_is_its_throwers() {
    let mut landed = 0;
    for turn in -6..=6 {
        let mut w = duel([Class::ShadowReaver, Class::Champion], 7);
        let mut h = Hits::default();
        let full = w.players[1].health;
        for f in 0..70 {
            let mut all = [Input::default(); MAX_PLAYERS];
            let bits = if (4..8).contains(&f) {
                Input::MIDDLE
            } else {
                0
            };
            all[0] = Input::aimed(bits, (turn * 1_000i32) as u16);
            w.advance(all);
            h.frame(&w, 0, 60);
        }
        assert_eq!(
            h.struck(ONE).is_some(),
            w.players[1].health < full,
            "{turn}"
        );
        if let Some(by) = h.struck(ONE).map(|b| b.by.expect("somebody threw it")) {
            assert_eq!(by.seat, 0);
            landed += 1;
        }
    }
    assert!(landed > 0, "no blade landed at any turn");
}

#[test]
fn a_kill_is_a_kill() {
    let mut w = duel([Class::Champion; 2], 2);
    w.players[1].health = 3;
    let mut h = Hits::default();
    run(&mut w, &mut h, 0, 60, Input::LEFT, 0);
    let blow = h.struck(ONE).expect("a blow");
    assert!(blow.killed, "{blow:?}");
    assert_eq!(blow.amount, 3);
}

#[test]
fn a_blocked_blow_shows_nothing() {
    let mut w = duel([Class::Champion, Class::Bulwark], 2);
    let mut h = Hits::default();
    let full = w.players[1].health;
    run(&mut w, &mut h, 0, 60, Input::LEFT, Input::RIGHT);
    assert_eq!(w.players[1].health, full, "the staging: blocked");
    quiet(&h);
}

/// Health up again -- a heal, a respawn, a new round, a change of class --
/// is never a blow, and the next blow is told from where it now stands.
#[test]
fn health_coming_back_is_no_blow() {
    for how in ["heal", "respawn", "round", "class"] {
        let mut w = duel([Class::Champion; 2], 12);
        let mut h = Hits::default();
        let step = |w: &mut World, h: &mut Hits| {
            w.frame += 1;
            h.frame(w, 0, 60);
        };
        step(&mut w, &mut h);
        let full = w.players[1].health;
        w.players[1].health = if how == "respawn" { 0 } else { full / 2 };
        step(&mut w, &mut h);
        match how {
            "heal" => w.players[1].health = full * 3 / 4,
            "round" => {
                w.players[1].health = full;
            }
            "class" => w.players[1].class = Class::Elementalist,
            _ => w.players[1].health = full,
        }
        step(&mut w, &mut h);
        step(&mut w, &mut h);
        quiet(&h);
        // A blow straight after, by an arm, counts only what it took.
        w.players[1].health -= 5;
        w.players[1].taken += 1;
        step(&mut w, &mut h);
        assert_eq!(h.struck(ONE).map(|b| b.amount), Some(5), "{how}");
    }
}

#[test]
fn a_blow_made_again_is_one_number() {
    let mut w = duel([Class::Champion; 2], 12);
    let mut h = Hits::default();
    w.frame += 20;
    h.frame(&w, 0, 60);
    let before = w.clone();
    let hurt = |w: &mut World| {
        w.players[1].health -= 30;
        w.players[1].taken += 1;
    };
    w.frame += 1;
    hurt(&mut w);
    h.frame(&w, 0, 60);
    let mut w = before;
    w.frame -= 4;
    h.frame(&w, 0, 60);
    w.frame += 12;
    hurt(&mut w);
    h.frame(&w, 0, 60);
    assert_eq!(h.numbers(0.0).count(), 1);
    assert_eq!(h.run(), None);
}

/// The Blood mage pays on every press, and at nobody that is no blow.
#[test]
fn a_blood_mage_casting_at_nobody_is_not_struck() {
    let mut paid = false;
    for bits in [Input::LEFT, Input::RIGHT, Input::MIDDLE, Input::SIDE_A] {
        let mut w = duel([Class::BloodMage, Class::Champion], 30);
        let mut h = Hits::default();
        let full = w.players[0].health;
        for f in 0..240u32 {
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = Input::aimed(if f % 60 < 8 && f % 60 >= 4 { bits } else { 0 }, 0);
            w.advance(all);
            h.frame(&w, 1, 60);
            paid |= w.players[0].health < full;
        }
        quiet(&h);
    }
    assert!(paid, "the staging: she paid for one of them");
}

/// The Dual mage's bars burn her when one is far over the other.
#[test]
fn a_dual_mage_over_her_bar_is_not_struck() {
    let mut w = duel([Class::DualMage, Class::Champion], 30);
    let mut h = Hits::default();
    let full = w.players[0].health;
    let Mechanic::Meter { dark, .. } = &mut w.players[0].mechanic else {
        panic!("she has bars");
    };
    *dark = Fx::from_int(sim::tuning::meter_max());
    run(&mut w, &mut h, 1, 180, 0, 0);
    assert!(w.players[0].health < full, "the staging: she burns");
    quiet(&h);
}

/// The Ridgeback's own blow, by the simulation, on a fighter who stands and
/// takes it: named for the creature, and no fighter's.
#[test]
fn a_creatures_blow_names_the_creature() {
    let mut w = World::hunt_of([Class::Champion; 2], SpeciesId::RIDGEBACK);
    let mut h = Hits::default();
    let mut blows = [0u32; 2];
    let m = w.monsters[0].unwrap().pos;
    w.players[0].pos = sim::V3::new(m.x.sub(Fx::from_int(4)), w.players[0].pos.y, m.z);
    for _ in 0..1_800 {
        w.advance([Input::default(); MAX_PLAYERS]);
        h.frame(&w, 1, 60);
        for (seat, n) in blows.iter_mut().enumerate() {
            if let Some(b) = h.struck(FIGHTERS_AT + seat).filter(|b| b.ago == 0) {
                assert_eq!((b.by, b.beast), (None, Some(0)), "{b:?}");
                *n += 1;
            }
        }
    }
    assert!(blows.iter().sum::<u32>() > 0, "it never struck");
}
