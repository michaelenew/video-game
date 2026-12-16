//! **The way up beside the great fall** (`sim::underfall::spray`): four
//! ledges along the foot of a crag to a den in its face, every hop jumped
//! by every mover and every hop down jumped back, and the den a place a
//! body walks into and out of.
//!
//! Round 4's blind testers asked for "a way up the cliffs" and "the den";
//! this is what answers them, and what holds it: a Novice's numbers (walk
//! 7 m/s, a held jump 4.0 m high and about 6.3 m long) with the margins the
//! plan wanted -- no rise over 3.5 m, no gap over 5 m -- and the walk into
//! the den and out of it again, with the real collision.

mod pilot;

use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::spray::{self, FLOOR};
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

fn cm(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

/// The floor in front of a ledge, as a box the hop starts from: the lake's
/// bed, which is the land and not a box, stood on at its own height.
fn floor_before(l: &spray::Ledge) -> Solid {
    Solid::cm(
        [l.x.0 - 400, FLOOR - 100, l.z.0 - 1200],
        [l.x.0 + 100, FLOOR, l.z.0 - 300],
        sim::arena::Material::Ground,
    )
}

/// A ledge's top, as the box the pilot lands on.
fn top_of(l: &spray::Ledge) -> Solid {
    l.solid()
}

#[test]
fn the_way_is_sized_for_the_novice_on_paper() {
    let ledges = spray::ledges();
    assert_eq!(ledges.len(), spray::STEPS);
    let mut under = FLOOR;
    for (i, l) in ledges.iter().enumerate() {
        let rise = l.top - under;
        assert!(
            (150..=350).contains(&rise),
            "ledge {i}: a rise of {rise} cm"
        );
        under = l.top;
    }
    for w in ledges.windows(2) {
        let gap = w[1].x.0 - w[0].x.1;
        assert!((100..=500).contains(&gap), "a gap of {gap} cm");
        assert!(w[0].x.1 < w[1].x.0, "ledges overlap");
    }
    // A step off the porch's front is within what a fall costs nothing from
    // (nine metres: `tuning::fall_free`), and so is the one off the spill.
    let spill = spray::spill();
    let spill_top = cm(spill.max.y);
    assert!(
        spray::porch_top() - spill_top <= 350,
        "the spill is too deep"
    );
    assert!(spill_top - FLOOR <= 900, "the spill is over the floor");
    // The first ledge clears the water (the surface is at y 0).
    assert!(ledges[0].top > 0, "the first ledge is under water");
    // And the den's mouth stands over the porch, as wide as it is.
    let p = ledges[spray::STEPS - 1];
    assert!(p.x.0 <= spray::MOUTH_X.0 && spray::MOUTH_X.1 <= p.x.1);
}

#[test]
fn every_box_is_thick_enough_and_clear_of_the_water() {
    let solids = spray::solids();
    assert!(solids.len() < 90, "{} boxes", solids.len());
    for s in &solids {
        let (w, h, d) = (
            cm(s.max.x) - cm(s.min.x),
            cm(s.max.y) - cm(s.min.y),
            cm(s.max.z) - cm(s.min.z),
        );
        assert!(w >= 30 && h >= 30 && d >= 30, "{w} x {h} x {d} cm");
    }
    let (wx, wz) = spray::WATER;
    for s in spray::stones() {
        let top = cm(s.max.y) - FLOOR;
        assert!(top <= spray::STONE_MAX, "a stone {top} cm over the floor");
        assert!(
            cm(s.max.x) < wx.0 || cm(s.min.x) > wx.1 || cm(s.max.z) < wz.0 || cm(s.min.z) > wz.1,
            "a stone in the fall's water"
        );
    }
    assert!(spray::stones().len() >= 12, "no field of stones");
}

#[test]
fn the_stones_are_densest_and_highest_at_the_fall() {
    let stones = spray::stones();
    let (fx, fz) = spray::FOOT_AT;
    let (mut near, mut far) = ((0, 0), (0, 0));
    for s in &stones {
        let (x, z) = (
            (cm(s.min.x) + cm(s.max.x)) / 2,
            (cm(s.min.z) + cm(s.max.z)) / 2,
        );
        let d = (((x - fx) as i64).pow(2) + ((z - fz) as i64).pow(2)).isqrt() as i32;
        let top = cm(s.max.y);
        if d < spray::REACH / 2 {
            near = (near.0 + 1, near.1 + top);
        } else {
            far = (far.0 + 1, far.1 + top);
        }
    }
    assert!(near.0 > 0 && far.0 > 0, "{near:?} {far:?}");
    assert!(
        near.1 / near.0 > far.1 / far.0,
        "no higher at the fall: {near:?} {far:?}"
    );
}

/// **Up**: every mover jumps every hop, from the floor to the porch.
#[test]
fn every_mover_climbs_to_the_den() {
    let ledges = spray::ledges();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for (i, l) in ledges.iter().enumerate() {
            let from = if i == 0 {
                floor_before(l)
            } else {
                top_of(&ledges[i - 1])
            };
            let (a, b) = (pilot::local(&w, from), pilot::local(&w, top_of(l)));
            if let Err(e) = pilot::jump(&mut w, a, b) {
                failed.push(format!("{}: to ledge {i}: {e}", class.name()));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **Down**: every hop back, from the porch to the floor.
#[test]
fn every_mover_gets_back_down() {
    let ledges = spray::ledges();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        // Off the porch's front, onto the spill, and from it to the floor.
        let porch = ledges[ledges.len() - 1];
        let spill = spray::spill();
        let low = Solid::cm(
            [cm(spill.min.x) - 400, FLOOR - 100, cm(spill.min.z) - 1200],
            [cm(spill.min.x) + 100, FLOOR, cm(spill.min.z) - 300],
            sim::arena::Material::Ground,
        );
        for (name, from, to) in [("porch", porch.solid(), spill), ("spill", spill, low)] {
            let (a, b) = (pilot::local(&w, from), pilot::local(&w, to));
            if let Err(e) = pilot::jump(&mut w, a, b) {
                failed.push(format!("{}: down from the {name}: {e}", class.name()));
            }
        }
        for i in (0..ledges.len()).rev() {
            let to = if i == 0 {
                floor_before(&ledges[0])
            } else {
                top_of(&ledges[i - 1])
            };
            let from = top_of(&ledges[i]);
            let (a, b) = (pilot::local(&w, from), pilot::local(&w, to));
            if let Err(e) = pilot::jump(&mut w, a, b) {
                failed.push(format!("{}: down from ledge {i}: {e}", class.name()));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The den**: stood on the porch, a body walks in to the back of the
/// tunnel, turns and walks out, and stands on the porch again.
#[test]
fn a_body_walks_into_the_den_and_out_of_it() {
    let (lo, hi) = spray::mouth();
    let mid = (lo[0] + hi[0]) / 2;
    for class in MOVERS {
        let mut w = world(class);
        let o = w.map_origin();
        let at = |x: i32, y: i32, z: i32| {
            V3::new(sim::arena::cm(x), sim::arena::cm(y), sim::arena::cm(z)).sub(o)
        };
        let p = &mut w.players[0];
        p.pos = at(mid, lo[1], spray::FACE_Z - 400);
        p.vel = V3::ZERO;
        p.grounded = true;
        // North is +z: look along it.
        let north = sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16;
        let south = sim::math::atan2_turns(Fx::ONE.neg(), Fx::ZERO).raw() as u16;
        let mut deepest = 0;
        for _ in 0..180 {
            w.advance([Input::looking_at(Input::W, north, 0), Input::new(0)]);
            deepest = deepest.max(cm(w.players[0].pos.z.add(o.z)));
        }
        assert!(
            deepest >= hi[2] - 300,
            "{}: walked in only to z {deepest} cm (the end is {})",
            class.name(),
            hi[2]
        );
        assert!(
            cm(w.players[0].pos.y.add(o.y)) >= lo[1] - 20,
            "{}: fell out of the tunnel",
            class.name()
        );
        for _ in 0..240 {
            w.advance([Input::looking_at(Input::W, south, 0), Input::new(0)]);
        }
        let z = cm(w.players[0].pos.z.add(o.z));
        assert!(
            z < spray::FACE_Z,
            "{}: still in the den at z {z}",
            class.name()
        );
    }
}

/// The tunnel is open: nothing but the ground it stands on is in the volume
/// the mouth leads through.
#[test]
fn nothing_stands_in_the_tunnel() {
    let (lo, hi) = spray::mouth();
    let w = world(MOVERS[0]);
    let t = w.terrain();
    let o = w.map_origin();
    let m = |v: i32| sim::arena::cm(v);
    let (a, b) = (
        V3::new(m(lo[0] + spray::CORBEL.0 + 100), m(lo[1] + 5), m(lo[2])).sub(o),
        V3::new(
            m(hi[0] - spray::CORBEL.0 - 100),
            m(hi[1] - spray::CORBEL.1),
            m(hi[2]),
        )
        .sub(o),
    );
    for s in t.near(a, b) {
        let inside = s.min.x.raw() < b.x.raw()
            && s.max.x.raw() > a.x.raw()
            && s.min.y.raw() < b.y.raw()
            && s.max.y.raw() > a.y.raw()
            && s.min.z.raw() < b.z.raw()
            && s.max.z.raw() > a.z.raw();
        assert!(!inside, "a box stands in the den: {s:?}");
    }
}
