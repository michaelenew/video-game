//! **A chase ends** (`sim::pursuit`, the blind walks of 2026-12-17): a
//! creature gives up when the quarry is too far from its home, when the chase
//! has gone on too long without landing a blow, or when it has been out of its
//! senses too long; and for a while after, it cannot begin another. The same
//! rule for the hand-written Brackenmaw and for a bred creature. Printed with
//! `cargo test --release -p sim --test chase_ends -- --nocapture`.

use sim::arena::ArenaId;
use sim::replay::Start;
use sim::species::brackenmaw::{self, Knob};
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3, World};

fn unwatched() -> World {
    let mut w = Start {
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
    .world();
    w.meadow = sim::meadow::Link::OFF;
    sim::underfall::stock_whole(&mut w);
    w
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn hunter(w: &World) -> sim::monster::Monster {
    w.monsters[0].expect("the hunter")
}

fn knob(k: Knob) -> i32 {
    brackenmaw::SPECIES.own_raw(k as usize)
}

fn met(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn ground(w: &World, x: f32, z: f32) -> V3 {
    let (x, z) = (
        Fx::from_int(x.round() as i32),
        Fx::from_int(z.round() as i32),
    );
    V3::new(
        x,
        w.terrain().ground_under(V3::new(x, Fx::from_int(100), z)),
        z,
    )
}

fn den() -> V3 {
    let (hx, hz) = sim::underfall::HERD_HOME;
    let (dx, dz) = sim::underfall::DEN;
    V3::new(Fx::from_int(hx + dx), Fx::ZERO, Fx::from_int(hz + dz))
}

/// The shore with the hunter awake on a fighter `near` metres west of it who
/// cannot be hurt, the first take called off.
fn awake(near: f32) -> World {
    let mut w = unwatched();
    w.advance(idle());
    w.advance(idle());
    brackenmaw::call_off(w.monsters[0].as_mut().unwrap(), 60000);
    let at = hunter(&w).pos;
    w.players[0].pos = ground(&w, met(at.x) - near, met(at.z));
    w.players[0].health = 10_000_000;
    for _ in 0..4 {
        w.advance(idle());
    }
    assert!(!brackenmaw::at_its_loop(&hunter(&w)), "it is awake");
    w
}

fn flat(a: V3, b: V3) -> f32 {
    met(sim::math::wide_flat_dist(a, b))
}

/// **An unhurt hunter after a fighter who keeps running gives up within its
/// stamina, and goes back to its loop**: the fighter stays `lead` metres ahead
/// of it, round the den (so the leash is not what ends it), in plain sight.
#[test]
fn an_unhurt_brackenmaw_after_a_fighter_who_keeps_running_gives_up_within_its_stamina() {
    let stamina = knob(Knob::Stamina) as u32;
    let mut w = awake(10.0);
    let mut gave_up = None;
    let mut blows = 0;
    for f in 0..stamina + 600 {
        let h = hunter(&w);
        // Ahead of it on the circle round the den.
        let out = h.pos.sub(den());
        let (ox, oz) = (met(out.x), met(out.z));
        let len = (ox * ox + oz * oz).sqrt().max(1.0);
        let (tx, tz) = (-oz / len, ox / len);
        w.players[0].pos = ground(&w, met(h.pos.x) + tx * 26.0, met(h.pos.z) + tz * 26.0);
        w.players[0].health = 10_000_000;
        w.advance(idle());
        let m = hunter(&w);
        if matches!(m.doing, sim::monster::Doing::Active { .. }) {
            blows += 1;
        }
        if brackenmaw::at_its_loop(&m) {
            gave_up = Some((f, flat(m.pos, den())));
            break;
        }
    }
    let (f, away) = gave_up.expect("it chased for ever");
    println!(
        "gave up after {f} frames (stamina {stamina}), {away:.0} m from its den, {blows} frames of blows"
    );
    assert!(
        f <= stamina + 120,
        "gave up after {f}, stamina is {stamina}"
    );
    assert!(
        away < met(Fx::from_raw(knob(Knob::Leash))),
        "it was the leash, not the stamina: {away:.0} m"
    );
    assert!(hunter(&w).pursuit.cooling(), "no cool-down");
}

/// **The ceiling no blow lifts**: the same run, but a blow lands every frame
/// (the stamina clock is refreshed each time), and it still gives up at the
/// ceiling.
#[test]
fn a_brackenmaw_that_keeps_landing_blows_still_gives_up_at_its_ceiling() {
    let ceiling = knob(Knob::Ceiling) as u32;
    let mut w = awake(10.0);
    let mut gave_up = None;
    for f in 0..ceiling + 600 {
        let h = hunter(&w);
        let out = h.pos.sub(den());
        let (ox, oz) = (met(out.x), met(out.z));
        let len = (ox * ox + oz * oz).sqrt().max(1.0);
        let (tx, tz) = (-oz / len, ox / len);
        w.players[0].pos = ground(&w, met(h.pos.x) + tx * 26.0, met(h.pos.z) + tz * 26.0);
        w.players[0].health = 10_000_000;
        w.monsters[0].as_mut().unwrap().pursuit.landed();
        w.advance(idle());
        let m = hunter(&w);
        if brackenmaw::at_its_loop(&m) {
            gave_up = Some(f);
            break;
        }
    }
    let f = gave_up.expect("it chased for ever");
    println!("gave up after {f} frames (ceiling {ceiling})");
    assert!(f <= ceiling + 120, "gave up after {f}, ceiling {ceiling}");
    assert!(hunter(&w).pursuit.cooling(), "no cool-down");
}

/// The rule itself, for a bred creature's terms: landing a blow every frame
/// buys the stamina but never the ceiling, and an unhurt chase ends at its
/// stamina.
#[test]
fn a_bred_chase_ends_at_its_ceiling_landing_or_not() {
    use sim::pursuit::{Pursuit, Why};
    let t = sim::tuning::bred_pursuit();
    let run = |landing: bool| {
        let mut p = Pursuit::NONE;
        p.begin();
        for f in 1..100_000 {
            if landing {
                p.landed();
            }
            p.sensed();
            if let Some(why) = p.step(&t, false) {
                assert!(p.cooling() && !p.chasing());
                return (f, why);
            }
        }
        panic!("never gave up");
    };
    let (f, why) = run(true);
    assert_eq!(why, Why::Ceiling);
    assert!(f <= t.ceiling + 1, "{f} vs {}", t.ceiling);
    let (f, why) = run(false);
    assert_eq!(why, Why::TooLong);
    assert!(f <= t.stamina + 1);
}

/// Somewhere on foot the hunter cannot see: the nearest ground, from 20 m out
/// to 50, level with it, that a trial run says the hunter does not sense from
/// where it stands, nor where it goes to look (the fighter's last place).
/// Asked of the game itself, not of a copy of its sight: a trial of the world
/// with the fighter put there, four seconds, and was the fighter sensed?
fn cover(w: &World) -> Option<(V3, f32)> {
    let h0 = hunter(w).pos;
    let mut best: Option<(V3, f32)> = None;
    for r in [20.0f32, 30.0, 40.0, 50.0, 60.0] {
        for k in 0..36 {
            let a = k as f32 * 10.0 * std::f32::consts::PI / 180.0;
            let at = ground(w, met(h0.x) + r * a.cos(), met(h0.z) + r * a.sin());
            if (at.y.raw() - h0.y.raw()).abs() > Fx::from_int(2).raw()
                || !sim::aim::standable(at, &w.terrain())
                || best.is_some_and(|(_, d)| d <= r)
            {
                continue;
            }
            let mut trial = w.clone();
            for _ in 0..240 {
                trial.players[0].pos = at;
                trial.advance(idle());
            }
            let u = hunter(&trial).pursuit.unseen;
            if u >= 220 {
                best = Some((at, r));
            }
        }
    }
    best
}

/// **A fighter who breaks line of sight behind cover is lost within its
/// memory** -- the Novice's way out, open on the Underfall's shore: stand where
/// something solid is between, and stay there. The hunter had the fighter in
/// plain sight, goes to where it last saw them, and finds nobody; at
/// [`Knob::Memory`] it gives up, unhurt, and goes back to its loop.
#[test]
fn a_fighter_who_breaks_line_of_sight_behind_cover_is_lost_within_its_memory() {
    let memory = knob(Knob::Memory) as u32;
    let mut w = awake(12.0);
    let seen_at = w.players[0].pos;
    let (q, away) =
        cover(&w).expect("no cover on the shore: a Novice has no way to break a chase by sight");
    println!(
        "cover {away:.0} m from the hunter, at {:.0},{:.0}",
        met(q.x),
        met(q.z)
    );
    w.players[0].pos = q;
    let mut lost = None;
    for f in 0..memory + 400 {
        w.players[0].pos = q;
        w.players[0].health = 10_000_000;
        w.advance(idle());
        let m = hunter(&w);
        if f % 60 == 7 && false {
            println!(
                "{f}: {:?} d {:.0} pos {:.0},{:.0} seen {:.0},{:.0} P0 {:.0},{:.0} Q {:.0},{:.0}",
                m.pursuit,
                flat(m.pos, q),
                met(m.pos.x),
                met(m.pos.z),
                met(m.brain.seen.x),
                met(m.brain.seen.z),
                met(seen_at.x),
                met(seen_at.z),
                met(q.x),
                met(q.z)
            );
        }
        assert!(m.health == m.sp().health(), "it was hurt");
        if brackenmaw::at_its_loop(&m) {
            lost = Some(f);
            break;
        }
    }
    let f = lost.expect("it never lost the fighter behind cover");
    println!("lost after {f} frames (memory {memory})");
    assert!(
        f + 20 >= memory && f <= memory + 120,
        "lost after {f}, memory {memory}"
    );
    assert!(hunter(&w).pursuit.cooling());
}

/// **After giving up there is no re-acquire inside the cool-down**: a fighter
/// who stands where the hunter can see them, and in the distance that woke it,
/// is nothing to it until the cool-down is over -- and then the hunt is on
/// again.
#[test]
fn after_giving_up_it_does_not_find_the_fighter_again_inside_the_cool_down() {
    let cool = knob(Knob::Cooldown) as u32;
    let mut w = awake(12.0);
    // It gives up (called, as the rule would have: the clock run out).
    let mut rounds = 0;
    while !hunter(&w).pursuit.cooling() && rounds < 5000 {
        // Squeeze the stamina: run its chase clock out the way the rule does.
        let m = w.monsters[0].as_mut().unwrap();
        m.pursuit.chase = knob(Knob::Stamina) as u16;
        w.players[0].health = 10_000_000;
        w.advance(idle());
        rounds += 1;
    }
    assert!(hunter(&w).pursuit.cooling(), "it never gave up");
    assert!(brackenmaw::at_its_loop(&hunter(&w)));
    // The fighter stays 8 m off it, in plain sight, wherever it goes: well
    // inside the distance that woke it.
    let mut woke_at = None;
    for f in 0..cool + 600 {
        let at = hunter(&w).pos;
        w.players[0].pos = ground(&w, met(at.x) - 8.0, met(at.z));
        w.players[0].health = 10_000_000;
        w.advance(idle());
        if !brackenmaw::at_its_loop(&hunter(&w)) {
            woke_at = Some(f);
            break;
        }
    }
    let f = woke_at.expect("it never took up the hunt again");
    println!("took it up again after {f} frames (cool-down {cool})");
    assert!(
        f + 5 >= cool,
        "re-acquired after {f}, inside the cool-down of {cool}"
    );
}

/// **A scratch is not a wound**: giving a chase up at a point under its full
/// health, it goes back to its loop as an unhurt one does; badly hurt, it
/// limps home.
#[test]
fn a_scratch_does_not_send_it_limping_home() {
    for (share, limps) in [(99, false), (50, true)] {
        let mut w = awake(12.0);
        let m = w.monsters[0].as_mut().unwrap();
        m.health = m.sp().health() * share / 100;
        for _ in 0..5000 {
            let m = w.monsters[0].as_mut().unwrap();
            m.pursuit.chase = knob(Knob::Stamina) as u16;
            w.players[0].health = 10_000_000;
            w.advance(idle());
            if hunter(&w).pursuit.cooling() {
                break;
            }
        }
        assert!(hunter(&w).pursuit.cooling(), "it never gave up");
        let home = brackenmaw::take_phase(&hunter(&w)) == brackenmaw::TakePhase::Home;
        assert_eq!(home, limps, "at {share}% of its health");
    }
}

/// **It stirs for somebody beside it**: resting at its den in the cool-down
/// of a chase it gave up, a fighter eight metres off is let be, and one who
/// comes and stands by it is not.
#[test]
fn resting_it_stirs_for_a_fighter_beside_it() {
    let mut w = awake(12.0);
    let line = knob(Knob::BreakOff);
    let m = w.monsters[0].as_mut().unwrap();
    m.health = m.sp().health() * (line - 5) / 100;
    let far = w.players[0].pos;
    for _ in 0..6000 {
        w.players[0].pos = far;
        w.players[0].health = 10_000_000;
        w.advance(idle());
        if brackenmaw::resting(&hunter(&w)) {
            break;
        }
    }
    assert!(brackenmaw::resting(&hunter(&w)), "it got home and rests");
    let mut beside = |off: f32| {
        for _ in 0..120 {
            w.monsters[0].as_mut().unwrap().pursuit.cool = 600;
            let at = hunter(&w).pos;
            w.players[0].pos = ground(&w, met(at.x) - off, met(at.z));
            w.players[0].health = 10_000_000;
            w.advance(idle());
            if !brackenmaw::at_its_loop(&hunter(&w)) {
                return true;
            }
        }
        false
    };
    assert!(!beside(8.0), "eight metres off, it has given up on them");
    assert!(beside(2.5), "beside it, it does not stir");
}

// ---------------------------------------------------------------------------
// The same rule, for a bred creature
// ---------------------------------------------------------------------------

use sim::breed::world::{self as bred_world, Live};

/// The kind these fight: a hunter of the table that sees in the dark and
/// has no hearing and no scent, so what a fighter does about being seen is
/// what decides whether it keeps the fighter. Row 14 of the magic round's
/// table, huge/hunt/charge, sees in the dark, a frill, drawn to light. The
/// table was rebaked and every row moved, and of the hunters it was the one
/// that sees and does little else and keeps up a chase (a hunter that rolls
/// into a ball, or one with a stone's weight, fails the cool-down test: a
/// charge that does not turn back); the next rebake moves it again, and
/// `the_hunter_is_the_body_these_tests_say` says what to look for.
const HUNTER: usize = 14;

/// The kind these tests fight is what the comment above says it is: a
/// hunter, large, that sees in the dark and has no hearing and no scent.
#[test]
fn the_hunter_is_the_body_these_tests_say() {
    let g = &sim::breed::bred::TABLE[HUNTER].genome;
    let s = &g.mind.senses;
    assert!(g.mind.hunts() && g.mind.fear == sim::breed::Fear::Fight);
    assert!(s.eyes == sim::breed::Eyes::Sharp && s.dark);
    assert!(!s.hearing && !s.smell);
    assert!(sim::breed::habitat::Band::of(g) >= sim::breed::habitat::Band::Large);
    assert_eq!(g.organ.primary(), sim::breed::School::None);
}

fn bred(w: &World) -> Live {
    w.bred.live[w.bred.slot_of(HUNTER).expect("the hunter is awake")]
}

fn bred_home(w: &World) -> V3 {
    let h = bred_world::home_in(HUNTER, w.map_origin(), &w.terrain());
    V3::new(h.x, Fx::ZERO, h.z)
}

/// A bred hunter awake with a fighter `standoff` metres out from its home.
fn bred_awake(standoff: i32) -> World {
    let mut w = World::bred_hunt([Class::Champion; 1], HUNTER, standoff);
    w.players[0].health = 10_000_000;
    for _ in 0..30 {
        w.advance(idle());
    }
    assert!(bred(&w).alive());
    w
}

fn at(w: &World, x: Fx, z: Fx) -> V3 {
    V3::new(
        x,
        w.terrain().floor_below(V3::new(x, Fx::from_int(130), z)),
        z,
    )
}

/// **A bred hunter after a fighter who keeps running gives up within its
/// stamina and goes home**: the fighter stays well ahead of it, round its
/// home, in plain sight.
#[test]
fn a_bred_hunter_after_a_fighter_who_keeps_running_gives_up_within_its_stamina_and_goes_home() {
    let stamina = sim::tuning::bred_pursuit().stamina as u32;
    let mut w = bred_awake(14);
    let home = bred_home(&w);
    let start = bred(&w).facing();
    let mut gave_up = None;
    let mut last_blow = 0;
    let mut began = None;
    for f in 0..stamina + 1500 {
        let l = bred(&w);
        // A 14 m circle in 15 seconds, visible and moving even when the
        // hunter plants to spit. Its own tangent vanishes at the den.
        let bearing = start.add(Fx::ratio(f as i32, 15 * sim::TICK_HZ as i32));
        let ahead = home.add(V3::from_turns(bearing).scale(Fx::from_int(14)));
        w.players[0].pos = at(&w, ahead.x, ahead.z);
        w.players[0].health = 10_000_000;
        w.advance(idle());
        if w.players[0].health < 10_000_000 {
            last_blow = f;
        }
        if began.is_none() && bred(&w).brain.pursuit.chasing() {
            began = Some(f);
        }
        if bred(&w).brain.pursuit.cooling() {
            assert_eq!(
                u32::from(l.brain.pursuit.chase),
                stamina,
                "gave up for another reason at {f}"
            );
            gave_up = Some(f);
            break;
        }
    }
    let f = gave_up.expect("it chased for ever");
    println!(
        "a bred hunter gave up after {f} frames (stamina {stamina}, its last blow at {last_blow})"
    );
    assert!(
        f <= last_blow.max(began.unwrap_or(0)) + stamina + 120,
        "gave up after {f}, it began at {began:?}, its last blow was at {last_blow} and stamina is {stamina}"
    );
    // And it goes home, whatever the fighter does.
    let reach = met(sim::tuning::breed_home_reach()) + 3.0;
    let mut home_at = None;
    for g in 0..1800u32 {
        let l = bred(&w);
        w.players[0].pos = at(&w, l.pos().x.add(Fx::from_int(-8)), l.pos().z);
        w.players[0].health = 10_000_000;
        w.advance(idle());
        if flat(bred(&w).pos(), home) <= reach {
            home_at = Some(g);
            break;
        }
    }
    println!("and was home {home_at:?} frames later");
    assert!(home_at.is_some(), "it did not go home");
}

/// **A fighter who breaks line of sight behind cover is lost within the
/// bred creature's memory**, as for the Brackenmaw: out of its senses for
/// [`sim::tuning::bred_pursuit`]'s memory, it gives up.
#[test]
fn a_fighter_behind_cover_is_lost_by_a_bred_hunter_within_its_memory() {
    let memory = sim::tuning::bred_pursuit().memory as u32;
    let w = bred_awake(12);
    // Where the fighter stands in the open, it does sense them (the control).
    let mut open = w.clone();
    for _ in 0..90 {
        open.advance(idle());
    }
    assert!(
        bred(&open).brain.pursuit.chasing() && bred(&open).brain.pursuit.unseen < 20,
        "it does not sense a fighter in the open: {:?}",
        bred(&open).brain.pursuit
    );
    // Somewhere it cannot see, as a trial run says.
    let h0 = bred(&w).pos();
    let mut spot = None;
    'scan: for r in [10.0f32, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0] {
        for k in 0..72 {
            let a = k as f32 * 5.0 * std::f32::consts::PI / 180.0;
            let x = Fx::from_int((met(h0.x) + r * a.cos()).round() as i32);
            let z = Fx::from_int((met(h0.z) + r * a.sin()).round() as i32);
            let q = at(&w, x, z);
            let mut trial = w.clone();
            let mut hidden = true;
            for f in 0..(sim::tuning::bred_pursuit().memory + 120) {
                trial.players[0].pos = q;
                trial.advance(idle());
                // Cheap first: not sensed in the first second.
                if f == 40 && bred(&trial).brain.pursuit.unseen < 30 {
                    hidden = false;
                    break;
                }
            }
            let l = bred(&trial);
            if hidden && l.brain.pursuit.cooling() {
                spot = Some((q, r));
                break 'scan;
            }
        }
    }
    let (q, r) = spot.expect("no cover near a bred hunter: nothing breaks a chase by sight");
    println!("cover {r} m from the bred hunter");
    let mut w = w;
    let mut lost = None;
    for f in 0..memory + 400 {
        w.players[0].pos = q;
        w.players[0].health = 10_000_000;
        w.advance(idle());
        if bred(&w).brain.pursuit.cooling() {
            lost = Some(f);
            break;
        }
    }
    let f = lost.expect("it never lost the fighter behind cover");
    println!("a bred hunter lost the fighter after {f} frames (memory {memory})");
    assert!(
        f + 10 >= memory && f <= memory + 60,
        "lost after {f}, memory {memory}"
    );
}

/// **After giving up a bred hunter does not find the fighter again inside the
/// cool-down**: the fighter stands where it can see them, and it does not
/// strike or chase until the cool-down is over -- and then it does.
#[test]
fn after_giving_up_a_bred_hunter_does_not_find_the_fighter_again_inside_the_cool_down() {
    let t = sim::tuning::bred_pursuit();
    let mut w = bred_awake(14);
    // Run its clock out, the way the rule does.
    let mut rounds = 0;
    while !bred(&w).brain.pursuit.cooling() && rounds < 100 {
        let slot = w.bred.slot_of(HUNTER).unwrap();
        w.bred.live[slot].brain.pursuit.chase = t.stamina as u16;
        w.players[0].health = 10_000_000;
        w.advance(idle());
        rounds += 1;
    }
    assert!(bred(&w).brain.pursuit.cooling(), "it never gave up");
    let mut struck_at = None;
    for f in 0..t.cooldown as u32 + 600 {
        let l = bred(&w);
        // Three metres ahead, whichever way it turns on the way home.
        // This hunter cannot hear or smell a fighter behind it.
        let ahead = l
            .pos()
            .add(V3::from_turns(l.facing()).scale(Fx::from_int(3)));
        w.players[0].pos = at(&w, ahead.x, ahead.z);
        w.players[0].health = 10_000_000;
        w.advance(idle());
        if f + 1 < t.cooldown as u32 {
            assert!(!bred(&w).brain.pursuit.chasing(), "chasing again at {f}");
        }
        // A blow it had in hand when it gave up is let finish.
        if f > 120 && bred(&w).act == 3 {
            struck_at = Some(f);
            break;
        }
    }
    let f = struck_at.expect("it never took up the fight again");
    println!(
        "a bred hunter struck again after {f} frames (cool-down {})",
        t.cooldown
    );
    assert!(
        f as i32 + 70 >= t.cooldown,
        "struck after {f}, inside the cool-down of {}",
        t.cooldown
    );
}

// ---------------------------------------------------------------------------
// The rule itself
// ---------------------------------------------------------------------------

use sim::pursuit::{Pursuit, Terms, Why};

const TERMS: Terms = Terms {
    leash: Fx::from_int(50),
    stamina: 100,
    memory: 30,
    cooldown: 200,
    ceiling: 1000,
};

/// Run frames until it gives up, `sensing` every frame or not.
fn run(p: &mut Pursuit, sensing: bool, far: bool, most: u32) -> Option<(u32, Why)> {
    for f in 1..=most {
        if sensing {
            p.sensed();
        }
        if let Some(why) = p.step(&TERMS, far) {
            return Some((f, why));
        }
    }
    None
}

#[test]
fn the_three_ways_a_chase_ends() {
    // Too long: seeing the quarry every frame does not keep it going.
    let mut p = Pursuit::NONE;
    p.begin();
    assert_eq!(run(&mut p, true, false, 1000), Some((100, Why::TooLong)));
    // Senses lost: out of its senses past its memory.
    let mut p = Pursuit::NONE;
    p.begin();
    assert_eq!(run(&mut p, false, false, 1000), Some((31, Why::SensesLost)));
    // Too far: at once.
    let mut p = Pursuit::NONE;
    p.begin();
    assert_eq!(run(&mut p, true, true, 1000), Some((1, Why::TooFar)));
    // The leash is measured from home, for the quarry and for it.
    let home = V3::ZERO;
    let at = |x: i32| V3::new(Fx::from_int(x), Fx::ZERO, Fx::ZERO);
    assert!(!Pursuit::beyond_leash(&TERMS, home, at(40), at(49)));
    assert!(Pursuit::beyond_leash(&TERMS, home, at(40), at(51)));
    assert!(Pursuit::beyond_leash(&TERMS, home, at(51), at(40)));
}

#[test]
fn only_a_landed_blow_gives_a_chase_more_time() {
    let mut p = Pursuit::NONE;
    p.begin();
    // Ninety-nine frames, a blow, ninety-nine more: still going.
    assert_eq!(run(&mut p, true, false, 99), None);
    p.landed();
    assert_eq!(run(&mut p, true, false, 99), None);
    assert!(p.chasing());
    // Without one it is over the next frame.
    assert_eq!(run(&mut p, true, false, 5), Some((1, Why::TooLong)));
}

#[test]
fn after_giving_up_nothing_begins_for_the_cool_down() {
    let mut p = Pursuit::NONE;
    p.begin();
    run(&mut p, false, false, 1000).expect("gave up");
    assert!(p.cooling() && !p.chasing());
    // Begin does nothing while it cools, for exactly the cool-down.
    for _ in 0..TERMS.cooldown {
        p.begin();
        assert!(!p.chasing(), "it began a chase while cooling");
        p.step(&TERMS, false);
    }
    assert!(!p.cooling());
    p.begin();
    assert!(p.chasing(), "a new chase may begin after");
}

// ---------------------------------------------------------------------------
// Every blow has a tell a person can answer
// ---------------------------------------------------------------------------

/// **Every Brackenmaw and Lakestilt blow has a tell of at least a human
/// reaction** (monster-design M1): the haunch swing and the jab the blind
/// walks called "from nowhere" are 28 and 36 frames, announced before they
/// land. What was missing was the report (`play`'s hit text named a striker
/// only from sounds), not the tell.
#[test]
fn every_brackenmaw_and_lakestilt_blow_has_a_tell_of_a_human_reaction() {
    use sim::species::SpeciesId;
    use sim::tuning::HUMAN_REACTION_FRAMES;
    for id in [SpeciesId::BRACKENMAW, SpeciesId::LAKESTILTS] {
        let sp = id.get();
        let mut hurting = 0;
        for (i, decl) in sp.moves.iter().enumerate() {
            let a = sp.attack(i as u8);
            if a.damage <= 0 {
                continue;
            }
            hurting += 1;
            assert!(
                a.startup >= HUMAN_REACTION_FRAMES,
                "{}'s {} hurts with a tell of {} frames (a reaction is {HUMAN_REACTION_FRAMES})",
                sp.name,
                decl.name,
                a.startup
            );
        }
        assert!(hurting >= 3, "{} has blows", sp.name);
    }
}
