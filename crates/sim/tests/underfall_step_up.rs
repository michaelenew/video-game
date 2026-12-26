//! **The first class, at the top of the climb** (`World::may_step_up`,
//! `Destination::Become`, `docs/world/systems/top-reward.md`): a Novice at the
//! broken rock by the climb's way out takes a mover's class; nobody else, nowhere
//! else; and it is kept.

use sim::arena::ArenaId;
use sim::class::{ALL_CLASSES, MOVERS};
use sim::input::{Destination, Travel};
use sim::replay::{Event, Start, Tape};
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::{course, step_up, summit};
use sim::{Class, Fx, Input, V3};

mod pilot;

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
        dev: false,
        scene: None,
    }
    .tidied()
}

/// A place on the lid three metres west of the rock (the hole is east), map
/// metres.
fn by_the_rock() -> V3 {
    step_up::rock().add(V3::new(Fx::from_int(-3), Fx::ZERO, Fx::ZERO))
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

/// A Novice with a spear and a salve, stood by the rock.
fn at_the_stop() -> World {
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    let kit = &mut w.players[0].kit;
    kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    kit.take(Piece::Salve).unwrap();
    stand(&mut w, by_the_rock());
    assert!(w.may_step_up(0), "stood at the rock");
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
fn a_novice_at_the_rock_becomes_each_mover() {
    for class in MOVERS {
        let mut w = at_the_stop();
        w.advance(ask(Travel::step_up(class)));
        let p = w.players[0];
        assert_eq!(p.class, class);
        let first = sim::moves::first_clicks(class, 1);
        assert_eq!(p.kit, Carry::graduate(first), "{}", class.name());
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
fn walking_away_declines_and_the_rock_asks_again() {
    let mut w = at_the_stop();
    let kit = w.players[0].kit;
    stand(
        &mut w,
        V3::new(Fx::from_int(-24), Fx::from_int(191), Fx::from_int(574)),
    );
    assert!(!w.may_step_up(0));
    assert_eq!(w.players[0].kit, kit);
    stand(&mut w, by_the_rock());
    assert!(w.may_step_up(0));
}

#[test]
fn a_forged_word_elsewhere_or_for_the_bulwark_does_nothing() {
    let elsewhere = [
        // The wake spot, the lid well past the rock, the spur's tip.
        V3::new(Fx::from_int(-21), Fx::from_int(46), Fx::from_int(24)),
        V3::new(Fx::from_int(-38), Fx::from_int(191), Fx::from_int(565)),
        V3::new(
            Fx::ratio(summit::VIEW_EYE.0, 100),
            Fx::from_int(192),
            Fx::ratio(summit::VIEW_EYE.2, 100),
        ),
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
    // A seat that is nobody's Novice, at the rock.
    let mut w = start().world();
    stand(&mut w, by_the_rock());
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
        let first = sim::moves::first_clicks(Class::ShadowReaver, 1);
        assert_eq!(w.players[0].kit, Carry::graduate(first), "{when}");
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
    let at = by_the_rock().sub(w.map_origin());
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

/// The one-minute climb's last leg: from its last rest on to the slab,
/// up, and off it on to the lid.
fn ride_out(w: &mut World) {
    use sim::underfall::seam;
    let m = |v: i32| Fx::ratio(v, 100);
    let rest = seam::RESTS[seam::RESTS.len() - 1]
        .middle()
        .sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = rest;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(rest.y);
    let k = seam::SLABS.len() - 1;
    let slab = seam::slabs()[k];
    let whole = slab.ride_frames();
    let walk = |w: &mut World, to: (i32, i32)| {
        let at = V3::new(m(to.0), Fx::ZERO, m(to.1)).sub(w.map_origin());
        let d = at.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let near = V3::new(d.x, Fx::ZERO, d.z).len().raw() < Fx::ONE.raw() / 2;
        let bits = if near { 0 } else { Input::W };
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
    };
    for _ in 0..1500 {
        if w.lifts[k] == whole {
            break;
        }
        walk(w, seam::SLABS[k].at);
    }
    assert_eq!(w.lifts[k], whole, "the last slab never got to the top");
    for _ in 0..180 {
        walk(w, seam::OUT.0);
    }
    let at = w.players[0].pos.add(w.map_origin());
    assert!(
        w.players[0].grounded && at.y == m(19000),
        "not out on the lid: {at:?}"
    );
}

/// **The Novice coming off the climb walks to the rock**: the last hop on to
/// the exit, then forward on the lid until the rock offers. On the way, and on
/// the exit itself, it does not.
#[test]
fn a_novice_walks_from_the_climbs_last_stone_to_the_offer() {
    let c = course::course();
    let last = c.stands[*c.line.last().expect("a line")].solid();
    let mut w = start().world();
    w.advance(ask(Travel::NOVICE));
    if sim::underfall::seam::LAID {
        ride_out(&mut w);
    } else {
        let (from, to) = (pilot::local(&w, last), pilot::local(&w, c.exit.solid()));
        pilot::jump(&mut w, from, to).expect("the last hop");
    }
    for _ in 0..30 {
        w.advance(idle());
    }
    assert!(!w.may_step_up(0), "offered on the exit");
    let rock = step_up::rock().sub(w.map_origin());
    for _ in 0..600 {
        if w.may_step_up(0) {
            break;
        }
        let d = rock.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
    }
    let at = w.players[0].pos.add(w.map_origin());
    assert!(w.may_step_up(0), "no offer, stopped at {at:?}");
}

/// **No stone of the climb is at the stop**, and the rock's own top is.
#[test]
fn the_offer_does_not_show_on_the_climb() {
    let reach = sim::tuning::salvage_top_reach();
    let c = course::course();
    for stand in c.stands.iter().chain([&c.exit]) {
        let s = stand.solid();
        let mid = |a: Fx, b: Fx| Fx::from_raw((a.raw() + b.raw()) / 2);
        let top = V3::new(mid(s.min.x, s.max.x), s.max.y, mid(s.min.z, s.max.z));
        assert!(!step_up::at_the_stop(top, reach), "offered at {top:?}");
    }
    let on_it = step_up::rock().add(V3::new(Fx::ZERO, Fx::ratio(120, 100), Fx::ZERO));
    assert!(step_up::at_the_stop(on_it, reach));
}
