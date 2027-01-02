//! The first job, with ordinary controls. Use actual blades and a live animal
//! so a regression in the collision path cannot hide behind move-table tests.
use sim::breed::homes::{FIRST_HUNT, HARROW_HUNT_MARK};
use sim::input::Travel;
use sim::salvage::{Carry, Piece, Weapon};
use sim::{Class, Fx, Input, V3, World};

fn quarry(class: Class) -> (World, usize) {
    let mut w = World::versus_in([class; 2], sim::arena::ArenaId::YARD).seated(1);
    w.players[0] = sim::state::Player::new(class);
    assert!(w.begin_harrow_hunt());
    let (x, z) = HARROW_HUNT_MARK;
    let at = V3::new(Fx::from_int(x - 3), Fx::ZERO, Fx::from_int(z)).sub(w.map_origin());
    let t = w.terrain();
    let y = t.floor_below(t.over_the_lower(at.x, at.z));
    w.players[0].pos = V3::new(at.x, y, at.z);
    w.players[0].vel = V3::ZERO;
    if class == Class::Recruit {
        w.players[0].kit.take(Piece::Weapon(Weapon::Maul)).unwrap();
    } else {
        w.players[0].kit = Carry::GRADUATED;
    }
    step(&mut w, 0, 3);
    let slot = w.bred.slot_of(FIRST_HUNT).unwrap();
    (w, slot)
}

fn step(w: &mut World, bits: u16, n: usize) {
    for frame in 0..n {
        let input = Input::new(if frame < 2 { bits } else { 0 }).player_controls();
        w.advance([input, Input::default()]);
    }
}

#[test]
fn the_first_job_grants_the_clicks_and_keeps_interactions() {
    let blocked = Input::KEY_F
        | Input::KEY_R
        | Input::MECHANIC
        | Input::SPECIAL
        | Input::SIDE_A
        | Input::SIDE_B;
    let core = Input::LEFT | Input::RIGHT | Input::MIDDLE | Input::SPACE | Input::SHIFT | Input::W;
    let hands = Input::looking_at(core | blocked, 7500, -1250);
    let kept = Input::looking_at(core, 7500, -1250);
    assert_eq!(hands.travelling(Travel::ABILITY).player_controls(), kept);
    assert_eq!(
        hands.travelling(Travel::TAKE).player_controls(),
        kept.travelling(Travel::TAKE)
    );
    for class in sim::class::MOVERS {
        let mut w = World::with_classes([class; 2]);
        w.players[0].kit = Carry::GRADUATED;
        let mut idle = w.clone();
        for _ in 0..12 {
            w.advance([
                Input::new(blocked).travelling(Travel::ABILITY),
                Input::default(),
            ]);
            idle.advance([Input::default(); 2]);
        }
        assert_eq!(w.checksum(), idle.checksum(), "{class:?}");
    }
}

#[test]
fn a_rising_whirl_cuts_more_than_once_but_marks_once() {
    let (mut w, slot) = quarry(Class::ShadowReaver);
    let hp = w.bred.live[slot].health;
    step(&mut w, Input::SPACE | Input::RIGHT, 20);
    let struck = w.bred.live[slot];
    assert!(struck.health < hp);
    assert_eq!(struck.tally.marks(), 1);
    step(&mut w, 0, 10);
    let again = w.bred.live[slot];
    assert!(again.health < struck.health);
    assert_eq!(again.tally.marks(), 1);
    assert!(again.tally.clock() < struck.tally.clock());
}

/// The first hunt's animal takes more of a Recruit's blow than a class-neutral
/// creature would (`FirstRecruitWorth`: the hunt is fought as the Recruit,
/// 2027-01-02). The tests below compare a Recruit with a class on this body, so
/// they take that off while they run. One at a time: it is a global knob.
fn with_ordinary_recruit<R>(f: impl FnOnce() -> R) -> R {
    use std::sync::Mutex;
    static LOCK: Mutex<()> = Mutex::new(());
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let kept = sim::oven::scalar(sim::oven::Scalar::FirstRecruitWorth);
    sim::oven::set_scalar(sim::oven::Scalar::FirstRecruitWorth, 100);
    let out = f();
    sim::oven::set_scalar(sim::oven::Scalar::FirstRecruitWorth, kept);
    out
}

#[test]
fn the_shuriken_marks_a_generated_body_and_the_reave_collects_it() {
    with_ordinary_recruit(shuriken_body);
}

fn shuriken_body() {
    let (mut w, slot) = quarry(Class::ShadowReaver);
    let hp = w.bred.live[slot].health;
    let mut missed = w.clone();
    for i in 0..30 {
        missed.advance([
            Input::aimed(if i == 0 { Input::MIDDLE } else { 0 }, 16384),
            Input::default(),
        ]);
    }
    assert_eq!(missed.bred.live[slot].tally.marks(), 0);
    step(&mut w, Input::MIDDLE, 30);
    let marked = w.bred.live[slot];
    assert!(marked.health < hp);
    assert!(marked.tally.marks() > 0);
    let mut replay = w.clone();
    step(&mut w, Input::LEFT, 9);
    let hit = w.bred.live[slot];
    let (mut novice, target) = quarry(Class::Recruit);
    let start = novice.bred.live[target].health;
    step(&mut novice, Input::LEFT, 30);
    let hammer = start - novice.bred.live[target].health;
    assert!(hammer > 0);
    assert!(marked.health - hit.health > hammer);
    assert_eq!(hit.tally.marks(), 0);
    assert_eq!(sim::shadow::spent(hit.tally.cashed), marked.tally.marks());
    step(&mut w, 0, 21);
    assert!(w.bred.live[slot].health < hit.health);
    step(&mut replay, Input::LEFT, 30);
    assert_eq!(w.checksum(), replay.checksum());
}

#[test]
fn a_pack_member_can_be_marked_independently() {
    let mut w = World::hunt_of([Class::ShadowReaver; 2], sim::species::SpeciesId::GNATS);
    step(&mut w, 0, 3);
    let c = w.critters.iter().position(|c| c.alive()).unwrap();
    let here = w.players[0].pos;
    w.critters[c].pos = here.add(V3::new(Fx::from_int(2), Fx::ZERO, Fx::ZERO));
    w.critters[c].health = 1000;
    let mut seen = false;
    for i in 0..31 {
        let bits = if i == 0 {
            Input::SPACE | Input::RIGHT
        } else {
            0
        };
        w.advance([Input::new(bits), Input::default()]);
        if w.critters[c].health < 1000 {
            assert_eq!(w.critters[c].tally.marks(), 1);
            seen = true;
        }
    }
    assert!(seen, "the whirl missed");
}

// Four complete Rend strings before the Blood mage can use her stains.
const OPENING: i32 = 240;
const EXCHANGE: i32 = 600;

/// Ten seconds against the same defended animal. Give it enough health to
/// measure a full exchange, and hold its attacks so every class has equal
/// opportunity. Turn and close again after lunging through it. Keep recovery,
/// hitstop, marks, ticks and misses. The live hunt separately tests evasion.
fn exchange(class: Class, spear: bool) -> (i32, i32) {
    let (mut w, slot) = quarry(class);
    if spear {
        w.players[0].kit = Carry::NONE;
        w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    }
    w.bred.live[slot].health = 10000;
    let mut opening = 0;
    for i in 0..EXCHANGE {
        w.bred.live[slot].stun = 200;
        let to = w.bred.live[slot].pos().sub(w.players[0].pos);
        let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
        let (button, pitch) = match class {
            Class::Elementalist => (Input::MIDDLE, -7600),
            Class::ShadowReaver if i % 60 < 30 => (Input::MIDDLE, 0),
            _ => (Input::LEFT, 0),
        };
        let mut bits = if i % 15 < 2 { button } else { 0 };
        if to.flat_len() > Fx::from_int(3) {
            bits |= Input::W;
        }
        w.advance([
            Input::looking_at(bits, yaw, pitch).player_controls(),
            Input::default(),
        ]);
        assert_eq!(w.bred.slot_of(FIRST_HUNT), Some(slot));
        if i < OPENING {
            if class == Class::BloodMage {
                assert!(!w.players[0].on_blood, "already on her own ground at {i}");
            }
            opening = 10000 - i32::from(w.bred.live[slot].health);
        }
    }
    let damage = 10000 - i32::from(w.bred.live[slot].health);
    println!("{class:?} spear={spear} dealt {opening} in {OPENING} frames, {damage} in {EXCHANGE}");
    (damage, opening)
}

#[test]
// (2027-01-02: the bound was 1.6 to 2.5 times. With the first quarry's guard at
// 18% and long openings (docs/context/creatures/first-hunt-tuning.md) the weak
// Recruit's chip through the guard is smaller, so a class is 1.8 to 4.7 times it.)
fn a_first_job_roughly_doubles_armed_recruit_throughput() {
    with_ordinary_recruit(doubles_recruit_throughput);
}

fn doubles_recruit_throughput() {
    let hammer = exchange(Class::Recruit, false);
    let spear = exchange(Class::Recruit, true);
    assert!(hammer.0 > 0 && spear.0 > 0);
    for class in sim::class::MOVERS {
        let (damage, opening) = exchange(class, false);
        for (armed, start) in [hammer, spear] {
            // A long finish on her own ground could hide a weak core.
            if class == Class::BloodMage {
                assert!(
                    (start * 16..=start * 25).contains(&(opening * 10)),
                    "Blood mage before her stains: {opening} vs {start} in {OPENING} frames"
                );
            }
            assert!(
                (armed * 16..=armed * 50).contains(&(damage * 10)),
                "{class:?}: {damage} vs {armed}"
            );
        }
    }
}

#[test]
fn a_salvaged_weapon_improves_the_ordinary_hit() {
    use sim::moves::champion::*;
    let hit = |slot| {
        sim::tuning::creature_worth(Class::Recruit, sim::moves::get(Class::Recruit, slot).damage)
    };
    assert!((4..=6).contains(&hit(SWORD_GROUND)));
    for slot in [SPEAR_GROUND, HAMMER_GROUND] {
        assert!((10..20).contains(&hit(slot)));
    }
}

#[test]
fn pack_damage_matches_the_same_class_budget_once() {
    let mut w = World::hunt_of([Class::ShadowReaver; 2], sim::species::SpeciesId::GNATS);
    step(&mut w, 0, 3);
    let c = w.critters.iter().position(|c| c.alive()).unwrap();
    w.critters[c].health = 1000;
    for class in sim::class::MOVERS {
        let before = w.critters[c].health;
        let dealt = sim::pack::hurt(
            &mut w.pack,
            &mut w.critters,
            c,
            100,
            V3::ZERO,
            Fx::ZERO,
            Fx::ZERO,
            sim::pack::By::of(0, class, 0),
        );
        assert_eq!(dealt, sim::tuning::creature_worth(class, 100));
        assert_eq!(dealt, i32::from(before - w.critters[c].health));
    }
}
