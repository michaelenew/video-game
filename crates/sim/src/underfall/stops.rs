//! **Stops, round 7** (`docs/world/stops7/README.md`, from round 6's
//! `docs/world/stops6/README.md`): small places a player stops at on the way
//! from the wake spot down the terraces and across to the great fall --
//! something to climb, to look from, to shelter in, or to be drawn to.
//!
//! **One rule, no hand placing.** Walk the main way ([`ways`]: the way down's
//! walking line, then the east shore, the lake and its approach to the stone
//! field at the fall's foot) and take a *station*: one in the middle of each
//! **tread** of the stair (the landing and each terrace, ten metres deep, the
//! part a player walks slowest, [`stations`]), then every [`SPACING`] along the
//! rest. Round each station look at every spot within [`SEARCH`] of it (a
//! tread's, [`TREAD_SEARCH`], and on that tread) and [`LATERAL`] of the way,
//! on a grid, and ask what the spot **offers** -- and the offer is the
//! stop's kind, first offer first:
//!
//! 1. **A lookout knoll** where the ground is a local high point (the spot
//!    stands [`HIGH`] over the lowest ground within [`HIGH_RING`] of it: a
//!    terrace's front, a bank over the water) and nothing in the way hides
//!    the fall from its top: a heap of boulders, or a long fallen slab with
//!    boulders against it.
//! 2. **A crystal shelf** where a crystal cluster of [`LIT_SIZE`] or more
//!    hangs over the spot within [`LIT_REACH`] (the roof is always more than
//!    eight metres over a floor, `crystals::MIN_HEAD`): a flat slab laid on
//!    a low rock, lit from above.
//! 3. **A sheltered notch** in the lee of a big boulder ([`BIG_BOULDER`]) or of
//!    the wreck: a slab laid across two boulders, a body stands under it, a
//!    round step beside it to climb onto its roof.
//! 4. **A cairn-shelf** anywhere else: a fallen pair of boulders, or a rock
//!    with a step beside it.
//!
//! Of a station's spots the best kind wins, then the nearest to the station.
//! A spot whose kind the last two stops were is passed over for another
//! offer where there is one.
//!
//! **Natural terrain has a natural shape** (the owner, 2026-11-05): nothing is
//! a square slab or a neat stack of them. A stop is made of **rounded
//! boulders** (`Shape::Round`, narrower at the top, of different sizes and
//! heights, overlapping) and, where it should be a slab, a **turned** slab
//! (`Shape::Turned`, off the axes by its own few degrees). Every size, offset
//! and turn is from the spot's hash. **In deep water** a stop stands on a
//! *shoal*: a low outlying rock, a middle one and the high mound, overlapping
//! and rising from the bed toward the stop, never one block.
//!
//! **Sized to the Novice** (held jump 4.0 m high, 6.3 m long): no step over
//! 1.5 m except onto a shelf's slab and the notch's roof, every rock wider than
//! it is tall, none thinner than 2 m. **Where nothing is put**: on the walking
//! line, in the herd's kept-clear room and the lens ([`growth::keep_clear`],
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
use crate::arena::{Material, Solid, cm};
use crate::atlas::Plan;
use crate::breed::{homes, marks};
use crate::fixed::Fx;
use crate::math::V3;
use std::sync::OnceLock;

/// What a stop is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A heap of boulders, or a slab with boulders against it, on a local high
    /// point; the top shows the fall.
    Lookout,
    /// A flat slab laid on a low rock, a jump up, under a crystal cluster.
    Shelf,
    /// A slab laid across two boulders in the lee of a boulder or the wreck,
    /// with a round step beside it.
    Notch,
    /// A fallen pair of boulders, or a rock with a step.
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
/// A tread of the stair is a run of the way whose ground stays within this
/// of where it began, centimetres.
pub const TREAD_STEP: i32 = 200;
/// The shortest run that is a tread, centimetres.
pub const TREAD_LEAST: i32 = 600;
/// How far round the middle of a tread a spot is tried, centimetres.
pub const TREAD_SEARCH: i32 = 1500;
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
pub const APART: i32 = 450;
/// A spot's ring (the stop's reach) varies by at most this much, centimetres.
pub const LEVEL: i32 = 90;
/// Where the stair ends and the crossing begins, `z` in centimetres.
pub const STAIR_END: i32 = 7400;
/// How much the ground just outside a stop's rocks may span, centimetres, on the
/// crossing.
pub const ROUND: i32 = 220;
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
/// stands on a shoal.
pub const DEEP: i32 = -150;
/// A stop's rocks keep this far off the line of sight between two pieces of
/// the cart's trail, centimetres.
pub const TRAIL_SIGHT: i32 = 300;
/// **Round 9**: a stop's ground is at least this far over the lake's surface
/// all round it, centimetres: the crossing is land, and nothing is placed on
/// the lake's floor (so a shoal is never built now; the code stands for a
/// place that has deep water to stand in).
pub const DRY: i32 = 30;
/// A shoal's high mound over the lake's surface, centimetres.
pub const PLINTH_OVER: i32 = 20;
/// A stop's rocks stand this far from ground that falls away more than
/// [`EDGE_DROP`], centimetres.
pub const EDGE_ROOM: i32 = 350;
/// The drop that is an edge, centimetres.
pub const EDGE_DROP: i32 = 300;
/// How far a rock's foot sinks into the ground, centimetres.
pub const SINK: i32 = 60;
/// How much narrower a boulder is at its top than at its foot, percent of
/// the foot's radius left.
pub const CROWN: i32 = 78;
/// Where the fall is looked at from a lookout: the foot of the fall's course
/// (`super::course`), which stands in front of the fall's own foot since
/// 2026-12-19: its lookout, map centimetres (`x`, `y`, `z`), a body's chest
/// over its top.
pub const FALL: (i32, i32, i32) = (350, 2500, 55200);
/// The eye over a standing body's feet, centimetres.
pub const EYE: i32 = 160;
/// How near a stop is to every point of the main way, at the most, centimetres
/// (`tests/underfall_stops.rs`). **55 m since round 9** (it was 35): the
/// crossing is land bridges of the land's own lumpy shape, and a level
/// place for a stop is scarcer on them than it was in the shallows.
pub const COVER: i32 = 5500;
/// A trunk is a wall to a line of sight this far out, centimetres.
const SIGHT_MARGIN: i32 = 60;
/// The least a lookout's top is over its ground, centimetres.
const LEAST_TOP: i32 = 330;

// ------------------------------------------------------------------ shapes

/// What shape a rock is inside its bounding rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The whole box. Nothing of a stop is one now; a form for the tests to
    /// ask about.
    Box,
    /// A boulder: round in plan about `at`, `bottom` across at its foot and
    /// `crown` across at its top (radii, centimetres).
    Round {
        at: (i32, i32),
        bottom: i32,
        crown: i32,
    },
    /// A slab turned about the upright through `at`: `half` long and `wide`
    /// across, its length pointing `yaw` thousandths of a turn from +x.
    Turned {
        at: (i32, i32),
        half: i32,
        wide: i32,
        yaw: i32,
    },
}

/// One rock, in map centimetres: its bounding rectangle, its foot and top,
/// and what shape it is inside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slab {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub low: i32,
    pub top: i32,
    pub form: Form,
}

impl Slab {
    /// A boulder `r` across at its foot, narrowing to [`CROWN`] percent at its top.
    pub fn boulder(at: (i32, i32), r: i32, low: i32, top: i32) -> Slab {
        Slab {
            x: (at.0 - r, at.0 + r),
            z: (at.1 - r, at.1 + r),
            low,
            top,
            form: Form::Round {
                at,
                bottom: r,
                crown: r * CROWN / 100,
            },
        }
    }

    /// A slab `half` long either way along `yaw` and `wide` either way across.
    pub fn laid(at: (i32, i32), half: i32, wide: i32, yaw: i32, low: i32, top: i32) -> Slab {
        let yaw = yaw.rem_euclid(1000);
        let d = V3::from_turns(Fx::ratio(yaw, 1000));
        let (c, s) = (d.x.abs().raw() as i64, d.z.abs().raw() as i64);
        let reach = |a: i64, b: i64, along: i32, across: i32| {
            (((along as i64 * a + across as i64 * b) >> 16) + 1) as i32
        };
        let (ex, ez) = (reach(c, s, half, wide), reach(s, c, half, wide));
        Slab {
            x: (at.0 - ex, at.0 + ex),
            z: (at.1 - ez, at.1 + ez),
            low,
            top,
            form: Form::Turned {
                at,
                half,
                wide,
                yaw,
            },
        }
    }

    pub fn solid(&self) -> Solid {
        match self.form {
            Form::Box => Solid::cm(
                [self.x.0, self.low, self.z.0],
                [self.x.1, self.top, self.z.1],
                Material::Rock,
            ),
            Form::Round { at, bottom, crown } => Solid::round(
                cm(at.0),
                cm(at.1),
                cm(self.low),
                cm(self.top),
                cm(bottom),
                cm(crown),
                Material::Rock,
            ),
            Form::Turned {
                at,
                half,
                wide,
                yaw,
            } => Solid::turned(
                cm(at.0),
                cm(at.1),
                cm(self.low),
                cm(self.top),
                cm(half),
                cm(wide),
                Fx::ratio(yaw, 1000),
                Material::Rock,
            ),
        }
    }

    /// How far the farthest of its edge is from `p`, centimetres (a circle
    /// round it: its own radius and how far its middle is).
    pub fn radius_from(&self, p: (i32, i32)) -> i32 {
        let own = match self.form {
            Form::Round { bottom, .. } => bottom as i64,
            Form::Turned { half, wide, .. } => {
                ((half as i64).pow(2) + (wide as i64).pow(2)).isqrt()
            }
            Form::Box => {
                let (hx, hz) = (
                    (self.x.1 - self.x.0) as i64 / 2,
                    (self.z.1 - self.z.0) as i64 / 2,
                );
                (hx * hx + hz * hz).isqrt()
            }
        };
        d2(self.middle(), p).isqrt() as i32 + own as i32
    }

    pub fn middle(&self) -> (i32, i32) {
        match self.form {
            Form::Round { at, .. } | Form::Turned { at, .. } => at,
            Form::Box => ((self.x.0 + self.x.1) / 2, (self.z.0 + self.z.1) / 2),
        }
    }
}

/// **One stop**: what it is, where, and the rocks it is built of.
#[derive(Clone, Debug)]
pub struct Stop {
    pub kind: Kind,
    /// The middle, map centimetres.
    pub at: (i32, i32),
    /// The ground at the middle, centimetres.
    pub ground: i32,
    /// The axis step toward the way: a notch opens that way and a body
    /// reaches a stop from there.
    pub face: (i32, i32),
    /// How many of the first slabs are a shoal's rocks (in deep water: the
    /// outlying rock, the middle one, the mound, and perhaps a reef); the
    /// kind's own follow.
    pub shoal: usize,
    /// The rocks. A notch's: `[wall, roof, step, wall]`, after any shoal.
    pub slabs: Vec<Slab>,
    /// The hops up from the ground to the top, in order.
    pub ladder: Vec<(Spot, Spot)>,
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
        self.ladder.clone()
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
    line.extend([(1500, 7500), (EAST_BANK - 400, 8200), (EAST_BANK, 10500)]);
    line.extend(layout::MAIN_WAY);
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
    crate::lazy::table(&OTHERS, || {
        let land = layout::land();
        let mut all: Vec<Solid> = Vec::new();
        all.extend(wreck::solids(&land));
        all.extend(debris::solids());
        all.extend(spray::solids());
        all.extend(super::course::solids());
        all.extend(super::columns::solids());
        all.extend(super::crossing::solids(&land));
        all.extend(super::cart_trail::solids(&land));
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
    crate::lazy::table(&HARD, || {
        growth::table().iter().filter(|p| p.hard).copied().collect()
    })
}

/// The nearest crystal cluster of [`LIT_SIZE`] or more within [`LIT_REACH`]
/// of a point (centimetres), as its map metres.
fn lit_by(p: (i32, i32)) -> Option<(i32, i32)> {
    let reach = (LIT_REACH * 100) as i64;
    crystals::lattice()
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

/// A run of choices from one hash: each call is the next, so a builder reads
/// like a list of what varies and nothing is shifted out of a number.
struct Roll {
    h: u32,
    n: i32,
}

impl Roll {
    fn new(h: u32) -> Roll {
        Roll { h, n: 0 }
    }
    fn between(&mut self, lo: i32, hi: i32) -> i32 {
        self.n += 1;
        between(hash(self.h as i32, self.n, 0x51), lo, hi)
    }
    fn bit(&mut self) -> bool {
        self.between(0, 1) == 1
    }
    fn side(&mut self) -> i32 {
        if self.bit() { 1 } else { -1 }
    }
}

/// The rocks of one kind, and the hops up: `(from, to)`, `None` the ground
/// (or, on a shoal, the mound), `to` the rock's index.
struct Parts {
    slabs: Vec<Slab>,
    ladder: Vec<(Option<usize>, usize)>,
}

/// A point in a stop's own frame: `d` along `face`, `l` across it.
fn pt(at: (i32, i32), face: (i32, i32), d: i32, l: i32) -> (i32, i32) {
    if face.0 != 0 {
        (at.0 + face.0 * d, at.1 + l)
    } else {
        (at.0 + l, at.1 + face.1 * d)
    }
}

/// The yaw (thousandths of a turn) of a slab laid along the way's axis.
fn along(face: (i32, i32)) -> i32 {
    if face.0 != 0 { 0 } else { 250 }
}

/// How far a rock's bounding rectangle reaches along `face` from its middle.
fn reach_along(s: &Slab, face: (i32, i32)) -> i32 {
    if face.0 != 0 {
        (s.x.1 - s.x.0) / 2
    } else {
        (s.z.1 - s.z.0) / 2
    }
}

/// **A lookout knoll**, at least [`LEAST_TOP`] high: a heap of three or four
/// boulders, each higher and smaller than the one it leans on, or a long
/// fallen slab with two boulders against its back and one low rock before it.
fn knoll(at: (i32, i32), face: (i32, i32), base: i32, foot: i32, h: u32) -> Parts {
    let mut r = Roll::new(h);
    let side = r.side();
    let t0 = base + r.between(120, 135);
    let first = if r.bit() {
        Slab::boulder(at, r.between(330, 380), foot, t0)
    } else {
        let yaw = along(face) + r.between(-70, 70);
        let (half, wide) = (r.between(340, 390), r.between(230, 270));
        Slab::laid(at, half, wide, yaw, foot, t0)
    };
    let c1 = pt(at, face, -r.between(120, 200), side * r.between(40, 130));
    let t1 = t0 + r.between(105, 130);
    let second = Slab::boulder(c1, r.between(270, 310), foot, t1);
    let c2 = pt(at, face, -r.between(300, 380), -side * r.between(0, 120));
    let t2 = t1 + r.between(105, 125);
    let third = Slab::boulder(c2, r.between(230, 270), foot, t2);
    let mut slabs = vec![first, second, third];
    // A low lump before it, out of the climb.
    if r.bit() {
        let c3 = pt(at, face, r.between(40, 120), side * r.between(280, 340));
        let t3 = base + r.between(60, 95);
        slabs.push(Slab::boulder(c3, r.between(180, 220), foot, t3));
    }
    Parts {
        slabs,
        ladder: vec![(None, 0), (Some(0), 1), (Some(1), 2)],
    }
}

/// **A cairn-shelf**: a rock with a step beside it, a fallen pair of
/// boulders, or the pair and a chip.
fn cairn(at: (i32, i32), face: (i32, i32), base: i32, foot: i32, h: u32) -> Parts {
    let mut r = Roll::new(h);
    let side = r.side();
    if r.between(0, 2) == 0 {
        // A rock with a step: a turned lump, 2.7-3 m, and a boulder to climb
        // onto it from, on the side of the way.
        let yaw = along(face) + r.between(-120, 120);
        let (half, wide) = (r.between(250, 320), r.between(190, 240));
        let main = Slab::laid(at, half, wide, yaw, foot, base + r.between(270, 300));
        let rs = r.between(120, 145);
        let c = pt(
            at,
            face,
            reach_along(&main, face) + rs - 60,
            side * r.between(0, 110),
        );
        let step = Slab::boulder(c, rs, foot, base + r.between(135, 150));
        let mut slabs = vec![main, step];
        if r.bit() {
            let c3 = pt(at, face, -r.between(60, 160), -side * r.between(300, 380));
            slabs.push(Slab::boulder(c3, r.between(100, 115), foot, base + 70));
        }
        Parts {
            slabs,
            ladder: vec![(None, 1), (Some(1), 0)],
        }
    } else {
        // A fallen pair: a broad low boulder and a smaller one that leans
        // on it and stands a step higher.
        let ta = base + r.between(135, 150);
        let a = Slab::boulder(at, r.between(250, 300), foot, ta);
        let cb = pt(at, face, -r.between(160, 230), side * r.between(40, 130));
        let b = Slab::boulder(cb, r.between(180, 230), foot, ta + r.between(115, 145));
        let mut slabs = vec![a, b];
        if r.bit() {
            let cc = pt(at, face, r.between(250, 330), -side * r.between(80, 200));
            slabs.push(Slab::boulder(cc, r.between(110, 130), foot, base + 80));
        }
        Parts {
            slabs,
            ladder: vec![(None, 0), (Some(0), 1)],
        }
    }
}

/// **A crystal shelf**: a broad low boulder, a jump up, and a flat slab laid
/// on it, turned off the axes, 3 m over the ground. `[rock, slab]`.
fn shelf(at: (i32, i32), face: (i32, i32), base: i32, foot: i32, h: u32) -> Parts {
    let mut r = Roll::new(h);
    let rock = Slab::boulder(at, r.between(320, 360), foot, base + r.between(140, 155));
    let c = pt(at, face, r.between(-60, 60), r.between(-60, 60));
    let (half, wide) = (r.between(190, 230), r.between(150, 190));
    let yaw = along(face) + r.between(-150, 150);
    let slab = Slab::laid(
        c,
        half,
        wide,
        yaw,
        rock.top - 20,
        rock.top + r.between(145, 160),
    );
    Parts {
        slabs: vec![rock, slab],
        ladder: vec![(None, 0), (Some(0), 1)],
    }
}

/// **A sheltered notch**: `[wall, roof, step, wall]`. Two boulders 2.5 m high
/// stand side by side at the back; the roof, a slab 0.8 m thick turned a
/// little off the axis, lies across both and reaches out over a body's
/// standing room; the step is a round boulder 1.5 m high against the roof's
/// side, for a jump onto it. It opens toward `face`.
fn notch(at: (i32, i32), face: (i32, i32), base: i32, foot: i32, h: u32) -> Parts {
    let mut r = Roll::new(h);
    let clear = r.between(240, 260);
    let hl = r.between(230, 270);
    let side = r.side();
    let (l1, l2) = (r.between(110, 140), r.between(110, 140));
    let (d1, d2) = (-r.between(230, 260), -r.between(230, 260));
    let top1 = base + clear - r.between(0, 15);
    let top2 = base + clear - r.between(0, 15);
    let wall = Slab::boulder(pt(at, face, d1, -l1), r.between(165, 185), foot, top1);
    let other = Slab::boulder(pt(at, face, d2, l2), r.between(165, 185), foot, top2);
    let yaw = along(face) + r.between(-40, 40);
    let roof_low = top1.max(top2);
    let roof = Slab::laid(
        pt(at, face, -60, 0),
        r.between(300, 320),
        hl,
        yaw,
        roof_low,
        roof_low + 80,
    );
    let rs = r.between(125, 140);
    let step = Slab::boulder(
        pt(at, face, r.between(40, 100), side * (hl + rs - 10)),
        rs,
        foot,
        base + r.between(140, 150),
    );
    Parts {
        slabs: vec![wall, roof, step, other],
        ladder: vec![(None, 2), (Some(2), 1)],
    }
}

/// **A shoal under a stop in deep water**: the mound, its crown wide enough
/// to hold every rock of the stop and its top a hand over the surface, and,
/// toward the way, a middle rock and an outlying one, each a third of the
/// depth lower than the next; and, on the far side, a reef under the water.
/// Overlapping and round, so the outline is a rock's and the climb from the
/// bed is three steps of a metre. `[outlying, middle, mound, reef?]`.
fn shoal(
    face: (i32, i32),
    lo: i32,
    kind: &[Slab],
    h: u32,
) -> (Vec<Slab>, Vec<(Option<usize>, usize)>) {
    let mut r = Roll::new(h ^ 0x5A5A);
    let side = r.side();
    // The mound is centred on the stop's rocks, and its crown holds them.
    let ((x0, x1), (z0, z1)) = bounds_of(kind);
    let at = ((x0 + x1) / 2, (z0 + z1) / 2);
    let reach = kind.iter().map(|s| s.radius_from(at)).max().unwrap_or(300);
    let bottom = (reach + 30).max(300) * 100 / CROWN;
    let foot = lo - SINK;
    let unit = (PLINTH_OVER - lo) / 3;
    let mound = Slab::boulder(at, bottom, foot, PLINTH_OVER);
    let rb = r.between(330, 400);
    let db = bottom * 70 / 100 + r.between(0, 80);
    let middle = Slab::boulder(
        pt(at, face, db, -side * r.between(0, 120)),
        rb,
        foot,
        lo + 2 * unit + r.between(-10, 10),
    );
    let ra = r.between(300, 350);
    let outlying = Slab::boulder(
        pt(
            at,
            face,
            db + rb * 60 / 100 + r.between(100, 200),
            side * r.between(150, 320),
        ),
        ra,
        foot,
        lo + unit + r.between(-10, 10),
    );
    let mut slabs = vec![outlying, middle, mound];
    if r.bit() {
        let c = pt(at, face, -(bottom * 65 / 100), -side * (bottom * 60 / 100));
        slabs.push(Slab::boulder(
            c,
            r.between(190, 240),
            foot,
            lo + r.between(60, 100),
        ));
    }
    (slabs, vec![(None, 0), (Some(0), 1), (Some(1), 2)])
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
        Kind::Lookout => 320,
        Kind::Shelf => 280,
        Kind::Notch => 300,
        Kind::Cairn => 200,
    };
    let (hi, lo) = ring(p, reach);
    if hi - lo > LEVEL {
        return Err("not level");
    }
    // Round 9: nothing on the way depends on wading, so a stop is on dry ground.
    if lo < DRY {
        return Err("wet");
    }
    if way_d < (reach + WAY_CLEAR) as i64 {
        return Err("on a way");
    }
    let deep = hi < DEEP;
    // A deep bed is stood on a shoal: the stop's rocks stand on its mound.
    // On ground that is not level the rocks are built from its low side, so
    // that every hop up is no more than the rule's 1.5 m from the lowest
    // place a body takes off from (the high side is where they sink in).
    let (base, foot) = if deep {
        (PLINTH_OVER, PLINTH_OVER - SINK)
    } else {
        (lo, lo - SINK)
    };
    let parts = match kind {
        Kind::Lookout => knoll(p, face, base, foot, h),
        Kind::Cairn => cairn(p, face, base, foot, h),
        Kind::Shelf => shelf(p, face, base, foot, h),
        Kind::Notch => notch(p, face, base, foot, h),
    };
    let (mut slabs, mut ladder, shoaled) = if deep {
        let (rocks, hops) = shoal(face, lo, &parts.slabs, h);
        let n = rocks.len();
        let mound = hops.last().unwrap().1;
        let mut ladder: Vec<(Spot, Spot)> = hops
            .iter()
            .map(|&(f, t)| (f.map_or(Spot::Ground, Spot::Slab), Spot::Slab(t)))
            .collect();
        ladder.extend(parts.ladder.iter().map(|&(f, t)| {
            (
                f.map_or(Spot::Slab(mound), |i| Spot::Slab(i + n)),
                Spot::Slab(t + n),
            )
        }));
        (rocks, ladder, n)
    } else {
        let ladder = parts
            .ladder
            .iter()
            .map(|&(f, t)| (f.map_or(Spot::Ground, Spot::Slab), Spot::Slab(t)))
            .collect();
        (Vec::new(), ladder, 0)
    };
    slabs.extend(parts.slabs);
    // **A rock is wider than it is tall** (`tests/underfall_stops.rs`): on
    // ground that is not quite level the foot is sunk to the low side, so a
    // tall boulder is made as broad as it stands high.
    for b in slabs.iter_mut() {
        if let Form::Round { at, bottom, .. } = b.form {
            let tall = b.top - b.low;
            if 2 * bottom < tall {
                *b = Slab::boulder(at, tall / 2 + 1, b.low, b.top);
            }
        }
    }
    let stop = Stop {
        kind,
        at: p,
        ground: growth::height(p.0, p.1),
        face,
        shoal: shoaled,
        slabs,
        ladder: std::mem::take(&mut ladder),
        because,
    };
    let r = stop.bounds();
    // How far the rocks really reach: the way, the ground and what is kept
    // clear are asked of that, not of the kind's nominal reach.
    let wide = stop.slabs.iter().map(|s| s.radius_from(p)).max().unwrap();
    if way_d < (wide + WAY_CLEAR) as i64 {
        return Err("on a way");
    }
    // The ground may rise round a stop (a riser at its back: a ledge stop)
    // but nowhere under or beside a rock does it fall away (an edge).
    let (_, lo2) = ring(p, wide);
    if lo2 < lo - LEVEL {
        return Err("over an edge");
    }
    // Round 9: the ground just outside the rocks, where a body takes off,
    // does not span more than [`ROUND`] in all, so that the first hop up is
    // the rule's 1.5 m from wherever it starts.
    let (hi3, lo3) = ring(p, wide + 300);
    if p.1 >= STAIR_END && hi3 - lo3 > ROUND {
        return Err("sloped round it");
    }
    // A body on a stop's top walks off it carrying its run: the stair's falls
    // are free (`tests/underfall_catch.rs`: a drop of eleven metres at the
    // most) only while a stop leaves its terrace's edge [`EDGE_ROOM`] clear.
    let ((x0, x1), (z0, z1)) = r;
    for k in 0..=4 {
        let (ax, az) = (x0 + (x1 - x0) * k / 4, z0 + (z1 - z0) * k / 4);
        for (qx, qz) in [
            (ax, z0 - EDGE_ROOM),
            (ax, z1 + EDGE_ROOM),
            (x0 - EDGE_ROOM, az),
            (x1 + EDGE_ROOM, az),
        ] {
            if growth::height(qx, qz) < lo - EDGE_DROP {
                return Err("by an edge");
            }
        }
    }
    if !rect_clear(r, CLEAR_OF) {
        return Err("on a solid");
    }
    // The cart's trail is a chain of pieces each in sight of the one before
    // (`cart_trail`): no rock of a stop stands in the way of the sight.
    for pair in super::cart_trail::PIECES.windows(2) {
        let (d, _) = seg_near(p, pair[0], pair[1]);
        if d < (wide + TRAIL_SIGHT) as i64 {
            return Err("in the trail's sight");
        }
    }
    // The ford guard needs room to turn on the path from the mouth of
    // its den to its post. Keep the rocks behind the mouth for cover.
    if let Some(den) = marks::marks_of(homes::FORD_GUARD) {
        let (x, z) = homes::home(homes::FORD_GUARD);
        let (d, _) = seg_near(p, (x * 100, z * 100), (den.x, den.z));
        if d < (wide + CLEAR_OF) as i64 {
            return Err("between the ford guard and its den");
        }
    }
    if !growth::keep_clear(p.0, p.1, wide) {
        return Err("in the kept-clear ground");
    }
    if growth::in_the_lens(p.0, p.1, wide) {
        return Err("in the lens");
    }
    if kind == Kind::Lookout {
        let top = stop.top();
        let (cx, cz) = top.middle();
        if top.top - hi < LEAST_TOP || !sees_the_fall((cx, top.top + EYE, cz)) {
            return Err("the fall is hidden");
        }
    }
    let (fx0, fx1, fz0, fz1) = spray::footprint();
    let ((bx0, bx1), (bz0, bz1)) = r;
    if bx1 + 800 > fx0 * 100
        && bx0 - 800 < fx1 * 100
        && bz1 + 800 > fz0 * 100
        && bz0 - 800 < fz1 * 100
    {
        return Err("at the hill");
    }
    // The fall's course: its foot and the stones under it (`super::course`).
    let (cx0, cx1, cz0, cz1) = super::course::footprint();
    if bx1 + 800 > cx0 && bx0 - 800 < cx1 && bz1 + 800 > cz0 && bz0 - 800 < cz1 {
        return Err("at the course");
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
    crate::lazy::table(&STOPS, place)
}

/// One station: where along the way, how far round it a spot is tried, and,
/// on the stair, the height of the tread it is the middle of (a stop for the
/// tread stands on that tread).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Station {
    pub arc: i32,
    pub search: i32,
    pub tread: Option<i32>,
}

/// **The stations**: on the stair, one in the middle of each tread (a run of
/// the way's ground within [`TREAD_STEP`] of where it began, [`TREAD_LEAST`]
/// long or more: the landing and each terrace); beyond it, every
/// [`SPACING`] from [`FIRST`].
pub fn stations(line: &[(i32, i32)]) -> Vec<Station> {
    let total = length(line);
    // The stair ends where the walking line does (the plain's exit leg is
    // the one added to it).
    let stair = length(&line[..growth::walking_line().len() - 1]);
    let height_at = |s: i32| {
        let (p, _) = at_arc(line, s);
        growth::height(p.0, p.1)
    };
    let mut out = Vec::new();
    let (mut start, mut ground) = (0, height_at(0));
    let mut s = 0;
    while s <= stair + 100 {
        let end = s >= stair;
        let h = height_at(s.min(stair));
        if end || (h - ground).abs() > TREAD_STEP {
            let last = (s - 100).min(stair);
            if last - start >= TREAD_LEAST {
                out.push(Station {
                    arc: (start + last) / 2,
                    search: TREAD_SEARCH,
                    tread: Some(ground),
                });
            }
            (start, ground) = (s, h);
        }
        s += 100;
    }
    let mut s = FIRST;
    while s <= total {
        if s > stair {
            out.push(Station {
                arc: s,
                search: SEARCH,
                tread: None,
            });
        }
        s += SPACING;
    }
    out
}

pub fn place() -> Vec<Stop> {
    let line = ways();
    let mut out: Vec<Stop> = Vec::new();
    for st in stations(&line) {
        let (c, _) = at_arc(&line, st.arc);
        let mut best: Option<(i64, Stop)> = None;
        let mut dx = -st.search;
        while dx <= st.search {
            let mut dz = -st.search;
            while dz <= st.search {
                let p = (c.0 + dx, c.1 + dz);
                let near = d2(p, c);
                let (way_d, wp) = from_way(&line, p);
                let ground = growth::height(p.0, p.1);
                // On the stair a stop for a tread stands on that tread.
                let on_tread = st.tread.is_none_or(|g| (ground - g).abs() <= TREAD_STEP);
                if near <= (st.search as i64).pow(2) && way_d <= LATERAL as i64 && on_tread {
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
