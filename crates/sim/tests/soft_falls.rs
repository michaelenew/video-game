//! **A fall into water, and a fall in the Underfall** (2026-12-24, the owner's
//! own run of the 23rd): `World::fall_softened`. Two drops of 37 m off the Lip
//! into three quarters of a metre of water cost 693 and 694 of 1,000, a third of
//! 28 m 468; and both their deaths came just after one.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::state::landing_damage_over;
use sim::{Class, Fx, Input, V3, World, tuning, valley, water};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn world(class: Class, arena: ArenaId) -> World {
    let mut w = World::arrive([class; 2], valley::Journey::default(), arena, None, 1);
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}

/// Player one let go at a map point, `from` metres up, their fall counted from
/// `footing`: what the landing took, what it would have by the old rule, and
/// how deep the water was where they came down. `None` if they caught a ledge.
fn dropped(w: &World, x: f32, z: f32, from: f32, footing: f32) -> Option<(i32, i32, f32)> {
    let mut w = w.clone();
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new(fx(x).sub(o.x), fx(from).sub(o.y), fx(z).sub(o.z));
    p.vel = V3::ZERO;
    p.grounded = false;
    p.falling_from(fx(footing).sub(o.y));
    let full = p.health;
    for _ in 0..900 {
        let was = w.players[0];
        let lowest = w.terrain().lowest();
        w.advance([Input::default(); 2]);
        let now = w.players[0];
        let old = landing_damage_over(&was, &now, lowest);
        if now.grounded || water::afloat(&now, &w.terrain()) {
            let depth = water::wet(&w.terrain(), now.pos).map_or(0.0, |d| f(d.depth));
            return Some((full - now.health, old, depth));
        }
    }
    None
}

fn drop_from(w: &World, x: f32, z: f32, from: f32, footing: f32) -> (i32, i32, f32) {
    dropped(w, x, z, from, footing).expect("came down")
}

#[test]
fn the_owners_three_drops_into_the_shallows_cost_little() {
    let w = world(Class::Champion, ArenaId::UNDERFALL);
    for (x, z, footing, was) in [
        (-10.3, 130.7, 36.0, 693),
        (-8.7, 133.0, 36.0, 694),
        (-19.2, 133.1, 27.0, 468),
    ] {
        let (paid, old, depth) = drop_from(&w, x, z, footing - 6.0, footing);
        println!(
            "({x}, {z}) from {footing} into {depth:.2} m: {paid}, by the old rule {old}, that night {was}"
        );
        assert!((old - was).abs() < 25, "the same drop: {old} against {was}");
        assert!(paid * 5 < old && paid <= 150, "{paid} of {old}");
    }
}

/// Deeper water never costs more, and there is no step at the depth where a
/// body begins to swim: that was free, and a hand's depth less cost it all.
#[test]
fn the_deeper_the_water_the_less_a_fall_costs() {
    let w = world(Class::Champion, ArenaId::UNDERFALL);
    let mut by_depth: Vec<(f32, i32)> = Vec::new();
    for z in (126..620).step_by(3) {
        for x in [-60, -44, -30, -12, 12, 40] {
            let Some((paid, old, depth)) = dropped(&w, x as f32, z as f32, 30.0, 36.0) else {
                continue;
            };
            // Only what came down on the bed or the water, not on a stone.
            if depth > 0.0 && (old == 0 || old > 600) {
                by_depth.push((depth, paid));
            }
        }
    }
    by_depth.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!(
        "{} drops, {:?} .. {:?}",
        by_depth.len(),
        by_depth[0],
        by_depth.last()
    );
    assert!(by_depth.len() > 60, "{}", by_depth.len());
    assert!(by_depth[0].0 < 0.4 && by_depth.last().unwrap().0 > 2.0);
    for pair in by_depth.windows(2) {
        // A few points either way: the bed is a little lower where it is deeper.
        assert!(pair[1].1 <= pair[0].1 + 12, "{pair:?}");
    }
    assert!(by_depth.iter().filter(|d| d.0 > 1.6).all(|d| d.1 == 0));
}

/// No fall in the Underfall takes more than a third of a whole bar, from any
/// height, for anybody; and one that costs less than that costs what it did.
#[test]
fn no_fall_in_the_underfall_takes_more_than_a_third() {
    for class in MOVERS {
        let w = world(class, ArenaId::UNDERFALL);
        let most = tuning::health_of(class) * tuning::fall_most() / 100;
        // On to the dry Lip.
        let floor = f(w
            .terrain()
            .ground_under(V3::new(fx(-21.0), fx(60.0), fx(23.8))));
        for up in [5.0f32, 12.0, 20.0, 40.0, 90.0] {
            let (paid, old, _) = drop_from(&w, -21.0, 23.8, floor + up, floor + up);
            println!("{class:?} {up} m: {paid} (was {old})");
            assert_eq!(paid, old.min(most), "{class:?} from {up}");
        }
    }
    assert!(tuning::fall_most() <= 34);
}

/// Everywhere else dry ground costs what it did.
#[test]
fn a_dry_fall_in_the_valley_costs_what_it_did() {
    let w = world(Class::Champion, ArenaId::HEARTH);
    let o = w.map_origin();
    let at = w.players[0].pos.add(o);
    let (x, y, z) = (f(at.x), f(at.y), f(at.z));
    let (paid, old, depth) = drop_from(&w, x, z, y + 30.0, y + 30.0);
    assert_eq!(depth, 0.0);
    assert!(old > 400, "{old}");
    assert_eq!(paid, old);
}
