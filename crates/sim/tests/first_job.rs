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

#[test]
fn the_shuriken_marks_a_generated_body_and_the_reave_collects_it() {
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
    assert!(hp - marked.health >= 10);
    assert!(marked.tally.marks() > 0);
    let mut replay = w.clone();
    step(&mut w, Input::LEFT, 9);
    let hit = w.bred.live[slot];
    let hammer = sim::moves::get(Class::Recruit, sim::moves::champion::HAMMER_GROUND);
    assert!(i32::from(marked.health - hit.health) > hammer.damage);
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

/// From the same spot, with the same time budget, including recovery,
/// landing and misses. Aim fire at the animal's feet. These are simple
/// single-button choices, without tuning a combo to beat the benchmark.
#[test]
fn an_ordinary_opening_exchange_beats_the_salvaged_maul() {
    let exchange = |class: Class, click: u16, pitch: i16| {
        let (mut w, slot) = quarry(class);
        let health = w.bred.live[slot].health;
        for i in 0..145 {
            let bits = if i % 30 < 2 { click } else { 0 };
            w.advance([
                Input::looking_at(bits, 0, pitch).player_controls(),
                Input::default(),
            ]);
        }
        let damage = health - w.bred.live[slot].health;
        println!("{class:?} dealt {damage}");
        damage
    };
    let hammer = exchange(Class::Recruit, Input::LEFT, 0);
    assert!(hammer > 0);
    for class in sim::class::MOVERS {
        let (button, pitch) = match class {
            Class::Elementalist => (Input::MIDDLE, -7600),
            Class::ShadowReaver => (Input::MIDDLE, 0),
            _ => (Input::LEFT, 0),
        };
        assert!(exchange(class, button, pitch) > hammer, "{class:?}");
    }
}
