//! **Break the targets** (`sim::targets`): every move strikes one, only the
//! runner's counts, what a mark asks, the clock, the restart.

use sim::class::{Mechanic, Shadow};
use sim::critter::{Critter, is};
use sim::input::{CourseWord, Input, Travel};
use sim::state::{Action, Player, World};
use sim::targets::{self, Mark, PROBE};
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
    // The others out of reach, high over the yard.
    for (k, c) in w.critters.iter_mut().enumerate() {
        if k != i {
            c.pos.y = Fx::from_int(60);
        }
    }
    w.critters[i].state = is::PROWL;
    let at = w.critters[i].pos;
    w.players[0].pos = V3::new(at.x.sub(metres), Fx::ZERO, at.z);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    idle(&mut w, 2);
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
    let mut w = before(0, 0, near);
    once(&mut w, HAMMER, 0);
    assert!(w.critters[0].alive(), "a hammer broke a sword target");
    assert_eq!(w.critters[0].health, 1);
    let mut w = before(0, 0, near);
    let middle = w.critters[0].body(w.critters.sp()).middle();
    let look = Input::looking_at(0, 0, pitch_to(&w, middle));
    w.press(0, HAMMER, look);
    let shook = (0..60).any(|_| {
        w.advance([look]);
        sim::targets::shaking(&w.critters[0]) > 0
    });
    assert!(shook, "a wrong blow is answered");
    let mut w = before(0, 0, near);
    once(&mut w, SWORD, 0);
    assert_eq!(w.critters[0].state, is::DEAD);
}

/// The marks say which use of a click counts.
#[test]
fn a_use_is_told_apart() {
    use sim::moves::champion as c;
    use sim::targets::{Click, Use, mark_of};
    let air = Mark::of(Click::Left, Use::Air);
    assert!(air.takes(mark_of(Class::Champion, c::AIR_SWORD), false));
    assert!(!air.takes(mark_of(Class::Champion, c::SWORD_GROUND), false));
    assert!(!air.takes(mark_of(Class::Champion, c::CRESCENT), false));
    let held = Mark::of(Click::Middle, Use::Held);
    assert!(held.takes(mark_of(Class::Champion, c::SHOCKWAVE), false));
    assert!(held.takes(mark_of(Class::Champion, c::METEOR), false));
    assert!(!held.takes(mark_of(Class::Champion, c::HAMMER_GROUND), false));
    let up = Mark::of(Click::Right, Use::Takeoff);
    assert!(up.takes(mark_of(Class::Champion, c::POLE_DRIVE), false));
    assert!(!up.takes(mark_of(Class::Champion, c::AIR_SPEAR), false));
    assert!(Mark::STRAW.takes(None, false));
    assert!(!Mark::WRONG.takes(mark_of(Class::Champion, c::SWORD_GROUND), true));
    let beat = Mark::of(Click::Left, Use::Beat);
    assert!(beat.takes(mark_of(Class::Champion, c::BACKCUT), true));
    assert!(!beat.takes(mark_of(Class::Champion, c::BACKCUT), false));
}

/// A heavy one counts blows; a post in order takes its marks in turn.
#[test]
fn heavy_and_in_order() {
    let near = Fx::ratio(15, 10);
    // Heavy: the hammer course's first.
    let mut w = before(1, 0, near);
    assert_eq!(w.target_since_blow(0), None);
    once(&mut w, HAMMER, 0);
    assert_eq!(w.critters[0].health, 2);
    let since = w.target_since_blow(0).expect("a blow counted");
    idle(&mut w, 300);
    assert_eq!(w.target_since_blow(0), Some(since + 300));
    assert_eq!(w.critters[0].health, 2, "a heavy one does not mend");
    // In order: sword, sword, hammer.
    let mut w = before(3, 0, near);
    once(&mut w, HAMMER, 0);
    assert_eq!(w.critters[0].health, 3);
    let mut w = before(3, 0, near);
    once(&mut w, SWORD, 0);
    assert_eq!(w.critters[0].health, 2);
}

/// Too slow, and the runner is back on the checkpoint in that frame with the
/// section's targets whole; the clock runs on and the failure is counted.
#[test]
fn a_slow_section_sends_you_back_and_the_clock_runs_on() {
    let mut w = before(3, 0, Fx::ratio(15, 10));
    // Something pressed, as a person's first press starts the clock.
    w.advance([Input::new(Input::CROUCH)]);
    once(&mut w, SWORD, 0);
    let (left, all) = w.section_time().expect("it runs out");
    assert!(left < all);
    let at_blow = w.standing_course().unwrap().clock;
    let mut back = false;
    for _ in 0..all {
        w.advance([Input::default()]);
        if w.standing_course().unwrap().failures == 1 {
            back = true;
            break;
        }
    }
    assert!(back);
    let s = w.standing_course().unwrap();
    assert_eq!(s.failed, Some((sim::targets::Why::Slow, 0)));
    assert!(s.clock > at_blow);
    assert_eq!(w.critters[0].health, 3);
    let (mark, _) = s.course.checkpoint(0);
    assert_eq!((w.players[0].pos.x, w.players[0].pos.z), (mark.x, mark.z));
    assert_eq!(w.section_time(), Some((all, all)));
}

/// Striking the wrong one fails its section, whatever it is struck with.
#[test]
fn the_wrong_one_sends_you_back() {
    let mut w = before(2, 3, Fx::ratio(15, 10));
    once(&mut w, SPEAR, 3);
    let s = w.standing_course().unwrap();
    assert_eq!(s.failures, 1);
    assert_eq!(s.failed.map(|f| f.0), Some(sim::targets::Why::Wrong));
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
    assert!(!s.started && s.clock == 0 && s.left == 8);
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
    assert!(!s.started && s.clock == 0 && s.left == 8);
    assert_eq!(s.failures, 0);
    let p = w.players[0];
    assert_eq!(p.health, p.full_health());
    assert_eq!(p.action, Action::Free);
    assert!(w.effects.iter().all(Option::is_none));
    let mark = sim::targetcourses::COURSES[0].start_at();
    assert_eq!((p.pos.x, p.pos.z), (mark.x, mark.z));
    // Backspace is the same thing here, and next and previous go round.
    let word = |w: &mut World, t: Travel| {
        let mut i = Input::default();
        i.travel = t;
        w.advance([i]);
        w.standing_course().unwrap().number
    };
    assert_eq!(word(&mut w, Travel::RESTART), 0);
    assert_eq!(word(&mut w, Travel::course(CourseWord::Next)), 1);
    assert_eq!(word(&mut w, Travel::course(CourseWord::Previous)), 0);
    assert_eq!(word(&mut w, Travel::course(CourseWord::Previous)), 3);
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
    let mut take = Input::default();
    take.travel = Travel::RESTART;
    w.advance([Input::default(), take]);
    assert_eq!(w.standing_course().unwrap().runner, 0);
}
