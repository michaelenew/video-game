//! **Stops, round 6** (`docs/world/stops6-ideas-h.md`, R1, R5, R6, R8, R9;
//! `docs/world/stops6/README.md`): small places a player stops at on the way
//! from the wake spot down the terraces and across to the great fall --
//! something to climb, to look from, to shelter in, or to be drawn to.
//!
//! **One rule, no hand placing.** Walk the main way ([`ways`]: the way down's
//! walking line, then the east shore, the lake and its approach to the stone
//! field at the fall's foot) and every [`SPACING`] take a *station*. Round
//! each station look at every spot within [`SEARCH`] of it and [`LATERAL`] of
//! the way, on a grid, and ask what the spot **offers** -- and the
//! offer is the stop's kind, first offer first:
//!
//! 1. **A lookout knoll** where the ground is a local high point (the spot
//!    stands [`HIGH`] over the lowest ground within [`HIGH_RING`] of it: a
//!    terrace's front, a bank over the water) and nothing in the way hides
//!    the fall from its top: three to five short, stepped slabs of rock.
//! 2. **A crystal shelf** where a crystal cluster of [`LIT_SIZE`] or more
//!    hangs over the spot within [`LIT_REACH`] (the roof is always more than
//!    eight metres over a floor, `crystals::MIN_HEAD`): a rock shelf a jump
//!    up, one step beside it, lit from above.
//! 3. **A sheltered notch** in the lee of a big boulder ([`BIG_BOULDER`]) or of
//!    the wreck: a low overhang a body stands under, a step beside it to
//!    climb onto its roof.
//! 4. **A cairn-shelf** anywhere else: two or three stepped stones.
//!
//! Of a station's spots the best kind wins, then the nearest to the station.
//! A spot whose kind the last two stops were is passed over for another
//! offer where there is one.
//!
//! **Sized to the Novice** (held jump 4.0 m high, 6.3 m long): no step over
//! 1.5 m except onto a shelf's top (3.1 m) and out of deep water (a plinth
//! 3.3 m over the bed), every slab wider than it is tall, none thinner than
//! 2 m on top. **Where nothing is put**: on the walking line, in the herd's
//! kept-clear room and the lens ([`growth::keep_clear`],
//! [`growth::in_the_lens`]), within [`WAY_CLEAR`] of any way, over the crag's
//! footprint, or within [`CLEAR_OF`] of any solid already on the map (the
//! debris flights, the wreck, the columns, the cover, the stone field, the
//! table's trunks and boulders) or of another stop; and only on level ground
//! (the spot's ring varies by at most [`LEVEL`]).
//!
//! Level data, integers only, no I/O; nothing is in the snapshot. Judged by
//! `tests/underfall_stops.rs`, which walks every stop with every mover.

use super::growth::{self, Kind as Sort};
use super::{crystals, debris, layout, spray, wreck};
use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use std::sync::OnceLock;

/// What a stop is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Three to five stepped slabs on a local high point; the top shows the fall.
    Lookout,
    /// A rock shelf a jump up with a step beside it, under a crystal cluster.
    Shelf,
    /// A low overhang in the lee of a boulder or the wreck, with a step beside it.
    Notch,
    /// Two or three stepped stones.
    Cairn,
}

impl Kind {
    /// Every kind, in the order a spot's offers are read.
    pub const ALL: [Kind; 4] = [Kind::Lookout, Kind::Shelf, Kind::Notch, Kind::Cairn];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Lookout => "lookout knoll",
            Kind::Shelf => "crystal shelf",
            Kind::Notch => "sheltered notch",
            Kind::Cairn => "cairn-shelf",
        }
    }
}

// ----------------------------------------------------------------- knobs

/// Between one station and the next along the way, centimetres.
pub const SPACING: i32 = 4000;
/// Where along the way the first station is, centimetres.
pub const FIRST: i32 = 1800;
/// The most a stop's centre is from a way, centimetres: a stop is on the way,
/// not off to one side of it.
pub const LATERAL: i32 = 2000;
/// How far from a station a spot is tried, centimetres.
pub const SEARCH: i32 = 2400;
/// The grid the spots are tried on, centimetres.
pub const GRID: i32 = 200;
/// A stop's rock stands this far from the way's line at the least,
/// centimetres: a stop is never on a way.
pub const WAY_CLEAR: i32 = 450;
/// A stop is this far from any solid already on the map, centimetres.
pub const CLEAR_OF: i32 = 250;
/// How far apart two stops are at the least, centimetres.
pub const APART: i32 = 1200;
/// A spot's ring (the stop's reach) varies by at most this much, centimetres.
pub const LEVEL: i32 = 60;
/// A spot is a local high point when it stands this far over the lowest
/// ground within [`HIGH_RING`], centimetres.
pub const HIGH: i32 = 90;
/// The ring a high point is judged on, centimetres.
pub const HIGH_RING: i32 = 1600;
/// A crystal cluster of this size or more lights a shelf.
pub const LIT_SIZE: u8 = 4;
/// How far, on the ground, a cluster hangs from a shelf's spot, metres.
pub const LIT_REACH: i32 = 9;
/// A boulder this big (footprint radius, centimetres) has a lee.
pub const BIG_BOULDER: i32 = 85;
/// How far a notch's spot is from the boulder or the wreck piece whose lee
/// it is in, centimetres.
pub const LEE_REACH: i32 = 1200;
/// Where the way runs on the east bank, `x` in centimetres: outside the
/// herd's kept-clear room.
pub const EAST_BANK: i32 = 5600;
/// Ground under this (centimetres) is water too deep to wade: the stop
/// stands on a plinth.
pub const DEEP: i32 = -150;
/// A plinth's top over the lake's surface, centimetres.
pub const PLINTH_OVER: i32 = 20;
/// How far a slab's foot sinks into the ground, centimetres.
pub const SINK: i32 = 60;
/// Where the fall is looked at from a lookout: the great fall's foot, map
/// centimetres (`x`, `y`, `z`), a body's chest over the water at its notch.
pub const FALL: (i32, i32, i32) = (0, 200, 58500);
/// The eye over a standing body's feet, centimetres.
pub const EYE: i32 = 160;
/// How near a stop is to every point of the main way, at the most, centimetres
/// (`tests/underfall_stops.rs`).
pub const COVER: i32 = 3500;
/// A trunk is a wall to a line of sight this far out, centimetres.
const SIGHT_MARGIN: i32 = 60;
/// The least a lookout's top is over its ground, centimetres.
const LEAST_TOP: i32 = 330;

// ------------------------------------------------------------------ shapes

/// One slab of rock, in map centimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slab {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub low: i32,
    pub top: i32,
}

impl Slab {
    pub fn solid(&self) -> Solid {
        Solid::cm(
            [self.x.0, self.low, self.z.0],
            [self.x.1, self.top, self.z.1],
            Material::Rock,
        )
    }
    pub fn middle(&self) -> (i32, i32) {
        ((self.x.0 + self.x.1) / 2, (self.z.0 + self.z.1) / 2)
    }
}

/// **One stop**: what it is, where, and the slabs it is built of.
#[derive(Clone, Debug)]
pub struct Stop {
    pub kind: Kind,
    /// The middle, map centimetres.
    pub at: (i32, i32),
    /// The ground at the middle, centimetres.
    pub ground: i32,
    /// The axis step toward the way: a notch opens that way and a shelf's
    /// step is on that side; a body reaches a stop from there.
    pub face: (i32, i32),
    /// Whether it stands on a plinth (slab 0) out of deep water.
    pub plinth: bool,
    /// The slabs. With a plinth, it is slab 0 and the kind's own follow. A
    /// stack (lookout, cairn): slab `i` stands on slab `i - 1`, the last is
    /// the top. A shelf: `[shelf, step]`. A notch: `[wall, roof, step]`.
    pub slabs: Vec<Slab>,
    /// The crystal cluster's or the boulder's (or wreck piece's) place, map
    /// metres, that made it a shelf or a notch.
    pub because: Option<(i32, i32)>,
}

/// A place a hop starts from or lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Ground,
    Slab(usize),
}

impl Stop {
    /// The slab a body ends on: the highest.
    pub fn top(&self) -> &Slab {
        self.slabs.iter().max_by_key(|s| s.top).unwrap()
    }
    /// Its bounding rectangle `((x0, x1), (z0, z1))`.
    pub fn bounds(&self) -> ((i32, i32), (i32, i32)) {
        bounds_of(&self.slabs)
    }
    /// The hops up from the ground to the top, in order.
    pub fn climb(&self) -> Vec<(Spot, Spot)> {
        let o = self.plinth as usize;
        let on = |s: Option<usize>| {
            s.map_or(
                if self.plinth {
                    Spot::Slab(0)
                } else {
                    Spot::Ground
                },
                |i| Spot::Slab(i + o),
            )
        };
        let n = self.slabs.len() - o;
        let own: Vec<(Option<usize>, usize)> = match self.kind {
            // [wall, roof, step]: the step first, then the roof.
            Kind::Notch => vec![(None, 2), (Some(2), 1)],
            // [shelf, step]: the step first, then the shelf.
            Kind::Shelf => vec![(None, 1), (Some(1), 0)],
            _ => (0..n).map(|i| (i.checked_sub(1), i)).collect(),
        };
        let mut out = Vec::new();
        if self.plinth {
            out.push((Spot::Ground, Spot::Slab(0)));
        }
        out.extend(own.into_iter().map(|(f, t)| (on(f), Spot::Slab(t + o))));
        out
    }
}

// ----------------------------------------------------------------- hashing

fn hash(a: i32, b: i32, c: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA6B)
        ^ (c as u32).wrapping_mul(0xC2B2_AE35)
        ^ 0x570B_5EED;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// `lo..=hi` from a hash.
fn between(h: u32, lo: i32, hi: i32) -> i32 {
    lo + (h % (hi - lo + 1) as u32) as i32
}

fn d2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    dx * dx + dz * dz
}

/// Distance from a point to a segment and the nearest point on it.
fn seg_near(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> (i64, (i32, i32)) {
    let (vx, vz) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    let (wx, wz) = ((p.0 - a.0) as i64, (p.1 - a.1) as i64);
    let len2 = vx * vx + vz * vz;
    let t = if len2 == 0 {
        0
    } else {
        (wx * vx + wz * vz).clamp(0, len2)
    };
    let q = if len2 == 0 {
        a
    } else {
        (
            (a.0 as i64 + vx * t / len2) as i32,
            (a.1 as i64 + vz * t / len2) as i32,
        )
    };
    (d2(p, q).isqrt(), q)
}

// -------------------------------------------------------------------- ways

/// **The main way**, map centimetres: the way down's walking line (the wake
/// spot, each terrace's stretch, the plain's exit), then the east bank round
/// the herd's room, the shallows along the shore, the lake and its approach
/// to the near edge of the stone field at the fall's foot (`spray::FIELD_Z`);
/// beyond that the way is the crag's own stones and heaps.
pub fn ways() -> Vec<(i32, i32)> {
    let mut line = growth::walking_line();
    // The walking line ends at the herd's cover, in its kept-clear room: the
    // main way leaves it at the plain's exit and goes round the room's foot.
    line.pop();
    line.extend([
        (1500, 7500),
        (EAST_BANK - 400, 8200),
        (EAST_BANK, 10500),
        (6000, 17000),
        (5000, 25000),
        (3600, 34000),
        (2200, 43000),
        (1000, 50000),
        (400, spray::FIELD_Z.0),
    ]);
    line
}

/// How long the way is, centimetres.
pub fn length(line: &[(i32, i32)]) -> i32 {
    line.windows(2).map(|w| d2(w[0], w[1]).isqrt() as i32).sum()
}

/// The point at arc length `s` along the way, and the unit direction there
/// in thousandths.
pub fn at_arc(line: &[(i32, i32)], s: i32) -> ((i32, i32), (i64, i64)) {
    let mut left = s as i64;
    for w in line.windows(2) {
        let len = d2(w[0], w[1]).isqrt().max(1);
        if left <= len {
            let (vx, vz) = ((w[1].0 - w[0].0) as i64, (w[1].1 - w[0].1) as i64);
            return (
                (
                    (w[0].0 as i64 + vx * left / len) as i32,
                    (w[0].1 as i64 + vz * left / len) as i32,
                ),
                (vx * 1000 / len, vz * 1000 / len),
            );
        }
        left -= len;
    }
    (*line.last().unwrap(), (0, 1000))
}

/// How far a point is from the nearest way, and that nearest point.
pub fn from_way(line: &[(i32, i32)], p: (i32, i32)) -> (i64, (i32, i32)) {
    line.windows(2)
        .map(|w| seg_near(p, w[0], w[1]))
        .min_by_key(|r| r.0)
        .unwrap()
}

// ------------------------------------------------------------ the offers

type Rect = (i32, i32, i32, i32);

/// Every small solid already on the map near a way, as bounding rectangles
/// `(x0, x1, z0, z1)` in centimetres: what a stop keeps [`CLEAR_OF`] of.
fn others() -> &'static [Rect] {
    static OTHERS: OnceLock<Vec<Rect>> = OnceLock::new();
    OTHERS.get_or_init(|| {
        let land = layout::land();
        let mut all: Vec<Solid> = Vec::new();
        all.extend(wreck::solids(&land));
        all.extend(debris::solids());
        all.extend(spray::solids());
        all.extend(super::columns::solids());
        all.extend(layout::shore(&land));
        all.extend(layout::carcass(&land));
        all.extend(super::crag::slices(&super::crag::CRAGS[1]));
        all.extend(growth::solids());
        let cm = |v: crate::fixed::Fx| (v.raw() as i64 * 100 / 65536) as i32;
        all.iter()
            .map(|s| (cm(s.min.x), cm(s.max.x), cm(s.min.z), cm(s.max.z)))
            .collect()
    })
}

/// Is a rectangle clear of every solid on the map by `by`?
fn rect_clear(r: ((i32, i32), (i32, i32)), by: i32) -> bool {
    let ((x0, x1), (z0, z1)) = r;
    others()
        .iter()
        .all(|o| x1 + by < o.0 || x0 - by > o.1 || z1 + by < o.2 || z0 - by > o.3)
}

/// Every hard entry of the table, once.
fn hard() -> &'static [growth::Plant] {
    static HARD: OnceLock<Vec<growth::Plant>> = OnceLock::new();
    HARD.get_or_init(|| growth::table().iter().filter(|p| p.hard).copied().collect())
}

/// The nearest crystal cluster of [`LIT_SIZE`] or more within [`LIT_REACH`]
/// of a point (centimetres), as its map metres.
fn lit_by(p: (i32, i32)) -> Option<(i32, i32)> {
    let reach = (LIT_REACH * 100) as i64;
    crystals::table()
        .iter()
        .filter(|c| c.size >= LIT_SIZE)
        .map(|c| (c.at.x.raw() >> 16, c.at.z.raw() >> 16))
        .filter(|&m| d2((m.0 * 100, m.1 * 100), p) <= reach * reach)
        .min_by_key(|&m| d2((m.0 * 100, m.1 * 100), p))
}

/// The thing whose lee a spot is in: a big boulder of the table or one of
/// the wreck's pieces within [`LEE_REACH`], with the way on the spot's side
/// of it. Its middle in centimetres.
fn lee_of(p: (i32, i32), way: (i32, i32)) -> Option<(i32, i32)> {
    let mut found: Vec<((i32, i32), i32)> = hard()
        .iter()
        .filter(|q| q.kind == Sort::Boulder && q.r >= BIG_BOULDER)
        .map(|q| ((q.x, q.z), q.r))
        .collect();
    found.extend(
        wreck::PIECES
            .iter()
            .map(|&(x, z)| ((x * 100, z * 100), 150)),
    );
    found.push((
        (wreck::HULK.0 * 100, wreck::HULK.1 * 100),
        wreck::HULK_WALL * 20,
    ));
    found
        .into_iter()
        .filter(|&(m, r)| {
            let reach = (LEE_REACH + r) as i64;
            // The way is on the spot's side of the thing: the thing is at its back.
            let away = ((m.0 - p.0) as i64) * ((way.0 - p.0) as i64)
                + ((m.1 - p.1) as i64) * ((way.1 - p.1) as i64);
            d2(m, p) <= reach * reach && away < 0
        })
        .min_by_key(|&(m, _)| d2(m, p))
        .map(|(m, _)| m)
}

/// The heights on a ring round a point: `(highest, lowest)`.
fn ring(p: (i32, i32), r: i32) -> (i32, i32) {
    let (mut hi, mut lo) = (i32::MIN, i32::MAX);
    for (ux, uz) in [
        (1000, 0),
        (707, 707),
        (0, 1000),
        (-707, 707),
        (-1000, 0),
        (-707, -707),
        (0, -1000),
        (707, -707),
    ] {
        let h = growth::height(p.0 + ux * r / 1000, p.1 + uz * r / 1000);
        hi = hi.max(h);
        lo = lo.min(h);
    }
    (hi, lo)
}

/// **Can the fall be seen from a lookout's top?** Not through a trunk, a
/// boulder or a log of the table: a straight line from the eye to the fall's
/// foot, against every hard entry near it. (The test asks the world's own
/// ground with `aim::line_clear` as well.)
fn sees_the_fall(eye: (i32, i32, i32)) -> bool {
    let (ex, ey, ez) = eye;
    let (tx, ty, tz) = FALL;
    let (dx, dz) = ((tx - ex) as i64, (tz - ez) as i64);
    let len2 = (dx * dx + dz * dz).max(1);
    hard().iter().all(|p| {
        let t = (((p.x - ex) as i64 * dx + (p.z - ez) as i64 * dz) * 1000 / len2).clamp(0, 1000);
        if t <= 0 || t >= 1000 {
            return true;
        }
        let (qx, qz) = (ex as i64 + dx * t / 1000, ez as i64 + dz * t / 1000);
        let off = ((p.x as i64 - qx).pow(2) + (p.z as i64 - qz).pow(2)).isqrt() as i32;
        if off > p.r * 115 / 100 + SIGHT_MARGIN {
            return true;
        }
        let y = (ey as i64 + (ty - ey) as i64 * t / 1000) as i32;
        let top = match p.kind {
            Sort::Tree => p.y + (p.h * 4 / 10).clamp(350, 800),
            _ => p.y + p.h,
        };
        y > top + SIGHT_MARGIN
    })
}

// ---------------------------------------------------------------- builders

/// A stack of stepped slabs, the first on `base` (its foot at `foot`), each a
/// rise taller than the last and `d` smaller on every side, the top's half
/// sides `top_half`; nudged by `h`'s bits so no two are alike. Slab `i`
/// stands on slab `i - 1`.
fn stack(
    at: (i32, i32),
    base: i32,
    foot: i32,
    n: i32,
    top_half: (i32, i32),
    d: i32,
    h: u32,
) -> Vec<Slab> {
    let mut out = Vec::new();
    let mut under = base;
    let (mut cx, mut cz) = at;
    for i in 0..n {
        let k = n - 1 - i;
        let half = (top_half.0 + k * d, top_half.1 + k * d * 9 / 10);
        // Each slab sits inside the one below by `d`, nudged toward one side
        // or another by up to `d - 25`.
        if i > 0 {
            let room = d - 25;
            cx += between(h >> (4 * i), -room, room);
            cz += between(h >> (4 * i + 2), -room, room);
        }
        let rise = between(h >> (3 * i + 7), 110, 140);
        let top = under + rise;
        out.push(Slab {
            x: (cx - half.0, cx + half.0),
            z: (cz - half.1, cz + half.1),
            low: if i == 0 { foot } else { under },
            top,
        });
        under = top;
    }
    out
}

/// **A lookout knoll**: three to five stepped slabs.
fn lookout(at: (i32, i32), base: i32, foot: i32, h: u32) -> Vec<Slab> {
    stack(
        at,
        base,
        foot,
        between(h >> 3, 3, 5),
        (between(h >> 11, 150, 190), between(h >> 15, 130, 170)),
        between(h >> 19, 70, 90),
        h,
    )
}

/// **A cairn-shelf**: two or three stepped stones.
fn cairn(at: (i32, i32), base: i32, foot: i32, h: u32) -> Vec<Slab> {
    stack(
        at,
        base,
        foot,
        between(h >> 3, 2, 3),
        (between(h >> 11, 110, 140), between(h >> 15, 100, 130)),
        between(h >> 19, 55, 75),
        h,
    )
}

/// A rectangle given in a stop's own frame -- `d` along `face`, `l` across --
/// as map centimetres about `at`.
fn frame(
    at: (i32, i32),
    face: (i32, i32),
    d: (i32, i32),
    l: (i32, i32),
) -> ((i32, i32), (i32, i32)) {
    let (lo, hi) = (d.0.min(d.1), d.0.max(d.1));
    let (cl, ch) = (l.0.min(l.1), l.0.max(l.1));
    if face.0 != 0 {
        // Along x (signed), across z.
        let (a, b) = (at.0 + face.0 * lo, at.0 + face.0 * hi);
        ((a.min(b), a.max(b)), (at.1 + cl, at.1 + ch))
    } else {
        let (a, b) = (at.1 + face.1 * lo, at.1 + face.1 * hi);
        ((at.0 + cl, at.0 + ch), (a.min(b), a.max(b)))
    }
}

/// **A crystal shelf**: the shelf, a block 3.1 m over the ground, and one
/// step 1.5 m high at its side nearest the way. `[shelf, step]`.
fn shelf(at: (i32, i32), face: (i32, i32), base: i32, foot: i32, h: u32) -> Vec<Slab> {
    let (hd, hl) = (between(h >> 3, 210, 260), between(h >> 7, 260, 320));
    let top = base + between(h >> 11, 300, 320);
    let (x, z) = frame(at, face, (-hd, hd), (-hl, hl));
    let step = base + between(h >> 15, 140, 150);
    let side = if (h >> 19) & 1 == 0 { -1 } else { 1 };
    let (sx, sz) = frame(at, face, (hd, hd + 240), (side * 60 - 150, side * 60 + 150));
    vec![
        Slab {
            x,
            z,
            low: foot,
            top,
        },
        Slab {
            x: sx,
            z: sz,
            low: foot,
            top: step,
        },
    ]
}

/// **A sheltered notch**: `[wall, roof, step]`. The wall is the back, 2.5 m
/// high; the roof lies on it and reaches out over the floor to a body's
/// standing room, 0.8 m thick; the step stands against the roof's side, 1.5 m
/// high, for a jump onto it. It opens toward `face`.
fn notch(at: (i32, i32), face: (i32, i32), base: i32, foot: i32, h: u32) -> Vec<Slab> {
    let clear = between(h >> 3, 240, 260);
    let hl = between(h >> 7, 230, 270);
    let (wx, wz) = frame(at, face, (-340, -140), (-hl, hl));
    let (rx, rz) = frame(at, face, (-340, 240), (-hl, hl));
    let side = if (h >> 11) & 1 == 0 { -1 } else { 1 };
    let (sx, sz) = frame(at, face, (-60, 200), (side * hl, side * (hl + 260)));
    vec![
        Slab {
            x: wx,
            z: wz,
            low: foot,
            top: base + clear,
        },
        Slab {
            x: rx,
            z: rz,
            low: base + clear,
            top: base + clear + 80,
        },
        Slab {
            x: sx,
            z: sz,
            low: foot,
            top: base + between(h >> 15, 140, 150),
        },
    ]
}

/// The axis step that points from `from` to `to`.
fn axis_toward(from: (i32, i32), to: (i32, i32)) -> (i32, i32) {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    if dx.abs() >= dz.abs() {
        (dx.signum(), 0)
    } else {
        (0, dz.signum())
    }
}

/// **What a spot offers**, first offer first and every one it has: a cairn
/// is always the last (a spot offers nothing it cannot make), each with what
/// it is because of.
pub fn offers(p: (i32, i32), ground: i32, way: (i32, i32)) -> Vec<(Kind, Option<(i32, i32)>)> {
    let mut out = Vec::new();
    let (_, lo) = ring(p, HIGH_RING);
    // A local high point: a lookout, if the fall is in sight from the top
    // (taken at its lowest).
    if ground - lo >= HIGH && ground >= DEEP && sees_the_fall((p.0, ground + LEAST_TOP + EYE, p.1))
    {
        out.push((Kind::Lookout, None));
    }
    if let Some(m) = lit_by(p) {
        out.push((Kind::Shelf, Some(m)));
    }
    if let Some(m) = lee_of(p, way) {
        out.push((Kind::Notch, Some((m.0 / 100, m.1 / 100))));
    }
    out.push((Kind::Cairn, None));
    out
}

fn bounds_of(slabs: &[Slab]) -> ((i32, i32), (i32, i32)) {
    (
        (
            slabs.iter().map(|s| s.x.0).min().unwrap(),
            slabs.iter().map(|s| s.x.1).max().unwrap(),
        ),
        (
            slabs.iter().map(|s| s.z.0).min().unwrap(),
            slabs.iter().map(|s| s.z.1).max().unwrap(),
        ),
    )
}

/// Build the stop for a spot, or `None` where it does not fit (not level, on
/// top of something, too near a way).
pub fn build(
    p: (i32, i32),
    kind: Kind,
    because: Option<(i32, i32)>,
    line: &[(i32, i32)],
    placed: &[Stop],
) -> Result<Stop, &'static str> {
    let h = hash(p.0, p.1, kind as i32);
    let (way_d, way_p) = from_way(line, p);
    let face = axis_toward(p, way_p);
    let reach = match kind {
        Kind::Lookout => 600,
        Kind::Shelf => 440,
        Kind::Notch => 560,
        Kind::Cairn => 320,
    };
    let (hi, lo) = ring(p, reach);
    if hi - lo > LEVEL {
        return Err("not level");
    }
    if way_d < (reach + WAY_CLEAR) as i64 {
        return Err("on a way");
    }
    let deep = hi < DEEP;
    // A deep bed is stood on a plinth, a hand over the surface.
    let (base, foot) = if deep {
        (PLINTH_OVER, PLINTH_OVER - 60)
    } else {
        (hi, lo - SINK)
    };
    let mut slabs = match kind {
        Kind::Lookout => lookout(p, base, foot, h),
        Kind::Cairn => cairn(p, base, foot, h),
        Kind::Shelf => shelf(p, face, base, foot, h),
        Kind::Notch => notch(p, face, base, foot, h),
    };
    if deep {
        let (x, z) = bounds_of(&slabs);
        slabs.insert(
            0,
            Slab {
                x: (x.0 - 60, x.1 + 60),
                z: (z.0 - 60, z.1 + 60),
                low: lo - SINK,
                top: PLINTH_OVER,
            },
        );
    }
    let stop = Stop {
        kind,
        at: p,
        ground: growth::height(p.0, p.1),
        face,
        plinth: deep,
        slabs,
        because,
    };
    let r = stop.bounds();
    if !rect_clear(r, CLEAR_OF) {
        return Err("on a solid");
    }
    if !growth::keep_clear(p.0, p.1, reach) {
        return Err("in the kept-clear ground");
    }
    if growth::in_the_lens(p.0, p.1, reach) {
        return Err("in the lens");
    }
    let (fx0, fx1, fz0, fz1) = spray::footprint();
    let ((bx0, bx1), (bz0, bz1)) = r;
    if bx1 + 800 > fx0 * 100
        && bx0 - 800 < fx1 * 100
        && bz1 + 800 > fz0 * 100
        && bz0 - 800 < fz1 * 100
    {
        return Err("at the crag");
    }
    let gap = |a: (i32, i32), b: (i32, i32)| (b.0 - a.1).max(a.0 - b.1).max(0) as i64;
    if placed.iter().any(|q| {
        let (a, b) = (q.bounds(), r);
        let (dx, dz) = (gap(a.0, b.0), gap(a.1, b.1));
        (dx * dx + dz * dz).isqrt() < APART as i64
    }) {
        return Err("by another stop");
    }
    Ok(stop)
}

/// **The stops**: one for each station along the way, built once.
pub fn stops() -> &'static [Stop] {
    static STOPS: OnceLock<Vec<Stop>> = OnceLock::new();
    STOPS.get_or_init(place)
}

pub fn place() -> Vec<Stop> {
    let line = ways();
    let total = length(&line);
    let mut out: Vec<Stop> = Vec::new();
    let mut s = FIRST;
    while s <= total {
        let (c, _) = at_arc(&line, s);
        let mut best: Option<(i64, Stop)> = None;
        let mut dx = -SEARCH;
        while dx <= SEARCH {
            let mut dz = -SEARCH;
            while dz <= SEARCH {
                let p = (c.0 + dx, c.1 + dz);
                let near = d2(p, c);
                let (way_d, wp) = from_way(&line, p);
                if near <= (SEARCH as i64).pow(2) && way_d <= LATERAL as i64 {
                    let ground = growth::height(p.0, p.1);
                    for (kind, because) in offers(p, ground, wp) {
                        // The same kind three times running is passed over.
                        let tired = out.len() >= 2
                            && out[out.len() - 1].kind == kind
                            && out[out.len() - 2].kind == kind;
                        if let Ok(stop) = build(p, kind, because, &line, &out) {
                            // The best kind, then the nearest to the station.
                            let rank = Kind::ALL.iter().position(|&k| k == kind).unwrap() as i64;
                            let score =
                                (tired as i64) * 1_000_000_000_000 + rank * 1_000_000_000 + near;
                            if best.as_ref().is_none_or(|b| score < b.0) {
                                best = Some((score, stop));
                            }
                            break;
                        }
                    }
                }
                dz += GRID;
            }
            dx += GRID;
        }
        if let Some((_, stop)) = best {
            out.push(stop);
        }
        s += SPACING;
    }
    out
}

/// **Every stop's boxes**, for the plan's extras.
pub fn solids() -> Vec<Solid> {
    stops()
        .iter()
        .flat_map(|s| s.slabs.iter().map(|b| b.solid()))
        .collect()
}

/// **Put the stops on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
