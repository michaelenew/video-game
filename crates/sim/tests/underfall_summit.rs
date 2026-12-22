//! **The top of the climb** (round 13, `underfall/summit.rs`): the end of the
//! line up the fall, on the lid by the fall's hole. What it promises, held:
//!
//! - the stop is standable and reached from the course's last stone by a
//!   Novice hop (a rise under three metres is safe; this one is 1.5 m);
//! - from the view on the lip's tip, the line down the hole reaches the lake;
//! - the far tower is in sight from the stop;
//! - it is nine plain boxes, not a round rock, and nothing more than the
//!   drawing budget allows.

mod pilot;

use sim::aim;
use sim::arena::{ArenaId, Shape};
use sim::class::MOVERS;
use sim::underfall::course;
use sim::underfall::summit;
use sim::{Class, Fx, V3, World, valley};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn novice() -> World {
    let mut w = world(Class::Champion);
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// Map centimetres, as the world's frame (the origin is zero, but asked).
fn at_cm(w: &World, x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z)).sub(w.map_origin())
}

/// Is the straight line between two map points clear of everything solid,
/// asked of the world's own ground in a world of its own (the caches are per
/// thread: `tests/underfall_trail.rs`).
fn cold_clear(a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
    std::thread::spawn(move || {
        let w = world(Class::Champion);
        let (pa, pb) = (at_cm(&w, a.0, a.1, a.2), at_cm(&w, b.0, b.1, b.2));
        let stones = sim::stones::gather(&w.players);
        let players = w.players;
        let effects = w.effects;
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
        aim::line_clear(pa, pb, &scene)
    })
    .join()
    .expect("the sight thread")
}

/// **The stop is reached from the course's last stone**: the Novice hops
/// from the exit (the lid's own top by the notch) on to the ledge, 1.5 m up.
#[test]
fn the_stop_is_reached_from_the_exit_by_a_novice_hop() {
    let c = course::course();
    let exit = c.exit.solid();
    let stop = summit::ledge();
    let mut w = novice();
    let from = pilot::local(&w, exit);
    let to = pilot::local(&w, stop);
    let rise = summit::STOP_TOP - (c.exit.top);
    assert!(rise < 300, "the stop is {rise} cm over the exit");
    pilot::jump(&mut w, from, to).expect("the Novice hops from the exit to the stop");
}

/// Every mover that climbs makes the same hop.
#[test]
fn every_mover_makes_the_hop_to_the_stop() {
    let c = course::course();
    let exit = c.exit.solid();
    let stop = summit::ledge();
    let mut failed = Vec::new();
    for k in MOVERS {
        let mut w = world(k);
        let from = pilot::local(&w, exit);
        let to = pilot::local(&w, stop);
        if let Err(e) = pilot::jump(&mut w, from, to) {
            failed.push(format!("{}: {e}", k.name()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **From the view, the line down the hole reaches the lake**: a sight from
/// the lip's tip, standing, to a point on the lake's surface south of the
/// fall, is clear of everything (the lid's underside is 135 m; the hole is
/// open to the sky over the lake).
#[test]
fn the_view_down_the_hole_reaches_the_lake() {
    let (x, y, z) = summit::VIEW_EYE;
    assert!(
        cold_clear((x, y, z), (0, 0, 40000)),
        "the line from the lip's tip to the lake at z 400 m is blocked"
    );
}

/// **The far tower is in sight from the stop**: a straight line from a
/// standing eye on the ledge to the tower's cap, clear.
#[test]
fn the_far_tower_is_in_sight_from_the_stop() {
    assert!(
        cold_clear(summit::STOP_EYE, summit::TOWER_CAP),
        "the tower at {:?} is not in sight from the stop at {:?}",
        summit::TOWER_CAP,
        summit::STOP_EYE
    );
}

/// **The top is small**: nine boxes, every one a box (no round rock), and
/// none of them a solid the drawing budget has not counted (under twelve).
#[test]
fn the_top_is_nine_plain_boxes() {
    let s = summit::solids();
    assert!(s.len() <= 12, "{} solids", s.len());
    assert_eq!(s.len(), 9);
    for b in &s {
        assert!(matches!(b.shape, Shape::Box), "a round solid on the top");
    }
}

/// The lip's tip is over the open hole, not on the lid: the view is out over
/// the hole and not a roof.
#[test]
fn the_lip_juts_over_the_hole() {
    let (x, _, z) = summit::VIEW_EYE;
    assert!(
        sim::underfall::rent::open_to_sky(x / 100, z / 100),
        "the lip's tip is not over the open hole"
    );
}
