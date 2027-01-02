//! **The camp fire's rest** (`sim::fire`, the coordinator's 'bonfire deal'):
//! still by the fire for the dwell, and the fighter is whole and the first
//! hunt's quarry is whole with them, at any distance.

use sim::arena::{ArenaId, cm};
use sim::breed::homes::{self, FIRST_HUNT};
use sim::breed::world::{FirstHunt, health_of};
use sim::class::MOVERS;
use sim::fire::FIRE;
use sim::harrow::{BY_FIRE, camp};
use sim::pursuit::Pursuit;
use sim::{Class, Fx, Input, V3, World, tuning};

fn idle(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance([Input::default(); 2]);
    }
}

/// A map point, centimetres, with the floor under it.
fn floor(w: &World, x: i32, z: i32) -> V3 {
    let o = w.map_origin();
    let (x, z) = (cm(x).sub(o.x), cm(z).sub(o.z));
    let t = w.terrain();
    V3::new(x, t.floor_below(t.over_the_lower(x, z)), z)
}

fn go(w: &mut World, seat: usize, x: i32, z: i32) {
    w.players[seat].pos = floor(w, x, z);
    w.players[seat].vel = V3::ZERO;
}

/// By the fire, as `BY_FIRE` says.
fn by_fire(w: &mut World, seat: usize) {
    go(w, seat, BY_FIRE.x, BY_FIRE.z);
}

/// Out of the fire's reach, on camp ground.
fn away(w: &mut World, seat: usize) {
    go(w, seat, FIRE.0 + 1500, FIRE.1 + 200);
}

/// The hunt laid in the camp, `seats` of them, the first of `class`, settled
/// well away from the fire and hurt to a quarter.
fn camp_of(class: Class, seats: u8) -> World {
    let mut w = sim::harrow::start::recruit_camp_start()
        .world()
        .seated(seats);
    assert!(w.harrow_hunt_laid());
    // The rule reads the class for its bar only: a Recruit in the camp with
    // another class's bar stands for that class there.
    w.players[0].class = class;
    for s in 0..seats as usize {
        away(&mut w, s);
        w.players[s].pos.z = w.players[s].pos.z.add(Fx::from_int(3 * s as i32));
    }
    idle(&mut w, 30);
    let quarter = w.players[0].full_health() / 4;
    w.players[0].health = quarter;
    w
}

fn hurt(w: &World) -> bool {
    w.players[0].health < w.players[0].full_health()
}

fn dwell() -> u32 {
    tuning::rest_dwell() as u32
}

/// Wake the quarry with seat 1 at the mark, hurt it, and leave seat 1 where
/// the animal is not left alone (so that only the fire can make it whole):
/// `(slot, wounded health)`.
fn wounded_quarry(w: &mut World) -> (usize, i16) {
    let (mx, mz) = homes::HARROW_HUNT_MARK;
    go(w, 1, (mx + 10) * 100, mz * 100);
    idle(w, 1);
    let slot = w.bred.slot_of(FIRST_HUNT).expect("the quarry wakes");
    let wounded = (health_of(FIRST_HUNT) / 3) as i16;
    w.bred.live[slot].health = wounded;
    // 34 m from its mark: inside `first_hunt_left`, so it is not left alone.
    go(w, 1, (mx + 34) * 100, mz * 100);
    (slot, wounded)
}

/// One frame, with the quarry held as an animal that has not noticed anybody.
fn calm_frame(w: &mut World, slot: usize) {
    w.bred.live[slot].brain.pursuit = Pursuit::NONE;
    w.advance([Input::default(); 2]);
}

#[test]
fn the_fire_in_the_rule_is_the_fire_in_the_camp() {
    let fire = camp::THINGS
        .iter()
        .find(|t| t.kind == sim::harrow::Kind::Fire)
        .expect("the camp has a fire");
    assert_eq!((fire.x, fire.z), FIRE);
}

#[test]
fn a_hurt_fighter_is_whole_after_the_dwell_and_not_before() {
    let mut w = camp_of(Class::Champion, 1);
    by_fire(&mut w, 0);
    assert!(w.at_camp_fire(0));
    idle(&mut w, dwell() - 1);
    assert!(hurt(&w), "not before the dwell");
    assert_eq!(w.rested(0), None);
    idle(&mut w, 1);
    assert_eq!(w.players[0].health, w.players[0].full_health());
    assert_eq!(
        w.rested(0),
        Some(tuning::rest_flare()),
        "the cue's first frame"
    );
    assert_eq!(
        w.bred.first_hunt,
        FirstHunt::HarrowLaid,
        "the phase is not touched"
    );
    // The flare runs out, and a rest is taken once for a stay.
    idle(&mut w, tuning::rest_flare() as u32);
    assert_eq!(w.rested(0), None);
    w.players[0].health = 1;
    idle(&mut w, 2 * dwell());
    assert_eq!(w.players[0].health, 1, "standing on does not rest again");
}

#[test]
fn moving_starts_the_dwell_over() {
    let mut w = camp_of(Class::Champion, 1);
    by_fire(&mut w, 0);
    idle(&mut w, dwell() / 2);
    assert!(w.players[0].rest > 0);
    w.players[0].vel = V3::new(Fx::from_int(4), Fx::ZERO, Fx::ZERO);
    w.advance([Input::default(); 2]);
    assert_eq!(w.players[0].rest, 0, "a shove starts it over");
    let mut since = 0;
    while hurt(&w) && since < 4 * dwell() {
        w.advance([Input::default(); 2]);
        since += 1;
    }
    assert!(!hurt(&w));
    assert!(
        since >= dwell(),
        "a whole dwell after the shove, not {since}"
    );
}

#[test]
fn too_far_from_the_fire_does_nothing_and_coming_back_allows_another() {
    let mut w = camp_of(Class::Champion, 1);
    let reach = tuning::rest_reach().to_int();
    go(&mut w, 0, FIRE.0 + (reach + 1) * 100, FIRE.1);
    idle(&mut w, 3 * dwell());
    assert!(hurt(&w), "out of reach");
    assert!(!w.at_camp_fire(0));
    by_fire(&mut w, 0);
    idle(&mut w, dwell());
    assert!(!hurt(&w));
    // Repeatable: leave and come back.
    idle(&mut w, tuning::rest_flare() as u32);
    away(&mut w, 0);
    idle(&mut w, 2);
    w.players[0].health = 3;
    by_fire(&mut w, 0);
    idle(&mut w, dwell());
    assert_eq!(w.players[0].health, w.players[0].full_health());
}

#[test]
fn a_wounded_quarry_is_whole_the_frame_the_rest_is_taken_at_any_distance() {
    let mut w = camp_of(Class::Champion, 2);
    let (slot, wounded) = wounded_quarry(&mut w);
    let quarry = w.bred.live[slot].pos();
    by_fire(&mut w, 0);
    let apart =
        sim::math::wide_flat_dist(quarry, floor(&w, BY_FIRE.x, BY_FIRE.z).add(w.map_origin()));
    assert!(apart > Fx::from_int(100), "it is far: {apart:?}");
    let full = health_of(FIRST_HUNT) as i16;
    for _ in 0..dwell() - 1 {
        calm_frame(&mut w, slot);
        assert_eq!(w.bred.live[slot].health, wounded, "nothing else mends it");
    }
    calm_frame(&mut w, slot);
    assert_eq!(w.rested(0), Some(tuning::rest_flare()));
    assert_eq!(w.bred.live[slot].health, full, "whole that same frame");
    assert_eq!(w.bred.live[slot].brain.pursuit, Pursuit::NONE);
    assert!(w.bred.live[slot].alive());
}

#[test]
fn the_rule_also_works_with_the_quarry_dormant() {
    let mut w = camp_of(Class::Champion, 2);
    assert!(w.bred.slot_of(FIRST_HUNT).is_none(), "asleep");
    by_fire(&mut w, 0);
    idle(&mut w, dwell());
    assert_eq!(w.players[0].health, w.players[0].full_health());
    assert!(
        w.bred.slot_of(FIRST_HUNT).is_none(),
        "still asleep: nothing was woken"
    );
    assert!(!w.first_hunt_won());
    // A wounded one put back to rest wakes whole: a first-hunt kind has none kept.
    assert_eq!(w.bred.wound_of(FIRST_HUNT), 0);
}

#[test]
fn no_rest_while_fighting() {
    // Hit last: the lockout, then the dwell.
    let mut w = camp_of(Class::Champion, 1);
    by_fire(&mut w, 0);
    w.players[0].wound(1);
    let wait = tuning::rest_lockout() as u32 + dwell();
    idle(&mut w, wait - 3);
    assert!(
        hurt(&w),
        "a hit bars the fire for the lockout and then the dwell"
    );
    idle(&mut w, 6);
    assert!(!hurt(&w), "then it takes");
    // The quarry on a chase, anybody's: no rest, and the dwell is not banked.
    let mut w = camp_of(Class::Champion, 2);
    let (slot, _) = wounded_quarry(&mut w);
    by_fire(&mut w, 0);
    for _ in 0..3 * dwell() {
        w.bred.live[slot].brain.pursuit.chase = 50;
        w.bred.live[slot].brain.pursuit.cool = 50;
        w.advance([Input::default(); 2]);
        assert!(hurt(&w), "not while it chases");
        assert_eq!(w.players[0].rest, 0);
    }
    assert!(!w.fighting_at_fire(0) || w.bred.live[slot].brain.pursuit.chasing());
    // Within its leash of the animal: engaged, wherever that is.
    let quarry = w.bred.live[slot].pos();
    let near = std::iter::once(quarry.add(V3::new(Fx::from_int(20), Fx::ZERO, Fx::ZERO)));
    assert!(
        w.bred
            .first_quarry_engaged(near, tuning::first_hunt_leash())
    );
    let far = std::iter::once(quarry.add(V3::new(Fx::from_int(60), Fx::ZERO, Fx::ZERO)));
    w.bred.live[slot].brain.pursuit = Pursuit::NONE;
    assert!(!w.bred.first_quarry_engaged(far, tuning::first_hunt_leash()));
    // It gave up: the fire takes.
    w.bred.live[slot].brain.pursuit = Pursuit::NONE;
    for _ in 0..dwell() {
        calm_frame(&mut w, slot);
    }
    assert!(!hurt(&w));
}

#[test]
fn it_works_for_a_recruit_and_every_mover() {
    let mut all = vec![Class::Recruit];
    all.extend(MOVERS);
    for class in all {
        let mut w = camp_of(class, 1);
        by_fire(&mut w, 0);
        idle(&mut w, dwell());
        assert_eq!(w.players[0].health, w.players[0].full_health(), "{class:?}");
    }
}

#[test]
fn the_recruit_keeps_the_plate_and_the_hunters_step_while_resting() {
    let mut w = camp_of(Class::Recruit, 1);
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    by_fire(&mut w, 0);
    idle(&mut w, dwell());
    assert_eq!(w.players[0].health, w.players[0].full_health());
    assert_eq!(
        w.bred.first_hunt,
        FirstHunt::HarrowPlate,
        "never changes the phase"
    );
    // A graduate's notch is over: the fire is the hunt's, and the hunt is done.
    let mut w = camp_of(Class::Recruit, 1);
    w.bred.first_hunt = FirstHunt::HarrowNotched;
    by_fire(&mut w, 0);
    idle(&mut w, 2 * dwell());
    assert!(hurt(&w));
}

#[test]
fn not_mid_flash_not_in_a_course_not_dead_not_in_the_air() {
    let mut w = camp_of(Class::Champion, 1);
    by_fire(&mut w, 0);
    w.players[0].becoming = 255;
    idle(&mut w, dwell());
    assert!(hurt(&w), "mid-flash");
    let mut w = camp_of(Class::Champion, 1);
    go(&mut w, 0, BY_FIRE.x, BY_FIRE.z);
    w.players[0].health = 0;
    assert!(!w.at_camp_fire(0), "the dead are not rested");
    let mut w = camp_of(Class::Champion, 1);
    by_fire(&mut w, 0);
    w.players[0].grounded = false;
    assert!(!w.at_camp_fire(0), "not in the air");
}

#[test]
fn a_lesson_is_not_a_rest() {
    // The practice yard's own start (a course stands in it) is a lesson: the
    // fire does nothing there, though the fighter stands by it.
    let mut w = World::versus_in([Class::Champion; 2], ArenaId::YARD).seated(1);
    assert!(w.begin_harrow_hunt());
    assert!(w.standing_course().is_some(), "a course stands");
    away(&mut w, 0);
    idle(&mut w, 30);
    w.players[0].health /= 2;
    by_fire(&mut w, 0);
    assert!(!w.at_camp_fire(0));
    idle(&mut w, 2 * dwell());
    // (The yard's own course mends a fighter in its way; the fire does not.)
    assert_eq!(w.rested(0), None);
    assert_eq!(w.players[0].rest, 0);
}

#[test]
fn same_inputs_same_hashes_and_a_save_mid_dwell_equals_a_run_through() {
    let run = |cut: Option<u32>| {
        let mut w = camp_of(Class::Champion, 1);
        by_fire(&mut w, 0);
        let mut saved = None;
        for f in 0..dwell() + 20 {
            if Some(f) == cut {
                saved = Some(w.clone());
            }
            w.advance([Input::default(); 2]);
        }
        (w, saved)
    };
    let (a, _) = run(None);
    let (b, saved) = run(Some(dwell() / 2));
    assert_eq!(a.state_checksum(), b.state_checksum());
    // Restore mid-dwell and finish: the same world.
    let mut c = saved.expect("saved");
    assert!(c.players[0].rest > 0 && c.players[0].rest < tuning::rest_dwell());
    for _ in dwell() / 2..dwell() + 20 {
        c.advance([Input::default(); 2]);
    }
    assert_eq!(a.state_checksum(), c.state_checksum());
    // And the counters are in the hash: the same world with one off differs.
    let mut d = b.clone();
    d.players[0].rested = d.players[0].rested.wrapping_add(1);
    assert_ne!(a.state_checksum(), d.state_checksum());
}

#[test]
fn a_world_that_never_rests_hashes_as_it_did() {
    // Nothing set: the counters add nothing to the hash.
    let w = camp_of(Class::Champion, 1);
    let mut x = w.clone();
    x.players[0].rest = 0;
    x.players[0].rested = 0;
    x.players[0].bruised = 0;
    assert_eq!(w.state_checksum(), x.state_checksum());
}

#[test]
fn the_hurt_start_by_the_fire_rests_and_survives_its_line() {
    let s = sim::harrow::start::recruit_hurt_by_fire_start();
    let back = sim::replay::Start::parse(&s.to_line()).expect("parses");
    assert_eq!(back, s, "{}", s.to_line());
    let mut w = back.world();
    assert_eq!(w.players[0].class, Class::Recruit);
    assert!(hurt(&w));
    // It lands, settles and rests on its own.
    idle(&mut w, 40 + dwell());
    assert!(!hurt(&w));
    assert!(w.rested(0).is_some() || w.players[0].rest == u8::MAX);
}
