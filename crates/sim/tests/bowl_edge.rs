//! **The edge of the bowl** (`underfall::bowl::RING`): nobody leaves the grass
//! over its ridges, and whoever goes over comes down inside.
//!
//! ```text
//! cargo test --release -p sim --test bowl_edge -- --nocapture
//! ```
//!
//! The long search for ways out is `examples/bowl_escape.rs`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::underfall::bowl;
use sim::valley::land::Land;
use sim::{Class, Fx, Input, V3, World, valley};

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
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

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

type P = (f64, f64);

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

const DATUM: f64 = bowl::DATUM as f64 / 100.0;
/// The middle of the bowl.
const MIDDLE: P = (0.0, 300.0);

fn m(x: i32, z: i32) -> P {
    (f64::from(x) / 100.0, f64::from(z) / 100.0)
}

fn past(p: P) -> Option<P> {
    bowl::past_the_edge(V3::new(q(p.0), Fx::ZERO, q(p.1))).map(|(x, z)| (f(x), f(z)))
}

fn corner(i: usize) -> P {
    let r = bowl::RING[i % bowl::RING.len()];
    m(r.0, r.1)
}

fn landing(i: usize) -> P {
    let r = bowl::RING[i];
    m(r.2, r.3)
}

/// A point `by` metres out from the middle of stretch `i`, square to it.
fn beyond(i: usize, by: f64) -> P {
    let (a, b) = (corner(i), corner(i + 1));
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    let n = ((b.1 - a.1) / len, (a.0 - b.0) / len);
    let out = (mid.0 + n.0 * by, mid.1 + n.1 * by);
    if past(out).is_some() {
        out
    } else {
        (mid.0 - n.0 * by, mid.1 - n.1 * by)
    }
}

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

/// Fighter zero stood at a map point, on whatever is under `from`, then
/// lifted by `up`.
fn put(w: &mut World, at: P, from: f64, up: f64) {
    let o = w.map_origin();
    let mut pos = V3::new(q(at.0), q(from), q(at.1)).sub(o);
    pos.y = w.terrain().ground_under(pos).add(q(up));
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = up == 0.0;
    p.falling_from(pos.y);
}

/// Fighter zero on the map: its point, and its height.
fn feet(w: &World) -> (P, f64) {
    let p = w.players[0].pos.add(w.map_origin());
    ((f(p.x), f(p.z)), f(p.y))
}

fn far(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn idle(w: &mut World) {
    w.advance([Input::new(0), Input::new(0)]);
}

#[test]
fn the_table_is_in_order() {
    let (x0, z0, x1, z1) = bowl::WELL_INSIDE;
    // The quick no is true: walk the whole box.
    let inside = |p: P| {
        let mut r = false;
        for i in 0..bowl::RING.len() {
            let (a, b) = (corner(i), corner(i + 1));
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
                r = !r;
            }
        }
        r
    };
    for x in (x0 + 1..x1).step_by(500).chain([x1 - 1]) {
        for z in (z0 + 1..z1).step_by(500).chain([z1 - 1]) {
            assert!(inside(m(x, z)), "the box leaves the ring at {:?}", m(x, z));
        }
    }
    // The whole-number count agrees with that one.
    for x in (-700..=700).step_by(7) {
        for z in (-400..=1100).step_by(7) {
            let p = (f64::from(x) + 0.31, f64::from(z) + 0.29);
            assert_eq!(past(p).is_none(), inside(p), "{p:?}");
        }
    }
    // Every landing is inside, on dry level ground, not in a hole.
    let land = bowl::land();
    let h = |p: P| f(land.height(q(p.0), q(p.1)));
    for i in 0..bowl::RING.len() {
        let l = landing(i);
        assert!(inside(l), "{i}: {l:?}");
        assert!(h(l) >= 0.0, "{i}: {l:?} is in the water");
        for d in [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)] {
            let rise = h((l.0 + d.0, l.1 + d.1)) - h(l);
            assert!(rise.abs() < 0.5, "{i}: {l:?} is not level, {rise:.2}");
        }
    }
}

/// The land's highest point on the `k`th of `n` lines out from the middle.
fn crest_toward(land: &Land, k: u32, n: u32) -> P {
    let a = f64::from(k) * std::f64::consts::TAU / f64::from(n);
    let (mut top, mut high) = (MIDDLE, f64::MIN);
    for r in 100..1000 {
        let p = (
            MIDDLE.0 + a.cos() * f64::from(r),
            MIDDLE.1 + a.sin() * f64::from(r),
        );
        let y = f(land.height(q(p.0), q(p.1)));
        if y > high {
            (top, high) = (p, y);
        }
    }
    top
}

/// Along every line out from the middle, the edge is past the land's highest
/// point; and the crest of the east saddle is inside it.
#[test]
fn the_edge_is_past_the_crest() {
    let land = bowl::land();
    for k in 0..720 {
        let top = crest_toward(&land, k, 720);
        let (dx, dz) = (top.0 - MIDDLE.0, top.1 - MIDDLE.1);
        let r = dx.hypot(dz);
        let further = (top.0 + dx / r * 5.0, top.1 + dz / r * 5.0);
        assert!(
            past(further).is_none(),
            "the crest at {top:?} is past the edge"
        );
    }
    assert!(past((500.0, 320.0)).is_none() && past((575.0, 338.0)).is_none());
    assert!(past((590.0, 338.0)).is_some());
}

/// A body on the crest and on the terraces is not moved.
#[test]
fn the_crest_and_the_terraces_are_left_alone() {
    // The land's highest point out from the middle, all round.
    let land = bowl::land();
    let mut places: Vec<P> = (0..48).map(|k| crest_toward(&land, k, 48)).collect();
    places.extend(bowl::TERRACE_LOW.iter().map(|c| m(c.0, c.1)));
    places.extend(bowl::TERRACE_HIGH.iter().map(|c| m(c.0, c.1)));
    places.push((500.0, 320.0));
    places.push((570.0, 336.0));
    let base = world(Class::Champion);
    for p in places {
        assert!(past(p).is_none(), "{p:?}");
        let mut w = base.clone();
        put(&mut w, p, DATUM + 200.0, 0.0);
        idle(&mut w);
        assert!(far(feet(&w).0, p) < 2.0, "{p:?} went to {:?}", feet(&w).0);
    }
}

/// A body put past each stretch, on the ground or high over it, is inside
/// again the next frame, still, with its health as it was and no fall counted.
#[test]
fn a_body_past_the_edge_comes_back_unhurt() {
    for class in MOVERS {
        let base = world(class);
        for i in 0..bowl::RING.len() {
            for up in [0.0, 60.0] {
                let mut w = base.clone();
                let out = beyond(i, 4.0);
                put(&mut w, out, DATUM + 200.0, up);
                // A fall that would hurt, counted from far up.
                let high = w.players[0].pos.y.add(Fx::from_int(80));
                w.players[0].falling_from(high);
                w.players[0].health -= 7;
                let health = w.players[0].health;
                let to = past(out).unwrap();
                idle(&mut w);
                let p = w.players[0];
                assert!(
                    far(feet(&w).0, to) < 0.1,
                    "{class:?}, stretch {i}: at {:?}, not {to:?}",
                    feet(&w).0
                );
                assert_eq!(p.vel, V3::ZERO);
                for _ in 0..120 {
                    idle(&mut w);
                }
                assert!(far(feet(&w).0, to) < 1.0, "{class:?}, stretch {i}: slid");
                assert_eq!(w.players[0].health, health, "{class:?}, stretch {i}");
                assert!((feet(&w).1 - DATUM) > -1.0);
            }
        }
    }
}

/// Every mover walks off from every landing point, toward the middle.
#[test]
fn every_landing_is_walked_away_from() {
    let mut held = Vec::new();
    for class in MOVERS {
        let base = world(class);
        let mut seen = Vec::new();
        for i in 0..bowl::RING.len() {
            let from = landing(i);
            if seen.contains(&from) {
                continue;
            }
            seen.push(from);
            let mut w = base.clone();
            put(&mut w, from, DATUM + 200.0, 0.0);
            let mut gone = false;
            for frame in 0..60 * 12u32 {
                let here = feet(&w).0;
                if far(here, from) > 20.0 {
                    gone = true;
                    break;
                }
                let yaw = sim::math::atan2_turns(q(MIDDLE.1 - here.1), q(MIDDLE.0 - here.0)).raw();
                let mut keys = Input::W;
                if frame > 240 {
                    keys |= if (frame / 120) % 2 == 0 {
                        Input::A
                    } else {
                        Input::D
                    };
                }
                if frame % 90 == 89 {
                    keys |= Input::SPACE;
                }
                w.advance([Input::looking_at(keys, yaw as u16, 0), Input::new(0)]);
            }
            if !gone {
                held.push(format!("{class:?} at {from:?}: got to {:?}", feet(&w).0));
            }
        }
    }
    assert!(held.is_empty(), "{held:#?}");
}

/// The pit under the ridges is not asked about: where its ground runs out
/// past the edge, a body standing on it stays.
#[test]
fn the_pit_under_the_edge_is_left_alone() {
    let base = world(Class::Champion);
    let mut asked = 0;
    for i in 0..bowl::RING.len() {
        let out = beyond(i, 4.0);
        let mut w = base.clone();
        let o = w.map_origin();
        let mut pos = V3::new(q(out.0), q(100.0), q(out.1)).sub(o);
        pos.y = w.terrain().ground_under(pos);
        // Rock all the way up: no pit under this stretch.
        if f(pos.add(o).y) > 100.0 {
            continue;
        }
        asked += 1;
        let p = &mut w.players[0];
        p.pos = pos;
        p.vel = V3::ZERO;
        p.falling_from(pos.y);
        idle(&mut w);
        assert!(far(feet(&w).0, out) < 2.0, "stretch {i}: {:?}", feet(&w).0);
        assert!(feet(&w).1 < 100.0);
    }
    assert!(asked >= 5, "{asked}");
}

/// From a save taken before a set-back, the same frames give the same world;
/// and they take nothing from the heap.
#[test]
fn a_set_back_replays_and_does_not_allocate() {
    let mut w = world(Class::DualMage);
    // Warm whatever is built the first time it is asked for.
    for _ in 0..30 {
        idle(&mut w);
    }
    put(&mut w, beyond(14, 4.0), DATUM + 200.0, 30.0);
    let save = w.clone();
    let run = |w: &mut World| {
        for n in 0..90u16 {
            w.advance([Input::looking_at(Input::W, n * 300, 0), Input::new(0)]);
        }
    };
    run(&mut w);
    assert!(far(feet(&w).0, landing(14)) < 30.0, "{:?}", feet(&w).0);
    let mut again = save.clone();
    let before = ALLOCATIONS.with(Cell::get);
    run(&mut again);
    assert_eq!(ALLOCATIONS.with(Cell::get), before, "allocations");
    assert_eq!(again.checksum(), w.checksum());
    assert!(again == w);
}

/// Every mover on the crest, going out with every button at random: no frame
/// ends past the edge, and every mover is set back.
#[test]
fn going_out_from_the_crest_ends_inside() {
    const BUTTONS: [u16; 11] = [
        Input::LEFT,
        Input::RIGHT,
        Input::MIDDLE,
        Input::SPECIAL,
        Input::MECHANIC,
        Input::SHIFT,
        Input::KEY_F,
        Input::KEY_R,
        Input::SIDE_A,
        Input::SIDE_B,
        Input::SPACE,
    ];
    let land = bowl::land();
    let mut roll = 0x9E37_79B9_7F4A_7C15u64;
    let mut random = move |n: u64| {
        roll ^= roll << 13;
        roll ^= roll >> 7;
        roll ^= roll << 17;
        roll % n
    };
    for class in MOVERS {
        let base = world(class);
        let mut set_back = 0;
        for k in 0..16 {
            let start = crest_toward(&land, k, 16);
            let mut w = base.clone();
            put(&mut w, start, DATUM + 200.0, 0.0);
            let out = (start.0 - MIDDLE.0, start.1 - MIDDLE.1);
            let yaw = sim::math::atan2_turns(q(out.1), q(out.0)).raw() as u16;
            let mut keys = Input::W;
            for frame in 0..600u32 {
                if frame % 12 == 0 {
                    keys = Input::W | BUTTONS[random(11) as usize];
                    if random(3) == 0 {
                        keys |= Input::SPACE;
                    }
                }
                let pitch = [0, 5461, 10923, -5461][random(4) as usize];
                let was = feet(&w).0;
                w.advance([Input::looking_at(keys, yaw, pitch), Input::new(0)]);
                let here = feet(&w).0;
                assert!(past(here).is_none(), "{class:?} {k}: ended at {here:?}");
                if far(was, here) > 20.0 {
                    set_back += 1;
                    break;
                }
            }
        }
        println!("{class:?}: set back from {set_back} of 16 crest points");
        assert!(set_back >= 8, "{class:?}: {set_back}");
    }
}
