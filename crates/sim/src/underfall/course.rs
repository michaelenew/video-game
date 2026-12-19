//! **The way up the fall: a jump course, built by a rule** (the owner,
//! 2026-12-19, "Up, and just out of reach"; `docs/world/underfall-sections.md`,
//! `docs/world/backlog.md` items 5 and 6; the build and its faults are in
//! `docs/world/course8/README.md`).
//!
//! **Planned reason**: the earth under the roof is *magicked* stone, strongest
//! where the water cuts it (backlog 6, magic like magnetism): the
//! stones *grew* up the fall and nobody built them. So nothing here is a stair,
//! a ladder or a box: every piece is a round or a turned shape (`Shape::Round`,
//! `Shape::Turned`), of its own size, its own height and its own lean, and the
//! way up is what they happen to allow.
//!
//! **One main line and bonus branches** (the owner's correction, 2026-12-19:
//! the Novice escapes). The pit has one exit and this is it:
//!
//! 1. **The foot** ([`Tier::Foot`]): stalagmites and boulders of every size
//!    clustered round the base of the fall in a braided spiral (many ways), from
//!    the lake's bed to a lookout [`LOOKOUT_TOP`] over the lake, the first
//!    resting place.
//! 2. **The line** ([`Tier::Line`], [`Course::line`]): from the lookout a
//!    winding climb round an axis in the pit, hung boulders, boards of root and
//!    a wide resting slab every [`REST_EVERY`] stones, to the lid 190 m over the
//!    lake and one hop out onto it ([`Course::exit`]), past the notch's west
//!    shoulder. **Every hop of the foot and the line is Novice tier**: a rise of
//!    at most [`TIER_RISE`], a run of at most [`TIER_RUN`] (75 % of what the
//!    Novice lands), a stand [`STAND`] across or more. The Novice makes all of
//!    it, and every mover.
//! 3. **Bonus branches** ([`Course::branches`]) leave the line and never gate
//!    it, each to a ledge with a lit crystal and its dark twin (and a marked
//!    cache) at its top: **the root climb** ([`Tier::Roots`]) and **the floating
//!    stones** ([`Tier::Floats`], still ones and **bobbing** ones, a `sim::drift`
//!    of [`BOB_TRAVEL`] over [`BOB_GO`] frames, in light and dark pairs half a
//!    cycle apart, [`PAIR_PHASE`]) at the out-of-reach rule, [`REACH_RISE`] over
//!    the last across [`REACH_RUN`]: the Novice fails them, the Dual mage's
//!    spring makes them; and **the bare stones** ([`Tier::Lip`]),
//!    [`ABSURD_RISE`] apart, that no jump of any class makes.
//!
//! The lid's own lit crystal and dark twin ([`lip_crystals`]) stand on the
//! notch's shoulders, seen from the Lip.
//!
//! **Level data, no I/O, nothing in the snapshot**: every number is a knob in
//! centimetres, the table is made by the integer rule below, and
//! `tests/underfall_course.rs` walks it. The foot's routes are found by
//! construction and *checked* against the paper rule here
//! ([`Course::paper_faults`]) and against the real body there.

use crate::arena::{Material, Solid};
use crate::drift::Drift;
use crate::fixed::Fx;
use crate::math::V3;

// ---------------------------------------------------------------------------
// The knobs: level data, in centimetres and frames
// ---------------------------------------------------------------------------

/// The lake's bed under the fall, `y` (the spray's floor).
pub const BED: i32 = -300;
/// How far down a stone goes: a metre and a half under the bed, which is flat
/// under the whole foot (the deep water, 3 m), so it never hangs and the part
/// the renderer draws is the part that stands out of the lake.
const FOOT: i32 = BED - 150;

/// **The Novice tier**: the most one stand may rise over the one before, and
/// the widest run between them, edge to edge (75 % and 74 % of what the
/// Novice lands: `tests/underfall_reach.rs`).
pub const TIER_RISE: i32 = 300;
pub const TIER_RUN: i32 = 450;
/// The least a stand is across (a body and room to land and turn).
pub const STAND: i32 = 300;
/// The foot's three arms: how many; the fewest steps and the most an arm
/// takes from the bed to the lookout (the rises are shared out by a hash, each
/// an eighth to a seventh less than the knob).
pub const ARMS: usize = 1;
pub const FOOT_STEPS: (usize, usize) = (10, 12);
/// The lookout: a stand this wide each way, its top over the lake's surface.
pub const LOOKOUT: i32 = 640;
pub const LOOKOUT_TOP: i32 = 2400;
/// **Out of reach**: the rise from one stand to the next and the least run
/// between them, edge to edge (122 % of the Novice's best catch, 82 % of the
/// Dual mage's with her spring).
pub const REACH_RISE: i32 = 760;
pub const REACH_RUN: i32 = 300;
/// How much run a mover may be asked to cross past the least.
pub const REACH_RUN_MORE: i32 = 140;
/// **The absurd**: a rise no jump of any class makes.
pub const ABSURD_RISE: i32 = 1400;
/// A bobbing stone's travel, its go and its wait, stay and back, in frames;
/// the second of a pair is this many frames on from the first (half a cycle).
pub const BOB_TRAVEL: i32 = 150;
pub const BOB_GO: u16 = 90;
pub const BOB_WAIT: u16 = 90;
pub const PAIR_PHASE: u16 = (BOB_WAIT + BOB_GO) as u16;
/// **The main line**: the helix it climbs round (its axis and radius), the
/// rise of a hop (least, and the spread), a resting place every so many
/// stones (a slab this much to a side, half), the share of roots, where it
/// begins to head for the exit, and the exit itself: the lid's top, a pad
/// this far to a side, in the lid's rock past the notch's west shoulder.
pub const AXIS: (i32, i32) = (350, 56200);
pub const LINE_R: i32 = 1000;
pub const LINE_RISE: (i32, i32) = (170, 110);
pub const REST_EVERY: usize = 9;
pub const REST_HALF: i32 = 300;
pub const ROOT_PCT: i32 = 20;
pub const FINISH_FROM: i32 = 17900;
pub const EXIT_AT: (i32, i32) = (-2400, 57400);
pub const EXIT_HALF: i32 = 220;
/// The branches' stones: how many of each kind in a branch (roots, then the
/// floating levels' pattern, then the bare ones) and where each leaves the
/// line: the first stand of the line at least this high.
pub const BRANCH_ROOTS: usize = 4;
pub const BRANCH_FLOATS: [bool; 4] = [false, true, false, true];
pub const BRANCH_BARE: usize = 3;
pub const BRANCH_FROM: [i32; 3] = [3600, 7400, 12200];
/// The helix the floating and bare stones climb: how far the heading turns
/// each level (thousandths of a turn).
pub const HELIX_TURN: i32 = 130;
/// A floating level: `true` where it is a bobbing pair.

/// **Where it stands**: the lookout's middle. The foot's arms wind round it:
/// each from where it starts (a bearing round the lookout, thousandths of a
/// turn from `+x` with `+z` a quarter, and a distance) through [`SWEEP`] of a
/// turn the way the bearing grows, in to [`ARM_END`] from the lookout.
pub const CENTRE: (i32, i32) = (350, 55200);
pub const ARM_FROM: [(i32, i32); ARMS] = [(694, 3000)];
pub const SWEEP: i32 = 1000;
pub const ARM_END: i32 = 900;
/// How many of the arm's stones, in a hundred, have a sibling in the lane
/// outside it, and how many of its last stones have none (the lookout's own).
pub const BRAID_PCT: i32 = 85;
pub const BRAID_SKIP: usize = 2;
/// A stand's top radius, the least and the spread (a 3.2 m to 8 m stand).
pub const R_LEAST: i32 = 175;
pub const R_SPREAD: i32 = 225;
/// A gap's least and spread, on the foot (so none is alike), at most
/// [`TIER_RUN`].
pub const GAP_LEAST: i32 = 230;
pub const GAP_SPREAD: i32 = 190;
/// Fewest and most of the loose boulders and spires of the foot.
pub const LOOSE: usize = 26;
/// How near a stand's side is to another's top: nothing is put closer.
pub const CLEAR: i32 = 250;
/// The part of the fall's water the stones keep out of (`spray::WATER`'s
/// edge, `z`).
pub const WATER_Z: i32 = 58600;
/// How far the foot reaches from its middle, which the spray's field keeps
/// out of ([`footprint`]).
pub const FOOT_REACH: i32 = 3900;

/// The roots' lane: `x` from and to, `z` from and to.
pub const ROOT_LANE: ((i32, i32), (i32, i32)) = ((400, 3300), (54400, 57600));
/// A root's half length, the least and the spread; its half width.
pub const ROOT_HALF: (i32, i32) = (520, 220);
pub const ROOT_WIDE: (i32, i32) = (170, 70);
/// A root's thickness.
pub const ROOT_THICK: i32 = 130;
/// A floating stone's top radius, least and spread, and how deep it hangs.
pub const FLOAT_R: (i32, i32) = (190, 160);
pub const FLOAT_DEEP: (i32, i32) = (260, 160);
/// The lane the floating stones and the bare ones climb: the notch's mouth.
pub const NOTCH_LANE: ((i32, i32), (i32, i32)) = ((-2800, 2600), (55400, 58100));
/// The lid's top over the notch, and where the lit crystal and its twin stand
/// on it: the notch's two shoulders.
pub const LID_TOP: i32 = 19000;
pub const SHOULDERS: [(i32, i32); 2] = [(-2150, 58200), (2150, 58200)];
pub const CRYSTAL_BASE: i32 = 300;
pub const CRYSTAL_TALL: i32 = 3600;

// ---------------------------------------------------------------------------
// What a stand is
// ---------------------------------------------------------------------------

/// Which tier a stand is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Foot,
    /// **The main line**: from the lookout to the lid, every hop Novice tier.
    Line,
    Roots,
    Floats,
    Lip,
}

/// What it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// Tall and narrow, from the bed.
    Spire,
    /// Low and broad, from the bed.
    Boulder,
    /// The lookout slab.
    Lookout,
    /// The pillar under the lookout.
    Pillar,
    /// A root: a turned board of wood in the air.
    Root,
    /// A stone hung in the air.
    Float,
    /// A bare stone of the lip.
    Bare,
    /// A resting place: a wide slab hung in the air.
    Rest,
    /// The place the line ends: the lid's top by the notch (it is the lid's
    /// own, no solid of the course).
    Exit,
}

/// The outline of a stand's top: a disc, or a turned slab (thousandths of a
/// turn from `+x`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Disc { r: i32 },
    Slab { half: i32, wide: i32, yaw: i32 },
}

/// A bobbing stone's clock: it is a drift, at this phase of its cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bob {
    pub phase: u16,
}

/// **One stone of the course**, at its *lowest* place if it bobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stand {
    pub at: (i32, i32),
    pub top: i32,
    pub form: Form,
    pub tier: Tier,
    pub sort: Sort,
    /// How far it widens going down, per mille per centimetre (a grounded
    /// stone), or how deep it hangs (a floating one, centimetres).
    pub spread: i32,
    pub bob: Option<Bob>,
}

impl Stand {
    /// Its top's outline as a polygon, centimetres.
    pub fn poly(&self) -> Vec<(i64, i64)> {
        match self.form {
            Form::Disc { r } => ring(self.at, r),
            Form::Slab { half, wide, yaw } => slab(self.at, half, wide, yaw),
        }
    }

    /// Its radius at height `y`: its top's for a slab, the flare's for a
    /// grounded stone, and a hung stone's (a dome widening up).
    pub fn radius_at(&self, y: i32) -> i32 {
        match self.form {
            Form::Slab { half, wide, .. } => half.max(wide),
            Form::Disc { r } => match self.sort {
                Sort::Float | Sort::Bare => r,
                _ => r + (self.top - y).max(0) * self.spread / 1000,
            },
        }
    }

    /// Its solid, in map centimetres.
    pub fn solid(&self) -> Solid {
        let c = |v: i32| crate::arena::cm(v);
        match (self.form, self.sort) {
            (Form::Disc { r }, Sort::Float | Sort::Bare) => {
                let deep = self.spread;
                Solid::round(
                    c(self.at.0),
                    c(self.at.1),
                    c(self.top - deep),
                    c(self.top),
                    c(r * 55 / 100),
                    c(r),
                    Material::Rock,
                )
            }
            (Form::Disc { r }, _) => Solid::round(
                c(self.at.0),
                c(self.at.1),
                c(FOOT),
                c(self.top),
                c(r + (self.top - FOOT) * self.spread / 1000),
                c(r),
                Material::Rock,
            ),
            (Form::Slab { half, wide, yaw }, sort) => {
                let (low, material) = match sort {
                    Sort::Root => (self.top - ROOT_THICK, Material::Wood),
                    _ => (self.top - 300, Material::Rock),
                };
                Solid::turned(
                    c(self.at.0),
                    c(self.at.1),
                    c(low),
                    c(self.top),
                    c(half),
                    c(wide),
                    Fx::ratio(yaw, 1000),
                    material,
                )
            }
        }
    }

    /// The bobbing stone as a drift (travel up from its low place).
    pub fn drift(&self) -> Option<Drift> {
        let bob = self.bob?;
        Some(Drift {
            solid: self.solid(),
            travel: V3::new(Fx::ZERO, crate::arena::cm(BOB_TRAVEL), Fx::ZERO),
            wait: BOB_WAIT,
            go: BOB_GO,
            stay: BOB_WAIT,
            back: BOB_GO,
            phase: bob.phase,
        })
    }

    /// Its underside: the bed's far depth for a grounded stone.
    pub fn bottom(&self) -> i32 {
        match self.sort {
            Sort::Float | Sort::Bare => self.top - self.spread,
            Sort::Exit | Sort::Rest => self.top - 300,
            Sort::Root => self.top - ROOT_THICK,
            Sort::Lookout => self.top - 300,
            _ => FOOT,
        }
    }

    /// Its top at its highest.
    pub fn high(&self) -> i32 {
        self.top + if self.bob.is_some() { BOB_TRAVEL } else { 0 }
    }
}

/// **A way up the course**: stands by index, bottom to top.
#[derive(Clone, Debug)]
pub struct Route {
    pub name: &'static str,
    pub stands: Vec<usize>,
}

/// What stands at a marked spot, for the Systems lead to fill (the course
/// adds no item itself).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Where a small cache is to lie, on the lookout.
    Cache,
    /// The lit crystal on the lookout and its dark twin.
    Lit,
    Dark,
}

/// A marked spot: `x`, `y`, `z` in centimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub spot: Spot,
    pub at: (i32, i32, i32),
}

/// **A bonus branch**: a side climb off the main line at the out-of-reach
/// rule (or the absurd), level by level (one stand, or a bobbing pair), to a
/// ledge with something to see at its top.
#[derive(Clone, Debug)]
pub struct Branch {
    pub name: &'static str,
    /// The stand of the main line it leaves from.
    pub from: usize,
    pub levels: Vec<Vec<usize>>,
}

/// **The whole course**.
#[derive(Clone, Debug)]
pub struct Course {
    pub stands: Vec<Stand>,
    /// The foot's arms, each from a first stand off the bed to the lookout.
    pub arms: Vec<Route>,
    pub lookout: usize,
    /// **The main line**: from the lookout (not in it) up to the last stone
    /// before the lid, every hop Novice tier.
    pub line: Vec<usize>,
    /// The place the line comes out: the lid's top beside the notch.
    pub exit: Stand,
    pub branches: Vec<Branch>,
    pub marks: Vec<Mark>,
}

// ---------------------------------------------------------------------------
// Integer geometry: polygons and their gaps
// ---------------------------------------------------------------------------

type P = (i64, i64);

fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A value in `0..n`.
fn pick(seed: u32, k: u32, n: i32) -> i32 {
    (mix(seed, k) % n.max(1) as u32) as i32
}

/// `cos`, `sin` of a bearing (thousandths of a turn), scaled to `r`.
fn along(bearing: i32, r: i32) -> (i32, i32) {
    let d = V3::from_turns(Fx::ratio(bearing.rem_euclid(1000), 1000));
    (
        ((d.x.raw() as i64 * r as i64) >> 16) as i32,
        ((d.z.raw() as i64 * r as i64) >> 16) as i32,
    )
}

fn ring(at: (i32, i32), r: i32) -> Vec<P> {
    (0..32)
        .map(|k| {
            let (x, z) = along(k * 1000 / 32, r);
            ((at.0 + x) as i64, (at.1 + z) as i64)
        })
        .collect()
}

fn slab(at: (i32, i32), half: i32, wide: i32, yaw: i32) -> Vec<P> {
    let (lx, lz) = along(yaw, half);
    let (wx, wz) = along(yaw + 250, wide);
    [(1, 1), (1, -1), (-1, -1), (-1, 1)]
        .iter()
        .map(|&(a, b)| {
            (
                (at.0 + a * lx + b * wx) as i64,
                (at.1 + a * lz + b * wz) as i64,
            )
        })
        .collect()
}

/// The squared distance from `p` to the segment `a b`.
fn point_seg2(p: P, a: P, b: P) -> i128 {
    let (abx, abz) = ((b.0 - a.0) as i128, (b.1 - a.1) as i128);
    let (apx, apz) = ((p.0 - a.0) as i128, (p.1 - a.1) as i128);
    let len2 = abx * abx + abz * abz;
    let dot = apx * abx + apz * abz;
    let ap2 = apx * apx + apz * apz;
    if len2 == 0 || dot <= 0 {
        ap2
    } else if dot >= len2 {
        let (bpx, bpz) = ((p.0 - b.0) as i128, (p.1 - b.1) as i128);
        bpx * bpx + bpz * bpz
    } else {
        (ap2 * len2 - dot * dot) / len2
    }
}

fn inside(poly: &[P], p: P) -> bool {
    let n = poly.len();
    let mut sign = 0i128;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let cross =
            (b.0 - a.0) as i128 * (p.1 - a.1) as i128 - (b.1 - a.1) as i128 * (p.0 - a.0) as i128;
        if cross != 0 {
            if sign != 0 && (cross > 0) != (sign > 0) {
                return false;
            }
            sign = cross;
        }
    }
    true
}

/// **How far apart two outlines are**, edge to edge, centimetres; negative
/// where they overlap.
pub fn gap(a: &[P], b: &[P]) -> i32 {
    if inside(a, b[0]) || inside(b, a[0]) {
        return -1;
    }
    let mut best = i128::MAX;
    for (p, q) in [(a, b), (b, a)] {
        for &v in p {
            for i in 0..q.len() {
                best = best.min(point_seg2(v, q[i], q[(i + 1) % q.len()]));
            }
        }
    }
    (best as u128).isqrt() as i32
}

// ---------------------------------------------------------------------------
// The rule
// ---------------------------------------------------------------------------

/// A stand's form from a hash: a disc of a size nobody else is.
fn disc(seed: u32, k: u32) -> Form {
    Form::Disc {
        r: R_LEAST + pick(seed, k, R_SPREAD),
    }
}

/// Is a new stand clear of every one made? Each pair is judged at the lower
/// one's top: its outline there against the other's side there, [`CLEAR`]
/// apart at the least. A stand off the bed stands over the others' feet, so a
/// hung one is judged in the plan alone.
fn clear_of(c: &Stand, made: &[Stand], skip: &[usize]) -> bool {
    made.iter().enumerate().all(|(i, o)| {
        if skip.contains(&i) {
            return true;
        }
        // Stones one over the other are not in each other's way: a hung
        // one's underside a body's height over the other's top.
        if c.bottom() >= o.high() + 200 || o.bottom() >= c.high() + 200 {
            return true;
        }
        let y = c.top.min(o.top);
        gap(&grow(c, y), &grow(o, y)) >= CLEAR
    })
}

/// A stand's outline as it is at height `y` (a flared stone is wider down).
fn grow(s: &Stand, y: i32) -> Vec<P> {
    match s.form {
        Form::Disc { .. } => ring(s.at, s.radius_at(y)),
        _ => s.poly(),
    }
}

/// Put a stand of `form` so that its outline is `target` from `from`'s, on the
/// line from `from`'s middle at `bearing`: the nearest place that far.
fn place(from: &Stand, bearing: i32, form: Form, target: i32) -> (i32, i32) {
    let at = |d: i32| {
        let (x, z) = along(bearing, d);
        (from.at.0 + x, from.at.1 + z)
    };
    let shape = |c: (i32, i32)| match form {
        Form::Disc { r } => ring(c, r),
        Form::Slab { half, wide, yaw } => slab(c, half, wide, yaw),
    };
    let fp = from.poly();
    let (mut lo, mut hi) = (0, 4000);
    for _ in 0..16 {
        let mid = (lo + hi) / 2;
        let g = gap(&fp, &shape(at(mid)));
        if g < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(hi)
}

/// The share of a total each of `n` steps takes, by hash: `n` rises that add
/// to `total`, each between 55 and 100 parts of the same ceiling.
fn rises(seed: u32, n: usize, total: i32) -> Vec<i32> {
    let w: Vec<i32> = (0..n).map(|k| 55 + pick(seed, k as u32, 46)).collect();
    let sum: i32 = w.iter().sum();
    let mut out: Vec<i32> = w.iter().map(|w| total * w / sum).collect();
    let used: i32 = out.iter().sum();
    out[n - 1] += total - used;
    out
}

/// Where arm `arm` is at `s` (0 to 10000 along it): a bearing that grows and
/// a distance that falls, linearly, round the lookout.
fn on_arm(arm: usize, s: i32) -> (i32, i32) {
    let (bearing, far) = ARM_FROM[arm];
    let b = bearing + SWEEP * s / 10000;
    let d = far + (ARM_END - far) * s / 10000;
    let (x, z) = along(b, d);
    (CENTRE.0 + x, CENTRE.1 + z)
}

fn dist(a: (i32, i32), b: (i32, i32)) -> i32 {
    (((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2)).isqrt() as i32
}

/// Rises that add to `total` over `n` steps, none over [`TIER_RISE`] less a
/// hand's margin, each its own.
fn rises_capped(seed: u32, n: usize, total: i32) -> Vec<i32> {
    let cap = TIER_RISE - 8;
    let mut r = rises(seed, n, total);
    for _ in 0..8 {
        let mut over = 0;
        for v in r.iter_mut() {
            if *v > cap {
                over += *v - cap;
                *v = cap;
            }
        }
        if over == 0 {
            break;
        }
        let room: Vec<usize> = (0..n).filter(|&i| r[i] < cap - 40).collect();
        if room.is_empty() {
            break;
        }
        let each = over / room.len() as i32 + 1;
        for i in room {
            r[i] = (r[i] + each).min(cap);
        }
    }
    r
}

/// **The foot's arms**, and the lookout they climb to.
fn foot(stands: &mut Vec<Stand>) -> (Vec<Route>, usize) {
    // The lookout first: a slab over a pillar, in the middle of the arms.
    let pillar = Stand {
        at: CENTRE,
        top: LOOKOUT_TOP - 300,
        form: Form::Disc { r: 380 },
        tier: Tier::Foot,
        sort: Sort::Pillar,
        spread: 90,
        bob: None,
    };
    let lookout = Stand {
        at: CENTRE,
        top: LOOKOUT_TOP,
        form: Form::Slab {
            half: LOOKOUT / 2,
            wide: LOOKOUT / 2,
            yaw: 80,
        },
        tier: Tier::Foot,
        sort: Sort::Lookout,
        spread: 0,
        bob: None,
    };
    stands.push(pillar);
    stands.push(lookout);
    let look = stands.len() - 1;
    let mut arms = Vec::new();
    for arm in 0..ARMS {
        let seed = 0xA400 + arm as u32 * 31;
        // The stones of the arm, bottom to top, by where they stand on it:
        // each as far on as its own size and a gap of its own put it.
        let mut at: Vec<((i32, i32), Form, i32)> = Vec::new();
        // Laid from the lookout outward, so the last stone is where the hop
        // onto the lookout wants it and the arm ends wherever it ends.
        let mut s = 10000;
        let mut k = 0u32;
        loop {
            let form = disc(seed, 100 + k);
            let spread = 40 + pick(seed, 200 + k, 70);
            let mut spot = on_arm(arm, s);
            if let Some(&(pa, pf, _)) = at.last() {
                let (r_prev, r_this) = match (pf, form) {
                    (Form::Disc { r: a }, Form::Disc { r: b }) => (a, b),
                    _ => (0, 0),
                };
                let g = GAP_LEAST + pick(seed, 300 + k, GAP_SPREAD);
                let want = r_prev + r_this + g;
                let mut t = s;
                while t > 0 && dist(on_arm(arm, t), pa) < want {
                    t -= 20;
                }
                s = t.max(0);
                spot = on_arm(arm, s);
            }
            at.push((spot, form, spread));
            k += 1;
            if s <= 0 || k > 24 {
                break;
            }
        }
        at.reverse();
        let n = at.len() + 1;
        let rise = rises_capped(seed, n, LOOKOUT_TOP - BED);
        let mut top = BED;
        let mut route = Vec::new();
        for (j, ((p, form, spread), r)) in at.iter().zip(&rise).enumerate() {
            top += r;
            let spot = *p;
            let mut made = None;
            // Nudged outward a little at a time until it is clear of the
            // other arms.
            for t in 0..14i32 {
                let (bx, bz) = (spot.0 - CENTRE.0, spot.1 - CENTRE.1);
                let len = dist(spot, CENTRE).max(1);
                let push = t * 90;
                let cand_at = (spot.0 + bx * push / len, spot.1 + bz * push / len);
                let cand = Stand {
                    at: cand_at,
                    top,
                    form: *form,
                    tier: Tier::Foot,
                    sort: if top - BED > 1800 {
                        Sort::Spire
                    } else {
                        Sort::Boulder
                    },
                    spread: *spread,
                    bob: None,
                };
                let mut skip: Vec<usize> = route.last().copied().into_iter().collect();
                let last = j + 1 == at.len();
                if last {
                    // The last stone is the lookout's own: it is its hop away,
                    // not [`CLEAR`] of it.
                    skip.extend([look - 1, look]);
                }
                let in_lane = cand_at.1 + cand.radius_at(top) < WATER_Z - 300;
                let to_look = gap(&cand.poly(), &stands[look].poly());
                let ok = clear_of(&cand, stands, &skip)
                    && (!last || (150..=TIER_RUN - 30).contains(&to_look));
                if in_lane && ok {
                    made = Some(cand);
                    break;
                }
            }
            let s = made.unwrap_or_else(|| panic!("the foot's arm {arm} has no room at stone {j}"));
            stands.push(s);
            route.push(stands.len() - 1);
        }
        // **The braid**: a bypass beside most of the arm's hops, a stone a
        // hop from both its ends, of a height between theirs, off to one
        // side of the line: a body may take it or not, so the way up is
        // many ways.
        let on_arm: Vec<usize> = route.clone();
        for (j, pair) in on_arm.windows(2).enumerate() {
            if pick(seed, 700 + j as u32, 100) >= BRAID_PCT {
                continue;
            }
            let (a, b) = (stands[pair[0]], stands[pair[1]]);
            let mid = ((a.at.0 + b.at.0) / 2, (a.at.1 + b.at.1) / 2);
            // The way off the line, which side first by hash.
            let (cx, cz) = (b.at.0 - a.at.0, b.at.1 - a.at.1);
            let n = dist(a.at, b.at).max(1);
            let side = if pick(seed, 710 + j as u32, 2) == 0 {
                1
            } else {
                -1
            };
            let form = disc(seed, 800 + j as u32);
            let share = 30 + pick(seed, 720 + j as u32, 40);
            let top = a.top + (b.top - a.top) * share / 100;
            let spread = 40 + pick(seed, 1100 + j as u32, 70);
            let mut made = None;
            'sides: for sd in [side, -side] {
                for h in (560..=1000).step_by(20) {
                    let at = (mid.0 + sd * (-cz) * h / n, mid.1 + sd * cx * h / n);
                    let cand = Stand {
                        at,
                        top,
                        form,
                        tier: Tier::Foot,
                        sort: if top - BED > 1800 {
                            Sort::Spire
                        } else {
                            Sort::Boulder
                        },
                        spread,
                        bob: None,
                    };
                    let (ga, gb) = (gap(&a.poly(), &cand.poly()), gap(&b.poly(), &cand.poly()));
                    let lane = at.1 + cand.radius_at(BED) < WATER_Z - 300;
                    if lane
                        && (GAP_LEAST..=TIER_RUN - 30).contains(&ga)
                        && (GAP_LEAST..=TIER_RUN - 30).contains(&gb)
                        && clear_of(&cand, stands, &pair.to_vec())
                    {
                        made = Some(cand);
                        break 'sides;
                    }
                }
            }
            if let Some(c) = made {
                stands.push(c);
            }
        }
        route.push(look);
        arms.push(Route {
            name: "the spiral",
            stands: route,
        });
    }
    (arms, look)
}

/// The loose boulders and spires of the foot, of every size.
fn loose(stands: &mut Vec<Stand>) {
    let mut made = 0;
    let mut k = 0u32;
    while made < LOOSE && k < 1500 {
        k += 1;
        let seed = 0xB500 + k * 13;
        let (x, z) = along(pick(seed, 1, 1000), 700 + pick(seed, 2, FOOT_REACH - 700));
        let at = (CENTRE.0 + x, CENTRE.1 + z);
        let tall = pick(seed, 3, 100) < 22;
        let top = if tall {
            LOOKOUT_TOP + 300 + pick(seed, 4, 1200)
        } else {
            BED + 80 + pick(seed, 4, 520)
        };
        let r = if tall {
            R_LEAST + pick(seed, 5, 90)
        } else {
            R_LEAST + 60 + pick(seed, 5, 300)
        };
        let s = Stand {
            at,
            top,
            form: Form::Disc { r },
            tier: Tier::Foot,
            sort: if tall { Sort::Spire } else { Sort::Boulder },
            spread: if tall {
                60 + pick(seed, 6, 60)
            } else {
                20 + pick(seed, 6, 80)
            },
            bob: None,
        };
        if at.1 + s.radius_at(BED) < WATER_Z - 400
            && (!tall || dist(at, AXIS) > 2600)
            && clear_of(&s, stands, &[])
        {
            stands.push(s);
            made += 1;
        }
    }
}

/// Is a plan point inside the rent's notch (the opening the fall pours into),
/// by `margin` cm?
fn in_notch(x: i32, z: i32, margin: i32) -> bool {
    // The notch: the great fall's mouth (`rent::OUTLINE`), metres.
    const MOUTH: [(i64, i64); 8] = [
        (2600, 30000),
        (2400, 56800),
        (1700, 58100),
        (700, 58400),
        (-700, 58400),
        (-1700, 58100),
        (-2400, 56800),
        (-2800, 30000),
    ];
    let poly: Vec<P> = MOUTH.to_vec();
    let p = (x as i64, z as i64);
    let n = poly.len();
    let mut best = i128::MAX;
    for i in 0..n {
        best = best.min(point_seg2(p, poly[i], poly[(i + 1) % n]));
    }
    inside(&poly, p) && (best as u128).isqrt() as i32 >= margin
}

/// The bearing of a plan vector, thousandths of a turn from `+x`.
fn bearing_of(dx: i32, dz: i32) -> i32 {
    let f = |v: i32| Fx::from_raw(v.clamp(-30000, 30000) << 4);
    crate::math::atan2_turns(f(dz), f(dx))
        .raw()
        .rem_euclid(65536)
        * 1000
        / 65536
}

/// A stand of the line or a branch of this form, hung at `top`.
fn hung(at: (i32, i32), top: i32, form: Form, tier: Tier, sort: Sort, depth: i32) -> Stand {
    Stand {
        at,
        top,
        form,
        tier,
        sort,
        spread: depth,
        bob: None,
    }
}

/// **The main line**: from the lookout a winding climb round an upright axis in
/// the pit, every hop Novice tier, to the lid. Boulders hung in the air,
/// boards of root laid along the turn, and every [`REST_EVERY`] stones a wide
/// slab to rest on; each its own size, its own rise and its own way off the
/// ring, so the turn is a path and not a stair. Near the top it heads for the
/// exit and ends with one hop onto the lid.
fn main_line(stands: &mut Vec<Stand>, look: usize) -> (Vec<usize>, Stand) {
    let exit = Stand {
        at: EXIT_AT,
        top: LID_TOP,
        form: Form::Slab {
            half: EXIT_HALF,
            wide: EXIT_HALF,
            yaw: 0,
        },
        tier: Tier::Line,
        sort: Sort::Exit,
        spread: 0,
        bob: None,
    };
    let mut line: Vec<usize> = Vec::new();
    let mut prev = look;
    let mut top = LOOKOUT_TOP;
    let mut theta = bearing_of(CENTRE.0 - AXIS.0, CENTRE.1 - AXIS.1);
    let mut rho = LINE_R;
    let mut k = 0u32;
    loop {
        k += 1;
        assert!(k < 200, "the main line does not end");
        let seed = 0xD100 + k * 7;
        let finishing = top >= FINISH_FROM;
        let rest = k as usize % REST_EVERY == 0 && !finishing;
        let rise = if rest {
            110 + pick(seed, 1, 100)
        } else {
            LINE_RISE.0 + pick(seed, 1, LINE_RISE.1)
        };
        let ntop = if finishing {
            (top + rise).min(LID_TOP - 150)
        } else {
            top + rise
        };
        let root = !rest && pick(seed, 3, 100) < ROOT_PCT;
        let (form, sort, depth) = if rest {
            (
                Form::Slab {
                    half: REST_HALF + pick(seed, 2, 60),
                    wide: REST_HALF + pick(seed, 4, 60),
                    yaw: pick(seed, 5, 1000),
                },
                Sort::Rest,
                300,
            )
        } else if root {
            (
                Form::Slab {
                    half: 380 + pick(seed, 2, 160),
                    wide: 170 + pick(seed, 4, 60),
                    yaw: 0,
                },
                Sort::Root,
                ROOT_THICK,
            )
        } else {
            (
                disc(seed, 2),
                Sort::Float,
                FLOAT_DEEP.0 + pick(seed, 6, FLOAT_DEEP.1),
            )
        };
        let g = GAP_LEAST + pick(seed, 7, 110);
        let mut found: Option<(Stand, i32)> = None;
        if finishing {
            // Toward the exit: the way the line has left to go.
            let from = stands[prev].at;
            let heading = bearing_of(EXIT_AT.0 - from.0, EXIT_AT.1 - from.1);
            'near: for off in (0..=8).flat_map(|n| [n * 20, -n * 20]) {
                let form = match form {
                    Form::Slab { half, wide, .. } if sort == Sort::Root => Form::Slab {
                        half,
                        wide,
                        yaw: heading + off,
                    },
                    f => f,
                };
                let at = place(&stands[prev], heading + off, form, g);
                let cand = hung(at, ntop, form, Tier::Line, sort, depth);
                let r = cand.radius_at(ntop);
                if in_notch(at.0, at.1, r + 60)
                    && at.1 + r < WATER_Z - 300
                    && clear_of(&cand, stands, &[prev])
                {
                    found = Some((cand, theta));
                    break 'near;
                }
            }
        } else {
            let jitter = pick(seed, 8, 300) - 150;
            'ring: for adv in 0..180 {
                for off in [jitter, 0, 150, -150, 300, -300] {
                    let th = theta + 3 * adv;
                    let rho_c = (rho + off).clamp(LINE_R - 350, LINE_R + 450);
                    let (x, z) = along(th, rho_c);
                    let at = (AXIS.0 + x, AXIS.1 + z);
                    let form = match form {
                        Form::Slab { half, wide, .. } if sort == Sort::Root => Form::Slab {
                            half,
                            wide,
                            yaw: th + 250 + pick(seed, 9, 80) - 40,
                        },
                        f => f,
                    };
                    let cand = hung(at, ntop, form, Tier::Line, sort, depth);
                    let gp = gap(&stands[prev].poly(), &cand.poly());
                    if gp < g {
                        continue;
                    }
                    if gp > TIER_RUN - 30 {
                        continue;
                    }
                    let r = cand.radius_at(ntop);
                    if (ntop < 13500 || in_notch(at.0, at.1, r + 60))
                        && at.1 + r < WATER_Z - 300
                        && clear_of(&cand, stands, &[prev])
                    {
                        found = Some((cand, th));
                        rho = rho_c;
                        break 'ring;
                    }
                }
            }
        }
        let (cand, th) = found.unwrap_or_else(|| panic!("no room for the main line at stone {k}"));
        stands.push(cand);
        prev = stands.len() - 1;
        line.push(prev);
        top = ntop;
        theta = th;
        if finishing {
            let g = gap(&cand.poly(), &exit.poly());
            if (100..=TIER_RUN - 30).contains(&g) && LID_TOP - top <= TIER_RISE - 20 {
                break;
            }
        }
    }
    (line, exit)
}

/// **A bonus branch**, off the main line at `from`: a side climb at the
/// out-of-reach rule (or the absurd), outward from the line's axis, to a
/// ledge. `steps` is the pattern: `Some(false)` a stone or a root, `Some(true)`
/// a bobbing pair, `None` an absurd stone; the ledge is the last, a slab.
fn branch(
    stands: &mut Vec<Stand>,
    name: &'static str,
    from: usize,
    steps: &[Option<bool>],
    roots: bool,
    seed0: u32,
) -> Branch {
    let tier = if steps.iter().any(Option::is_none) {
        Tier::Lip
    } else if roots {
        Tier::Roots
    } else {
        Tier::Floats
    };
    let mut levels: Vec<Vec<usize>> = Vec::new();
    let mut before = vec![from];
    let out = bearing_of(stands[from].at.0 - AXIS.0, stands[from].at.1 - AXIS.1);
    let mut centre = stands[from].at;
    let mut heading = out;
    let n = steps.len();
    for lv in 0..=n {
        let seed = seed0 + lv as u32 * 29;
        let ledge = lv == n;
        let bare = !ledge && steps[lv].is_none();
        let bare_ledge = ledge && steps.last().is_some_and(Option::is_none);
        let pair = !ledge && steps[lv] == Some(true);
        let from_top = before.iter().map(|&i| stands[i].high()).max().unwrap();
        let top = from_top
            + if bare || bare_ledge {
                ABSURD_RISE
            } else {
                REACH_RISE
            };
        let top_run = if bare || bare_ledge {
            REACH_RUN + 450
        } else {
            REACH_RUN + REACH_RUN_MORE + 200
        };
        let sort = if ledge {
            Sort::Rest
        } else if bare {
            Sort::Bare
        } else if roots {
            Sort::Root
        } else {
            Sort::Float
        };
        let mk = |kk: u32, at: (i32, i32), bob: Option<Bob>, yaw: i32| {
            let form = if ledge {
                Form::Slab {
                    half: 280,
                    wide: 280,
                    yaw,
                }
            } else if roots {
                Form::Slab {
                    half: ROOT_HALF.0 + pick(seed, kk, ROOT_HALF.1),
                    wide: ROOT_WIDE.0 + pick(seed, kk + 3, ROOT_WIDE.1),
                    yaw,
                }
            } else {
                Form::Disc {
                    r: FLOAT_R.0 + if bare { 40 } else { 0 } + pick(seed, kk, FLOAT_R.1),
                }
            };
            Stand {
                at,
                top,
                form,
                tier,
                sort,
                spread: if sort == Sort::Bare {
                    300 + pick(seed, kk + 50, 300)
                } else if sort == Sort::Root {
                    ROOT_THICK
                } else {
                    FLOAT_DEEP.0 + pick(seed, kk + 50, FLOAT_DEEP.1)
                },
                bob,
            }
        };
        let mut found: Option<(Vec<Stand>, i32, (i32, i32))> = None;
        'search: for off in (0..=10).flat_map(|k| [k * 25, -k * 25]) {
            let hdg = heading + off;
            for d in (500..=2600).step_by(50) {
                for lat in if pair {
                    vec![330, 380, 430, 480, 530, 600, 680]
                } else {
                    vec![0]
                } {
                    let (cx, cz) = along(hdg, d);
                    let c = (centre.0 + cx, centre.1 + cz);
                    let mut group = Vec::new();
                    for i in 0..(if pair { 2 } else { 1 }) {
                        let side = if i == 0 { 1 } else { -1 };
                        let (lx, lz) = along(hdg + 250, lat * side);
                        let bob = pair.then_some(Bob {
                            phase: if i == 0 { 0 } else { PAIR_PHASE },
                        });
                        let yaw = hdg + 250 + (pick(seed, 70 + i as u32, 120) - 60);
                        group.push(mk(10 + i as u32, (c.0 + lx, c.1 + lz), bob, yaw));
                    }
                    let fits = group.iter().all(|s| {
                        let r = s.radius_at(s.top);
                        s.at.1 + r < WATER_Z - 250
                            && s.at.0 > -3300
                            && s.at.0 < 4400
                            && s.at.1 > 53500
                            && (s.top < 13500 || in_notch(s.at.0, s.at.1, r + 120))
                    });
                    if !fits {
                        continue;
                    }
                    let reach_ok = group.iter().all(|s| {
                        before.iter().all(|&p| {
                            (REACH_RUN..=top_run).contains(&gap(&stands[p].poly(), &s.poly()))
                        })
                    });
                    let apart = group.len() < 2 || gap(&group[0].poly(), &group[1].poly()) >= STAND;
                    let skip: Vec<usize> = before.clone();
                    if reach_ok && apart && group.iter().all(|s| clear_of(s, stands, &skip)) {
                        found = Some((group, hdg, c));
                        break 'search;
                    }
                }
            }
        }
        let (group, hdg, c) = found.unwrap_or_else(|| panic!("no room for {name}, level {lv}"));
        centre = c;
        heading = hdg + HELIX_TURN / 2 + pick(seed, 99, 40) - 20;
        let mut level = Vec::new();
        for st in group {
            stands.push(st);
            level.push(stands.len() - 1);
        }
        before = level.clone();
        levels.push(level);
    }
    Branch { name, from, levels }
}

/// The branches off the line, and what is at each one's top.
fn branches(stands: &mut Vec<Stand>, line: &[usize]) -> Vec<Branch> {
    let leave = |stands: &[Stand], above: i32| {
        *line
            .iter()
            .find(|&&i| stands[i].top >= above && stands[i].sort != Sort::Rest)
            .expect("the line is tall enough for the branch")
    };
    let mut out = Vec::new();
    let from = leave(stands, BRANCH_FROM[0]);
    out.push(branch(
        stands,
        "the root climb",
        from,
        &vec![Some(false); BRANCH_ROOTS],
        true,
        0xE100,
    ));
    let from = leave(stands, BRANCH_FROM[1]);
    let steps: Vec<Option<bool>> = BRANCH_FLOATS.iter().map(|&p| Some(p)).collect();
    out.push(branch(
        stands,
        "the floating stones",
        from,
        &steps,
        false,
        0xE300,
    ));
    let from = leave(stands, BRANCH_FROM[2]);
    out.push(branch(
        stands,
        "the bare stones",
        from,
        &vec![None; BRANCH_BARE],
        false,
        0xE500,
    ));
    out
}

/// **The course**, made once.
pub fn course() -> &'static Course {
    static COURSE: std::sync::OnceLock<Course> = std::sync::OnceLock::new();
    COURSE.get_or_init(|| {
        let mut stands = Vec::new();
        let (arms, lookout) = foot(&mut stands);
        loose(&mut stands);
        let (line, exit) = main_line(&mut stands, lookout);
        let branches = branches(&mut stands, &line);
        let mut marks = Vec::new();
        let mut ledge = |at: (i32, i32), top: i32, cache: bool| {
            marks.push(Mark {
                spot: Spot::Lit,
                at: (at.0 + 200, top, at.1 + 200),
            });
            marks.push(Mark {
                spot: Spot::Dark,
                at: (at.0 - 200, top, at.1 + 200),
            });
            if cache {
                marks.push(Mark {
                    spot: Spot::Cache,
                    at: (at.0 - 180, top, at.1 - 180),
                });
            }
        };
        ledge(CENTRE, stands[lookout].top, true);
        for (k, b) in branches.iter().enumerate() {
            let top = stands[b.levels.last().unwrap()[0]];
            ledge(top.at, top.top, k != 2);
        }
        Course {
            stands,
            arms,
            lookout,
            line,
            exit,
            branches,
            marks,
        }
    })
}

impl Course {
    /// **The paper rule, asked of the foot and the levels above**: every arm's
    /// hop rises at most [`TIER_RISE`] and runs at most [`TIER_RUN`], every
    /// stand is at least [`STAND`] across; every level above rises
    /// [`REACH_RISE`] (or [`ABSURD_RISE`]) over the last across at least
    /// [`REACH_RUN`]. The faults, named.
    pub fn paper_faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        for r in &self.arms {
            let mut under = BED;
            let mut last: Option<usize> = None;
            for &i in &r.stands {
                let s = &self.stands[i];
                if s.top - under > TIER_RISE {
                    out.push(format!(
                        "{}: a rise of {} to stand {i}",
                        r.name,
                        s.top - under
                    ));
                }
                if let Some(l) = last {
                    let g = gap(&self.stands[l].poly(), &s.poly());
                    if g > TIER_RUN {
                        out.push(format!("{}: a gap of {g} to stand {i}", r.name));
                    }
                }
                under = s.top;
                last = Some(i);
            }
        }
        // The main line: every hop Novice tier, up to the exit on the lid.
        let mut under = self.stands[self.lookout].top;
        let mut last = self.lookout;
        for &i in self.line.iter().chain(std::iter::once(&usize::MAX)) {
            let s = if i == usize::MAX {
                &self.exit
            } else {
                &self.stands[i]
            };
            if s.top - under > TIER_RISE {
                out.push(format!(
                    "the line: a rise of {} to stand {i}",
                    s.top - under
                ));
            }
            let g = gap(&self.stands[last].poly(), &s.poly());
            if !(0..=TIER_RUN).contains(&g) {
                out.push(format!("the line: a gap of {g} to stand {i}"));
            }
            under = s.top;
            if i != usize::MAX {
                last = i;
            }
        }
        for s in &self.stands {
            let across = match s.form {
                Form::Disc { r } => 2 * r,
                Form::Slab { half, wide, .. } => 2 * half.min(wide),
            };
            if across < STAND && !matches!(s.sort, Sort::Pillar) {
                out.push(format!("a stand {across} across at {:?}", s.at));
            }
        }
        out
    }

    /// **How many ways there are**: the number of different chains of
    /// Novice-tier hops (up, a rise of at most [`TIER_RISE`], a run of at most
    /// [`TIER_RUN`]) from a stand a hop off the bed to the lookout.
    pub fn ways_up(&self) -> u64 {
        let foot: Vec<usize> = (0..self.stands.len())
            .filter(|&i| self.stands[i].tier == Tier::Foot && self.stands[i].sort != Sort::Pillar)
            .collect();
        let mut order = foot.clone();
        order.sort_by_key(|&i| std::cmp::Reverse(self.stands[i].top));
        let mut count = vec![0u64; self.stands.len()];
        count[self.lookout] = 1;
        for &i in &order {
            if i == self.lookout {
                continue;
            }
            let a = &self.stands[i];
            let mut n = 0;
            for &j in &foot {
                let b = &self.stands[j];
                let rise = b.top - a.top;
                if rise > 0 && rise <= TIER_RISE && gap(&a.poly(), &b.poly()) <= TIER_RUN {
                    n += count[j];
                }
            }
            count[i] = n;
        }
        foot.iter()
            .filter(|&&i| self.stands[i].top - BED <= TIER_RISE)
            .map(|&i| count[i])
            .sum()
    }

    /// Every stand of a tier.
    pub fn of(&self, tier: Tier) -> impl Iterator<Item = (usize, &Stand)> {
        self.stands
            .iter()
            .enumerate()
            .filter(move |(_, s)| s.tier == tier)
    }
}

/// **Where the foot is**, as a box in map centimetres `(x0, x1, z0, z1)`:
/// what the stops and the growth keep clear of, the bounding box of the foot's
/// stones.
pub fn footprint() -> (i32, i32, i32, i32) {
    let mut b = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for s in course().stands.iter().filter(|s| s.tier == Tier::Foot) {
        let r = s.radius_at(BED).max(match s.form {
            Form::Slab { half, wide, .. } => half.max(wide),
            _ => 0,
        });
        b = (
            b.0.min(s.at.0 - r),
            b.1.max(s.at.0 + r),
            b.2.min(s.at.1 - r),
            b.3.max(s.at.1 + r),
        );
    }
    b
}

/// **The lit crystal and its dark twin on the lid's edge**, the thing seen
/// from the Lip: two spires on the notch's two shoulders, a lit crystal to the
/// west and a rock to the east (`Material::Crystal`, `Material::Rock`; how
/// dark the twin is is the Look lead's).
pub fn lip_crystals() -> [Solid; 2] {
    let c = |v: i32| crate::arena::cm(v);
    let spire = |at: (i32, i32), material| {
        Solid::round(
            c(at.0),
            c(at.1),
            c(LID_TOP),
            c(LID_TOP + CRYSTAL_TALL),
            c(CRYSTAL_BASE),
            c(CRYSTAL_BASE / 5),
            material,
        )
    };
    [
        spire(SHOULDERS[0], Material::Crystal),
        spire(SHOULDERS[1], Material::Rock),
    ]
}

/// **The course's solids**, for the plan: every stand that is not a bobbing
/// one, the lookout's crystal and its twin, and the lip's crystals.
pub fn solids() -> Vec<Solid> {
    let course = course();
    let mut out: Vec<Solid> = course
        .stands
        .iter()
        .filter(|s| s.bob.is_none())
        .map(Stand::solid)
        .collect();
    let c = |v: i32| crate::arena::cm(v);
    for m in &course.marks {
        let material = match m.spot {
            Spot::Lit => Material::Crystal,
            Spot::Dark => Material::Rock,
            Spot::Cache => continue,
        };
        out.push(Solid::round(
            c(m.at.0),
            c(m.at.2),
            c(m.at.1),
            c(m.at.1 + 220),
            c(55),
            c(25),
            material,
        ));
    }
    out.extend(lip_crystals());
    out
}

/// **The bobbing stones**, as drifts, in map coordinates.
pub fn drifts() -> Vec<Drift> {
    course().stands.iter().filter_map(Stand::drift).collect()
}

/// **Put the course on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
    plan.drifts.extend(drifts());
}
