//! **The water ends where the ground climbs out of it** (2026-12-22,
//! `docs/world/water-bodies/README.md`): no ground is drawn under water and
//! called dry, so walking out of a lake the depth goes to nought with the
//! ground and never in a wall of water. A way's water within its banks is
//! held by a unit test in `valley/land.rs`.

use sim::Fx;
use sim::atlas::Atlas;

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// The ground and the water's surface over it at a metre's point, off the
/// pads (which hold no water).
fn at(a: &Atlas, x: i32, z: i32) -> Option<(f32, Option<f32>)> {
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    if a.pad_at(sim::atlas::lower_land(x, z)).is_some() {
        return None;
    }
    let s = a.land.as_ref()?.sample(x, z);
    Some((f(s.height), s.water.map(f)))
}

/// **No step in the water's depth but the ground's own**, between any two
/// points a metre apart on either map, to within 0.2 m: beside dry ground
/// the water is no deeper than the ground falls in that metre, and two wet
/// points hold one surface. So a body walking out of the water at any
/// bearing, anywhere, meets none. (What stands in the water is a box, and is
/// no part of this.)
#[test]
fn the_water_has_no_step_but_the_grounds_own() {
    for (name, a) in [
        ("underfall", sim::atlas::underfall()),
        ("valley", sim::atlas::valley()),
    ] {
        let (mut wet, mut worst) = (0, Vec::new());
        for z in a.lo.1.to_int()..a.hi.1.to_int() {
            for x in a.lo.0.to_int()..a.hi.0.to_int() {
                let Some((h, Some(s))) = at(a, x, z) else {
                    continue;
                };
                wet += 1;
                for (nx, nz) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
                    let Some((nh, next)) = at(a, nx, nz) else {
                        continue;
                    };
                    let step = match next {
                        Some(ns) => (ns - s).abs(),
                        None => (s - h) - (nh - h).abs(),
                    };
                    if step > 0.2 {
                        worst.push((step, x, z, nx, nz));
                    }
                }
            }
        }
        assert!(wet > 1000, "{name}: {wet} wet");
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        assert!(
            worst.is_empty(),
            "{name}: {} steps, the worst {:?}",
            worst.len(),
            &worst[..worst.len().min(12)]
        );
    }
}

/// **The two places it was seen**: a creature stood under drawn water on
/// ground the simulation called dry (east of x 27 at z 111.7, and west of
/// x -40 at z 132), 0.65 to 0.8 m below the lake.
#[test]
fn the_shallows_reach_their_banks_where_they_were_seen_short() {
    let a = sim::atlas::underfall();
    for (x, z) in [(27, 112), (30, 112), (32, 112), (-41, 132), (-43, 132)] {
        let (h, water) = at(a, x, z).expect("land");
        assert!(h < -0.2 && water.is_some(), "{x},{z}: {h} {water:?}");
    }
}
