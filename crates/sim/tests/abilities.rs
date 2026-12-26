//! **The abilities** (`Travel::ABILITY`, `moves::ability`): the word that
//! presses one, the Champion's Bear and the Dual mage's Twin lance.

use sim::class::Class;
use sim::class::{Mechanic, Shield};
use sim::effects::EffectKind;
use sim::fixed::Fx;
use sim::input::Travel;
use sim::math::{V3, atan2_turns};
use sim::moves::{self, champion, dual};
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

// -- The Dual mage's Twin lance ----------------------------------------------

/// The Dual mage in seat 0 and three bodies, settled.
fn four() -> World {
    settled(World::with_classes([
        Class::DualMage,
        Class::Champion,
        Class::Champion,
        Class::Champion,
    ]))
}

/// The yaw of seat 0's facing, and the unit vectors along it and to its side.
fn ahead(w: &World) -> (u16, V3, V3) {
    let f = w.players[0].facing;
    let f = V3::new(f.x, Fx::ZERO, f.z).normalized();
    let aim = (atan2_turns(f.z, f.x).raw() & 0xFFFF) as u16;
    (aim, f, V3::new(f.z, Fx::ZERO, f.x.neg()))
}

fn stood(w: &World, along: i32, aside: i32) -> V3 {
    let (_, f, side) = ahead(w);
    w.players[0]
        .pos
        .add(f.scale(Fx::from_int(along)))
        .add(side.scale(Fx::from_int(aside)))
}

/// The pitch that puts seat 0's crosshair on `at`.
fn onto(w: &World, aim: u16, at: V3) -> i16 {
    let me = w.players[0];
    sim::aim::look_onto_closely(me.pos, aim, me.aloft, me.clear, at)
}

/// Throw it and run it out: how many times each seat lost health, and what.
fn thrown(w: &mut World, aim: u16, pitch: i16) -> ([u32; 4], [i32; 4]) {
    let mut drops = [0; 4];
    let start: [i32; 4] = std::array::from_fn(|i| w.players[i].health);
    let zero = Input::looking_at(0, aim, pitch);
    for f in 0..120 {
        let was: [i32; 4] = std::array::from_fn(|i| w.players[i].health);
        let mine = if f == 0 {
            zero.travelling(Travel::ABILITY)
        } else {
            zero
        };
        w.advance([mine, Input::default(), Input::default(), Input::default()]);
        for i in 0..4 {
            drops[i] += u32::from(w.players[i].health < was[i]);
        }
    }
    (
        drops,
        std::array::from_fn(|i| start[i] - w.players[i].health),
    )
}

fn lances(w: &World) -> impl Iterator<Item = &sim::effects::Effect> {
    w.effects
        .iter()
        .flatten()
        .filter(|e| e.kind == EffectKind::TwinLance)
}

#[test]
fn the_word_begins_the_dual_mages_ability_and_leaves_her_bars_alone() {
    let mut w = four();
    let bars = sim::dual::bars(&w.players[0]).expect("she has bars");
    w.players[1].pos = stood(&w, 8, 0);
    let (aim, _, _) = ahead(&w);
    let (drops, _) = thrown(&mut w, aim, 0);
    assert_eq!(drops[1], 1);
    assert_eq!(sim::dual::bars(&w.players[0]), Some(bars));
    let m = moves::get(Class::DualMage, dual::TWIN_LANCE);
    assert!(m.startup < 34);
    // The blow lands on the frame the tip is out; what is left of the move
    // after that is shorter than the stun it gives.
    let landed = i32::from(sim::tuning::twin_out()) - 1;
    let left = i32::from(m.active) - landed + i32::from(m.recovery);
    assert!(i32::from(m.hitstun) > left, "a hit leaves her ahead");
}

#[test]
fn the_lance_strikes_every_body_on_its_line_once() {
    let mut w = four();
    w.players[1].pos = stood(&w, 5, 0);
    w.players[2].pos = stood(&w, 11, 0);
    w.players[3].pos = stood(&w, 17, 0);
    let (aim, _, _) = ahead(&w);
    let (drops, lost) = thrown(&mut w, aim, 0);
    assert_eq!(drops, [0, 1, 1, 1], "{lost:?}");
    let damage = moves::get(Class::DualMage, dual::TWIN_LANCE).damage;
    assert_eq!(lost, [0, damage, damage, damage]);
}

#[test]
fn it_does_nothing_to_a_body_beside_the_line() {
    let mut w = four();
    w.players[1].pos = stood(&w, 8, 3);
    w.players[2].pos = stood(&w, 8, -3);
    w.players[3].pos = stood(&w, -8, 0);
    let (aim, _, _) = ahead(&w);
    let (drops, _) = thrown(&mut w, aim, 0);
    assert_eq!(drops, [0; 4]);
}

#[test]
fn it_stops_at_the_first_wall() {
    // A Bulwark's planted shield is a wall to her line.
    let mut w = settled(World::with_classes([
        Class::DualMage,
        Class::Bulwark,
        Class::Champion,
        Class::Champion,
    ]));
    w.players[1].pos = stood(&w, 6, 8);
    let at = stood(&w, 8, 0);
    w.players[1].mechanic = Mechanic::Shield(Shield::Planted {
        pos: at,
        weight: Fx::from_int(400),
    });
    w.players[2].pos = stood(&w, 14, 0);
    let (aim, _, _) = ahead(&w);
    let far = stood(&w, 8, 0);
    let from = w.players[0].pos;
    let mut reached = Fx::ZERO;
    for f in 0..60 {
        let mine = Input::looking_at(0, aim, 0);
        let mine = if f == 0 {
            mine.travelling(Travel::ABILITY)
        } else {
            mine
        };
        let was = w.players[2].health;
        w.advance([mine, Input::default(), Input::default(), Input::default()]);
        assert_eq!(w.players[2].health, was, "through the shield");
        for e in lances(&w) {
            reached = e.home.sub(from).flat_len();
        }
    }
    assert!(reached.raw() > 0);
    assert!(reached.raw() < far.sub(from).flat_len().raw() + Fx::ONE.raw());
}

#[test]
fn it_stops_at_the_floor() {
    let mut w = four();
    let (aim, _, _) = ahead(&w);
    let zero = Input::looking_at(0, aim, -6000);
    let mut home = None;
    for f in 0..60 {
        let mine = if f == 0 {
            zero.travelling(Travel::ABILITY)
        } else {
            zero
        };
        w.advance([mine, Input::default(), Input::default(), Input::default()]);
        home = home.or(lances(&w).next().map(|e| (e.pos, e.home)));
    }
    let (from, to) = home.expect("it came out");
    assert!(to.sub(from).len().raw() < Fx::from_int(20).raw());
    assert!(to.y.raw() >= w.players[0].pos.y.raw() - Fx::ONE.raw());
}

#[test]
fn it_reaches_about_thirty_metres() {
    let mut w = four();
    w.players[1].pos = stood(&w, 26, 0);
    let (aim, _, _) = ahead(&w);
    let (drops, _) = thrown(&mut w, aim, 0);
    assert_eq!(drops[1], 1);
}

#[test]
fn it_works_in_the_air() {
    let mut w = four();
    for _ in 0..19 {
        w.advance([
            Input::new(Input::SPACE),
            Input::default(),
            Input::default(),
            Input::default(),
        ]);
    }
    assert!(!w.players[0].grounded);
    let height = w.players[0].pos.y;
    let (aim, _, _) = ahead(&w);
    // At the floor ten metres out, and somebody standing on the line.
    w.players[1].pos = stood(&w, 8, 0);
    w.players[1].pos.y = w.players[2].pos.y;
    let middle = w.players[1].pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
    let pitch = onto(&w, aim, middle);
    assert!(pitch < 0, "she is looking down at them");
    let (drops, _) = thrown(&mut w, aim, pitch);
    assert_eq!(drops[1], 1, "from {height:?}");
}

#[test]
fn it_strikes_a_creature_once() {
    let mut w = settled(World::hunt([Class::DualMage, Class::Champion]));
    let beast = w.monsters[0].expect("a hunt has a creature");
    let health = beast.health;
    let at = V3::new(
        beast.pos.x.sub(Fx::from_int(14)),
        w.players[0].pos.y,
        beast.pos.z,
    );
    w.players[0].pos = at;
    w.players[1].pos = at.sub(V3::new(Fx::from_int(30), Fx::ZERO, Fx::ZERO));
    let m = moves::get(Class::DualMage, dual::TWIN_LANCE);
    let mut blows = 0;
    for f in 0..(m.startup + m.active + m.recovery + 30) {
        if let Some(b) = w.monsters[0].as_mut() {
            b.frozen = 2;
        }
        let was = w.monsters[0].map_or(0, |b| b.health);
        w.advance(if f == 0 { ask(0, 0) } else { still(0, 0) });
        blows += u32::from(w.monsters[0].map_or(0, |b| b.health) < was);
    }
    assert_eq!(blows, 1, "of {health}");
}

#[test]
fn it_reaches_every_small_animal_on_its_line_once() {
    let mut w = settled(World::hunt_of(
        [Class::DualMage, Class::Champion],
        sim::species::SpeciesId::GNAWERS,
    ));
    let alive: Vec<usize> = (0..w.critters.len())
        .filter(|k| w.critters[*k].alive())
        .take(2)
        .collect();
    let facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    let base = w.critters[alive[0]].pos;
    let here: Vec<V3> = vec![base, base.add(facing.scale(Fx::from_int(4)))];
    w.players[0].pos = base.sub(facing.scale(Fx::from_int(6)));
    w.players[1].pos = base.sub(facing.scale(Fx::from_int(40)));
    let mut blows = [0u32; 2];
    // Knee high, so the line is laid on the further one and passes through
    // the nearer on its way down to it.
    w.players[0].facing = facing;
    let pitch = onto(
        &w,
        0,
        here[1].add(V3::new(Fx::ZERO, Fx::ratio(1, 4), Fx::ZERO)),
    );
    for f in 0..90 {
        for (n, k) in alive.iter().enumerate() {
            w.critters[*k].pos = here[n];
        }
        let was: Vec<_> = alive.iter().map(|k| w.critters[*k].health).collect();
        w.advance(if f == 0 {
            ask(0, pitch)
        } else {
            still(0, pitch)
        });
        for (n, k) in alive.iter().enumerate() {
            blows[n] += u32::from(w.critters[*k].health < was[n]);
        }
    }
    assert_eq!(blows, [1, 1]);
}

#[test]
fn a_lance_is_reproduced_bit_for_bit() {
    let mut w = World::hunt([Class::DualMage, Class::Champion]);
    let mut tape = Tape::begin(&w, "test");
    let mut mid = None;
    for f in 0..300u32 {
        let wire = if f == 40 { ask(0, 0) } else { still(0, 0) };
        // Inside the thrust, as a rollback would.
        if f == 72 {
            mid = Some((w.clone(), tape.len()));
        }
        tape.record(w.frame, wire);
        w.advance(wire);
    }
    tape.finish(&w);
    let (mut again, from) = mid.expect("a frame was kept");
    for wire in &tape.frames[from..] {
        again.advance(*wire);
    }
    assert_eq!(again.state_checksum(), w.state_checksum());
}

#[test]
fn it_hurts_a_bred_creature_once() {
    use sim::breed::world::{self, Live};
    const KIND: usize = 3;
    let mut w = World::bred_hunt([Class::DualMage; 2], KIND, 12);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    assert!(w.bred.live.iter().any(Live::alive), "it did not wake");
    let slot = w.bred.slot_of(KIND).expect("live");
    let held = w.bred.live[slot];
    let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
    world::balls(&held, w.frame as i32, w.map_origin(), &mut balls);
    let mid = balls[0].0;
    // From where the hunt stood her, a dozen metres off, turned to face it.
    let to = mid.sub(w.players[0].pos);
    let aim = (atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    w.players[0].facing = V3::new(to.x, Fx::ZERO, to.z).normalized();
    w.players[1].pos = w.players[0]
        .pos
        .sub(w.players[0].facing.scale(Fx::from_int(3)));
    let me = w.players[0];
    let pitch = sim::aim::look_onto_closely(me.pos, aim, me.aloft, me.clear, mid);
    let mut blows = 0;
    for f in 0..90 {
        // Held where it stood: the test is the lance, not the creature.
        let health = w.bred.live[slot].health;
        w.bred.live[slot] = Live {
            health,
            seared: w.bred.live[slot].seared,
            ..held
        };
        w.advance(if f == 0 {
            ask(aim, pitch)
        } else {
            still(aim, pitch)
        });
        blows += u32::from(w.bred.live[slot].health < health);
    }
    assert_eq!(blows, 1);
}

// -- The Elementalist's Vise --------------------------------------------------

/// The Elementalist in seat 0 and three bodies, against each other on the
/// High Plane, where the floor is flat for further than she reaches.
fn mason() -> World {
    let mut w = World::with_classes([
        Class::Elementalist,
        Class::Champion,
        Class::Champion,
        Class::Champion,
    ]);
    w.arena = sim::arena::ArenaId::HIGH_PLANE;
    for (i, p) in w.players.iter_mut().take(4).enumerate() {
        p.pos = V3::new(
            Fx::from_int(-23),
            Fx::ZERO,
            Fx::from_int(-104 + 30 * i as i32),
        );
    }
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    settled(w)
}

fn vises(w: &World) -> impl Iterator<Item = &sim::effects::Effect> {
    w.effects
        .iter()
        .flatten()
        .filter(|e| e.kind == EffectKind::Vise)
}

/// Seat 0 throws it at the floor at `at` and the fight runs `frames`, the
/// others doing what `them` says: how often each seat lost health, how much,
/// and the last of the effect seen.
fn closed(
    w: &mut World,
    at: V3,
    frames: u32,
    them: impl Fn(u32) -> Input,
) -> ([u32; 4], [i32; 4], Option<sim::effects::Effect>) {
    let to = at.sub(w.players[0].pos);
    let aim = (atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    let pitch = onto(w, aim, at);
    let mut drops = [0; 4];
    let start: [i32; 4] = std::array::from_fn(|i| w.players[i].health);
    let mut seen = None;
    for f in 0..frames {
        let was: [i32; 4] = std::array::from_fn(|i| w.players[i].health);
        let mine = Input::looking_at(0, aim, pitch);
        let mine = if f == 0 {
            mine.travelling(Travel::ABILITY)
        } else {
            mine
        };
        w.advance([mine, them(f), them(f), them(f)]);
        for i in 0..4 {
            drops[i] += u32::from(w.players[i].health < was[i]);
        }
        seen = vises(w).next().copied().or(seen);
    }
    (
        drops,
        std::array::from_fn(|i| start[i] - w.players[i].health),
        seen,
    )
}

fn apart(a: V3, b: V3) -> f32 {
    V3::new(a.x.sub(b.x), Fx::ZERO, a.z.sub(b.z))
        .flat_len()
        .to_f32_for_render()
}

#[test]
fn the_vise_closes_on_what_is_there_holds_it_and_lets_go() {
    let mut w = mason();
    let at = stood(&w, 14, 0);
    w.players[1].pos = at;
    let m = moves::get(Class::Elementalist, moves::elementalist::VISE);
    assert!(m.startup < 34);
    // The fingers close on the last active frame, her hands with them; what
    // is left of the move after that is shorter than the stun it gives.
    assert_eq!(
        m.active,
        sim::tuning::vise_run() + sim::tuning::vise_close(),
        "her wrench and the closing are one frame"
    );
    assert!(
        i32::from(m.hitstun) > i32::from(m.recovery) + 1,
        "a hit leaves her ahead"
    );
    let stones = w.players[0].mechanic;

    // It is walking, jumping and dodging the whole time, and goes nowhere
    // once the fingers have it.
    let struggle = |f: u32| {
        if f < 60 {
            return Input::default();
        }
        let mut bits = Input::W;
        if f % 20 < 2 {
            bits |= Input::SHIFT;
        }
        if f % 14 < 2 {
            bits |= Input::SPACE;
        }
        Input::new(bits)
    };
    let mut w = mason();
    w.players[1].pos = at;
    let mut caught = None;
    let mut freed = None;
    let to = at.sub(w.players[0].pos);
    let aim = (atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    let pitch = onto(&w, aim, at);
    let mut blows = 0;
    for f in 0..260 {
        let mine = Input::looking_at(0, aim, pitch);
        let mine = if f == 0 {
            mine.travelling(Travel::ABILITY)
        } else {
            mine
        };
        let was = w.players[1].health;
        let fight = match caught {
            Some(c) if f > c => struggle(100 + f - c),
            _ => Input::default(),
        };
        w.advance([mine, fight, Input::default(), Input::default()]);
        if w.players[1].health < was {
            blows += 1;
            caught.get_or_insert(f);
        }
        if let Some(c) = caught {
            if sim::vise::pins(&w.effects, 1, w.players[1].pos) {
                assert!(apart(w.players[1].pos, at) < 0.6, "it got out at {f}");
                assert!(w.players[1].pos.y.raw() <= at.y.raw() + Fx::ONE.raw() / 4);
            } else {
                freed.get_or_insert(f - c);
            }
        }
    }
    assert_eq!(blows, 1, "struck once, by the closing");
    let held = freed.expect("it lets go");
    let pin = u32::from(sim::tuning::vise_pin());
    assert!((pin - 2..=pin + 20).contains(&held), "held {held}");
    assert!(vises(&w).next().is_none(), "the columns crumbled");
    assert!(apart(w.players[1].pos, at) > 0.6, "and it walks off");
    assert_eq!(w.players[0].mechanic, stones, "none of her stones");
}

#[test]
fn the_vise_misses_what_is_beside_it_and_brushes_what_it_passes_under() {
    let mut w = mason();
    let at = stood(&w, 18, 0);
    // On the way, beside the closing, and well off the line.
    w.players[1].pos = stood(&w, 8, 0);
    w.players[2].pos = stood(&w, 18, 5);
    w.players[3].pos = stood(&w, 8, 4);
    let (drops, lost, _) = closed(&mut w, at, 200, |_| Input::default());
    assert_eq!(drops, [0, 1, 0, 0]);
    assert_eq!(lost[1], sim::tuning::vise_ridge_damage());
    assert!(
        apart(w.players[1].pos, stood(&w, 8, 0)) > 0.5,
        "lifted aside"
    );
}

#[test]
fn the_vise_works_from_the_air() {
    let mut w = mason();
    let at = stood(&w, 12, 0);
    w.players[1].pos = at;
    let floor = w.players[0].pos.y;
    for _ in 0..20 {
        w.advance([
            Input::new(Input::SPACE),
            Input::default(),
            Input::default(),
            Input::default(),
        ]);
    }
    assert!(!w.players[0].grounded);
    let (drops, _, seen) = closed(&mut w, at, 200, |_| Input::default());
    assert_eq!(drops[1], 1);
    let e = seen.expect("it came out");
    assert!(
        e.pos.y.raw() <= floor.raw() + Fx::ONE.raw() / 8,
        "from the floor"
    );
}

#[test]
fn the_vise_follows_a_slope_and_stops_at_a_wall() {
    use sim::arena::ArenaId;
    let w = World::hunt_in(
        [Class::Elementalist; 2],
        [None; sim::monster::MAX_MONSTERS],
        ArenaId::HIGH_PLANE,
    );
    let ground = w.terrain();
    let under = |x: i32, z: i32| {
        ground.floor_below(V3::new(Fx::from_int(x), Fx::from_int(200), Fx::from_int(z)))
    };
    // A wall: something solid and tall standing on level ground.
    let mut walls = 0;
    for s in ground.solids() {
        let tall = s.max.y.sub(s.min.y);
        if tall.raw() < Fx::from_int(3).raw() || s.shape != sim::arena::Shape::Box {
            continue;
        }
        let z = Fx::from_raw((s.min.z.raw() + s.max.z.raw()) / 2);
        let x = s.min.x.sub(Fx::from_int(8));
        let y = ground.floor_below(V3::new(x, s.min.y.add(Fx::ONE), z));
        if y.sub(s.min.y).abs().raw() > Fx::ONE.raw() / 2 {
            continue;
        }
        let path = sim::aim::vise_path(
            sim::aim::Path {
                from: V3::new(x, y, z),
                to: V3::new(s.max.x.add(Fx::from_int(4)), y, z),
            },
            Fx::from_int(24),
            &ground,
        );
        assert!(path.to.x.raw() <= s.min.x.raw(), "through a wall: {s:?}");
        walls += 1;
    }
    assert!(walls > 0, "no wall to run at");
    // A slope: fifteen metres of ground that climbs two without a step.
    let slopes = (-20..20)
        .flat_map(|x| (-20..20).map(move |z| (x * 8, z * 8)))
        .filter(|&(x, z)| {
            let rise = under(x + 15, z).sub(under(x, z));
            rise.raw() > Fx::from_int(2).raw()
                && (0..15).all(|k| {
                    under(x + k + 1, z).sub(under(x + k, z)).abs().raw() < Fx::ratio(2, 5).raw()
                })
        })
        .take(1)
        .collect::<Vec<_>>();
    let &(x, z) = slopes.first().expect("a slope on the High Plane");
    let at = |x: i32| V3::new(Fx::from_int(x), under(x, z), Fx::from_int(z));
    let path = sim::aim::vise_path(
        sim::aim::Path {
            from: at(x),
            to: at(x + 15),
        },
        Fx::from_int(24),
        &ground,
    );
    assert!(
        apart(path.to, at(x + 15)) < 0.1,
        "stopped on a slope: {path:?}"
    );
    assert!((path.to.y.sub(at(x + 15).y)).abs().raw() < Fx::ONE.raw() / 4);
}

#[test]
fn the_vise_holds_the_quarry_only_when_it_may_be_held() {
    use sim::breed::quarry::{self, Doing, Tail};
    let mut w = World::quarry_hunt([Class::Elementalist, Class::Champion], 20, 3);
    w.players[1].health = 1_000_000;
    w.players[0].health = 1_000_000;
    let tail = |w: &World| Tail::of(&w.bred.live[0]);
    // Standing up over them, nothing takes hold of it.
    let throw_at_the_tail = |w: &mut World| -> (bool, i32) {
        let pieces = quarry::pieces(&w.bred.live[0]);
        let mid = pieces[quarry::PLATES * 2 / 3].at;
        let floor = w
            .terrain()
            .floor_below(V3::new(mid.x, mid.y.add(Fx::ONE), mid.z));
        let feet = V3::new(mid.x, floor, mid.z);
        let out = V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(10));
        let from = feet.sub(out);
        let from = V3::new(
            from.x,
            w.terrain()
                .floor_below(from.add(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO))),
            from.z,
        );
        w.players[0].pos = from;
        w.players[0].vel = V3::ZERO;
        w.players[0].action = Action::Free;
        w.players[0].repeat_lock = Default::default();
        let to = feet.sub(from);
        let aim = (atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
        let pitch = onto(w, aim, feet);
        let health = w.bred.live[0].health;
        let mut held = 0;
        let mut ever = false;
        for f in 0..900 {
            let mine = Input::looking_at(0, aim, pitch);
            let mine = if f == 0 {
                mine.travelling(Travel::ABILITY)
            } else {
                mine
            };
            w.advance([mine, Input::default()]);
            if tail(w).doing() == Doing::Held {
                ever = true;
                held += 1;
                assert!(vises(w).next().is_some(), "the columns stand with it");
            }
            if f > 120 && vises(w).next().is_none() {
                break;
            }
        }
        assert!(vises(w).next().is_none());
        (
            ever,
            if ever {
                held
            } else {
                (health - w.bred.live[0].health) as i32
            },
        )
    };
    let until = |w: &mut World, what: &dyn Fn(&Tail) -> bool| {
        for _ in 0..3000 {
            if what(&Tail::of(&w.bred.live[0])) {
                return;
            }
            w.advance([Input::default(); 2]);
        }
        panic!("it never did");
    };
    until(&mut w, &|t| t.doing() == Doing::Loom);
    let (held, _) = throw_at_the_tail(&mut w);
    assert!(!held, "held standing up");

    // Lying after a slam, with time for the fingers to get there.
    let early = sim::tuning::quarry_rear() + 20;
    until(&mut w, &|t| {
        t.doing() == Doing::Slam && t.frame() > early - 30 && t.frame() < early
    });
    assert!(tail(&w).frame() > 0);
    let (held, frames) = throw_at_the_tail(&mut w);
    assert!(held, "not held lying down");
    assert!(
        (200..=sim::tuning::quarry_hold()).contains(&frames),
        "{frames}"
    );
}

#[test]
fn a_vise_is_reproduced_bit_for_bit() {
    let mut w = mason();
    let at = stood(&w, 10, 0);
    w.players[1].pos = at;
    let aim = ahead(&w).0;
    let pitch = onto(&w, aim, at);
    let mine = Input::looking_at(0, aim, pitch);
    let start = w.clone();
    let run = |mut w: World| {
        for f in 0..200 {
            let first = if f == 0 {
                mine.travelling(Travel::ABILITY)
            } else {
                mine
            };
            w.advance([first, Input::default(), Input::default(), Input::default()]);
        }
        w.checksum()
    };
    assert_eq!(run(start.clone()), run(start));
}

// -- The Blood mage's Thorns --------------------------------------------------

use sim::moves::blood;

/// The Blood mage in seat 0 and a body eight metres ahead of her.
fn thorned() -> World {
    let mut w = settled(World::with_classes([Class::BloodMage, Class::Champion]));
    w.players[1].pos = stood(&w, 8, 0);
    w
}

fn thorns(w: &World) -> impl Iterator<Item = &sim::effects::Effect> {
    w.effects
        .iter()
        .flatten()
        .filter(|e| e.kind == EffectKind::Thorns)
}

/// Ask on frame nought, looking along `aim` and `pitch`, and go on.
fn pressing(f: u32, aim: u16, pitch: i16) -> [Input; 2] {
    if f == 0 {
        ask(aim, pitch)
    } else {
        still(aim, pitch)
    }
}

#[test]
fn the_thorns_stop_them_and_then_strike_once_as_she_sinks() {
    let mut w = thorned();
    let m = moves::get(Class::BloodMage, blood::OF_THORNS);
    assert_eq!(moves::ability(Class::BloodMage), Some(blood::OF_THORNS));
    assert_eq!(
        u32::from(m.active) + 1,
        u32::from(sim::tuning::thorns_draw())
            + u32::from(sim::tuning::thorns_beat())
            + u32::from(sim::tuning::thorns_back()),
        "her knee and the burst are one frame"
    );
    assert!(
        i32::from(m.hitstun) > i32::from(m.recovery) + 1,
        "a hit leaves her ahead"
    );
    let (aim, _, _) = ahead(&w);
    let start = w.players[1].health;
    let mine = w.players[0].health;
    let mut blows = Vec::new();
    let mut stopped = None;
    let mut knelt = None;
    for f in 0..220 {
        let was = w.players[1].health;
        w.advance(pressing(f, aim, 0));
        if w.players[1].health < was {
            blows.push(f);
        }
        if w.players[1].frozen > 0 {
            stopped.get_or_insert(f);
        }
        if matches!(w.players[0].action, Action::Recovery { .. }) {
            knelt.get_or_insert(f);
        }
    }
    assert_eq!(blows.len(), 1, "{blows:?}");
    assert_eq!(start - w.players[1].health, m.damage);
    assert_eq!(w.players[0].health, mine, "it costs her nothing yet");
    let held = blows[0] - stopped.expect("everything stops");
    assert_eq!(
        held,
        u32::from(sim::tuning::thorns_beat() + sim::tuning::thorns_back())
    );
    let knelt = knelt.expect("she recovers");
    assert!(knelt.abs_diff(blows[0]) <= 1, "{knelt} {blows:?}");
    assert!(thorns(&w).next().is_none(), "they crumbled");
}

#[test]
fn with_nobody_on_the_line_her_hand_closes_on_nothing() {
    let mut w = settled(World::with_classes([Class::BloodMage, Class::Champion]));
    let (aim, _, _) = ahead(&w);
    w.players[1].pos = stood(&w, 8, 5);
    let m = moves::get(Class::BloodMage, blood::OF_THORNS);
    let mut free = None;
    for f in 0..220 {
        w.advance(pressing(f, aim, 0));
        assert!(thorns(&w).next().is_none(), "nothing came of it");
        if f > 0 && w.players[0].action == Action::Free {
            free.get_or_insert(f);
        }
    }
    let free = free.expect("it lets her go");
    assert!(free <= u32::from(m.startup + sim::tuning::thorns_empty()) + 2);
}

#[test]
fn struck_before_her_fist_closes_she_loses_the_threads() {
    let mut w = thorned();
    let (aim, _, _) = ahead(&w);
    let start = w.players[1].health;
    let mut broken = false;
    for f in 0..220 {
        if f == 30 {
            // Knocked out of it.
            w.players[0].action = Action::Free;
        }
        w.advance(pressing(f, aim, 0));
        broken |= thorns(&w).any(|e| e.thorns_broken());
    }
    assert!(broken);
    assert_eq!(w.players[1].health, start);
}

#[test]
fn the_thorns_take_a_small_animal_and_leave_the_next() {
    let mut w = settled(World::hunt_of(
        [Class::BloodMage, Class::Champion],
        sim::species::SpeciesId::GNAWERS,
    ));
    let alive: Vec<usize> = (0..w.critters.len())
        .filter(|k| w.critters[*k].alive())
        .take(2)
        .collect();
    let facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    let base = w.critters[alive[0]].pos;
    let here = [base, base.add(facing.scale(Fx::from_int(4)))];
    w.players[0].pos = base.sub(facing.scale(Fx::from_int(6)));
    w.players[0].facing = facing;
    w.players[1].pos = base.sub(facing.scale(Fx::from_int(40)));
    let pitch = onto(
        &w,
        0,
        here[0].add(V3::new(Fx::ZERO, Fx::ratio(1, 4), Fx::ZERO)),
    );
    let mut hurt = [false; 2];
    for f in 0..100 {
        for (n, k) in alive.iter().enumerate() {
            if w.critters[*k].alive() {
                w.critters[*k].pos = here[n];
            }
        }
        let was: Vec<_> = alive.iter().map(|k| w.critters[*k].health).collect();
        w.advance(pressing(f, 0, pitch));
        for (n, k) in alive.iter().enumerate() {
            hurt[n] |= w.critters[*k].health < was[n];
        }
    }
    assert_eq!(hurt, [true, false]);
}

#[test]
fn the_thorns_take_a_creature_and_go_with_it() {
    let mut w = settled(World::hunt([Class::BloodMage, Class::Champion]));
    let beast = w.monsters[0].expect("a hunt has a creature");
    let x = beast.pos.x.sub(Fx::from_int(12));
    let floor = w
        .terrain()
        .floor_below(V3::new(x, Fx::from_int(100), beast.pos.z));
    let at = V3::new(x, floor, beast.pos.z);
    w.players[0].pos = at;
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    w.players[1].pos = at.sub(V3::new(Fx::from_int(30), Fx::ZERO, Fx::ZERO));
    // Her crosshair on the middle of its biggest part.
    let size = |k: usize| {
        let sh = beast.sp().shape(k);
        let d = sh.max.sub(sh.min);
        d.x.mul(d.y).mul(d.z).raw()
    };
    let part = (0..beast.sp().parts.len())
        .max_by_key(|k| size(*k))
        .expect("parts");
    let shape = beast.sp().shape(part);
    let middle = beast
        .rig()
        .of(part)
        .local_to_world(shape.min.add(shape.max).scale(Fx::ratio(1, 2)));
    let pitch = onto(&w, 0, middle);
    let mut blows = 0;
    let mut first = None;
    let mut last = None;
    for f in 0..200 {
        let was = w.monsters[0].map_or(0, |b| b.health);
        w.advance(pressing(f, 0, pitch));
        blows += u32::from(w.monsters[0].map_or(0, |b| b.health) < was);
        if let Some(e) = thorns(&w).next() {
            first.get_or_insert(e.pos);
            last = Some(e.pos);
        }
        // Walk it, and the wound with it.
        if f > 90 {
            if let Some(b) = w.monsters[0].as_mut() {
                b.pos.x = b.pos.x.add(Fx::ratio(1, 10));
            }
        }
    }
    assert_eq!(blows, 1);
    let moved = last.expect("out").sub(first.expect("out")).flat_len();
    assert!(moved.raw() > Fx::from_int(4).raw(), "they stayed behind");
}

/// The quarry up and standing over her, its record held still but for what a
/// blow changes, with plate `plate` cracked.
#[test]
fn the_thorns_force_a_cracked_plate_of_the_tail_open() {
    use sim::breed::quarry::{self, Doing, Plate, Tail};
    let mut w = World::quarry_hunt([Class::BloodMage, Class::Champion], 16, 1);
    let up = (0..900).any(|_| {
        w.advance([Input::default(); 2]);
        Tail::of(&w.bred.live[0]).doing() == Doing::Loom
    });
    assert!(up, "it never stood");
    // The plate of it that is nearest her.
    let her = w.players[0].pos;
    let piece = quarry::pieces(&w.bred.live[0])
        .into_iter()
        .min_by_key(|p| p.at.sub(her).len().raw())
        .expect("pieces");
    let to = piece.at.sub(w.players[0].pos);
    let aim = (atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    w.players[0].facing = V3::new(to.x, Fx::ZERO, to.z).normalized();
    let me = w.players[0];
    let pitch = sim::aim::look_onto_closely(me.pos, aim, me.aloft, me.clear, piece.at);
    let mut n = None;
    let mut held = w.bred.live[0];
    let mut before = None;
    for f in 0..120 {
        let health = w.bred.live[0].health;
        let seen = w.bred.live[0].brain.seen;
        let mut l = held;
        l.health = health;
        l.brain.seen = seen;
        w.bred.live[0] = l;
        w.players[0].health = w.players[0].health.max(500);
        w.advance(pressing(f, aim, pitch));
        if n.is_none() {
            let out = thorns(&w).next().copied();
            if let Some(e) = out {
                let mark = e.thorn_mark().expect("marked");
                n = Some(mark.part);
                // Crack that plate, before the burst.
                let at = quarry::pieces(&w.bred.live[0])[mark.part].at;
                w.bred.hurt_at(0, 400, at);
                assert_eq!(Tail::of(&w.bred.live[0]).plate(mark.part), Plate::Cracked);
                before = Some(w.bred.live[0].health);
                held = w.bred.live[0];
            }
        }
    }
    let n = n.expect("she took it");
    let tail = Tail::of(&w.bred.live[0]);
    assert!(w.bred.live[0].health < before.expect("cracked"));
    assert!(
        tail.plate(n) == Plate::Off || tail.open(n).raw() > Fx::ratio(9, 10).raw(),
        "not opened: {:?}",
        tail.open(n)
    );
}

#[test]
fn the_thorns_are_reproduced_bit_for_bit() {
    let mut w = World::hunt([Class::BloodMage, Class::Champion]);
    let mut tape = Tape::begin(&w, "test");
    let mut mid = None;
    for f in 0..300u32 {
        let wire = if f == 40 { ask(0, 0) } else { still(0, 0) };
        // In the stop, as a rollback would.
        if f == 100 {
            mid = Some((w.clone(), tape.len()));
        }
        tape.record(w.frame, wire);
        w.advance(wire);
    }
    tape.finish(&w);
    let (mut again, from) = mid.expect("a frame was kept");
    for wire in &tape.frames[from..] {
        again.advance(*wire);
    }
    assert_eq!(again.state_checksum(), w.state_checksum());
}
