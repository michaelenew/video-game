//! **Break the targets** (`sim::targets`): every move strikes one, only the
//! runner's counts, what a mark asks, the clock, the restart.

use sim::class::{Mechanic, Shadow};
use sim::critter::{Critter, is};
use sim::input::{CourseWord, Input, Travel};
use sim::state::{Action, Player, World};
use sim::targets::{self, Click, Mark, PROBE, Use};
use sim::{Class, Fx, V3};

/// A yard with nothing in it but one straw target `metres` ahead of a fighter
/// of `class` on the start mark, facing +X.
fn probe(class: Class, metres: i32, lift: i32) -> World {
    let mut w = World::yard([class], 0);
    for c in w.critters.iter_mut() {
        *c = Critter::EMPTY;
    }
    let p = &mut w.players[0];
    let at = V3::new(Fx::from_int(-6), Fx::ZERO, Fx::from_int(-2));
    let health = sim::tuning::health_of(class);
    *p = Player {
        pos: at,
        facing: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
        health,
        ..Player::new(class)
    };
    if let Mechanic::Shadow(_) = p.mechanic {
        p.mechanic = Mechanic::Shadow(Shadow::attending(p.pos, p.facing));
    }
    let foot = V3::new(at.x.add(Fx::from_int(metres)), Fx::ratio(lift, 100), at.z);
    w.critters[0] = targets::stand_one(foot, [80, 150], PROBE, 1);
    w
}

fn pitch_to(w: &World, point: V3) -> i16 {
    let p = &w.players[0];
    sim::aim::look_onto_closely(p.pos, 0, p.aloft, p.clear, point)
}

/// Press `slot` with the crosshair on `point` and say whether the target
/// broke.
fn throws(class: Class, slot: u8, metres: i32, lift: i32, on_foot: bool) -> bool {
    let mut w = probe(class, metres, lift);
    for _ in 0..2 {
        w.advance([Input::looking_at(0, 0, 0)]);
    }
    let body = w.critters[0].body(w.critters.sp());
    let point = if on_foot { body.foot } else { body.middle() };
    let look = Input::looking_at(0, 0, pitch_to(&w, point));
    w.press(0, slot, look);
    for _ in 0..300 {
        w.advance([look]);
        if w.critters[0].state == is::DEAD {
            return true;
        }
        let busy = !matches!(w.players[0].action, Action::Free);
        let lingering = w.effects.iter().any(Option::is_some)
            || w.bolts.iter().any(Option::is_some)
            || w.gusts.iter().any(Option::is_some)
            || w.debris.iter().any(Option::is_some);
        if !busy && !lingering {
            return false;
        }
    }
    false
}

const DISTANCES: [i32; 8] = [1, 2, 3, 4, 6, 8, 10, 14];

/// **Every attacking move of every mover strikes a plain target** wherever it
/// would strike a fighter: no move was touched to make it so.
#[test]
fn every_attacking_move_of_every_mover_strikes_a_target() {
    let mut failed = Vec::new();
    let mut untried = Vec::new();
    for class in sim::class::MOVERS {
        for slot in 0..sim::moves::slots(class) as u8 {
            let m = sim::moves::get(class, slot);
            let attacks = m.damage > 0 || sim::effects::EffectKind::from_code(m.effect).is_some();
            if !attacks {
                continue;
            }
            // On the floor, and hanging: a drive upward is aimed up.
            if [0, 250, 450].iter().any(|&lift| {
                DISTANCES.iter().any(|&d| {
                    throws(class, slot, d, lift, false) || throws(class, slot, d, lift, true)
                })
            }) {
                continue;
            }
            let fighter = DISTANCES
                .iter()
                .any(|&d| sim::critcheck::fighter_trial(class, slot, Fx::from_int(d)));
            let row = format!("{} {} ({slot})", class.name(), m.name);
            if fighter {
                failed.push(row);
            } else {
                untried.push(row);
            }
        }
    }
    println!("strikes nobody from a standing press, target or fighter: {untried:#?}");
    assert!(
        failed.is_empty(),
        "these strike a fighter and not a target: {failed:#?}"
    );
}

/// Frames of nothing.
fn idle(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance([Input::default()]);
    }
}

/// Stand a runner three metres short of target `i` of the course, facing it,
/// with it the only one left.
fn before(number: usize, i: usize, metres: Fx) -> World {
    let mut w = World::yard([Class::Champion], number);
    for (k, c) in w.critters.iter_mut().enumerate() {
        if k != i {
            *c = Critter::EMPTY;
        }
    }
    w.critters[i].state = is::PROWL;
    let at = w.critters[i].pos;
    w.players[0].pos = V3::new(at.x.sub(metres), Fx::ZERO, at.z);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    // Long enough up to be answered back.
    idle(&mut w, 30);
    w
}

/// Press `slot` once at target `i` and wait for it to be over.
fn once(w: &mut World, slot: u8, i: usize) {
    let middle = w.critters[i].body(w.critters.sp()).middle();
    let look = Input::looking_at(0, 0, pitch_to(w, middle));
    w.press(0, slot, look);
    for _ in 0..70 {
        w.advance([look]);
    }
}

const SWORD: u8 = sim::moves::champion::SWORD_GROUND;
const HAMMER: u8 = sim::moves::champion::HAMMER_GROUND;
const SPEAR: u8 = sim::moves::champion::SPEAR_GROUND;

/// A wrong blow takes nothing and is seen to; the right one breaks it.
#[test]
fn a_marked_target_breaks_to_its_click_alone() {
    let near = Fx::ratio(15, 10);
    // The sword course's third stands on the floor.
    let mut w = before(0, 2, near);
    once(&mut w, HAMMER, 2);
    assert!(w.critters[2].alive(), "a hammer broke a sword target");
    assert_eq!(w.critters[2].health, 1);
    let mut w = before(0, 2, near);
    let middle = w.critters[2].body(w.critters.sp()).middle();
    let look = Input::looking_at(0, 0, pitch_to(&w, middle));
    w.press(0, HAMMER, look);
    let shook = (0..60).any(|_| {
        w.advance([look]);
        sim::targets::shaking(&w.critters[2]) > 0
    });
    assert!(shook, "a wrong blow is answered");
    let mut w = before(0, 2, near);
    once(&mut w, SWORD, 2);
    assert_eq!(w.critters[2].state, is::DEAD);
}

/// The marks say which use of a click counts.
#[test]
fn a_use_is_told_apart() {
    use sim::moves::champion as c;
    use sim::targets::mark_of;
    let air = Mark::of(Click::Left, Use::Air);
    assert!(air.takes(mark_of(Class::Champion, c::AIR_SWORD), false));
    assert!(!air.takes(mark_of(Class::Champion, c::SWORD_GROUND), false));
    assert!(!air.takes(mark_of(Class::Champion, c::CRESCENT), false));
    let held = Mark::of(Click::Middle, Use::Held);
    assert!(held.takes(mark_of(Class::Champion, c::SHOCKWAVE), false));
    assert!(held.takes(mark_of(Class::Champion, c::METEOR), false));
    assert!(!held.takes(mark_of(Class::Champion, c::HAMMER_GROUND), false));
    // Only a third link held is the finisher: the held first is not.
    let third = Mark::of(Click::Middle, Use::Third);
    assert!(third.takes(mark_of(Class::Champion, c::METEOR), false));
    assert!(!third.takes(mark_of(Class::Champion, c::SHOCKWAVE), false));
    assert!(!third.takes(mark_of(Class::Champion, c::HAMMER_GROUND), false));
    let up = Mark::of(Click::Right, Use::Takeoff);
    assert!(up.takes(mark_of(Class::Champion, c::POLE_DRIVE), false));
    assert!(!up.takes(mark_of(Class::Champion, c::AIR_SPEAR), false));
    assert!(Mark::STRAW.takes(None, false));
}

/// A heavy one counts blows; a mending one is whole again if left; one in
/// order takes its marks in turn.
#[test]
fn heavy_mending_and_in_order() {
    let near = Fx::ratio(15, 10);
    // Heavy: the trial's second of the second section takes two hammers.
    let heavy = targets::course(sim::targets::named("trial").unwrap())
        .targets
        .iter()
        .position(|t| t.marks == [Mark::of(Click::Middle, Use::Any); 2])
        .unwrap();
    let mut w = before(sim::targets::named("trial").unwrap(), heavy, near);
    once(&mut w, HAMMER, heavy);
    assert_eq!(w.critters[heavy].health, 1);
    idle(&mut w, 300);
    assert_eq!(w.critters[heavy].health, 1, "a heavy one does not mend");
    // Mending: the last course's first.
    let mut w = before(3, 0, near);
    once(&mut w, SWORD, 0);
    idle(&mut w, 200);
    assert_eq!(w.critters[0].health, 3, "whole again");
    // In order: sword, sword, then hammer.
    let mut w = before(3, 0, near);
    once(&mut w, HAMMER, 0);
    assert_eq!(w.critters[0].health, 3);
    let mut w = before(3, 0, near);
    once(&mut w, SWORD, 0);
    assert_eq!(w.critters[0].health, 2);
}

/// The clock starts on the first press, not on looking about; the restart is
/// at once, from anywhere, and leaves nothing behind.
#[test]
fn the_clock_and_the_restart() {
    let mut w = World::yard([Class::Champion], 0);
    for k in 0..60u16 {
        w.advance([Input::aimed(0, k * 200)]);
    }
    let s = w.standing_course().unwrap();
    assert!(!s.started && s.clock == 0 && s.left == 5);
    for _ in 0..30 {
        w.advance([Input::aimed(Input::W | Input::SPACE, 0)]);
    }
    let s = w.standing_course().unwrap();
    assert!(s.started);
    assert_eq!(s.clock, 29);
    // Mid-swing, in the air, hurt and with something broken.
    w.press(0, sim::moves::champion::CRESCENT, Input::aimed(0, 0));
    w.players[0].health = 3;
    w.critters[0].state = is::DEAD;
    let mut ask = Input::aimed(0, 0);
    ask.travel = Travel::course(CourseWord::Again);
    w.advance([ask]);
    let s = w.standing_course().unwrap();
    assert!(!s.started && s.clock == 0 && s.left == 5);
    let p = w.players[0];
    assert_eq!(p.health, p.full_health());
    assert_eq!(p.action, Action::Free);
    assert!(w.effects.iter().all(Option::is_none));
    let mark = sim::targetcourses::COURSES[0].start_at();
    assert_eq!((p.pos.x, p.pos.z), (mark.x, mark.z));
    // Backspace is the same thing here, and next and previous go round.
    let word = |w: &mut World, t: Travel| {
        let i = Input {
            travel: t,
            ..Default::default()
        };
        w.advance([i]);
        w.standing_course().unwrap().number
    };
    assert_eq!(word(&mut w, Travel::RESTART), 0);
    assert_eq!(word(&mut w, Travel::course(CourseWord::Next)), 1);
    assert_eq!(word(&mut w, Travel::course(CourseWord::Previous)), 0);
    let last = sim::targetcourses::COURSES.len() - 1;
    assert_eq!(word(&mut w, Travel::course(CourseWord::Previous)), last);
}

/// A second person is a watcher: their blows do not count, nobody is hurt,
/// and they cannot take the run while it is under way.
#[test]
fn a_watcher_counts_for_nothing() {
    let mut w = World::yard([Class::Champion, Class::Champion], 0);
    let at = w.critters[0].pos;
    w.players[1].pos = V3::new(at.x.sub(Fx::ratio(15, 10)), Fx::ZERO, at.z);
    w.players[1].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    w.players[0].pos = w.players[1].pos;
    w.players[0].pos.z = w.players[0].pos.z.add(Fx::from_int(5));
    let health = w.players[0].health;
    let go = Input::aimed(Input::W, 0);
    w.advance([go, Input::default()]);
    w.press(1, SWORD, Input::default());
    for _ in 0..60 {
        w.advance([Input::default(); 2]);
    }
    assert!(w.critters[0].alive(), "a watcher's blow counted");
    assert_eq!(w.players[0].health, health);
    let take = Input {
        travel: Travel::RESTART,
        ..Default::default()
    };
    w.advance([Input::default(), take]);
    assert_eq!(w.standing_course().unwrap().runner, 0);
}

/// The hard course: a section left too long sends the runner back to its
/// checkpoint with its targets whole, the clock running on.
#[test]
fn a_slow_section_sends_you_back() {
    let mut w = before(sim::targets::named("trial").unwrap(), 0, Fx::ratio(15, 10));
    w.advance([Input::new(Input::CROUCH)]);
    once(&mut w, SWORD, 0);
    let (left, all) = w.section_time().expect("it runs out");
    assert!(left < all);
    let clock = w.standing_course().unwrap().clock;
    idle(&mut w, all);
    let s = w.standing_course().unwrap();
    assert_eq!(s.failures, 1);
    assert_eq!(s.failed.map(|f| f.0), Some(sim::targets::Why::Slow));
    assert!(s.clock > clock);
    assert_eq!(w.critters[0].health, 3);
    let (mark, _) = s.course.checkpoint(0);
    assert_eq!((w.players[0].pos.x, w.players[0].pos.z), (mark.x, mark.z));
}

/// A Dual mage's strike on a target fills that force's bar, so that a course
/// can ask for her lance: she has nothing else there to build it on.
#[test]
fn a_target_fills_the_dual_mages_bar() {
    let light = |w: &World| match w.players[0].mechanic {
        Mechanic::Meter { light, .. } => light,
        _ => panic!("no bars"),
    };
    let mut w = probe(Class::DualMage, 2, 0);
    idle(&mut w, 2);
    assert_eq!(light(&w), Fx::ZERO);
    once(&mut w, sim::moves::dual::LIGHT_AUTO, 0);
    assert!(light(&w).raw() > 0, "the bar did not fill");
}

/// One blow breaks a section's last good target and the crossed one with it:
/// the section has failed. The runner is back at its checkpoint and its
/// targets are whole, not on to the next.
#[test]
fn the_last_target_and_the_crossed_one_at_once_fail_that_section() {
    let number = sim::targets::named("trial").unwrap();
    let mut w = World::yard([Class::Champion], number);
    let course = w.standing_course().unwrap().course;
    for (k, c) in w.critters.iter_mut().enumerate() {
        if course.targets.get(k).is_some_and(|t| t.wave == 0) {
            c.state = is::DEAD;
        }
    }
    // Something pressed, so that the run is under way.
    w.advance([Input::new(Input::CROUCH)]);
    idle(&mut w, 40);
    assert_eq!(w.standing_course().unwrap().section, 1);
    // Of the second section, one spear target left, the crossed one behind it
    // on the same line.
    let wave = |t: &sim::targets::Target| t.wave == 1;
    let wrong = course
        .targets
        .iter()
        .position(|t| wave(t) && t.wrong())
        .unwrap();
    let last = course
        .targets
        .iter()
        .position(|t| wave(t) && !t.wrong() && t.marks == [Mark::of(Click::Right, Use::Any)])
        .unwrap();
    for (k, c) in w.critters.iter_mut().enumerate() {
        if course.targets.get(k).is_some_and(wave) && k != last && k != wrong {
            c.state = is::DEAD;
        }
    }
    let at = w.critters[last].pos;
    w.critters[wrong].pos = V3::new(at.x.add(Fx::ratio(9, 10)), at.y, at.z);
    w.players[0].pos = V3::new(at.x.sub(Fx::ratio(15, 10)), Fx::ZERO, at.z);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    once(&mut w, SPEAR, last);
    let s = w.standing_course().unwrap();
    assert_eq!(s.failures, 1);
    assert_eq!(s.failed.map(|f| f.0), Some(sim::targets::Why::Wrong));
    assert_eq!(s.section, 1);
    let (mark, _) = s.course.checkpoint(1);
    assert_eq!((w.players[0].pos.x, w.players[0].pos.z), (mark.x, mark.z));
    for (k, t) in course.targets.iter().enumerate().filter(|(_, t)| wave(t)) {
        assert!(w.critters[k].alive(), "target {k} is not standing");
        assert_eq!(w.critters[k].health, t.blows as i16);
    }
}

/// A section's clock is its own: one cleared by the blows of a frame starts
/// the next at nought, with nothing of the last one's time on it.
#[test]
fn a_cleared_section_leaves_no_time_behind() {
    let number = sim::targets::named("trial").unwrap();
    let course = targets::course(number);
    let mut w = World::yard([Class::Champion], number);
    let at = w.critters[0].pos;
    w.players[0].pos = V3::new(at.x.sub(Fx::ratio(15, 10)), Fx::ZERO, at.z);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    idle(&mut w, 30);
    once(&mut w, SWORD, 0);
    let (left, all) = w.section_time().unwrap();
    assert!(left < all, "the first blow starts the clock");
    // The first section's targets all go at once, as a last blow takes them.
    for (k, t) in course.targets.iter().enumerate() {
        if t.wave == 0 {
            w.critters[k].state = is::DEAD;
        }
    }
    idle(&mut w, 2);
    assert_eq!(w.standing_course().unwrap().section, 1);
    let (left, all) = w.section_time().unwrap();
    assert_eq!(left, all);
}

/// A drop that a section keeps a line against sends you back to its
/// checkpoint, on the top, with its targets whole.
#[test]
fn a_fall_sends_you_back_to_the_checkpoint() {
    let number = sim::targets::named("crossing").unwrap();
    let course = targets::course(number);
    let mut w = World::yard([Class::Champion], number);
    // On the top when the section before it is cleared.
    w.players[0].pos = V3::new(Fx::from_int(3), Fx::from_int(3), Fx::from_int(-9));
    for (k, t) in course.targets.iter().enumerate() {
        if t.wave == 0 {
            w.critters[k].state = is::DEAD;
        }
    }
    idle(&mut w, 2);
    assert_eq!(w.standing_course().unwrap().section, 1);
    assert_eq!(w.standing_course().unwrap().failures, 0);
    // On the floor, a metre or two from where the top is.
    w.players[0].pos = V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(-9));
    idle(&mut w, 2);
    let s = w.standing_course().unwrap();
    assert_eq!(s.failures, 1);
    assert_eq!(s.failed.map(|f| f.0), Some(sim::targets::Why::Fell));
    assert_eq!(s.section, 1);
    let p = w.players[0];
    assert_eq!((p.pos.x, p.pos.z), (Fx::from_int(3), Fx::from_int(-9)));
    assert!(p.pos.y.raw() >= Fx::from_int(3).raw(), "back on the top");
    let (left, all) = (w.critters[3].health, course.targets[3].blows as i16);
    assert_eq!(left, all);
}

/// **The bar shows the next target's hint and no later one's.** `next_target`
/// is the first target of the part that stands, in the table's order, and not
/// the crossed one; and every hint is for a target that can be the next one
/// (one of its own part's, not crossed), or it would never show.
#[test]
fn a_hint_is_for_a_target_that_can_be_next() {
    use sim::targetcourses::COURSES;
    for course in COURSES.iter() {
        let parts = course.sections.len().max(1);
        for part in 0..parts {
            let part = part as u8;
            // Break the part's targets one at a time, in the table's order.
            let mine: Vec<usize> = (0..course.targets.len())
                .filter(|&i| course.targets[i].wave == part && !course.targets[i].wrong())
                .collect();
            let mut broken = vec![false; course.targets.len()];
            for &i in &mine {
                let next = course.next_target(part, |j| !broken[j]);
                assert_eq!(next, Some(i), "{} part {part}: next", course.slug);
                broken[i] = true;
            }
            assert_eq!(
                course.next_target(part, |j| !broken[j]),
                None,
                "{} part {part}: none left",
                course.slug
            );
            for hint in course.hints(part) {
                assert!(
                    mine.contains(&(hint.before as usize)),
                    "{} part {part}: the hint {:?} is before target {}, which is never the next one",
                    course.slug,
                    hint.name,
                    hint.before
                );
            }
        }
    }
}

/// **A send-back must not send her back again**: the checkpoint of a part with
/// a fall rule stands her on ground that is not below the line, or the part
/// fails on the very next frame, for ever. Every course, every part.
#[test]
fn a_checkpoint_does_not_fail_its_own_fall_rule() {
    for (n, course) in sim::targetcourses::COURSES.iter().enumerate() {
        let w = World::yard([course.class], n);
        for (part, section) in course.sections.iter().enumerate() {
            for fail in section.fails {
                let targets::Fail::Below(line) = *fail else {
                    continue;
                };
                let (at, _) = course.checkpoint(part as u8);
                let floor = w.terrain().ground_under(at);
                assert!(
                    floor.raw() >= Fx::ratio(line as i32, 100).raw(),
                    "{} part {part}: the checkpoint stands on ground {} m high, below its {line} cm line",
                    course.slug,
                    floor.to_f32_for_render()
                );
            }
        }
    }
}

/// The hint's lead is longer than the window it leads, and a key is lit in
/// three stages: dark, pale in the lead, bright while a press counts.
#[test]
fn the_chain_jump_hint_leads_the_window() {
    use sim::targets::{Glyph, Light, window_light};
    let course = targets::course(targets::named("chain_jump").unwrap());
    let leads: Vec<u8> = course
        .sections
        .iter()
        .flat_map(|s| s.hints.iter())
        .flat_map(|h| h.inputs.iter())
        .filter_map(|g| match g {
            Glyph::Window(_, ready) => Some(*ready),
            _ => None,
        })
        .collect();
    assert!(!leads.is_empty());
    for ready in leads {
        assert!(ready as u16 > sim::tuning::flurry_jump_buffer());
    }
    assert_eq!(window_light(12, 0, false), Light::Dark);
    assert_eq!(window_light(12, 13, false), Light::Dark);
    assert_eq!(window_light(12, 12, false), Light::Ready);
    assert_eq!(window_light(12, 8, false), Light::Ready);
    assert_eq!(window_light(12, 7, true), Light::Bright);
    assert_eq!(window_light(12, 1, true), Light::Bright);
    assert_eq!(window_light(12, 0, false), Light::Dark);
}

/// Every part with a fall rule has a fall line of its own, and it names no
/// other class's move.
#[test]
fn a_fall_says_its_own_classs_move() {
    use sim::Class;
    let words = [
        ("spear", Class::Champion),
        ("scythe", Class::BloodMage),
        ("zip", Class::BloodMage),
        ("chain", Class::DualMage),
        ("updraft", Class::Elementalist),
        ("shadow", Class::ShadowReaver),
    ];
    for course in sim::targetcourses::COURSES.iter() {
        for (part, section) in course.sections.iter().enumerate() {
            if !section
                .fails
                .iter()
                .any(|f| matches!(f, targets::Fail::Below(_)))
            {
                continue;
            }
            let part = part as u8;
            assert!(
                targets::has_own_says(course.slug, part, targets::Why::Fell),
                "{} part {part} has no fall line of its own",
                course.slug
            );
            let said = targets::says_after(course.slug, part, targets::Why::Fell).to_lowercase();
            for (word, class) in words {
                assert!(
                    class == course.class || !said.contains(word),
                    "{} part {part} ({:?}) says '{word}': {said}",
                    course.slug,
                    course.class
                );
            }
        }
    }
}
