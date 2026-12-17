//! **The way up beside the great fall** (`sim::underfall::spray`): four
//! ledges along the foot of a crag to a den in its face, every hop jumped
//! by every mover and every hop down jumped back, and the den a place a
//! body walks into and out of -- and **the climb above it**
//! ([`spray::climb`]): a switchback of ledges up each of the crag's three
//! tiers, from the porch to the top, so that the stair the silhouette
//! promises is one. Every mover jumps all of it and jumps all of it back.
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

/// A ledge's top, as the box the pilot lands on: for the foot ledges, the
/// strip in front, which is what the climb above leaves standing out of the
/// face (the porch is clear of it).
fn top_of(l: &spray::Ledge) -> Solid {
    if l.top == spray::porch_top() {
        return l.solid();
    }
    let z1 = (spray::FACE_Z - spray::CLIMB_DEEP[0].0 - spray::CLIMB_DEEP[0].1 - 60).min(l.z.1);
    Solid::cm(
        [l.x.0, FLOOR - 700, l.z.0],
        [l.x.1, l.top, z1],
        sim::arena::Material::Stone,
    )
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
        assert!((0..=500).contains(&gap), "a gap of {gap} cm");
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
    assert!(solids.len() < 130, "{} boxes", solids.len());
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

// ---------------------------------------------------------------------------
// The climb: the porch to the top of the crag
// ---------------------------------------------------------------------------

/// What a body stands on at the top of tier `k`, as the box the pilot lands
/// on and starts from: the strip along its face (and the ledges' depth
/// clear of it), at the tier's top height. The top tier's is its whole top.
fn tier_walk(k: i32) -> Solid {
    let (x0, x1) = spray::tier_x(k);
    let z1 = if k + 1 < spray::TIERS {
        spray::tier_face(k + 1)
            - spray::CLIMB_DEEP[k as usize + 1].0
            - spray::CLIMB_DEEP[k as usize + 1].1
            - 50
    } else {
        spray::BACK_Z
    };
    let z0 = if k == 0 {
        spray::FACE_Z
    } else {
        spray::tier_face(k)
    };
    Solid::cm(
        [x0, spray::FLOOR, z0],
        [x1, spray::tier_top(k), z1],
        sim::arena::Material::Sand,
    )
}

/// A tier's top cut to the stretch of it a ledge opens on: `x` from, to.
fn tier_near(k: i32, l: &spray::Ledge) -> Solid {
    let t = tier_walk(k);
    let m = |v: i32| sim::arena::cm(v);
    let (x0, x1) = spray::tier_x(k);
    Solid {
        min: V3::new(m((l.x.0 - 300).max(x0)), t.min.y, t.min.z),
        max: V3::new(m((l.x.1 + 300).min(x1)), t.max.y, t.max.z),
        material: t.material,
        shape: t.shape,
    }
}

/// The route in order, each with the box a body stands on to leave it
/// (and whether the way on from it is only a walk, along a tier's top):
/// the porch, the ledges of the climb, and a tier's top where a stage ends
/// (where the last ledge opens on it, and where the next begins).
fn route() -> Vec<(String, Solid, bool)> {
    let climb = spray::climb();
    let mut out = vec![(
        "the porch".to_string(),
        spray::ledges()[spray::STEPS - 1].solid(),
        false,
    )];
    let mut at = 0;
    for (k, &(face, side)) in spray::CLIMB_RUNS.iter().enumerate() {
        for i in 0..face + side {
            out.push((format!("tier {k}, ledge {i}"), climb[at + i].solid(), false));
        }
        at += face + side;
        let top = k as i32;
        out.push((
            format!("the top of tier {k}"),
            tier_near(top, &climb[at - 1]),
            at < climb.len(),
        ));
        if at < climb.len() {
            out.push((
                format!("the top of tier {k}, going on"),
                tier_near(top, &climb[at]),
                false,
            ));
        }
    }
    out
}

/// The sides of a ledge in `x` and `z`, in centimetres.
fn rect(l: &spray::Ledge) -> ((i32, i32), (i32, i32)) {
    (l.x, l.z)
}

/// How far apart two rectangles are on the ground, cm.
fn apart(a: ((i32, i32), (i32, i32)), b: ((i32, i32), (i32, i32))) -> i32 {
    let d = |p: (i32, i32), q: (i32, i32)| (q.0 - p.1).max(p.0 - q.1).max(0) as i64;
    let (dx, dz) = (d(a.0, b.0), d(a.1, b.1));
    (dx * dx + dz * dz).isqrt() as i32
}

#[test]
fn the_climb_is_sized_for_the_novice_on_paper() {
    let climb = spray::climb();
    let n: usize = spray::CLIMB_RUNS.iter().map(|&(a, b)| a + b).sum();
    assert_eq!(climb.len(), n);
    // The tops of the tiers are the 31, 57 and 83 m the silhouette says.
    for (k, over) in [(0, 3100), (1, 5700), (2, 8300)] {
        assert_eq!(spray::tier_top(k) - FLOOR, over, "tier {k}");
    }
    // Every rise is 3.5 m at the most (aiming at 3), every gap 5 m, a
    // ledge deep enough to land on and as thick as a box may be.
    let mut under = spray::porch_top();
    let mut at = 0;
    for (k, &(face, side)) in spray::CLIMB_RUNS.iter().enumerate() {
        let k = k as i32;
        for i in 0..face + side {
            let l = climb[at + i];
            assert!(
                (100..=330).contains(&(l.top - under)),
                "tier {k} ledge {i}: a rise of {}",
                l.top - under
            );
            assert!(
                l.x.1 - l.x.0 >= 300 && l.z.1 - l.z.0 >= 300,
                "tier {k} ledge {i} is {:?}",
                rect(&l)
            );
            if i > 0 {
                let gap = apart(rect(&climb[at + i - 1]), rect(&l));
                assert!(
                    (0..=500).contains(&gap),
                    "tier {k} ledge {i}: a gap of {gap}"
                );
            }
            under = l.top;
        }
        let top = spray::tier_top(k);
        assert!(
            (100..=330).contains(&(top - under)),
            "tier {k}'s last step is {}",
            top - under
        );
        at += face + side;
        under = top;
    }
    // None stands in the den's way or off the crag's edge.
    let (lo, hi) = spray::mouth();
    for l in &climb {
        let in_the_way = l.x.1 > lo[0] && l.x.0 < hi[0] && l.z.1 > lo[2] - 100 && l.z.0 < hi[2];
        assert!(
            !in_the_way || l.top > hi[1] + 100,
            "a ledge in the den's mouth"
        );
        assert!(l.x.0 > spray::CRAG_X.0 - 400 && l.x.1 < spray::CRAG_X.1 + 400);
        assert!(l.z.1 <= spray::BACK_Z);
    }
}

/// **Up**: every mover jumps every hop, from the porch to the top of the
/// highest tier, and walks along each tier's top to where the next climb
/// begins.
#[test]
fn every_mover_climbs_to_the_top_of_the_crag() {
    let route = route();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for pair in route.windows(2) {
            if pair[0].2 {
                continue;
            }
            let (a, b) = (pilot::local(&w, pair[0].1), pilot::local(&w, pair[1].1));
            if let Err(e) = pilot::jump(&mut w, a, b) {
                failed.push(format!(
                    "{}: {} to {}: {e}",
                    class.name(),
                    pair[0].0,
                    pair[1].0
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **Down**: every hop back, from the top of the highest tier to the porch.
#[test]
fn every_mover_gets_back_down_from_the_top_of_the_crag() {
    let route = route();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for pair in route.windows(2).rev() {
            if pair[0].2 {
                continue;
            }
            let (a, b) = (pilot::local(&w, pair[1].1), pilot::local(&w, pair[0].1));
            if let Err(e) = pilot::jump(&mut w, a, b) {
                failed.push(format!(
                    "{}: {} to {}: {e}",
                    class.name(),
                    pair[1].0,
                    pair[0].0
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The top says "next is there"**: from the highest tier's top, a clear
/// line to the middle of the fall's hole in the lid, and to its near edge.
#[test]
fn the_top_of_the_crag_looks_into_the_hole_in_the_lid() {
    let w = world(MOVERS[0]);
    let t = w.terrain();
    let o = w.map_origin();
    let m = |v: i32| sim::arena::cm(v);
    let top = spray::tier_top(2);
    let from = V3::new(m(-6800), m(top + 170), m(spray::tier_face(2) + 300)).sub(o);
    for (x, z, y) in [(-20, 540, 13000), (0, 520, 13000), (-10, 575, 12900)] {
        let to = V3::new(m(x * 100), m(y), m(z * 100)).sub(o);
        let mut blocked = None;
        for i in 0..=100 {
            let p = V3::new(
                from.x.add(to.x.sub(from.x).mul(Fx::ratio(i, 100))),
                from.y.add(to.y.sub(from.y).mul(Fx::ratio(i, 100))),
                from.z.add(to.z.sub(from.z).mul(Fx::ratio(i, 100))),
            );
            let q = V3::new(m(10), m(10), m(10));
            for s in t.near(p.sub(q), p.add(q)) {
                let inside = p.x.raw() > s.min.x.raw()
                    && p.x.raw() < s.max.x.raw()
                    && p.y.raw() > s.min.y.raw()
                    && p.y.raw() < s.max.y.raw()
                    && p.z.raw() > s.min.z.raw()
                    && p.z.raw() < s.max.z.raw();
                if inside {
                    blocked = Some((i, s.min, s.max));
                }
            }
        }
        assert!(
            blocked.is_none(),
            "the line to ({x}, {z}) is blocked: {blocked:?}"
        );
    }
}
