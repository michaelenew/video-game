//! **What grows and lies on the Underfall's ground** (the owner, 2026-12-09:
//! "Visually there needs to be more intrigue. The shape of the terrain is
//! good, but it needs grass and bushes and trees and boulders. Real life is
//! intricate.").
//!
//! One static, deterministic table, [`table`], in map coordinates
//! (centimetres): each [`Plant`] is a kind, a place, a footprint radius, a
//! height, a yaw and a variant. **Nothing in it is hand-placed**: a habitat
//! rule per kind ([`density`]) reads the fields below, a hash of the
//! position (integers only, no floats, no randomness) picks where a kind
//! tries to stand, and what is clustered is clustered by a smooth noise the
//! same hash makes. Nothing else says what grows where: the collision
//! ([`solids`], only what a body can hide behind or stand on: trunks,
//! boulders, big logs) and the drawing (`game::growth`, which draws every
//! entry, and `game::forms::shore` for a boulder's layers) both read the
//! table. Bushes, reeds, sedge, scree and small wood are in the table and
//! cost the simulation nothing: they have no collision and are not in the
//! snapshot.
//!
//! ## For the Look lead: the fields
//!
//! Pure functions of a position in map centimetres, each `0..=1000`, so what
//! you draw as grass, moss, litter, low plants, bush leaves and reed blades
//! agrees with the big things the table places:
//!
//! - [`damp`]: nearness to standing water (the shallows, the lake, the
//!   deep pool: 1000 in it, falling to nothing at 25 m), plus the spray of
//!   the two falls and the spill's rib. Thick, lush growth; reeds and sedge.
//! - [`lee`]: shelter -- the foot of a face (the Lip's, each terrace's), the
//!   lee of rock (boulders, steep ground, the leaning slabs) and trunks, and
//!   the lid's shade where it covers the ground and the rent does not. What
//!   collects: moss, ferns, litter, bushes, deep grass.
//! - [`trodden`]: the herd's loop and its drag, the herd's wallow at the
//!   water, the way down's walking line, the carcass and the prints
//!   (the places to stand are not worn, nor the bank between). **Held bare or
//!   low on purpose** (see below).
//! - [`rock`]: bare stone -- steep ground, the terraces' own tops (thin soil
//!   in the lee of their backs, none at their edges), and what the table's
//!   boulders and scree lie on.
//! - [`density`] of each [`Kind`]: where that kind is likely, before the
//!   noise and spacing that make the table. Grass is yours to draw from
//!   `damp`, `lee`, `trodden` and `rock`; the table's entries are what stands
//!   up out of it (a bush's footprint is where leaves gather; a reed's
//!   where the blades are tallest).
//! - [`height`]: the surface a plant stands on (land, or a terrace's top).
//!
//! **Surfaces that stay bare or trodden on purpose**: the way down's walking
//! line (`walking_line`, the spawn to the plain's exit and on to the bank);
//! the herd's trodden shore (the wallow at its home, its loop along the
//! bank and the drag to the body); the carcass's ground and the prints'
//! trail. [`trodden`] is 600-1000 there, and the table has no tree, boulder or
//! log on any of them (`tests/growth.rs`), and sparse low cover only.
//!
//! The table is built once, on first use, from the land
//! ([`super::layout::land`]) and the way down's rocks: about as long as the
//! land takes to be sampled a few hundred thousand times.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::{DEN, HERD_HOME, LOOP, WAY_HOME, cover, layout, ledge, rent};
use crate::arena::{Material, Solid};
use crate::fixed::Fx;
use crate::valley::land::Land;

/// What a table entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A tree: its trunk collides (to the bole's height); `variant` is its
    /// habit (0 broadleaf, 1 conifer, 2 old and gnarled, 3 willow).
    Tree,
    /// A boulder, stacked in round layers like the cover's; `sink` is how far
    /// into the ground it sits.
    Boulder,
    /// A fallen trunk: `r` is half its length, `h` its girth. Collides when
    /// it is a big one.
    Log,
    /// A bush or a thicket's member: no collision.
    Bush,
    /// Loose stones a hand to a knee across: no collision.
    Scree,
    /// Branches and sticks on the ground: no collision.
    Deadwood,
    /// A clump of reeds, standing in or by water: no collision.
    Reed,
    /// A tussock of sedge on the wet bank: no collision.
    Sedge,
}

/// Every kind, in the order the table is built.
pub const KINDS: [Kind; 8] = [
    Kind::Tree,
    Kind::Boulder,
    Kind::Log,
    Kind::Bush,
    Kind::Scree,
    Kind::Deadwood,
    Kind::Reed,
    Kind::Sedge,
];

/// **One thing that grows or lies on the ground.** Centimetres on the map.
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    /// The surface under it ([`height`]).
    pub y: i32,
    /// Footprint radius (a log's: half its length).
    pub r: i32,
    /// Height (a log's: its girth; deadwood's: how high it is piled).
    pub h: i32,
    /// A 16-bit turn, 0 along `+x` (a lean's direction, for a tree).
    pub yaw: u16,
    pub variant: u8,
    /// How far a boulder sits in the ground.
    pub sink: i32,
    /// Whether a body collides with it ([`solids`]).
    pub hard: bool,
}

// ----------------------------------------------------------------- hashing

/// A hash of a few numbers, by integer mixing alone.
fn hash(seed: u32, a: i32, b: i32, c: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA6B)
        ^ (c as u32).wrapping_mul(0xC2B2_AE35)
        ^ seed.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// `0..m` from a hash.
fn pick(seed: u32, a: i32, b: i32, c: i32, m: i32) -> i32 {
    (hash(seed, a, b, c) % m.max(1) as u32) as i32
}

/// Smooth value noise, `0..=1000`, over a lattice `scale` centimetres on a
/// side: what makes a kind grow in clumps with gaps between.
pub fn noise(seed: u32, x: i32, z: i32, scale: i32) -> i32 {
    let (fx, fz) = (x.div_euclid(scale), z.div_euclid(scale));
    let (tx, tz) = (
        (x.rem_euclid(scale) * 1000 / scale) as i64,
        (z.rem_euclid(scale) * 1000 / scale) as i64,
    );
    let s = |t: i64| t * t * (3000 - 2 * t) / 1_000_000;
    let (sx, sz) = (s(tx), s(tz));
    let v = |i: i32, j: i32| pick(seed, fx + i, fz + j, 77, 1001) as i64;
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * sx / 1000;
    let bot = v(0, 1) + (v(1, 1) - v(0, 1)) * sx / 1000;
    (top + (bot - top) * sz / 1000) as i32
}

fn isqrt(n: i64) -> i64 {
    n.max(0).isqrt()
}

fn dist(ax: i32, az: i32, bx: i32, bz: i32) -> i32 {
    let (dx, dz) = ((ax - bx) as i64, (az - bz) as i64);
    isqrt(dx * dx + dz * dz) as i32
}

/// Distance from a point to a segment, centimetres.
fn seg_dist(px: i32, pz: i32, a: (i32, i32), b: (i32, i32)) -> i32 {
    let (ax, az, bx, bz) = (a.0 as i64, a.1 as i64, b.0 as i64, b.1 as i64);
    let (dx, dz) = (bx - ax, bz - az);
    let len2 = dx * dx + dz * dz;
    let t = if len2 == 0 {
        0
    } else {
        (((px as i64 - ax) * dx + (pz as i64 - az) * dz) * 1024 / len2).clamp(0, 1024)
    };
    let (qx, qz) = (ax + dx * t / 1024, az + dz * t / 1024);
    dist(px, pz, qx as i32, qz as i32)
}

fn clamp1000(v: i32) -> i32 {
    v.clamp(0, 1000)
}

// ----------------------------------------------------------- what is walked

/// **The way down's walking line**, in map centimetres: the spawn, the middle
/// of each tier's stretch as `tests/underfall.rs`'s `route` has it (a body
/// walking straight down), the plain's exit, and the walk on to the bank
/// behind the cover (`the_herd_is_watchable_from_cover_within_thirty_seconds`).
pub fn walking_line() -> Vec<(i32, i32)> {
    let front = |rock: usize, x: i32| {
        ledge::bounds_cm(&ledge::ROCKS[rock], x * 100 + 37)
            .map(|b| b.1 / 100)
            .unwrap_or(layout::FACE)
    };
    let at = ledge::of_ledge;
    let (a, b, c, d) = (-24, -26, -28, -28);
    [
        (-21, 24),
        (a, front(at(0), a) - 3),
        (b, front(at(0), b) + 3),
        (c, front(at(1), c) + 3),
        (d, front(at(2), d) + 3),
        (d, front(at(3), d) + 6),
        (0, 90),
    ]
    .iter()
    .map(|&(x, z)| (x * 100, z * 100))
    .collect()
}

/// The herd's and the hunter's ground, as segments with a half-width, in map
/// centimetres: the loop along the bank, the den's lead-in, the drag from
/// the water to the body, the herd's wallow and the trail of prints. A
/// path is two and a half to three metres wide; only the wallow is broad.
type Track = ((i32, i32), (i32, i32), i32);

fn tracks() -> Vec<Track> {
    let (hx, hz) = HERD_HOME;
    let den = (hx + super::DEN.0, hz + super::DEN.1);
    let mut pts = vec![den];
    pts.extend(LOOP.iter().map(|&(dx, dz)| (hx + dx, hz + dz)));
    let c = |p: (i32, i32)| (p.0 * 100, p.1 * 100);
    let mut out = Vec::new();
    for w in pts.windows(2) {
        out.push((c(w[0]), c(w[1]), 280));
    }
    // The drag: from the water's edge down to the body, which lies by the loop.
    out.push(((hx * 100, (hz - 24) * 100), c((hx + 10, hz - 35)), 280));
    // The herd's wallow at the water: a broad low oval walked flat.
    out.push((
        ((hx - 14) * 100, (hz - 14) * 100),
        ((hx + 14) * 100, (hz - 14) * 100),
        1100,
    ));
    // The prints.
    out.push((c(super::signs::FROM), c(super::signs::TO), 350));
    out
}

/// The carcass's ground: its middle and how far the ground round it is bare.
const CARCASS: (i32, i32, i32) = (1100, 7850, 800);

/// **Is the ground held clear of anything solid?** The way down's walking
/// line, the take's loop and drag, the herd's room and the hunter's, the
/// carcass, the named places to stand and the lines of sight from them and from
/// the way down to the herd; `r` is the thing's own radius, centimetres.
pub fn keep_clear(x: i32, z: i32, r: i32) -> bool {
    clear_of(g().keep.as_slice(), x, z, r)
}

#[derive(Clone, Copy)]
enum Keep {
    /// A segment with a half-width.
    Seg((i32, i32), (i32, i32), i32),
    /// A rectangle: x range, z range.
    Rect(i32, i32, i32, i32),
}

fn clear_of(keep: &[Keep], x: i32, z: i32, r: i32) -> bool {
    keep.iter().all(|k| match *k {
        Keep::Seg(a, b, w) => seg_dist(x, z, a, b) > w + r,
        Keep::Rect(x0, x1, z0, z1) => x < x0 - r || x > x1 + r || z < z0 - r || z > z1 + r,
    })
}

fn keepouts() -> Vec<Keep> {
    let mut out = Vec::new();
    let line = walking_line();
    for w in line.windows(2) {
        out.push(Keep::Seg(w[0], w[1], 500));
    }
    // The hunter's, the herd's and the take's ground, whole: its den, its
    // loop and the room the herd wades.
    out.push(Keep::Rect(-4800, 4800, 7600, 15000));
    // The carcass.
    out.push(Keep::Rect(
        CARCASS.0 - CARCASS.2,
        CARCASS.0 + CARCASS.2 + 600,
        CARCASS.1 - CARCASS.2,
        CARCASS.1 + CARCASS.2,
    ));
    // The prints' trail.
    out.push(Keep::Seg(
        (super::signs::FROM.0 * 100, super::signs::FROM.1 * 100),
        (super::signs::TO.0 * 100, super::signs::TO.1 * 100),
        500,
    ));
    // Lines of sight to the herd and the body from the places to stand, the
    // spawn and each tier's edge (`tests/shore.rs`, `tests/underfall.rs`).
    let herd = (HERD_HOME.0 * 100, HERD_HOME.1 * 100);
    let body = ((HERD_HOME.0 + 10) * 100, (HERD_HOME.1 - 35) * 100);
    for &(_, sx, sz) in cover::SPOTS {
        out.push(Keep::Seg((sx, sz), herd, 380));
        out.push(Keep::Seg((sx, sz), body, 380));
        out.push(Keep::Seg((sx, sz), (sx, sz), 450));
    }
    for &p in &line[..line.len() - 1] {
        out.push(Keep::Seg(p, herd, 450));
    }
    for sx in super::lip::SPAWN_X {
        out.push(Keep::Seg((sx * 100, 2380), herd, 450));
    }
    // The hunter's way home, from the shallows to its den, and the den.
    let c = |p: (i32, i32)| (HERD_HOME.0 * 100 + p.0 * 100, HERD_HOME.1 * 100 + p.1 * 100);
    for w in WAY_HOME.windows(2) {
        out.push(Keep::Seg(c(w[0]), c(w[1]), 300));
    }
    out.push(Keep::Seg(c(DEN), c(DEN), 600));
    // The cart's trail (`super::cart_trail`): each piece is in sight of the
    // one before (`tests/underfall_trail.rs`), and since round 9 the trail
    // is on land, where trunks grow, so nothing stands on the line between two.
    for w in super::cart_trail::PIECES.windows(2) {
        out.push(Keep::Seg(w[0], w[1], 300));
    }
    // The hill's ways up (`super::spray`): a tread is a place to stand, and
    // nothing solid grows on it or a metre round it; nor on the entries and
    // the summit's pads, nor round the den and the foot of its way.
    let ways: &[super::spray::WaySpec] = if super::layout::CRAG_LAID {
        &super::spray::WAYS
    } else {
        &[]
    };
    for w in ways {
        for t in w.treads {
            out.push(Keep::Rect(
                t.x.0 - 100,
                t.x.1 + 100,
                t.z.0 - 100,
                t.z.1 + 100,
            ));
        }
        for p in [w.entry, w.cap] {
            out.push(Keep::Seg((p.0, p.1), (p.0, p.1), 300));
        }
    }
    // The builder's stones on the low hill (`super::perch`).
    if !super::layout::CRAG_LAID {
        let (x, z, ..) = super::perch::STANDING;
        out.push(Keep::Seg((x, z), (x, z), 1100));
    }
    // The fall's course (`super::course`): nothing solid grows in its foot.
    let (cx0, cx1, cz0, cz1) = super::course::footprint();
    out.push(Keep::Rect(cx0 - 100, cx1 + 100, cz0 - 100, cz1 + 100));
    let (fx0, fx1, fz0, fz1) = super::spray::den_clear();
    out.push(Keep::Rect(fx0, fx1, fz0, fz1));
    out
}

// ---------------------------------------------------------------- the lens

/// **The chase camera's boom, in plan**: the farthest it sits behind a
/// fighter looking level (`camera::eye`: 9.2 m back and 2.3 m up at pitch 0,
/// nearer the more she looks down or up), centimetres.
pub const BOOM: i32 = 950;
/// **A knee**: what may stand in the lens (centimetres): low growth stays.
pub const KNEE: i32 = 50;
/// The half-width of a lens corridor, centimetres.
const LENS_HW: i32 = 110;
/// Half-width of the way home's lens: a hurt hunter's route, which a bush
/// taller than a knee must not close.
const HOME_HW: i32 = 150;

/// **A place a person stands in this place and looks from**: where, and the
/// two directions they face there (unit, thousandths: toward the herd, and
/// along the way walked -- or toward the body, at a place of cover); `watches`
/// is whether the herd is to be seen from it.
#[derive(Clone, Copy, Debug)]
pub struct Vantage {
    pub x: i32,
    pub z: i32,
    pub faces: [(i32, i32); 2],
    pub watches: bool,
}

/// A direction as a unit, thousandths.
fn unit(dx: i32, dz: i32) -> (i32, i32) {
    let l = isqrt((dx as i64) * (dx as i64) + (dz as i64) * (dz as i64)).max(1);
    ((dx as i64 * 1000 / l) as i32, (dz as i64 * 1000 / l) as i32)
}

/// **Every vantage**: the way down's walking line (a metre apart), the
/// third terrace's last stretch and the plain after it (`x -30..-26`, the
/// stretch from which the take is watched), the patch about `(-12, 72)` on the
/// lowest terrace where a fighter stands to see it, and each place of cover.
pub fn vantages() -> Vec<Vantage> {
    let herd = (HERD_HOME.0 * 100, HERD_HOME.1 * 100);
    let body = ((HERD_HOME.0 + 10) * 100, (HERD_HOME.1 - 35) * 100);
    let to = |x: i32, z: i32, t: (i32, i32)| unit(t.0 - x, t.1 - z);
    let mut out = Vec::new();
    let line = walking_line();
    for w in line.windows(2) {
        let len = dist(w[0].0, w[0].1, w[1].0, w[1].1);
        let steps = (len / 100).max(1);
        for k in 0..=steps {
            let x = w[0].0 + (w[1].0 - w[0].0) * k / steps;
            let z = w[0].1 + (w[1].1 - w[0].1) * k / steps;
            out.push(Vantage {
                x,
                z,
                faces: [to(x, z, herd), unit(w[1].0 - w[0].0, w[1].1 - w[0].1)],
                watches: false,
            });
        }
    }
    // The stretch: the way's heading is 97 degrees from +x.
    let heading = unit(-122, 993);
    for x in [-3000, -2800, -2600] {
        for z in (6500..=8400).step_by(100) {
            out.push(Vantage {
                x,
                z,
                faces: [to(x, z, herd), heading],
                watches: true,
            });
        }
    }
    for x in (-1500..=-900).step_by(100) {
        for z in (6800..=7600).step_by(100) {
            out.push(Vantage {
                x,
                z,
                faces: [to(x, z, herd), heading],
                watches: true,
            });
        }
    }
    for &(_, x, z) in cover::SPOTS {
        out.push(Vantage {
            x,
            z,
            faces: [to(x, z, herd), to(x, z, body)],
            watches: true,
        });
    }
    out
}

/// The lens's segments with their half-widths, plan, centimetres: behind each
/// vantage along the boom for each of its facings, from each that watches to
/// the herd, and the way home.
/// A lens's segment: from, to, and its width.
type Segment = ((i32, i32), (i32, i32), i32);

fn lens_segments() -> Vec<Segment> {
    let herd = (HERD_HOME.0 * 100, HERD_HOME.1 * 100);
    let mut out = Vec::new();
    for v in vantages() {
        let at = (v.x, v.z);
        for f in v.faces {
            out.push((
                at,
                (v.x - f.0 * BOOM / 1000, v.z - f.1 * BOOM / 1000),
                LENS_HW,
            ));
        }
        if v.watches {
            out.push((at, herd, LENS_HW));
        }
    }
    let c = |p: (i32, i32)| (HERD_HOME.0 * 100 + p.0 * 100, HERD_HOME.1 * 100 + p.1 * 100);
    let home: Vec<(i32, i32)> = WAY_HOME.iter().map(|&p| c(p)).collect();
    for w in home.windows(2) {
        out.push((w[0], w[1], HOME_HW));
    }
    out
}

/// The lens as a mask over a metre grid: x -60..+30 m, z 15..145 m.
const LX0: i32 = -6000;
const LZ0: i32 = 1500;
const LNX: i32 = 90;
const LNZ: i32 = 130;

fn lens_mask() -> Vec<bool> {
    let mut m = vec![false; (LNX * LNZ) as usize];
    for (a, b, hw) in lens_segments() {
        let len = dist(a.0, a.1, b.0, b.1).max(1);
        let steps = (len / 50).max(1);
        let r = hw + 71;
        let k = r / 100 + 1;
        for i in 0..=steps {
            let px = a.0 + (b.0 - a.0) * i / steps;
            let pz = a.1 + (b.1 - a.1) * i / steps;
            let (c0, r0) = ((px - LX0).div_euclid(100), (pz - LZ0).div_euclid(100));
            for dr in -k..=k {
                for dc in -k..=k {
                    let (c, rr) = (c0 + dc, r0 + dr);
                    if c < 0 || rr < 0 || c >= LNX || rr >= LNZ {
                        continue;
                    }
                    let (cx, cz) = (LX0 + c * 100 + 50, LZ0 + rr * 100 + 50);
                    if dist(cx, cz, px, pz) <= r {
                        m[(rr * LNX + c) as usize] = true;
                    }
                }
            }
        }
    }
    m
}

/// Is a disc of radius `r` at a point in the lens?
fn in_lens(mask: &[bool], x: i32, z: i32, r: i32) -> bool {
    let (c0, c1) = ((x - r - LX0).div_euclid(100), (x + r - LX0).div_euclid(100));
    let (r0, r1) = ((z - r - LZ0).div_euclid(100), (z + r - LZ0).div_euclid(100));
    for rr in r0.max(0)..=r1.min(LNZ - 1) {
        for c in c0.max(0)..=c1.min(LNX - 1) {
            if mask[(rr * LNX + c) as usize] {
                return true;
            }
        }
    }
    false
}

/// What a table entry takes of the plan, as discs `(x, z, r)`: a tree its
/// crown, a log its length.
fn spread(p: &Plant) -> [(i32, i32, i32); 3] {
    match p.kind {
        Kind::Tree => {
            let r = (p.r * 115 / 100).max(p.h * 22 / 100);
            [(p.x, p.z, r); 3]
        }
        Kind::Log => {
            let (cs, sn) = turn(p.yaw);
            let (dx, dz) = (cs * p.r / 1000, sn * p.r / 1000);
            let g = (p.h / 2).max(30);
            [
                (p.x - dx, p.z - dz, g),
                (p.x, p.z, g),
                (p.x + dx, p.z + dz, g),
            ]
        }
        Kind::Bush => [(p.x, p.z, p.r * 9 / 10); 3],
        Kind::Reed => [(p.x, p.z, p.r * 8 / 10); 3],
        _ => [(p.x, p.z, p.r); 3],
    }
}

/// **Does this entry stand in the lens, taller than a knee?** What stands
/// between the chase camera and a fighter where she is meant to look, or
/// between her and the herd, or on the hunter's way home, is held to a knee
/// (`tests/growth.rs`, `the_lens_is_clear`).
fn blocks_lens(mask: &[bool], p: &Plant) -> bool {
    p.h > KNEE && spread(p).iter().any(|&(x, z, r)| in_lens(mask, x, z, r))
}

/// **Is a disc of radius `r` at a point in the lens?** The Look lead reads it
/// to keep its own low cover low there.
pub fn in_the_lens(x: i32, z: i32, r: i32) -> bool {
    in_lens(&g().lens, x, z, r)
}

/// **How many entries each kind lost to the lens** (candidates that would have
/// stood, and what a later pass had to take out), in [`KINDS`] order.
pub fn thinned() -> [u32; 8] {
    g().thinned
}

// ------------------------------------------------------------------ fields

/// The fields' grid: 3 m cells from x -300 to 300 and z -10 to 800.
const CELL: i32 = 300;
const X0: i32 = -30000;
const Z0: i32 = -1000;
const NX: usize = 200;
const NZ: usize = 300;
/// The farthest the table reaches in `z`: the far meadow at the falls' foot
/// and a little of the plain behind the pool (the valley's far basin is
/// another day's). **It used to stop at 420 m (`Z_LAND`), past which only
/// the waterline grew anything**, so the meadow the falls land on, the
/// lit and damp end of the place, was bare in every picture.
const Z_END: i32 = Z0 + NZ as i32 * CELL;
/// Trunks collide only on the near basin: past this `z` a tree is scenery.
const HARD_Z: i32 = 20000;
/// Nothing but the waterline grows past this, which is the table's end.
const Z_LAND: i32 = Z_END - 200;
/// Where the lid ends and the sky opens: the meadow beyond is lit.
const Z_LIT: i32 = rent::Z_FAR * 100;

struct Fields {
    damp: Vec<i32>,
    lee: Vec<i32>,
    rock: Vec<i32>,
    /// Distance to where the flat floor ends and the hills begin.
    margin: Vec<i32>,
    /// Distance to the foot of a face (what stands at least four metres over
    /// the ground it is beside), and to the lip of one.
    foot: Vec<i32>,
    edge: Vec<i32>,
    shore: Vec<i32>,
    /// How richly the roof's crystals hang over dry ground here, `0..=1000`
    /// ([`crystal_glow`]): what the leafy growth under them reads.
    glow: Vec<i32>,
}

struct Growth {
    land: Land,
    f: Fields,
    keep: Vec<Keep>,
    lens: Vec<bool>,
    thinned: [u32; 8],
    tracks: Vec<Track>,
    line: Vec<(i32, i32)>,
    plants: Vec<Plant>,
    props: Vec<(i32, i32, i32)>,
}

fn g() -> &'static Growth {
    static G: OnceLock<Growth> = OnceLock::new();
    crate::lazy::table(&G, build)
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

fn idx(c: usize, r: usize) -> usize {
    r * NX + c
}

/// Bilinear lookup of a grid at a map point, centimetres, in integers.
fn look(grid: &[i32], x: i32, z: i32) -> i32 {
    let fx = (x - X0 - CELL / 2).clamp(0, (NX as i32 - 1) * CELL - 1);
    let fz = (z - Z0 - CELL / 2).clamp(0, (NZ as i32 - 1) * CELL - 1);
    let (c, r) = ((fx / CELL) as usize, (fz / CELL) as usize);
    let (tx, tz) = (
        (fx % CELL) as i64 * 1000 / CELL as i64,
        (fz % CELL) as i64 * 1000 / CELL as i64,
    );
    let at = |c: usize, r: usize| grid[idx(c, r)] as i64;
    let top = at(c, r) + (at(c + 1, r) - at(c, r)) * tx / 1000;
    let bot = at(c, r + 1) + (at(c + 1, r + 1) - at(c, r + 1)) * tx / 1000;
    (top + (bot - top) * tz / 1000) as i32
}

fn centre(c: usize, r: usize) -> (i32, i32) {
    (
        X0 + c as i32 * CELL + CELL / 2,
        Z0 + r as i32 * CELL + CELL / 2,
    )
}

fn cell_of(x: i32, z: i32) -> Option<(usize, usize)> {
    let (c, r) = ((x - X0).div_euclid(CELL), (z - Z0).div_euclid(CELL));
    (c >= 0 && r >= 0 && (c as usize) < NX && (r as usize) < NZ).then_some((c as usize, r as usize))
}

/// Chamfer distance, centimetres, from the cells of a mask.
fn from_mask(mask: &[bool]) -> Vec<i32> {
    const FAR: i32 = 60000;
    let mut d: Vec<i32> = mask.iter().map(|&m| if m { 0 } else { FAR }).collect();
    let (a, b) = (CELL, CELL * 14 / 10);
    for r in 0..NZ {
        for c in 0..NX {
            let mut v = d[idx(c, r)];
            if c > 0 {
                v = v.min(d[idx(c - 1, r)] + a);
            }
            if r > 0 {
                v = v.min(d[idx(c, r - 1)] + a);
                if c > 0 {
                    v = v.min(d[idx(c - 1, r - 1)] + b);
                }
                if c + 1 < NX {
                    v = v.min(d[idx(c + 1, r - 1)] + b);
                }
            }
            d[idx(c, r)] = v;
        }
    }
    for r in (0..NZ).rev() {
        for c in (0..NX).rev() {
            let mut v = d[idx(c, r)];
            if c + 1 < NX {
                v = v.min(d[idx(c + 1, r)] + a);
            }
            if r + 1 < NZ {
                v = v.min(d[idx(c, r + 1)] + a);
                if c + 1 < NX {
                    v = v.min(d[idx(c + 1, r + 1)] + b);
                }
                if c > 0 {
                    v = v.min(d[idx(c - 1, r + 1)] + b);
                }
            }
            d[idx(c, r)] = v;
        }
    }
    d
}

/// Each rock of the way down's outline's box, centimetres: `[x0, x1, z0, z1]`.
fn rock_boxes() -> &'static [[i32; 4]; ledge::ROCKS.len()] {
    static B: OnceLock<[[i32; 4]; ledge::ROCKS.len()]> = OnceLock::new();
    crate::lazy::table(&B, || {
        let mut out = [[0; 4]; ledge::ROCKS.len()];
        for (b, r) in out.iter_mut().zip(ledge::ROCKS.iter()) {
            let xs = r.outline.iter().map(|p| p.0 * 100);
            let zs = r.outline.iter().map(|p| p.1 * 100);
            *b = [
                xs.clone().min().unwrap_or(0),
                xs.max().unwrap_or(0),
                zs.clone().min().unwrap_or(0),
                zs.max().unwrap_or(0),
            ];
        }
        out
    })
}

/// The top of the highest rock of the way down over `(x, z)` centimetres, if
/// one is.
fn terrace_top(x: i32, z: i32) -> Option<i32> {
    // The Lip: its top, and where a bay has fallen in, the ledge under it.
    if z < layout::FACE * 100 && x.abs() <= 13000 {
        return Some(if z > super::lip::edge_z_cm(x) {
            layout::LANDING_Y * 100
        } else {
            layout::LIP_Y * 100
        });
    }
    let mut best: Option<i32> = None;
    for (r, bx) in ledge::ROCKS.iter().zip(rock_boxes().iter()) {
        // Outside the outline's own box it is nowhere under the rock.
        if x < bx[0] || x > bx[1] || z < bx[2] || z > bx[3] {
            continue;
        }
        if let Some((lo, hi)) = ledge::bounds_cm(r, x)
            && z >= lo
            && z <= hi
        {
            best = Some(best.map_or(r.top * 100, |b| b.max(r.top * 100)));
        }
    }
    best
}

/// **The surface a plant stands on** at a map point, centimetres: the land,
/// or the top of a terrace of the way down over it. The Lip's own top is not
/// in this table's reach.
pub fn height(x: i32, z: i32) -> i32 {
    surface(&g().land, x, z)
}

fn surface(land: &Land, x: i32, z: i32) -> i32 {
    let ground = ((land.height(cm(x), cm(z)).raw() as i64 * 100) >> 16) as i32;
    terrace_top(x, z).map_or(ground, |t| t.max(ground))
}

/// How steep the land is at a point, thousandths of a rise over a run.
fn slope_at(land: &Land, x: i32, z: i32) -> i32 {
    ((land.steepness(cm(x), cm(z)).raw() as i64 * 1000) >> 16) as i32
}

fn fields(land: &Land, props: &[(i32, i32, i32)]) -> Fields {
    let n = NX * NZ;
    let (mut top, mut slope, mut rise) = (vec![0; n], vec![0; n], vec![0; n]);
    let mut wet = vec![false; n];
    // The land's own height, without the way down's rocks.
    let mut ground = vec![0; n];
    let mut deep_under_lid = vec![false; n];
    for r in 0..NZ {
        for c in 0..NX {
            let (x, z) = centre(c, r);
            let i = idx(c, r);
            let s = land.sample(cm(x), cm(z));
            let h = ((s.height.raw() as i64 * 100) >> 16) as i32;
            ground[i] = h;
            top[i] = terrace_top(x, z).map_or(h, |t| t.max(h));
            slope[i] = slope_at(land, x, z);
            rise[i] = ((s.rise.raw() as i64 * 100) >> 16) as i32;
            wet[i] = s.channel.is_some();
            // Under the lid: past its ragged rim and not under the rent.
            deep_under_lid[i] = z > rent::shade_front_z(x / 100) * 100
                && !rent::contains_cm(x, z)
                && z < rent::Z_FAR * 100;
        }
    }
    // The foot of a face and the lip of one: a cell with something at least
    // four metres over it within a cell either way, or the reverse.
    let (mut foot_m, mut edge_m) = (vec![false; n], vec![false; n]);
    for r in 1..NZ - 1 {
        for c in 1..NX - 1 {
            let i = idx(c, r);
            for (dc, dr) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let j = idx((c as i32 + dc) as usize, (r as i32 + dr) as usize);
                if top[j] - top[i] >= 400 {
                    foot_m[i] = true;
                }
                if top[i] - top[j] >= 400 {
                    edge_m[i] = true;
                }
            }
        }
    }
    let foot = from_mask(&foot_m);
    let edge = from_mask(&edge_m);
    let flat_off = from_mask(&rise.iter().map(|&v| v > 40).collect::<Vec<_>>());
    let water_d = from_mask(&wet);
    let dry_d = from_mask(&wet.iter().map(|&w| !w).collect::<Vec<_>>());
    let steep_d = from_mask(&slope.iter().map(|&s| s > 700).collect::<Vec<_>>());
    // Props of the cover table: a boulder or a slab is rock too.
    let mut prop_m = vec![false; n];
    for &(px, pz, pr) in props {
        if let Some((c0, r0)) = cell_of(px, pz) {
            let k = (pr / CELL).max(1);
            for dr in -k..=k {
                for dc in -k..=k {
                    let (c, r) = (c0 as i32 + dc, r0 as i32 + dr);
                    if c >= 0 && r >= 0 && (c as usize) < NX && (r as usize) < NZ {
                        prop_m[idx(c as usize, r as usize)] = true;
                    }
                }
            }
        }
    }
    let prop_d = from_mask(&prop_m);
    let (mut damp, mut lee, mut rock) = (vec![0; n], vec![0; n], vec![0; n]);
    for r in 0..NZ {
        for c in 0..NX {
            let (x, z) = centre(c, r);
            let i = idx(c, r);
            // Wet ground and the ground by it: 1000 in the water, a long fall
            // to nothing at 25 m, with a base the lid's shade keeps.
            let d = if wet[i] { 0 } else { water_d[i] };
            let mut m = clamp1000(1000 - d * 1000 / 2500);
            m = m * m / 1000 + m / 4;
            // The spray of the great fall and the small one, and the spill's
            // rib: the ground under each is always wet.
            for (fx_, fz_, rad) in [(0, 58400, 4500), (6000, 57200, 3000)] {
                let sp = clamp1000(1000 - dist(x, z, fx_, fz_) * 1000 / rad);
                m = m.max(sp / 2);
            }
            // **The far meadow is the pool's outwash**: the great fall lands
            // in the deep pool and its spray and run-off keep the lit ground
            // round it wet, a long way out: damp enough for the grove and the
            // thicket to 220 m, and never dry to 350.
            if z >= Z_LIT {
                let wash = clamp1000(1000 - dist(x, z, 0, 73000) * 1000 / 35000);
                m = m.max(wash * 8 / 10 + 150);
            }
            let spill = seg_dist(x, z, (4700, 2500), (4700, 7000));
            m = m.max(clamp1000(1000 - spill * 1000 / 900) * 6 / 10);
            if deep_under_lid[i] {
                m += 120;
            }
            damp[i] = clamp1000(m);
            // Lee: the foot of a face (up to ten metres off it, thick at its
            // base), the lee of steep ground and of cover rock, and shade.
            let low_side = foot[i] > 0 || top[i] < layout::LIP_Y * 100;
            let mut l = if low_side {
                clamp1000(1000 - foot[i] * 1000 / 1400)
            } else {
                0
            };
            l = l.max(clamp1000(900 - steep_d[i] * 1000 / 800));
            l = l.max(clamp1000(1000 - prop_d[i] * 1000 / 500) * 8 / 10);
            if deep_under_lid[i] {
                l = (l + 320).min(1000);
            }
            // The lip of a terrace is open: no shelter on its edge.
            if edge[i] < 500 {
                l = l * edge[i] / 500;
            }
            lee[i] = clamp1000(l);
            // Stone: steep ground, a terrace's top (its soil thin and thicker
            // where it is sheltered), the cover rock.
            let mut k = clamp1000((slope[i] - 350) * 1000 / 700);
            let on_terrace = top[i] > ground[i] + 200;
            if on_terrace {
                k = k.max(560 - lee[i] / 3);
            }
            if prop_d[i] < CELL {
                k = k.max(700);
            }
            rock[i] = clamp1000(k);
        }
    }
    let shore: Vec<i32> = (0..n)
        .map(|i| if wet[i] { -dry_d[i] } else { water_d[i] })
        .collect();
    Fields {
        glow: crystal_glow(),
        shore,
        damp,
        lee,
        rock,
        margin: flat_off,
        foot,
        edge,
    }
}

// ----------------------------------------------------------- the crystals

/// **How far a cluster's richness reaches over the floor**, centimetres, by
/// its size 1..=5: a few small crystals shade a metre or two, a great knot
/// the best part of ten.
const GLOW_REACH_BASE: i32 = 300;
const GLOW_REACH_PER_SIZE: i32 = 220;
/// **What a cluster is worth**, thousandths at its foot, by its size: the
/// small ones are nearly nothing, so the leafy patch follows the rich roof.
const GLOW_WORTH: [i32; 6] = [0, 80, 200, 420, 720, 1000];

/// **Where the roof's crystals feed what grows under them**, a grid like the
/// other fields (`0..=1000`): each dry-ground cluster
/// ([`super::crystals::lattice`]) lays a cone of its worth, falling off with
/// the distance from the point under it, and the richest wins where cones
/// meet (a knot of clusters is richer because each is, not by adding up).
fn crystal_glow() -> Vec<i32> {
    let mut out = vec![0i32; NX * NZ];
    for c in super::crystals::lattice() {
        if c.over_water {
            continue;
        }
        let (x, z) = ((c.at.x.raw() >> 16) * 100, (c.at.z.raw() >> 16) * 100);
        let sz = (c.size as usize).min(5);
        let (reach, worth) = (
            GLOW_REACH_BASE + GLOW_REACH_PER_SIZE * sz as i32,
            GLOW_WORTH[sz],
        );
        let Some((c0, r0)) = cell_of(x, z) else {
            continue;
        };
        let k = reach / CELL + 1;
        for dr in -k..=k {
            for dc in -k..=k {
                let (cc, rr) = (c0 as i32 + dc, r0 as i32 + dr);
                if cc < 0 || rr < 0 || cc as usize >= NX || rr as usize >= NZ {
                    continue;
                }
                let (cx, cz) = centre(cc as usize, rr as usize);
                let d = dist(x, z, cx, cz);
                if d < reach {
                    let i = idx(cc as usize, rr as usize);
                    out[i] = out[i].max(worth * (reach - d) / reach);
                }
            }
        }
    }
    out
}

/// **Crystal richness**, `0..=1000`: how much the roof's crystals hang over
/// the dry ground here. Leafy growth reads it: bushes thicken, ferns come.
pub fn glow(x: i32, z: i32) -> i32 {
    look(&g().f.glow, x, z)
}

/// **Wetness**, `0..=1000`: see the module doc.
pub fn damp(x: i32, z: i32) -> i32 {
    look(&g().f.damp, x, z)
}

/// **Shelter**, `0..=1000`: see the module doc.
pub fn lee(x: i32, z: i32) -> i32 {
    look(&g().f.lee, x, z)
}

/// **How trodden**, `0..=1000`: the herd's and the hunter's ground, the way
/// down's walking line, the carcass and the prints, and nothing else: the bank between is grass.
pub fn trodden(x: i32, z: i32) -> i32 {
    if lookout(x, z) {
        return 1000;
    }
    let gr = g();
    trodden_in(&gr.tracks, &gr.line, x, z)
}

/// How far past a path's edge it fades to grass, centimetres.
const FADE: i32 = 175;

fn trodden_in(tracks: &[Track], line: &[(i32, i32)], x: i32, z: i32) -> i32 {
    let mut t = 0i32;
    for &(a, b, w) in tracks {
        if !within(a, b, w / 2 + 70 + 50 + FADE + 8, x, z) {
            continue;
        }
        // Full within the path's half-width (varied along it), gone a path's
        // width beyond it.
        let (d, hw) = wander(a, b, w / 2, 70, 50, x, z);
        t = t.max(clamp1000(1000 - (d - hw).max(0) * 1000 / FADE));
    }
    for p in line.windows(2) {
        if !within(p[0], p[1], 150 + 50 + 35 + FADE + 8, x, z) {
            continue;
        }
        let (d, hw) = wander(p[0], p[1], 150, 50, 35, x, z);
        t = t.max(clamp1000(1000 - (d - hw).max(0) * 1000 / FADE));
    }
    let d = dist(x, z, CARCASS.0 + 300, CARCASS.1);
    t = t.max(clamp1000(1000 - (d - 300).max(0) * 1000 / CARCASS.2) * 8 / 10);
    // The named places to stand are not worn: nobody paces there.
    clamp1000(t)
}

/// Whether a point is within `reach` of a segment, by squares alone: what
/// lets [`trodden_in`] skip the noise of a band a point is nowhere near (the
/// band's centre is pushed aside, and it is as wide, by less than `reach`
/// allows for, so a point outside it is outside the band; the answer is the
/// same either way).
fn within(a: (i32, i32), b: (i32, i32), reach: i32, x: i32, z: i32) -> bool {
    let (ax, az, bx, bz) = (a.0 as i64, a.1 as i64, b.0 as i64, b.1 as i64);
    let (px, pz) = (x as i64, z as i64);
    let (dx, dz) = (bx - ax, bz - az);
    let len2 = dx * dx + dz * dz;
    let dot = (px - ax) * dx + (pz - az) * dz;
    let r2 = (reach as i64) * (reach as i64);
    if dot <= 0 || len2 == 0 {
        (px - ax) * (px - ax) + (pz - az) * (pz - az) <= r2
    } else if dot >= len2 {
        (px - bx) * (px - bx) + (pz - bz) * (pz - bz) <= r2
    } else {
        let cross = ((px - ax) * dz - (pz - az) * dx) as i128;
        cross * cross <= r2 as i128 * len2 as i128
    }
}

/// **A path that wanders** (2026-12-09: the loop runs straight along one
/// line and its band was a ruled strip): the distance from a point to a
/// track's segment measured from a centreline pushed sideways by up to
/// `off` centimetres, and the half-width the band has there, `hw` plus or
/// minus `var`, both from smooth noise of the distance along the segment
/// (wavelengths of four to nine metres). `off` stays under `hw - var`, so
/// the true centre is always inside the band.
fn wander(a: (i32, i32), b: (i32, i32), hw: i32, var: i32, off: i32, x: i32, z: i32) -> (i32, i32) {
    let (ax, az, bx, bz) = (a.0 as i64, a.1 as i64, b.0 as i64, b.1 as i64);
    let (dx, dz) = (bx - ax, bz - az);
    let len = isqrt(dx * dx + dz * dz).max(1);
    let raw = ((x as i64 - ax) * dx + (z as i64 - az) * dz) / len;
    let along = raw.clamp(0, len);
    let past = raw - along;
    let side = ((x as i64 - ax) * -dz + (z as i64 - az) * dx) / len;
    let seed = (hash(5, a.0, a.1, b.0) ^ hash(6, b.1, a.1, 3)) & 0xFFFF;
    let s = along as i32;
    let n1 = noise(seed + 1, s, 0, 520) - 500;
    let n2 = noise(seed + 2, s, 0, 840) - 500;
    let n3 = noise(seed + 3, s + 4000, 0, 640) - 500;
    let shift = ((n1 + n3 / 2) as i64 * off as i64 / 750).clamp(-(off as i64), off as i64);
    let width = hw + (n2 as i64 * var as i64 / 500) as i32;
    let across = side - shift;
    (isqrt(across * across + past * past) as i32, width)
}

/// **Bare stone**, `0..=1000`: see the module doc.
pub fn rock(x: i32, z: i32) -> i32 {
    let found = look(&g().f.rock, x, z);
    if lookout(x, z) {
        return found.max(850);
    }
    found
}

/// **The builder's lookout on the low hill** (`layout::CRAG_LAID` off): the
/// ring's floor and the brow toward the great trunk and the fall, where people
/// stand to look. Stony and short there, so no tall grass stands before the
/// view (the meadow is drawn from [`trodden`] and [`rock`]). Nothing of the
/// table is laid from this.
fn lookout(x: i32, z: i32) -> bool {
    if super::layout::CRAG_LAID {
        return false;
    }
    let within = |cx: i32, cz: i32, r: i64| {
        let (dx, dz) = ((x - cx) as i64, (z - cz) as i64);
        dx * dx + dz * dz <= r * r
    };
    let (sx, sz, ..) = super::perch::STANDING;
    within(sx, sz, 1300) || within(-18600, 37300, 1700) || within(-14800, 32400, 1700)
}

// ----------------------------------------------------------------- habitat

/// Everything the habitat rules read at one point.
#[derive(Clone)]
struct Site<'a> {
    x: i32,
    z: i32,
    y: i32,
    /// Worked out when asked, once ([`Site::slope`]): most kinds turn a place
    /// down before they read it.
    slope: std::cell::Cell<i32>,
    land: &'a Land,
    rise: i32,
    /// Centimetres of water over the floor, 0 where dry.
    depth: i32,
    damp: i32,
    lee: i32,
    trod: i32,
    /// Signed distance to the waterline, centimetres: negative in the water.
    shore: i32,
    rock: i32,
    margin: i32,
    foot: i32,
    edge: i32,
    /// Under a rich patch of the roof's crystals, on dry ground ([`crystal_glow`]).
    glow: i32,
    terrace: bool,
    /// On the Lip's own top, or past the ledges' reach: nothing grows from
    /// this table there.
    lip: bool,
    /// Past the ends of the Lip's ledges (x +-104), where the land climbs.
    beyond: bool,
    /// Past the lid's far edge, where the sky is open: the meadow the falls
    /// land on, the lit and damp end of the place.
    lit: bool,
}

fn site(gr: &Growth, x: i32, z: i32) -> Site<'_> {
    let f = &gr.f;
    let s = gr.land.sample(cm(x), cm(z));
    let ground = ((s.height.raw() as i64 * 100) >> 16) as i32;
    let y = surface(&gr.land, x, z);
    let depth = s.channel.map_or(0, |w| {
        (((w.raw() as i64 * 100) >> 16) as i32 - ground).max(0)
    });
    Site {
        x,
        z,
        y,
        slope: std::cell::Cell::new(i32::MIN),
        land: &gr.land,
        rise: ((s.rise.raw() as i64 * 100) >> 16) as i32,
        depth,
        damp: look(&f.damp, x, z),
        lee: look(&f.lee, x, z),
        trod: trodden_in(&gr.tracks, &gr.line, x, z),
        shore: look(&f.shore, x, z),
        rock: look(&f.rock, x, z),
        margin: look(&f.margin, x, z),
        foot: look(&f.foot, x, z),
        edge: look(&f.edge, x, z),
        glow: look(&f.glow, x, z),
        terrace: y > ground + 200 || z < layout::FACE * 100,
        lip: z < layout::FACE * 100 && z <= super::lip::edge_z_cm(x) + 60,
        beyond: z < layout::FACE * 100 && x.abs() > 10400,
        lit: z >= Z_LIT,
    }
}

impl Site<'_> {
    /// How steep the land is here ([`slope_at`]).
    fn slope(&self) -> i32 {
        if self.slope.get() == i32::MIN {
            self.slope.set(slope_at(self.land, self.x, self.z));
        }
        self.slope.get()
    }
}

fn density_at(kind: Kind, s: &Site) -> i32 {
    if s.beyond {
        return 0;
    }
    // **The Lip's own top**: low growth along its rim only, soft, and not
    // where the fighters start or look out from (a bush in the foreground of
    // the first frame is a bush in front of the herd).
    if s.lip {
        let rim = matches!(kind, Kind::Bush | Kind::Scree | Kind::Deadwood);
        if !rim || (-3200..=-600).contains(&s.x) || s.edge > 1700 {
            return 0;
        }
    }
    // The Lip's own bays are the Lip's: low growth only, nothing solid (the
    // ledge under a bay is exactly the landing's level, `tests/lip.rs`).
    if s.z < layout::FACE * 100 && matches!(kind, Kind::Tree | Kind::Boulder | Kind::Log) {
        return 0;
    }
    let d = match kind {
        Kind::Tree => {
            if s.depth > 0 || s.slope() > 1400 || s.rise > 4000 || s.z > Z_LAND {
                return 0;
            }
            // The margins: the foothills round the floor, and a few trees
            // creeping out across it; the terraces' backs, against the face.
            let on_floor = if s.rise > 30 {
                // A foothill: thick to six metres up, thinning past it.
                700 - (s.rise - 600).max(0) * 700 / 3400
            } else {
                // The flat: dense at the margin, a stray further in.
                30 + (400 * clamp1000(1000 - s.margin * 1000 / 2600)) / 1000
            };
            let back = if s.terrace && s.edge > 600 {
                s.lee * 5 / 10
            } else {
                0
            };
            let wet = if s.damp > 250 && s.damp < 800 { 140 } else { 0 };
            // **The lit meadow**: groves in the open, thicker toward the
            // pool the falls land in.
            let meadow = if s.lit { 300 + s.damp * 4 / 10 } else { 0 };
            (on_floor.max(back).max(meadow) + wet) * (1000 - s.rock.min(950)) / 1000
        }
        Kind::Boulder => {
            if s.depth > 90 || s.slope() > 600 || s.z > Z_LAND {
                return 0;
            }
            // Where the fall throws them: under a face; and by the water.
            let thrown = if !s.terrace {
                clamp1000(1000 - s.foot * 1000 / 3000) * 6 / 10
            } else {
                0
            };
            let shore = if s.shore > -200 && s.shore < 300 {
                260
            } else {
                0
            };
            let about = s.lee * 2 / 10;
            thrown.max(shore).max(about) + 45
        }
        Kind::Log => {
            if s.depth > 20 || s.slope() > 600 || s.z > Z_LAND {
                return 0;
            }
            // Driftwood at the waterline, and what the trees let fall.
            let drift = if s.shore > -150 && s.shore < 500 {
                360
            } else {
                0
            };
            let lit = if s.lit { 70 } else { 0 };
            (drift + s.lee / 5 + 40 + lit) * (1000 - s.trod) / 1000
        }
        Kind::Bush => {
            if s.depth > 5 || s.slope() > 1100 || s.z > Z_LAND {
                return 0;
            }
            // Thick in the lee and the damp, at a terrace's edge, along the
            // foot of the face; thin on rock and trodden ground.
            let edge = if s.terrace && s.edge < 1100 { 700 } else { 0 };
            let lit = if s.lit { 260 } else { 0 };
            // **Under the crystals**: the light that is not daylight feeds them.
            let b = 60 + s.lee * 6 / 10 + s.damp * 4 / 10 + edge + lit + s.glow * GLOW_BUSH / 1000;
            // A terrace's own stone is thin soil, but a bush finds it.
            let rockless = if s.terrace {
                1000 - s.rock / 3
            } else {
                1000 - s.rock.min(900)
            };
            b * (1000 - s.trod) / 1000 * rockless / 1000
        }
        Kind::Scree => {
            if s.depth > 40 || s.z > Z_LAND {
                return 0;
            }
            let under = clamp1000(1000 - s.foot * 1000 / 2200);
            // And the rubble along every terrace's lip, which breaks the
            // line of it.
            let lip = if s.terrace && s.edge < 900 { 760 } else { 0 };
            ((under * 7 / 10).max(s.rock / 3).max(lip) + 40) * (1000 - s.trod / 2) / 1000
        }
        Kind::Deadwood => {
            if s.depth > 5 || s.z > Z_LAND {
                return 0;
            }
            let lit = if s.lit { 140 } else { 0 };
            (60 + s.lee / 3 + s.damp / 6 + lit) * (1000 - s.trod) / 1000
        }
        Kind::Reed => {
            // At the waterline, in the shallows' edge and a little up the bank:
            // all the way round it, and not out across the open water.
            if s.depth > 90 || s.shore < -550 || s.shore > 150 {
                return 0;
            }
            let t = if s.shore < -200 {
                (550 + s.shore) * 1000 / 350
            } else if s.shore > 0 {
                (150 - s.shore) * 1000 / 150
            } else {
                1000
            };
            t * (1000 - s.trod * 6 / 10) / 1000
        }
        Kind::Sedge => {
            if s.depth > 25 || s.shore < 40 || s.shore > 1100 {
                return 0;
            }
            let t = clamp1000(1000 - ((s.shore - 380).abs()) * 1000 / 700);
            (t * 8 / 10 + 80) * (1000 - s.trod * 7 / 10) / 1000
        }
    };
    clamp1000(d)
}

/// **A sort's own rule**, `0..=1000` (the kind's `density_at` is not asked).
fn sort_density(kind: Kind, sort: Sort, s: &Site) -> i32 {
    if sort == 0 {
        return density_at(kind, s);
    }
    if s.beyond || s.lip || s.depth > 5 || s.z > Z_LAND || s.slope() > 1100 {
        return 0;
    }
    let d = match (kind, sort) {
        (Kind::Scree, BONES) => {
            let d = dist(s.x, s.z, CARCASS.0, CARCASS.1);
            // Thick about the body, then a ring that thins to nothing; where
            // nothing died, a scatter in the lee of rock.
            let ring = if d < BONE_CORE {
                BONE_PEAK / 2
            } else if d < BONE_RING.0 {
                BONE_PEAK
            } else if d < BONE_RING.1 {
                BONE_PEAK * (BONE_RING.1 - d) / (BONE_RING.1 - BONE_RING.0)
            } else {
                0
            };
            ring.max(BONE_SCATTER + s.lee / 25)
        }
        (Kind::Sedge, FERN) => {
            if s.terrace || s.glow < FERN_FLOOR {
                return 0;
            }
            // Wetter and sheltered ground takes it first; bare rock not.
            (s.glow * 9 / 10 + s.damp / 8 + s.lee / 8) * (1000 - s.trod) / 1000
                * (1000 - s.rock.min(900))
                / 1000
        }
        _ => 0,
    };
    clamp1000(d)
}

/// **How likely a kind is at a point**, `0..=1000`: its habitat rule, before
/// the noise and spacing that make the table. The Look lead reads it to
/// draw the low cover that goes with the big things.
pub fn density(kind: Kind, x: i32, z: i32) -> i32 {
    density_at(kind, &site(g(), x, z))
}

// ----------------------------------------------------------------- building

struct Builder {
    /// What the lens kept off the ground, by kind ([`thinned`]).
    thinned: [u32; 8],
    plants: Vec<Plant>,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

const BUCKET: i32 = 500;

impl Builder {
    fn near(&self, x: i32, z: i32, reach: i32) -> Vec<usize> {
        let k = reach / BUCKET + 1;
        let (bx, bz) = (x.div_euclid(BUCKET), z.div_euclid(BUCKET));
        let mut out = Vec::new();
        for dz in -k..=k {
            for dx in -k..=k {
                if let Some(v) = self.grid.get(&(bx + dx, bz + dz)) {
                    out.extend(v.iter().map(|&i| i as usize));
                }
            }
        }
        out
    }

    fn fits(&self, c: &Plant) -> bool {
        for i in self.near(c.x, c.z, c.r + 900) {
            let o = &self.plants[i];
            let d = dist(c.x, c.z, o.x, o.z);
            let need = if c.hard && o.hard {
                c.r + o.r + 130
            } else if c.hard || o.hard {
                // Something soft grows up to a hard thing's foot, not in it.
                (if c.hard { c.r } else { o.r }) * 9 / 10
            } else if c.kind == o.kind {
                (c.r + o.r) * 55 / 100
            } else {
                (c.r + o.r) * 28 / 100
            };
            if d < need {
                return false;
            }
        }
        true
    }

    fn push(&mut self, p: Plant) {
        let i = self.plants.len() as u32;
        self.grid
            .entry((p.x.div_euclid(BUCKET), p.z.div_euclid(BUCKET)))
            .or_default()
            .push(i);
        self.plants.push(p);
    }
}

/// Is a spot a place a body can be set a solid on: footing, not an edge or a
/// slope, no drop within five metres.
fn firm(gr: &Growth, s: &Site, r: i32) -> bool {
    // **The way down's tiers stay open** (`tests/underfall_rocks.rs`: a terrace
    // is open to the sky where it shows, and every edge of it is a free
    // fall): nothing solid stands on one, only low growth.
    if s.slope() > 600 || s.terrace {
        return false;
    }
    for k in 0..8 {
        let (dx, dz) = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ][k];
        let reach = 500 + r;
        let (px, pz) = (
            s.x + dx * reach * 7 / (if dx != 0 && dz != 0 { 10 } else { 7 }),
            s.z + dz * reach * 7 / (if dx != 0 && dz != 0 { 10 } else { 7 }),
        );
        if surface(&gr.land, px, pz) < s.y - 150 {
            return false;
        }
    }
    true
}

/// The cover table's props as `(x, z, radius)`, the stand-ins the fields and
/// the spacing read.
fn cover_props() -> Vec<(i32, i32, i32)> {
    cover::PROPS
        .iter()
        .map(|p| match *p {
            cover::Prop::Boulder { x, z, r, .. } => (x, z, r),
            cover::Prop::Lean {
                x, z, half, gap, ..
            } => (x, z, half + gap / 2 + 60),
            cover::Prop::Reeds { x, z, rx, rz, .. } => (x, z, rx.max(rz)),
            cover::Prop::Log { x, z, len, .. } => (x, z, len / 2),
        })
        .collect()
}

fn build() -> Growth {
    let land = layout::land();
    let props = cover_props();
    let f = fields(&land, &props);
    let mut gr = Growth {
        land,
        f,
        keep: keepouts(),
        lens: lens_mask(),
        thinned: [0; 8],
        tracks: tracks(),
        line: walking_line(),
        plants: Vec::new(),
        props,
    };
    let (plants, thinned) = generate(&gr);
    gr.plants = plants;
    gr.thinned = thinned;
    splat(&mut gr);
    gr
}

/// How a kind goes looking for a place: the candidates' cell side, how many
/// tries a cell gets, and the lattice of its clumping noise.
struct Habit {
    kind: Kind,
    cell: i32,
    tries: i32,
    clump: i32,
    /// How much the noise matters: 0 none, 1000 a gap where it is low.
    gaps: i32,
    /// 0, or the [`Sort`] of the kind this habit is for.
    sort: Sort,
}

const HABITS: [Habit; 9] = [
    Habit {
        kind: Kind::Tree,
        cell: 560,
        tries: 3,
        clump: 2600,
        gaps: 800,
        sort: 0,
    },
    Habit {
        kind: Kind::Boulder,
        cell: 800,
        tries: 2,
        clump: 3200,
        gaps: 900,
        sort: 0,
    },
    Habit {
        kind: Kind::Log,
        cell: 1100,
        tries: 1,
        clump: 2000,
        gaps: 600,
        sort: 0,
    },
    Habit {
        kind: Kind::Bush,
        cell: 380,
        tries: 3,
        clump: 1500,
        gaps: 800,
        sort: 0,
    },
    Habit {
        kind: Kind::Scree,
        cell: 400,
        tries: 2,
        clump: 900,
        gaps: 800,
        sort: 0,
    },
    Habit {
        kind: Kind::Deadwood,
        cell: 700,
        tries: 1,
        clump: 1600,
        gaps: 500,
        sort: 0,
    },
    Habit {
        kind: Kind::Reed,
        cell: 330,
        tries: 2,
        clump: 1400,
        gaps: 650,
        sort: 0,
    },
    // **Bones**, after everything else a body can lie among: a pale scree.
    Habit {
        kind: Kind::Scree,
        cell: 120,
        tries: 3,
        clump: 700,
        gaps: 450,
        sort: BONES,
    },
    // **Ferns** under the crystals: a leafy sedge on dry ground.
    Habit {
        kind: Kind::Sedge,
        cell: 200,
        tries: 3,
        clump: 900,
        gaps: 500,
        sort: FERN,
    },
];

/// How much a bush's density gains under the richest crystals (per-mille).
const GLOW_BUSH: i32 = 700;

/// **What a habit is a kind of**: 0 the kind itself; otherwise a sort of the
/// kind that only has a rule of its own and a `variant` for the Look lead to
/// draw it by. A sort rides on an existing kind, so the form that draws the
/// kind draws it with no change (the note, `docs/world/teeming-by-rule.md`).
type Sort = u8;
/// **Bones**: [`Kind::Scree`] with this variant: small, pale, drawn-only;
/// thick in a ring round [`CARCASS`], a scatter elsewhere.
pub const BONES: Sort = 4;
/// **Fern**: [`Kind::Sedge`] with this variant (sedge has four of its own): a low leafy tussock on dry
/// ground under the roof's crystals, drawn as the sedge is.
pub const FERN: Sort = 5;

/// Bones: how thick the ring is (per-mille) in its zones, in centimetres.
const BONE_CORE: i32 = 250;
const BONE_RING: (i32, i32) = (700, 1700);
const BONE_PEAK: i32 = 950;
const BONE_SCATTER: i32 = 70;
/// Bones are only tried within this of the carcass, or at this per-mille of
/// the ground elsewhere (what the scatter costs to look up).
const BONE_NEAR: i32 = 1800;
const BONE_FAR_TRY: u32 = 28;
/// Ferns: a try is made only where the glow is at least this.
const FERN_FLOOR: i32 = 60;

/// A size from a hash: many small, a few large, `lo..=hi`.
fn sized(seed: u32, a: i32, b: i32, lo: i32, hi: i32, skew: i32) -> i32 {
    let mut u = pick(seed, a, b, 5, 1000) as i64;
    for _ in 1..skew {
        u = u * pick(seed, a, b, 6 + skew, 1000) as i64 / 1000;
    }
    lo + ((hi - lo) as i64 * u / 1000) as i32
}

fn candidate(_gr: &Growth, kind: Kind, s: &Site, a: i32, b: i32) -> Plant {
    let seed = kind as u32 + 11;
    let yaw = (hash(seed, a, b, 9) & 0xFFFF) as u16;
    let mut p = Plant {
        kind,
        x: s.x,
        z: s.z,
        y: s.y,
        r: 50,
        h: 100,
        yaw,
        variant: pick(seed, a, b, 10, 4) as u8,
        sink: 0,
        hard: false,
    };
    match kind {
        Kind::Tree => {
            // Conifers on the hills and the dry, broadleaf below them, a
            // willow in the damp, an old gnarled one at a terrace's back.
            let v = if s.terrace {
                2
            } else if s.damp > 450 {
                if pick(seed, a, b, 11, 3) == 0 { 3 } else { 0 }
            } else if s.rise > 150 {
                if pick(seed, a, b, 11, 4) == 0 { 0 } else { 1 }
            } else {
                pick(seed, a, b, 11, 2) as u8 as i32
            };
            p.variant = v as u8;
            let big = pick(seed, a, b, 12, 24) == 0 && !s.terrace && s.rise > 0;
            p.h = if big {
                2600 + pick(seed, a, b, 13, 900)
            } else {
                sized(seed, a, b, 650, 1900, 2)
            };
            if v == 2 {
                p.h = p.h * 6 / 10;
            }
            let slender = if v == 1 { 46 } else { 33 } + pick(seed, a, b, 14, 12);
            p.r = (p.h / slender).max(26);
            p.hard = s.slope() <= 600 && s.depth == 0 && s.z < HARD_Z;
        }
        Kind::Boulder => {
            let near_foot = !s.terrace && s.foot < 1800;
            let hi = if near_foot { 340 } else { 220 };
            p.r = sized(seed, a, b, 60, hi, 3);
            p.h = p.r * (55 + pick(seed, a, b, 14, 45)) / 100;
            p.sink = if s.damp > 600 {
                p.h * (20 + pick(seed, a, b, 15, 35)) / 100
            } else {
                p.h * pick(seed, a, b, 15, 22) / 100
            };
            p.hard = true;
        }
        Kind::Log => {
            let len = sized(seed, a, b, 300, 900, 2);
            let girth = sized(seed, a, b, 36, 115, 2);
            p.r = len / 2;
            p.h = girth;
            p.hard = girth >= 55;
        }
        Kind::Bush => {
            // A thicket along a ledge's lip: bigger, so the line of the edge is
            // lost in it.
            let hi = if s.terrace && s.edge < 1100 { 240 } else { 140 };
            p.r = sized(seed, a, b, 42, hi, 2);
            p.h = p.r * (60 + pick(seed, a, b, 14, 60)) / 100;
        }
        Kind::Scree => {
            // Along a ledge's lip the rubble is blocks fallen off it.
            let hi = if s.terrace && s.edge < 900 { 95 } else { 36 };
            p.r = sized(seed, a, b, 8, hi, 2);
            p.h = p.r * (40 + pick(seed, a, b, 14, 35)) / 100;
        }
        Kind::Deadwood => {
            p.r = sized(seed, a, b, 70, 170, 2);
            p.h = 14 + pick(seed, a, b, 14, 26);
        }
        Kind::Reed => {
            p.r = sized(seed, a, b, 70, 190, 2);
            p.h = 150 + (s.damp - 640).max(0) * 150 / 360 + pick(seed, a, b, 14, 70);
        }
        Kind::Sedge => {
            p.r = sized(seed, a, b, 28, 75, 2);
            p.h = 38 + pick(seed, a, b, 14, 55);
        }
    }
    p
}

fn generate(gr: &Growth) -> (Vec<Plant>, [u32; 8]) {
    let mut b = Builder {
        thinned: [0; 8],
        plants: Vec::new(),
        grid: HashMap::new(),
    };
    let cover_at = |x: i32, z: i32, r: i32| {
        gr.props
            .iter()
            .any(|&(px, pz, pr)| dist(x, z, px, pz) < pr + r + 150)
    };
    let in_cover_reeds = |x: i32, z: i32| {
        cover::PROPS.iter().any(|p| match *p {
            cover::Prop::Reeds {
                x: px,
                z: pz,
                rx,
                rz,
                ..
            } => dist(x, z, px, pz) < rx.max(rz) + 80,
            _ => false,
        })
    };
    for habit in HABITS.iter() {
        let kind = habit.kind;
        let (z_lo, z_hi): (i32, i32) = (1100, Z_END - 100);
        let mut z0 = z_lo - z_lo.rem_euclid(habit.cell);
        let mut cz = 0;
        while z0 < z_hi {
            let mut x0 = X0 - X0.rem_euclid(habit.cell);
            let mut cx = 0;
            while x0 < -X0 {
                for t in 0..habit.tries {
                    let seed = kind as u32 * 31 + 5 + habit.sort as u32 * 1009;
                    let (jx, jz) = (
                        pick(seed, cx, cz, t * 2, habit.cell),
                        pick(seed, cx, cz, t * 2 + 1, habit.cell),
                    );
                    let (x, z) = (x0 + jx, z0 + jz);
                    if cell_of(x, z).is_none() {
                        continue;
                    }
                    // Cheap rejection from the coarse fields before the exact
                    // sample is taken.
                    let coarse = if habit.sort == 0 {
                        coarse_ok(gr, kind, x, z)
                    } else {
                        sort_ok(gr, habit.sort, seed, x, z)
                    };
                    if !coarse {
                        continue;
                    }
                    let s = site(gr, x, z);
                    let d = sort_density(kind, habit.sort, &s);
                    if d == 0 {
                        continue;
                    }
                    // The clumping: a smooth noise that leaves gaps.
                    let n = noise(seed + 3, x, z, habit.clump);
                    let k = 1000 - habit.gaps + habit.gaps * n / 1000;
                    let n2 = noise(seed + 7, x, z, habit.clump / 3 + 50);
                    let p = d * k / 1000 * (600 + n2 * 4 / 10) / 1000;
                    if pick(seed, cx, cz, 40 + t, 1000) >= p {
                        continue;
                    }
                    let mut c = candidate(gr, kind, &s, cx * 7 + t, cz);
                    sorted(&mut c, habit.sort, &s, cx * 7 + t, cz);
                    let solidly = c.hard || kind == Kind::Tree;
                    if solidly {
                        // Off the ground the table keeps clear.
                        if !clear_of(&gr.keep, x, z, c.r) {
                            continue;
                        }
                        if cover_at(x, z, c.r) {
                            continue;
                        }
                        if c.hard && !firm(gr, &s, c.r) {
                            if kind == Kind::Tree || kind == Kind::Boulder {
                                if kind == Kind::Tree {
                                    c.hard = false;
                                    if s.terrace || s.slope() <= 1400 && s.rise > 1500 {
                                        // Scenery: drawn, not stood behind.
                                    } else {
                                        continue;
                                    }
                                } else {
                                    continue;
                                }
                            } else {
                                c.hard = false;
                            }
                        }
                        if c.kind == Kind::Tree && !c.hard && s.terrace {
                            continue;
                        }
                    }
                    if kind == Kind::Reed && in_cover_reeds(x, z) {
                        continue;
                    }
                    if !b.fits(&c) {
                        continue;
                    }
                    if blocks_lens(&gr.lens, &c) {
                        b.thinned[kind as usize] += 1;
                        continue;
                    }
                    b.push(c);
                }
                x0 += habit.cell;
                cx += 1;
            }
            z0 += habit.cell;
            cz += 1;
        }
        // What the big things bring with them, as each kind of big thing is
        // placed.
        match kind {
            Kind::Boulder => bring_scree(gr, &mut b),
            Kind::Tree => bring_wood(gr, &mut b),
            _ => {}
        }
        // Sedge is a margin of the reed beds: it goes in after the reeds.
        if kind == Kind::Reed {
            sedge(gr, &mut b, &in_cover_reeds);
        }
    }
    // The way down's rocks have their lips dressed last, from their outlines.
    fringe(gr, &mut b);
    let mut plants = b.plants;
    relax(&mut plants);
    // What the relaxing grew a hair over a knee in the lens goes too.
    let before = plants.len();
    let mut thinned = b.thinned;
    plants.retain(|p| {
        let out = blocks_lens(&gr.lens, p)
            || masks_den_rush(p)
            || masks_shore_cast(p)
            || hides_the_fruit(p)
            || hides_the_foot(p)
            || thinned_off_the_hill(p);
        if out {
            thinned[p.kind as usize] += 1;
        }
        !out
    });
    // Thinning can uncover a new nearest neighbour on either side.
    if before != plants.len() {
        relax(&mut plants);
    }
    // And the two trees that stood between a walker on the way in and the
    // one-minute climb's first steps (`super::seam`) stand aside: moved, not
    // taken, so that the table keeps its length and its order.
    if super::seam::LAID {
        for p in &mut plants {
            for (kind, at, to) in FIRST_SIGHT {
                if p.kind == kind && (p.x, p.z) == at {
                    p.x = to;
                    p.y = surface(&gr.land, p.x, p.z);
                }
            }
        }
    }
    thickets(&gr.land, &mut plants);
    (plants, thinned)
}

/// What stands in the way of the climb's first step (`super::seam`): the two
/// trees of the table on the line of sight to it from (0, 480) and the reeds
/// between it and the shore, by where each would stand, and the `x` it stands
/// at instead.
const FIRST_SIGHT: [(Kind, (i32, i32), i32); 3] = [
    (Kind::Tree, (17, 51071), 1620),
    (Kind::Tree, (-520, 50793), -1920),
    (Kind::Reed, (175, 54746), 1250),
];

/// The path across the second ford faces the guard on its east bank.
/// Keep a view through the trees from a few strides before the warning
/// to where the guard braces. Low cover and the trees behind it stay.
fn masks_den_rush(p: &Plant) -> bool {
    if !(3000..=5400).contains(&p.x) || !(36700..=39700).contains(&p.z) {
        return false;
    }
    let margin = match p.kind {
        Kind::Tree => p.r.max((p.h / 3).min(365)),
        Kind::Bush | Kind::Reed if p.h >= 85 => p.r,
        _ => return false,
    };
    seg_dist(p.x, p.z, (3570, 37350), (4640, 39050)) < 335 + margin
}

/// On the far shore, keep a metre clear on either side of the line from
/// a right sidestep back to the stone caster. Leave the low growth and
/// the trees framing the approach.
fn masks_shore_cast(p: &Plant) -> bool {
    p.kind == Kind::Tree && seg_dist(p.x, p.z, (820, 45830), (1050, 46430)) < 100 + p.r
}

/// The root's nose dips into open water. Leave two windows through the
/// bankside trees to the low, drifting fruit, from the south on the way
/// toward the falls and across the shallows. Keep the low growth intact.
fn hides_the_fruit(p: &Plant) -> bool {
    if p.kind != Kind::Tree || super::layout::CRAG_LAID || !crate::glide::LAID {
        return false;
    }
    let (x, _, z) = crate::glide::PODS[2];
    let crown = (p.h / 5).max(p.r);
    [(12100, 25800), (11800, 29900)]
        .iter()
        .any(|&bank| seg_dist(p.x, p.z, bank, (x, z)) < crown + 150)
}

/// **Is this a tree that stands before the great trunk's foot as the wake
/// ledge sees it**, with the low hill (`layout::CRAG_LAID` off)? The eye is at
/// about map (-21, 19), 47 m up; the trees thinned are those between it and
/// the trunk's right-hand part (the hill's side) whose head stands into the
/// sight of the water at the trunk's foot.
fn hides_the_foot(p: &Plant) -> bool {
    if super::layout::CRAG_LAID || p.kind != Kind::Tree {
        return false;
    }
    // And the trees round the builder's ring, which would stand before the
    // view from the top.
    let (sx, sz, ..) = super::perch::STANDING;
    let (dx, dz) = ((p.x - sx) as i64, (p.z - sz) as i64);
    if dx * dx + dz * dz < 2600 * 2600 {
        return true;
    }
    let (across, along) = ((-2100 - p.x) as i64, (p.z - 1900) as i64);
    // Between 20 and 29 degrees off `+z` toward `-x`, out to the trunk.
    if along <= 0 || p.z > 52000 || across * 1000 < along * 364 || across * 1000 > along * 554 {
        return false;
    }
    let far = along * 1100 / 1000;
    let sight = 4700 - 4200 * far / 58100;
    (p.y + p.h) as i64 > sight
}

/// **Where things grow on the low hill**: `(x, z, radius, bushes)`, map
/// centimetres -- the thicket in the hollow, a smaller one on the north flank
/// and a knot under the south-west stones. Everywhere else on the hill is
/// turf and stone: nothing dotted evenly.
const THICKETS: [(i32, i32, i32, u32); 4] = [
    (-14700, 36500, 1000, 58),
    (-13900, 37500, 700, 14),
    (-16200, 40000, 800, 18),
    (-18400, 33000, 600, 9),
];

/// Is this a plant of the low hill's own ground that stands outside every
/// thicket?
fn thinned_off_the_hill(p: &Plant) -> bool {
    if super::layout::CRAG_LAID || matches!(p.kind, Kind::Reed | Kind::Sedge) {
        return false;
    }
    let within = |x: i32, z: i32, r: i32| {
        let (dx, dz) = ((p.x - x) as i64, (p.z - z) as i64);
        dx * dx + dz * dz < (r as i64) * (r as i64)
    };
    super::layout::LOW_HILL
        .iter()
        .any(|&(x, z, r, h)| h > 0 && within(x, z, r * 9 / 10))
        && !THICKETS.iter().any(|&(x, z, r, _)| within(x, z, r))
}

/// The thickets' own bushes: thickest in the middle, no two alike.
fn thickets(land: &Land, plants: &mut Vec<Plant>) {
    if super::layout::CRAG_LAID {
        return;
    }
    for (n, &(x, z, r, count)) in THICKETS.iter().enumerate() {
        for k in 0..count as i32 {
            let h = hash(0x7411, n as i32, k, 3);
            // Two draws averaged, each way: crowded toward the middle.
            let d = |a: u32, b: u32| {
                ((a % (2 * r as u32)) as i32 + (b % (2 * r as u32)) as i32) / 2 - r
            };
            let (px, pz) = (
                x + d(h, h >> 7),
                z + d(h >> 13, hash(0x7412, k, n as i32, 4)),
            );
            let size = 60 + (hash(0x7413, n as i32, k, 5) % 150) as i32;
            let bush = Plant {
                kind: Kind::Bush,
                x: px,
                z: pz,
                y: surface(land, px, pz),
                r: size,
                h: size * (70 + (h % 50) as i32) / 100,
                yaw: (h >> 9) as u16,
                variant: (h % 4) as u8,
                sink: 0,
                hard: false,
            };
            if !like_a_neighbour(plants, &bush) {
                plants.push(bush);
            }
        }
    }
}

/// Would this bush be alike in size with one within seven metres, or stand it
/// or a neighbour in a row of three (`tests/growth.rs`)? Such a one is left out.
fn like_a_neighbour(plants: &[Plant], new: &Plant) -> bool {
    let d2 = |a: &Plant, b: &Plant| {
        let (dx, dz) = ((a.x - b.x) as i64, (a.z - b.z) as i64);
        dx * dx + dz * dz
    };
    // Everything that can be asked about: within seven metres of the new bush,
    // or of one that is. Picked out once, in the table's order.
    let around: Vec<&Plant> = plants
        .iter()
        .filter(|p| p.kind == new.kind && d2(p, new) < 1400 * 1400)
        .collect();
    let near: Vec<&Plant> = around
        .iter()
        .copied()
        .filter(|p| d2(p, new) < 700 * 700)
        .collect();
    let alike = |a: &Plant, b: &Plant| {
        (a.r - b.r).abs() * 20 <= a.r.max(b.r) && (a.h - b.h).abs() * 20 <= a.h.max(b.h)
    };
    if near.iter().any(|p| alike(p, new)) {
        return true;
    }
    // A middle one and its two nearest, on a line through it, spaced alike.
    let in_a_row = |mid: &Plant| {
        let mut by: Vec<&Plant> = around
            .iter()
            .copied()
            .chain([new])
            .filter(|p| {
                p.kind == mid.kind && d2(p, mid) < 700 * 700 && (p.x, p.z) != (mid.x, mid.z)
            })
            .collect();
        by.sort_by_key(|p| d2(p, mid));
        let [a, c, ..] = by[..] else {
            return false;
        };
        let (ax, az) = ((a.x - mid.x) as i64, (a.z - mid.z) as i64);
        let (cx, cz) = ((c.x - mid.x) as i64, (c.z - mid.z) as i64);
        let (la, lc) = (d2(a, mid).isqrt(), d2(c, mid).isqrt());
        let dot = ax * cx + az * cz;
        // The cosine under -0.99, with a little to spare.
        dot < 0 && -dot * 100 >= 98 * la * lc && (la - lc).abs() * 9 <= la.max(lc)
    };
    in_a_row(new) || near.iter().any(|p| in_a_row(p))
}

/// A cheap test off the coarse grids that a kind can be here at all.
fn coarse_ok(gr: &Growth, kind: Kind, x: i32, z: i32) -> bool {
    let f = &gr.f;
    match kind {
        Kind::Reed => (-650..=250).contains(&look(&f.shore, x, z)),
        Kind::Sedge => (0..=1200).contains(&look(&f.shore, x, z)),
        Kind::Tree | Kind::Bush | Kind::Deadwood => z < Z_LAND,
        Kind::Boulder => z < Z_LAND,
        Kind::Scree | Kind::Log => z < Z_LAND,
    }
}

/// A cheap test that a sort can be here at all, before the exact sample.
fn sort_ok(gr: &Growth, sort: Sort, seed: u32, x: i32, z: i32) -> bool {
    if z >= Z_LAND {
        return false;
    }
    match sort {
        BONES => {
            dist(x, z, CARCASS.0, CARCASS.1) < BONE_NEAR
                || (hash(seed, x, z, 3) % 1000) < BONE_FAR_TRY
        }
        _ => look(&gr.f.glow, x, z) >= FERN_FLOOR,
    }
}

/// **A sort's own size and shape**, over what the kind's candidate made.
fn sorted(p: &mut Plant, sort: Sort, s: &Site, a: i32, b: i32) {
    if sort == 0 {
        return;
    }
    let seed = p.kind as u32 + 211;
    p.variant = sort;
    match p.kind {
        // A bone: a hand's length to a ribcage's, lying low.
        Kind::Scree => {
            // Sizes spread wide in both, so that a dense ring has few that are
            // alike (`relax`) and keeps its bones.
            p.r = sized(seed, a, b, 6, 34, 2);
            p.h = 3 + sized(seed, a, b, 0, 11, 1);
        }
        // A fern: a low spreading tuft, never above a knee.
        _ => {
            p.r = sized(seed, a, b, 30, 70, 2);
            p.h = 30 + pick(seed, a, b, 14, 22) + s.glow / 40;
        }
    }
}

/// **Scree where the fall throws it and beside every boulder**: a spill of
/// small stones on the downhill side.
fn bring_scree(gr: &Growth, b: &mut Builder) {
    let n = b.plants.len();
    for i in 0..n {
        let o = b.plants[i];
        if o.kind != Kind::Boulder {
            continue;
        }
        let count = 2 + pick(77, o.x, o.z, 1, 7);
        for k in 0..count {
            let ang = (hash(78, o.x, o.z, k) & 0xFFFF) as i32;
            let reach = o.r + 20 + pick(79, o.x, o.z, k, o.r + 60);
            let (cs, sn) = turn(ang as u16);
            let (x, z) = (o.x + cs * reach / 1000, o.z + sn * reach / 1000);
            let s = site(gr, x, z);
            if s.depth > 30 || density_at(Kind::Scree, &s) == 0 || s.trod > 500 {
                continue;
            }
            let c = candidate(gr, Kind::Scree, &s, o.x / 3 + k * 5, o.z / 3);
            if b.fits(&c) && !blocks_lens(&gr.lens, &c) {
                b.push(c);
            }
        }
    }
}

/// **Fallen wood where trees stand**: a log, or branches, near a trunk in
/// a quarter of the trees.
fn bring_wood(gr: &Growth, b: &mut Builder) {
    let n = b.plants.len();
    for i in 0..n {
        let o = b.plants[i];
        if o.kind != Kind::Tree || pick(81, o.x, o.z, 1, 4) != 0 {
            continue;
        }
        let ang = (hash(82, o.x, o.z, 2) & 0xFFFF) as u16;
        let (cs, sn) = turn(ang);
        let reach = o.r + 150 + pick(83, o.x, o.z, 3, 400);
        let (x, z) = (o.x + cs * reach / 1000, o.z + sn * reach / 1000);
        let s = site(gr, x, z);
        let kind = if pick(84, o.x, o.z, 4, 3) == 0 {
            Kind::Log
        } else {
            Kind::Deadwood
        };
        if s.depth > 5 || s.slope() > 600 || s.trod > 300 {
            continue;
        }
        let mut c = candidate(gr, kind, &s, o.x / 5, o.z / 5);
        c.yaw = ang.wrapping_add(0x4000 + (hash(85, o.x, o.z, 5) & 0x1FFF) as u16);
        if c.hard && (!clear_of(&gr.keep, x, z, c.r) || !firm(gr, &s, c.r)) {
            c.hard = false;
        }
        if c.hard
            && gr
                .props
                .iter()
                .any(|&(px, pz, pr)| dist(x, z, px, pz) < pr + c.r + 150)
        {
            c.hard = false;
        }
        if b.fits(&c) && !blocks_lens(&gr.lens, &c) {
            b.push(c);
        }
    }
}

/// **The lip of every rock of the way down, dressed**: along each outline
/// (but the stretch on the Lip's face, which is the cliff), a stone, a bush or a
/// branch a little way in from the edge, every two metres or so at no fixed
/// spacing, so that no ledge's front is a bare line. Soft, like all of the low
/// growth; off the way's own trodden line.
fn fringe(gr: &Growth, b: &mut Builder) {
    for (ri, rock) in ledge::ROCKS.iter().enumerate() {
        let top = rock.top * 100;
        let n = rock.outline.len();
        for i in 0..n {
            let (x0, z0) = rock.outline[i];
            let (x1, z1) = rock.outline[(i + 1) % n];
            let (x0, z0, x1, z1) = (x0 * 100, z0 * 100, x1 * 100, z1 * 100);
            if z0 <= layout::FACE * 100 + 150 && z1 <= layout::FACE * 100 + 150 {
                continue;
            }
            let len = dist(x0, z0, x1, z1).max(1);
            let steps = (len / 230).max(1);
            for k in 0..steps {
                let (a, c) = (ri as i32 * 1000 + i as i32, k);
                let at = k * 1000 + pick(61, a, c, 1, 800);
                let whole = steps * 1000;
                let (ex, ez) = (
                    x0 + ((x1 - x0) as i64 * at as i64 / whole as i64) as i32,
                    z0 + ((z1 - z0) as i64 * at as i64 / whole as i64) as i32,
                );
                // Inward: the side of the edge that is the rock's top.
                let (nx, nz) = (
                    -((z1 - z0) as i64) * 1000 / len as i64,
                    (x1 - x0) as i64 * 1000 / len as i64,
                );
                let inset = 40 + pick(62, a, c, 2, 110);
                let mut found = None;
                for sign in [1i64, -1] {
                    let (px, pz) = (
                        ex + (sign * nx * inset as i64 / 1000) as i32,
                        ez + (sign * nz * inset as i64 / 1000) as i32,
                    );
                    if terrace_top(px, pz) == Some(top) {
                        found = Some((px, pz));
                        break;
                    }
                }
                let Some((px, pz)) = found else { continue };
                let s = site(gr, px, pz);
                if s.trod > 450 || s.depth > 0 || s.lip || s.beyond {
                    continue;
                }
                let roll = pick(63, a, c, 3, 100);
                let kind = if roll < 42 {
                    Kind::Scree
                } else if roll < 78 {
                    Kind::Bush
                } else if roll < 90 {
                    Kind::Deadwood
                } else {
                    continue;
                };
                let p = candidate(gr, kind, &s, a * 7 + 3, c * 5 + 1);
                if b.fits(&p) && !blocks_lens(&gr.lens, &p) {
                    b.push(p);
                }
            }
        }
    }
}

/// Sedge: round the reeds' beds and along the bank where they thin.
fn sedge(gr: &Growth, b: &mut Builder, in_cover_reeds: &dyn Fn(i32, i32) -> bool) {
    let habit = Habit {
        kind: Kind::Sedge,
        cell: 230,
        tries: 3,
        clump: 1100,
        gaps: 700,
        sort: 0,
    };
    let mut z0 = 2600 - 2600 % habit.cell;
    let mut cz = 0;
    while z0 < Z_END - 100 {
        let mut x0 = X0 - X0 % habit.cell;
        let mut cx = 0;
        while x0 < -X0 {
            for t in 0..habit.tries {
                // 229: the seed that round 9's land and course together
                // (2026-12-20) left with no three sedges in a row
                // (`tests/growth.rs`; 228 after the land alone, 227 after the
                // hill's growth): the plants they moved shift the order the
                // table relaxes in.
                let seed = 229;
                let (x, z) = (
                    x0 + pick(seed, cx, cz, t * 2, habit.cell),
                    z0 + pick(seed, cx, cz, t * 2 + 1, habit.cell),
                );
                if cell_of(x, z).is_none() || !coarse_ok(gr, Kind::Sedge, x, z) {
                    continue;
                }
                let s = site(gr, x, z);
                let d = density_at(Kind::Sedge, &s);
                if d == 0 || in_cover_reeds(x, z) {
                    continue;
                }
                // Round 9: the crossing's land bridges are edge all round,
                // and a tussock to every metre of it would be a third more
                // plants to draw from the wake spot: one try in three stands.
                if on_the_crossing(x, z) && (cx * 7 + t) % 3 != 0 {
                    continue;
                }
                let n = noise(seed + 3, x, z, habit.clump);
                let k = 1000 - habit.gaps + habit.gaps * n / 1000;
                if pick(seed, cx, cz, 40 + t, 1000) >= d * k / 1000 {
                    continue;
                }
                let mut c = candidate(gr, Kind::Sedge, &s, cx * 7 + t, cz);
                // In the lens a tussock is kept to a knee, not taken out.
                if blocks_lens(&gr.lens, &c) {
                    c.h = c.h.min(KNEE - 5);
                }
                if b.fits(&c) {
                    b.push(c);
                }
            }
            x0 += habit.cell;
            cx += 1;
        }
        z0 += habit.cell;
        cz += 1;
    }
}

/// **Is a point on the crossing's land** (a box round the neck's bar and the
/// lake's bridges, map centimetres): where the sedge is thinned.
fn on_the_crossing(x: i32, z: i32) -> bool {
    (-4000..=13500).contains(&x) && (14000..=55500).contains(&z)
}

/// `(cos, sin)` of a 16-bit turn, in thousandths (0 along `+x`, a quarter
/// turn along `+z`).
fn turn(t: u16) -> (i32, i32) {
    let d = crate::math::V3::from_turns(Fx::ratio(t as i32, 65536));
    (
        ((d.x.raw() as i64 * 1000) >> 16) as i32,
        ((d.z.raw() as i64 * 1000) >> 16) as i32,
    )
}

/// **Make the table honest** after it is laid: no two neighbours of one kind
/// alike in size, and no three of a kind in a line at an even spacing -- a
/// row. A neighbour alike is made smaller; a row loses its middle one (a
/// hard one is set aside, a soft one dropped).
fn relax(plants: &mut Vec<Plant>) {
    const SIDE: i32 = 600;
    // The cells are a dense array, one grid for each kind, counted into place
    // (no map, no allocation per question).
    let (mut c_lo, mut c_hi, mut r_lo, mut r_hi) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for p in plants.iter() {
        let (c, r) = (p.x.div_euclid(SIDE), p.z.div_euclid(SIDE));
        c_lo = c_lo.min(c);
        c_hi = c_hi.max(c);
        r_lo = r_lo.min(r);
        r_hi = r_hi.max(r);
    }
    let (ncols, nrows) = (
        (c_hi - c_lo + 1).max(1) as usize,
        (r_hi - r_lo + 1).max(1) as usize,
    );
    let per_kind = ncols * nrows;
    let kinds = 8usize;
    let mut start: Vec<u32> = Vec::new();
    let mut fill: Vec<u32> = Vec::new();
    let mut members: Vec<u32> = Vec::new();
    let mut ns: Vec<usize> = Vec::new();
    // Whether anything within reach of a plant has changed since it was last
    // looked at. One with nothing changed would be answered as before.
    let mut stale = vec![true; plants.len()];
    for round in 0..24 {
        let cell_of_plant = |p: &Plant| -> usize {
            (p.kind as usize * nrows + (p.z.div_euclid(SIDE) - r_lo) as usize) * ncols
                + (p.x.div_euclid(SIDE) - c_lo) as usize
        };
        start.clear();
        start.resize(per_kind * kinds + 1, 0);
        for p in plants.iter() {
            start[cell_of_plant(p) + 1] += 1;
        }
        for i in 0..start.len() - 1 {
            start[i + 1] += start[i];
        }
        fill.clear();
        fill.extend_from_slice(&start[..start.len() - 1]);
        members.clear();
        members.resize(plants.len(), 0);
        for (i, p) in plants.iter().enumerate() {
            let c = cell_of_plant(p);
            members[fill[c] as usize] = i as u32;
            fill[c] += 1;
        }
        let pos: Vec<(i32, i32, Kind)> = plants.iter().map(|p| (p.x, p.z, p.kind)).collect();
        // Everything of the kind within the cells round it, in no order (what
        // is asked of them does not depend on one).
        let near = |i: usize, reach: i32, out: &mut Vec<usize>| {
            let (px, pz, kind) = pos[i];
            let k = reach / SIDE + 1;
            out.clear();
            let (pc, pr) = (px.div_euclid(SIDE) - c_lo, pz.div_euclid(SIDE) - r_lo);
            for dz in -k..=k {
                let r = pr + dz;
                if r < 0 || r >= nrows as i32 {
                    continue;
                }
                for dx in -k..=k {
                    let c = pc + dx;
                    if c < 0 || c >= ncols as i32 {
                        continue;
                    }
                    let cell = (kind as usize * nrows + r as usize) * ncols + c as usize;
                    for &j in &members[start[cell] as usize..start[cell + 1] as usize] {
                        if j as usize != i {
                            out.push(j as usize);
                        }
                    }
                }
            }
        };
        let mut drop: Vec<usize> = Vec::new();
        for i in 0..plants.len() {
            if !std::mem::take(&mut stale[i]) {
                continue;
            }
            let p = plants[i];
            near(i, 700, &mut ns);
            // Alike: within a twentieth either way in both radius and height.
            // Its height is made another, by a tenth or more either way and
            // never so as to be alike again to a neighbour settled before it
            // (in order, so what is settled stays so).
            if ns.iter().any(|&j| j < i && alike(&p, &plants[j])) {
                let mut found = None;
                for t in 0..14 {
                    let up = (hash(91, p.x, p.z, round * 16 + t) & 1) == 0;
                    let by = 110 + 6 * t + (hash(92, p.x, p.z, t) % 8) as i32;
                    let mut cand = if up { p.h * by / 100 } else { p.h * 100 / by };
                    if p.kind == Kind::Log && p.hard {
                        cand = cand.max(55);
                    }
                    cand = cand.max(8);
                    let probe = Plant { h: cand, ..p };
                    if cand != p.h && !ns.iter().any(|&j| j < i && alike(&probe, &plants[j])) {
                        found = Some(cand);
                        break;
                    }
                }
                match found {
                    Some(h) => {
                        plants[i].h = h;
                        for &j in &ns {
                            stale[j] = true;
                        }
                    }
                    None => drop.push(i),
                }
            }
            // A row: the two nearest are on a line through it and spaced alike.
            let mut by: Vec<(i64, usize)> = ns
                .iter()
                .filter_map(|&j| {
                    let (dx, dz) = ((p.x - plants[j].x) as i64, (p.z - plants[j].z) as i64);
                    let d2 = dx * dx + dz * dz;
                    (d2 < 700 * 700).then_some((d2, j))
                })
                .collect();
            by.sort_unstable();
            if by.len() >= 2 && in_a_row(&p, &plants[by[0].1], &plants[by[1].1]) {
                drop.push(i);
            }
        }
        if drop.is_empty() {
            break;
        }
        drop.sort_unstable();
        drop.dedup();
        for &i in &drop {
            near(i, 700, &mut ns);
            for &j in &ns {
                stale[j] = true;
            }
        }
        for &i in drop.iter().rev() {
            plants.remove(i);
            stale.remove(i);
        }
    }
}

/// Two of a kind alike in size: radius and height each within a twentieth.
pub fn alike(a: &Plant, b: &Plant) -> bool {
    a.kind == b.kind
        && (a.r - b.r).abs() * 20 <= a.r.max(b.r)
        && (a.h - b.h).abs() * 20 <= a.h.max(b.h)
}

/// Are three of a kind in a row: `b` between its two nearest, on a line
/// within about eight degrees, at spacings within a tenth of each other?
pub fn in_a_row(b: &Plant, a: &Plant, c: &Plant) -> bool {
    // Keep squared distances through selection and comparison. Rounding
    // to whole centimetres or thousandths of a cosine hides close rows.
    let (ax, az) = (i128::from(a.x - b.x), i128::from(a.z - b.z));
    let (cx, cz) = (i128::from(c.x - b.x), i128::from(c.z - b.z));
    let (la, lc) = (ax * ax + az * az, cx * cx + cz * cz);
    let dot = ax * cx + az * cz;
    let straight = dot < 0 && dot * dot * 10000 > 9801 * la * lc;
    let even = 100 * la.min(lc) >= 81 * la.max(lc);
    straight && even
}

/// After the table is made: the lee and the stone the big things make.
fn splat(gr: &mut Growth) {
    let mut lee_add: Vec<(i32, i32, i32, i32)> = Vec::new();
    for p in &gr.plants {
        match p.kind {
            Kind::Boulder => lee_add.push((p.x, p.z, p.r * 2 + 150, 800)),
            Kind::Tree => lee_add.push((p.x, p.z, p.r * 6 + 300, 450)),
            Kind::Log if p.hard => lee_add.push((p.x, p.z, p.r + 100, 500)),
            _ => {}
        }
    }
    for &(x, z, reach, v) in &lee_add {
        let (Some((c0, r0)), k) = (cell_of(x, z), reach / CELL + 1) else {
            continue;
        };
        for dr in -k..=k {
            for dc in -k..=k {
                let (c, r) = (c0 as i32 + dc, r0 as i32 + dr);
                if c < 0 || r < 0 || c as usize >= NX || r as usize >= NZ {
                    continue;
                }
                let (cx, cz) = centre(c as usize, r as usize);
                let d = dist(x, z, cx, cz);
                if d < reach {
                    let a = v * (reach - d) / reach;
                    let i = idx(c as usize, r as usize);
                    gr.f.lee[i] = gr.f.lee[i].max(a);
                }
            }
        }
    }
    for p in &gr.plants {
        // Bones lie on the ground; they are not stone to make it rock.
        if !matches!(p.kind, Kind::Boulder | Kind::Scree) || p.variant == BONES {
            continue;
        }
        let reach = p.r * 13 / 10 + 80;
        let Some((c0, r0)) = cell_of(p.x, p.z) else {
            continue;
        };
        let k = reach / CELL + 1;
        for dr in -k..=k {
            for dc in -k..=k {
                let (c, r) = (c0 as i32 + dc, r0 as i32 + dr);
                if c < 0 || r < 0 || c as usize >= NX || r as usize >= NZ {
                    continue;
                }
                let (cx, cz) = centre(c as usize, r as usize);
                if dist(p.x, p.z, cx, cz) < reach {
                    let i = idx(c as usize, r as usize);
                    gr.f.rock[i] =
                        gr.f.rock[i].max(if p.kind == Kind::Boulder { 1000 } else { 650 });
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the table

/// **Everything there is to draw**: [`table`], and what the Shelf grows on the
/// lid (`crate::shelf::open`), which no rule of the table's is asked of.
pub fn drawn() -> &'static [Plant] {
    static DRAWN: OnceLock<Vec<Plant>> = OnceLock::new();
    crate::lazy::table(&DRAWN, || {
        let mut out = table().to_vec();
        out.extend(crate::shelf::open::plants());
        out
    })
}

/// **The table**: every plant on the ground, deterministic, built once.
pub fn table() -> &'static [Plant] {
    &g().plants
}

/// **The collision**: a solid for each entry a body can hide behind or stand
/// on -- a tree's trunk up to its bole, a boulder's round layers, a big log --
/// at the surface it stands on. Nothing else is solid.
pub fn solids() -> Vec<Solid> {
    let mut out = Vec::new();
    for p in table().iter().filter(|p| p.hard) {
        out.extend(solids_of(p));
    }
    out
}

/// The solids of one hard entry.
pub fn solids_of(p: &Plant) -> Vec<Solid> {
    let ground = cm(p.y);
    match p.kind {
        Kind::Tree => {
            let bole = (p.h * 4 / 10).clamp(350, 800);
            vec![Solid::round(
                cm(p.x),
                cm(p.z),
                ground.sub(cm(30)),
                ground.add(cm(bole)),
                cm(p.r * 115 / 100),
                cm((p.r * 7 / 10).max(20)),
                Material::Wood,
            )]
        }
        Kind::Boulder => cover::boulder_on(ground, p.x, p.z, p.r, p.h, p.sink),
        Kind::Log => vec![Solid::turned(
            cm(p.x),
            cm(p.z),
            ground.sub(cm(p.h / 4)),
            ground.add(cm(p.h)),
            cm(p.r),
            cm(p.h / 2),
            Fx::ratio(p.yaw as i32, 65536),
            Material::Wood,
        )],
        _ => Vec::new(),
    }
}
