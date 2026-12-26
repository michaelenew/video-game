//! **Ground that breaks** (`sim::heave`,
//! `docs/design/exploration/0046_ground_that_breaks.md`), on the trial line of
//! `World::heave_range`: the ground stays as it was passed, two machines agree
//! about it, and every class that moves stands on it, walks it, jumps it and
//! shoots at it.
//!
//! `cargo test --release -p sim --test heave -- --nocapture` prints the steps
//! and the crossing times; `-- --ignored` the cost.

use sim::class::MOVERS;
use sim::heave::{self, Heave, RANGE_LINE};
use sim::state::World;
use sim::{Class, Fx, Input, V3, aim, bolt};

#[path = "clock/frame_clock.rs"]
mod frame_clock;

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn fx(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn range(class: Class) -> World {
    World::heave_range([class; 2])
}

fn run(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance(idle());
    }
}

/// The frames from setting out until the head is `s` metres along.
fn until(w: &mut World, s: f64) {
    while f(w.heave.head()) < s {
        w.advance(idle());
    }
}

/// The whole line broken and settled.
fn settled(class: Class) -> World {
    let mut w = range(class);
    let end = f(heave::length(RANGE_LINE));
    until(&mut w, end);
    run(&mut w, 300);
    w
}

/// A point `s` along the line and `across` metres off it (one side positive),
/// in the place's coordinates, on the ground's zero.
fn beside(w: &World, s: f64, across: f64) -> V3 {
    let (at, dir) = heave::along(RANGE_LINE, fx(s));
    let at = at.sub(w.map_origin());
    V3::new(
        fx(f(at.x) - f(dir.z) * across),
        Fx::ZERO,
        fx(f(at.z) + f(dir.x) * across),
    )
}

fn ground(w: &World, at: V3) -> f64 {
    f(w.terrain().relief_at(V3::new(at.x, fx(50.0), at.z)))
}

fn put(w: &mut World, seat: usize, at: V3) {
    let y = fx(ground(w, at));
    let p = &mut w.players[seat];
    p.pos = V3::new(at.x, y, at.z);
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = Fx::ZERO;
}

fn put_at(w: &mut World, seat: usize, s: f64, across: f64) {
    let at = beside(w, s, across);
    put(w, seat, at);
}

/// Spots over a band round the line, a metre or so apart.
fn band(w: &World, from: f64, to: f64) -> Vec<V3> {
    let mut out = Vec::new();
    let mut s = from;
    while s < to {
        for k in -28..=28 {
            out.push(beside(w, s, k as f64 * 0.73));
        }
        s += 1.1;
    }
    out
}

fn heights(w: &World, at: &[V3]) -> Vec<Fx> {
    let t = w.terrain();
    at.iter()
        .map(|p| t.relief_at(V3::new(p.x, fx(50.0), p.z)))
        .collect()
}

// ---------------------------------------------------------------------------

#[test]
fn what_has_been_passed_never_changes() {
    let mut a = range(Class::Champion);
    until(&mut a, 90.0);
    // The same burrower, stopped here.
    let mut b = a.clone();
    b.heave.held = true;
    let at = band(&a, 2.0, 200.0);
    let mut lifted = 0;
    for later in [1, 20, 80, 300, 700] {
        run(&mut a, later);
        run(&mut b, later);
        let (ha, hb) = (heights(&a, &at), heights(&b, &at));
        let stopped = b.terrain();
        for (k, (x, y)) in ha.iter().zip(&hb).enumerate() {
            if stopped
                .plate_at(V3::new(at[k].x, fx(50.0), at[k].z))
                .is_some()
            {
                lifted += 1;
                assert_eq!(x, y, "{:?} changed once the head went on", at[k]);
            }
        }
    }
    assert!(lifted > 3000, "only {lifted} asked on lifted ground");
    // And what has settled stays for good, however far the head goes: well
    // past the sixteen steps the record keeps.
    let mut c = range(Class::Champion);
    until(&mut c, 90.0);
    let near = band(&c, 2.0, 30.0);
    let then = heights(&c, &near);
    for _ in 0..12 {
        run(&mut c, 100);
        let now = heights(&c, &near);
        for (k, (was, is)) in then.iter().zip(&now).enumerate() {
            assert_eq!(was, is, "settled ground moved at {:?}", near[k]);
        }
    }
}

#[test]
fn a_memory_of_plates_changes_nothing() {
    let mut w = range(Class::Champion);
    let at = band(&w, 2.0, 120.0);
    for s in [20.0, 47.0, 80.0, 130.0] {
        until(&mut w, s);
        heave::remember(false);
        let without = heights(&w, &at);
        heave::remember(true);
        let first = heights(&w, &at);
        let again = heights(&w, &at);
        assert_eq!(without, first);
        assert_eq!(without, again);
    }
}

/// Buttons that keep both fighters moving, seeded.
fn busy(seed: u64, frames: u32) -> Vec<[Input; 2]> {
    let mut rng = 0x2545_f491_4f6c_dd1d_u64 ^ seed;
    (0..frames)
        .map(|k| {
            std::array::from_fn(|i| {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let mut bits = (rng & 0x1ff) as u16;
                bits |= Input::W;
                Input {
                    aim: ((k / 90 + i as u32) as u16).wrapping_mul(19000),
                    ..Input::new(bits)
                }
            })
        })
        .collect()
}

#[test]
fn a_rollback_lands_where_it_did() {
    for class in MOVERS {
        let mut w = range(class);
        for i in busy(1, 420) {
            w.advance(i);
        }
        let saved = w.clone();
        for i in busy(2, 30) {
            w.advance(i);
        }
        let first = w.checksum();
        let mut w = saved.clone();
        for i in busy(3, 30) {
            w.advance(i);
        }
        let mut w = saved.clone();
        for i in busy(2, 30) {
            w.advance(i);
        }
        assert_eq!(w.checksum(), first, "{class:?}");
        assert!(w.heave.line != 0);
    }
}

/// The steepest a plate's own plane is, rise over run, at a spot.
fn plate_slope(w: &World, at: V3) -> f64 {
    let t = w.terrain();
    let Some(m) = t.plate_at(V3::new(at.x, fx(50.0), at.z)) else {
        return 0.0;
    };
    let o = w.map_origin();
    let h = |dx: f64, dz: f64| f(m.at(fx(f(at.x) + f(o.x) + dx), fx(f(at.z) + f(o.z) + dz)));
    (h(0.5, 0.0) - h(-0.5, 0.0)).hypot(h(0.0, 0.5) - h(0.0, -0.5))
}

/// Stand a fighter at many spots before the head gets there and leave them:
/// they rise with their plate, grounded and unhurt the whole way, and do not
/// slide unless the plate itself is too steep to stand on.
#[test]
fn a_fighter_standing_on_a_plate_goes_up_and_down_with_it() {
    // The plates alone: thrown earth strikes, and a tree or a clod beside a
    // spot moves whoever stands there (`heave_clods.rs`).
    sim::heave::scenery::bare(true);
    let steepest = f(sim::tuning::terrain_steepest());
    let mut base = range(Class::Champion);
    until(&mut base, 18.0);
    let (mut stood, mut steep, mut rose) = (0, 0, 0.0f64);
    for class in MOVERS {
        let mut start = range(class);
        until(&mut start, 18.0);
        for k in 0..36 {
            let s = 34.0 + (k / 6) as f64 * 5.7;
            let across = [-7.9, -4.3, -1.1, 0.6, 3.2, 6.8][k % 6];
            let mut w = start.clone();
            let spot = beside(&w, s, across);
            put(&mut w, 0, spot);
            let health = w.players[0].health;
            let mut too_steep = false;
            // Off the floor only while thrown by the plate as it stops: one
            // hop, short and low (`a_rising_plate_that_stops_throws_..`).
            let (mut hops, mut off) = (0, 0);
            for frame in 0..560 {
                w.advance(idle());
                let p = w.players[0];
                // A hop beside a plate that stands well over this one ends
                // with its rim in the hands, as any hop there would.
                if p.ledge.is_some() {
                    assert!(hops == 1, "{class:?} {s} {across} hung unthrown");
                    break;
                }
                too_steep |= plate_slope(&w, p.pos) > steepest * 0.98;
                assert_eq!(p.health, health, "{class:?} {s} {across} hurt, {frame}");
                assert!(
                    f(p.pos.y) >= ground(&w, p.pos) - 0.05,
                    "{class:?} {s} {across} under the ground, {frame}"
                );
                if !too_steep {
                    if !p.grounded {
                        hops += (off == 0) as u32;
                        off += 1;
                        assert!(
                            hops == 1 && off < 60 && (off > 1 || p.vel.y > Fx::ZERO),
                            "{class:?} {s} {across} left the ground, {frame}"
                        );
                        assert!(
                            f(p.pos.y) - ground(&w, p.pos) < 1.4,
                            "{class:?} {s} {across} flung, {frame}"
                        );
                    } else {
                        off = 0;
                        assert!(
                            (f(p.pos.y) - ground(&w, p.pos)).abs() < 0.05,
                            "{class:?} {s} {across} off the ground, {frame}"
                        );
                    }
                    assert_eq!(
                        (p.pos.x, p.pos.z),
                        (spot.x, spot.z),
                        "{class:?} {s} {across} slid, {frame}"
                    );
                }
                rose = rose.max(f(p.pos.y));
            }
            stood += 1;
            steep += too_steep as usize;
        }
    }
    println!("{stood} spots, {steep} on a plate too steep to stand on; highest {rose:.2} m");
    assert!(rose > 3.0, "nobody was lifted: {rose}");
    assert!(steep * 3 < stood, "{steep} of {stood} too steep");
}

/// The aim that walks from `from` towards `to`.
fn heading(from: V3, to: V3) -> u16 {
    let a = (f(to.z) - f(from.z)).atan2(f(to.x) - f(from.x));
    (a / std::f64::consts::TAU * 65536.0).rem_euclid(65536.0) as u16
}

/// Walk seat 0 from `across` metres one side of the line to as far the other,
/// jumping or not. The frames it took, or none in `limit`.
fn cross(w: &mut World, s: f64, side: f64, jumps: bool, limit: u32) -> Option<u32> {
    let (from, to) = (beside(w, s, side * 22.0), beside(w, s, -side * 22.0));
    put(w, 0, from);
    let health = w.players[0].health;
    let aim = heading(from, to);
    let mut held = false;
    for frame in 0..limit {
        let p = w.players[0];
        // Pressed afresh from the ground, held while rising.
        held = jumps && ((p.grounded && !held) || (held && (p.grounded || f(p.vel.y) > 0.0)));
        let bits = Input::W | if held { Input::SPACE } else { 0 };
        w.advance([
            Input {
                aim,
                ..Input::new(bits)
            },
            Input::new(0),
        ]);
        let p = w.players[0];
        // A flying clod on the way may strike, and nothing else.
        // Flying earth and a falling tree may strike on the way, and nothing
        // else may.
        let lost = health - p.health;
        let (clod, tree) = (
            sim::tuning::heave_clod_damage(),
            sim::tuning::heave_tree_damage(),
        );
        assert!(
            (0..=3).any(|c| lost == c * clod || lost == c * clod + tree),
            "hurt {lost} at {s} m"
        );
        assert!(
            f(p.pos.y) >= ground(w, p.pos) - 0.05,
            "inside the ground at {s} m, side {side}, frame {frame}: {:?} under {}",
            p.pos,
            ground(w, p.pos)
        );
        let d = (f(to.x) - f(from.x), f(to.z) - f(from.z));
        let gone = ((f(p.pos.x) - f(from.x)) * d.0 + (f(p.pos.z) - f(from.z)) * d.1)
            / (d.0 * d.0 + d.1 * d.1);
        if gone > 0.9 {
            return Some(frame + 1);
        }
    }
    None
}

#[test]
fn every_mover_walks_across_a_crossing_and_jumps_the_ridge_anywhere() {
    let end = f(heave::length(RANGE_LINE));
    let mut stuck = Vec::new();
    for class in MOVERS {
        let done = settled(class);
        let mut walk = (u32::MAX, 0u32);
        for c in heave::crossings(RANGE_LINE) {
            for side in [-1.0, 1.0] {
                for off in [-5.0, 0.0, 5.0] {
                    let s = c.at as f64 / 100.0 + off;
                    match cross(&mut done.clone(), s, side, false, 900) {
                        Some(n) => walk = (walk.0.min(n), walk.1.max(n)),
                        None => stuck.push(format!("{class:?} walking at {s} m from {side}")),
                    }
                }
            }
        }
        let mut jump = (u32::MAX, 0u32, 0u32, 0u32);
        let mut s = 16.0;
        while s < end - 16.0 {
            for side in [-1.0, 1.0] {
                // Settled ground.
                match cross(&mut done.clone(), s, side, true, 900) {
                    Some(n) => {
                        jump = (jump.0.min(n), jump.1.max(n), jump.2 + n, jump.3 + 1);
                    }
                    None => stuck.push(format!("{class:?} jumping at {s} m from {side}")),
                }
            }
            s += 6.5;
        }
        // As it passes: set off as the head comes up to where they cross.
        let mut passing = range(class);
        let mut s = 20.0;
        while s < end - 16.0 {
            for lead in [-14.0, -2.0, 8.0] {
                until(&mut passing, s + lead);
                for side in [-1.0, 1.0] {
                    match cross(&mut passing.clone(), s, side, true, 900) {
                        Some(n) => {
                            jump = (jump.0.min(n), jump.1.max(n), jump.2 + n, jump.3 + 1);
                        }
                        None => stuck.push(format!(
                            "{class:?} jumping as it passes, {s} m, lead {lead}, from {side}"
                        )),
                    }
                }
            }
            s += 17.0;
        }
        println!(
            "{class:?}: walks a crossing in {:.1} to {:.1} s; jumps the ridge in {:.1} to {:.1} s, \
             {:.1} on the middle, of {} ways",
            walk.0 as f64 / 60.0,
            walk.1 as f64 / 60.0,
            jump.0 as f64 / 60.0,
            jump.1 as f64 / 60.0,
            jump.2 as f64 / jump.3.max(1) as f64 / 60.0,
            jump.3,
        );
    }
    assert!(stuck.is_empty(), "{} stuck: {stuck:#?}", stuck.len());
}

/// The highest step between points a quarter of a metre apart, `from`..`to`
/// along the line.
fn highest_step(w: &World, from: f64, to: f64) -> (f64, f64) {
    let t = w.terrain();
    let h = |x: f64, z: f64| f(t.relief_at(V3::new(fx(x), fx(50.0), fx(z))));
    let mut worst = (0.0f64, from);
    let mut s = from;
    while s <= to {
        for k in -96..=96 {
            let p = beside(w, s, k as f64 * 0.25);
            let here = h(f(p.x), f(p.z));
            for (dx, dz) in [(0.25, 0.0), (0.0, 0.25)] {
                let d = (h(f(p.x) + dx, f(p.z) + dz) - here).abs();
                if d > worst.0 {
                    worst = (d, s);
                }
            }
        }
        s += 0.25;
    }
    worst
}

#[test]
fn a_crossing_settles_level_and_rises_like_the_rest() {
    let w = settled(Class::Champion);
    for c in heave::crossings(RANGE_LINE) {
        let (at, half) = (c.at as f64 / 100.0, c.half as f64 / 100.0);
        let (step, s) = highest_step(&w, at - half, at + half);
        println!("crossing at {at} m: highest step {step:.2} m (at {s:.1})");
        assert!(step <= 0.5, "{step:.2} m at {s:.1} m");
    }
    let end = f(heave::length(RANGE_LINE));
    let (step, s) = highest_step(&w, 0.0, end);
    println!("anywhere on the line: highest step {step:.2} m, at {s:.1} m");
    // The rise is the ridge's own there: only the settling is different.
    let mut w = range(Class::Champion);
    let at = heave::crossings(RANGE_LINE)[0].at as f64 / 100.0;
    until(&mut w, at + 6.0);
    run(&mut w, 30);
    let mut high = 0.0f64;
    for k in -20..=20 {
        high = high.max(ground(&w, beside(&w, at - 3.0, k as f64 * 0.5)));
    }
    assert!(high > 2.0, "the crossing never rose: {high:.2}");
}

#[test]
fn a_shot_stops_on_a_raised_plate_and_one_over_it_does_not() {
    let w = settled(Class::Champion);
    // The highest of the near half of the ridge.
    let (target, high) = band(&w, 25.0, 50.0)
        .into_iter()
        .map(|p| (p, ground(&w, p)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    assert!(high > 2.0, "{high}");
    let from = V3::new(fx(f(target.x)), fx(high * 0.5), fx(f(target.z) + 15.0));
    assert!(ground(&w, from) < 0.1, "starting on the flat");
    let dir = V3::new(Fx::ZERO, Fx::ZERO, fx(-1.0));
    let t = w.terrain();
    let hit = aim::floor_on_line(from, dir, fx(40.0), &t).expect("the plate stops it");
    assert!(f(hit) <= 15.0, "{}", f(hit));
    let over = V3::new(from.x, fx(8.0), from.z);
    assert_eq!(aim::floor_on_line(over, dir, fx(40.0), &t), None);
    // And a shot in flight: a fire bolt along each line.
    let flies = |at: V3| {
        let mut w = w.clone();
        put_at(&mut w, 0, 4.0, 30.0);
        put_at(&mut w, 1, 4.0, -30.0);
        bolt::light(&mut w.bolts, 0, at, dir);
        let mut gone = f(at.z);
        for _ in 0..200 {
            w.advance(idle());
            match w.bolts.iter().flatten().next() {
                Some(b) => gone = f(b.pos.z),
                None => break,
            }
        }
        f(at.z) - gone
    };
    let (low, clear) = (flies(from), flies(over));
    println!("a bolt at the plate flew {low:.1} m, one over it {clear:.1} m");
    assert!(low < 16.0, "through the plate: {low}");
    assert!(clear > low + 3.0, "{clear} against {low}");
}

#[test]
fn the_record_is_small_and_a_stopped_head_leaves_plates_settling() {
    // Twenty-eight, and twelve for where it was broken out of.
    // Forty, and twelve since a hole can be dragged into a slot: where each
    // of the five was dragged to, and whether the last still is.
    assert!(std::mem::size_of::<Heave>() <= 52);
    println!(
        "Heave {} bytes, World {}",
        std::mem::size_of::<Heave>(),
        std::mem::size_of::<World>()
    );
    let mut w = range(Class::Champion);
    until(&mut w, 40.0);
    w.heave.held = true;
    let at = band(&w, 30.0, 70.0);
    let then = heights(&w, &at);
    run(&mut w, 30);
    let later = heights(&w, &at);
    assert_ne!(then, later, "nothing went on");
    run(&mut w, 400);
    let done = heights(&w, &at);
    run(&mut w, 400);
    assert_eq!(heights(&w, &at), done);
}

/// What a frame of the range costs, against the same place without a line:
/// thread CPU time, the best of five runs of six hundred frames, two fighters
/// walking and jumping about the broken ridge.
#[test]
#[ignore]
fn cost() {
    let start = settled(Class::Champion);
    let mut start = start;
    put_at(&mut start, 0, 40.0, 6.0);
    put_at(&mut start, 1, 44.0, -6.0);
    let script = busy(7, 600);
    for class in MOVERS {
        let mut on = settled(class);
        put_at(&mut on, 0, 40.0, 6.0);
        put_at(&mut on, 1, 44.0, -6.0);
        let mut off = on.clone();
        off.heave = Heave::NONE;
        put_at(&mut off, 0, 40.0, 6.0);
        put_at(&mut off, 1, 44.0, -6.0);
        let time = |from: &World| {
            (0..5)
                .map(|_| {
                    let mut w = from.clone();
                    let mut near = 0;
                    let t = frame_clock::now();
                    for i in &script {
                        w.advance(*i);
                        near += w
                            .players
                            .iter()
                            .take(2)
                            .filter(|p| start.heave.near(p.pos.x, p.pos.z))
                            .count();
                    }
                    let ns = t.elapsed_ns() / script.len() as u128;
                    std::hint::black_box((w.checksum(), near));
                    ns
                })
                .min()
                .unwrap()
        };
        let (with, without) = (time(&on), time(&off));
        sim::heave::scenery::bare(true);
        let plates = time(&on);
        sim::heave::scenery::bare(false);
        println!(
            "{class:?}: {with} ns a frame on broken ground, {plates} ns with its plates alone, \
             {without} ns without a line"
        );
    }
}

// ---------------------------------------------------------------------------
// Edges to grab
// ---------------------------------------------------------------------------

/// A plate's edge with low ground under it, as `ledge_near` finds it from a
/// body in the air beside it, and where that body was.
fn a_hold(w: &World, at: V3) -> Option<(V3, sim::arena::Edge)> {
    let t = w.terrain();
    let low = ground(w, at);
    let pos = V3::new(at.x, fx(low + 0.3), at.z);
    let e = t.ledge_near(
        pos,
        sim::tuning::ledge_reach_low(),
        sim::tuning::ledge_reach_high(),
        sim::tuning::ledge_reach(),
        sim::tuning::ledge_depth(),
    )?;
    e.of_a_plate().then_some((pos, e))
}

/// Every plate edge to be had from a band of the line, a few apart.
fn holds_about(w: &World, from: f64, to: f64) -> Vec<(V3, sim::arena::Edge)> {
    let mut out: Vec<(V3, sim::arena::Edge)> = Vec::new();
    for at in band(w, from, to) {
        if let Some((pos, e)) = a_hold(w, at)
            && out
                .iter()
                .all(|(_, o)| (f(o.at.x) - f(e.at.x)).hypot(f(o.at.z) - f(e.at.z)) > 2.0)
        {
            out.push((pos, e));
        }
    }
    out
}

/// Put seat 0 in the air at `pos`, falling, facing into the edge.
fn drop_beside(w: &mut World, pos: V3) {
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = false;
    p.fall_over = Fx::ZERO;
    p.ledge_regrab = 0;
}

/// Into the wall of `edge`, held.
fn into(edge: sim::arena::Edge) -> Input {
    Input {
        aim: heading(edge.normal, V3::ZERO),
        ..Input::new(Input::W)
    }
}

#[test]
fn a_raised_plates_edge_is_held_and_climbed() {
    let mut highest = 0.0f64;
    for class in MOVERS {
        let done = settled(class);
        let holds = holds_about(&done, 20.0, 190.0);
        assert!(holds.len() > 10, "{class:?}: only {} edges", holds.len());
        let (mut caught, mut climbed) = (0, 0);
        for (pos, _) in &holds {
            let mut w = done.clone();
            let health = w.players[0].health;
            drop_beside(&mut w, *pos);
            w.advance(idle());
            if !w.players[0].ledge.is_some() {
                continue;
            }
            caught += 1;
            let e = w.players[0].ledge.edge;
            assert!(e.of_a_plate());
            highest = highest.max(f(e.at.y) - ground(&w, *pos));
            run(&mut w, 30);
            let p = w.players[0];
            let depth = f(sim::tuning::ledge_depth());
            assert!(
                (f(p.pos.y) - (f(p.ledge.edge.at.y) - depth)).abs() < 0.05,
                "not hanging"
            );
            assert!(f(p.pos.y) >= ground(&w, p.pos) - 0.05, "inside the ground");
            if !w.terrain().room_on_top(p.ledge.edge) {
                continue;
            }
            for _ in 0..120 {
                w.advance([into(e), Input::new(0)]);
                if !w.players[0].ledge.is_some() {
                    break;
                }
            }
            let p = w.players[0];
            assert_eq!(p.health, health);
            if !p.ledge.is_some() && f(p.pos.y) > f(e.at.y) - 0.6 {
                climbed += 1;
            }
        }
        println!(
            "{class:?}: {} edges, {caught} caught, {climbed} climbed",
            holds.len()
        );
        assert_eq!(
            caught,
            holds.len(),
            "{class:?}: an edge found is not caught"
        );
        assert!(
            climbed * 10 > caught * 8,
            "{class:?}: {climbed} of {caught}"
        );
    }
    println!("highest rim over the ground a body caught it from: {highest:.2} m");
}

#[test]
fn a_hold_goes_with_its_plate_and_is_let_go_when_the_edge_goes() {
    let (mut rode, mut lost, mut kept, mut furthest) = (0, 0, 0, 0.0f64);
    let mut start = range(Class::Champion);
    until(&mut start, 30.0);
    for _ in 0..12 {
        run(&mut start, 20);
        let head = f(start.heave.head());
        for (pos, edge) in holds_about(&start, head - 16.0, head + 2.0) {
            let mut w = start.clone();
            drop_beside(&mut w, pos);
            w.advance(idle());
            if !w.players[0].ledge.is_some() {
                continue;
            }
            let first = w.players[0].ledge.edge.at.y;
            let mut held = true;
            for _ in 0..300 {
                w.advance(idle());
                let p = w.players[0];
                assert!(
                    f(p.pos.y) >= ground(&w, p.pos) - 0.05,
                    "inside the ground: {:?} under {}, edge {:?}",
                    p.pos,
                    ground(&w, p.pos),
                    edge
                );
                if !p.ledge.is_some() {
                    held = false;
                    break;
                }
                let e = p.ledge.edge;
                let went = (f(e.at.y) - f(first)).abs();
                furthest = furthest.max(went);
                let below = ground(&w, p.pos);
                assert!(
                    f(p.pos.y) > below - 0.001,
                    "hung from what is no edge: {below} at {:?}",
                    p.pos
                );
                // Once caught and settled into the hang.
                assert!(
                    p.ledge.grip == sim::state::Grip::Catch
                        || (f(p.pos.y) - (f(e.at.y) - f(sim::tuning::ledge_depth()))).abs() < 0.05,
                    "came off the rim"
                );
            }
            if held {
                kept += 1;
            } else {
                lost += 1;
                run(&mut w, 120);
                let p = w.players[0];
                assert!(
                    p.grounded && !p.ledge.is_some(),
                    "not down again: {:?}",
                    p.pos
                );
            }
            rode += 1;
        }
    }
    println!(
        "{rode} holds on moving ground: {kept} kept, {lost} let go; a rim went {furthest:.2} m"
    );
    assert!(kept > 0 && lost > 0, "{kept} kept, {lost} let go");
    assert!(furthest > 0.5, "no hold moved: {furthest}");
}

// ---------------------------------------------------------------------------
// Thrown
// ---------------------------------------------------------------------------

/// The spots a fighter is stood on to be risen under.
fn spots(w: &World) -> Vec<V3> {
    let mut out = Vec::new();
    let mut s = 30.0;
    while s < 70.0 {
        for across in [-8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0] {
            out.push(beside(w, s, across));
        }
        s += 3.3;
    }
    out
}

/// A spell off the ground: the frame it began, how high the feet got over the
/// floor, and how long it was.
struct Hop {
    from: u32,
    high: f64,
    frames: u32,
}

fn hops(w: &mut World, frames: u32, input: impl Fn(u32) -> Input) -> Vec<Hop> {
    let mut out: Vec<Hop> = Vec::new();
    let mut off = false;
    for k in 0..frames {
        w.advance([input(k), Input::new(0)]);
        let p = w.players[0];
        if p.grounded || p.ledge.is_some() {
            off = false;
            continue;
        }
        let over = f(p.pos.y) - ground(w, p.pos);
        if !off {
            off = true;
            out.push(Hop {
                from: k,
                high: 0.0,
                frames: 0,
            });
        }
        let h = out.last_mut().unwrap();
        h.high = h.high.max(over);
        h.frames += 1;
    }
    out
}

#[test]
fn a_rising_plate_that_stops_throws_its_rider_once() {
    // The plates alone: thrown earth strikes, and a tree or a clod beside a
    // spot moves whoever stands there (`heave_clods.rs`).
    sim::heave::scenery::bare(true);
    for class in MOVERS {
        let mut start = range(class);
        until(&mut start, 18.0);
        let (mut thrown, mut small, mut highest, mut stood) = (0, 0, 0.0f64, 0);
        for spot in spots(&start) {
            let mut w = start.clone();
            put(&mut w, 0, spot);
            let health = w.players[0].health;
            let mut steep = false;
            let mut hop: Vec<Hop> = Vec::new();
            let mut off = false;
            for k in 0..600 {
                let before = ground(&w, spot);
                w.advance(idle());
                let p = w.players[0];
                assert_eq!(p.health, health, "{class:?} hurt by a hop");
                steep |= plate_slope(&w, p.pos) > f(sim::tuning::terrain_steepest()) * 0.98;
                if p.grounded {
                    off = false;
                    continue;
                }
                if !off {
                    off = true;
                    hop.push(Hop {
                        from: k,
                        high: 0.0,
                        frames: 0,
                    });
                    // Only a rising plate: never the slow settling.
                    if !steep {
                        assert!(
                            ground(&w, spot) > before && p.vel.y > Fx::ZERO,
                            "{class:?}: thrown by ground that was not rising"
                        );
                    }
                }
                let h = hop.last_mut().unwrap();
                h.high = h.high.max(f(p.pos.y) - ground(&w, p.pos));
                h.frames += 1;
            }
            if steep {
                continue;
            }
            stood += 1;
            assert!(hop.len() <= 1, "{class:?}: thrown {} times", hop.len());
            if let Some(h) = hop.first() {
                thrown += 1;
                highest = highest.max(h.high);
                small += (h.high >= 0.5 && h.high <= 1.0) as usize;
                assert!(
                    h.frames < 60,
                    "off the ground {} frames, from {}",
                    h.frames,
                    h.from
                );
            }
        }
        println!(
            "{class:?}: thrown from {thrown} of {stood} spots, {small} hops of 0.5 to 1 m, \
             the highest {highest:.2} m over the floor"
        );
        assert!(thrown > 8, "{class:?}: nobody thrown");
        assert!(small > 3, "{class:?}: no hop of the size meant: {small}");
        assert!(highest < 1.4, "{class:?}: flung {highest:.2} m");
    }
}

#[test]
fn a_fighter_busy_when_thrown_is_left_whole() {
    // The plates alone: thrown earth strikes, and a tree or a clod beside a
    // spot moves whoever stands there (`heave_clods.rs`).
    sim::heave::scenery::bare(true);
    let buttons = [
        Input::RIGHT,
        Input::LEFT,
        Input::SHIFT | Input::W,
        Input::CROUCH,
    ];
    for class in MOVERS {
        let mut start = range(class);
        until(&mut start, 18.0);
        // Spots that throw, and the frame they do it on.
        let thrown: Vec<(V3, u32)> = spots(&start)
            .into_iter()
            .filter_map(|spot| {
                let mut w = start.clone();
                put(&mut w, 0, spot);
                let h = hops(&mut w, 300, |_| Input::new(0));
                h.first().filter(|h| h.high > 0.4).map(|h| (spot, h.from))
            })
            .take(4)
            .collect();
        assert!(!thrown.is_empty());
        for (spot, when) in thrown {
            for bits in buttons {
                for lead in [1, 8, 20] {
                    let mut w = start.clone();
                    put(&mut w, 0, spot);
                    let health = w.players[0].health;
                    let at = when.saturating_sub(lead);
                    for k in 0..400 {
                        let held = if (at..at + 30).contains(&k) { bits } else { 0 };
                        w.advance([Input::new(held), Input::new(0)]);
                    }
                    let p = w.players[0];
                    assert_eq!(p.health, health, "{class:?} {bits:#x} hurt");
                    assert!(
                        (p.grounded || p.ledge.is_some()) && p.action.actionable(),
                        "{class:?} {bits:#x} lead {lead}: {:?}, grounded {}",
                        p.action,
                        p.grounded
                    );
                    // A dodge may carry them off an edge, which they catch.
                    if p.grounded {
                        w.advance([Input::new(Input::SPACE), Input::new(0)]);
                        run(&mut w, 2);
                        assert!(!w.players[0].grounded, "{class:?} {bits:#x}: cannot jump");
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// What else stands on a plate
// ---------------------------------------------------------------------------

/// The floor under a thing, and the thing, after each frame of a head going
/// by: never more than `near` apart, and lifted a good way.
fn goes_with(mut w: World, what: &str, at: impl Fn(&World) -> V3, near: f64) {
    let mut high = 0.0f64;
    for frame in 0..600 {
        w.advance(idle());
        let p = at(&w);
        let under = ground(&w, p);
        assert!(
            (f(p.y) - under).abs() <= near,
            "{what} at {} over ground at {under}, frame {frame}",
            f(p.y)
        );
        high = high.max(f(p.y));
    }
    println!("{what}: lifted to {high:.2} m");
    assert!(high > 1.5, "{what} was not lifted: {high:.2}");
}

/// The range with the head short of a spot it will lift well, and the spot.
fn before_a_rise(class: Class) -> (World, V3) {
    let done = settled(class);
    let spot = spots(&done)
        .into_iter()
        .max_by(|a, b| ground(&done, *a).total_cmp(&ground(&done, *b)))
        .unwrap();
    let mut w = range(class);
    until(&mut w, 18.0);
    put_at(&mut w, 1, 4.0, 30.0);
    put_at(&mut w, 0, 4.0, -30.0);
    let y = fx(ground(&w, spot));
    (w, V3::new(spot.x, y, spot.z))
}

#[test]
fn what_stands_on_a_plate_goes_with_it() {
    use sim::class::{Ghost, Mechanic, Shadow, Shield, Structure};

    // A planted stone, upright: it has no tilt to take. And a fighter on it.
    let (mut w, spot) = before_a_rise(Class::Elementalist);
    let stone = Structure {
        age: 600,
        ..Structure::raised(spot)
    };
    let mut slots = [None; sim::class::MAX_STRUCTURES];
    slots[0] = Some(stone);
    w.players[0].mechanic = Mechanic::Structures(slots);
    let p = &mut w.players[1];
    p.pos = V3::new(spot.x, stone.top(), spot.z);
    p.grounded = true;
    let health = p.health;
    let stone_at = |w: &World| match w.players[0].mechanic {
        Mechanic::Structures(s) => s[0].unwrap().at,
        _ => unreachable!(),
    };
    let mut ridden = w.clone();
    let mut off = 0;
    for frame in 0..600 {
        ridden.advance(idle());
        let p = ridden.players[1];
        let top = f(stone_at(&ridden).y) + f(stone.height());
        assert!(f(p.pos.y) >= top - 0.1, "in the stone, frame {frame}");
        off += (!p.grounded) as u32;
        assert_eq!(p.health, health);
    }
    let p = ridden.players[1];
    assert!(p.grounded, "not back on the stone");
    assert!(off < 60, "off it {off} frames");
    goes_with(w, "a stone", stone_at, 0.05);

    // A shield planted.
    let (mut w, spot) = before_a_rise(Class::Bulwark);
    w.players[0].mechanic = Mechanic::Shield(Shield::Planted {
        pos: spot,
        weight: Fx::ONE,
    });
    goes_with(
        w,
        "a planted shield",
        |w| match w.players[0].mechanic {
            Mechanic::Shield(Shield::Planted { pos, .. }) => pos,
            _ => unreachable!(),
        },
        0.05,
    );

    // The Reaver's shadow, waiting out on the field.
    let (mut w, spot) = before_a_rise(Class::ShadowReaver);
    w.players[0].mechanic = Mechanic::Shadow(Shadow {
        doing: Ghost::Waiting,
        ..Shadow::attending(spot, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO))
    });
    goes_with(
        w,
        "a shadow",
        |w| match w.players[0].mechanic {
            Mechanic::Shadow(s) => s.pos,
            _ => unreachable!(),
        },
        0.05,
    );

    // A pool of blood, a patch of claimed ground, a part lying.
    let (mut w, spot) = before_a_rise(Class::BloodMage);
    w.effects[0] = Some(sim::effects::Effect::pool(
        0,
        Class::BloodMage,
        0,
        spot,
        100_000,
    ));
    goes_with(w, "a pool", |w| w.effects[0].unwrap().pos, 0.05);
    let (mut w, spot) = before_a_rise(Class::BloodMage);
    sim::ground::lay(&mut w.ground, 0, spot, Fx::ONE, u16::MAX);
    goes_with(w, "a patch", |w| w.ground[0].at, 0.05);
    let (mut w, spot) = before_a_rise(Class::Champion);
    w.lay(sim::keep::Item::Egg(sim::monster::SpeciesId::GNATS), spot);
    goes_with(w, "an egg", |w| w.loose[0].unwrap().at, 0.05);

    // A small body lying where it fell, and a great one.
    let (mut w, spot) = before_a_rise(Class::Champion);
    w.critters.all[0] = sim::critter::Critter {
        pos: spot,
        state: sim::critter::is::PROWL,
        health: 10,
        ..sim::critter::Critter::EMPTY
    };
    goes_with(w, "a critter", |w| w.critters.all[0].pos, 0.05);
    let (mut w, spot) = before_a_rise(Class::Champion);
    let mut beast = sim::monster::Monster::new(sim::monster::SpeciesId::RIDGEBACK);
    beast.pos = spot;
    // Held down: a free one walks off the line to find somebody.
    beast.doing = sim::monster::Doing::Toppled { left: u16::MAX };
    w.monsters[0] = Some(beast);
    goes_with(
        w,
        "a creature held down",
        |w| w.monsters[0].unwrap().pos,
        0.05,
    );
}

#[test]
fn a_rollback_over_a_grab_a_throw_and_a_stone_lands_where_it_did() {
    use sim::class::{Mechanic, Structure};

    // A throw, with a stone planted by and a pool laid.
    let (mut w, spot) = before_a_rise(Class::Elementalist);
    let mut slots = [None; sim::class::MAX_STRUCTURES];
    slots[0] = Some(Structure {
        age: 600,
        ..Structure::raised(spot)
    });
    w.players[0].mechanic = Mechanic::Structures(slots);
    // The other rides the stone, and is thrown as its plate brakes.
    let p = &mut w.players[1];
    p.pos = V3::new(spot.x, slots[0].unwrap().top(), spot.z);
    p.grounded = true;
    let start = w.clone();
    let script = |w: &mut World| {
        let mut off = false;
        for i in busy(5, 30) {
            w.advance([i[0], Input::new(0)]);
            off |= !w.players[1].grounded;
        }
        for _ in 0..500 {
            w.advance(idle());
            off |= !w.players[1].grounded;
        }
        (w.checksum(), off)
    };
    let first = script(&mut start.clone());
    assert_eq!(script(&mut start.clone()), first);
    assert!(first.1, "nobody was thrown");

    // And a hold, caught and climbed.
    let done = settled(Class::Champion);
    let (pos, edge) = holds_about(&done, 20.0, 190.0)[0];
    let mut w = done.clone();
    drop_beside(&mut w, pos);
    run(&mut w, 1);
    assert!(w.players[0].ledge.is_some());
    let saved = w.clone();
    let climb = |w: &mut World| {
        for _ in 0..90 {
            w.advance([into(edge), Input::new(0)]);
        }
        w.checksum()
    };
    let first = climb(&mut w);
    let mut w = saved.clone();
    run(&mut w, 30);
    assert_eq!(climb(&mut saved.clone()), first);
}

/// A round begins on the line, as the first did, and not at the plane's marks.
#[test]
fn a_new_round_begins_as_the_first_did() {
    let first = range(MOVERS[0]);
    let mut w = first.clone();
    run(&mut w, 900);
    w.players[1].health = 0;
    let frames = (0..2000).find(|_| {
        w.advance(idle());
        w.players[0].rounds_won == 1 && w.players[1].health > 0
    });
    assert!(frames.is_some(), "no new round");
    for seat in 0..2 {
        assert_eq!(w.players[seat].pos, first.players[seat].pos, "seat {seat}");
        assert_eq!(
            w.players[seat].facing, first.players[seat].facing,
            "seat {seat}"
        );
    }
    assert_eq!(w.heave.line, RANGE_LINE);
    assert_eq!(w.heave.head(), first.heave.head());
    // And it sets out again.
    run(&mut w, 300);
    let mut again = first.clone();
    run(&mut again, 300);
    assert_eq!(w.heave.head(), again.heave.head());
}

/// A tape of the trial plays back: its line names the scene.
#[test]
fn a_tape_of_it_plays_back() {
    use sim::replay::{Scene, Start, Tape, Unfed};
    let play = |w: &mut World, frames: u32| {
        let mut tape = Tape::begin(w, "test");
        for [a, b] in busy(3, frames) {
            tape.record(w.frame, [a, b]);
            w.advance([a, b]);
        }
        tape.finish(w);
        tape
    };
    let fresh = range(MOVERS[0]);
    // And one begun by a restart, after a while of play.
    let mut played = fresh.clone();
    play(&mut played, 600);
    let restarted = played.restarted([MOVERS[1]; 2]);
    for mut w in [fresh, restarted] {
        let tape = play(&mut w, 1800);
        let read = Tape::from_text(&tape.to_text()).expect("reads");
        assert_eq!(read.start.scene, Some(Scene::Heave));
        assert!(read.start.to_line().contains("scene=heave"));
        let end = read.play(&mut Unfed, |_, _, _| {}).expect("plays");
        assert_eq!(read.matched(&end), Some(true));
        assert_eq!(end.state_checksum(), w.state_checksum());
    }
    // A line from before there was a scene to name reads as it did.
    let old = Start::parse("p1=champion p2=champion temper=0 seats=2").expect("reads");
    assert_eq!(old.scene, None);
    assert!(!old.to_line().contains("scene"));
}
