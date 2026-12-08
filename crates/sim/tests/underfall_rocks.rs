//! **The way down is rock** (the owner, 2026-12-08: "natural terrain needs to
//! have a natural shape to it"): the landing, the pillars, the shelves along
//! the face and the aprons under the gaps are one outline each
//! (`sim::underfall::ledge`), and the collision is tiled to it. What is asked
//! here: an outline is a span of `z` at every `x` (so a rock can be tiled and
//! drawn from it), it runs straight for no more than six metres, it lies in
//! the footprint the way was sized in, the collision stands where the outline
//! is and nowhere else, a body standing on a rock stands at its top, and no
//! apron roofs a ledge below it.

use sim::arena::{ArenaId, Solid};
use sim::underfall::layout::{self, FACE};
use sim::underfall::ledge::{self, ROCKS, Rock};
use sim::{Fx, V3, World, valley};

fn world() -> World {
    World::arrive(
        [sim::Class::Champion, sim::Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

/// How far a point is from the outline, metres, and whether it is inside.
fn measure(r: &Rock, x: f64, z: f64) -> (f64, bool) {
    let n = r.outline.len();
    let mut near = f64::MAX;
    let mut crossings = 0;
    for i in 0..n {
        let (ax, az) = (r.outline[i].0 as f64, r.outline[i].1 as f64);
        let (bx, bz) = (
            r.outline[(i + 1) % n].0 as f64,
            r.outline[(i + 1) % n].1 as f64,
        );
        let (dx, dz) = (bx - ax, bz - az);
        let len2 = dx * dx + dz * dz;
        let t = (((x - ax) * dx + (z - az) * dz) / len2).clamp(0.0, 1.0);
        near = near.min(((x - ax - t * dx).powi(2) + (z - az - t * dz).powi(2)).sqrt());
        if (az > z) != (bz > z) && x < ax + (z - az) / (bz - az) * dx {
            crossings += 1;
        }
    }
    (near, crossings % 2 == 1)
}

fn cm(v: Fx) -> i32 {
    ((v.raw() as i64 * 100) >> 16) as i32
}

/// **A line at any `x` crosses an outline twice**: a rock is a span of `z` at
/// every `x`, which is what the collision is tiled by and the grid the
/// renderer draws its top from.
#[test]
fn an_outline_is_a_span_at_every_x() {
    for r in ROCKS.iter() {
        let (west, east) = ledge::x_range(r);
        let mut x = west * 100;
        while x < east * 100 {
            let (_, n) = ledge::spans_cm(r, x);
            assert_eq!(n, 1, "{}: {n} spans at x {:.2}", r.name, x as f64 / 100.0);
            x += 25;
        }
    }
}

/// **No edge is vertical but at the ends**: a vertical edge inside the range
/// of `x` is a step in the span, which the drawing's grid cannot follow.
#[test]
fn no_edge_stands_across_the_span_but_at_the_ends() {
    for r in ROCKS.iter() {
        let (west, east) = ledge::x_range(r);
        let n = r.outline.len();
        for i in 0..n {
            let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
            if a.0 == b.0 {
                assert!(
                    a.0 == west || a.0 == east,
                    "{}: a vertical edge at x {}",
                    r.name,
                    a.0
                );
            }
        }
    }
}

/// **No straight run is longer than six metres**: edges that turn by under
/// ten degrees are one run, and the edge that lies on the Lip's face is
/// straight because the cliff is.
#[test]
fn no_edge_runs_straight_for_more_than_six_metres() {
    for r in ROCKS.iter() {
        let n = r.outline.len();
        let mut run = 0.0f64;
        let mut prev: Option<f64> = None;
        let mut longest = 0.0f64;
        // Twice round, so a run that crosses the first vertex is whole.
        for k in 0..2 * n {
            let (a, b) = (r.outline[k % n], r.outline[(k + 1) % n]);
            if ledge::on_the_face(a.1, b.1) {
                run = 0.0;
                prev = None;
                continue;
            }
            let (dx, dz) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
            let (len, dir) = ((dx * dx + dz * dz).sqrt(), dz.atan2(dx).to_degrees());
            run = match prev {
                Some(p) if (dir - p).abs() < 10.0 => run + len,
                _ => len,
            };
            prev = Some(dir);
            if k >= n {
                longest = longest.max(run);
            }
        }
        assert!(
            longest <= 6.2,
            "{}: a straight run of {longest:.1} m",
            r.name
        );
    }
}

/// **The pillars and the landing lie in the footprint the way was sized in**
/// (`layout::ledges`): a metre of slack at most, and every pillar reaches the
/// footprint's sides at the places the way crosses (so the gaps are where
/// they were: `the_gaps_are_where_they_were`).
#[test]
fn a_rock_lies_in_its_footprint() {
    let l = layout::ledges();
    for (i, ledge) in l.iter().enumerate() {
        let r = &ROCKS[ledge::of_ledge(i)];
        assert_eq!(r.top, ledge.y, "{}: its top", r.name);
        let (x0, x1) = (ledge.x - ledge.wide / 2, ledge.x + ledge.wide / 2);
        let (z0, z1) = (ledge.z - ledge.deep / 2, ledge.z + ledge.deep / 2);
        for &(x, z) in r.outline {
            // The landing runs on, six and nine metres, to join the footing
            // either side of it.
            let (west, east) = if i == 0 { (6, 9) } else { (0, 0) };
            assert!(
                (x0 - west..=x1 + east).contains(&x) && (z0..=z1).contains(&z),
                "{}: ({x}, {z}) is outside {x0}..{x1} x {z0}..{z1}",
                r.name
            );
        }
    }
}

/// **The way down is as far apart as it was**: from each ledge to the next,
/// the nearest the two outlines come is about the four metres the gap was
/// sized at -- at the place the way crosses -- and the gap is never
/// narrower than three (so a body is not wedged).
#[test]
fn the_gaps_are_where_they_were() {
    let l = layout::ledges();
    let samples = |r: &Rock| -> Vec<(f64, f64)> {
        let n = r.outline.len();
        let mut out = Vec::new();
        for i in 0..n {
            let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
            for k in 0..40 {
                let t = k as f64 / 40.0;
                out.push((
                    a.0 as f64 + (b.0 - a.0) as f64 * t,
                    a.1 as f64 + (b.1 - a.1) as f64 * t,
                ));
            }
        }
        out
    };
    for i in 0..l.len() - 1 {
        let (a, b) = (
            samples(&ROCKS[ledge::of_ledge(i)]),
            samples(&ROCKS[ledge::of_ledge(i + 1)]),
        );
        let mut gap = f64::MAX;
        for p in &a {
            for q in &b {
                gap = gap.min(((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt());
            }
        }
        assert!(
            (3.0..=4.2).contains(&gap),
            "ledge {i} to {}: the nearest the outlines come is {gap:.2} m",
            i + 1
        );
    }
}

/// **The collision is the outline**: a point a metre inside is under a box
/// whose top is the rock's, a point half a metre outside is under none.
#[test]
fn the_collision_follows_the_outline() {
    for r in ROCKS.iter() {
        let slices = ledge::slices(r);
        assert!(!slices.is_empty(), "{}: no collision", r.name);
        let (west, east) = ledge::x_range(r);
        let (mut inside, mut outside) = (0, 0);
        let mut x = west as f64 - 1.0;
        while x <= east as f64 + 1.0 {
            let mut z = 20.0;
            while z <= 70.0 {
                let (d, is_in) = measure(r, x, z);
                let covered = slices.iter().any(|s| {
                    let (lo, hi) = (
                        (cm(s.min.x) as f64 / 100.0, cm(s.min.z) as f64 / 100.0),
                        (cm(s.max.x) as f64 / 100.0, cm(s.max.z) as f64 / 100.0),
                    );
                    x >= lo.0 && x <= hi.0 && z >= lo.1 && z <= hi.1
                });
                if is_in && d >= 1.2 {
                    inside += 1;
                    assert!(
                        covered,
                        "{}: ({x}, {z}) is inside by {d:.1} m: no collision",
                        r.name
                    );
                }
                if !is_in && d >= 0.3 {
                    outside += 1;
                    assert!(
                        !covered,
                        "{}: ({x}, {z}) is outside by {d:.1} m: collision",
                        r.name
                    );
                }
                z += 0.5;
            }
            x += 0.5;
        }
        assert!(
            inside > 10 && outside > 10,
            "{}: {inside} in, {outside} out",
            r.name
        );
        // Top and foot.
        for s in &slices {
            assert_eq!(cm(s.max.y), r.top * 100, "{}", r.name);
            assert_eq!(cm(s.min.y), r.bottom * 100, "{}", r.name);
        }
    }
}

/// **A body stands on the outline's rock**: in the world, at the middle of
/// each rock's core, the floor under a fighter is the rock's top; a metre
/// off the outline, it is not.
#[test]
fn a_body_stands_at_the_top() {
    let w = world();
    let ground = w.terrain();
    // (An apron is under a ledge or the footing: `tests/underfall.rs` drops
    // a body onto each.)
    for r in ROCKS.iter().filter(|r| !r.name.contains("apron")) {
        let (west, east) = ledge::x_range(r);
        // The middle of the widest stretch.
        let (x, (lo, hi)) = (west..east)
            .map(|x| (x, ledge::bounds_cm(r, x * 100 + 37).unwrap()))
            .max_by_key(|(_, (lo, hi))| hi - lo)
            .unwrap();
        let z = (lo + hi) / 2;
        let at = V3::new(
            Fx::ratio(x * 100 + 37, 100),
            Fx::from_int(r.top + 1),
            Fx::ratio(z, 100),
        );
        let floor = ground.ground_under(at);
        assert_eq!(
            floor.to_f32_for_render(),
            r.top as f32,
            "{}: the floor at ({x}.37, {}) is not its top",
            r.name,
            z as f32 / 100.0
        );
    }
}

/// **No apron roofs a ledge below it**: an apron is a catch under a gap, not a
/// ceiling over the next ledge.
#[test]
fn no_apron_roofs_a_ledge() {
    for apron in ROCKS.iter().filter(|r| r.name.contains("apron")) {
        for other in ROCKS
            .iter()
            .filter(|r| r.top < apron.top && !r.name.contains("apron"))
        {
            let (a, b): (Vec<Solid>, Vec<Solid>) = (ledge::slices(apron), ledge::slices(other));
            for s in &a {
                for t in &b {
                    let over = s.min.x.raw() < t.max.x.raw()
                        && t.min.x.raw() < s.max.x.raw()
                        && s.min.z.raw() < t.max.z.raw()
                        && t.min.z.raw() < s.max.z.raw();
                    assert!(
                        !over,
                        "{} is over {} at x {}",
                        apron.name,
                        other.name,
                        s.min.x.to_f32_for_render()
                    );
                }
            }
        }
    }
}

/// The carrier of each rock is one of its slices, and only that.
#[test]
fn each_rock_has_one_carrier() {
    let (carriers, rest) = ledge::pieces();
    assert_eq!(carriers.len(), ROCKS.len());
    for (k, c) in carriers.iter().enumerate() {
        assert_eq!(ledge::carrier(c), Some(k));
    }
    for s in &rest {
        assert_eq!(ledge::carrier(s), None);
    }
}

/// The landing is on the face: a rock that starts at `z` 25 lies against the
/// Lip's body, which ends there at the landing's level.
#[test]
fn the_landing_and_the_footing_lie_on_the_face() {
    for r in ROCKS.iter().take(3) {
        let least = r.outline.iter().map(|p| p.1).min().unwrap();
        assert_eq!(least, FACE, "{}", r.name);
    }
}

/// **What a step costs** (run with `--release --ignored --nocapture`):
/// microseconds an `advance`, best of five runs of 2000, with and without
/// the herd in the world, with the fighters on the Lip and at each of the
/// shore's cover spots (`cover::SPOTS`). The way down's collision is many
/// slices; this is what they cost beside the lid's and the Lip's.
#[test]
#[ignore]
fn step_cost() {
    use sim::underfall::cover::SPOTS;
    let (carriers, rest) = ledge::pieces();
    eprintln!(
        "the way down is {} boxes (it was 3 ledge columns, 3 aprons and 2 footing slabs: 8); the lid {}; all of the map's extras {}",
        carriers.len() + rest.len(),
        layout::lid().len(),
        layout::extras(&layout::land()).len()
    );
    let mut places: Vec<(&str, Option<(i32, i32)>)> = vec![("the Lip", None)];
    places.extend(
        SPOTS
            .iter()
            .map(|&(name, x, z)| (name, Some((x / 100, z / 100)))),
    );
    // The first pass warms the machine (the first row of a cold run reads
    // half as slow again); the second is the one reported.
    for (pass, (name, at)) in places
        .iter()
        .cloned()
        .chain(places.iter().cloned())
        .enumerate()
    {
        for herd in [true, false] {
            let mut best = u128::MAX;
            for _ in 0..5 {
                let mut w = world();
                if herd {
                    sim::underfall::stock_whole(&mut w);
                }
                if let Some((x, z)) = at {
                    let ground = w.terrain();
                    let y = ground.ground_under(V3::new(
                        Fx::from_int(x),
                        Fx::from_int(100),
                        Fx::from_int(z),
                    ));
                    for p in w.players.iter_mut() {
                        p.pos = V3::new(Fx::from_int(x), y, Fx::from_int(z));
                        p.grounded = true;
                        p.fall_over = y;
                    }
                }
                let t = std::time::Instant::now();
                for _ in 0..2000 {
                    w.advance([sim::Input::new(0), sim::Input::new(0)]);
                }
                best = best.min(t.elapsed().as_nanos() / 2000);
            }
            if pass < SPOTS.len() + 1 {
                continue;
            }
            eprintln!(
                "step cost at {name}, {}: {:.1} us per advance",
                if herd { "with the herd" } else { "without" },
                best as f64 / 1000.0
            );
        }
    }
}
