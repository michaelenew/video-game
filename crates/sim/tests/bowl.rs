//! **The bowl over the pit** (`underfall::bowl`, `docs/world/bowl30/`): the
//! facts of its land, asked of `Land::sample` alone.
//!
//! Heights are over `bowl::DATUM` (190 m): 0 here is the floor at 190.

use sim::underfall::bowl;
use sim::valley::land::Land;
use sim::{Fx, tuning};

type P = (f64, f64);

/// A line's name, its points, and how far each side of it is held flat.
type Line = (&'static str, &'static [(i32, i32)], f64);

fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn m(p: (i32, i32)) -> P {
    (p.0 as f64 / 100.0, p.1 as f64 / 100.0)
}

fn line(points: &[(i32, i32)]) -> Vec<P> {
    points.iter().map(|&p| m(p)).collect()
}

fn h(land: &Land, p: P) -> f64 {
    f(land.height(q(p.0), q(p.1)))
}

/// The slope as the walk judges it: rises across a metre, whole length.
fn grade(land: &Land, p: P) -> f64 {
    let gx = h(land, (p.0 + 0.5, p.1)) - h(land, (p.0 - 0.5, p.1));
    let gz = h(land, (p.0, p.1 + 0.5)) - h(land, (p.0, p.1 - 0.5));
    gx.hypot(gz)
}

fn dist(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn to_segment(p: P, a: P, b: P) -> f64 {
    let (vx, vz) = (b.0 - a.0, b.1 - a.1);
    let l = vx * vx + vz * vz;
    let t = if l == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * vx + (p.1 - a.1) * vz) / l).clamp(0.0, 1.0)
    };
    dist(p, (a.0 + vx * t, a.1 + vz * t))
}

fn to_line(p: P, l: &[P]) -> f64 {
    l.windows(2)
        .map(|w| to_segment(p, w[0], w[1]))
        .fold(f64::MAX, f64::min)
}

fn length(l: &[P]) -> f64 {
    l.windows(2).map(|w| dist(w[0], w[1])).sum()
}

fn inside(p: P, poly: &[P]) -> bool {
    let mut r = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            r = !r;
        }
    }
    r
}

/// Points every `step` along a line.
fn walk(l: &[P], step: f64) -> Vec<(P, P)> {
    let mut out = Vec::new();
    for w in l.windows(2) {
        let d = dist(w[0], w[1]);
        let dir = ((w[1].0 - w[0].0) / d, (w[1].1 - w[0].1) / d);
        let mut s = 0.0;
        while s < d {
            out.push(((w[0].0 + dir.0 * s, w[0].1 + dir.1 * s), dir));
            s += step;
        }
    }
    out
}

fn crest() -> Vec<P> {
    bowl::CREST.iter().map(|c| m((c.0, c.1))).collect()
}

const SADDLE: P = (480.0, 318.0);
const NOTCH: P = (-262.0, 935.0);
const MOUTH: P = (0.0, 584.0);

#[test]
fn the_ground_keeps_still_where_it_is_promised() {
    let land = bowl::land();
    let zero = |p: P| assert_eq!(h(&land, p), 0.0, "the floor at {p:?}");
    // Everything of the Shelf's that stands on the floor.
    let mut stood = 0;
    for (name, part) in sim::shelf::parts() {
        for s in part.solids {
            let foot = f(s.min.y) - f64::from(bowl::DATUM) / 100.0;
            if foot > 0.05 {
                continue;
            }
            let at = (
                (f(s.min.x) + f(s.max.x)) / 2.0,
                (f(s.min.z) + f(s.max.z)) / 2.0,
            );
            // Neither buried nor floating by a step anybody could see.
            assert!(h(&land, at).abs() <= 0.2, "{name} at {at:?}");
            stood += 1;
        }
    }
    assert!(stood > 50, "{stood}");
    // The animals' grounds: they roll, 190 to 192, under eight degrees.
    let eight = 8f64.to_radians().tan();
    let low = |p: P| {
        let y = h(&land, p);
        assert!((-0.2..=2.0).contains(&y), "the ground at {p:?}: {y:.2}");
        assert!(grade(&land, p) <= eight, "the slope at {p:?}");
    };
    let (x0, z0, x1, z1) = bowl::OPEN_GROUND;
    for x in (x0..=x1).step_by(400) {
        for z in (z0..=z1).step_by(400) {
            low(m((x, z)));
        }
    }
    let tail = (bowl::TAIL.0, bowl::TAIL.1, bowl::TAIL_CLEAR);
    for &(x, z, r) in bowl::OPEN_CIRCLES.iter().chain([tail].iter()) {
        let (c, flat) = (m((x, z)), (x, z) == bowl::TAIL);
        let r = r as f64 / 100.0;
        for i in -12..=12 {
            for j in -12..=12 {
                let p = (c.0 + i as f64 * r / 12.0, c.1 + j as f64 * r / 12.0);
                if dist(p, c) <= r {
                    // Nothing to trip on where the tail comes up.
                    if flat {
                        zero(p);
                    } else {
                        low(p);
                    }
                }
            }
        }
    }
    // Both holes' rims, but where the river goes over.
    for hole in [&bowl::FALL_HOLE[..], &bowl::NEW_HOLE[..]] {
        let mut ring = line(hole);
        ring.push(ring[0]);
        for (p, _) in walk(&ring, 2.0) {
            if dist(p, MOUTH) > 22.0 {
                zero(p);
            }
        }
    }
}

#[test]
fn the_floor_rises_gently_and_the_land_stays_over_170() {
    let land = bowl::land();
    let foot = line(&bowl::FOOT);
    let mut ring = foot.clone();
    ring.push(ring[0]);
    let (mut floor, mut low) = (Vec::new(), 0.0f64);
    for x in (-700..700).step_by(6) {
        for z in (-420..1100).step_by(6) {
            let p = (x as f64, z as f64);
            let y = h(&land, p);
            low = low.min(y);
            if inside(p, &foot) && to_line(p, &ring) > 60.0 {
                floor.push(y);
            }
        }
    }
    floor.sort_by(f64::total_cmp);
    let at = |share: f64| floor[(share * (floor.len() - 1) as f64) as usize];
    println!(
        "floor inside the feet: median {:.1} m, nine tenths under {:.1}; lowest land {low:.1} m",
        at(0.5),
        at(0.9)
    );
    assert!(low > -20.0);
    // A bit of a bowl: low in the middle, and not a plate.
    assert!(at(0.5) < 6.0 && at(0.9) < 25.0 && at(0.9) > 4.0);
}

#[test]
fn the_ridges_are_high_uneven_and_steep_on_every_line_out() {
    let land = bowl::land();
    let ring = crest();
    let middle = (0.0, 300.0);
    let mut tops = Vec::new();
    for k in 0..144 {
        let a = k as f64 * std::f64::consts::TAU / 144.0;
        let dir = (a.cos(), a.sin());
        // Out to sixty metres past the crest.
        let (mut t, mut past, mut top, mut steep) = (100.0, 0.0, 0.0f64, false);
        let mut at_saddle = false;
        let mut at_notch = false;
        while past < 60.0 {
            let p = (middle.0 + dir.0 * t, middle.1 + dir.1 * t);
            top = top.max(h(&land, p));
            steep |= grade(&land, p) > f(tuning::terrain_steepest());
            at_saddle |= dist(p, SADDLE) < 45.0;
            at_notch |= dist(p, NOTCH) < 60.0;
            t += 1.0;
            if !inside(p, &ring) {
                past += 1.0;
            }
        }
        if at_saddle || at_notch {
            continue;
        }
        assert!(
            steep,
            "no wall on the line out at {:.0} degrees",
            a.to_degrees()
        );
        assert!(top > 30.0, "{top:.0} m at {:.0} degrees", a.to_degrees());
        tops.push(top);
    }
    tops.sort_by(f64::total_cmp);
    let (lo, mid, hi) = (tops[0], tops[tops.len() / 2], tops[tops.len() - 1]);
    println!(
        "ridges over {} lines out: {lo:.0} m, median {mid:.0}, {hi:.0}",
        tops.len()
    );
    // Sixty to a hundred and forty, about a hundred in the middle of them.
    assert!(lo > 55.0 && (90.0..=110.0).contains(&mid), "{lo} {mid}");
    assert!(hi < 165.0 && hi > 120.0, "{hi}");
}

/// Flood the walkable land from the camp on a one-metre grid: up only onto
/// footing, down anywhere. If it gets sixty metres past the crest, where it
/// crossed the crest and where it got to.
fn flood(land: &Land, shut: Option<(P, f64)>) -> Option<(P, P)> {
    let ring = crest();
    let mut closed = ring.clone();
    closed.push(closed[0]);
    let (x0, z0, w, hgt) = (-760i32, -460i32, 1520usize, 1600usize);
    let at = |i: usize, j: usize| ((x0 + i as i32) as f64, (z0 + j as i32) as f64);
    let mut seen = vec![false; w * hgt];
    let mut from = vec![0u32; w * hgt];
    let start = m(bowl::CAMP);
    let s = (
        (start.0 as i32 - x0) as usize,
        (start.1 as i32 - z0) as usize,
    );
    seen[s.1 * w + s.0] = true;
    let mut queue = std::collections::VecDeque::from([s]);
    let steepest = f(tuning::terrain_steepest());
    while let Some((i, j)) = queue.pop_front() {
        let here = h(land, at(i, j));
        for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (a, b) = ((i as i32 + di) as usize, (j as i32 + dj) as usize);
            if a >= w || b >= hgt || seen[b * w + a] {
                continue;
            }
            let p = at(a, b);
            if shut.is_some_and(|(c, r)| dist(p, c) < r) {
                continue;
            }
            let there = h(land, p);
            if there > here && grade(land, p) > steepest {
                continue;
            }
            if !inside(p, &ring) && to_line(p, &closed) > 60.0 {
                let (mut c, mut over) = (j * w + i, p);
                while from[c] != 0 {
                    let back = from[c] as usize - 1;
                    let (now, then) = (at(c % w, c / w), at(back % w, back / w));
                    // The first time it went over, going from the camp.
                    if !inside(now, &ring) && inside(then, &ring) {
                        over = now;
                    }
                    c = back;
                }
                return Some((over, p));
            }
            seen[b * w + a] = true;
            from[b * w + a] = (j * w + i) as u32 + 1;
            queue.push_back((a, b));
        }
    }
    None
}

#[test]
fn the_only_way_out_is_the_east_saddle() {
    let land = bowl::land();
    let (over, _) = flood(&land, None).expect("the saddle is walkable");
    assert!(dist(over, SADDLE) < 110.0, "over the crest at {over:?}");
    let other = flood(&land, Some((SADDLE, 75.0)));
    assert_eq!(other, None, "a second way over the crest");
}

#[test]
fn the_lines_lie_on_flat_ground() {
    let land = bowl::land();
    let five = 5f64.to_radians().tan();
    let steepest = f(tuning::terrain_steepest());
    let lines: [Line; 3] = [
        ("trail", &bowl::TRAIL, 25.0),
        ("run", &bowl::RUN, 25.0),
        ("body", &bowl::BODY, 30.0),
    ];
    for (name, points, half) in lines {
        let l = line(points);
        let mut worst = 0.0f64;
        for (p, d) in walk(&l, 4.0) {
            let climbing = name == "trail" && dist(p, SADDLE) < 120.0;
            let wide = if climbing { 4 } else { half as i32 };
            for off in (-wide..=wide).step_by(2) {
                let s = (p.0 - d.1 * off as f64, p.1 + d.0 * off as f64);
                let g = grade(&land, s);
                if climbing {
                    assert!(g < steepest, "the saddle at {s:?}: {g}");
                } else {
                    worst = worst.max(g);
                    assert!(g <= five, "{name} at {s:?}: {g:.3}");
                }
            }
        }
        println!("{name}: {:.0} m, steepest beside it {worst:.3}", length(&l));
    }
    // The drag is clear of groves and knolls for its first 300 m, 40 m wide.
    let run = line(&bowl::RUN);
    for g in bowl::GROVES {
        assert!(
            to_line(m((g.0, g.1)), &run) - g.2 as f64 / 100.0 > 20.0,
            "{g:?}"
        );
    }
    for k in bowl::KNOLLS {
        assert!(
            to_line(m((k.0, k.1)), &run) - k.2 as f64 / 100.0 > 20.0,
            "{k:?}"
        );
    }
}

#[test]
fn the_river_runs_down_to_the_hole_and_can_be_waded() {
    let land = bowl::land();
    let mut river = Vec::new();
    for l in [
        &bowl::RIVER_GORGE[..],
        &bowl::FORD_UPPER[..],
        &bowl::RIVER_MIDDLE[..],
        &bowl::FORD_LOWER[..],
        &bowl::RIVER_LOWER[..],
        &bowl::BRINK[..],
    ] {
        river.extend(l.iter().map(|p| m((p.0, p.1))));
    }
    river.dedup();
    let mut last = f64::MAX;
    let (mut deepest, mut fords, mut in_ford) = (0.0f64, 0, false);
    // To a little short of the lip.
    let all = walk(&river, 3.0);
    // Below the cascade: down the gorge's fall itself the water is the fall's.
    for &(p, _) in all.iter().filter(|(p, _)| p.1 < 880.0) {
        let s = land.sample(q(p.0), q(p.1));
        let top = s.water.unwrap_or_else(|| panic!("dry at {p:?}"));
        let (top, bed) = (f(top), f(s.height));
        // Noise on the bed is a third of a metre; the surface has none.
        assert!(top <= last + 0.05, "uphill at {p:?}: {top} after {last}");
        last = top;
        let below_the_fall = p.1 < 850.0;
        if below_the_fall {
            let depth = top - bed;
            deepest = deepest.max(depth);
            let ford = depth < 0.75;
            fords += i32::from(ford && !in_ford);
            in_ford = ford;
        }
    }
    let lip = land.sample(q(MOUTH.0), q(MOUTH.1 + 1.0));
    let surface = f(lip.water.expect("water at the lip"));
    println!(
        "river {:.0} m, deepest {deepest:.2} m below the fall, lip surface {surface:.2}, {fords} shallows",
        length(&river)
    );
    // The top of the great fall (`rent::GREAT`) is the floor's height.
    assert!(surface.abs() < 0.05, "{surface} at the lip");
    assert!(deepest < f(tuning::water_swim_from()), "nobody has to swim");
    assert!(fords >= 2);
}

/// The engine's rules: the land is absent in `holes`, `rim_boxes` carry what
/// of them is not open, flush, and `plug` fills the new hole.
#[test]
fn the_holes_are_rimmed_and_the_new_one_can_be_plugged() {
    let land = bowl::land();
    let holes = bowl::holes();
    let datum = f64::from(bowl::DATUM) / 100.0;
    let within = |s: &sim::arena::Solid| {
        holes.iter().any(|&(x0, z0, x1, z1)| {
            f(s.min.x) >= f64::from(x0)
                && f(s.max.x) <= f64::from(x1)
                && f(s.min.z) >= f64::from(z0)
                && f(s.max.z) <= f64::from(z1)
        })
    };
    let rims = bowl::rim_boxes(&land);
    let outlines = [line(&bowl::FALL_HOLE), line(&bowl::NEW_HOLE)];
    for s in &rims {
        assert!(within(s), "{s:?} outside the holes' rectangles");
        assert_eq!(f(s.min.y), f64::from(bowl::UNDER) / 100.0);
        let mid = (
            (f(s.min.x) + f(s.max.x)) / 2.0,
            (f(s.min.z) + f(s.max.z)) / 2.0,
        );
        for hole in &outlines {
            assert!(
                !inside(mid, hole),
                "a rim box over the open hole at {mid:?}"
            );
        }
        // Flush: its top is the land's own height there.
        let top = f(s.max.y) - datum;
        assert!((top - h(&land, mid)).abs() < 0.35, "{top} at {mid:?}");
    }
    // Both holes and two metres round them are inside the rectangles.
    for hole in &outlines {
        let mut ring = hole.clone();
        ring.push(ring[0]);
        for (p, d) in walk(&ring, 1.0) {
            for side in [-2.0, 2.0] {
                let q = (p.0 - d.1 * side * 0.99, p.1 + d.0 * side * 0.99);
                assert!(
                    holes.iter().any(|&(x0, z0, x1, z1)| q.0 >= f64::from(x0)
                        && q.0 <= f64::from(x1)
                        && q.1 >= f64::from(z0)
                        && q.1 <= f64::from(z1)),
                    "{q:?} is within two metres of a hole and not left out"
                );
            }
        }
    }
    let plug = bowl::plug();
    for s in &plug {
        assert!(within(s));
        assert_eq!(f(s.max.y), datum);
    }
    // Plug and rim together leave no gap over the new hole.
    for x in -84..16 {
        for z in -38..86 {
            let p = (f64::from(x) + 0.5, f64::from(z) + 0.5);
            if inside(p, &outlines[1]) {
                assert!(
                    plug.iter().any(|s| f(s.min.x) <= p.0
                        && f(s.max.x) >= p.0
                        && f(s.min.z) <= p.1
                        && f(s.max.z) >= p.1),
                    "a gap in the plug at {p:?}"
                );
            }
        }
    }
    println!(
        "{} hole rows, {} rim boxes, {} plug boxes",
        holes.len(),
        rims.len(),
        plug.len()
    );
    // The pit's own land under the new hole and within five metres of it.
    let pit = sim::underfall::layout::land();
    let mut ring = outlines[1].clone();
    ring.push(ring[0]);
    let mut high = (f64::MIN, (0.0, 0.0));
    for x in -90..22 {
        for z in -45..92 {
            let p = (f64::from(x), f64::from(z));
            if inside(p, &outlines[1]) || to_line(p, &ring) <= 5.0 {
                let y = f(pit.height(q(p.0), q(p.1)));
                if y > high.0 {
                    high = (y, p);
                }
            }
        }
    }
    println!(
        "highest pit land under the new hole and within 5 m: {:.1} m at {:?}",
        high.0, high.1
    );
}

/// The trees and the rocks keep where they were asked to keep.
#[test]
fn what_stands_keeps_out_of_the_lines_and_the_grounds() {
    let land = bowl::land();
    let trees = bowl::trees(&land);
    let rocks = bowl::rocks(&land);
    assert_eq!(trees.len(), bowl::TREES.len());
    let (trail, run, body) = (line(&bowl::TRAIL), line(&bowl::RUN), line(&bowl::BODY));
    let tail = m(bowl::TAIL);
    let (ax0, az0, ax1, az1) = bowl::OPEN_GROUND;
    let (a, b) = (m((ax0, az0)), m((ax1, az1)));
    let shelf: Vec<_> = sim::shelf::parts()
        .into_iter()
        .flat_map(|(_, part)| part.solids)
        .collect();
    // West of the drag: nearer it than sixty metres and on the mountain's side.
    let west = |p: P| {
        let nearest = run
            .windows(2)
            .min_by(|a, b| to_segment(p, a[0], a[1]).total_cmp(&to_segment(p, b[0], b[1])))
            .expect("a line");
        let (a, b) = (nearest[0], nearest[1]);
        let t = ((p.1 - a.1) / (b.1 - a.1)).clamp(0.0, 1.0);
        to_segment(p, a, b) < 60.0 && p.0 < a.0 + (b.0 - a.0) * t
    };
    for (s, what) in trees
        .iter()
        .map(|s| (s, "tree"))
        .chain(rocks.iter().map(|s| (s, "rock")))
    {
        let p = (
            (f(s.min.x) + f(s.max.x)) / 2.0,
            (f(s.min.z) + f(s.max.z)) / 2.0,
        );
        let r = (f(s.max.x) - f(s.min.x)) / 2.0;
        assert!(to_line(p, &run) - r > 20.0, "{what} on the drag at {p:?}");
        assert!(
            dist(p, tail) - r > 40.0,
            "{what} where the tail comes up {p:?}"
        );
        assert!(!west(p), "{what} west of the drag at {p:?}");
        assert!(
            !(p.0 + r > a.0 && p.0 - r < b.0 && p.1 + r > a.1 && p.1 - r < b.1),
            "{what} on the animals' ground at {p:?}"
        );
        let clear = if what == "rock" { 30.0 } else { 14.9 };
        assert!(
            to_line(p, &body) - r.min(0.5) > clear,
            "{what} by the body {p:?}"
        );
        assert!(to_line(p, &trail) - r > 5.0, "{what} on the trail at {p:?}");
        for c in bowl::CROSSINGS {
            assert!(dist(p, m(c)) - r > 8.0, "{what} on the crossing {c:?}");
        }
        for t in &shelf {
            assert!(
                f(s.max.x) < f(t.min.x)
                    || f(s.min.x) > f(t.max.x)
                    || f(s.max.z) < f(t.min.z)
                    || f(s.min.z) > f(t.max.z),
                "{what} at {p:?} stands in the Shelf's {t:?}"
            );
        }
    }
    println!(
        "{} trees, {} stones, {} crossings",
        trees.len(),
        rocks.len(),
        bowl::CROSSINGS.len()
    );
}

#[test]
fn the_shaft_continues_above_the_shelf() {
    use sim::underfall::{layout::STEMS, root};
    let land = bowl::land();
    let trunk = bowl::great_tree();
    let (x, z) = trunk.middle();
    assert_eq!((x, z), (q(STEMS[0].0 as f64), q(STEMS[0].1 as f64)));
    assert_eq!(root::shaft_radius(root::ROOF, 0), bowl::GIRTH);
    for i in 0..128 {
        let a = std::f64::consts::TAU * i as f64 / 128.;
        let r = bowl::GIRTH as f64 / 100.;
        let y = q(190.).add(land.height(x.add(q(r * a.cos())), z.add(q(r * a.sin()))));
        assert!(trunk.min.y.raw() < y.raw() && y.raw() < trunk.max.y.raw());
    }
}

#[test]
fn the_buried_boughs_reach_daylight_clear_of_the_hunt() {
    let land = bowl::land();
    for (x, z, r, fork, _) in bowl::leaders() {
        for i in 0..32 {
            let a = std::f64::consts::TAU * i as f64 / 32.;
            let at = |p, d| q((p as f64 + r as f64 * d) / 100.);
            let y = 190. + f(land.height(at(x, a.cos()), at(z, a.sin())));
            assert!(bowl::SHOULDER as f64 / 100. < y);
            assert!(y + 10. < (bowl::SHOULDER + fork) as f64 / 100.);
        }
        for &(a, b, _, radius) in &bowl::TREES {
            assert!(
                i64::from(x - a).pow(2) + i64::from(z - b).pow(2)
                    > i64::from(r + radius + 300).pow(2)
            );
        }
        for &(a, b, radius, _) in &bowl::KNOLLS {
            assert!(
                i64::from(x - a).pow(2) + i64::from(z - b).pow(2) > i64::from(r + radius).pow(2)
            );
        }
    }
}

#[test]
fn the_back_can_stop_partway_through_the_copse() {
    use sim::heave::{BODY_LINE, Heave, length};
    let mut back = Heave::begin(BODY_LINE, 0);
    assert_eq!(back.trees(), bowl::COPSE.len());
    let mut count = 0;
    for (k, tree) in bowl::COPSE.iter().enumerate() {
        let p = m((tree.x, tree.z));
        let r = tree.thick as f64 / 100.;
        assert!(!inside(p, &line(&bowl::NEW_HOLE)));
        for c in bowl::CROSSINGS {
            assert!(dist(p, m(c)) > r + 8., "{k} on a crossing");
        }
        assert!(back.tree(k, 0).unwrap().standing());
    }
    // No timer on a shot. Passing the first stand only, then waiting,
    // must not put the trees further round the bend on the ground.
    back.advance(1, Some(q(260.)));
    let mut stopped = back;
    for k in 0..back.trees() {
        let tr = stopped.tree(k, 400).unwrap();
        if tr.foot.z > q(50.) {
            assert!(tr.standing());
        }
        count += usize::from(tr.lying());
    }
    assert!(count >= 2, "{count} trees down beside the breach");
    stopped.advance(400, Some(q(260.)));
    back.advance(400, Some(length(BODY_LINE)));
    let mut more = 0;
    for k in 0..back.trees() {
        let live = back.tree(k, 800).unwrap();
        let held = stopped.tree(k, 800).unwrap();
        more += usize::from(live.lying() && held.standing());
        if live.lying() {
            let segment = [live.foot, live.tip].map(|v| (f(v.x), f(v.z)));
            for c in bowl::CROSSINGS {
                assert!(
                    to_line(m(c), &segment) > f(live.thick) + 8.,
                    "log {k} at {c:?}"
                );
            }
        }
    }
    println!("{count} trunks down on the first bank, {more} round the bend");
    assert!(more >= 3);
}
