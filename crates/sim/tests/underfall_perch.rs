//! **The crystal hollow on the builder's hill** (round 15,
//! `underfall/perch.rs`): where the climb up the hill ends. What it promises:
//!
//! - every mover climbs from the ground up the front way, walks to the
//!   crystals and out to the tongue's tip, and climbs back down;
//! - the crystal on the horn is in sight from where the climb begins;
//! - it is rounded and turned rock, no box, and no way to the roof.

mod pilot;

use sim::aim;
use sim::arena::{ArenaId, Shape, Solid};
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

/// **Every mover climbs from the ground to the hollow, goes round it and
/// climbs back down** to the ground.
#[test]
fn every_mover_climbs_to_the_hollow_and_back() {
    let route = &spray::routes()[0];
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        let mut go = || -> Result<(), String> {
            for (i, p) in route.stands.windows(2).enumerate() {
                hop(&mut w, &p[0], &p[1], route.hops[i]).map_err(|e| format!("up {i}: {e}"))?;
            }
            for &to in perch::WAY.iter() {
                walk(&mut w, to, 8000).map_err(|e| format!("round: {e}"))?;
            }
            // On the tongue's tip, over air.
            let y = w.players[0].pos.add(w.map_origin()).y;
            if y.raw() < cm(perch::TONGUE[1].top - 10).raw() {
                return Err(format!("not on the tongue: {y:?}"));
            }
            for &to in perch::WAY.iter().rev().skip(1) {
                walk(&mut w, to, 8000).map_err(|e| format!("back: {e}"))?;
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

/// **Seen on the way to the climb**: a standing eye on the ground south of the
/// hill sees the crystal on the horn, from ten metres short of the front way's
/// first tread and from out on the flat. At the first tread itself the treads
/// overhead hide it.
#[test]
fn the_crystal_is_seen_from_the_ground() {
    std::thread::spawn(|| {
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
        let tip = &perch::GLINT[0];
        // Just short of the point of the tallest crystal, on its south side.
        let head = V3::new(cm(tip.x), cm(tip.top - 40), cm(tip.z - 50)).sub(o);
        for (x, z) in [(-14800, 34600), (-15200, 34000), (-16000, 32000)] {
            let y = land.height(cm(x), cm(z)).add(cm(160));
            let eye = V3::new(cm(x), y, cm(z)).sub(o);
            assert!(
                aim::line_clear(eye, head, &scene),
                "not seen from ({x}, {z})"
            );
            // The land itself, which a line of solids does not ask.
            for i in 1..100 {
                let p = eye.add(head.sub(eye).scale(Fx::ratio(i, 100))).add(o);
                assert!(
                    p.y.raw() > land.height(p.x, p.z).raw(),
                    "the hill hides it from ({x}, {z})"
                );
            }
        }
    })
    .join()
    .unwrap();
}

/// Round or turned, a third of a metre thick at the least, and in the land or
/// in another of its own: no box, nothing floating. The tongue's end alone
/// reaches out over air, from the slab before it.
#[test]
fn it_is_natural_rock_sunk_in_the_hill() {
    let land = layout::land();
    let solids = perch::solids();
    for s in &solids {
        assert!(s.shape != Shape::Box, "a box: {s:?}");
        assert!(s.max.y.sub(s.min.y).raw() >= cm(30).raw(), "thin: {s:?}");
        assert!(matches!(
            s.shape,
            Shape::Round { .. } | Shape::Turned { .. }
        ));
    }
    let sunk = |s: &Solid| {
        let (x, z) = s.middle();
        s.min.y.raw() < land.height(x, z).raw()
    };
    let touches = |a: &Solid, b: &Solid| {
        let (x, z) = a.middle();
        b.over(x, z, cm(100)) && a.min.y.raw() <= b.max.y.raw() && b.min.y.raw() < a.min.y.raw()
    };
    for s in &solids {
        let held = sunk(s) || solids.iter().any(|b| touches(s, b));
        let end = perch::TONGUE[1];
        let is_end = s.max.y == cm(end.top) && s.min.y == cm(end.foot);
        assert!(held || is_end, "floating: {s:?}");
    }
}

/// Every boulder is squat: taller than twice its radius and the renderer's
/// worn stone (`game::forms::shore::boulder`) throws long blades out of it.
#[test]
fn every_boulder_is_squat() {
    for b in perch::boulders() {
        assert!(b.top - b.foot <= 2 * b.low.max(b.high), "tall: {b:?}");
    }
}

/// **The hole stays out of reach**: the highest thing here is thirty metres
/// under the roof, seven held jumps of it, and the tongue drops no further than
/// a fall that costs nothing.
#[test]
fn it_is_no_way_to_the_roof() {
    let top = perch::solids()
        .iter()
        .map(|s| s.max.y.raw())
        .max()
        .expect("solids");
    assert!(top <= Fx::from_int(layout::SHELF_UNDER - 30).raw());
    let land = layout::land();
    let tip = perch::WAY[perch::WAY.len() - 1];
    let under = land.height(cm(tip.0), cm(tip.1));
    let drop = cm(perch::TONGUE[1].top).sub(under);
    assert!(drop.raw() <= Fx::from_int(9).raw(), "a drop of {drop:?}");
}
