//! **The relief party's camp** (`underfall::campsite`).

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::underfall::campsite::{CAPTAIN, FIRE, HUNTERS, Mark, THINGS, Thing};
use sim::{Class, Fx, Input, V3, World, valley};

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
    assert!(five.iter().all(|&s| s), "{five:?}");
    // On the screen at the first step out, facing west (yaw 3.0, 172
    // degrees) with the game's 89 degrees across: everything within 35.
    for p in HUNTERS.iter().map(|h| h.at).chain([CAPTAIN.at, FIRE]) {
        let (dx, dz) = (p.0 - (-2400), p.1 - 57400);
        let bearing = f64::from(dz).atan2(f64::from(dx)).to_degrees();
        assert!((bearing - 172.0).abs() < 35.0, "{p:?} at {bearing}");
    }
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

type P = (i32, i32);

/// The class walking, or the recruit for `None`.
fn walker(who: Option<Class>) -> World {
    let class = who.unwrap_or(Class::Champion);
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    if who.is_none() {
        w.players[0].kit = sim::salvage::Carry::novice();
    }
    w
}

fn everybody() -> impl Iterator<Item = Option<Class>> {
    std::iter::once(None).chain(MOVERS.into_iter().map(Some))
}

/// Stand the walker at a map point, on whatever is highest under `up`.
fn put(w: &mut World, p: P, up: i32) {
    let mut pos = at(p, up).sub(w.map_origin());
    pos.y = w.terrain().ground_under(pos);
    let f = &mut w.players[0];
    f.pos = pos;
    f.vel = V3::ZERO;
    f.grounded = true;
}

/// Metres flat from the walker to a map point.
fn off(w: &World, p: P) -> f64 {
    let at = w.players[0].pos.add(w.map_origin());
    let f = |v: Fx| f64::from(v.raw()) / 65536.0;
    (f(at.x) - f64::from(p.0) / 100.0).hypot(f(at.z) - f64::from(p.1) / 100.0)
}

/// Walk to a point, hopping now and then and stepping aside when held; false
/// if not there (within `near` metres) in `frames`.
fn walk(w: &mut World, to: P, near: f64, frames: u32) -> bool {
    let (mut best, mut since, mut aside) = (f64::MAX, 0u32, 0u32);
    for frame in 0..frames {
        let d = off(w, to);
        if d < near {
            return true;
        }
        if d < best - 0.3 {
            (best, since) = (d, frame);
        } else if frame - since > 60 && aside == 0 {
            (aside, since) = (35, frame);
        }
        let here = w.players[0].pos.add(w.map_origin());
        let goal = at(to, 0);
        let aim = sim::math::atan2_turns(goal.z.sub(here.z), goal.x.sub(here.x)).raw() as u16;
        let mut keys = Input::W;
        if aside > 0 {
            aside -= 1;
            keys |= if (frame / 300) % 2 == 0 {
                Input::A
            } else {
                Input::D
            };
        }
        if frame % 70 == 69 {
            keys |= Input::SPACE;
        }
        w.players[0].health = w.players[0].health.max(1000);
        w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
    }
    false
}

const CLIMB: P = (-2400, 57400);
/// On the road west, past the camp.
const ROAD: P = (-6200, 57350);

#[test]
fn everybody_walks_to_each_mark_and_back_and_on_to_the_road() {
    for who in everybody() {
        let mut w = walker(who);
        put(&mut w, CLIMB, 100);
        assert!(walk(&mut w, CAPTAIN.at, 2.5, 900), "{who:?} captain");
        for h in HUNTERS {
            assert!(walk(&mut w, h.at, 2.5, 900), "{who:?} to {h:?}");
            assert!(walk(&mut w, CAPTAIN.at, 2.5, 900), "{who:?} from {h:?}");
        }
        assert!(walk(&mut w, CLIMB, 2.5, 900), "{who:?} back");
        assert!(walk(&mut w, ROAD, 2.5, 1500), "{who:?} road");
    }
}

/// From beside every solid thing, on every side of it, and from on top of
/// it, everybody gets back to the captain: nothing wedges.
#[test]
fn nothing_in_the_camp_traps_anybody() {
    let mut starts: Vec<(P, i32)> = Vec::new();
    for t in THINGS.iter().filter(|t| t.solid) {
        let (c, s) = {
            let a = f64::from(t.turn).to_radians();
            (a.cos(), a.sin())
        };
        for (along, across) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let a = f64::from(along * (t.half.0 + 45));
            let b = f64::from(across * (t.half.1 + 45));
            let p = (
                t.at.0 + (a * c - b * s) as i32,
                t.at.1 + (a * s + b * c) as i32,
            );
            starts.push((p, 100));
        }
        starts.push((t.at, t.y.1 + 50));
    }
    let mut held = Vec::new();
    for who in everybody() {
        let mut w = walker(who);
        for &(p, up) in &starts {
            put(&mut w, p, up);
            if !walk(&mut w, CAPTAIN.at, 2.5, 900) {
                held.push((who, p, up));
            }
        }
    }
    assert!(held.is_empty(), "{} held: {held:?}", held.len());
}
