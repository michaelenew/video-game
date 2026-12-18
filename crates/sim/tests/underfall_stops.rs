//! **The Underfall's stops, round 6** (`sim::underfall::stops`, rule R7 of
//! `docs/world/stops6-ideas-h.md`).
//!
//! **Log bridges (R3) are not built, and this file holds why**: the land has
//! no channel under six metres with dry banks that a way crosses. The only
//! wet ground is the shallows and the lake, and [`no_channel_under_six_metres`]
//! scans it, so a change to the land that makes one fails here and asks for
//! the bridge rule then.
//!
//! Sign stands: every cluster of teeming signs has a stand within four metres
//! of one of its signs, every stand is one solid on dry ground, and no stand
//! lies on the way down's walking line where it would block it.

use sim::underfall::growth;
use sim::underfall::layout;
use sim::underfall::stops::{self, CLUSTER_MIN, STAND_HALF};
use sim::{Fx, arena::Shape};

fn d2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    dx * dx + dz * dz
}

/// Distance from a point to a segment, centimetres, by integer work.
fn seg_dist(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> i64 {
    let (vx, vz) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    let (wx, wz) = ((p.0 - a.0) as i64, (p.1 - a.1) as i64);
    let len2 = vx * vx + vz * vz;
    let t = if len2 == 0 {
        0
    } else {
        (wx * vx + wz * vz).clamp(0, len2)
    };
    let (qx, qz) = if len2 == 0 {
        (a.0 as i64, a.1 as i64)
    } else {
        (a.0 as i64 + vx * t / len2, a.1 as i64 + vz * t / len2)
    };
    let (dx, dz) = (p.0 as i64 - qx, p.1 as i64 - qz);
    (dx * dx + dz * dz).isqrt()
}

#[test]
fn there_are_a_few_stands_and_none_is_a_crowd() {
    let pts = stops::signs();
    let cs = stops::clusters(&pts);
    let st = stops::stands();
    println!(
        "{} signs in reach, {} clusters, {} stands",
        pts.len(),
        cs.len(),
        st.len()
    );
    for s in &st {
        println!(
            "  stand at ({:.1}, {:.1}) m, ground {:.2} m, {} signs",
            s.at.0 as f32 / 100.0,
            s.at.1 as f32 / 100.0,
            s.ground as f32 / 100.0,
            s.signs.len()
        );
    }
    assert!(!st.is_empty(), "the reach holds a cluster");
    assert!(
        stops::solids().len() < 30,
        "{} solids in all",
        stops::solids().len()
    );
    assert!(
        cs.iter().all(|c| c.len() >= CLUSTER_MIN),
        "a cluster under {CLUSTER_MIN} signs"
    );
}

#[test]
fn every_cluster_has_a_stand_within_four_metres_of_a_sign() {
    let pts = stops::signs();
    let cs = stops::clusters(&pts);
    let st = stops::stands();
    let line = growth::walking_line();
    let mut unstood = Vec::new();
    for c in &cs {
        let members: Vec<(i32, i32)> = c.iter().map(|&i| pts[i]).collect();
        let stand = st
            .iter()
            .find(|s| s.signs.iter().all(|p| members.contains(p)));
        let Some(stand) = stand else {
            unstood.push(members);
            continue;
        };
        let near = members.iter().map(|&p| d2(stand.at, p)).min().unwrap();
        assert!(
            near <= 400 * 400,
            "the stand at ({}, {}) is {:.2} m from its cluster",
            stand.at.0,
            stand.at.1,
            (near as f64).sqrt() / 100.0
        );
    }
    // A cluster with no stand is one where every spot near it would stand on
    // the walking line. There is at most one, and it lies on the line itself
    // (the carcass's ring at the way's end), so no stand is made for it.
    for members in &unstood {
        let n = members.len() as i64;
        let c = (
            (members.iter().map(|p| p.0 as i64).sum::<i64>() / n) as i32,
            (members.iter().map(|p| p.1 as i64).sum::<i64>() / n) as i32,
        );
        let d = line
            .windows(2)
            .map(|w| seg_dist(c, w[0], w[1]))
            .min()
            .unwrap();
        assert!(
            d < 800,
            "a cluster at ({}, {}) has no stand and is {:.2} m off the line",
            c.0,
            c.1,
            d as f32 / 100.0
        );
    }
    assert!(
        unstood.len() <= 1,
        "{} clusters have no stand",
        unstood.len()
    );
}

#[test]
fn every_stand_is_one_dry_block_on_the_ground_it_stands_on() {
    let land = layout::land();
    for s in stops::stands() {
        let name = format!("({}, {})", s.at.0 / 100, s.at.1 / 100);
        // Dry: the land is not under water where the stand stands (the land
        // works in metres).
        let at = land.sample(Fx::ratio(s.at.0, 100), Fx::ratio(s.at.1, 100));
        assert!(at.water.is_none(), "stand {name} is under water");
        assert_eq!(
            s.ground,
            growth::height(s.at.0, s.at.1),
            "stand {name} is not on the ground"
        );
        let b = stops::solid_of(&s);
        assert!(matches!(b.shape, Shape::Box), "stand {name} is not a box");
        // Its top is a metre over the ground it stands on, to a tenth.
        let top = b.max.y.sub(sim::arena::cm(s.ground));
        assert!(
            top >= Fx::ratio(90, 100) && top <= Fx::ratio(110, 100),
            "stand {name} tops {top:?} over its ground"
        );
    }
    assert_eq!(
        stops::solids().len(),
        stops::stands().len(),
        "one solid per stand"
    );
}

#[test]
fn no_stand_is_on_the_walking_line() {
    let line = growth::walking_line();
    for s in stops::stands() {
        let name = format!("({}, {})", s.at.0 / 100, s.at.1 / 100);
        for w in line.windows(2) {
            let d = seg_dist(s.at, w[0], w[1]);
            assert!(
                d > (STAND_HALF + 50) as i64,
                "stand {name} is {:.2} m from the walking line",
                d as f32 / 100.0
            );
        }
    }
}

/// **No channel under six metres, anywhere the land is walked**: a run of
/// water across a row or a column of the land, under six metres wide and with
/// dry ground on both sides, is a channel that a log could bridge (R3). The
/// land has none; the only wet ground is the shallows and the lake. Runs under
/// a metre are a single sample at a shore's edge, not a channel.
#[test]
fn no_channel_under_six_metres() {
    let land = layout::land();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let step = 0.5f32;
    let wet = |x: f32, z: f32| land.sample(f(x), f(z)).water.is_some();
    let (lo, hi) = (-120.0f32, 120.0f32);
    let mut channels = Vec::new();
    // Rows: along x, at each z.
    let mut z = 0.0f32;
    while z <= 260.0 {
        let mut x = lo;
        let mut start: Option<f32> = None;
        while x <= hi + step {
            let w = x <= hi && wet(x, z);
            match (start, w) {
                (None, true) => start = Some(x),
                (Some(s), false) => {
                    let width = x - s;
                    if s > lo && x <= hi && (1.0..6.0).contains(&width) {
                        channels.push(format!("row z {z}: x {s}..{x}"));
                    }
                    start = None;
                }
                _ => {}
            }
            x += step;
        }
        z += step;
    }
    // Columns: along z, at each x.
    let mut x = lo;
    while x <= hi {
        let mut z = 0.0f32;
        let mut start: Option<f32> = None;
        while z <= 260.0 + step {
            let w = z <= 260.0 && wet(x, z);
            match (start, w) {
                (None, true) => start = Some(z),
                (Some(s), false) => {
                    let width = z - s;
                    if s > 0.0 && z <= 260.0 && (1.0..6.0).contains(&width) {
                        channels.push(format!("column x {x}: z {s}..{z}"));
                    }
                    start = None;
                }
                _ => {}
            }
            z += step;
        }
        x += step;
    }
    assert!(
        channels.is_empty(),
        "channels under six metres that a log could bridge (R3): {channels:?}"
    );
}
