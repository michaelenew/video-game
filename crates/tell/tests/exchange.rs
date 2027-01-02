//! A fall is told from the sim's own record: one known blow of the first hunt's
//! animal, forced on a standing fighter, and the times in the text checked
//! against the world read on its own.

use hunt::bred::harrowgate;
use sim::breed::build::MoveKind;
use sim::breed::homes::FIRST_HUNT;
use sim::breed::world::{moves_of, stands};
use sim::state::{Action, ImpactRecovery, MAX_PLAYERS};
use sim::{Class, Fx, Input, V3, World};
use tell::exchange::Reader;

/// The fighter at the animal's nose, and it on the first frame of `kind`.
fn facing(kind: MoveKind, metres: i32) -> (World, u16) {
    let mut w = harrowgate(Class::Champion).expect("camp arrival").world();
    let step = |w: &mut World, hand| {
        let mut wire = [Input::default(); MAX_PLAYERS];
        wire[0] = hand;
        w.advance(wire);
    };
    for goal in [w.harrow_witness(), w.harrow_saddle()] {
        for _ in 0..2400 {
            let to = goal.sub(w.players[0].pos);
            if to.flat_len() < Fx::ratio(3, 2) {
                break;
            }
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            step(&mut w, Input::looking_at(Input::W, yaw, 0));
        }
    }
    let index = moves_of(FIRST_HUNT)
        .0
        .iter()
        .position(|m| m.is_some_and(|m| m.kind == kind))
        .expect("the animal has the move");
    let slot = w.bred.slot_of(FIRST_HUNT).expect("the quarry is awake");
    let l = w.bred.live[slot];
    let face = l.facing().raw();
    let nose = V3::new(
        sim::fixed::cos_turns(Fx::from_raw(face)),
        Fx::ZERO,
        sim::fixed::sin_turns(Fx::from_raw(face)),
    );
    let spot = l.pos().add(nose.scale(Fx::from_int(metres)));
    // On the floor there: dropped from any height, a landing would cost health.
    let floor = {
        let ground = w.terrain();
        ground.floor_below(ground.over_the_lower(spot.x, spot.z))
    };
    let p = &mut w.players[0];
    p.pos = V3::new(spot.x, floor, spot.z);
    p.vel = V3::ZERO;
    let l = &mut w.bred.live[slot];
    (l.act, l.index, l.act_a, l.act_b) = (3, index as u8, 0, 0);
    l.dist = Fx::from_int(metres).raw();
    (l.struck, l.stun, l.grace) = (0, 0, 0);
    (w, (face + 0x8000) as u16)
}

/// What the world showed, in frames after the blow.
#[derive(Default, Debug)]
struct Seen {
    contact: Option<u32>,
    thrown: bool,
    landed: Option<u32>,
    open: Option<u32>,
    free: Option<u32>,
}

/// Play it out with `answer` choosing the keys from the world, and read it both ways.
fn play(kind: MoveKind, metres: i32, answer: impl Fn(&World, &Seen) -> u16) -> (String, Seen) {
    let (mut w, aim) = facing(kind, metres);
    let (mut reader, mut seen) = (Reader::default(), Seen::default());
    for _ in 0..400 {
        let before = w.clone();
        let mut wire = [Input::default(); MAX_PLAYERS];
        wire[0] = Input::looking_at(answer(&w, &seen), aim, 0);
        w.advance(wire);
        reader.observe(&before, wire, &w);
        let p = &w.players[0];
        let struck = |w: &World| {
            let slot = w.bred.slot_of(FIRST_HUNT).expect("the quarry is awake");
            w.bred.live[slot].struck & 1
        };
        if struck(&w) > struck(&before) {
            seen.contact.get_or_insert(w.frame);
            seen.thrown |= matches!(p.impact_recovery(), ImpactRecovery::Airborne { .. });
        }
        let Some(contact) = seen.contact else {
            continue;
        };
        let t = w.frame - contact;
        match p.impact_recovery() {
            ImpactRecovery::Prone { can_recover } => {
                seen.landed.get_or_insert(t);
                if can_recover {
                    seen.open.get_or_insert(t);
                }
            }
            ImpactRecovery::None if t > 0 && !matches!(p.action, Action::HitStun { .. }) => {
                seen.free = Some(t);
                break;
            }
            _ => {}
        }
    }
    assert!(seen.contact.is_some(), "the {kind:?} never landed");
    (reader.finish(&w), seen)
}

fn after(text: &str, what: &str, frames: Option<u32>) -> usize {
    let f = frames.unwrap_or_else(|| panic!("the world never showed {what}"));
    let want = format!("{what} {:.1} s ({f} f) after the blow", f as f32 / 60.0);
    text.find(&want)
        .unwrap_or_else(|| panic!("{want:?} missing from {text}"))
}

#[test]
fn a_charge_waited_out_is_told_thrown_floored_rose_at_the_worlds_own_times() {
    let (text, seen) = play(MoveKind::Charge, 6, |_, _| 0);
    assert!(seen.thrown, "{seen:?}");
    let thrown = text.find("THROWN: ").expect("no throw told");
    let floored = after(&text, "FLOORED", seen.landed);
    let rose = after(&text, "ROSE", seen.free);
    assert!(thrown < floored && floored < rose, "{text}");
    let locked = seen.open.unwrap() - seen.landed.unwrap();
    assert!(
        text.contains(&format!("({locked} f) before you could act")),
        "{text}"
    );
    assert!(
        text.contains("thrown 1, floored 1,") && text.contains("1 by waiting"),
        "{text}"
    );
    assert!(!text.contains("you kept your feet"), "{text}");
}

#[test]
fn a_roll_a_floor_jump_and_an_air_jump_are_told_apart() {
    let when = |air: bool, keys: u16, wait: u16| {
        move |w: &World, _: &Seen| {
            let p = &w.players[0];
            let open = p.recovery_open_for() == Some(wait);
            let flying = matches!(p.impact_recovery(), ImpactRecovery::Airborne { .. });
            if open && flying == air { keys } else { 0 }
        }
    };
    let (roll, seen) = play(MoveKind::Charge, 6, when(false, Input::SHIFT | Input::D, 0));
    after(&roll, "ROLLED OUT", seen.free);
    assert!(
        roll.contains("0 f into the") && roll.contains("1 early and 0 late"),
        "{roll}"
    );
    let (jump, seen) = play(MoveKind::Charge, 6, when(false, Input::SPACE, 15));
    after(&jump, "ROSE", seen.free);
    assert!(
        jump.contains("with a jump, 15 f into the") && jump.contains("0 early and 1 late"),
        "{jump}"
    );
    // The stomp: the charge throws too hard here to be righted in flight.
    let (air, seen) = play(MoveKind::Stomp, 2, when(true, Input::SPACE, 2));
    after(&air, "RIGHTED IN THE AIR", seen.free);
    assert!(
        air.contains("2 f into that chance") && !air.contains("FLOORED"),
        "{air}"
    );
    assert!(
        air.contains("thrown 1, floored 0, 0.0 s on the floor; recoveries: 1 in the air"),
        "{air}"
    );
}

#[test]
fn a_press_before_the_window_is_counted_and_buys_nothing() {
    let (text, seen) = play(MoveKind::Charge, 6, |w, seen| {
        match seen.landed {
            // Once, on the first frame prone, while still locked.
            Some(l) if w.frame == seen.contact.unwrap() + l => Input::SPACE,
            _ => 0,
        }
    });
    assert!(text.contains("1 press too soon did nothing"), "{text}");
    after(&text, "ROSE", seen.free);
}

#[test]
fn a_blow_that_does_not_throw_is_told_as_it_was() {
    let (text, seen) = play(MoveKind::Bite, 3, |_, _| 0);
    assert!(!seen.thrown, "{seen:?}");
    assert!(
        text.contains("OUTCOME blow taken in full, ") && text.contains("hit-stun "),
        "{text}"
    );
    assert!(
        !text.contains("THROWN") && !text.contains("FLOORED") && !text.contains("ROSE"),
        "{text}"
    );
    assert!(text.contains("never thrown off your feet"), "{text}");
}

/// The animal throws its slowest-recovering blow at nobody, and on the first
/// frame of the recovery the fighter is stood at its side, `metres` from its
/// middle, to click `clicks` times. What was told, the clicks that came out as
/// blows and the times its health fell, both counted off the world.
fn recovery(class: Class, metres: i32, clicks: u32) -> (String, u32, u32) {
    let spec = moves_of(FIRST_HUNT)
        .0
        .into_iter()
        .flatten()
        .filter(|m| m.damage > 0)
        .max_by_key(|m| m.recovery)
        .expect("the animal has a blow");
    let (mut w, _) = facing(spec.kind, 25);
    w.players[0].class = class;
    let slot = w.bred.slot_of(FIRST_HUNT).expect("the quarry is awake");
    let mut reader = Reader::default();
    let (mut pressed, mut out, mut fell, mut begun) = (0, 0, 0, false);
    for _ in 0..400 {
        let l = w.bred.live[slot];
        let open = l.act == 3 && i32::from(l.act_a) >= spec.startup + spec.active;
        if begun && !open {
            break;
        }
        let side = l.facing().add(Fx::ratio(1, 4));
        let way = V3::new(
            sim::fixed::cos_turns(side),
            Fx::ZERO,
            sim::fixed::sin_turns(side),
        );
        if open && !begun {
            let at = stands(&l).add(way.scale(Fx::from_int(metres)));
            let floor = {
                let ground = w.terrain();
                ground.floor_below(ground.over_the_lower(at.x, at.z))
            };
            w.players[0].pos = V3::new(at.x, floor, at.z);
            w.players[0].vel = V3::ZERO;
            begun = true;
        }
        let free = matches!(w.players[0].action, Action::Free);
        let keys = if begun && free && pressed < clicks {
            pressed += 1;
            Input::LEFT
        } else {
            0
        };
        let aim = side.raw().wrapping_add(0x8000) as u16;
        let mut wire = [Input::default(); MAX_PLAYERS];
        wire[0] = Input::looking_at(keys, aim, 0);
        let before = w.clone();
        w.advance(wire);
        reader.observe(&before, wire, &w);
        let active = |w: &World| matches!(w.players[0].action, Action::Active { .. });
        out += u32::from(active(&w) && !active(&before));
        fell += u32::from(w.bred.live[slot].health < before.bred.live[slot].health);
    }
    assert!(begun, "the recovery never came");
    (reader.finish(&w), out, fell)
}

#[test]
fn a_recovery_is_told_by_the_blows_thrown_and_landed_in_it() {
    for class in [Class::Champion, Class::Recruit] {
        let (text, out, fell) = recovery(class, 2, 1);
        assert_eq!((out, fell), (1, 1), "{class:?} {text}");
        assert!(text.contains("you threw 1 blow and 1 landed;"), "{text}");
        assert!(
            text.contains(
                "landed per recovery: mean 1.0 over 1 recovery (blows thrown per recovery 1.0;"
            ),
            "{text}"
        );
        assert!(!text.contains("within reach for 0.0 s"), "{text}");
        assert!(text.contains(" damage per landed blow = about "), "{text}");
    }
}

#[test]
fn a_blow_out_of_reach_is_thrown_and_does_not_land() {
    let (text, out, fell) = recovery(Class::Recruit, 12, 1);
    assert_eq!((out, fell), (1, 0), "{text}");
    assert!(
        text.contains("you threw 1 blow and 0 landed; you were within reach for 0.0 s"),
        "{text}"
    );
}

#[test]
fn a_recovery_with_no_blow_says_none_was_thrown() {
    let (text, out, fell) = recovery(Class::Recruit, 2, 0);
    assert_eq!((out, fell), (0, 0), "{text}");
    assert!(text.contains("you threw 0 blows and 0 landed;"), "{text}");
    assert!(
        text.contains("damage per landed blow not exposed"),
        "{text}"
    );
}

/// Two warned stomps, one world after the other through one reader: the first is
/// dodged just before it strikes and answered with one thrust in its recovery,
/// the second is stood through. The row against what the worlds showed.
#[test]
fn the_observed_row_is_what_the_worlds_showed() {
    let spec = (moves_of(FIRST_HUNT).0.into_iter().flatten())
        .find(|m| m.kind == MoveKind::Stomp)
        .expect("the animal stomps");
    let press = spec.startup - 3;
    let (mut w, mut aim) = facing(MoveKind::Stomp, 2);
    let mut reader = Reader::default();
    let (mut dealt, mut lost) = (Vec::new(), Vec::new());
    let slot = w.bred.slot_of(FIRST_HUNT).expect("the quarry is awake");
    for part in 0..2 {
        if part == 1 {
            (w, aim) = facing(MoveKind::Stomp, 2);
        }
        let (mut clicked, mut warned) = (false, None);
        for _ in 0..spec.startup + spec.active + spec.recovery {
            let l = w.bred.live[slot];
            let a = i32::from(l.act_a);
            let open = a >= spec.startup + spec.active;
            let mut keys = 0;
            if let (0, Some(from)) = (part, warned) {
                let since: u32 = w.frame - from;
                if since + 1 == press as u32 {
                    keys = Input::SHIFT | Input::S;
                }
                if open && !clicked && matches!(w.players[0].action, Action::Free) {
                    let side = l.facing().add(Fx::ratio(1, 4));
                    let way = V3::new(
                        sim::fixed::cos_turns(side),
                        Fx::ZERO,
                        sim::fixed::sin_turns(side),
                    );
                    let at = stands(&l).add(way.scale(Fx::from_int(2)));
                    let floor = {
                        let ground = w.terrain();
                        ground.floor_below(ground.over_the_lower(at.x, at.z))
                    };
                    w.players[0].pos = V3::new(at.x, floor, at.z);
                    w.players[0].vel = V3::ZERO;
                    aim = side.raw().wrapping_add(0x8000) as u16;
                    (keys, clicked) = (Input::LEFT, true);
                }
            }
            let mut wire = [Input::default(); MAX_PLAYERS];
            wire[0] = Input::looking_at(keys, aim, 0);
            let before = w.clone();
            w.advance(wire);
            reader.observe(&before, wire, &w);
            warned.get_or_insert(w.frame);
            let was = i32::from(before.bred.live[slot].health);
            let now = i32::from(w.bred.live[slot].health);
            if now < was {
                dealt.push(was - now);
            }
            let hurt = before.players[0].health - w.players[0].health;
            if hurt > 0 {
                lost.push((part, hurt));
            }
        }
    }
    let text = reader.finish(&w);
    assert_eq!(dealt.len(), 1, "{text}");
    assert!(lost.len() == 1 && lost[0].0 == 1, "{lost:?} {text}");
    let row = &text[text.find(tell::observed::HEAD).expect("no row")..];
    let has = |want: &str| assert!(row.contains(want), "{want:?} missing from {row}");
    has("faced 2 warned moves; avoided 1 of 2 [inferred]: 1 by your dodge,");
    has("taken 1: 1 in full, 0 with armour taking some; dodges made in its warned moves: 1\n");
    has(&format!("stomp: pressed {press} / {press} / {press} f"));
    has(&format!("the move table allows {} f", spec.startup - 15));
    let d = dealt[0];
    has(&format!(
        "landed 1 blow, {d} damage [inferred]: in its recoveries 1 (1 x {d}), outside them 0;"
    ));
    has(&format!("stomp: recovery {} f", spec.recovery));
    has("mean of 2), threw 0.5 and landed 0.5 a recovery, thrusts that fit ");
    let full = w.players[0].full_health();
    has(&format!(
        "1 hit [inferred], each in thousandths of your health: stomp {}",
        lost[0].1 * 1000 / full
    ));
    has("(neither fell); tries at it in this run: 1");
}
