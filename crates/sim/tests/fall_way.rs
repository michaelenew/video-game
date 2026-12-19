//! **The hill beside the great fall and what is left of the way up it**
//! (`sim::underfall::spray`; rebuilt on raised land 2026-12-18,
//! `docs/world/mound6`; **reshaped 2026-12-19, `docs/world/course8`**): the
//! hill is the spoil the collapse threw up, the dome and its two shoulders,
//! all of them a walk; the crag and its three ways of treads are gone (the
//! fall's course, `tests/underfall_course.rs`, does what they did). What
//! remains and is judged here: the land's own shape (the atlas floor is the
//! land), the den's way up to its porch (every mover jumps it up and back),
//! the den (a place a body walks into and out of), the stones in the spray,
//! and **what a fall off the den's way lands on**.
//!
//! A Novice's numbers (walk 7 m/s, a held jump 4.0 m high and about 6.3 m
//! long) with the margins the plan wanted: no rise over 3.4 m, no gap over
//! 4.5 m, a stand 3 by 3 m at the least.

mod pilot;

use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::layout;
use sim::underfall::spray::{self, FLOOR, Hop, Ledge};
use sim::{Class, Fx, Input, V3, World, valley};

/// The most boxes the hill's own things may be: the den's way, the den, the
/// stones.
const BOXES: usize = 60;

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



/// The land's height at a map point (cm), as the world has it.
fn ground(land: &sim::valley::land::Land, x: i32, z: i32) -> i32 {
    cm(land.height(sim::arena::cm(x), sim::arena::cm(z)))
}

#[test]
fn the_foot_is_sized_for_the_novice_on_paper() {
    // The foot: three rises of 3.3 m, the first clear of the water (the lake's
    // surface is at y 0), under the porch the den's mouth stands over.
    let foot = spray::foot();
    let mut under = FLOOR;
    for (i, l) in foot.iter().enumerate() {
        assert_eq!(l.top - under, spray::FOOT_RISE, "foot {i}");
        under = l.top;
    }
    assert!(foot[0].top > 0, "the first block is under water");
    let p = spray::porch();
    assert!(p.x.0 <= spray::MOUTH_X.0 && spray::MOUTH_X.1 <= p.x.1);
    assert_eq!(p.top, spray::porch_top());
    assert_eq!(p.top - FLOOR, 990);
}

/// **The hill is the land, and each mound's slope is stated**: the steepest a
/// mound gets is `1.5 h / r`. All three are a walk now (the spoil heap: under
/// the land's 1.05, by a margin), none sits at about 1.0 to 1.5 where a body
/// walks part way up and stops. No mound reaches the band of a rim or a
/// room's door (the Underfall has no room pads, and this asks).
#[test]
fn the_hill_is_a_walk_all_over() {
    let ms = layout::mounds();
    assert_eq!(ms.len(), 3, "the dome and its two shoulders; the crag is retired");
    let steepest: Vec<f32> = ms
        .iter()
        .map(|m| m.steepest().raw() as f32 / 65536.0)
        .collect();
    println!("steepest of each mound: {steepest:?}");
    for (m, s) in ms.iter().zip(&steepest) {
        assert!(
            *s <= 0.9,
            "a mound at ({}, {}) has a steepest of {s}: not a walk",
            m.x,
            m.z
        );
    }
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
                assert_eq!(atlas.relief_at(fx, fz).raw(), land.height(fx, fz).raw());
                let drawn = atlas.relief_at(fx, fz).to_f32_for_render();
                assert!((drawn - land.height(fx, fz).raw() as f32 / 65536.0).abs() < 1e-4);
                let there = t.relief_at(fx.sub(o.x), fz.sub(o.z)).add(o.y);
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
    // The field is what the course's foot has left of it: stones out where the
    // course does not stand (`tests/underfall_course.rs` holds the foot).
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
            assert!(apart, "a stone of the field at ({x0}, {z0}) is in the course's way");
        }
    }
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


/// A stand as the box a body stands on or is aimed at. A pad is ground, not
/// a block: as a place to start from it is its own height; as a place to
/// land on it is 1.2 m lower, so any landing on the ground round it, which
/// slopes, is on it or higher (a tread under it is not).
fn stand_box(l: &Ledge, _landing: bool) -> Solid {
    if l.top == FLOOR {
        Ledge {
            top: FLOOR - 40,
            ..*l
        }
        .solid()
    } else {
        l.solid()
    }
}

fn hop(w: &mut World, from: &Ledge, to: &Ledge, how: Hop) -> Result<(), String> {
    let (a, b) = (
        pilot::local(w, stand_box(from, false)),
        pilot::local(w, stand_box(to, true)),
    );
    match how {
        Hop::Jump => pilot::jump(w, a, b),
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


/// **The dive and the fall**: a body that runs off a stand of the den's way
/// -- from its middle and its two lowest corners -- and jumps (held, with and
/// without a dodge in the air at either of two moments) in any of eight
/// directions comes down on the lake's bed or the shore, never dead: the
/// fall is at most the porch's 9.9 m over the bed, 0.9 m past the 9 m a fall
/// is free. Judged on where it ends after it has settled.
#[test]
fn a_dive_off_the_dens_way_is_survived() {
    let land = layout::land();
    let mut dives: Vec<(i32, i32, i32)> = Vec::new();
    for l in &spray::den_way().stands {
        if spray::is_pad(l) {
            continue;
        }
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


/// **The boxes of the hill's own things**, for looking at (and how many
/// there are): `cargo test --release -p sim --test fall_way -- --ignored
/// --nocapture the_boxes`.
#[test]
#[ignore = "prints the box counts"]
fn the_boxes() {
    println!(
        "BOXES foot and blocks {} den {} stones {} total {}",
        spray::blocks().len(),
        spray::den().len(),
        spray::stones().len(),
        spray::solids().len()
    );
}
