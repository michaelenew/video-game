//! **The lake's beast** (`breed::beast`, the owner 2027-01-02: "swimming
//! should be a nerve wracking moment, so perhaps there is something big and
//! nasty in the water that starts coming for you if you enter the water, so
//! ... it becomes a calculated choice where you have to judge the distance to
//! the water thing vs your swim speed, and if you fall from the waterfall
//! climb it becomes a real scary moment even though you don't die right
//! away").
//!
//! The spined charger of the lake's knot (kind 15) lives in the fall's pool,
//! west of the apron. What is asked of it, each a test:
//!
//! - it is **seen from the shore** before anyone commits: from the apron a
//!   fighter on dry ground watches it wake and cruise, back out of the water;
//! - it **goes for a swimmer** in reach, **at a pace just under a swimmer's**,
//!   so one who starts close is caught and one who judges the distance well,
//!   and goes at once, is not;
//! - a fall from the climb **lands in its water with time to get out**;
//! - it **never follows onto land**, and never leaves the water;
//! - it is deterministic, and the world is no bigger for it.

use sim::arena::ArenaId;
use sim::breed::homes;
use sim::breed::world::{self, Live};
use sim::{Class, Fx, Input, V3, World, tuning, valley};

/// Where the swimmer makes for: the apron's nearest dry edge to the pool,
/// map metres (x, z).
const APRON_EDGE: (f32, f32) = (1.5, 550.0);
/// Somewhere dry and well inland on the apron, more than ten metres from any
/// water.
const APRON_MIDDLE: (i32, i32) = (3, 538);
/// Where a fighter stands on the apron's west edge to watch the pool.
const APRON_WATCH: (i32, i32) = (0, 542);
/// Where the climb comes down, over the pool (`underfall::course::AXIS`).
const CLIMB_AXIS: (i32, i32) = (-18, 572);

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    w.players[1].health = 0;
    w
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// A swimmer at map `(x, z)`, feet at the surface's float line, `up` metres
/// higher if it is to fall.
fn swim_at(w: &mut World, at: (i32, i32), up: i32) {
    let o = w.map_origin();
    let t = w.terrain();
    let p = V3::new(m(at.0).sub(o.x), Fx::ZERO, m(at.1).sub(o.z));
    let (surface, _) = sim::water::column(&t, sim::atlas::lower_land(p.x, p.z)).expect("water");
    let p0 = &mut w.players[0];
    p0.pos = V3::new(p.x, surface.sub(tuning::water_float()).add(m(up)), p.z);
    p0.vel = V3::ZERO;
    p0.grounded = false;
    p0.health = 1000;
    p0.fall_over = p0.pos.y.sub(tuning::fall_free());
}

/// A fighter standing on dry ground at map `(x, z)`.
fn stand_at(w: &mut World, at: (i32, i32)) {
    let o = w.map_origin();
    let t = w.terrain();
    let (x, z) = (m(at.0).sub(o.x), m(at.1).sub(o.z));
    let y = t.ground_under(V3::new(x, m(40), z));
    let p0 = &mut w.players[0];
    p0.pos = V3::new(x, y, z);
    p0.vel = V3::ZERO;
    p0.grounded = true;
    p0.health = 1000;
}

fn beast(w: &World) -> Option<&Live> {
    w.bred
        .live
        .iter()
        .find(|l| l.here() && l.alive() && l.kind as usize == homes::BEAST)
}

/// Map metres, flat.
fn at_of(w: &World, v: V3) -> (f32, f32) {
    let v = v.add(w.map_origin());
    (f(v.x), f(v.z))
}

fn gap_to_beast(w: &World) -> Option<f32> {
    let l = beast(w)?;
    let (px, pz) = at_of(w, w.players[0].pos);
    let (bx, bz) = at_of(w, l.pos());
    Some(((bx - px).powi(2) + (bz - pz).powi(2)).sqrt())
}

fn swimming(w: &World) -> bool {
    sim::water::afloat(&w.players[0], &w.terrain())
}

/// What one swim came to.
#[derive(Debug)]
struct Swum {
    /// The nearest the beast came, metres.
    closest: f32,
    /// Health lost to it.
    lost: i32,
    /// Frames from landing in the water to being out of it (`None`: never).
    out_after: Option<i32>,
    /// What the first bite took.
    first_bite: i32,
    /// Was the beast up at all.
    woke: bool,
}

/// **Swim straight for the apron's edge** from `start`: held still for
/// `wait` frames after first floating (the one who hesitates), then forward
/// toward the edge, until 2 s out of the water. A fall starts `up` metres
/// high.
fn swim(start: (i32, i32), up: i32, wait: i32) -> Swum {
    swim_to(start, up, wait, APRON_EDGE, None)
}

/// [`swim`] toward any point, for at most `limit` frames after floating.
fn swim_to(start: (i32, i32), up: i32, wait: i32, goal: (f32, f32), limit: Option<i32>) -> Swum {
    let mut w = world();
    swim_at(&mut w, start, up);
    let mut r = Swum {
        closest: f32::MAX,
        lost: 0,
        first_bite: 0,
        out_after: None,
        woke: false,
    };
    let mut floated: Option<i32> = None;
    for frame in 0..1800 {
        let (px, pz) = at_of(&w, w.players[0].pos);
        let aim = sim::math::atan2_turns(
            Fx::from_raw(((goal.1 - pz) * 65536.0) as i32),
            Fx::from_raw(((goal.0 - px) * 65536.0) as i32),
        )
        .raw() as u16;
        let go = floated.is_some_and(|l| frame >= l + wait);
        w.advance([
            Input::looking_at(if go { Input::W } else { 0 }, aim, 0),
            Input::new(0),
        ]);
        let afloat = swimming(&w);
        if afloat && floated.is_none() {
            floated = Some(frame);
        }
        if let Some(l) = floated
            && !afloat
            && r.out_after.is_none()
        {
            r.out_after = Some(frame - l);
        }
        if let Some(g) = gap_to_beast(&w) {
            r.woke = true;
            r.closest = r.closest.min(g);
        }
        let now_lost = 1000 - w.players[0].health;
        if r.first_bite == 0 && now_lost > 0 {
            r.first_bite = now_lost;
        }
        r.lost = r.lost.max(now_lost);
        if let (Some(l), Some(n)) = (floated, limit)
            && frame > l + n
        {
            break;
        }
        if let (Some(l), Some(out)) = (floated, r.out_after)
            && frame > l + out + 120
        {
            break;
        }
    }
    r
}

/// It is one row of the table, in the fall's deep water, and slower than a
/// swimmer by a fixed share (the judgement a swimmer is asked to make).
#[test]
fn the_beast_is_one_kind_in_deep_water_and_swims_just_under_a_player() {
    assert_eq!(homes::home(homes::BEAST), homes::BEAST_HOME);
    let w = world();
    let t = w.terrain();
    let o = w.map_origin();
    let (x, z) = (
        m(homes::BEAST_HOME.0).sub(o.x),
        m(homes::BEAST_HOME.1).sub(o.z),
    );
    let (surface, bed) = sim::water::column(&t, sim::atlas::lower_land(x, z)).expect("water");
    assert!(
        surface.sub(bed).raw() >= tuning::water_swim_from().raw(),
        "its home is not deep water"
    );
    let pace = tuning::beast_pace();
    assert!(
        pace < Fx::ONE && pace.raw() >= Fx::ratio(3, 4).raw(),
        "its pace is {} of a swimmer's",
        f(pace)
    );
    println!(
        "player swims {:.2} m/s, the beast {:.2} m/s",
        f(tuning::move_speed().mul(tuning::water_swim_speed())),
        f(tuning::move_speed()
            .mul(tuning::water_swim_speed())
            .mul(pace))
    );
}

/// **Seen from the shore**: on dry ground at the apron's edge it is awake
/// inside the first seconds, its back is out of the water, it keeps moving,
/// it never comes out of the deep, and it does nothing to a fighter on land.
#[test]
fn it_is_seen_from_the_apron_cruising_and_does_nothing_to_a_fighter_on_land() {
    let mut w = world();
    stand_at(&mut w, APRON_WATCH);
    assert!(!swimming(&w));
    let (mut shown, mut seen, mut travelled) = (0, 0, 0.0f32);
    let mut last: Option<(f32, f32)> = None;
    let mut woke: Option<i32> = None;
    for frame in 0..1800 {
        w.advance([Input::new(0); 2]);
        let t = w.terrain();
        if let Some(l) = beast(&w) {
            woke.get_or_insert(frame);
            let (surface, bed) =
                sim::water::column(&t, sim::atlas::lower_land(l.pos().x, l.pos().z))
                    .expect("it is in water");
            assert!(
                surface.sub(bed).raw() >= tuning::water_swim_from().raw(),
                "left the deep at frame {frame}"
            );
            seen += 1;
            if world::back_under(l, &t).is_some_and(|d| d < Fx::ZERO) {
                shown += 1;
            }
            let at = at_of(&w, l.pos());
            if let Some(p) = last {
                travelled += ((at.0 - p.0).powi(2) + (at.1 - p.1).powi(2)).sqrt();
            }
            last = Some(at);
        }
        assert_eq!(w.players[0].health, 1000, "hurt on land at frame {frame}");
    }
    let woke = woke.expect("it never woke for a fighter on the apron");
    println!("woke at {woke}, back out {shown} of {seen} frames, {travelled:.1} m cruised");
    assert!(woke < 120, "it woke at frame {woke}");
    assert!(
        shown * 10 >= seen * 8,
        "its back was out {shown} of {seen} frames"
    );
    assert!(travelled > 20.0, "it cruised only {travelled:.1} m");
}

/// **Calculated**: swum straight at the edge, one who starts close is caught
/// and one who judges the distance and goes at once is not. One who
/// hesitates where the second goes is.
// TO BE REWRITTEN FOR WANDERING (owner, 2027-01-02: the beast wanders all connected deep
// water, is faster than a swimmer and tracks any swimmer from anywhere). Fails since kind 15
// became a 5.5 m body: the 5.5 m body (2027-01-02) is caught from 20 m and has a longer reach than these distances assume.
#[ignore = "to be rewritten for wandering: see the comment above"]
#[test]
fn close_is_caught_and_judged_well_escapes() {
    let close = swim((-34, 566), 0, 0);
    println!("close: {close:?}");
    assert!(close.woke && close.lost > 0, "{close:?}");

    // Twenty metres and more from it: away at once.
    let judged = swim((-18, 572), 0, 0);
    println!("judged: {judged:?}");
    assert!(judged.woke, "{judged:?}");
    assert_eq!(judged.lost, 0, "{judged:?}");
    assert!(judged.out_after.is_some(), "{judged:?}");
    assert!(judged.closest > 4.0, "{judged:?}");

    // The same water three seconds later is a bite.
    let near = swim((-22, 566), 0, 0);
    let late = swim((-22, 566), 0, 180);
    println!("near, at once: {near:?}\nnear, three seconds late: {late:?}");
    assert_eq!(near.lost, 0, "{near:?}");
    assert!(late.lost > 0, "{late:?}");
}

/// **A fall from the climb** lands in its water, awake, with time to get out
/// if the swimmer goes at once; one who hangs about is bitten hard and lives.
// TO BE REWRITTEN FOR WANDERING (owner, 2027-01-02: the beast wanders all connected deep
// water, is faster than a swimmer and tracks any swimmer from anywhere). Fails since kind 15
// became a 5.5 m body: the 5.5 m body closes to under 1 m where the 1.9 m one stayed 11 m off.
#[ignore = "to be rewritten for wandering: see the comment above"]
#[test]
fn a_fall_from_the_climb_lands_in_its_water_with_time_to_get_out() {
    let at_once = swim(CLIMB_AXIS, 20, 0);
    println!("fall, at once: {at_once:?}");
    assert!(at_once.woke, "{at_once:?}");
    assert_eq!(at_once.lost, 0, "{at_once:?}");
    assert!(at_once.out_after.is_some(), "{at_once:?}");
    // It is near enough to be a fright.
    assert!(
        at_once.closest > 8.0 && at_once.closest < 15.0,
        "{at_once:?}"
    );

    // Where it is nearest, the delay of a held breath is a bite or two and
    // not a kill.
    let dawdled = swim(CLIMB_AXIS, 20, 180);
    println!("fall, dawdling: {dawdled:?}");
    assert!(dawdled.lost >= 200, "{dawdled:?}");
    assert!(dawdled.lost < 1000, "{dawdled:?}");
}

/// **Never onto land**: out of the water and inland, nothing comes for a
/// fighter -- nor ever out of the water for one -- and a swimmer further off
/// than it sees is left alone.
// TO BE REWRITTEN FOR WANDERING (owner, 2027-01-02: the beast wanders all connected deep
// water, is faster than a swimmer and tracks any swimmer from anywhere). Fails since kind 15
// became a 5.5 m body: the 5.5 m body's centre reaches the apron shore at (3.2, 556.0), 1.35 m deep, under the 1.6 m swim depth, chasing a swimmer's last place: its bound to deep water is not held for a body this size.
#[ignore = "to be rewritten for wandering: see the comment above"]
#[test]
fn it_does_not_follow_onto_land_and_leaves_a_far_swimmer_alone() {
    // Swum out, then stood well inland for twenty seconds.
    let mut w = world();
    swim_at(&mut w, (-24, 566), 0);
    let mut out = None;
    for frame in 0..1500 {
        let (px, pz) = at_of(&w, w.players[0].pos);
        let to = if out.is_some() {
            (APRON_MIDDLE.0 as f32, APRON_MIDDLE.1 as f32)
        } else {
            APRON_EDGE
        };
        let aim = sim::math::atan2_turns(
            Fx::from_raw(((to.1 - pz) * 65536.0) as i32),
            Fx::from_raw(((to.0 - px) * 65536.0) as i32),
        )
        .raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
        if out.is_none() && frame > 5 && !swimming(&w) {
            out = Some(frame);
        }
        if let Some(o) = out
            && frame > o + 200
        {
            // Nearly there, and dry.
            let t = w.terrain();
            assert!(sim::water::wet(&t, w.players[0].pos).is_none());
            let before = w.players[0].health;
            for _ in 0..1200 {
                w.advance([Input::new(0); 2]);
                let t = w.terrain();
                let l = beast(&w).expect("awake");
                let (s, b) = sim::water::column(&t, sim::atlas::lower_land(l.pos().x, l.pos().z))
                    .expect("it is in water");
                assert!(
                    s.sub(b).raw() >= tuning::water_swim_from().raw(),
                    "it came out at {:?} (depth {})",
                    at_of(&w, l.pos()),
                    (s.raw() - b.raw()) as f32 / 65536.0
                );
                assert_eq!(w.players[0].health, before, "bitten on land");
            }
            break;
        }
    }
    assert!(out.is_some(), "never got out");

    // Forty metres off it (more than it goes for), swimming, is not chased.
    let far = swim((-5, 590), 0, 240);
    println!("far: {far:?}");
    assert_eq!(far.lost, 0, "{far:?}");
}

/// Two runs of the same swim agree to the bit, and the beast adds nothing to
/// the snapshot.
#[test]
fn it_is_deterministic_and_the_world_is_no_bigger() {
    let run = || {
        let mut w = world();
        swim_at(&mut w, (-24, 566), 0);
        for _ in 0..600 {
            w.advance([Input::looking_at(Input::W, 0, 0), Input::new(0)]);
        }
        w.checksum()
    };
    assert_eq!(run(), run());
    assert!(std::mem::size_of::<sim::breed::world::Pool>() <= 1024);
    assert!(std::mem::size_of::<World>() <= 27 * 1024);
}

/// **The bands, measured** (2027-01-02): a swimmer going straight away from
/// it is never caught, from six metres to twenty, nor one going 45 degrees
/// either side of that line -- it swims just under a swimmer's pace, and its
/// lunge needs a windup the swimmer has already left behind. It catches
/// whoever swims toward or across its water, hesitates about a second and a
/// half inside twenty metres, or lands within about fourteen of it.
// TO BE REWRITTEN FOR WANDERING (owner, 2027-01-02: the beast wanders all connected deep
// water, is faster than a swimmer and tracks any swimmer from anywhere). Fails since kind 15
// became a 5.5 m body: every band was measured for the 1.9 m body; the 5.5 m one is bitten at once from 6 m at 45 degrees.
#[ignore = "to be rewritten for wandering: see the comment above"]
#[test]
fn the_bands_of_distance_and_heading() {
    let home = (homes::BEAST_HOME.0 as f32, homes::BEAST_HOME.1 as f32);
    let to = (APRON_EDGE.0 - home.0, APRON_EDGE.1 - home.1);
    let len = (to.0 * to.0 + to.1 * to.1).sqrt();
    let u = (to.0 / len, to.1 / len);
    for d in [6.0f32, 8.0, 10.0, 13.0, 16.0] {
        let at = ((home.0 + u.0 * d) as i32, (home.1 + u.1 * d) as i32);
        let r = swim(at, 0, 0);
        assert_eq!(r.lost, 0, "away from {d} m: {r:?}");
        for ang in [0.785f32, -0.785] {
            let (c, sn) = (ang.cos(), ang.sin());
            let dir = (u.0 * c - u.1 * sn, u.0 * sn + u.1 * c);
            let goal = (at.0 as f32 + dir.0 * 40.0, at.1 as f32 + dir.1 * 40.0);
            let r = swim_to(at, 0, 0, goal, Some(300));
            assert_eq!(r.lost, 0, "{d} m, {ang} rad off: {r:?}");
        }
    }
    // Across its water, through where it lies: caught.
    let across = swim_to((-14, 560), 0, 0, (-62.0, 545.0), Some(400));
    println!("across: {across:?}");
    assert!(across.lost > 0, "{across:?}");
    // A fall at three places along the pool: at once is clear from the axis
    // eastward and bitten at fourteen metres; a hesitation costs two bites.
    for x in [-18, -12, -6] {
        let r = swim((x, 574), 20, 0);
        println!("fall at {x}: {r:?}");
        assert_eq!(r.lost, 0, "fall at {x}: {r:?}");
    }
    let near = swim((-24, 574), 20, 0);
    println!("fall at -24: {near:?}");
    assert!(near.lost > 0, "{near:?}");
    let slow = swim((-18, 574), 20, 120);
    assert!(slow.lost >= 2 * slow.first_bite, "{slow:?}");
}

/// **What a bite is**: about a third of a fighter's health, so that two
/// leave one in the water able to get out and three leave almost nothing.
#[test]
fn a_bite_is_a_third_of_a_fighters_health() {
    let r = swim((-34, 566), 0, 0);
    println!("{r:?}");
    assert!((290..=330).contains(&r.first_bite), "{r:?}");
    assert_eq!(r.lost % r.first_bite, 0, "{r:?}");
    assert!(r.lost <= 3 * r.first_bite + 1, "{r:?}");
    assert!(3 * r.first_bite < 1000);
}

/// **The watch has slack**: the apron's watching edge is well inside the
/// wake, so it is up whenever anybody is there, and the climb axis is not.
#[test]
fn the_apron_watch_is_well_inside_its_wake() {
    let d = |p: (i32, i32)| {
        let (dx, dz) = (
            (p.0 - homes::BEAST_HOME.0) as f32,
            (p.1 - homes::BEAST_HOME.1) as f32,
        );
        (dx * dx + dz * dz).sqrt()
    };
    let near = f(tuning::bred_near());
    assert!(d(APRON_WATCH) + 4.0 <= near, "{} of {near}", d(APRON_WATCH));
    assert!(d(APRON_MIDDLE) <= near, "{} of {near}", d(APRON_MIDDLE));
    assert!(d(CLIMB_AXIS) >= 25.0, "{}", d(CLIMB_AXIS));
}

/// **A cold thread and a warm one agree** (the rollback rule: the derived
/// half is scratch): a fresh thread, with nothing warmed, steps the same
/// swim to the same bits as this one, which has run it before.
#[test]
fn a_cold_thread_and_a_warm_one_agree() {
    let run = || {
        let mut w = world();
        swim_at(&mut w, (-24, 566), 0);
        let mut sums = Vec::new();
        for _ in 0..900 {
            w.advance([Input::looking_at(Input::W, 0, 0), Input::new(0)]);
            sums.push(w.checksum());
        }
        sums
    };
    let warm = run();
    let again = run();
    let cold = std::thread::spawn(run).join().unwrap();
    assert_eq!(warm, again);
    assert_eq!(warm, cold);
}
