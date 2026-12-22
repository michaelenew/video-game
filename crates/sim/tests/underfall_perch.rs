//! **The great crystal on the builder's hill** (round 15,
//! `underfall/perch.rs`): where the climb up the hill ends. What it promises:
//!
//! - every mover climbs from the ground up the front way, walks to the
//!   crystal and climbs back down;
//! - the crystal is in sight from where the climb begins, with metres of it
//!   showing and not only its tip;
//! - it is round, no box, and no way to the roof.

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

/// **Every mover climbs from the ground to the crystal and back
/// down** to the ground.
#[test]
fn every_mover_climbs_to_the_crystal_and_back() {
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

/// **Seen from the climb's foot**: a standing eye on the first tread of the
/// front way (where a tester looked up, -152 353), and on the ground south of
/// the hill, sees the crystal's shaft ten metres under its shoulder, where it is
/// still two metres broad: that much of it shows.
#[test]
fn the_crystal_is_seen_from_the_climbs_foot() {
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
        let tall = &perch::SPIRE[0];
        // On its south face, ten metres under the shoulder.
        let y = tall.top - 1000;
        let r = tall.low + (tall.high - tall.low) * (y - tall.foot) / (tall.top - tall.foot);
        let mark = V3::new(cm(tall.x), cm(y), cm(tall.z - r - 20)).sub(o);
        let tread = spray::WAYS[0].treads[0].top;
        let on = |x: i32, z: i32| land.height(cm(x), cm(z)).add(cm(160));
        for (x, z, y) in [
            (-15200, 35450, cm(tread + 160)),
            (-14800, 34600, on(-14800, 34600)),
            (-15500, 35000, on(-15500, 35000)),
        ] {
            let eye = V3::new(cm(x), y, cm(z)).sub(o);
            assert!(
                aim::line_clear(eye, mark, &scene),
                "not seen from ({x}, {z})"
            );
            // The land itself, which a line of solids does not ask.
            for i in 1..100 {
                let p = eye.add(mark.sub(eye).scale(Fx::ratio(i, 100))).add(o);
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

/// Round, a third of a metre thick at the least, and sunk into the land: no
/// box, nothing floating. The rocks are squat.
#[test]
fn it_is_round_and_sunk_in_the_hill() {
    let land = layout::land();
    for s in &perch::solids() {
        assert!(matches!(s.shape, Shape::Round { .. }), "{s:?}");
        assert!(s.max.y.sub(s.min.y).raw() >= cm(30).raw(), "thin: {s:?}");
        let (x, z) = s.middle();
        let on_another = perch::solids()
            .iter()
            .any(|b| b.max.y == s.min.y && b.over(x, z, Fx::ZERO));
        assert!(
            s.min.y.raw() < land.height(x, z).raw() || on_another,
            "floating: {s:?}"
        );
    }
    for b in &perch::SEAT {
        assert!(b.top - b.foot <= 2 * b.low, "tall: {b:?}");
    }
}

/// **The hole stays out of reach**: the crystal's tip is thirty-five metres
/// under the roof, nine held jumps of it.
#[test]
fn it_is_no_way_to_the_roof() {
    let top = perch::solids()
        .iter()
        .map(|s| s.max.y.raw())
        .max()
        .expect("solids");
    assert!(top <= Fx::from_int(layout::SHELF_UNDER - 35).raw());
}
