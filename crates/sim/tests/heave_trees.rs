//! **Trees on broken ground** (`sim::heave::scenery`): a tree goes up and
//! down with its plate while that stays level enough, goes over the way it
//! leans past that, strikes whom it lands on once, and lies as a log.

use sim::heave::{self, RANGE_LINE, scenery::Trunk};
use sim::state::World;
use sim::{Class, Fx, Input, V3};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static HEAP: Counting = Counting;

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn fx(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn range() -> World {
    World::heave_range([Class::Champion; 2])
}

fn run(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance(idle());
    }
}

fn settled() -> World {
    let mut w = range();
    while f(w.heave.head()) < f(heave::length(RANGE_LINE)) {
        w.advance(idle());
    }
    run(&mut w, 300);
    w
}

fn tree(w: &World, k: usize) -> Trunk {
    w.heave.tree(k, w.frame).unwrap()
}

fn place(w: &World, at: V3) -> V3 {
    let o = w.map_origin();
    let p = V3::new(at.x.sub(o.x), fx(50.0), at.z.sub(o.z));
    V3::new(p.x, w.terrain().relief_at(p), p.z)
}

fn put(w: &mut World, seat: usize, at: V3) {
    let p = &mut w.players[seat];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = Fx::ZERO;
}

#[test]
fn some_go_over_some_ride_and_those_outside_never_move() {
    let mut w = range();
    let n = w.heave.trees();
    assert_eq!(n, 25);
    let first: Vec<Trunk> = (0..n).map(|k| tree(&w, k)).collect();
    let (mut rode, mut moved) = (vec![0.0f64; n], vec![false; n]);
    for _ in 0..2000 {
        w.advance(idle());
        for k in 0..n {
            let t = tree(&w, k);
            let ground = f(w.heave.lift(w.frame, t.foot.x, t.foot.z));
            assert_eq!(f(t.foot.y), ground, "tree {k} off its plate");
            assert_eq!((t.foot.x, t.foot.z), (first[k].foot.x, first[k].foot.z));
            if t.standing() {
                assert_eq!((t.tip.x, t.tip.z), (t.foot.x, t.foot.z), "tree {k} leans");
                rode[k] = rode[k].max(ground.abs());
            } else {
                moved[k] = true;
            }
        }
    }
    let end: Vec<Trunk> = (0..n).map(|k| tree(&w, k)).collect();
    let fell = end.iter().filter(|t| t.lying()).count();
    let up = (0..n).filter(|&k| !moved[k] && rode[k] > 0.3).count();
    let still = (0..n).filter(|&k| !moved[k] && rode[k] == 0.0).count();
    println!("{fell} fell, {up} went up and stayed standing, {still} never moved");
    assert!(fell >= 6, "{fell}");
    assert!(up >= 1, "{up}");
    assert!(still >= 6, "{still}");
    for (k, t) in end.iter().enumerate().filter(|(_, t)| t.lying()) {
        // A log lies along the ground, the way it went.
        let (dx, dz) = (f(t.tip.x) - f(t.foot.x), f(t.tip.z) - f(t.foot.z));
        assert!((dx.hypot(dz) - f(t.high)).abs() < 0.1, "tree {k}");
        for i in 0..heave::scenery::LOG_PIECES {
            let p = t.piece(i, &w.heave, w.frame);
            let over = f(p.middle.y) - f(w.heave.lift(w.frame, p.middle.x, p.middle.z));
            assert!(over > 0.3 && over < 1.2, "tree {k} piece {i}: {over}");
        }
    }
}

#[test]
fn it_speeds_up_as_it_goes_over_in_half_a_second_to_a_second() {
    let mut w = range();
    let n = w.heave.trees();
    let mut fell = 0;
    let mut lean: Vec<Vec<f64>> = vec![Vec::new(); n];
    for _ in 0..2000 {
        w.advance(idle());
        for (k, l) in lean.iter_mut().enumerate() {
            let t = tree(&w, k);
            if !t.standing() && !t.lying() {
                l.push((f(t.tip.x) - f(t.foot.x)).hypot(f(t.tip.z) - f(t.foot.z)));
            }
        }
    }
    for l in lean.iter().filter(|l| !l.is_empty()) {
        fell += 1;
        assert!(l.len() >= 30 && l.len() <= 60, "{} frames", l.len());
        let (early, late) = (l[5] - l[0], l[l.len() / 2 + 5] - l[l.len() / 2]);
        assert!(late > early * 2.0, "{early} then {late}");
    }
    assert!(fell >= 6);
}

#[test]
fn trunks_and_logs_are_solid_and_lie_where_they_are_drawn() {
    let mut w = range();
    let before = tree(&w, 0);
    let at = place(&w, before.foot);
    put(&mut w, 0, at.add(V3::new(fx(3.0), Fx::ZERO, Fx::ZERO)));
    let t = w.terrain();
    let r = t.resolve(at, V3::ZERO, true);
    let out = (f(r.pos.x) - f(at.x)).hypot(f(r.pos.z) - f(at.z));
    assert!(out > f(before.thick), "a body stands in a standing trunk");
    let w = settled();
    let mut logs = 0;
    for k in 0..w.heave.trees() {
        let tr = tree(&w, k);
        if !tr.lying() {
            continue;
        }
        let p = tr.piece(1, &w.heave, w.frame);
        let ground = place(&w, p.middle);
        let mut v = w.clone();
        put(&mut v, 0, ground.add(V3::new(Fx::ZERO, fx(6.0), Fx::ZERO)));
        put(&mut v, 1, ground.add(V3::new(Fx::ZERO, fx(6.0), Fx::ZERO)));
        v.players[0].grounded = false;
        run(&mut v, 90);
        let top = f(ground.y) + f(p.middle.y) - f(w.heave.lift(w.frame, p.middle.x, p.middle.z));
        assert!(
            (f(v.players[0].pos.y) - top).abs() < 0.05,
            "tree {k}: dropped on the log, came to {} with its top at {top}",
            f(v.players[0].pos.y)
        );
        logs += 1;
    }
    assert!(logs >= 6, "{logs}");
}

#[test]
fn a_falling_trunk_strikes_once() {
    let done = settled();
    let mut struck = 0;
    let mut tried = 0;
    for k in 0..done.heave.trees() {
        let lies = tree(&done, k);
        if !lies.lying() {
            continue;
        }
        // Up to the frame before it starts.
        let mut w = range();
        for _ in 0..3000 {
            let mut next = w.clone();
            next.advance(idle());
            if !tree(&next, k).standing() {
                break;
            }
            w = next;
        }
        let tr = tree(&w, k);
        let at = place(
            &w,
            tr.foot.add(lies.way.scale(Fx::from_raw(tr.high.raw() / 2))),
        );
        put(&mut w, 0, at);
        let mut last = w.players[0].health;
        let mut blows = 0;
        for _ in 0..150 {
            w.advance(idle());
            let now = w.players[0].health;
            if last - now >= sim::tuning::heave_tree_damage() {
                blows += 1;
            }
            last = now;
        }
        tried += 1;
        assert!(blows <= 1, "tree {k} struck {blows} times");
        struck += blows;
    }
    println!("{struck} of {tried} trunks struck a body stood under them, none twice");
    assert!(struck * 2 > tried, "{struck} of {tried}");
}

/// What the list of raised solids had no room for, near a fighter, as one
/// walks the whole line beside it.
#[test]
fn a_walk_along_the_line_counts_what_was_left_out() {
    let mut w = range();
    let (mut frames, mut left, mut most) = (0u32, 0u32, 0usize);
    let end = f(heave::length(RANGE_LINE));
    let mut s = 16.0;
    while s < end - 4.0 {
        let (at, dir) = heave::along(RANGE_LINE, fx(s));
        let at = at.sub(w.map_origin());
        let across = V3::new(dir.z.neg(), Fx::ZERO, dir.x).scale(fx(5.0));
        for (seat, side) in [(0, at.add(across)), (1, at.sub(across))] {
            let p = V3::new(side.x, fx(50.0), side.z);
            let mut on = p;
            on.y = w.terrain().relief_at(p);
            put(&mut w, seat, on);
            w.players[seat].health = 1000;
        }
        w.advance(idle());
        frames += 1;
        most = most.max(w.terrain().raised().len());
        if w.heave_left_out().is_some_and(|d| f(d) < 15.0) {
            left += 1;
        }
        // Three metres a second.
        s += 0.05;
    }
    println!("{left} of {frames} frames left something out within 15 m; most raised {most}");
}

#[test]
fn a_frame_among_falling_trees_and_earth_allocates_nothing() {
    let mut w = range();
    run(&mut w, 2);
    let before = ALLOCATIONS.get();
    run(&mut w, 1600);
    assert_eq!(ALLOCATIONS.get(), before);
}
