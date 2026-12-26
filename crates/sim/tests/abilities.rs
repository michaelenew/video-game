//! **The abilities** (`Travel::ABILITY`, `moves::ability`): the word that
//! presses one, and the Champion's Bear.

use sim::class::Class;
use sim::effects::EffectKind;
use sim::fixed::Fx;
use sim::input::Travel;
use sim::math::{V3, atan2_turns};
use sim::moves::{self, champion};
use sim::replay::Tape;
use sim::state::Action;
use sim::{Input, World};

/// Seat 0 asks for its ability, looking along `aim`; seat 1 does nothing.
fn ask(aim: u16, pitch: i16) -> [Input; 2] {
    [
        Input::looking_at(0, aim, pitch).travelling(Travel::ABILITY),
        Input::default(),
    ]
}

fn still(aim: u16, pitch: i16) -> [Input; 2] {
    [Input::looking_at(0, aim, pitch), Input::default()]
}

fn settled(mut w: World) -> World {
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    w
}

fn bears(w: &World) -> usize {
    w.effects
        .iter()
        .flatten()
        .filter(|e| e.kind == EffectKind::Bear)
        .count()
}

#[test]
fn the_word_begins_the_champions_ability_and_nothing_for_the_bulwark() {
    let mut w = settled(World::with_classes([Class::Champion, Class::Bulwark]));
    w.advance([
        Input::default().travelling(Travel::ABILITY),
        Input::default().travelling(Travel::ABILITY),
    ]);
    assert_eq!(w.players[0].action.attack_kind(), Some(champion::BEAR));
    assert_eq!(w.players[1].action, Action::Free);
    assert_eq!(moves::ability(Class::Bulwark), None);
}

#[test]
fn it_is_not_kept_for_a_fighter_who_is_busy() {
    let mut w = settled(World::with_classes([Class::Champion, Class::Bulwark]));
    w.advance([Input::new(Input::LEFT), Input::default()]);
    let swinging = w.players[0].action.attack_kind();
    w.advance(ask(0, 0));
    assert_eq!(w.players[0].action.attack_kind(), swinging);
    for _ in 0..90 {
        w.advance(still(0, 0));
    }
    assert_eq!(w.players[0].action, Action::Free);
    assert_eq!(bears(&w), 0);
}

#[test]
fn it_begins_in_the_air_and_hangs_him_there() {
    let mut w = settled(World::with_classes([Class::Champion, Class::Bulwark]));
    w.advance([Input::new(Input::SPACE), Input::default()]);
    for _ in 0..18 {
        w.advance([Input::new(Input::SPACE), Input::default()]);
    }
    let height = w.players[0].pos.y;
    assert!(!w.players[0].grounded);
    w.advance(ask(0, -4000));
    assert_eq!(w.players[0].action.attack_kind(), Some(champion::BEAR));
    let m = moves::get(Class::Champion, champion::BEAR);
    for _ in 0..m.startup {
        w.advance(still(0, -4000));
    }
    assert!(!w.players[0].grounded, "he fell out of his own wind-up");
    assert!(w.players[0].pos.y >= height.sub(Fx::ONE));
}

/// How far along `dir` from `from` the creature's body starts, anywhere a
/// standing swing covers (floor to three and a half metres).
fn to_the_body(w: &World, from: V3, dir: V3) -> Option<Fx> {
    let beast = w.monsters[0]?;
    (0..400).map(|k| Fx::ratio(k, 10)).find(|d| {
        let at = from.add(dir.scale(*d));
        beast
            .part_struck(at, Fx::ratio(1, 4), Fx::ratio(7, 2))
            .is_some()
    })
}

#[test]
fn the_paw_strikes_a_creature_past_his_own_reach_and_strikes_it_once() {
    let mut w = settled(World::hunt([Class::Champion, Class::Champion]));
    // Stand him five metres short of the first of it he would meet -- a leg,
    // for something this tall -- facing it, on the floor.
    let beast = w.monsters[0].expect("a hunt has a creature");
    let dir = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    let far = beast.pos.sub(dir.scale(Fx::from_int(20)));
    let floor = w.players[0].pos.y;
    let (d, z) = (-16..=16)
        .filter_map(|k| {
            let z = beast.pos.z.add(Fx::ratio(k, 4));
            to_the_body(&w, V3::new(far.x, floor, z), dir).map(|d| (d, z))
        })
        .min()
        .expect("aimed at it");
    w.players[0].pos = V3::new(far.x.add(d).sub(Fx::from_int(5)), floor, z);
    // Its own teeth out of the way.
    w.players[1].pos = w.players[0].pos.sub(dir.scale(Fx::from_int(30)));
    let aim = (atan2_turns(dir.z, dir.x).raw() & 0xFFFF) as u16;
    let m = moves::get(Class::Champion, champion::BEAR);
    let mut blows = Vec::new();
    for f in 0..(m.startup + m.active + m.recovery) {
        // Held still: the test is the paw's reach, not the creature's.
        if let Some(b) = w.monsters[0].as_mut() {
            b.frozen = 2;
        }
        let was = w.monsters[0].map_or(0, |b| b.health);
        w.advance(if f == 0 { ask(aim, 0) } else { still(aim, 0) });
        let now = w.monsters[0].map_or(0, |b| b.health);
        if now < was {
            blows.push((f, was - now));
        }
    }
    assert_eq!(blows.len(), 1, "one blow, and the paw's: {blows:?}");
    assert!(
        blows[0].0 > m.startup,
        "his own swing reached it: {blows:?}"
    );
}

#[test]
fn the_paw_strikes_a_fighter_once() {
    let mut w = settled(World::with_classes([Class::Champion, Class::Bulwark]));
    let facing = w.players[0].facing;
    w.players[1].pos = w.players[0].pos.add(facing.scale(Fx::from_int(5)));
    let aim = (atan2_turns(facing.z, facing.x).raw() & 0xFFFF) as u16;
    let start = w.players[1].health;
    let mut drops = 0;
    for f in 0..140 {
        let was = w.players[1].health;
        w.advance(if f == 0 { ask(aim, 0) } else { still(aim, 0) });
        drops += u32::from(w.players[1].health < was);
    }
    assert_eq!(drops, 1);
    assert_eq!(start - w.players[1].health, sim::tuning::bear_damage());
}

#[test]
fn a_recorded_run_is_reproduced_bit_for_bit() {
    let mut w = World::hunt([Class::Champion, Class::Champion]);
    let mut tape = Tape::begin(&w, "test");
    let mut mid = None;
    for f in 0..400u32 {
        let wire = if f == 40 || f == 220 {
            ask(0, 0)
        } else if f < 40 {
            [Input::new(Input::W), Input::default()]
        } else {
            still(0, 0)
        };
        if f == 95 {
            mid = Some((w.clone(), tape.len()));
        }
        tape.record(w.frame, wire);
        w.advance(wire);
    }
    tape.finish(&w);
    let back = Tape::from_text(&tape.to_text()).expect("the tape reads back");
    let again = back
        .play(&mut sim::replay::Unfed, |_, _, _| {})
        .expect("the tape plays");
    assert_eq!(again.state_checksum(), w.state_checksum());
    // And resimulated from the middle of the swing, as a rollback would.
    let (mut again, from) = mid.expect("a frame was kept");
    for wire in &tape.frames[from..] {
        again.advance(*wire);
    }
    assert_eq!(again.state_checksum(), w.state_checksum());
}

#[test]
fn the_paw_strikes_a_small_animal_once() {
    let mut w = settled(World::hunt_of(
        [Class::Champion, Class::Champion],
        sim::species::SpeciesId::GNAWERS,
    ));
    let k = (0..w.critters.len())
        .find(|k| w.critters[*k].alive())
        .expect("a pack has bodies");
    let facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    let at = w.critters[k].pos;
    w.players[0].pos = at.sub(facing.scale(Fx::from_int(6)));
    w.players[1].pos = at.sub(facing.scale(Fx::from_int(40)));
    let m = moves::get(Class::Champion, champion::BEAR);
    let mut blows = 0;
    for f in 0..(m.startup + m.active + m.recovery) {
        // Held where it is: the test is the paw's reach.
        w.critters[k].pos = at;
        let was = w.critters[k].health;
        w.advance(if f == 0 { ask(0, 0) } else { still(0, 0) });
        if w.critters[k].health < was {
            blows += 1;
        }
    }
    assert_eq!(blows, 1, "the paw, once");
}
