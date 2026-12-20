//! **The way down is rock** (the owner, 2026-12-08: "natural terrain needs to
//! have a natural shape to it"): the landing, the footing along the face and
//! the three terraces under them are one outline each
//! (`sim::underfall::ledge`), and the collision is tiled to it. What is asked
//! here: an outline is a span of `z` at every `x` (so a rock can be tiled and
//! drawn from it), it runs straight for no more than six metres, it lies in
//! the footprint the way was sized in, each terrace reaches past the front of
//! the tier above it by more than a fall carries a body, the collision stands
//! where the outline is and nowhere else (the buried back of a terrace
//! apart), a body standing on a rock stands at its top, and every terrace is
//! open to the sky where it shows.

use sim::arena::ArenaId;
use sim::underfall::debris;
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

/// **The tiers lie in the footprint the way was sized in**
/// (`layout::ledges`): the landing's 56 m, the terraces' bands.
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

/// **Each tier reaches past the one above it**: at every `x` along the way
/// the front of the terrace is further out than the front of what it is
/// under by more than a body is carried while it falls the nine metres
/// (about six: `tests/underfall_catch.rs` walks it, this is the same thing
/// asked of the outlines). The footing and the landing are the first tier.
#[test]
fn each_tier_reaches_past_the_one_above() {
    let front = |rocks: &[usize], x: i32| -> Option<i32> {
        rocks
            .iter()
            .filter_map(|&k| ledge::bounds_cm(&ROCKS[k], x * 100 + 37).map(|b| b.1))
            .max()
    };
    let tiers: [&[usize]; 4] = [&[0, 1, 2], &[3], &[4], &[5]];
    let mut least = [i32::MAX; 3];
    for x in -100..=100 {
        for k in 0..3 {
            let (Some(above), Some(this)) = (front(tiers[k], x), front(tiers[k + 1], x)) else {
                continue;
            };
            least[k] = least[k].min(this - above);
        }
    }
    for (k, &l) in least.iter().enumerate() {
        eprintln!(
            "tier {} reaches at least {:.1} m past the tier above",
            k + 1,
            l as f64 / 100.0
        );
        assert!(
            l >= 650,
            "tier {} reaches only {:.1} m past the one above",
            k + 1,
            l as f64 / 100.0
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
                // A terrace's collision begins where something can stand: its
                // back is buried under the rock above it.
                let buried = z * 100.0 < ledge::back_cm(r, (x * 100.0) as i32) as f64 + 120.0;
                if is_in && d >= 1.2 && !buried {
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

/// **A body stands on the outline's rock**: in the world, a metre and a half
/// in from the front at the widest stretch of each rock, the floor under a
/// fighter is the rock's top. (The back of a terrace is under the rock above
/// it, so it is the front that is asked.)
#[test]
fn a_body_stands_at_the_top() {
    let w = world();
    let ground = w.terrain();
    for r in ROCKS.iter() {
        let (west, east) = ledge::x_range(r);
        // The widest stretch.
        let (x, (_, hi)) = (west..east)
            .map(|x| (x, ledge::bounds_cm(r, x * 100 + 37).unwrap()))
            .max_by_key(|(_, (lo, hi))| hi - lo)
            .unwrap();
        let at = V3::new(
            Fx::ratio(x * 100 + 37, 100),
            Fx::from_int(r.top + 1),
            Fx::ratio(hi - 150, 100),
        );
        let floor = ground.ground_under(at);
        assert_eq!(
            floor.to_f32_for_render(),
            r.top as f32,
            "{}: the floor at ({x}.37, {}) is not its top",
            r.name,
            (hi - 150) as f32 / 100.0
        );
    }
}

/// **Every terrace is open to the sky where it shows**: between the front of
/// the tier above it (and two metres beyond, where a fighter has room) and
/// its own front, the floor from above is the terrace's top -- nothing is
/// built over it.
#[test]
fn a_terrace_is_open_to_the_sky_where_it_shows() {
    let w = world();
    let ground = w.terrain();
    let front = |k: usize, x: i32| ledge::bounds_cm(&ROCKS[k], x * 100 + 37).map(|b| b.1);
    // What is built on the terraces on purpose: the Novice's heaps and, since
    // round 10, the scramble that is the way back from the plain
    // (`sim::underfall::scramble`).
    let mut heaps = debris::solids();
    heaps.extend(sim::underfall::scramble::solids(
        &sim::underfall::layout::land(),
    ));
    for (k, above) in [(3, [0, 1, 2]), (4, [3, 3, 3]), (5, [4, 4, 4])] {
        let r = &ROCKS[k];
        let mut tried = 0;
        for x in (-95..=95).step_by(3) {
            let top = above.iter().filter_map(|&u| front(u, x)).max().unwrap();
            let Some(hi) = front(k, x) else { continue };
            let mut z = top + 200;
            while z < hi - 150 {
                // The Novice's heaps stand on the terraces on purpose
                // (`sim::underfall::debris`): not open to the sky there.
                if heaps.iter().any(|s| {
                    let (px, pz) = (x * 100 + 37, z);
                    s.min.x.to_f32_for_render() * 100.0 <= px as f32
                        && px as f32 <= s.max.x.to_f32_for_render() * 100.0
                        && s.min.z.to_f32_for_render() * 100.0 <= pz as f32
                        && pz as f32 <= s.max.z.to_f32_for_render() * 100.0
                }) {
                    z += 200;
                    continue;
                }
                // And so do the stops (`sim::underfall::stops`, round 6): a
                // knoll, a cairn or a shelf on a terrace is built there on
                // purpose, and the terrace round it stays open.
                if sim::underfall::stops::stops().iter().any(|s| {
                    let b = s.bounds();
                    let (px, pz) = (x * 100 + 37, z);
                    b.0.0 - 100 <= px && px <= b.0.1 + 100 && b.1.0 - 100 <= pz && pz <= b.1.1 + 100
                }) {
                    z += 200;
                    continue;
                }
                let at = V3::new(
                    Fx::ratio(x * 100 + 37, 100),
                    Fx::from_int(r.top + 1),
                    Fx::ratio(z, 100),
                );
                assert_eq!(
                    ground.ground_under(at).to_f32_for_render(),
                    r.top as f32,
                    "{}: ({x}.37, {}) is not open to the sky",
                    r.name,
                    z as f32 / 100.0
                );
                tried += 1;
                z += 200;
            }
        }
        assert!(tried > 100, "{}: {tried} places looked at", r.name);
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
        "the way down is {} boxes (574 on 2c6f628); the lid {}; all of the map's extras {}",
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
    // And the thickest of the growth's trunks and boulders: the point with the
    // most of them within fifteen metres.
    let hard: Vec<(i32, i32)> = sim::underfall::growth::table()
        .iter()
        .filter(|p| p.hard)
        .map(|p| (p.x / 100, p.z / 100))
        .collect();
    let thick = hard
        .iter()
        .max_by_key(|&&(x, z)| {
            hard.iter()
                .filter(|&&(a, b)| (a - x) * (a - x) + (b - z) * (b - z) < 225)
                .count()
        })
        .copied();
    if let Some(at) = thick {
        eprintln!("the thickest growth is at {at:?}");
        places.push(("in the thick of it", Some(at)));
    }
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
            if pass < places.len() {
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

/// **A rock's mesh hangs from a box that holds the camera off**: a box the
/// camera may pass through is drawn with a window cut along the line to the
/// fighter, and a rock hung from a sliver of its end was drawn with one --
/// a hole in the third terrace's top, with the land eight metres under it
/// showing through, whenever the camera was low
/// (`docs/world/lip/built/serves_lowest_terrace.png`).
#[test]
fn every_rock_is_drawn_from_a_box_that_holds_the_camera() {
    let (carriers, _) = ledge::pieces();
    assert_eq!(carriers.len(), ROCKS.len());
    for (k, c) in carriers.iter().enumerate() {
        assert!(
            c.holds_the_camera(),
            "{}'s carrier is a sliver: {:?}..{:?}",
            ROCKS[k].name,
            c.min,
            c.max
        );
        // And it is one of the rock's own slices.
        assert!(ledge::slices(&ROCKS[k]).contains(c), "{}", ROCKS[k].name);
    }
}
