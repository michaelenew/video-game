//! **The way back up to the wreck** (round 10, `docs/world/water10/README.md`,
//! `underfall/scramble.rs`): the four faces of the way down have a scramble of
//! slabs of rock heaped against them at the west end, and the Novice, with the real
//! body, climbs from the plain to the landing's wreck by it, and comes down
//! again. Each hop is also a Novice's tier (rise 3.0 m, run 4.5 m).

use sim::arena::ArenaId;
use sim::underfall::{layout, scramble, wreck};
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

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

fn cm(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

fn at(w: &World) -> (i32, i32, i32) {
    let o = w.map_origin();
    let p = w.players[0].pos;
    (cm(p.x.add(o.x)), cm(p.y.add(o.y)), cm(p.z.add(o.z)))
}

/// Stand the Novice on the ground at map `(x, z)` centimetres, from `high`
/// metres up, facing nowhere in particular.
fn stand(w: &mut World, x: i32, z: i32, high: i32) {
    let o = w.map_origin();
    let from = V3::new(m(x).sub(o.x), Fx::from_int(high).sub(o.y), m(z).sub(o.z));
    let y = w.terrain().ground_under(from);
    let p = &mut w.players[0];
    p.pos = V3::new(from.x, y, from.z);
    p.vel = V3::ZERO;
    p.grounded = true;
    p.health = p.health.max(1000);
}

/// Walk to map `(x, z)` centimetres, hopping when the place ahead is higher
/// than the feet: the walk of somebody who sees a ledge. `Ok(frames)` on
/// arrival within a metre, or where it stopped.
fn walk_to(w: &mut World, to: (i32, i32), limit: u32) -> Result<u32, String> {
    let o = w.map_origin();
    // A jump is held while she rises: the held jump is the high one.
    let mut held = false;
    for f in 0..limit {
        let here = at(w);
        let (dx, dz) = (to.0 - here.0, to.1 - here.2);
        let d = ((dx as i64).pow(2) + (dz as i64).pow(2)).isqrt() as i32;
        if d < 100 {
            return Ok(f);
        }
        // What is ahead, a body's width on: higher than the feet by a step
        // or more means a hop.
        let ahead = V3::new(
            m(here.0 + dx * 120 / d.max(1)).sub(o.x),
            Fx::from_int(60).sub(o.y),
            m(here.2 + dz * 120 / d.max(1)).sub(o.z),
        );
        let up = cm(w.terrain().ground_under(ahead).add(o.y)) - here.1;
        let p = &w.players[0];
        if p.grounded {
            held = up > 40;
        } else if p.vel.y.raw() <= 0 {
            held = false;
        }
        let jump = if held { Input::SPACE } else { 0 };
        let aim = sim::math::atan2_turns(m(dz), m(dx)).raw() as u16;
        w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
    }
    Err(format!("stopped at {:?} on the way to {to:?}", at(w)))
}

/// The way up, waypoint by waypoint: the foot of the scramble, the top of
/// each slab, then the footing, the landing and the wreck's pieces.
fn way_up() -> Vec<(i32, i32)> {
    let mut line = vec![(-3800, 7700)];
    line.extend(scramble::SLABS.iter().map(|k| (k.x, k.z)));
    // Along the footing to the wreck's spear.
    line.push((-4500, 2900));
    line.push((-3700, 3100));
    line
}

/// **The Novice climbs from the plain to the wreck**, by the scramble, with
/// the real body, and is on the landing's height at the end.
#[test]
fn the_novice_climbs_back_to_the_wreck() {
    let mut w = novice();
    let line = way_up();
    stand(&mut w, line[0].0, line[0].1, 12);
    let mut frames = 0;
    for p in &line[1..] {
        frames += walk_to(&mut w, *p, 900).unwrap_or_else(|e| panic!("up: {e}"));
    }
    let end = at(&w);
    println!("the Novice climbs from the plain to the wreck in {frames} frames, ends at {end:?}");
    assert!(
        (end.1 - layout::LANDING_Y * 100).abs() <= 40,
        "ends at height {}",
        end.1
    );
    let d = ((end.0 - wreck::HULK.0 * 100).pow(2) as i64
        + (end.2 - wreck::HULK.1 * 100).pow(2) as i64)
        .isqrt();
    assert!(d < 700, "{d} cm from the wreck");
}

/// **And down again**: from the landing along the same line backwards, the
/// Novice walks off every slab and comes to the plain on its feet.
#[test]
fn the_novice_comes_back_down() {
    let mut w = novice();
    let mut line = way_up();
    line.reverse();
    stand(&mut w, line[0].0, line[0].1, 40);
    for p in &line[1..] {
        walk_to(&mut w, *p, 900).unwrap_or_else(|e| panic!("down: {e}"));
    }
    let end = at(&w);
    println!("down again, ends at {end:?}");
    assert!(end.1 < 300, "ends at height {}", end.1);
    assert!(w.players[0].grounded);
}

/// **Every hop is a Novice's**: each slab's top is no more than 3.0 m
/// over the last of its stair (or over the plain or terrace the stair begins
/// from), the edge to edge gap between neighbours is at most 4.5 m, and every
/// top is three metres across.
#[test]
fn every_slab_is_a_novice_tier() {
    let land = layout::land();
    let mut last: Option<&scramble::Slab> = None;
    for (k, b) in scramble::SLABS.iter().enumerate() {
        let first = k == 0 || scramble::SLABS[k - 1].on != b.on;
        let from = match (first, last) {
            (false, Some(p)) => p.top,
            _ => b.on.unwrap_or_else(|| cm(land.height(m(b.x), m(b.z)))),
        };
        assert!(b.top - from <= 300, "slab {k} rises {} cm", b.top - from);
        assert!(b.top > from, "slab {k} is not higher than what it follows");
        // Three metres across the way; 2.4 deep for the top slab of a stair
        // (round 11: it stands where the terrace below is only ten metres
        // wide, and a fast walker running off it over a deeper slab was
        // carried past that floor, `tests/underfall_catch.rs`).
        assert!(
            b.half >= 150 && b.wide >= 120,
            "slab {k}'s top is {} by {} cm",
            b.half * 2,
            b.wide * 2
        );
        if let (Some(p), false) = (last, first) {
            let d = (((b.x - p.x) as i64).pow(2) + ((b.z - p.z) as i64).pow(2)).isqrt() as i32;
            let gap = d - b.half - p.half;
            assert!(gap <= 450, "slab {k} is {gap} cm from the last");
        }
        last = Some(b);
    }
}

/// **The older heaps climb the three faces from the third terrace to the
/// landing** (and a fourth, to the Lip), a different way and in the first
/// look: from the third terrace to the landing by the heaps at `x` -21 with
/// the real body. The face between the plain and the third terrace has no
/// heap: it is what the scramble is for.
#[test]
fn the_heaps_climb_the_terraces() {
    use sim::underfall::debris;
    let mut w = novice();
    let o = w.map_origin();
    let mut line: Vec<(i32, i32)> = Vec::new();
    for level in [3usize, 2, 1] {
        let boxes = debris::flight_at(level, -21);
        let mut treads: Vec<_> = boxes
            .iter()
            .filter(|s| cm(s.max.x) - cm(s.min.x) >= 600)
            .collect();
        treads.sort_by_key(|s| s.max.y.raw());
        let x = treads
            .iter()
            .map(|s| (cm(s.min.x.add(o.x)) + cm(s.max.x.add(o.x))) / 2)
            .sum::<i32>()
            / treads.len() as i32;
        let front = treads.iter().map(|s| cm(s.max.z.add(o.z))).max().unwrap();
        if line.is_empty() {
            line.push((x, front + 400));
        } else {
            // On the terrace the last flight came up onto: along to this one.
            line.push((x, front + 400));
        }
        for t in &treads {
            line.push((x, cm(t.max.z.add(o.z)) - 90));
        }
        let back = treads.iter().map(|s| cm(s.min.z.add(o.z))).min().unwrap();
        line.push((x, back - 250));
    }
    stand(&mut w, line[0].0, line[0].1, 12);
    for p in &line[1..] {
        walk_to(&mut w, *p, 900).unwrap_or_else(|e| panic!("heaps: {e}"));
    }
    let end = at(&w);
    println!("by the heaps from the third terrace: ends {end:?}");
    assert!((end.1 - 3600).abs() <= 40, "ends at height {}", end.1);
}
