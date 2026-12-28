//! **The morph's moods** (`tend::walk`, from play 2026-12-19: "the morph
//! stands quite far away from me almost always ... coming close when no danger
//! is around, going and hiding when there is").
//!
//! The walker is stepped off worlds set by hand: it reads the world and is not
//! in it, so a test puts a creature where it likes and counts the frames.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sim::class::Class;
use sim::fixed::Fx;
use sim::input::Input;
use sim::math::{V3, wide_flat_dist};
use sim::replay::Start;
use sim::state::{MAX_PLAYERS, World};
use sim::tuning as t;
use tend::walk::{Body, Mood, Walker, Word, seen_from};

/// Allocations made by this thread.
struct Count;
thread_local!(static ALLOCS: Cell<usize> = const { Cell::new(0) });
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static COUNT: Count = Count;

const BODY: Body = Body {
    radius: Fx::ratio(2, 5),
    pace: Fx::from_int(3),
};

fn underfall() -> World {
    let mut w = Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(sim::underfall::START),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world();
    let all = [Input::default(); MAX_PLAYERS];
    for _ in 0..30 {
        w.advance(all);
    }
    w
}

fn m(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn step(w: &mut World, walker: &mut Walker) -> Option<Word> {
    w.frame += 1;
    walker.step(w, 0, BODY, std::iter::empty())
}

/// The creature, set `at`, awake (`after`) or calm on its loop.
fn put(w: &mut World, at: V3, after: bool) {
    let mon = w.monsters[0].as_mut().expect("the Brackenmaw");
    mon.pos = at;
    mon.health = 1000;
    mon.brain.grace = 0;
    // `at_its_loop` is its own word nought: awake is one.
    mon.own[0] = after as _;
}

fn far(w: &World) -> V3 {
    w.players[0]
        .pos
        .add(V3::new(Fx::from_int(150), Fx::ZERO, Fx::ZERO))
}

fn gap(w: &World, walker: &Walker) -> f32 {
    m(wide_flat_dist(walker.at, w.players[0].pos))
}

fn near_reach() -> f32 {
    m(t::morph_follow().add(BODY.radius)) + 0.6
}

fn placed_off(w: &World) -> Walker {
    let p = w.players[0];
    let mut walker = Walker::default();
    let off = p
        .pos
        .add(V3::new(Fx::from_int(9), Fx::ZERO, Fx::from_int(5)));
    walker.place(w, off, p.facing);
    walker
}

#[test]
fn at_peace_it_comes_close_and_stays_close() {
    let mut w = underfall();
    let at = far(&w);
    put(&mut w, at, false);
    let mut walker = placed_off(&w);
    let (mut close, mut wandered) = (0, false);
    for f in 0..3000 {
        step(&mut w, &mut walker);
        wandered |= walker.wandering();
        assert_eq!(walker.mood, Mood::Safe);
        if f > 300 {
            assert!(
                gap(&w, &walker) <= m(t::heel_wander_reach()) + 2.0,
                "{}",
                gap(&w, &walker)
            );
            close += (gap(&w, &walker) <= near_reach()) as i32;
        }
    }
    assert!(wandered, "it never went to look at anything: a statue");
    assert!(close > 2700 * 3 / 5, "close only {close} of 2700 frames");
}

/// Put the player beside a tall box of the Underfall's and the creature out on
/// the same side, so that behind the box cannot be seen from it.
fn by_a_rock() -> (World, V3) {
    let mut w = underfall();
    let terrain = w.terrain();
    let me = w.players[0].pos;
    let solids: Vec<_> = terrain.around(me, Fx::from_int(200)).collect();
    for s in solids {
        let (wide, deep) = (s.max.x.sub(s.min.x), s.max.z.sub(s.min.z));
        if wide < Fx::from_int(2)
            || deep < Fx::from_int(2)
            || wide > Fx::from_int(8)
            || deep > Fx::from_int(8)
        {
            continue;
        }
        let mid = V3::new(
            Fx::from_raw((s.min.x.raw() + s.max.x.raw()) / 2),
            s.max.y,
            s.max.z.add(Fx::from_int(3)),
        );
        let y = terrain.ground_under(mid);
        if s.max.y.sub(y) < Fx::from_int(2) || s.max.y.sub(y) > Fx::from_int(8) {
            continue;
        }
        let at = V3::new(mid.x, y, mid.z);
        let threat = V3::new(mid.x, y, mid.z.add(Fx::from_int(14)));
        let ty = terrain.ground_under(V3::new(threat.x, y.add(Fx::from_int(3)), threat.z));
        if ty.sub(y).abs() > Fx::from_int(2) {
            continue;
        }
        let threat = V3::new(threat.x, ty, threat.z);
        // A rock backed into a bank has nowhere to hide behind.
        let by = terrain.ground_under(V3::new(mid.x, y.add(Fx::ONE), s.min.z.sub(Fx::ONE)));
        if by.sub(y).abs() > Fx::from_int(2) {
            continue;
        }
        let behind = V3::new(mid.x, y, s.min.z.sub(Fx::from_int(1)));
        if seen_from(&w, &terrain, threat, behind, BODY.radius)
            || !seen_from(&w, &terrain, threat, at, BODY.radius)
        {
            continue;
        }
        w.players[0].pos = at;
        return (w, threat);
    }
    panic!("no rock in the Underfall to stand by");
}

#[test]
fn hunted_it_hides_where_the_creature_cannot_see_stays_and_comes_back() {
    let (mut w, threat) = by_a_rock();
    let away = far(&w);
    put(&mut w, away, false);
    let mut walker = Walker::default();
    let p = w.players[0];
    walker.place(
        &w,
        p.pos.add(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)),
        p.facing,
    );
    put(&mut w, threat, true);
    let word = step(&mut w, &mut walker).expect("it says it hides");
    assert!(
        matches!(word, Word::Hides { covered: true, .. }),
        "{word:?}"
    );
    assert!(
        word.say().starts_with("the morph hides behind"),
        "{}",
        word.say()
    );
    for _ in 0..600 {
        step(&mut w, &mut walker);
    }
    assert_eq!(walker.mood, Mood::Hiding);
    let terrain = w.terrain();
    assert!(
        !seen_from(&w, &terrain, threat, walker.at, BODY.radius),
        "it is in the open, {} m from you at {:?} (spot {:?})",
        gap(&w, &walker),
        walker.at,
        walker.spot,
    );
    // Stays put: a step of yours does not drag it out.
    let was = walker.at;
    w.players[0].pos = w.players[0]
        .pos
        .add(V3::new(Fx::from_int(2), Fx::ZERO, Fx::ZERO));
    for _ in 0..200 {
        step(&mut w, &mut walker);
    }
    assert!(m(wide_flat_dist(was, walker.at)) < 0.5, "it trailed you");
    // Gone: a beat, then back.
    put(&mut w, away, false);
    let mut out = None;
    for f in 0..900 {
        if step(&mut w, &mut walker) == Some(Word::ComesOut) {
            out = Some(f);
        }
    }
    let out = out.expect("it comes out");
    assert!(out >= t::heel_caution(), "no beat of caution: {out}");
    assert_eq!(walker.mood, Mood::Safe);
    assert!(
        gap(&w, &walker) <= near_reach() + 2.0,
        "it stayed {} m off",
        gap(&w, &walker)
    );
}

#[test]
fn near_and_not_after_you_it_tucks_in_on_the_far_side() {
    let mut w = underfall();
    let at = far(&w);
    put(&mut w, at, false);
    let mut walker = placed_off(&w);
    let me = w.players[0].pos;
    let beast = me.add(V3::new(Fx::from_int(12), Fx::ZERO, Fx::ZERO));
    put(&mut w, beast, false);
    let mut said = Vec::new();
    for _ in 0..600 {
        said.extend(step(&mut w, &mut walker));
    }
    assert_eq!(said, vec![Word::TucksIn]);
    assert_eq!(walker.mood, Mood::Wary);
    assert!(gap(&w, &walker) < 3.0, "{}", gap(&w, &walker));
    assert!(
        wide_flat_dist(walker.at, beast) > wide_flat_dist(me, beast),
        "it is between"
    );
}

#[test]
fn no_mood_flickers() {
    let mut w = underfall();
    let at = far(&w);
    put(&mut w, at, false);
    let mut walker = placed_off(&w);
    let me = w.players[0].pos;
    let mut changes: Vec<(u32, Mood)> = vec![(w.frame, walker.mood)];
    for f in 0..4000u32 {
        // A creature that crosses the lines every few frames, and now and
        // then turns on you.
        let d = if (f / 7) % 2 == 0 { 17 } else { 30 };
        let at = me.add(V3::new(Fx::from_int(d), Fx::ZERO, Fx::ZERO));
        put(&mut w, at, (f / 311) % 3 == 1);
        step(&mut w, &mut walker);
        if changes.last().unwrap().1 != walker.mood {
            changes.push((w.frame, walker.mood));
        }
    }
    assert!(changes.len() > 3, "the script never moved it: {changes:?}");
    for pair in changes.windows(2).skip(1) {
        let ((was, _), (now, mood)) = (pair[0], pair[1]);
        if mood != Mood::Hiding {
            assert!(
                now - was >= t::heel_hold() as u32,
                "{mood:?} after {} frames",
                now - was
            );
        }
    }
}

#[test]
fn a_frame_walked_twice_or_wound_back_does_not_move_it_twice() {
    let mut w = underfall();
    let at = far(&w);
    put(&mut w, at, false);
    let mut walker = placed_off(&w);
    for _ in 0..20 {
        step(&mut w, &mut walker);
    }
    let was = walker.at;
    // The same frame again (a picture with no new frame, a re-simulation that
    // lands where it was).
    assert_eq!(walker.step(&w, 0, BODY, std::iter::empty()), None);
    assert_eq!(walker.at, was);
    // Wound back: it stands where it is and carries on from there.
    w.frame -= 15;
    walker.step(&w, 0, BODY, std::iter::empty());
    assert_eq!(walker.at, was);
    step(&mut w, &mut walker);
    assert!(m(wide_flat_dist(was, walker.at)) < 0.5);
}

#[test]
fn a_step_allocates_nothing() {
    let (mut w, threat) = by_a_rock();
    let away = far(&w);
    put(&mut w, away, false);
    let mut walker = placed_off(&w);
    step(&mut w, &mut walker);
    let before = ALLOCS.with(Cell::get);
    for f in 0..1200 {
        put(
            &mut w,
            if (f / 400) % 2 == 1 { threat } else { away },
            (f / 400) % 2 == 1,
        );
        step(&mut w, &mut walker);
    }
    assert_eq!(ALLOCS.with(Cell::get), before);
}

/// The number the job asked for: over a walk about the Underfall, how often it
/// is in each mood and how far off. It was 100% "in a fight" (the Brackenmaw
/// is somewhere, always), 10 m and more off.
#[test]
fn walking_about_the_underfall_it_is_close() {
    let mut w = underfall();
    let mut walker = placed_off(&w);
    let mut count = [0u32; 4];
    let (mut sum, mut old, mut n) = (0.0, 0u32, 0u32);
    let (mut spent, mut worst) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
    for f in 0..3600u32 {
        let i = Input {
            aim: ((f / 300) * 16384 + 16384) as u16,
            bits: if f % 300 < 90 { Input::W } else { 0 },
            ..Input::default()
        };
        let mut all = [Input::default(); MAX_PLAYERS];
        all[0] = i;
        w.advance(all);
        let t0 = std::time::Instant::now();
        walker.step(&w, 0, BODY, std::iter::empty());
        let took = t0.elapsed();
        spent += took;
        worst = worst.max(took);
        count[walker.mood as usize] += 1;
        sum += gap(&w, &walker);
        n += 1;
        old += (w.creatures_here() && w.monsters.iter().flatten().any(|m| m.alive())) as u32;
    }
    println!(
        "old rule 'in a fight' {:.0}% of frames; moods safe/wary/hiding/caution {count:?}, mean {:.1} m; {:?} a step, worst {worst:?}",
        100.0 * old as f32 / n as f32,
        sum / n as f32,
        spent / n,
    );
    assert!(sum / (n as f32) < 6.0);
}

/// Hiding across the ground, it is not fed from there: no meal nobody sees.
#[test]
fn hiding_off_a_few_metres_it_is_still_fed() {
    let mut w = underfall();
    w.morphs[0] = sim::morph_seat::MorphSeat::wake(0);
    for part in &sim::morph_seat::WRECK[1..3] {
        assert!(w.morphs[0].put(*part));
    }
    let mut k = tend::Kept::wake(&w, false);
    let me = w.players[0].pos;
    let off = me.add(V3::new(Fx::from_int(12), Fx::ZERO, Fx::ZERO));
    k.walker.place(&w, off, w.players[0].facing);
    k.walker.mood = Mood::Hiding;
    k.at = off;
    k.feed_at(&w, 0, false).expect("fed where it hides");
    assert!(k.pending(), "the meal is sent");
}

/// **A morph at heel is never left behind its cover** (2026-12-28): hiding, the
/// spot it holds is on a leash of `HeelCover`, so when you walk on it comes
/// along.
#[test]
fn hiding_it_stays_within_a_feedings_reach_as_you_walk_on() {
    let (mut w, threat) = by_a_rock();
    let away = far(&w);
    put(&mut w, away, false);
    let mut walker = Walker::default();
    let p = w.players[0];
    walker.place(
        &w,
        p.pos.add(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)),
        p.facing,
    );
    put(&mut w, threat, true);
    step(&mut w, &mut walker).expect("it hides");
    for _ in 0..300 {
        step(&mut w, &mut walker);
    }
    assert_eq!(walker.mood, Mood::Hiding);
    // You walk on, a few metres at a time, with the creature still after you.
    let reach = m(t::heel_cover().add(BODY.radius));
    for _ in 0..6 {
        w.players[0].pos = w.players[0]
            .pos
            .add(V3::new(Fx::from_int(3), Fx::ZERO, Fx::ZERO));
        for _ in 0..240 {
            step(&mut w, &mut walker);
        }
        assert!(
            gap(&w, &walker) <= reach + 0.5,
            "hiding {} m off, the leash is {reach} m",
            gap(&w, &walker)
        );
    }
}
