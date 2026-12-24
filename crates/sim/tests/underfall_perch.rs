//! **The view on the builder's hill** (round 15,
//! `underfall/perch.rs`): where the climb up the hill ends. What it promises:
//!
//! - every mover climbs from the ground up the front way, walks on to the
//!   standing rock and climbs back down;
//! - from that rock there is a clear line to the fall's head and to where the
//!   climb up the fall goes out through the roof;
//! - it is turned rock sunk in the hill, no box.

mod pilot;

use sim::aim;
use sim::arena::{ArenaId, Shape};
use sim::class::MOVERS;
use sim::underfall::spray::{self, Hop, Ledge};
use sim::underfall::{layout, perch};
use sim::{Class, Fx, Input, V3, World, valley};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// Walk fighter one to a map point, never dropping under `floor`.
fn walk(w: &mut World, to: (i32, i32), floor: i32) -> Result<(), String> {
    for _ in 0..900 {
        let at = w.players[0].pos.add(w.map_origin());
        let (dx, dz) = (cm(to.0).sub(at.x), cm(to.1).sub(at.z));
        if sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() < cm(60).raw() {
            return Ok(());
        }
        let turn = sim::math::atan2_turns(dz, dx).raw() as u16;
        w.advance([Input::looking_at(Input::W, turn, 0), Input::new(0)]);
        if w.players[0].pos.add(w.map_origin()).y.raw() < cm(floor).raw() {
            return Err(format!("dropped on the way to {to:?}"));
        }
    }
    let at = w.players[0].pos.add(w.map_origin());
    Err(format!("stopped at {at:?} short of {to:?}"))
}

/// One hop of the hill's way, as `tests/fall_way.rs` jumps it: a pad is
/// ground, so it is landed on from a little lower and wider.
fn hop(w: &mut World, from: &Ledge, to: &Ledge, how: Hop) -> Result<(), String> {
    let pad = spray::is_pad(to);
    let land = if pad {
        Ledge {
            top: to.top - 120,
            x: (to.x.0 - 40, to.x.1 + 40),
            z: (to.z.0 - 40, to.z.1 + 40),
        }
    } else {
        *to
    };
    if how == Hop::Walk {
        let floor = from.top.min(to.top) - 200;
        return walk(w, ((to.x.0 + to.x.1) / 2, (to.z.0 + to.z.1) / 2), floor);
    }
    let tread = spray::WAYS
        .iter()
        .flat_map(|w| w.treads)
        .find(|t| t.stand.0 == to.x && t.stand.1 == to.z && t.top == to.top);
    let accept = tread.map_or(land, |t| Ledge {
        x: t.x,
        z: t.z,
        top: t.top,
    });
    let a = pilot::local(w, from.solid());
    let b = pilot::local(w, land.solid());
    let c = pilot::local(w, accept.solid());
    pilot::jump_accepting(w, a, b, c)
}

/// **Every mover climbs from the ground to the standing rock and back
/// down** to the ground.
#[test]
fn every_mover_climbs_to_the_view_and_back() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's summit.
    }
    let route = &spray::routes()[0];
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        let mut go = || -> Result<(), String> {
            for (i, p) in route.stands.windows(2).enumerate() {
                hop(&mut w, &p[0], &p[1], route.hops[i]).map_err(|e| format!("up {i}: {e}"))?;
            }
            for &to in perch::WAY.iter() {
                walk(&mut w, to, 7700).map_err(|e| format!("to it: {e}"))?;
            }
            let y = w.players[0].pos.add(w.map_origin()).y;
            if y.raw() < cm(perch::STAND_AT.top - 10).raw() {
                return Err(format!("not on the rock: {y:?}"));
            }
            for &to in perch::WAY.iter().rev().skip(1) {
                walk(&mut w, to, 7700).map_err(|e| format!("back: {e}"))?;
            }
            for (i, p) in route.stands.windows(2).enumerate().rev() {
                hop(&mut w, &p[1], &p[0], route.hops[i]).map_err(|e| format!("down {i}: {e}"))?;
            }
            Ok(())
        };
        if let Err(e) = go() {
            failed.push(format!("{}: {e}", class.name()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Is there a straight line, past every solid and over the land, from one map
/// point to another (centimetres)?
fn sees(from: (i32, i32, i32), to: (i32, i32, i32)) -> bool {
    std::thread::spawn(move || {
        let w = world(Class::Champion);
        let stones = sim::stones::gather(&w.players);
        let players = w.players;
        let effects = w.effects;
        let o = w.map_origin();
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &players,
            effects: &effects,
            quarry: &w.monsters,
            critters: &sim::critter::Critters::NONE,
            bred: Default::default(),
            arena: &ground,
        };
        let land = layout::land();
        let at = |p: (i32, i32, i32)| V3::new(cm(p.0), cm(p.1), cm(p.2)).sub(o);
        let (a, b) = (at(from), at(to));
        // The land too, which a line of solids does not ask.
        aim::line_clear(a, b, &scene)
            && (1..400).all(|i| {
                let p = a.add(b.sub(a).scale(Fx::ratio(i, 400))).add(o);
                p.y.raw() > land.height(p.x, p.z).raw()
            })
    })
    .join()
    .unwrap()
}

/// **The view**: from a standing eye on the rock, the head of the great fall
/// under the roof, and the air the climb goes up through to its exit.
#[test]
fn the_rock_sees_the_fall_and_the_climbs_top() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's summit.
    }
    let r = perch::STAND_AT;
    let eye = (r.x, r.top + 160, r.z);
    for mark in [
        (0, 13300, 58600),
        (-2000, 13000, 54000),
        (-1000, 12900, 57500),
    ] {
        assert!(sees(eye, mark), "not seen: {mark:?}");
    }
}

/// Turned, a third of a metre thick at the least, and sunk into the land: no
/// box, nothing floating.
#[test]
fn it_is_rock_sunk_in_the_hill() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's summit.
    }
    let land = layout::land();
    for s in &perch::solids() {
        assert!(matches!(s.shape, Shape::Turned { .. }), "{s:?}");
        assert!(s.max.y.sub(s.min.y).raw() >= cm(30).raw(), "thin: {s:?}");
        let (x, z) = s.middle();
        assert!(s.min.y.raw() < land.height(x, z).raw(), "floating: {s:?}");
    }
}

/// **The outcrop leads to the rock**: it starts at the summit's middle, each
/// piece is a walking step from the one before, the rock stands a metre proud
/// of the turf under it, and the crest's piece is in sight from where the last
/// tread arrives.
#[test]
fn the_outcrop_leads_to_the_rock() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's summit.
    }
    let land = layout::land();
    let [crest, next] = perch::OUTCROP;
    let (mx, mz) = perch::WAY[0];
    assert!((crest.x - mx).abs() + (crest.z - mz).abs() <= 250);
    for (a, b) in [(crest, next), (next, perch::STAND_AT)] {
        assert!((a.top - b.top).abs() <= 50, "a step: {a:?} {b:?}");
        let apart = (a.x - b.x).pow(2) + (a.z - b.z).pow(2);
        assert!(apart <= (a.half + b.half).pow(2), "apart: {a:?} {b:?}");
    }
    let r = perch::STAND_AT;
    let turf = land.height(cm(r.x), cm(r.z));
    assert!(cm(r.top).sub(turf).raw() >= cm(100).raw(), "not proud");
    assert!(sees(
        (-15800, 39700, 8152 + 160),
        (crest.x, crest.z, crest.top + 5)
    ));
}

/// **The way up shows it**: the brow hides the rock from below, so bare rock
/// breaks through the turf on this side of it, in sight from a standing eye on
/// the last tread.
#[test]
fn bare_rock_shows_from_the_last_tread() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's summit.
    }
    let tread = spray::WAYS[0].treads.last().unwrap();
    let eye = (-16200, 39870, tread.top + 160);
    for s in &perch::BREAK {
        assert!(sees(eye, (s.x, s.z, s.top + 5)), "not seen: {s:?}");
    }
}
