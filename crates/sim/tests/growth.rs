//! **What grows and lies on the Underfall's ground** (`sim::underfall::growth`,
//! the owner 2026-12-09: "Real life is intricate"): the table is deterministic,
//! natural -- clustered, no two neighbours of a kind alike, nothing in rows --
//! and holds clear what the play needs clear: nothing collides on the take's
//! corridor, the herd's room or loop, the way down's walking line, the carcass
//! or the lines of sight from the places to stand. What a body can hide behind
//! or stand on collides; the rest costs the simulation nothing.

use sim::arena::Shape;
use sim::underfall::growth::{self, Kind, Plant};
use sim::underfall::{HERD_HOME, LOOP, cover, layout};

fn seg_dist(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> f64 {
    let (px, pz, ax, az, bx, bz) = (
        p.0 as f64, p.1 as f64, a.0 as f64, a.1 as f64, b.0 as f64, b.1 as f64,
    );
    let (dx, dz) = (bx - ax, bz - az);
    let l2 = dx * dx + dz * dz;
    let t = if l2 == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (pz - az) * dz) / l2).clamp(0.0, 1.0)
    };
    ((px - ax - dx * t).powi(2) + (pz - az - dz * t).powi(2)).sqrt()
}

fn hard() -> Vec<Plant> {
    growth::table().iter().filter(|p| p.hard).copied().collect()
}

/// The table is the same every time and has every kind in it.
#[test]
fn the_table_is_deterministic_and_has_every_kind() {
    let a = growth::table();
    for k in growth::KINDS {
        let n = a.iter().filter(|p| p.kind == k).count();
        assert!(n >= 20, "{k:?}: only {n}");
    }
    // Landmarks: a few trees much bigger than the rest.
    let big = a
        .iter()
        .filter(|p| p.kind == Kind::Tree && p.h >= 2600)
        .count();
    assert!((3..=60).contains(&big), "{big} landmark trees");
    // The same solids twice.
    let (x, y) = (growth::solids(), growth::solids());
    assert_eq!(x.len(), y.len());
    for (a, b) in x.iter().zip(&y) {
        assert_eq!((a.min, a.max), (b.min, b.max));
    }
}

/// Only what a body can hide behind or stand on collides, and the small stuff
/// does not.
#[test]
fn only_trunks_boulders_and_big_logs_collide() {
    for p in growth::table() {
        match p.kind {
            Kind::Tree | Kind::Boulder | Kind::Log => {}
            _ => assert!(!p.hard, "{:?} at ({}, {}) collides", p.kind, p.x, p.z),
        }
        if p.kind == Kind::Log && p.hard {
            assert!(p.h >= 55, "a small log collides");
        }
    }
    let solids = growth::solids();
    assert!(solids.len() >= 100, "{} solids", solids.len());
    assert!(
        solids.len() <= 900,
        "{} solids of growth: the sim reads these near a body",
        solids.len()
    );
    for s in &solids {
        assert!(
            !matches!(s.shape, Shape::Box),
            "a ruled box of growth: {s:?}"
        );
    }
    let all = layout::extras(&layout::land());
    for s in &solids {
        assert!(
            all.iter().any(|a| a.min == s.min && a.max == s.max),
            "not in the map"
        );
    }
}

/// **Nothing collides on the take's corridor or the herd's loop and room, the
/// way down's walking line, the carcass, or the lines of sight.**
#[test]
fn nothing_collides_where_play_needs_it_clear() {
    let (hx, hz) = HERD_HOME;
    let loop_pts: Vec<(i32, i32)> =
        std::iter::once((hx + sim::underfall::DEN.0, hz + sim::underfall::DEN.1))
            .chain(LOOP.iter().map(|&(dx, dz)| (hx + dx, hz + dz)))
            .map(|(x, z)| (x * 100, z * 100))
            .collect();
    let line = growth::walking_line();
    let herd = (hx * 100, hz * 100);
    let body = ((hx + 10) * 100, (hz - 35) * 100);
    let mut checked = 0;
    for p in hard() {
        let at = (p.x, p.z);
        let r = p.r as f64;
        // The hunter's loop and its drag.
        for w in loop_pts.windows(2) {
            assert!(
                seg_dist(at, w[0], w[1]) > r + 500.0,
                "{:?} at {at:?} is on the take's loop",
                p.kind
            );
        }
        // The corridor from the water to the body (x -3..12, z 88..102).
        assert!(
            !(p.x + p.r > -300 && p.x - p.r < 1200 && p.z + p.r > 8800 && p.z - p.r < 10200),
            "{:?} at {at:?} is in the hunter's corridor",
            p.kind
        );
        // The herd's room and the hunter's: the water from z 100, 48 m across.
        assert!(
            !(p.x + p.r > -4800 && p.x - p.r < 4800 && p.z + p.r > 7600 && p.z - p.r < 15000),
            "{:?} at {at:?} is in the herd's room",
            p.kind
        );
        // The way down's walking line, and the walk to the bank.
        for w in line.windows(2) {
            assert!(
                seg_dist(at, w[0], w[1]) > r + 300.0,
                "{:?} at {at:?} is on the way down's walking line",
                p.kind
            );
        }
        // The carcass.
        assert!(
            seg_dist(at, (800, 7800), (1400, 7900)) > r + 400.0,
            "{:?} at {at:?} is on the carcass",
            p.kind
        );
        // The places to stand see the herd and the body.
        for &(name, sx, sz) in cover::SPOTS {
            for to in [herd, body] {
                assert!(
                    seg_dist(at, (sx, sz), to) > r + 200.0,
                    "{:?} at {at:?} is on the line from {name}",
                    p.kind
                );
            }
        }
        checked += 1;
    }
    assert!(checked > 100);
}

/// **No two neighbours of a kind alike in size, and no three in a row.**
#[test]
fn nothing_is_alike_or_in_a_row() {
    let t = growth::table();
    let near = |i: usize, reach: i64| -> Vec<usize> {
        let p = &t[i];
        (0..t.len())
            .filter(|&j| {
                j != i && t[j].kind == p.kind && {
                    let (dx, dz) = ((t[j].x - p.x) as i64, (t[j].z - p.z) as i64);
                    dx * dx + dz * dz < reach * reach
                }
            })
            .collect()
    };
    // Alike within seven metres: both radius and height within a twentieth.
    // (Checked over a stride, the whole table being long; a fixed stride is
    // not random.)
    let (mut alike, mut rows, mut n) = (0, 0, 0);
    let dist =
        |a: &Plant, b: &Plant| (((a.x - b.x) as f64).powi(2) + ((a.z - b.z) as f64).powi(2)).sqrt();
    for i in (0..t.len()).step_by(3) {
        n += 1;
        let ns = near(i, 700);
        for &j in &ns {
            let (a, b) = (&t[i], &t[j]);
            if (a.r - b.r).abs() * 20 <= a.r.max(b.r) && (a.h - b.h).abs() * 20 <= a.h.max(b.h) {
                alike += 1;
                eprintln!("alike: {a:?} / {b:?}");
            }
        }
        // The two nearest, on a line through it, spaced alike.
        let mut by: Vec<(f64, usize)> = ns.iter().map(|&j| (dist(&t[i], &t[j]), j)).collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        if by.len() >= 2 {
            let (a, b, c) = (&t[by[0].1], &t[i], &t[by[1].1]);
            let (ax, az) = ((a.x - b.x) as f64, (a.z - b.z) as f64);
            let (cx, cz) = ((c.x - b.x) as f64, (c.z - b.z) as f64);
            let (la, lc) = ((ax * ax + az * az).sqrt(), (cx * cx + cz * cz).sqrt());
            let cos = (ax * cx + az * cz) / (la * lc);
            if cos < -0.99 && (la - lc).abs() * 10.0 <= la.max(lc) {
                rows += 1;
            }
        }
    }
    eprintln!("{n} checked: {alike} alike, {rows} in a row");
    assert_eq!(alike, 0, "{alike} neighbours alike in size");
    assert_eq!(rows, 0, "{rows} of three in a row");
}

/// Clumps with gaps: thick where it is damp, thin on the trodden ground.
#[test]
fn it_is_clustered_and_it_follows_the_ground() {
    // Reeds stand at the waterline and nowhere dry.
    let t = growth::table();
    let reeds: Vec<&Plant> = t.iter().filter(|p| p.kind == Kind::Reed).collect();
    assert!(reeds.len() >= 150, "{} reed clumps", reeds.len());
    let mean_damp: i32 =
        reeds.iter().map(|p| growth::damp(p.x, p.z)).sum::<i32>() / reeds.len() as i32;
    assert!(mean_damp > 800, "reeds stand at mean damp {mean_damp}");
    // Bushes: more of them on damp or sheltered ground than on dry open.
    let bushes: Vec<&Plant> = t.iter().filter(|p| p.kind == Kind::Bush).collect();
    let sheltered = bushes
        .iter()
        .filter(|p| growth::lee(p.x, p.z) > 450 || growth::damp(p.x, p.z) > 450)
        .count();
    assert!(
        sheltered * 100 / bushes.len() >= 55,
        "{sheltered} of {} bushes in the lee or the damp",
        bushes.len()
    );
    // Clustering: count of bushes per 12 m cell has a spread, not a plain.
    let mut cells = std::collections::HashMap::new();
    for p in &bushes {
        *cells.entry((p.x / 1200, p.z / 1200)).or_insert(0) += 1;
    }
    let max = cells.values().copied().max().unwrap_or(0);
    let mean = bushes.len() as f64 / cells.len() as f64;
    assert!(
        max as f64 > mean * 2.2,
        "bushes are spread evenly: max {max}, mean {mean:.1}"
    );
    // Trodden ground: held low. The walking line, the loop and the carcass.
    for &(x, z) in &growth::walking_line() {
        assert!(growth::trodden(x, z) >= 800, "({x}, {z}) is not trodden");
    }
    let (hx, hz) = HERD_HOME;
    for (dx, dz) in LOOP {
        assert!(growth::trodden((hx + dx) * 100, (hz + dz) * 100) >= 800);
    }
    // Every field is in range, everywhere.
    for x in (-20000..=20000).step_by(1700) {
        for z in (2600..=40000).step_by(1900) {
            for v in [
                growth::damp(x, z),
                growth::lee(x, z),
                growth::trodden(x, z),
                growth::rock(x, z),
                growth::density(Kind::Bush, x, z),
            ] {
                assert!((0..=1000).contains(&v), "{v} at ({x}, {z})");
            }
        }
    }
}

/// **Reeds along the whole waterline**: wherever the shallows meet the bank, a
/// reed bed is within a few metres, but at the herd's own wallow, which is bare
/// on purpose.
#[test]
fn the_whole_waterline_has_reeds() {
    let t = growth::table();
    let land = layout::land();
    let wet = |x: i32, z: i32| {
        land.sample(sim::Fx::ratio(x, 100), sim::Fx::ratio(z, 100))
            .water
            .is_some()
    };
    let (mut edge, mut with, mut herd) = (0, 0, 0);
    for z in (12000..=70000).step_by(300) {
        for x in (-25000..=25000).step_by(200) {
            if wet(x, z) != wet(x + 200, z) {
                if growth::trodden(x, z) > 450 {
                    herd += 1;
                    continue;
                }
                edge += 1;
                let near = t.iter().any(|p| {
                    p.kind == Kind::Reed && (p.x - x).abs() < 1400 && (p.z - z).abs() < 1400
                });
                with += near as i32;
            }
        }
    }
    eprintln!("{edge} bank points, {with} with reeds in 14 m, {herd} trodden");
    assert!(edge > 200);
    assert!(
        with * 100 / edge >= 80,
        "{with} of {edge} waterline points have reeds"
    );
}

/// A stable report of what the table is made of.
#[test]
fn the_counts() {
    let t = growth::table();
    for k in growth::KINDS {
        let n = t.iter().filter(|p| p.kind == k).count();
        let h = t.iter().filter(|p| p.kind == k && p.hard).count();
        eprintln!("{k:?}: {n} ({h} collide)");
    }
    eprintln!("{} entries, {} solids", t.len(), growth::solids().len());
}

/// **Trodden is the paths, not the bank**: the dry ground within sixty metres
/// of the herd's home is mostly not trodden (the grass grows there), while the
/// walking line, the loop, the carcass and the prints are.
#[test]
fn trodden_is_the_paths_not_the_bank() {
    let land = layout::land();
    let (hx, hz) = HERD_HOME;
    let (cx, cz) = (hx * 100, hz * 100);
    let (mut dry, mut worn) = (0, 0);
    for z in ((cz - 6000)..=(cz + 6000)).step_by(100) {
        for x in ((cx - 6000)..=(cx + 6000)).step_by(100) {
            if land
                .sample(sim::Fx::ratio(x, 100), sim::Fx::ratio(z, 100))
                .water
                .is_some()
            {
                continue;
            }
            dry += 1;
            worn += (growth::trodden(x, z) > 500) as i32;
        }
    }
    eprintln!("bank share trodden: {worn} of {dry}");
    assert!(dry > 3000);
    assert!(
        worn * 100 / dry < 25,
        "{worn} of {dry} dry bank points are trodden"
    );
    for (dx, dz) in LOOP {
        assert!(growth::trodden((hx + dx) * 100, (hz + dz) * 100) >= 800);
    }
    for p in growth::walking_line().windows(2) {
        let (x, z) = ((p[0].0 + p[1].0) / 2, (p[0].1 + p[1].1) / 2);
        assert!(growth::trodden(x, z) >= 800, "walking line at ({x}, {z})");
    }
    assert!(growth::trodden(1400, 7850) >= 800, "carcass");
    let (f, t) = (sim::underfall::signs::FROM, sim::underfall::signs::TO);
    for i in 0..=4 {
        let (x, z) = (f.0 + (t.0 - f.0) * i / 4, f.1 + (t.1 - f.1) * i / 4);
        assert!(
            growth::trodden(x * 100, z * 100) >= 800,
            "prints at ({x}, {z})"
        );
    }
}
