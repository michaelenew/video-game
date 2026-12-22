//! **The first class, at the top of the climb** (`World::may_step_up`,
//! `Destination::Become`, `docs/world/systems/top-reward.md`): a Novice at the
//! stop on the Underfall's lid takes a mover's class; nobody else, nowhere
//! else; and it is kept.

use sim::arena::ArenaId;
use sim::class::{ALL_CLASSES, MOVERS};
use sim::input::{Destination, Travel};
use sim::replay::{Event, Start, Tape};
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::summit;
use sim::{Class, Fx, Input, V3};

fn ask(travel: Travel) -> [Input; 2] {
    [Input::default().travelling(travel), Input::default()]
}

fn idle() -> [Input; 2] {
    [Input::default(); 2]
}

fn start() -> Start {
    Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
    }
    .tidied()
}

/// A place on the ledge, two metres in front of the cairn, map metres.
fn on_the_ledge() -> V3 {
    summit::cairn().add(V3::new(Fx::from_int(2), Fx::ZERO, Fx::ZERO))
}

fn stand(w: &mut World, map: V3) {
    let at = map.sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    for _ in 0..30 {
        w.advance(idle());
    }
}

/// A Novice with a spear and a salve, stood at the stop.
fn at_the_stop() -> World {
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    let kit = &mut w.players[0].kit;
    kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    kit.take(Piece::Salve).unwrap();
    stand(&mut w, on_the_ledge());
    assert!(w.may_step_up(0), "stood at the cairn");
    w
}

#[test]
fn the_word_round_trips_for_every_class() {
    for class in ALL_CLASSES {
        assert_eq!(
            Travel::step_up(class).destination(),
            Some(Destination::Become(class))
        );
    }
}

#[test]
fn a_novice_at_the_cairn_becomes_each_mover() {
    for class in MOVERS {
        let mut w = at_the_stop();
        w.advance(ask(Travel::step_up(class)));
        let p = w.players[0];
        assert_eq!(p.class, class);
        assert_eq!(p.kit, Carry::GRADUATED, "{}", class.name());
        assert!(!p.kit.is_novice());
        assert!(p.health > 0);
        assert!(!w.may_step_up(0), "it is taken once");
        // And not swapped for another.
        let other = MOVERS.into_iter().find(|c| *c != class).unwrap();
        w.advance(ask(Travel::step_up(other)));
        assert_eq!(w.players[0].class, class);
    }
}

#[test]
fn walking_away_declines_and_the_cairn_asks_again() {
    let mut w = at_the_stop();
    let kit = w.players[0].kit;
    stand(
        &mut w,
        V3::new(Fx::from_int(-24), Fx::from_int(191), Fx::from_int(574)),
    );
    assert!(!w.may_step_up(0));
    assert_eq!(w.players[0].kit, kit);
    stand(&mut w, on_the_ledge());
    assert!(w.may_step_up(0));
}

#[test]
fn a_forged_word_elsewhere_or_for_the_bulwark_does_nothing() {
    let elsewhere = [
        // The wake spot, the lid beside the ledge, the lip over the hole.
        V3::new(Fx::from_int(-21), Fx::from_int(46), Fx::from_int(24)),
        V3::new(Fx::from_int(-35), Fx::from_int(191), Fx::from_int(579)),
        V3::new(Fx::ZERO, Fx::from_int(192), Fx::from_int(576)),
    ];
    for at in elsewhere {
        let mut w = at_the_stop();
        stand(&mut w, at);
        let mut same = w.clone();
        w.advance(ask(Travel::step_up(Class::Elementalist)));
        same.advance(idle());
        assert_eq!(w.state_checksum(), same.state_checksum(), "{at:?}");
    }
    let mut w = at_the_stop();
    w.advance(ask(Travel::step_up(Class::Bulwark)));
    assert!(w.players[0].kit.is_novice());
    assert_eq!(w.players[0].class, Class::Champion);
    // A seat that is nobody's Novice, at the cairn.
    let mut w = start().world();
    stand(&mut w, on_the_ledge());
    w.advance(ask(Travel::step_up(Class::DualMage)));
    assert_eq!(w.players[0].class, Class::Champion);
    assert_eq!(w.players[0].kit, Carry::NONE);
}

#[test]
fn the_class_is_kept_through_death_restart_and_the_valley_word() {
    let mut w = at_the_stop();
    w.advance(ask(Travel::step_up(Class::ShadowReaver)));
    let held = |w: &World, when: &str| {
        assert_eq!(w.players[0].class, Class::ShadowReaver, "{when}");
        assert_eq!(w.players[0].kit, Carry::GRADUATED, "{when}");
    };
    w.players[0].health = 0;
    for _ in 0..180 {
        w.advance(idle());
    }
    assert!(w.players[0].health > 0, "woke again");
    held(&w, "death");
    for (travel, when) in [(Travel::RESTART, "restart"), (Travel::VALLEY, "valley")] {
        w.advance(ask(travel));
        w.advance(idle());
        held(&w, when);
        // The waking word the game sends after a restart makes no Novice of it.
        w.advance(ask(Travel::NOVICE));
        held(&w, when);
    }
}

#[test]
fn a_tape_that_starts_at_the_stop_replays_to_the_same_world() {
    let mut w = start().world();
    let mut tape = Tape::begin(&w, "test");
    let at = on_the_ledge().sub(w.map_origin());
    let stood = Event::Stand {
        seat: 0,
        at: [at.x.raw(), at.y.raw(), at.z.raw()],
        facing: [-Fx::ONE.raw(), 0],
    };
    tape.note(w.frame, stood);
    stood.apply(&mut w);
    let mut play = |w: &mut World, inputs: [Input; 2]| {
        tape.record(w.frame, inputs);
        w.advance(inputs);
    };
    play(&mut w, ask(Travel::NOVICE));
    for _ in 0..30 {
        play(&mut w, idle());
    }
    play(&mut w, ask(Travel::step_up(Class::BloodMage)));
    for _ in 0..30 {
        play(&mut w, idle());
    }
    assert_eq!(w.players[0].class, Class::BloodMage);
    tape.finish(&w);
    let back = Tape::from_text(&tape.to_text()).expect("reads back");
    assert_eq!(back.events, tape.events);
    let end = back
        .play(&mut sim::replay::Unfed, |_, _, _| {})
        .expect("plays");
    assert_eq!(back.matched(&end), Some(true));
}
