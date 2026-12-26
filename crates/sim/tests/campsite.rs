//! **The relief party's camp** (`underfall::campsite`).

use sim::arena::ArenaId;
use sim::underfall::campsite::{CAPTAIN, FIRE, HUNTERS, Mark, THINGS, Thing};
use sim::{Class, Fx, V3, World, valley};

fn world() -> World {
    World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

/// A point over the floor, map centimetres.
fn at((x, z): (i32, i32), up: i32) -> V3 {
    V3::new(
        Fx::ratio(x, 100),
        Fx::ratio(19000 + up, 100),
        Fx::ratio(z, 100),
    )
}

/// Is there a straight line from the climb-out, at eye height, to a point.
fn seen(w: &World, to: V3) -> bool {
    let from = at((-2400, 57400), 170);
    let d = to.sub(from);
    sim::aim::room_along(from, d.normalized(), d.len(), &w.terrain()) >= d.len()
}

/// Is a map point within a thing's reach (its box's circle).
fn reaches(t: &Thing, p: (i32, i32)) -> bool {
    let d = ((p.0 - t.at.0) as f64).hypot((p.1 - t.at.1) as f64);
    d <= (t.half.0 as f64).hypot(t.half.1 as f64) + 40.0
}

#[test]
fn the_camp_is_seen_from_the_climb_out() {
    let w = world();
    assert!(seen(&w, at(CAPTAIN.at, 160)), "the captain");
    assert!(seen(&w, at(FIRE, 80)), "the fire");
    let five: Vec<bool> = HUNTERS.iter().map(|h| seen(&w, at(h.at, 160))).collect();
    assert!(five.iter().filter(|&&s| s).count() >= 4, "{five:?}");
}

#[test]
fn the_marks_are_apart_and_flat() {
    let w = world();
    let flat = |p: (i32, i32)| {
        let h = w.terrain().ground_under(at(p, 100));
        (h.raw() - at(p, 0).y.raw()).abs() < Fx::ratio(1, 4).raw()
    };
    let under_a_thing = |p: (i32, i32)| THINGS.iter().filter(|t| t.solid).any(|t| reaches(t, p));
    let all: Vec<Mark> = std::iter::once(CAPTAIN).chain(HUNTERS).collect();
    for m in &all {
        for (dx, dz) in [
            (0, 0),
            (200, 0),
            (-200, 0),
            (0, 200),
            (0, -200),
            (140, 140),
            (-140, 140),
            (140, -140),
            (-140, -140),
        ] {
            let p = (m.at.0 + dx, m.at.1 + dz);
            assert!(under_a_thing(p) || flat(p), "{m:?} at {dx} {dz}");
        }
    }
    for m in &all {
        for t in THINGS.iter().filter(|t| t.solid) {
            let d = ((m.at.0 - t.at.0) as f64).hypot((m.at.1 - t.at.1) as f64);
            let r = (t.half.0 as f64).hypot(t.half.1 as f64);
            assert!(d - r >= 150.0, "{t:?} crowds {m:?}");
        }
    }
    for (i, a) in HUNTERS.iter().enumerate() {
        for b in &HUNTERS[i + 1..] {
            let d = ((a.at.0 - b.at.0) as f64).hypot((a.at.1 - b.at.1) as f64);
            assert!(d >= 400.0, "{a:?} {b:?} {d}");
        }
    }
}
