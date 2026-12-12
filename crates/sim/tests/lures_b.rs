//! **Ideator B's lures** (`sim::underfall::lures_b`, rows `B1`..`B3` of
//! `docs/world/lures.md`): that they are on the map, stand clear of everything
//! that grows or covers, and -- the one thing that may not fail -- that every
//! mover can get in and **get out again**: the gallery behind the small fall,
//! the car up the Spire and back down, the lid's top walked to the brink, and
//! the cairns' way from the carcass to the quay.

use sim::arena::{ArenaId, Material, Solid};
use sim::atlas;
use sim::class::MOVERS;
use sim::drift::Drift;
use sim::underfall::lures_b as b;
use sim::underfall::{cover, growth, layout};
use sim::{Class, Fx, Input, V3, World, valley};

mod pilot;

fn world(c: Class) -> World {
    World::arrive(
        [c, c],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Stand fighter one at a map point (metres).
fn place(w: &mut World, x: f32, y: f32, z: f32) {
    let p = &mut w.players[0];
    p.pos = V3::new(
        Fx::ratio((x * 100.0) as i32, 100),
        Fx::ratio((y * 100.0) as i32, 100),
        Fx::ratio((z * 100.0) as i32, 100),
    );
    p.vel = V3::ZERO;
    p.grounded = true;
    p.health = 1000;
    p.fall_over = p.pos.y;
    p.ledge = sim::state::Ledge::NONE;
}

fn at(w: &World) -> (f32, f32, f32) {
    let p = w.players[0].pos;
    (f(p.x), f(p.y), f(p.z))
}

/// Walk toward a point until within a metre and a half, jumping when held up.
fn walk_to(w: &mut World, to: (f32, f32), frames: u32) -> Result<u32, String> {
    walk_seen(w, to, frames, &mut 0)
}

fn walk_seen(w: &mut World, to: (f32, f32), frames: u32, seen: &mut u16) -> Result<u32, String> {
    let mut stuck = 0;
    let mut last = at(w);
    for n in 0..frames {
        let (x, _, z) = at(w);
        let (dx, dz) = (to.0 - x, to.1 - z);
        if dx * dx + dz * dz < 2.25 {
            return Ok(n);
        }
        let aim = sim::math::atan2_turns(
            Fx::ratio((dz * 1000.0) as i32, 1000),
            Fx::ratio((dx * 1000.0) as i32, 1000),
        )
        .raw() as u16;
        let moved = (x - last.0).abs() + (z - last.2).abs();
        stuck = if moved < 0.02 { stuck + 1 } else { 0 };
        last = at(w);
        let keys = if stuck > 20 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
        *seen |= b::reached(w.players[0].pos);
        if w.players[0].health <= 0 {
            return Err(format!("died at {:?}", at(w)));
        }
    }
    Err(format!("did not arrive at {to:?}: at {:?}", at(w)))
}

fn over(a: &Solid, b: &Solid) -> bool {
    a.min.x.raw() < b.max.x.raw()
        && a.max.x.raw() > b.min.x.raw()
        && a.min.y.raw() < b.max.y.raw()
        && a.max.y.raw() > b.min.y.raw()
        && a.min.z.raw() < b.max.z.raw()
        && a.max.z.raw() > b.min.z.raw()
}

fn land() -> sim::valley::land::Land {
    layout::land()
}

#[test]
fn the_lures_are_on_the_map() {
    let l = land();
    let mine = b::solids(&l);
    let a = atlas::underfall();
    assert!(!mine.is_empty());
    for s in mine {
        assert!(a.solids.contains(s), "a box of the lures is on the map");
    }
    assert!(!a.drifts.is_empty(), "the car is on the map");
    println!(
        "B boxes: {} ({} bytes), drifts {} ({} bytes)",
        mine.len(),
        std::mem::size_of_val(mine),
        b::drifts(&l).len(),
        std::mem::size_of_val(b::drifts(&l))
    );
    // B1, B2 and B3's boxes alone.
    let spring = mine
        .iter()
        .filter(|s| f(s.min.z) > 90.0 && f(s.max.z) < 115.0 && f(s.min.x) > 55.0)
        .count();
    let spire = mine
        .iter()
        .filter(|s| f(s.min.z) > 305.0 || f(s.max.y) > 12.0)
        .count();
    println!(
        "  B1 {spring}, B2 {spire}, B3 {} (of {})",
        mine.len() - spring - spire,
        mine.len()
    );
    let water = mine
        .iter()
        .filter(|s| s.material == Material::Water)
        .count();
    println!("water boxes {water}");
    assert_eq!(water, 1);
}

#[test]
fn nothing_of_b_stands_in_what_grows_or_covers() {
    let l = land();
    let mine = b::solids(&l);
    let mut others: Vec<Solid> = growth::solids();
    others.extend(cover::solids(&l));
    for s in mine {
        for o in &others {
            assert!(
                !over(s, o),
                "a lure's box {:?}..{:?} stands in {:?}..{:?}",
                s.min,
                s.max,
                o.min,
                o.max
            );
        }
    }
}

#[test]
fn the_car_runs_clear_of_everything_but_its_own_quay() {
    let l = land();
    let a = atlas::underfall();
    let car = b::drifts(&l)[0];
    let mut sweep = car.solid;
    sweep.max = sweep.max.add(car.travel);
    for s in a.solids.iter() {
        if over(&sweep, s) {
            // Its own quay, the bridge at its head.
            let quay = s.max.y.raw() <= Fx::ratio(1, 100).raw() && s.min.y.raw() < 0;
            let bridge = s.min.y.raw() == Fx::from_int(layout::SHELF_TOP - 1).raw()
                && s.max.y.raw() == Fx::from_int(layout::SHELF_TOP).raw();
            assert!(
                quay || bridge,
                "the car's run meets {:?}..{:?} ({:?})",
                s.min,
                s.max,
                s.material
            );
        }
    }
}

/// The union of the rock boxes of B at a given top within `r` metres of a
/// point: one step or one top, whole, as a person sees it.
fn cluster(x: f32, z: f32, top: f32, r: f32) -> Solid {
    let l = land();
    let mut it = b::solids(&l).iter().filter(|s| {
        s.material == Material::Rock
            && (f(s.max.y) - top).abs() < 0.01
            && ((f(s.min.x) + f(s.max.x)) / 2.0 - x).abs() < r
            && ((f(s.min.z) + f(s.max.z)) / 2.0 - z).abs() < r
    });
    let mut u = *it.next().expect("a box there");
    for s in it {
        u.min = V3::new(
            u.min.x.min(s.min.x),
            u.min.y.min(s.min.y),
            u.min.z.min(s.min.z),
        );
        u.max = V3::new(u.max.x.max(s.max.x), u.max.y, u.max.z.max(s.max.z));
    }
    u
}

#[test]
fn every_mover_walks_into_the_gallery_and_out_of_it() {
    let (sx, sz) = (b::SPRING.0 as f32, b::SPRING.1 as f32);
    for c in MOVERS {
        for (side, wx) in [("west", sx - 8.0), ("east", sx + 8.0)] {
            let mut w = world(c);
            place(&mut w, sx, 1.1, sz - 14.0);
            for _ in 0..4 {
                w.advance([Input::new(0), Input::new(0)]);
            }
            let mut seen = 0;
            for p in [(wx, sz - 8.0), (wx, sz - 2.0), (sx, sz - 1.0)] {
                walk_seen(&mut w, p, 600, &mut seen).unwrap_or_else(|e| {
                    panic!("{c:?} cannot walk into the gallery by the {side} end to {p:?}: {e}")
                });
            }
            assert!(seen & 1 != 0, "{c:?} reached the gallery's cue");
            // Out the other end.
            let ox = 2.0 * sx - wx;
            for p in [(ox, sz - 2.0), (ox, sz - 9.0), (sx, sz - 14.0)] {
                walk_to(&mut w, p, 600).unwrap_or_else(|e| {
                    panic!("{c:?} cannot walk out of the gallery to {p:?}: {e}")
                });
            }
            assert!(w.players[0].health >= 1000, "{c:?} unhurt");
        }
    }
}

#[test]
fn every_mover_climbs_the_spring_and_comes_off_it() {
    let (sx, sz) = (b::SPRING.0 as f32, b::SPRING.1 as f32);
    let l = land();
    let _ = &l;
    for c in MOVERS {
        // Ground, step, step, the top: each hop on its own, as the valley's
        // climbs are walked.
        let ground = Solid::cm([8700, -300, 9900], [9300, 100, 10600], Material::Rock);
        let s1 = cluster(sx + 13.0, sz + 3.0, 3.0, 2.6);
        let s2 = cluster(sx + 10.0, sz + 6.0, 5.0, 2.6);
        let top = cluster(sx + 2.0, sz + 5.0, 8.0, 7.0);
        assert!(
            f(s1.max.y) > 2.5 && f(s1.max.y) < 3.5,
            "first step {}",
            f(s1.max.y)
        );
        assert!(
            f(s2.max.y) > 4.5 && f(s2.max.y) < 5.5,
            "second step {}",
            f(s2.max.y)
        );
        assert!(f(top.max.y) > 7.5, "the top {}", f(top.max.y));
        let mut w = world(c);
        for (k, (from, to)) in [(ground, s1), (s1, s2), (s2, top)].into_iter().enumerate() {
            pilot::jump(&mut w, from, to)
                .unwrap_or_else(|e| panic!("{c:?} cannot make hop {k} up the Spring: {e}"));
        }
        // Off it, every way and from the middle of each side, with and
        // without the jump held: the worst is a seven-metre fall.
        for (px, pz) in [(sx, sz + 2.0), (sx - 5.0, sz + 2.0), (sx + 5.0, sz + 2.0)] {
            for k in 0..8 {
                for jump in [false, true] {
                    let mut w = world(c);
                    place(&mut w, px, 8.0, pz);
                    let (dx, dz): (f32, f32) = [
                        (1.0, 0.0),
                        (0.7, 0.7),
                        (0.0, 1.0),
                        (-0.7, 0.7),
                        (-1.0, 0.0),
                        (-0.7, -0.7),
                        (0.0, -1.0),
                        (0.7, -0.7),
                    ][k];
                    let aim = sim::math::atan2_turns(
                        Fx::ratio((dz * 1000.0) as i32, 1000),
                        Fx::ratio((dx * 1000.0) as i32, 1000),
                    )
                    .raw() as u16;
                    let keys = Input::W | if jump { Input::SPACE } else { 0 };
                    for _ in 0..150 {
                        w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
                    }
                    let (x, y, z) = at(&w);
                    assert!(
                        w.players[0].health >= 975 && y < 5.5,
                        "{c:?} off ({px},{pz}) toward {k} (jump {jump}): health {} at {x},{y},{z}",
                        w.players[0].health
                    );
                }
            }
        }
    }
}

/// **Down the Spire**: stood on the bridge, wait for the car to come to its
/// head, step on, be carried to the foot, and walk off on to the quay.
fn ride_down(w: &mut World, d: &Drift) -> Result<(), String> {
    place(w, 115.0, layout::SHELF_TOP as f32, 317.0);
    let head = |w: &World| {
        let k = w.frame.wrapping_add(d.phase as u32) % d.period();
        k >= (d.wait + d.go) as u32 + 20 && k < (d.wait + d.go + d.stay) as u32 - 90
    };
    for _ in 0..d.period() * 2 {
        if head(w) {
            break;
        }
        w.advance([Input::new(0), Input::new(0)]);
    }
    if !head(w) {
        return Err("the car never came to its head".into());
    }
    walk_to(w, (109.5, 317.0), 120).map_err(|e| format!("on to the car: {e}"))?;
    // Carried, still, to the foot, a little after it has come to rest.
    for _ in 0..d.period() {
        let k = w.frame.wrapping_add(d.phase as u32) % d.period();
        w.advance([Input::new(0), Input::new(0)]);
        if k < d.wait as u32 && k > 30 {
            break;
        }
    }
    let (_, y, _) = at(w);
    if y > 1.0 {
        return Err(format!("not at the foot: {y}"));
    }
    walk_to(w, (101.0, 317.0), 240).map_err(|e| format!("off the car: {e}"))?;
    walk_to(w, (88.0, 317.0), 240).map_err(|e| format!("off the quay: {e}"))?;
    let (_, y, _) = at(w);
    if y > 0.2 {
        return Err(format!("not off the quay: {y}"));
    }
    Ok(())
}

#[test]
fn every_mover_rides_the_spire_up_and_down() {
    let l = land();
    let car = b::drifts(&l)[0];
    for c in MOVERS {
        let mut w = world(c);
        // The quay from the lake bed.
        place(&mut w, 88.0, -0.7, 317.0);
        for _ in 0..4 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        walk_to(&mut w, (101.0, 317.0), 600)
            .unwrap_or_else(|e| panic!("{c:?} cannot walk up on to the quay: {e}"));
        let (_, y, _) = at(&w);
        assert!(y > -0.3, "{c:?} on the quay: {y}");
        // Up.
        let mut w = world(c);
        pilot::ride(&mut w, &car, b::bridge())
            .unwrap_or_else(|e| panic!("{c:?} cannot ride up: {e}"));
        assert!(b::reached(w.players[0].pos) & (1 << 8) != 0 || at(&w).1 > 189.0);
        // And down, from where it was left.
        let mut w = world(c);
        ride_down(&mut w, &car).unwrap_or_else(|e| panic!("{c:?} cannot ride down: {e}"));
    }
}

#[test]
fn every_mover_walks_the_lid_to_the_brink_and_back() {
    let top = layout::SHELF_TOP as f32;
    // Round the rent's east and far rims, six or more metres out from its
    // outline, to the great fall's brink.
    let path = [
        (125.0, 322.0),
        (137.0, 360.0),
        (148.0, 400.0),
        (150.0, 440.0),
        (138.0, 472.0),
        (126.0, 496.0),
        (110.0, 522.0),
        (100.0, 548.0),
        (94.0, 590.0),
        (50.0, 594.0),
        (14.0, 594.0),
        (0.0, 592.0),
    ];
    for c in MOVERS {
        let mut w = world(c);
        place(&mut w, 117.0, top, 317.0);
        let mut seen = 0u16;
        for (k, p) in path.iter().enumerate() {
            walk_seen(&mut w, *p, 900, &mut seen)
                .unwrap_or_else(|e| panic!("{c:?} on the lid, leg {k} to {p:?}: {e}"));
            assert!(at(&w).1 > top - 1.0, "{c:?} is still on the lid at leg {k}");
        }
        assert!(seen & (1 << 9) != 0, "{c:?} passed the rim cue");
        assert!(seen & (1 << 10) != 0, "{c:?} reached the brink cue");
        // And back to the bridge by the way it came.
        for p in path.iter().rev().skip(1).chain([(117.0, 317.0)].iter()) {
            walk_to(&mut w, *p, 900)
                .unwrap_or_else(|e| panic!("{c:?} on the lid, back to {p:?}: {e}"));
        }
        assert!(
            b::reached(w.players[0].pos) & (1 << 8) != 0,
            "back at the car"
        );
    }
}

#[test]
fn every_mover_walks_the_cairns_from_the_carcass_to_the_quay() {
    for c in MOVERS {
        let mut w = world(c);
        place(&mut w, 88.0, 1.1, 100.0);
        for _ in 0..4 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        let mut seen = 0u16;
        let mut prev = (88.0f32, 100.0f32);
        for (k, &(x, z, _)) in b::CAIRNS.iter().enumerate() {
            let (cx, cz) = (x as f32, z as f32);
            let (dx, dz) = (cx - prev.0, cz - prev.1);
            let len = (dx * dx + dz * dz).sqrt();
            let (ux, uz) = (dx / len, dz / len);
            // To a point four metres short of it, then past it on its right,
            // as a walker goes by a cairn rather than into it.
            let near = (cx - 4.5 * ux, cz - 4.5 * uz);
            let past = (cx - 4.5 * uz, cz + 4.5 * ux);
            walk_seen(&mut w, near, 1500, &mut seen)
                .unwrap_or_else(|e| panic!("{c:?} cannot walk to cairn {k}: {e}"));
            walk_seen(&mut w, past, 600, &mut seen)
                .unwrap_or_else(|e| panic!("{c:?} cannot walk by cairn {k}: {e}"));
            prev = (cx, cz);
        }
        walk_to(&mut w, (101.0, 317.0), 900)
            .unwrap_or_else(|e| panic!("{c:?} cannot walk on to the quay: {e}"));
        for k in 2..=6 {
            assert!(seen & (1 << k) != 0, "{c:?} reached cairn {k}");
        }
        // And back home to the carcass.
        walk_to(&mut w, (88.0, 100.0), 2500)
            .unwrap_or_else(|e| panic!("{c:?} cannot walk back: {e}"));
    }
}

/// Does the segment `a`..`b` pass through the box (the slab test)?
fn crosses(a: (f32, f32, f32), c: (f32, f32, f32), s: &Solid) -> bool {
    let (lo, hi) = (
        (f(s.min.x), f(s.min.y), f(s.min.z)),
        (f(s.max.x), f(s.max.y), f(s.max.z)),
    );
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (a, c, lo, hi) in [
        (a.0, c.0, lo.0, hi.0),
        (a.1, c.1, lo.1, hi.1),
        (a.2, c.2, lo.2, hi.2),
    ] {
        let d = c - a;
        if d.abs() < 1e-6 {
            if a < lo || a > hi {
                return false;
            }
        } else {
            let (u, v) = ((lo - a) / d, (hi - a) / d);
            t0 = t0.max(u.min(v));
            t1 = t1.min(u.max(v));
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

#[test]
fn each_cairn_is_in_sight_of_the_next() {
    // From a standing eye (1.7 m) beside each cairn to the top of the next,
    // nothing of the map stands between them: not the cover, not a plant, not
    // another cairn. The first is seen from the carcass, the last from the
    // quay's end of the lake.
    let l = land();
    let a = atlas::underfall();
    let mine = b::solids(&l);
    let ground = |x: i32, z: i32| (l.height(Fx::from_int(x), Fx::from_int(z)).raw() >> 16) as f32;
    let mut pts: Vec<(f32, f32, f32)> = vec![(88.0, 1.1 + 1.7, 100.0)];
    for &(x, z, h) in b::CAIRNS.iter() {
        pts.push((x as f32, ground(x, z) + h as f32, z as f32));
    }
    for w in pts.windows(2) {
        let (from, to) = (w[0], w[1]);
        let eye = if from.1 > 3.0 {
            (
                from.0 + 4.5,
                ground(from.0 as i32, from.2 as i32) + 1.7,
                from.2 + 1.5,
            )
        } else {
            from
        };
        for s in a.solids.iter() {
            if mine.contains(s)
                && ((f(s.min.x) - to.0).abs() < 6.0 && (f(s.min.z) - to.2).abs() < 6.0)
            {
                continue; // the one looked at
            }
            if mine.contains(s)
                && ((f(s.min.x) - from.0).abs() < 6.0 && (f(s.min.z) - from.2).abs() < 6.0)
            {
                continue; // the one stood by
            }
            assert!(
                !crosses(eye, to, s),
                "{eye:?} to {to:?} is blocked by {:?}..{:?}",
                s.min,
                s.max
            );
        }
    }
}
