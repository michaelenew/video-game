//! **The west way** (round 11, `docs/world/line11/README.md`): dry land under
//! the line a walker takes from the landing basin to the fall.

use sim::arena::ArenaId;
use sim::tuning as t;
use sim::underfall::layout;
use sim::{Class, Fx, Input, V3, World, valley};

fn novice() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}

fn cmf(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

fn here(w: &World) -> (i32, i32, i32) {
    let o = w.map_origin();
    let p = w.players[0].pos;
    (cmf(p.x.add(o.x)), cmf(p.y.add(o.y)), cmf(p.z.add(o.z)))
}

fn flat(a: (i32, i32, i32), b: (i32, i32)) -> i32 {
    (((a.0 - b.0) as i64).pow(2) + ((a.2 - b.1) as i64).pow(2)).isqrt() as i32
}

/// Water over the ground at a map point, centimetres, stone counted (as
/// `underfall_water.rs` measures it).
fn depth_at(w: &World, x: i32, z: i32) -> i32 {
    let ground = w.terrain();
    let o = w.map_origin();
    let (lx, lz) = (m(x).sub(o.x), m(z).sub(o.z));
    let Some(d) = ground.water_depth_at(sim::atlas::lower_land(lx, lz)) else {
        return 0;
    };
    let relief = ground.relief_at(sim::atlas::lower_land(lx, lz));
    let surface = relief.add(d);
    let top = ground
        .ground_under(V3::new(lx, surface.add(t::water_climb_out()), lz))
        .max(relief);
    cmf(surface.sub(top))
}

#[test]
fn the_west_way_is_dry_under_the_line() {
    let w = novice();
    let mut worst = (0, (0, 0));
    for pair in layout::WEST_WAY.windows(2) {
        let len = (((pair[1].0 - pair[0].0) as i64).pow(2)
            + ((pair[1].1 - pair[0].1) as i64).pow(2))
        .isqrt() as i32;
        for k in 0..=len / 50 {
            let x = pair[0].0 + (pair[1].0 - pair[0].0) * k * 50 / len.max(1);
            let z = pair[0].1 + (pair[1].1 - pair[0].1) * k * 50 / len.max(1);
            let d = depth_at(&w, x, z);
            if d > worst.0 {
                worst = (d, (x, z));
            }
        }
    }
    println!("deepest water over the west way: {worst:?}");
    assert!(worst.0 <= cmf(t::water_knee()), "{worst:?}");
}

fn growth_height(p: (i32, i32)) -> i32 {
    sim::underfall::growth::height(p.0, p.1)
}

fn put(w: &mut World, x: i32, y: i32, z: i32) {
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new(m(x).sub(o.x), m(y).sub(o.y), m(z).sub(o.z));
    p.vel = V3::ZERO;
    p.grounded = true;
    p.health = p.health.max(1000);
}

fn swimming(w: &World) -> bool {
    sim::water::afloat(&w.players[0], &w.terrain())
}

fn wet_under(w: &World) -> i32 {
    let ground = w.terrain();
    sim::water::wet(&ground, w.players[0].pos).map_or(0, |wet| cmf(wet.depth))
}

fn step_toward(w: &mut World, to: (i32, i32), frame: u32) {
    let (x, _, z) = here(w);
    let (dx, dz) = (m(to.0 - x), m(to.1 - z));
    let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
    let jump = if frame % 90 == 89 { Input::SPACE } else { 0 };
    w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
}

/// **The real Novice walks the west way from the landing basin to the apron
/// and never swims**: held forward along the line, with the odd hop, the
/// deepest water over its feet no deeper than the knee.
#[test]
fn the_novice_walks_the_west_way_from_the_basin_to_the_apron() {
    let mut w = novice();
    let line = &layout::WEST_WAY;
    put(&mut w, line[0].0, growth_height(line[0]), line[0].1);
    let (mut deepest, mut frames) = (0, 0);
    for goal in &line[1..] {
        let (mut best, mut since) = (i32::MAX, 0);
        for f in 0..3000 {
            frames += 1;
            deepest = deepest.max(wet_under(&w));
            assert!(
                !swimming(&w),
                "swam at {:?} on the way to {goal:?}",
                here(&w)
            );
            let d = flat(here(&w), *goal);
            if d < 150 {
                break;
            }
            if d < best - 20 {
                best = d;
                since = f;
            }
            assert!(
                f - since <= 240,
                "held up at {:?} on the way to {goal:?}",
                here(&w)
            );
            step_toward(&mut w, *goal, f);
        }
    }
    let end = here(&w);
    println!("the west way: {frames} frames, deepest {deepest} cm, ends at {end:?}");
    assert!(deepest <= cmf(t::water_knee()), "waded {deepest} cm");
    assert!(
        flat(end, (layout::APRON.x, layout::APRON.z)) <= layout::APRON.radius + 150,
        "ended {end:?}, not at the apron"
    );
}

/// **It is land, not a sliver**: from the line, at every 4 m of it from the
/// shallows on, dry ground at least 8 m across the way (a body wades the
/// knee, so 'dry' is under the knee of water), and the ground along it
/// never lower than 0.5 m over the lake's surface at the middle.
#[test]
fn the_west_way_is_a_strip_of_land_not_a_sliver() {
    let w = novice();
    let ground = w.terrain();
    let o = w.map_origin();
    let mut narrowest = (i32::MAX, (0, 0));
    let mut lowest = (i32::MAX, (0, 0));
    for pair in layout::WEST_WAY.windows(2).skip(3) {
        let len = (((pair[1].0 - pair[0].0) as i64).pow(2)
            + ((pair[1].1 - pair[0].1) as i64).pow(2))
        .isqrt() as i32;
        let (dx, dz) = (
            (pair[1].0 - pair[0].0) as f64 / len as f64,
            (pair[1].1 - pair[0].1) as f64 / len as f64,
        );
        for k in 0..len / 400 {
            let (cx, cz) = (
                pair[0].0 + (dx * (k * 400) as f64) as i32,
                pair[0].1 + (dz * (k * 400) as f64) as i32,
            );
            // across the way, in half metres, both sides, while dry
            let mut width = 0;
            for side in [-1, 1] {
                let mut s = 0;
                while s < 4000 {
                    let (x, z) = (
                        cx + (side as f64 * -dz * s as f64) as i32,
                        cz + (side as f64 * dx * s as f64) as i32,
                    );
                    if depth_at(&w, x, z) > 0 {
                        break;
                    }
                    s += 50;
                }
                width += s;
            }
            if width < narrowest.0 {
                narrowest = (width, (cx, cz));
            }
            let (lx, lz) = (m(cx).sub(o.x), m(cz).sub(o.z));
            let h = cmf(ground.relief_at(sim::atlas::lower_land(lx, lz)).add(o.y));
            if h < lowest.0 {
                lowest = (h, (cx, cz));
            }
        }
    }
    println!("narrowest dry width {narrowest:?}, lowest ground on the line {lowest:?}");
    assert!(
        narrowest.0 >= 800,
        "dry only {} cm across at {:?}",
        narrowest.0,
        narrowest.1
    );
    assert!(
        lowest.0 >= 50,
        "ground {} cm over the lake at {:?}",
        lowest.0,
        lowest.1
    );
}
