//! **The pillar and the view on the builder's hill** (round 15,
//! `underfall/perch.rs`): where the climb up the hill ends. What it promises:
//!
//! - every mover climbs from the ground up the front way, walks on to the
//!   standing rock and climbs back down;
//! - from that rock there is a clear line to the fall's head and to where the
//!   climb up the fall goes out through the roof;
//! - the pillar is in sight from where the climb begins;
//! - it is round or turned rock, no box, and no way to the roof.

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

/// **Seen from the climb's foot**: from a standing eye on the first tread of
/// the front way, and on the ground south of the hill, the pillar's south face
/// ten metres under its top.
#[test]
fn the_pillar_is_seen_from_the_climbs_foot() {
    let land = layout::land();
    let head = perch::COLUMN[perch::COLUMN.len() - 1];
    let mark = (head.x, perch::PILLAR_TOP - 1000, head.z - 300);
    let on = |x: i32, z: i32| {
        let h = land.height(cm(x), cm(z));
        ((h.raw() as i64 * 100) >> 16) as i32 + 160
    };
    let tread = spray::WAYS[0].treads[0].top;
    for eye in [
        (-15200, tread + 160, 35450),
        (-14800, on(-14800, 34600), 34600),
        (-15500, on(-15500, 35000), 35000),
    ] {
        assert!(sees(eye, mark), "not seen from {eye:?}");
    }
}

/// Round or turned, a third of a metre thick at the least, and sunk into the
/// land or into the layer under it: no box, nothing floating. The boulders are
/// squat.
#[test]
fn it_is_rock_sunk_in_the_hill() {
    let land = layout::land();
    let solids = perch::solids();
    for s in &solids {
        assert!(
            matches!(s.shape, Shape::Round { .. } | Shape::Turned { .. }),
            "{s:?}"
        );
        assert!(s.max.y.sub(s.min.y).raw() >= cm(30).raw(), "thin: {s:?}");
        let (x, z) = s.middle();
        let on_another = solids.iter().any(|b| {
            b.min.y.raw() < s.min.y.raw()
                && b.max.y.raw() >= s.min.y.raw()
                && b.over(x, z, Fx::ZERO)
        });
        assert!(
            s.min.y.raw() < land.height(x, z).raw() || on_another,
            "floating: {s:?}"
        );
    }
    for b in perch::COLUMN.iter().chain(&perch::RUBBLE) {
        assert!(b.top - b.foot <= 2 * b.low, "tall: {b:?}");
    }
}

/// **No way to the roof**: its top is thirty-five metres under it, nine held
/// jumps.
#[test]
fn it_is_no_way_to_the_roof() {
    let top = perch::solids()
        .iter()
        .map(|s| s.max.y.raw())
        .max()
        .expect("solids");
    assert!(top <= Fx::from_int(layout::SHELF_UNDER - 35).raw());
}
