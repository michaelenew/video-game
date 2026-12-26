//! **The way up beside the great fall** (`sim::underfall::spray`), rebuilt on
//! raised land (2026-12-18, `docs/world/mound6`): a hill of the land's own
//! (`layout::mounds`), three ways up it of treads laid on its real ground,
//! every hop jumped by every mover and every hop down jumped back, the den
//! at its east foot a place a body walks into and out of, and **what a fall
//! off the hill lands on**.
//!
//! A Novice's numbers (walk 7 m/s, a held jump 4.0 m high and about 6.3 m
//! long) with the margins the plan wanted: no rise over 3.4 m, no gap over
//! 4.5 m, a stand 3 by 3 m at the least.

mod pilot;

use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::layout;
use sim::underfall::spray::{self, FLOOR, HILL_FLOOR, Hop, Ledge};
use sim::{Class, Fx, Input, V3, World, valley};

/// The most boxes the way up may be: three ways of 21 to 28 treads, the foot,
/// the den, the stones.
const BOXES: usize = 125;

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    // Nobody else in it: the Brackenmaw on its loop is a third of a frame and
    // no part of the question.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn cm(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

/// The sides of a stand in `x` and `z`, in centimetres.
fn rect(l: &Ledge) -> ((i32, i32), (i32, i32)) {
    (l.x, l.z)
}

/// How far apart two rectangles are on the ground, cm.
fn apart(a: ((i32, i32), (i32, i32)), b: ((i32, i32), (i32, i32))) -> i32 {
    let d = |p: (i32, i32), q: (i32, i32)| (q.0 - p.1).max(p.0 - q.1).max(0) as i64;
    let (dx, dz) = (d(a.0, b.0), d(a.1, b.1));
    (dx * dx + dz * dz).isqrt() as i32
}

/// The land's height at a map point (cm), as the world has it.
fn ground(land: &sim::valley::land::Land, x: i32, z: i32) -> i32 {
    cm(land.height(sim::arena::cm(x), sim::arena::cm(z)))
}

#[test]
fn the_foot_is_sized_for_the_novice_on_paper() {
    // The foot: three rises of 3.3 m, the first clear of the water (the lake's
    // surface is at y 0), under the porch the den's mouth stands over.
    let foot = spray::foot();
    let mut under = HILL_FLOOR;
    for (i, l) in foot.iter().enumerate() {
        assert_eq!(l.top - under, spray::FOOT_RISE, "foot {i}");
        under = l.top;
    }
    assert!(foot[0].top > 0, "the first block is under water");
    let p = spray::porch();
    assert!(p.x.0 <= spray::MOUTH_X.0 && spray::MOUTH_X.1 <= p.x.1);
    assert_eq!(p.top, spray::porch_top());
    assert_eq!(p.top - HILL_FLOOR, 990);
}

/// **The hill is the land, and each mound's slope is stated**: the steepest a
/// mound gets is `1.5 h / r`. The dome is a walk (under the land's 1.05, by a
/// margin), the crag a wall (over it, by a margin), and none sits at about
/// 1.0 to 1.5 where a body walks part way up and stops. No mound reaches the
/// band of a rim or a room's door (the Underfall has no room pads, and this
/// asks).
#[test]
fn the_hill_is_a_walk_below_and_a_wall_above() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let ms = layout::hill();
    assert_eq!(ms.len(), 5);
    let steepest: Vec<f32> = ms
        .iter()
        .map(|m| m.steepest().abs().raw() as f32 / 65536.0)
        .collect();
    println!("steepest of each mound: {steepest:?}");
    for (m, s) in ms.iter().zip(&steepest) {
        assert!(
            *s <= 0.95 || *s >= 1.5,
            "a mound at ({}, {}) has a steepest of {s}: neither a walk nor a wall",
            m.x,
            m.z
        );
    }
    // The dome: walkable.
    assert!(steepest[0] <= 0.9, "the dome is {}", steepest[0]);
    // The crag: a wall.
    assert!(steepest[1] >= 1.5, "the crag is {}", steepest[1]);
    // The land is under 6.9 m (the tunnel's floor) over the den.
    let land = layout::land();
    let (lo, hi) = spray::mouth();
    let mut worst = i32::MIN;
    let mut z = lo[2] - 200;
    while z <= hi[2] + 200 {
        let mut x = lo[0] - 100;
        while x <= hi[0] + 100 {
            worst = worst.max(ground(&land, x, z));
            x += 100;
        }
        z += 100;
    }
    assert!(worst < lo[1] - 100, "the land is {worst} cm over the den");
}

/// **The mound test, on the real Underfall** (the engine lead's condition):
/// what the atlas says the floor is -- which is what the renderer's mesh draws,
/// vertex by vertex -- is the land's own height at points of every placed
/// mound, its middle, half way up, and its edge, and the world's terrain
/// (`Terrain::relief_at`, what a body stands on) is the same.
#[test]
fn the_atlas_floor_is_the_land_on_the_real_underfall() {
    let plan = sim::underfall::plan();
    let atlas = sim::atlas::Atlas::compose(&plan);
    let land = layout::land();
    let w = world(MOVERS[0]);
    let t = w.terrain();
    let o = w.map_origin();
    let mut n = 0;
    for m in layout::mounds() {
        for (num, den) in [(0, 1), (1, 4), (1, 2), (3, 4), (19, 20)] {
            for (ax, az) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1)] {
                let r = m.radius as i64 * num / den;
                let (x, z) = (
                    m.x + (r as i32) * ax / if ax != 0 && az != 0 { 2 } else { 1 },
                    m.z + (r as i32) * az / if ax != 0 && az != 0 { 2 } else { 1 },
                );
                let (fx, fz) = (sim::arena::cm(x), sim::arena::cm(z));
                assert_eq!(
                    atlas.relief_at(sim::atlas::lower_land(fx, fz)).raw(),
                    land.height(fx, fz).raw()
                );
                let drawn = atlas
                    .relief_at(sim::atlas::lower_land(fx, fz))
                    .to_f32_for_render();
                assert!((drawn - land.height(fx, fz).raw() as f32 / 65536.0).abs() < 1e-4);
                let there = t
                    .relief_at(sim::atlas::lower_land(fx.sub(o.x), fz.sub(o.z)))
                    .add(o.y);
                assert!(
                    (there.raw() - land.height(fx, fz).raw()).abs() <= 2,
                    "({x}, {z}): the terrain says {}, the land {}",
                    cm(there),
                    cm(land.height(fx, fz))
                );
                n += 1;
            }
        }
    }
    println!("{n} points of the placed mounds: relief_at == Land::height");
}

#[test]
fn there_are_three_ways_and_they_are_three() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let routes = spray::routes();
    assert_eq!(routes.len(), 3);
    let land = layout::land();
    for (r, w) in routes.iter().zip(spray::WAYS.iter()) {
        assert_eq!(r.hops.len(), r.stands.len() - 1, "{}", r.name);
        // The ground the way is entered from is the ground.
        let (x, z, y) = w.entry;
        assert!((ground(&land, x, z) - y).abs() <= 3, "{} entry", r.name);
        // The summit's.
        let (x, z, y) = w.cap;
        assert!((ground(&land, x, z) - y).abs() <= 3, "{} cap", r.name);
        assert!(y >= 7500, "{} does not end on the summit: {y}", r.name);
        assert!(r.stands.len() >= 20, "{}", r.name);
    }
    // **Distinct**: no tread is on two ways, nor within a metre of another
    // way's; the entries begin twenty metres apart or more.
    for (i, a) in routes.iter().enumerate() {
        for b in &routes[i + 1..] {
            for p in a.stands.iter().filter(|l| !spray::is_pad(l)) {
                for q in b.stands.iter().filter(|l| !spray::is_pad(l)) {
                    assert!(
                        (p.top - q.top).abs() >= 100 || apart(rect(p), rect(q)) >= 100,
                        "{} and {} share ground at {:?} / {:?}",
                        a.name,
                        b.name,
                        rect(p),
                        rect(q)
                    );
                }
            }
            let (s, t) = (&a.stands[0], &b.stands[0]);
            assert!(
                apart(rect(s), rect(t)) >= 2000,
                "{} and {} start together",
                a.name,
                b.name
            );
        }
    }
}

/// The paper rules of every hop: a rise of 3.4 m at the most, a gap of 4.5 m
/// at the most, a stand of 3 m by 3 m at least, none in the den's way.
#[test]
fn every_hop_is_within_the_novice_on_paper() {
    let (lo, hi) = spray::mouth();
    for r in spray::routes() {
        for (i, pair) in r.stands.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let rise = b.top - a.top;
            let gap = apart(rect(a), rect(b));
            match r.hops[i] {
                Hop::Jump => {
                    assert!(
                        (-9000..=340).contains(&rise),
                        "{}: hop {i}: a rise of {rise}",
                        r.name
                    );
                    assert!(gap <= 450, "{}: hop {i}: a gap of {gap}", r.name);
                }
                // A walk over the ground from the last tread to the summit's.
                Hop::Walk => assert!(gap <= 600, "{}: the walk's {gap}", r.name),
            }
        }
        for (i, l) in r.stands.iter().enumerate() {
            if spray::is_pad(l) {
                continue;
            }
            assert!(
                l.x.1 - l.x.0 >= 300 && l.z.1 - l.z.0 >= 300,
                "{}: stand {i} is {:?}",
                r.name,
                rect(l)
            );
            let in_the_way = l.x.1 > lo[0] && l.x.0 < hi[0] && l.z.1 > lo[2] + 50 && l.z.0 < hi[2];
            assert!(!in_the_way, "{}: a tread in the den's mouth", r.name);
        }
    }
}

/// **A stand is over the land it stands on**: the ground under it is at or
/// under its top all over, and a way is a line of stones of the hill, each
/// a ledge: no tread is thicker than 6 m, none a sliver, none a column.
#[test]
fn every_stand_is_over_the_land_and_every_tread_is_a_ledge() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let land = layout::land();
    for h in spray::heaps() {
        for (b, l) in h.boxes.iter().zip(&h.stands) {
            let (w, t, d) = (
                cm(b.max.x) - cm(b.min.x),
                cm(b.max.y) - cm(b.min.y),
                cm(b.max.z) - cm(b.min.z),
            );
            assert!(
                w >= 300 && d >= 300 && (90..=600).contains(&t),
                "{w} x {t} x {d}"
            );
            // Nothing higher than the top over the stand.
            let mut x = l.x.0;
            while x <= l.x.1 {
                let mut z = l.z.0;
                while z <= l.z.1 {
                    assert!(
                        // 50: a hand's breadth more than the 35 it was at the
                        // fall's bed -- the ground's noise is not the same at
                        // the hill's new place (round 9: it moved).
                        ground(&land, x, z) <= l.top + 50,
                        "{}: the ground at ({x}, {z}) is over its stand ({})",
                        h.name,
                        l.top
                    );
                    z += 50;
                }
                x += 50;
            }
            // The stand is inside its box.
            assert!(l.x.0 >= cm(b.min.x) - 2 && l.x.1 <= cm(b.max.x) + 2);
            assert!(l.z.0 >= cm(b.min.z) - 2 && l.z.1 <= cm(b.max.z) + 2);
        }
    }
}

#[test]
fn every_box_is_thick_enough_and_clear_of_the_water() {
    let solids = spray::solids();
    println!("{} boxes", solids.len());
    assert!(solids.len() < BOXES, "{} boxes", solids.len());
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
    // The field is what the course's foot has left of it (`tests/underfall_course.rs`).
    println!("{} stones of the field", spray::stones().len());
    // Nothing of the way stands in the fall's water either.
    for s in spray::solids() {
        if s.material == sim::arena::Material::Water {
            continue;
        }
        let (a, b) = (cm(s.min.x), cm(s.max.x));
        let (c, d) = (cm(s.min.z), cm(s.max.z));
        let inside = b > wx.0 && a < wx.1 && d > wz.0 && c < wz.1;
        assert!(!inside, "a box in the fall's water: {a}..{b} {c}..{d}");
    }
}

/// **The field's stones are what the course left**: none is in the course's
/// way (the course's own stones are the foot of the fall), every one low.
#[test]
fn the_fields_stones_keep_clear_of_the_course() {
    let c = sim::underfall::course::course();
    for s in spray::stones() {
        let (x0, x1, z0, z1) = (cm(s.min.x), cm(s.max.x), cm(s.min.z), cm(s.max.z));
        for t in c.stands.iter().filter(|t| t.top < 3400) {
            let r = t.radius_at(FLOOR) + 300;
            let apart = x1 + 100 <= t.at.0 - r
                || x0 - 100 >= t.at.0 + r
                || z1 + 100 <= t.at.1 - r
                || z0 - 100 >= t.at.1 + r;
            assert!(
                apart,
                "a stone of the field at ({x0}, {z0}) is in the course's way"
            );
        }
    }
}

/// **Up**: every mover jumps every hop of every way.
#[test]
fn every_mover_climbs_every_route() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for r in spray::routes() {
            for (i, pair) in r.stands.windows(2).enumerate() {
                if let Err(e) = hop(&mut w, &pair[0], &pair[1], r.hops[i]) {
                    failed.push(format!("{}: {}: hop {i}: {e}", class.name(), r.name));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The den's way**: the bed, the foot's block, the spill and the porch,
/// jumped up and back by every mover.
#[test]
fn every_mover_reaches_the_porch_and_gets_back() {
    let r = spray::den_way();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for (i, pair) in r.stands.windows(2).enumerate() {
            if let Err(e) = hop(&mut w, &pair[0], &pair[1], r.hops[i]) {
                failed.push(format!("{}: up {i}: {e}", class.name()));
            }
        }
        for (i, pair) in r.stands.windows(2).enumerate().rev() {
            if let Err(e) = hop(&mut w, &pair[1], &pair[0], r.hops[i]) {
                failed.push(format!("{}: down {i}: {e}", class.name()));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **Down**: every hop back.
#[test]
fn every_mover_gets_back_down_every_route() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for r in spray::routes() {
            for (i, pair) in r.stands.windows(2).enumerate().rev() {
                if let Err(e) = hop(&mut w, &pair[1], &pair[0], r.hops[i]) {
                    failed.push(format!(
                        "{}: {}: back from {}: {e}",
                        class.name(),
                        r.name,
                        i + 1
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// A stand as the box a body stands on or is aimed at. A pad is ground, not
/// a block: as a place to start from it is its own height; as a place to
/// land on it is 1.2 m lower, so any landing on the ground round it, which
/// slopes, is on it or higher (a tread under it is not).
fn stand_box(l: &Ledge, landing: bool) -> Solid {
    if l.top == HILL_FLOOR {
        Ledge {
            top: HILL_FLOOR - 40,
            ..*l
        }
        .solid()
    } else if landing && spray::is_pad(l) {
        Ledge {
            top: l.top - 120,
            x: (l.x.0 - 40, l.x.1 + 40),
            z: (l.z.0 - 40, l.z.1 + 40),
        }
        .solid()
    } else {
        l.solid()
    }
}

/// The whole of a tread's box as the place to land: a stand is the best 3 by 3
/// of its top, and a body that comes down on the rest of it is on the tread.
fn landing_on(l: &Ledge) -> Solid {
    for w in spray::WAYS {
        for t in w.treads {
            if t.stand.0 == l.x && t.stand.1 == l.z && t.top == l.top {
                return Ledge {
                    x: t.x,
                    z: t.z,
                    top: t.top,
                }
                .solid();
            }
        }
    }
    stand_box(l, true)
}

fn hop(w: &mut World, from: &Ledge, to: &Ledge, how: Hop) -> Result<(), String> {
    let (a, b) = (
        pilot::local(w, stand_box(from, false)),
        pilot::local(w, stand_box(to, true)),
    );
    match how {
        Hop::Jump => {
            let c = pilot::local(w, landing_on(to));
            pilot::jump_accepting(w, a, b, c)
        }
        Hop::Walk => walk(w, from, to),
    }
}

/// Walk from the middle of `from`'s top to the middle of `to`'s, straight,
/// at a run, and come to stand on it (a pad is ground: its own height).
fn walk(w: &mut World, from: &Ledge, to: &Ledge) -> Result<(), String> {
    let o = w.map_origin();
    let m = |a: i32, b: i32| sim::arena::cm((a + b) / 2);
    let start = V3::new(
        m(from.x.0, from.x.1),
        sim::arena::cm(from.top),
        m(from.z.0, from.z.1),
    )
    .sub(o);
    let goal = V3::new(m(to.x.0, to.x.1), sim::arena::cm(to.top), m(to.z.0, to.z.1)).sub(o);
    let p = &mut w.players[0];
    p.pos = start;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    p.fall_over = start.y;
    p.ledge = sim::state::Ledge::NONE;
    p.health = p.health.max(1000);
    for _ in 0..900 {
        let at = w.players[0].pos;
        let (dx, dz) = (goal.x.sub(at.x), goal.z.sub(at.z));
        if sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() < Fx::ratio(8, 10).raw() {
            return if w.players[0].grounded && (cm(w.players[0].pos.y) - cm(goal.y)).abs() <= 120 {
                Ok(())
            } else {
                Err(format!(
                    "walked to the goal off its level: {:?} grounded {} goal y {}",
                    w.players[0].pos,
                    w.players[0].grounded,
                    cm(goal.y)
                ))
            };
        }
        let here = sim::math::atan2_turns(dz, dx).raw() as u16;
        w.advance([Input::looking_at(Input::W, here, 0), Input::new(0)]);
    }
    let at = w.players[0].pos.add(o);
    Err(format!(
        "never arrived: at ({}, {}, {})",
        cm(at.x),
        cm(at.y),
        cm(at.z)
    ))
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

/// The den is as wide as ever (8 m), 7 m high and 18 m deep.
#[test]
fn the_den_is_eight_by_seven_by_eighteen() {
    let (lo, hi) = spray::mouth();
    assert_eq!(hi[0] - lo[0], 800);
    assert_eq!(hi[1] - lo[1], 700);
    assert_eq!(hi[2] - lo[2], 1800);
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
    // Nor the land: it stays under the tunnel's floor.
    let land = layout::land();
    let mut z = lo[2];
    while z <= hi[2] {
        let mut x = lo[0];
        while x <= hi[0] {
            assert!(
                ground(&land, x, z) < lo[1],
                "land in the tunnel at ({x}, {z})"
            );
            x += 100;
        }
        z += 100;
    }
}

/// **The top says "next is there"**: from the summit, a clear line to the
/// middle of the fall's hole in the lid, and to its near edge.
#[test]
fn the_top_of_the_hill_looks_into_the_hole_in_the_lid() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let w = world(MOVERS[0]);
    let t = w.terrain();
    let o = w.map_origin();
    let m = |v: i32| sim::arena::cm(v);
    let land = layout::land();
    for way in spray::WAYS {
        let (cx, cz, cy) = way.cap;
        let from = V3::new(m(cx), m(cy + 170), m(cz)).sub(o);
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
                    // A stone of the line standing at the point looked at
                    // (the coil, round 13) is the hole being seen, not a
                    // wall in front of it: a box within 3 m of the point
                    // does not block the look.
                    let g3 = m(300).raw();
                    let at_the_point = to.x.raw() > s.min.x.raw() - g3
                        && to.x.raw() < s.max.x.raw() + g3
                        && to.y.raw() > s.min.y.raw() - g3
                        && to.y.raw() < s.max.y.raw() + g3
                        && to.z.raw() > s.min.z.raw() - g3
                        && to.z.raw() < s.max.z.raw() + g3;
                    if inside && !at_the_point {
                        blocked = Some((i, s.min, s.max));
                    }
                }
                // And the land itself.
                let g = ground(&land, cm(p.x.add(o.x)), cm(p.z.add(o.z)));
                if cm(p.y.add(o.y)) < g {
                    blocked = Some((i, p, p));
                }
            }
            assert!(
                blocked.is_none(),
                "{}: the line to ({x}, {z}) is blocked: {blocked:?}",
                way.name
            );
        }
    }
}

/// **The dive and the fall**: a body that runs off a tread -- any stand of any
/// way, from its middle and its two lowest corners -- and jumps (held, with
/// and without a dodge in the air at either of two moments) in any of eight
/// directions comes down on the hill, never in the lake and never dead: it
/// lands on the slope (the steepest of the crag is 2.4, so a leap off a ledge
/// falls about 7 m a square of the slope, 40 m at the worst, 800 of a 1000
/// health), slides or walks down, and is kept alive by the 9 m a fall is free
/// and the dome's gentler foot. Judged on where it ends after it has settled.
#[test]
fn a_dive_off_the_hill_is_survived() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's.
    }
    let land = layout::land();
    let mut dives: Vec<(i32, i32, i32)> = Vec::new();
    for h in spray::heaps() {
        for l in &h.stands {
            let mut pts = vec![((l.x.0 + l.x.1) / 2, (l.z.0 + l.z.1) / 2)];
            let mut corners = vec![
                (l.x.0 + 60, l.z.0 + 60),
                (l.x.0 + 60, l.z.1 - 60),
                (l.x.1 - 60, l.z.0 + 60),
                (l.x.1 - 60, l.z.1 - 60),
            ];
            corners.sort_by_key(|&(x, z)| ground(&land, x, z));
            pts.extend(corners.into_iter().take(2));
            for (x, z) in pts {
                dives.push((x, z, l.top));
            }
        }
    }
    let dirs: [(i32, i32); 8] = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let mut bad = Vec::new();
    let (mut runs, mut worst, mut worst_at, mut lakes) = (0u32, 1000, String::new(), 0u32);
    for class in MOVERS {
        let mut w = world(class);
        for &(x, z, t) in &dives {
            for &(dx, dz) in &dirs {
                // Outward only: three metres on is lower than the take-off.
                let on = |k: i32| ground(&land, x + 100 * k * dx, z + 100 * k * dz);
                if on(3) >= t - 100 {
                    continue;
                }
                for dodge_at in [None, Some(5), Some(25)] {
                    runs += 1;
                    let (health, end, lake) = dive(&mut w, (x, z, t), (dx, dz), dodge_at);
                    if lake {
                        lakes += 1;
                    }
                    if health < worst {
                        worst = health;
                        worst_at = format!(
                            "{}: ({x}, {z}) at {} m, ({dx}, {dz}), dodge {dodge_at:?}",
                            class.name(),
                            t / 100
                        );
                    }
                    if health <= 0 {
                        bad.push(format!(
                            "{}: ({x}, {z}) at {} m, direction ({dx}, {dz}), dodge {dodge_at:?}: \
                             health {health}, ended at ({}, {}, {}){}",
                            class.name(),
                            t / 100,
                            cm(end.x) / 100,
                            cm(end.y) / 100,
                            cm(end.z) / 100,
                            if lake { " in the lake" } else { "" }
                        ));
                    }
                }
            }
        }
    }
    println!(
        "{runs} dives, {} dead; {lakes} ended on the bed or in the pool; the least health left was {worst} ({worst_at})",
        bad.len()
    );
    assert!(
        bad.is_empty(),
        "{} of {runs} dives:\n{}",
        bad.len(),
        bad.iter().take(25).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// One dive: from `(x, z)` at height `t` (cm), running and jumping along `d`,
/// then left to settle. Returns the health it ends with, where it ends, and
/// whether that is in the water.
fn dive(
    w: &mut World,
    (x, z, t): (i32, i32, i32),
    d: (i32, i32),
    dodge_at: Option<u32>,
) -> (i32, V3, bool) {
    let o = w.map_origin();
    let at = V3::new(sim::arena::cm(x), sim::arena::cm(t), sim::arena::cm(z)).sub(o);
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
    p.ledge = sim::state::Ledge::NONE;
    p.health = 1000;
    let aim = sim::math::atan2_turns(Fx::from_int(d.1), Fx::from_int(d.0)).raw() as u16;
    let mut air = 0;
    let mut landed = 0;
    for f in 0..600 {
        let mut bits = if landed == 0 {
            Input::W | Input::SPACE
        } else {
            0
        };
        if dodge_at == Some(air) {
            bits |= Input::SHIFT;
        }
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
        if !w.players[0].grounded {
            air += 1;
        }
        if w.players[0].health <= 0 {
            break;
        }
        // Settled: on the ground, not moving, for a while.
        if f > 3 && air > 3 && w.players[0].grounded {
            landed += 1;
            if landed > 40 && w.players[0].vel.flat_len().raw() < Fx::ratio(1, 10).raw() {
                break;
            }
        } else {
            landed = 0;
        }
    }
    let end = w.players[0].pos.add(o);
    (w.players[0].health, end, cm(end.y) < -250)
}

/// **The stops for `camcheck`**, one line a route (metres; the height is the
/// stand's top and two metres, to look down from, so a stop is the stand and
/// not the roof over it): run
/// `cargo test --release -p sim --test fall_way -- --ignored --nocapture
/// camcheck_stops`, then
/// `cargo run --release -p view --example camcheck -- underfall "<a line>"`.
///
/// `landing` is the low end of each stand, where a person is who has just
/// jumped up onto it; `mid` its middle.
#[test]
#[ignore = "prints the camcheck stop lists"]
fn camcheck_stops() {
    for (name, along) in [("landing", 15), ("mid", 50)] {
        for (r, h) in spray::heaps().iter().enumerate() {
            let metres =
                |x: f32, z: f32, top: i32| format!("{x:.1},{z:.1},{:.1}", top as f32 / 100.0 + 2.0);
            let mut stops: Vec<String> = Vec::new();
            let mid = |l: &Ledge| {
                metres(
                    (l.x.0 + l.x.1) as f32 / 200.0,
                    (l.z.0 + l.z.1) as f32 / 200.0,
                    l.top,
                )
            };
            stops.push(mid(&h.entry));
            for (k, l) in h.stands.iter().enumerate() {
                // Along the stand from the end toward the one under it.
                let prev = if k == 0 { &h.entry } else { &h.stands[k - 1] };
                let (cx, cz) = (
                    (l.x.0 + l.x.1) as f32 / 200.0,
                    (l.z.0 + l.z.1) as f32 / 200.0,
                );
                let (px, pz) = (
                    (prev.x.0 + prev.x.1) as f32 / 200.0,
                    (prev.z.0 + prev.z.1) as f32 / 200.0,
                );
                let f = (50 - along) as f32 / 100.0;
                let (len_x, len_z) = (
                    (l.x.1 - l.x.0) as f32 / 100.0,
                    (l.z.1 - l.z.0) as f32 / 100.0,
                );
                let (dx, dz) = (px - cx, pz - cz);
                let n = (dx * dx + dz * dz).sqrt().max(0.01);
                let (x, z) = (cx + dx / n * len_x * f, cz + dz / n * len_z * f);
                stops.push(metres(x, z, l.top));
            }
            stops.push(mid(&h.exit));
            println!("ROUTE {r} {name}: {}", stops.join("; "));
        }
    }
}

/// **The boxes of the way up**, for looking at (and how many there are):
/// `cargo test --release -p sim --test fall_way -- --ignored --nocapture the_boxes`.
#[test]
#[ignore = "prints the box counts"]
fn the_boxes() {
    println!(
        "BOXES treads {} foot and blocks {} den {} stones {} total {}",
        spray::heaps().iter().map(|h| h.boxes.len()).sum::<usize>(),
        spray::blocks().len(),
        spray::den().len(),
        spray::stones().len(),
        spray::solids().len()
    );
}
