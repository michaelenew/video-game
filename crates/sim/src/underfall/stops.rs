//! **Stops, round 6: sign stands** (`docs/world/stops6-ideas-h.md`, rule R7).
//!
//! Where four or more teeming signs lie within fifteen metres of one another,
//! one flat-topped boulder about a metre high stands at the cluster's edge, so
//! a body can stand on it and see the cluster from above. The signs are the
//! growth table's bones ([`growth::BONES`], a scree entry of that sort): they
//! are the only sign sort in the table, and the trail of prints in
//! `signs.rs` is a fixed line, not a teeming rule, so it is not clustered.
//!
//! **Nothing here is hand-placed.** The clusters are read off
//! [`growth::table`] by a greedy rule (the densest sign first, every sign
//! within [`CLUSTER_RADIUS`] of it joins), a stand is put at the outermost
//! sign of a cluster pushed [`STAND_OUT`] further out, and the first candidate
//! that is clear of the walking line ([`growth::keep_clear`]) and of every hard
//! entry of the table is the one used. One solid per cluster; nothing is in
//! the snapshot and no table changes.
//!
//! **Where it is asked**: only clusters within [`REACH`] of [`REACH_CENTRE`],
//! the ground a body walks to from the spawn (the way down's foot, the plain
//! and the shore as far as the herd). Further off the bones are the table's
//! but out of reach, and each stand there would be a box nobody stands on.
//!
//! **Water**: no log bridge is laid (R3). The land has no channel under six
//! metres with dry banks that a way crosses: its only wet ground is the
//! shallows and the lake (`layout::land`), and `tests/underfall_stops.rs`
//! holds that scan.
//!
//! Data and rules, integers only, no I/O.

use super::growth::{self, Kind, Plant};
use crate::arena::{Material, Solid};
use crate::atlas::Plan;

/// How many signs make a cluster at least.
pub const CLUSTER_MIN: usize = 4;
/// How close two signs must be to one another to be in one cluster, centimetres.
pub const CLUSTER_RADIUS: i64 = 1500;
/// The stand's top over the ground, centimetres: a jump's worth (a Novice
/// climbs it in one), and high enough to see the cluster over.
pub const STAND_HEIGHT: i32 = 100;
/// How far the stand's foot sinks into the ground, centimetres.
pub const STAND_SINK: i32 = 50;
/// Half the stand's width, centimetres (a square block).
pub const STAND_HALF: i32 = 60;
/// How far out from the cluster's outermost sign the stand is put,
/// centimetres.
pub const STAND_OUT: i32 = 100;
/// A stand is clear of a hard entry of the table by this much, centimetres,
/// beyond the entry's own radius.
pub const CLEAR_OF_HARD: i32 = 150;
/// Only clusters within [`REACH`] of this (map centimetres) are made.
pub const REACH_CENTRE: (i32, i32) = (0, 8000);
/// How many stand-lengths out from a sign a stand is tried, at the most.
pub const STAND_TRIES: i32 = 3;
/// How far from [`REACH_CENTRE`] a cluster may be, centimetres.
pub const REACH: i64 = 11000;

/// One cluster of teeming signs and the stand made for it.
#[derive(Clone, Debug)]
pub struct Stand {
    /// The signs of the cluster, map centimetres.
    pub signs: Vec<(i32, i32)>,
    /// The stand's middle on the ground, map centimetres.
    pub at: (i32, i32),
    /// The ground under it, centimetres.
    pub ground: i32,
}

fn d2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    dx * dx + dz * dz
}

/// Every sign of the table within reach, in table order.
pub fn signs() -> Vec<(i32, i32)> {
    growth::table()
        .iter()
        .filter(|p| p.kind == Kind::Scree && p.variant == growth::BONES)
        .map(|p| (p.x, p.z))
        .filter(|&s| d2(s, REACH_CENTRE) <= REACH * REACH)
        .collect()
}

/// **The clusters**: greedy, the densest sign first. A cluster is a sign and
/// every unclaimed sign within [`CLUSTER_RADIUS`] of it; it is kept when it
/// has at least [`CLUSTER_MIN`] members. Returned as indices into `pts`.
pub fn clusters(pts: &[(i32, i32)]) -> Vec<Vec<usize>> {
    let r2 = CLUSTER_RADIUS * CLUSTER_RADIUS;
    let near = |i: usize| pts.iter().filter(|&&q| d2(pts[i], q) <= r2).count();
    let mut order: Vec<usize> = (0..pts.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(near(i)), i));
    let mut used = vec![false; pts.len()];
    let mut out = Vec::new();
    for s in order {
        if used[s] {
            continue;
        }
        let mem: Vec<usize> = (0..pts.len())
            .filter(|&j| !used[j] && d2(pts[s], pts[j]) <= r2)
            .collect();
        if mem.len() >= CLUSTER_MIN {
            for &j in &mem {
                used[j] = true;
            }
            out.push(mem);
        }
    }
    out
}

/// Is a stand's footprint clear of the walking line, of every hard entry of
/// the table and of the stands already made?
fn clear(at: (i32, i32), table: &[Plant], placed: &[(i32, i32)]) -> bool {
    let apart = (2 * STAND_HALF + CLEAR_OF_HARD) as i64;
    growth::keep_clear(at.0, at.1, STAND_HALF)
        && placed.iter().all(|&q| d2(at, q) > apart * apart)
        && table.iter().filter(|p| p.hard).all(|p| {
            let r = p.r + CLEAR_OF_HARD + STAND_HALF;
            d2(at, (p.x, p.z)) > (r as i64) * (r as i64)
        })
}

/// The eight ways round a sign, as unit vectors in thousandths.
const TURNS: [(i64, i64); 8] = [
    (1000, 0),
    (707, 707),
    (0, 1000),
    (-707, 707),
    (-1000, 0),
    (-707, -707),
    (0, -1000),
    (707, -707),
];

/// **The stands**: one for each cluster, at its outermost sign pushed out
/// (or, where that is not clear, round the sign), the outermost sign first. A
/// cluster with no clear spot at all gets none.
pub fn stands() -> Vec<Stand> {
    let pts = signs();
    let table = growth::table();
    let mut placed: Vec<(i32, i32)> = Vec::new();
    let mut out: Vec<Stand> = Vec::new();
    for mem in clusters(&pts) {
        let n = mem.len() as i64;
        let c = (
            (mem.iter().map(|&j| pts[j].0 as i64).sum::<i64>() / n) as i32,
            (mem.iter().map(|&j| pts[j].1 as i64).sum::<i64>() / n) as i32,
        );
        let mut edge: Vec<usize> = mem.clone();
        edge.sort_by_key(|&j| (std::cmp::Reverse(d2(pts[j], c)), j));
        // Outermost sign first; for each, one, two and three stand-lengths
        // out, outward from the cluster's middle and then round the sign: the
        // first spot that is clear wins.
        let found = edge.iter().find_map(|&j| {
            let (vx, vz) = ((pts[j].0 - c.0) as i64, (pts[j].1 - c.1) as i64);
            let len = (vx * vx + vz * vz).isqrt().max(1);
            let out = (vx * 1000 / len, vz * 1000 / len);
            (1..=STAND_TRIES).find_map(|k| {
                std::iter::once(out)
                    .chain(TURNS.iter().copied())
                    .map(|(ux, uz)| {
                        let r = (k * STAND_OUT) as i64;
                        (
                            pts[j].0 + (ux * r / 1000) as i32,
                            pts[j].1 + (uz * r / 1000) as i32,
                        )
                    })
                    .find(|&at| clear(at, table, &placed))
            })
        });
        if let Some(at) = found {
            placed.push(at);
            out.push(Stand {
                signs: mem.iter().map(|&j| pts[j]).collect(),
                at,
                ground: growth::height(at.0, at.1),
            });
        }
    }
    out
}

/// The solid of one stand: a flat-topped block, sunk [`STAND_SINK`] into the
/// ground, [`STAND_HEIGHT`] over it.
pub fn solid_of(s: &Stand) -> Solid {
    let (x, z, y) = (s.at.0, s.at.1, s.ground);
    Solid::cm(
        [x - STAND_HALF, y - STAND_SINK, z - STAND_HALF],
        [x + STAND_HALF, y + STAND_HEIGHT, z + STAND_HALF],
        Material::Rock,
    )
}

/// **Every stand's box**, for the plan's extras.
pub fn solids() -> Vec<Solid> {
    stands().iter().map(solid_of).collect()
}

/// **Put the sign stands on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
