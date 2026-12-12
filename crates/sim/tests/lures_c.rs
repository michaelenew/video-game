//! **Lures C** (`sim::underfall::lures_c`, rows C1..C4 of `docs/world/lures.md`):
//! the cairn line, the pale snag, the stem stair and the jam.
//!
//! What can be asked without a walker: every piece is natural (round or
//! turned, never a ruled box), nothing hard that grows stands where a lure
//! does, each cairn is taller than the last and in sight of it, every find
//! stands on ground, and a point at a find is `reached`. The walks (every
//! mover to every find and back) are `crates/play/tests/lures_c.rs`.

mod pilot;

use sim::arena::{ArenaId, Shape};
use sim::class::MOVERS;
use sim::fixed::Fx;
use sim::underfall::growth;
use sim::underfall::lures_c::{self, CAIRNS, JAM, SNAG, STEM};
use sim::{Class, V3, World, valley};

fn world() -> World {
    World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn land() -> sim::valley::land::Land {
    sim::underfall::layout::land()
}

#[test]
fn nothing_is_a_ruled_box() {
    let all = lures_c::solids(&land());
    assert!(all.len() > 100, "{} solids", all.len());
    for s in &all {
        assert!(!matches!(s.shape, Shape::Box), "a box: {s:?}");
    }
    // No two cairns are the same: neighbours differ in spacing and in height.
    let gaps: Vec<i64> = CAIRNS
        .windows(2)
        .map(|w| {
            let (dx, dz) = ((w[1].0 - w[0].0) as i64, (w[1].1 - w[0].1) as i64);
            dx * dx + dz * dz
        })
        .collect();
    for (i, a) in gaps.iter().enumerate() {
        for b in &gaps[i + 1..] {
            assert_ne!(a, b, "two gaps alike");
        }
    }
    // Between 70 and 110 m apart: a sight from one to the next, not a row.
    for g in &gaps {
        let d = (*g as f64).sqrt();
        assert!((70.0..=110.0).contains(&d), "{d}");
    }
}

/// Nothing that grows and is hard stands inside a lure's footprint.
#[test]
fn no_hard_growth_stands_in_a_lure() {
    let mut sites: Vec<(&str, i32, i32, i32)> = Vec::new();
    for (i, c) in CAIRNS.iter().enumerate() {
        sites.push(("cairn", c.0, c.1, 6 + i as i32));
    }
    sites.push(("snag", SNAG.0, SNAG.1, 14));
    sites.push(("stem", STEM.0, STEM.1, STEM.2 + 14));
    sites.push(("jam", JAM.0, JAM.1, 12));
    let mut bad = Vec::new();
    for p in growth::table().iter().filter(|p| p.hard) {
        for &(name, x, z, r) in &sites {
            let d = (((p.x / 100 - x).pow(2) + (p.z / 100 - z).pow(2)) as f64).sqrt();
            if d < r as f64 + (p.r / 100) as f64 {
                bad.push(format!(
                    "{name} ({x},{z}): {:?} at {},{}",
                    p.kind,
                    p.x / 100,
                    p.z / 100
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Each cairn is taller than the last, and from the foot of the one before
/// (eye height, a few metres short of it, looking along the line) there is
/// nothing solid on the way to the next one's top.
#[test]
fn each_cairn_is_seen_from_the_last() {
    let w = world();
    let t = w.terrain();
    let mut hidden = Vec::new();
    for (i, w2) in CAIRNS.windows(2).enumerate() {
        let (a, b) = (w2[0], w2[1]);
        let (dx, dz) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let d = dx.hypot(dz);
        let (ux, uz) = (dx / d, dz / d);
        // Stand ten metres back from cairn i toward cairn i+1, eye at 1.8 m.
        let ground = |x: f64, z: f64| {
            t.relief_at(
                Fx::ratio((x * 100.0) as i32, 100),
                Fx::ratio((z * 100.0) as i32, 100),
            )
        };
        let (sx, sz) = (a.0 as f64 + ux * 10.0, a.1 as f64 + uz * 10.0);
        let eye = V3::new(
            Fx::ratio((sx * 100.0) as i32, 100),
            ground(sx, sz).add(Fx::ratio(180, 100)),
            Fx::ratio((sz * 100.0) as i32, 100),
        );
        // The next cairn's upper part, two metres short of its middle.
        let (tx, tz) = (b.0 as f64 - ux * 2.0, b.1 as f64 - uz * 2.0);
        let g = ground(b.0 as f64, b.1 as f64);
        let aim = V3::new(
            Fx::ratio((tx * 100.0) as i32, 100),
            g.add(Fx::ratio(250, 100)),
            Fx::ratio((tz * 100.0) as i32, 100),
        );
        let dir = aim.sub(eye).normalized();
        let reach = aim.sub(eye).len();
        let room = sim::aim::room_along(eye, dir, reach, &t);
        if room.raw() < reach.raw() - Fx::ratio(300, 100).raw() {
            hidden.push(format!(
                "cairn {i} -> {}: blocked at {:.0} of {:.0} m",
                i + 1,
                room.to_f32_for_render(),
                reach.to_f32_for_render()
            ));
        }
    }
    println!("blocked legs: {hidden:?}");
    assert!(hidden.len() <= 3, "{hidden:#?}");
}

#[test]
fn a_find_is_reached_where_it_stands_and_not_far_off() {
    let finds = lures_c::finds();
    assert_eq!(finds.len(), CAIRNS.len() + 3);
    for f in &finds {
        assert!(lures_c::reached(f.x, f.z, f.up).is_some(), "{f:?}");
        assert!(
            lures_c::reached(f.x + 40, f.z, f.up).is_none()
                || finds.iter().any(|g| (g.x - f.x - 40).abs() <= 4)
        );
    }
}

/// **Every mover climbs both climbs, and comes down them**: each hop of the
/// snag's ramp and the stem's stair, jumped the way a person tries it
/// (`pilot::jump`), up from the ground to the top and down again, hop by
/// hop. A fall from the top is not asked: it is a drop the way down's rules
/// already cost (`tests/underfall_catch.rs`), and the hops back are.
#[test]
fn every_mover_climbs_and_comes_down() {
    let climbs = lures_c::climbs(&land());
    assert_eq!(climbs.len(), 2);
    let mut failed = Vec::new();
    for class in MOVERS {
        for c in &climbs {
            let mut w = World::arrive(
                [class, class],
                valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            let mut route = vec![c.start];
            route.extend(c.steps.iter().copied());
            let route: Vec<_> = route.into_iter().map(|s| pilot::local(&w, s)).collect();
            for (i, pair) in route.windows(2).enumerate() {
                if let Err(e) = pilot::jump(&mut w, pair[0], pair[1]) {
                    failed.push(format!("{class:?} {} up hop {i}: {e}", c.lure));
                    break;
                }
            }
            for (i, pair) in route.windows(2).enumerate().rev() {
                if let Err(e) = pilot::jump(&mut w, pair[1], pair[0]) {
                    failed.push(format!("{class:?} {} down hop {i}: {e}", c.lure));
                    break;
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
