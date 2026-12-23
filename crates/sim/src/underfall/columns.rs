//! **Trees as columns** (the owner, 2026-12-16: the Underfall's trees are
//! climbed by jumping and dashing; `docs/world/up4-ideas-h.md` idea 1): the
//! tallest dry trees of the pit have a spiral of branches up their trunks, a
//! Novice's held jump apart, and a perch at the top.
//!
//! **Nothing here is hand-placed, and the growth table is not changed**
//! (`tests/underfall_table.rs` pins it): [`columns`] reads
//! [`growth::table`] and chooses by a rule, then makes its boxes from the
//! tree it chose, and [`put`] adds them to the plan beside the debris.
//!
//! **Which trees** (the knobs are the constants below): a hard tree of the
//! table ([`MIN_HEIGHT`] tall or more) on dry ([`DRY_MAX`]), flat ([`FLAT_MAX`]
//! over the ring the branches reach) ground, clear of the way down's walking
//! line, the herd's room and the lines of sight kept open (`growth::keep_clear`,
//! `growth::in_the_lens`) and of every other solid the table makes, the best
//! first, each [`SPACING`] from the last, at most [`MAX_COLUMNS`]. "Best" is
//! the bare trunk under the crown ([`crown_floor`]), and two things count for more than any height: a tree whose trunk
//! stands within [`CROSS_MAX`] of a terrace of the way down is a **crossing**
//! ([`WEIGHT_CROSS`]), and one within [`ROUTE_NEAR`] of the line from the way
//! down's foot to the great fall is **on the route** ([`WEIGHT_ROUTE`]).
//!
//! **The branches**: a held jump of a Novice rises 4.0 m and flies 6.3 m
//! (`tests/no_traps.rs`), and the plan is for a newcomer who misjudges by a
//! metre: the first branch is [`FIRST`] over the ground, each is at most
//! [`RISE`] over the last (3.5 m), and each is [`PITCH`] round the trunk from
//! the one under it, so that the outer ends of two are about four metres
//! apart (a gap well under five). A branch is a turned board [`DEPTH`] out
//! from the trunk's face, [`WIDE`] across (half) and [`THICK`] thick (never
//! under 0.3 m), let into the trunk by [`EMBED`]. **The jump from one to the
//! next is made outside the trunk** (from the end of one to the end of the
//! next); a first try with planks laid round the trunk, and another with
//! spokes at 120 degrees, both failed `tests/underfall_columns.rs`, because
//! the inner ends of neighbours are over each other's heads: a body that
//! jumps near the trunk jumps into the board above it.
//!
//! **The top is a perch**, a broad platform ([`PERCH_DEPTH`] out,
//! [`PERCH_WIDE`] across) on a neck that is a board of its own, so that none
//! of it is over the board under it, and the reward: for a crossing, it
//! points at the terrace and is at its height, with the gap across no more
//! than [`GAP_MAX`], so the tree is a way up the cliffs; for the rest it
//! points at the great fall, under the tree's crown ([`CROWN_FLOOR`] by habit, [`CLEAR_UNDER`] short of it, no higher
//! than [`TOP_MAX`]), so it is a view.
//!
//! **The trunk** above the tree's own collision (which ends at its bole) is
//! made here, round, so that the branches have something to be let into.
//! Data and rules, integers only, no I/O; nothing is in the snapshot.

use std::sync::OnceLock;

use super::growth::{self, Kind, Plant};
use super::ledge::{self, ROCKS};
use super::rent;
use crate::arena::{Material, Solid, cm};
use crate::atlas::Plan;
use crate::fixed::Fx;

/// The shortest tree that may be a column, centimetres.
pub const MIN_HEIGHT: i32 = 1200;
/// The wettest ground (`growth::damp`, `0..=1000`) a column may stand on.
pub const DRY_MAX: i32 = 400;
/// The most the ground may vary round the trunk, over the ring the branches
/// reach, centimetres.
pub const FLAT_MAX: i32 = 300;
/// How far apart two columns are at least, centimetres.
pub const SPACING: i32 = 2500;
/// How many columns there are at most.
pub const MAX_COLUMNS: usize = 8;
/// A tree this close to a terrace (the trunk to the nearest of its boxes, in
/// plan) is a crossing, centimetres.
pub const CROSS_MAX: i32 = 900;
/// A tree this close to the line from the way down's foot to the great fall
/// is on the route, centimetres.
pub const ROUTE_NEAR: i32 = 6500;
/// What each is worth in clear trunk, centimetres.
pub const WEIGHT_CROSS: i32 = 2500;
pub const WEIGHT_ROUTE: i32 = 300;
/// **Where a tree's drawn crown begins**, in hundredths of its height over its
/// ground, by habit (`Plant::variant`: broadleaf, conifer, old and gnarled,
/// willow), read off `game::forms::growth::trees`: a broadleaf's lowest clump
/// is about 45 %, a gnarled one's pads about 38 %, a conifer's lowest tier is
/// 14 % (and hangs lower), a willow's skirt about 15 %. Under it the trunk is
/// bare and a board shows from the ground; over it the boards are in leaves.
pub const CROWN_FLOOR: [i32; 4] = [45, 14, 38, 15];
/// A view's perch is this far under the crown's floor, centimetres.
pub const CLEAR_UNDER: i32 = 130;
/// A view needs at least this much bare trunk over the ground (the crown's
/// floor), centimetres: a tree whose crown is lower is not chosen for one.
pub const MIN_CLEAR: i32 = 500;

/// The first branch's top over the ground, centimetres: a held jump rises 400.
pub const FIRST: i32 = 170;
/// The most one branch's top is over the last, centimetres.
pub const RISE: i32 = 320;
/// How far round the trunk each branch is from the one under it: a 16-bit
/// turn (65536 is a whole one), 105 degrees.
pub const PITCH: i32 = 19115;
/// How far a branch stands out of the trunk's face, how wide it is across
/// (half of it), how thick, and how far into the trunk it is let: centimetres.
pub const DEPTH: i32 = 250;
pub const WIDE: i32 = 80;
pub const THICK: i32 = 45;
pub const EMBED: i32 = 30;
/// How far a perch's platform laps back over the neck to it, centimetres.
pub const PERCH_LAP: i32 = 80;
/// **How much wider the made trunk is than the tree's own top**, centimetres.
/// Flush with it, the tree's top was a rim a falling body caught and could not
/// climb (the trunk stood on it), and under a board it hung there for good
/// (map (89.2, 7.7, 69.9), `tests/underfall_hang.rs`). Proud of it, a body
/// has no room to hang from the rim.
pub const COLLAR: i32 = 8;
/// A sample of the ring this much over the tree's own ground is a terrace's
/// top or a cliff, not ground, centimetres.
pub const TERRACE_OVER: i32 = 400;
/// How far past the first board's end a body jumps from, centimetres.
pub const FOOT_OUT: i32 = 150;
/// A body's half-width kept round every board, headroom over it, centimetres.
pub const BODY: i32 = 40;
pub const HEADROOM: i32 = 190;
/// How far a view's perch may be turned off the fall, as 16-bit turns: none,
/// then 45 degrees, then 90, each way.
pub const VIEW_TURNS: [i64; 5] = [0, 8192, -8192, 16384, -16384];
/// The perch: how far out it stands, how wide (half), centimetres.
pub const PERCH_DEPTH: i32 = 340;
pub const PERCH_WIDE: i32 = 190;
/// The widest gap a crossing's perch leaves to the terrace, centimetres.
pub const GAP_MAX: i32 = 450;
/// The longest a perch is made to bridge a gap, centimetres, and how near
/// its end is aimed to come to the terrace.
pub const PERCH_LONGEST: i32 = 520;
pub const GAP_NEAR: i32 = 250;
pub const PERCH_SHORT: i32 = 250;
pub const GAP_LEAST: i32 = 40;
/// The highest a view's perch is, over the ground, centimetres.
pub const TOP_MAX: i32 = 2200;

/// One board of a column.
#[derive(Clone, Copy, Debug)]
pub struct Board {
    /// The top, centimetres on the map.
    pub top: i32,
    /// Which way its middle is from the trunk, a 16-bit turn.
    pub yaw: u16,
    /// How far out of the trunk's axis its outer face is, centimetres.
    pub out: i32,
    pub perch: bool,
}

/// **One column**: the tree it is made of, the boards up it from the ground
/// and what the perch is for.
#[derive(Clone, Debug)]
pub struct Column {
    pub tree: Plant,
    /// The trunk's radius at the perch, centimetres.
    pub radius: i32,
    pub boards: Vec<Board>,
    /// The terrace the perch crosses to (its top, centimetres), if any, and
    /// the nearest point of it to the trunk (map centimetres).
    pub crosses: Option<i32>,
    pub cross_at: Option<(i32, i32)>,
    /// Whether it is on the route to the great fall.
    pub on_route: bool,
    /// Which way round the trunk the spiral goes up: 1 or -1.
    pub turn: i32,
}

fn to_cm(v: Fx) -> i32 {
    ((v.raw() as i64 * 100) >> 16) as i32
}

/// A unit direction from a 16-bit turn.
fn dir(yaw: u16) -> (Fx, Fx) {
    let d = crate::math::V3::from_turns(Fx::from_raw(yaw as i32));
    (d.x, d.z)
}

/// The yaw from one map point to another, a 16-bit turn.
fn yaw_to(from: (i32, i32), to: (i32, i32)) -> u16 {
    crate::math::atan2_turns(cm(to.1 - from.1), cm(to.0 - from.0)).raw() as u16
}

/// Whole centimetres between two map points.
fn dist(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    (dx * dx + dz * dz).isqrt()
}

/// How far a point is from a segment, centimetres.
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

/// The height of the base's own trunk collision above its ground: the same
/// rule as `growth::solids_of`.
fn bole(p: &Plant) -> i32 {
    (p.h * 4 / 10).clamp(350, 800)
}

/// **The trunk's radius at a height** (centimetres on the map): the tree's own
/// collision up to its bole, tapering, and the top's radius over it
/// (`growth::solids_of`).
pub fn trunk_radius(p: &Plant, y: i32) -> i32 {
    let (bot, top) = (p.r * 115 / 100, (p.r * 7 / 10).max(20));
    let (lo, hi) = (p.y - 30, p.y + bole(p));
    if y >= hi {
        top
    } else {
        bot + (top - bot) * (y - lo).max(0) / (hi - lo)
    }
}

/// Every terrace of the way down, as boxes in centimetres: (x0, x1, z0, z1, top).
/// A box's footprint and top, centimetres: x0, x1, z0, z1, top.
type Top = (i32, i32, i32, i32, i32);

/// A box, centimetres: x0, x1, z0, z1, bottom, top.
type Cuboid = (i32, i32, i32, i32, i32, i32);

fn terraces() -> &'static [Top] {
    static T: OnceLock<Vec<Top>> = OnceLock::new();
    crate::lazy::table(&T, || {
        ROCKS
            .iter()
            .flat_map(ledge::slices)
            .map(|s| {
                (
                    to_cm(s.min.x),
                    to_cm(s.max.x),
                    to_cm(s.min.z),
                    to_cm(s.max.z),
                    to_cm(s.max.y),
                )
            })
            .collect()
    })
}

/// The foot of the way down and the foot of the great fall, map centimetres:
/// the line the route runs along.
fn route() -> ((i32, i32), (i32, i32)) {
    let f = rent::FALLS[0];
    ((0, 9000), ((f.x[0] + f.x[1]) / 2 * 100, (f.tip - 1) * 100))
}

/// The nearest terrace box to a point: how far (centimetres), the nearest
/// point of it and its top; only those a column can reach the top of.
fn nearest_terrace(p: &Plant, ground: i32) -> Option<(i64, (i32, i32), i32)> {
    let mut best: Option<(i64, (i32, i32), i32)> = None;
    for &(x0, x1, z0, z1, top) in terraces() {
        if top < ground + FIRST + 100 || top > ground + p.h * 85 / 100 {
            continue;
        }
        let q = (p.x.clamp(x0, x1), p.z.clamp(z0, z1));
        let d = dist((p.x, p.z), q);
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, q, top));
        }
    }
    best
}

/// **How long a crossing's perch is**: out to [`GAP_NEAR`] of the terrace,
/// no shorter than [`PERCH_SHORT`], no longer than [`PERCH_LONGEST`], and
/// never into it ([`GAP_LEAST`] short).
fn crossing_depth(d: i32, r: i32) -> i32 {
    (d - r - GAP_NEAR)
        .clamp(PERCH_SHORT, PERCH_LONGEST)
        .min(d - r - GAP_LEAST)
}

/// A column's reach from its axis, centimetres: how far its boards stand out.
fn reach(p: &Plant, depth: i32) -> i32 {
    (p.r * 115 / 100 + depth).max(0) + PERCH_WIDE
}

/// **How high a tree's crown begins** over its own ground, centimetres.
pub fn crown_floor(p: &Plant) -> i32 {
    p.h * CROWN_FLOOR[(p.variant as usize).min(3)] / 100
}

struct Pick {
    plant: Plant,
    score: i32,
    cross: Option<(i64, (i32, i32), i32)>,
    on_route: bool,
    /// The ground the boards are measured from: the lowest of the ring.
    ground: i32,
}

/// The lowest and highest ground on the ring a body stands on to jump to the
/// first board ([`FOOT_OUT`] past its end).
pub fn ring_of(p: &Plant) -> (i32, i32) {
    let ring = p.r * 115 / 100 + DEPTH + FOOT_OUT;
    let hs: Vec<i32> = (0..8u16)
        .map(|k| {
            let (c, s) = dir(k * 8192);
            growth::height(p.x + p_at(c, ring), p.z + p_at(s, ring))
        })
        // A terrace over the ring is not ground to jump from.
        .filter(|&h| h < p.y + TERRACE_OVER)
        .collect();
    (*hs.iter().min().unwrap(), *hs.iter().max().unwrap())
}

fn candidates() -> Vec<Pick> {
    let (ra, rb) = route();
    let mut out = Vec::new();
    for p in growth::table()
        .iter()
        .filter(|p| p.kind == Kind::Tree && p.hard && p.h >= MIN_HEIGHT)
    {
        let at = (p.x, p.z);
        if growth::damp(p.x, p.z) > DRY_MAX {
            continue;
        }
        let r = p.r * 115 / 100;
        // A crossing, if a terrace is near and the perch can bridge to it.
        let cross = nearest_terrace(p, ring_of(p).0).filter(|&(d, _, _)| {
            d <= CROSS_MAX as i64
                && d as i32 - trunk_radius(p, p.y + p.h) - crossing_depth(d as i32, r) <= GAP_MAX
        });
        let depth = match cross {
            Some((d, _, _)) => crossing_depth(d as i32, r),
            None => PERCH_DEPTH,
        };
        let far = reach(p, depth);
        if !growth::keep_clear(p.x, p.z, far) || growth::in_the_lens(p.x, p.z, far) {
            continue;
        }
        // Flat under the first boards.
        let (lo, hi) = ring_of(p);
        if hi - lo > FLAT_MAX {
            continue;
        }
        // A view's perch is under the crown: no bare trunk, no view.
        if cross.is_none() && crown_floor(p) < MIN_CLEAR {
            continue;
        }
        let on_route = seg_dist(at, ra, rb) <= ROUTE_NEAR as i64;
        out.push(Pick {
            plant: *p,
            score: crown_floor(p)
                + if cross.is_some() { WEIGHT_CROSS } else { 0 }
                + if on_route { WEIGHT_ROUTE } else { 0 },
            cross,
            on_route,
            ground: lo,
        });
    }
    out.sort_by_key(|c| (-c.score, c.plant.x, c.plant.z));
    out
}

/// A 16-bit turn, wrapped.
fn wrap(v: i64) -> u16 {
    v.rem_euclid(65536) as u16
}

/// **The boards of one column**: the perch at the top, the rest down a spiral
/// from it to the ground.
fn build(c: &Pick, turn: i64, off: i64) -> Option<Column> {
    let p = &c.plant;
    let g = c.ground;
    let (top, yaw, crosses) = match c.cross {
        Some((_, q, t)) => (t, yaw_to((p.x, p.z), q), Some(t)),
        None => {
            let f = rent::FALLS[0];
            let to = ((f.x[0] + f.x[1]) / 2 * 100, (f.tip - 1) * 100);
            (
                g + (crown_floor(p) - CLEAR_UNDER).min(TOP_MAX),
                yaw_to((p.x, p.z), to),
                None,
            )
        }
    };
    // How many boards, from the lowest ground there is (the first board is
    // measured from the ground at its own foot, which is no lower).
    let rises = ((top - (g + FIRST)).max(0) + RISE - 1) / RISE;
    let n = rises + 1;
    let yaw = if crosses.is_some() {
        yaw
    } else {
        wrap(yaw as i64 + off)
    };
    let yaw_of = |i: i32| wrap(yaw as i64 - turn * (n - 1 - i) as i64 * PITCH as i64);
    // The first board is FIRST over the ground at its own foot.
    let first = yaw_of(0);
    let (fc, fs) = dir(first);
    let reach = trunk_radius(p, g + FIRST) + DEPTH + FOOT_OUT;
    let g0 = growth::height(p.x + p_at(fc, reach), p.z + p_at(fs, reach)).max(g);
    let total = top - (g0 + FIRST);
    if total < 0 {
        return None;
    }
    let mut boards = Vec::new();
    for i in 0..n {
        let perch = i == n - 1;
        let y = if perch {
            top
        } else {
            g0 + FIRST + total * i / rises.max(1)
        };
        let yaw_i = yaw_of(i);
        let r = trunk_radius(p, y);
        let depth = match (perch, c.cross) {
            (false, _) => DEPTH,
            (true, None) => PERCH_DEPTH,
            (true, Some((d, _, _))) => crossing_depth(d as i32, r),
        };
        boards.push(Board {
            top: y,
            yaw: yaw_i,
            out: r + depth,
            perch,
        });
    }
    Some(Column {
        tree: *p,
        radius: trunk_radius(p, top),
        boards,
        crosses,
        cross_at: c.cross.map(|(_, q, _)| q),
        on_route: c.on_route,
        turn: turn as i32,
    })
}

/// What a column's boards must not be in: every solid of the table, and the
/// terraces of the way down.
fn obstacles() -> Vec<Cuboid> {
    let mut out: Vec<_> = growth::solids()
        .iter()
        .map(|s| {
            (
                to_cm(s.min.x),
                to_cm(s.max.x),
                to_cm(s.min.z),
                to_cm(s.max.z),
                to_cm(s.min.y),
                to_cm(s.max.y),
            )
        })
        .collect();
    out.extend(
        terraces()
            .iter()
            .map(|&(a, b, c, d, t)| (a, b, c, d, t - 4000, t)),
    );
    out
}

/// **Does a column fit**: no board, with the width of a body round it and
/// headroom over it, touches another solid -- except its own trunk -- and the
/// perch's end is clear of the terrace it crosses to.
fn fits(c: &Column) -> bool {
    let obs = obstacles();
    let p = &c.tree;
    c.boards.iter().all(|b| {
        let (mid, wide, long) = plank(c, b);
        let mut t = -wide - BODY;
        while t <= wide + BODY {
            let mut s = mid - long - BODY;
            while s <= mid + long + BODY {
                let (x, z) = at(c, b, s, t);
                for &(x0, x1, z0, z1, y0, y1) in &obs {
                    let own = (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.z);
                    if !own
                        && (x0..=x1).contains(&x)
                        && (z0..=z1).contains(&z)
                        && y0 < b.top + HEADROOM
                        && y1 > b.top - THICK
                    {
                        return false;
                    }
                }
                s += 100;
            }
            t += 100;
        }
        true
    })
}

/// **Every column**, chosen by the rule above, the best first: each tried with
/// the spiral turning either way and, for a view, the perch at the fall or
/// turned off it by [`VIEW_TURNS`], and the first that fits kept.
pub fn columns() -> &'static [Column] {
    static C: OnceLock<Vec<Column>> = OnceLock::new();
    crate::lazy::table(&C, || {
        let mut out: Vec<Column> = Vec::new();
        for c in candidates() {
            if out.len() >= MAX_COLUMNS {
                break;
            }
            let at = (c.plant.x, c.plant.z);
            if out
                .iter()
                .any(|o| dist(at, (o.tree.x, o.tree.z)) < SPACING as i64)
            {
                continue;
            }
            let turns: [i64; 2] = if (c.plant.x ^ c.plant.z) & 8 == 0 {
                [1, -1]
            } else {
                [-1, 1]
            };
            let offs: &[i64] = if c.cross.is_some() { &[0] } else { &VIEW_TURNS };
            let found = offs
                .iter()
                .find_map(|&off| turns.iter().filter_map(|&t| build(&c, t, off)).find(fits));
            if let Some(col) = found {
                out.push(col);
            }
        }
        out
    })
}

/// A point on a board's plan: `radial` out of the trunk's axis along the
/// board's own direction and `lateral` across it (toward the way the spiral
/// turns), map centimetres.
pub fn at(c: &Column, b: &Board, radial: i32, lateral: i32) -> (i32, i32) {
    let (cs, sn) = dir(b.yaw);
    (
        c.tree.x + p_at(cs, radial) - p_at(sn, lateral * c.turn),
        c.tree.z + p_at(sn, radial) + p_at(cs, lateral * c.turn),
    )
}

/// A board's shape: how far out of the axis its middle is, how wide it is
/// across (half) and how long (half), centimetres. A perch is a platform out
/// beyond its neck.
pub fn plank(c: &Column, b: &Board) -> (i32, i32, i32) {
    let r = trunk_radius(&c.tree, b.top);
    let inner = if b.perch {
        (r + DEPTH - PERCH_LAP).min(b.out - 150)
    } else {
        r - EMBED
    };
    (
        (inner + b.out) / 2,
        if b.perch { PERCH_WIDE } else { WIDE },
        (b.out - inner) / 2,
    )
}

/// The board as a solid: turned along its direction.
pub fn board_solid(c: &Column, b: &Board) -> Solid {
    let (mid, wide, long) = plank(c, b);
    let (x, z) = at(c, b, mid, 0);
    Solid::turned(
        cm(x),
        cm(z),
        cm(b.top - THICK),
        cm(b.top),
        cm(long),
        cm(wide),
        Fx::from_raw(b.yaw as i32),
        Material::Wood,
    )
}

fn p_at(unit: Fx, k: i32) -> i32 {
    ((unit.raw() as i64 * k as i64) >> 16) as i32
}

/// **One column's boxes**: the trunk over the tree's own, and its boards.
pub fn column_solids(c: &Column) -> Vec<Solid> {
    let p = &c.tree;
    let mut out = Vec::new();
    let base_top = p.y + bole(p);
    let top = c.boards.last().map_or(base_top, |b| b.top - THICK / 2);
    if top > base_top {
        let r = cm(c.radius + COLLAR);
        out.push(Solid::round(
            cm(p.x),
            cm(p.z),
            cm(p.y - 30),
            cm(top),
            r,
            r,
            Material::Wood,
        ));
    }
    for b in &c.boards {
        if b.perch {
            // The neck: a board as the others are, out to under the platform.
            let r = trunk_radius(p, b.top);
            let neck = Board {
                perch: false,
                out: r + DEPTH,
                ..*b
            };
            out.push(board_solid(c, &neck));
        }
        out.push(board_solid(c, b));
    }
    out.extend(props(c));
    out
}

/// **A neighbour's trunk that ends just under a board is carried up into
/// it**: its top was a rim with no room on it and a roof over it, where a
/// falling body hung for good (map (91.5, 7.4, 68.5), under the perch by the
/// tree at (89.1, 69.7)).
fn props(c: &Column) -> Vec<Solid> {
    let mut out = Vec::new();
    for q in growth::table() {
        if !q.hard || q.kind != Kind::Tree || (q.x, q.z) == (c.tree.x, c.tree.z) {
            continue;
        }
        let qtop = q.y + bole(q);
        let r = trunk_radius(q, qtop);
        // The lowest board over its top that leaves no room to stand there.
        let over = c
            .boards
            .iter()
            .filter(|b| {
                let under = b.top - THICK;
                under > qtop
                    && under - qtop < HEADROOM
                    && board_solid(c, b)
                        .outside_at(cm(q.x), cm(q.z), cm(b.top))
                        .raw()
                        < cm(r).raw()
            })
            .map(|b| b.top - THICK)
            .min();
        if let Some(under) = over {
            let r = cm(r + COLLAR);
            out.push(Solid::round(
                cm(q.x),
                cm(q.z),
                cm(q.y - 30),
                cm(under + THICK),
                r,
                r,
                Material::Wood,
            ));
        }
    }
    out
}

/// **Every column's boxes.**
pub fn solids() -> Vec<Solid> {
    columns().iter().flat_map(column_solids).collect()
}

/// **Put the columns on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
