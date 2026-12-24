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
//! 1. **The foot** ([`Tier::Foot`]), round 9: from the **apron** (the dry
//!    land at the fall's foot, [`APRON`]) a broad boulder a hand over it
//!    ([`FIRST_RISE`]), the next a plain step up, a few more low boulders on the
//!    bed that meet at their feet (no lane to wade in among them,
//!    [`lane_free`]), and above them stones hung in the air like the line's,
//!    winding up round the lookout; round 10: a **second first step** on the
//!    apron's west side, the first three steps of each way boulders on the
//!    bed (their sides show from below), and one tall spire, north and east
//!    of the lookout only, never between a walker and the steps from the west
//!    or the south. A bypass beside some hops (many ways).
//!    **Round 11: no side of the foot is a wall to somebody arriving**: round
//!    its water side runs a ring of broad plates a hand over the lake's surface
//!    ([`SHORE_TOP`], [`Course::shore`]) that a swimmer climbs out onto
//!    (`water_climb_out`), with two boulders up the north side ([`Course::ramps`])
//!    and the west braid's stone brought down ([`BRAID_LOW`]) to meet them.
//!    It ends at a lookout [`LOOKOUT_TOP`] over the lake, the first resting
//!    place, on a pillar of stacked rock ([`pillar`]).
//! 2. **The line** ([`Tier::Line`], [`Course::line`]): from the lookout a
//!    climb over the deep water west of the foot, [`FALLEN`] stone by stone
//!    (round 14: fallen and hung rock, no coil): boulders and plates, long
//!    broken slabs, pairs of rocks locked together with lumps hung under them,
//!    wandering west, south and back north to the lid 190 m over the lake and
//!    one hop out onto it ([`Course::exit`]), past the notch's west shoulder.
//!    **Every hop of the foot and the line is Novice tier**: a rise of at most
//!    [`TIER_RISE`], a run of at most [`TIER_RUN`], a stand [`STAND`] across
//!    or more. The Novice makes all of it, and every mover.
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
/// **The apron**: the dry land the land lead makes at the fall's foot, where
/// the way across the pit ends and the course begins (centre `x`, `z`, its
/// radius and its top over the lake's surface, centimetres).
///
/// Read from the land's own [`super::layout::APRON`], so the two cannot part;
/// the first step is put where its rim is.
pub const APRON: ((i32, i32), i32, i32) = (
    (super::layout::APRON.x, super::layout::APRON.z),
    super::layout::APRON.radius,
    super::layout::APRON.top,
);
/// The first step's top over the apron: a broad boulder, plain, one
/// hand-jump up from the apron's rim.
pub const FIRST_RISE: i32 = 120;
/// The foot's arms: how many. The foot is a few boulders on the bed round the
/// apron's north rim, and above them stones hung in the air, like the line's.
pub const ARMS: usize = 1;
/// The highest a stone of the foot stands on the bed; above it, hung (a
/// stone off the bed that is taller than this is a stem of the lid's kind, a
/// dozen metres of rock drawn and paid for).
pub const GROUND_TOP: i32 = 740;
/// The tallest a piece of rock is (a boulder is drawn up to 12 m, a stem
/// above it).
pub const PIECE: i32 = 1050;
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
pub const PAIR_PHASE: u16 = BOB_WAIT + BOB_GO;
/// **The main line** (round 14, `docs/world/coil14/README.md`): fallen and hung
/// rock, laid out stone by stone in [`FALLEN`]. [`AXIS`] is only the middle of
/// where it wanders (the branches lead away from it); no stone is at a set
/// distance or angle from it.
pub const AXIS: (i32, i32) = (-1780, 57250);
/// The most stones the line may have (round 12's 75).
pub const LINE_STONES: usize = 75;
/// The stones from the lookout out over the deep water: a fall off these comes
/// down on the foot.
pub const LEAD: usize = 3;
/// A resting place every so many stones, about.
pub const REST_EVERY: usize = 8;
/// A hung stone of the foot and the line is a plate: this thick, least and
/// the spread (a stone under a metre thick is drawn in three bands, not six).
pub const PLATE: (i32, i32) = (84, 14);
pub const EXIT_AT: (i32, i32) = (-2400, 57400);
pub const EXIT_HALF: i32 = 220;
/// The branches' stones: how many of each kind in a branch (roots, then the
/// floating levels' pattern, then the bare ones).
pub const BRANCH_ROOTS: usize = 4;
pub const BRANCH_FLOATS: [bool; 4] = [false, true, false, true];
pub const BRANCH_BARE: usize = 3;
/// Where each branch leaves the line (the stone's place on it) and which hash
/// its levels are laid by: a pair with room beside the line, clear of every
/// stone and in the way of no slip. Move the line and these are found again.
pub const BRANCH_AT: [(usize, u32); 3] = [(38, 0), (38, 0), (34, 0)];
/// How far a branch's heading turns each level (thousandths of a turn).
pub const HELIX_TURN: i32 = 130;

/// **Where it stands**: the lookout's middle. The foot's arms wind round it:
/// each from where it starts (a bearing round the lookout, thousandths of a
/// turn from `+x` with `+z` a quarter, and a distance) through [`SWEEP`] of a
/// turn the way the bearing grows, in to [`ARM_END`] from the lookout.
pub const CENTRE: (i32, i32) = (350, 55200);
pub const ARM_FROM: [(i32, i32); ARMS] = [(560, 1250)];
pub const SWEEP: i32 = -1350;
pub const ARM_END: i32 = 950;
/// **The west step**: the bearings round the apron's middle (thousandths of
/// a turn from `+x`, `+z` a quarter: 500 is west, 625 south-west) it is
/// searched over, from the south-west end to the west end.
pub const WEST_BEARING: (i32, i32) = (500, 640);
/// How many of the arm's stones, in a hundred, have a sibling in the lane
/// outside it, and how many of its last stones have none (the lookout's own).
pub const BRAID_PCT: i32 = 45;
pub const BRAID_SKIP: usize = 2;
/// A stand's top radius, the least and the spread (a 4 m to 8.5 m stand).
pub const R_LEAST: i32 = 200;
pub const R_SPREAD: i32 = 225;
/// A gap's least and spread, on the foot (so none is alike), at most
/// [`TIER_RUN`].
pub const GAP_LEAST: i32 = 230;
pub const GAP_SPREAD: i32 = 190;
/// **The arm's hops made easy** (the way up and back): each hung stone of the
/// arm widens until a gap beside it is down to [`EASY_GAP`], to
/// [`EASY_R`] across at the most.
pub const EASY_GAP: i32 = 200;
pub const EASY_R: i32 = 430;
/// Where the west step, and the shore's plate by the apron, are jumped onto
/// from.
pub const WEST_PAD: (i32, i32) = (-40, 53915);
pub const EAST_PAD: (i32, i32) = (730, 54320);
/// **The arm's upper stones, over the deep water north of the lookout**: the
/// arm's stone (its place on the arm), `x`, `z`, top, radius. The rule above
/// would wind them south over the apron, where a slip from 13 to 18 m comes
/// down on dry ground; here it comes down in the lake.
pub const UPPER: [(usize, i32, i32, i32, i32); 6] = [
    (4, 1480, 55550, 1190, 300),
    (5, 1850, 56350, 1400, 300),
    (6, 1420, 56860, 1600, 300),
    (7, 740, 56780, 1810, 290),
    (8, 1100, 56240, 2000, 260),
    (9, 710, 55830, 2200, 260),
];
/// The arm's hops with no bypass beside them: the upper ones, over the lake.
const UPPER_PAIRS: std::ops::Range<usize> = 3..9;
/// How many tall spires stand about the foot: behind it, north and east of
/// the lookout (round 10: one; there were three, and west of the lookout).
pub const LOOSE: usize = 1;
/// The bearings from the lookout the spires stand in (thousandths of a turn
/// from `+x`, `+z` a quarter: 0 is east, 250 north) and how far over the
/// lookout the tallest may stand above 3 m.
pub const SPIRE_BEARING: (i32, i32) = (20, 230);
pub const SPIRE_OVER: i32 = 500;
/// How far from the lookout a spire stands, least and spread (round 11: out
/// beyond the shore's ring, which runs round the foot's water side).
pub const SPIRE_FAR: (i32, i32) = (3700, 800);
/// A grounded stone's flare, per mille per centimetre, least and spread: wide
/// at the foot, so the bed between two boulders is closed, not a lane.
pub const FLARE: (i32, i32) = (150, 90);
/// How near a stand's side is to another's top: nothing is put closer.
pub const CLEAR: i32 = 250;
/// The part of the fall's water the stones keep out of (`spray::WATER`'s
/// edge, `z`).
pub const WATER_Z: i32 = 58600;
/// How far the foot reaches from its middle, which the spray's field keeps
/// out of ([`footprint`]).
pub const FOOT_REACH: i32 = 3900;

/// **The shore** (round 11: no side of the foot is a wall to somebody
/// arriving): a ring of broad plates a hand over the lake's surface round the
/// foot's water side, so a swimmer climbs out wherever she meets it
/// (`water_climb_out` is 0.8 m, and a stone whose top is under the surface
/// cannot be climbed from a swim, so every top is over it). Their tops over
/// the surface, least and spread; their radius, least and spread (6.6 to
/// 8.4 m across); how thick (a plate, drawn in three bands); the bearing
/// from the lookout the first plate is searched from (south-west) and the
/// least it goes down to, and the step it is searched by. The ring runs
/// from there round the west and the north to the east, hugging the foot,
/// until the land.
pub const SHORE_TOP: (i32, i32) = (35, 35);
pub const SHORE_R: (i32, i32) = (200, 60);
pub const SHORE_PLATE: i32 = 90;
pub const SHORE_SWEEP: (i32, i32) = (590, -80);
pub const SHORE_STEP: i32 = 4;
/// How high the first braid's stone stands between its two ends, in a
/// hundred: low, so a plate of the shore reaches it in one hop.
pub const BRAID_LOW: i32 = 40;
/// The north ramp: the bearing from the tallest low boulder (a third step of
/// the arm) its two boulders are searched from, thousandths of a turn, and
/// how far round it is searched each way; how high the first stands over the
/// shore's highest plate, and the rise to the second.
pub const RAMP_FROM: i32 = 20;
pub const RAMP_ROUND: i32 = 150;
pub const RAMP_FIRST: i32 = 250;
pub const RAMP_RISE: i32 = 270;

/// The roots' lane: `x` from and to, `z` from and to.
pub const ROOT_LANE: ((i32, i32), (i32, i32)) = ((400, 3300), (54400, 57600));
/// A root's half length, the least and the spread; its half width.
pub const ROOT_HALF: (i32, i32) = (520, 220);
pub const ROOT_WIDE: (i32, i32) = (170, 70);
/// A root's thickness.
pub const ROOT_THICK: i32 = 130;
/// A floating stone's top radius, least and spread, and how deep it hangs.
pub const FLOAT_R: (i32, i32) = (230, 160);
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
    /// The pillar under the lookout (drawn and collided as [`pillar`]'s
    /// stacked pieces; this stand is its middle column).
    Pillar,
    /// A root: a turned board of wood in the air.
    Root,
    /// A stone hung in the air.
    Float,
    /// A bare stone of the lip.
    Bare,
    /// A resting place: a wide slab hung in the air.
    Rest,
    /// A long flat slab of rock hung in the air, a hop of the line.
    Shelf,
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
    /// **A second rock locked into this one** (the line): its middle from
    /// this one's, `dx`, `dz`, and its radius; nothing where the radius is 0.
    /// Its top is [`FLANK_DOWN`] under this one's, so it is part of the stand
    /// and part of its outline.
    pub flank: (i32, i32, i32),
    /// How far below the top what hangs under it goes (the line), 0 where
    /// nothing hangs.
    pub deep: i32,
}

/// How far under a stand's top its second rock's top is.
pub const FLANK_DOWN: i32 = 8;

impl Stand {
    /// Its top's outline as a polygon, centimetres.
    pub fn poly(&self) -> Vec<(i64, i64)> {
        match self.form {
            Form::Disc { r } if self.flank.2 > 0 => locked(self.at, r, self.flank),
            Form::Disc { r } => ring(self.at, r),
            Form::Slab { half, wide, yaw } => slab(self.at, half, wide, yaw),
        }
    }

    /// The furthest its outline is from its middle.
    fn reach(&self) -> i32 {
        let (dx, dz, r) = self.flank;
        match self.form {
            Form::Disc { r: own } if r > 0 => own.max(dist((0, 0), (dx, dz)) + r),
            Form::Disc { r: own } => own,
            Form::Slab { half, wide, .. } => half + wide,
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
                    _ => (self.top - self.thick(), Material::Rock),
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

    /// A rock slab's thickness: the line's are each their own.
    fn thick(&self) -> i32 {
        match self.tier {
            Tier::Line if self.sort != Sort::Exit => self.spread,
            _ => 300,
        }
    }

    /// **What is locked into it and hangs under it** (the line): the second
    /// rock and one or two lumps broken off the same fall, inside its
    /// outline in the plan, their points at different depths. Drawn as the
    /// stone is, and as solid.
    fn crag(&self) -> Vec<Solid> {
        let c = |v: i32| crate::arena::cm(v);
        let mut out = Vec::new();
        let (dx, dz, r) = self.flank;
        if let Form::Disc { .. } = self.form
            && r > 0
        {
            let top = self.top - FLANK_DOWN;
            out.push(Solid::round(
                c(self.at.0 + dx),
                c(self.at.1 + dz),
                c(top - self.spread),
                c(top),
                c(r * 55 / 100),
                c(r),
                Material::Rock,
            ));
        }
        if self.deep <= self.spread {
            return out;
        }
        let seed = mix(self.at.0 as u32, self.at.1 as u32 ^ self.top as u32);
        let under = self.top - self.spread / 2;
        match self.form {
            Form::Disc { r } => {
                for k in 0..2u32 {
                    let lump = r * (58 - 18 * k as i32) / 100 + pick(seed, k, 25);
                    let way = pick(seed, 9, 1000) + 420 * k as i32 + pick(seed, 10 + k, 140);
                    let (x, z) = along(way, (r - lump) * (60 + pick(seed, 20 + k, 40)) / 100);
                    let low = self.top - self.deep + 70 * k as i32;
                    out.push(Solid::round(
                        c(self.at.0 + x),
                        c(self.at.1 + z),
                        c(low),
                        c(under.max(low + 40)),
                        c(lump * 55 / 100),
                        c(lump),
                        Material::Rock,
                    ));
                }
            }
            Form::Slab { half, wide, yaw } => {
                let way = if pick(seed, 1, 2) == 0 { 0 } else { 500 };
                let (x, z) = along(yaw + way, half * pick(seed, 2, 40) / 100);
                out.push(Solid::turned(
                    c(self.at.0 + x),
                    c(self.at.1 + z),
                    c(self.top - self.deep),
                    c(under),
                    c(half * (35 + pick(seed, 3, 20)) / 100),
                    c(wide * (55 + pick(seed, 4, 25)) / 100),
                    Fx::ratio(yaw + pick(seed, 5, 120) - 60, 1000),
                    Material::Rock,
                ));
            }
        }
        out
    }

    /// **Its solids**: one (and, on the line, its crag), or, for a grounded stone taller than a boulder
    /// is drawn (a dozen metres from the bed: what is taller is drawn as a
    /// stem of the lid's kind, `forms::stem`, the heaviest form there is), a
    /// stack of pieces under [`PIECE`] tall each, on the same cone.
    pub fn solids(&self) -> Vec<Solid> {
        let tall = self.top - FOOT;
        if !matches!(self.sort, Sort::Spire) || tall <= PIECE {
            let mut out = vec![self.solid()];
            out.extend(self.crag());
            return out;
        }
        let Form::Disc { r } = self.form else {
            return vec![self.solid()];
        };
        let c = |v: i32| crate::arena::cm(v);
        let n = (tall + PIECE - 1) / PIECE;
        (0..n)
            .map(|k| {
                let (lo, hi) = (FOOT + tall * k / n, FOOT + tall * (k + 1) / n);
                // Each overlaps the one under it, so no seam can be walked.
                let lo = if k == 0 { lo } else { lo - 60 };
                let radius = |y: i32| r + (self.top - y) * self.spread / 1000;
                Solid::round(
                    c(self.at.0),
                    c(self.at.1),
                    c(lo),
                    c(hi),
                    c(radius(lo)),
                    c(radius(hi)),
                    Material::Rock,
                )
            })
            .collect()
    }

    /// The bobbing stone as a drift (travel up from its low place).
    pub fn drift(&self) -> Option<Drift> {
        let bob = self.bob?;
        Some(Drift {
            kind: crate::drift::Kind::Clock,
            hands_speed: true,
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
            Sort::Float | Sort::Bare => self.top - self.spread.max(self.deep),
            Sort::Exit => self.top - 300,
            Sort::Rest | Sort::Shelf => self.top - self.thick().max(self.deep),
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
    /// **The shore** (round 11): the plates a swimmer climbs out onto, round
    /// the foot, in order round it from the south-west.
    pub shore: Vec<usize>,
    /// **The ramps** from the shore up onto the arms: each from a shore
    /// plate, stone by stone, to the foot stone it joins.
    pub ramps: Vec<Route>,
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

/// The squared distance from `p` to the segment `a b`, rounded down.
/// A disc with a second rock locked into its side, as one outline: at each of
/// 32 bearings from the first's middle, the further of the two edges. The
/// second's middle is inside the first, so this is the whole of both.
fn locked(at: (i32, i32), r: i32, (dx, dz, fr): (i32, i32, i32)) -> Vec<P> {
    (0..32)
        .map(|k| {
            let (ux, uz) = along(k * 1000 / 32, 10_000);
            let on = (dx as i64 * ux as i64 + dz as i64 * uz as i64) / 10_000;
            let q =
                on * on - (dx as i64 * dx as i64 + dz as i64 * dz as i64) + fr as i64 * fr as i64;
            let far = if q > 0 { on + q.isqrt() } else { 0 };
            let (x, z) = along(k * 1000 / 32, (r as i64).max(far) as i32);
            (at.0 as i64 + x as i64, at.1 as i64 + z as i64)
        })
        .collect()
}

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
    let near = |v: i64| (-NEAR..=NEAR).contains(&v);
    let o = a[0];
    if !a
        .iter()
        .chain(b)
        .all(|p| near(p.0 - o.0) && near(p.1 - o.1))
    {
        return gap_far(a, b);
    }
    let mut best = i64::MAX;
    for (p, q) in [(a, b), (b, a)] {
        // A circle round `q`: a corner of `p` further from it than the best so
        // far is not looked at.
        let n = q.len() as i64;
        let sum = q.iter().fold((0, 0), |s, v| (s.0 + v.0, s.1 + v.1));
        let mid = (sum.0 / n, sum.1 / n);
        let from_mid = |v: P| {
            let (x, z) = (v.0 - mid.0, v.1 - mid.1);
            x * x + z * z
        };
        let round = q.iter().map(|&v| from_mid(v)).max().unwrap_or(0).isqrt() + 1;
        let first = (0..p.len()).min_by_key(|&i| from_mid(p[i])).unwrap_or(0);
        // The best so far as `far` was last worked out from it, and `far` squared.
        let (mut was, mut far2) = (i64::MAX, i64::MAX);
        for i in 0..p.len() {
            let v = p[(first + i) % p.len()];
            if i > 0 {
                if best != was {
                    let far = best.isqrt() + 1 + round;
                    (was, far2) = (best, far * far);
                }
                if from_mid(v) >= far2 {
                    continue;
                }
            }
            for j in 0..q.len() {
                best = nearer(best, v, q[j], q[(j + 1) % q.len()]);
            }
        }
    }
    best.isqrt() as i32
}

/// How far apart, along an axis, [`gap`]'s outlines may be to be worked in 64
/// bits, centimetres: half of it either way of one corner, so no two corners
/// are more than 30000 apart, two square sums are at most 1.8e9 each, and
/// their product 3.3e18.
const NEAR: i64 = 15_000;

/// The less of `best` and the squared distance, rounded down, from `p` to the
/// segment `a b`; divides only where it is less.
fn nearer(best: i64, p: P, a: P, b: P) -> i64 {
    let (abx, abz) = (b.0 - a.0, b.1 - a.1);
    let (apx, apz) = (p.0 - a.0, p.1 - a.1);
    let len2 = abx * abx + abz * abz;
    let dot = apx * abx + apz * abz;
    let ap2 = apx * apx + apz * apz;
    if len2 == 0 || dot <= 0 {
        best.min(ap2)
    } else if dot >= len2 {
        let (bpx, bpz) = (p.0 - b.0, p.1 - b.1);
        best.min(bpx * bpx + bpz * bpz)
    } else {
        let over = ap2 * len2 - dot * dot;
        // `best` is a distance found already, or no less than `ap2`.
        if over < best.min(ap2 + 1) * len2 {
            over / len2
        } else {
            best
        }
    }
}

/// [`gap`] of two outlines apart, at any distance and in the plainest words:
/// what the quick one is held to.
fn gap_far(a: &[P], b: &[P]) -> i32 {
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
        apart_by(c, o, y, CLEAR) || gap(&grow(c, y), &grow(o, y)) >= CLEAR
    })
}

/// Are two stands `room` apart at height `y` by their middles and their
/// widest alone? Only ever true where the outlines would say so too: it saves
/// drawing them for the many stones nowhere near each other.
fn apart_by(a: &Stand, b: &Stand, y: i32, room: i32) -> bool {
    // The furthest any point of the outline is from the middle, and a little
    // for the rounding of its corners.
    let out = |s: &Stand| match s.form {
        Form::Disc { .. } => s.radius_at(y).max(s.reach()) as i64 + 4,
        Form::Slab { .. } => s.reach() as i64 + 4,
    };
    let (dx, dz) = ((a.at.0 - b.at.0) as i64, (a.at.1 - b.at.1) as i64);
    let need = out(a) + out(b) + room as i64;
    dx * dx + dz * dz >= need * need
}

/// A stand's outline as it is at height `y` (a flared stone is wider down).
fn grow(s: &Stand, y: i32) -> Vec<P> {
    match s.form {
        Form::Disc { .. } if s.flank.2 > 0 => s.poly(),
        Form::Disc { .. } => ring(s.at, s.radius_at(y)),
        _ => s.poly(),
    }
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

/// The pillar under the lookout, from the bed to the lookout's underside, as
/// three stacked pieces of rock, each under a dozen metres (what is higher is a
/// stem of the lid's kind, which flares to twice its width and fills the
/// camera): its floor, its top, and its radius at each, centimetres.
pub const PILLAR: [(i32, i32, i32, i32); 3] = [
    (FOOT, 450, 780, 520),
    (380, 1400, 520, 420),
    (1320, LOOKOUT_TOP - 300, 420, 380),
];

/// The pillar's pieces, as solids.
pub fn pillar() -> Vec<Solid> {
    let c = |v: i32| crate::arena::cm(v);
    PILLAR
        .iter()
        .map(|&(lo, hi, bottom, top)| {
            Solid::round(
                c(CENTRE.0),
                c(CENTRE.1),
                c(lo),
                c(hi),
                c(bottom),
                c(top),
                Material::Rock,
            )
        })
        .collect()
}

/// How far the apron's rim is from a stand's outline, centimetres (negative
/// where they overlap).
pub fn apron_gap(s: &Stand) -> i32 {
    gap(&ring(APRON.0, APRON.1), &s.poly())
}

/// **A lane**: two things standing on the bed whose feet are more than a
/// body across apart (a body is [`tuning::body_radius`] wide on each side of
/// it) and less than this: a way in among them a body wades.
pub const LANE: (i32, i32) = (100, 450);
/// The pillar's radius at the bed.
pub const PILLAR_BED: i32 = {
    let (lo, _, bottom, top) = PILLAR[0];
    bottom - (bottom - top) * (BED - lo) / (PILLAR[0].1 - lo)
};

/// Does a stand's foot stand on the bed (and so have a foot to be near)?
fn on_the_bed(s: &Stand) -> bool {
    matches!(s.sort, Sort::Boulder | Sort::Spire)
}

/// **No lane in among the foot's stones**: is a new stand's foot at the bed
/// either under [`LANE`]'s least from every other's (they meet) or over its
/// most? What is hung leaves the bed open and is not asked.
fn lane_free(c: &Stand, made: &[Stand]) -> bool {
    if !on_the_bed(c) {
        return true;
    }
    let r = c.radius_at(BED);
    let open = |between: i32| !(LANE.0 < between && between < LANE.1);
    open(dist(c.at, CENTRE) - r - PILLAR_BED)
        && made
            .iter()
            .filter(|o| on_the_bed(o))
            .all(|o| open(dist(c.at, o.at) - r - o.radius_at(BED)))
}

/// Where a walker on the apron jumps onto a stone from: a hop short of it,
/// toward the apron's middle.
fn first_pad(s: &Stand) -> (i32, i32) {
    let (x, z) = APRON.0;
    let d = dist(s.at, (x, z)).max(1);
    let far = s.radius_at(APRON.2) + 450;
    (
        s.at.0 + (x - s.at.0) * far / d,
        s.at.1 + (z - s.at.1) * far / d,
    )
}

/// A stone of the foot: on the bed, flared, if it is low; hung, if it is
/// high.
fn foot_stone(seed: u32, k: u32, at: (i32, i32), top: i32, form: Form) -> Stand {
    let low = top <= GROUND_TOP;
    Stand {
        at,
        top,
        form,
        tier: Tier::Foot,
        sort: if low { Sort::Boulder } else { Sort::Float },
        spread: if low {
            FLARE.0 + pick(seed, 200 + k, FLARE.1)
        } else {
            PLATE.0 + pick(seed, 200 + k, PLATE.1)
        },
        bob: None,
        flank: (0, 0, 0),
        deep: 0,
    }
}

/// **The foot's arm**, and the lookout it climbs to: a broad low boulder at
/// the apron's rim, a step up from it, a few more on the bed, and above them
/// hung stones winding up round the lookout.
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
        flank: (0, 0, 0),
        deep: 0,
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
        flank: (0, 0, 0),
        deep: 0,
    };
    stands.push(pillar);
    stands.push(lookout);
    let look = stands.len() - 1;
    let mut arms = Vec::new();
    for arm in 0..ARMS {
        let seed = 0xA400 + arm as u32 * 31;
        // The stones of the arm, bottom to top, by where they stand on it:
        // the first at its start (the apron's rim) and each the nearest
        // place along it that its own size and a gap of its own put it, as
        // far as the arm goes.
        let mut at: Vec<((i32, i32), Form)> = Vec::new();
        let mut s = 0;
        let mut k = 0u32;
        loop {
            let form = disc(seed, 100 + k);
            if let Some(&(pa, pf)) = at.last() {
                let (r_prev, r_this) = match (pf, form) {
                    (Form::Disc { r: a }, Form::Disc { r: b }) => (a, b),
                    _ => (0, 0),
                };
                let g = GAP_LEAST + pick(seed, 300 + k, GAP_SPREAD);
                let want = r_prev + r_this + g;
                while s <= 10000 && dist(on_arm(arm, s), pa) < want {
                    s += 20;
                }
                if s > 10000 || k > 24 {
                    break;
                }
            }
            at.push((on_arm(arm, s), form));
            k += 1;
        }
        assert!(at.len() >= 10, "the foot's arm has {} stones", at.len());
        // The first stone is broad (6.4 to 8 m across), a hand over the apron;
        // the second a plain step up; the rest share what is left.
        let top0 = APRON.2 + FIRST_RISE;
        let step = 230 + pick(seed, 400, 50);
        let n = at.len();
        let mut rise = rises_capped(seed, n - 1, LOOKOUT_TOP - top0 - step);
        // The third step stands on the bed too (a boulder, so its sides
        // show from below, not a hung plate seen as a dark disc): its top is
        // no higher than [`GROUND_TOP`], and what it gives up goes to the
        // hops above it.
        let over = rise[0] - (GROUND_TOP - (top0 + step)).max(150);
        if over > 0 {
            rise[0] -= over;
            let mut left = over;
            for r in rise.iter_mut().skip(1) {
                let take = left.min(TIER_RISE - 8 - *r).max(0);
                *r += take;
                left -= take;
            }
            assert!(left == 0, "the foot's rises have no room for {left}");
        }
        let mut tops = vec![top0, top0 + step];
        for r in rise.iter().take(n - 2) {
            tops.push(tops.last().unwrap() + r);
        }
        at[0].1 = Form::Disc {
            r: 320 + pick(seed, 401, 80),
        };
        let mut route = Vec::new();
        for (j, ((p, form), top)) in at.iter().zip(&tops).enumerate() {
            let spot = *p;
            let mut made = None;
            // Nudged outward a little at a time until it is clear of the
            // others (the first, both ways, to be where the apron's rim is).
            for t in (0..=12i32).flat_map(|n| [n, -n]) {
                let (bx, bz) = (spot.0 - CENTRE.0, spot.1 - CENTRE.1);
                let len = dist(spot, CENTRE).max(1);
                let push = t * 90;
                let cand_at = (spot.0 + bx * push / len, spot.1 + bz * push / len);
                let cand = foot_stone(seed, j as u32, cand_at, *top, *form);
                let mut skip: Vec<usize> = route.last().copied().into_iter().collect();
                let last = j + 1 == at.len();
                if last {
                    // The last stone is the lookout's own: it is its hop away,
                    // not [`CLEAR`] of it.
                    skip.extend([look - 1, look]);
                }
                let in_lane = cand_at.1 + cand.radius_at(*top) < WATER_Z - 300;
                let to_look = gap(&cand.poly(), &stands[look].poly());
                let to_apron = apron_gap(&cand);
                let ok = clear_of(&cand, stands, &skip)
                    && lane_free(&cand, stands)
                    && (!last || (150..=TIER_RUN - 30).contains(&to_look))
                    && (j != 0 || (100..=TIER_RUN - 120).contains(&to_apron));
                if in_lane && ok {
                    made = Some(cand);
                    break;
                }
            }
            let s = made.unwrap_or_else(|| panic!("the foot's arm {arm} has no room at stone {j}"));
            stands.push(s);
            route.push(stands.len() - 1);
        }
        // Widened where they stand, a hand at a time, so no stone moves.
        for j in 1..route.len() {
            loop {
                let (i, prev) = (route[j], route[j - 1]);
                let next = route.get(j + 1).copied().unwrap_or(look);
                // A boulder keeps its size: it is the bed's and the shore's.
                let (Form::Disc { r }, Sort::Float) = (stands[i].form, stands[i].sort) else {
                    break;
                };
                let mut cand = stands[i];
                cand.form = Form::Disc { r: r + 10 };
                let poly = cand.poly();
                let near = gap(&poly, &stands[prev].poly()).min(gap(&poly, &stands[next].poly()));
                // Open sky over where a walker on the apron jumps from.
                let open = [first_pad(&stands[route[0]]), WEST_PAD, EAST_PAD]
                    .iter()
                    .all(|&p| dist(cand.at, p) >= r + 10);
                if r + 10 > EASY_R
                    || near < EASY_GAP
                    || !open
                    || !clear_of(&cand, stands, &[prev, i, next, look - 1])
                {
                    break;
                }
                stands[i] = cand;
            }
        }
        for &(j, x, z, top, r) in &UPPER {
            let s = &mut stands[route[j]];
            (s.at, s.top, s.form) = ((x, z), top, Form::Disc { r });
        }
        // **The braid**: a bypass beside some of the arm's hops, a stone a
        // hop from both its ends, of a height between theirs, off to one
        // side of the line: a body may take it or not, so the way up is
        // many ways.
        let on_arm: Vec<usize> = route.clone();
        for (j, pair) in on_arm.windows(2).enumerate() {
            if pick(seed, 700 + j as u32, 100) >= BRAID_PCT || UPPER_PAIRS.contains(&j) {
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
            let form = Form::Disc {
                r: R_LEAST + 40 + pick(seed, 800 + j as u32, R_SPREAD - 40),
            };
            let share = if j == 0 {
                BRAID_LOW
            } else {
                30 + pick(seed, 720 + j as u32, 40)
            };
            let top = a.top + (b.top - a.top) * share / 100;
            let mut made = None;
            'sides: for sd in [side, -side] {
                for h in (560..=1000).step_by(20) {
                    let at = (mid.0 + sd * (-cz) * h / n, mid.1 + sd * cx * h / n);
                    let cand = foot_stone(seed, 50 + j as u32, at, top, form);
                    let (ga, gb) = (gap(&a.poly(), &cand.poly()), gap(&b.poly(), &cand.poly()));
                    let lane = at.1 + cand.radius_at(BED) < WATER_Z - 300;
                    if lane
                        && (GAP_LEAST..=TIER_RUN - 30).contains(&ga)
                        && (GAP_LEAST..=TIER_RUN - 30).contains(&gb)
                        && clear_of(&cand, stands, pair)
                        && lane_free(&cand, stands)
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
        // **The west step**: a second first step on the apron's west side, so
        // a walker who comes in from the west or the south-west meets a low
        // broad stone too. A level hop from the first stone, then the same
        // way up. Searched from the south-west round to the west for the
        // first place that is a hand from the apron's rim, a hop from the
        // first stone, clear of everything and no lane.
        let first = route[0];
        let top0 = stands[first].top;
        let mut west = None;
        'west: for bearing in (WEST_BEARING.0..=WEST_BEARING.1).rev().step_by(10) {
            for far in (900..=1700).step_by(20) {
                let (x, z) = along(bearing, far);
                let (ax, az) = APRON.0;
                let at = (ax + x, az + z);
                let form = Form::Disc {
                    r: 320 + pick(seed, 450, 80),
                };
                let cand = foot_stone(seed, 60, at, top0, form);
                let g = gap(&cand.poly(), &stands[first].poly());
                if (100..=TIER_RUN - 120).contains(&apron_gap(&cand))
                    && (CLEAR..=TIER_RUN - 30).contains(&g)
                    && at.1 + cand.radius_at(BED) < WATER_Z - 300
                    && clear_of(&cand, stands, &[])
                    && lane_free(&cand, stands)
                {
                    west = Some(cand);
                    break 'west;
                }
            }
        }
        let west = west.expect("the foot has no room for a west step");
        stands.push(west);
        let mut by_west = vec![stands.len() - 1];
        by_west.extend(route.iter().copied());
        route.push(look);
        by_west.push(look);
        arms.push(Route {
            name: "the spiral",
            stands: route,
        });
        arms.push(Route {
            name: "the west step",
            stands: by_west,
        });
    }
    (arms, look)
}

/// **The spires about the foot**: tall, behind it and beside it, never on
/// the apron's side. Scenery the Novice does not climb (each is higher than
/// the lookout), so the way up is read against something.
fn loose(stands: &mut Vec<Stand>) {
    let mut made = 0;
    let mut k = 0u32;
    while made < LOOSE && k < 1500 {
        k += 1;
        let seed = 0xB500 + k * 13;
        // From the lookout: north and east of it only, behind the foot as a
        // walker sees it from the west or the south, never to the west or
        // the south of it (round 10).
        let (x, z) = along(
            SPIRE_BEARING.0 + pick(seed, 1, SPIRE_BEARING.1 - SPIRE_BEARING.0),
            SPIRE_FAR.0 + pick(seed, 2, SPIRE_FAR.1),
        );
        let at = (CENTRE.0 + x, CENTRE.1 + z);
        let top = LOOKOUT_TOP + 300 + pick(seed, 4, SPIRE_OVER);
        let r = R_LEAST + pick(seed, 5, 90);
        let s = Stand {
            at,
            top,
            form: Form::Disc { r },
            tier: Tier::Foot,
            sort: Sort::Spire,
            spread: 60 + pick(seed, 6, 60),
            bob: None,
            flank: (0, 0, 0),
            deep: 0,
        };
        if at.1 + s.radius_at(BED) < WATER_Z - 400
            && dist(at, AXIS) > 1900
            && clear_of(&s, stands, &[])
            && lane_free(&s, stands)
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
        flank: (0, 0, 0),
        deep: 0,
    }
}

/// **The line's stones**, lowest first, as they fell and hung: `x`, `z`, top,
/// a disc's radius or a slab's half length, a slab's half width (0 for a
/// disc), its yaw (thousandths of a turn), how thick, how deep what hangs
/// under it goes, the rock locked into its side (`dx`, `dz`, radius), and
/// whether it is one to rest on. Laid out by a search offline
/// (`docs/world/coil14/README.md`) under the rules the tests ask: every hop a
/// Novice's, what is under a slip is deep water or a stone of the line a
/// free fall or little more below, the next stone in sight, head room to
/// jump. Level data: move a stone and run `underfall_line_falls`.
#[rustfmt::skip]
#[allow(clippy::type_complexity)]
const FALLEN: &[(i32, i32, i32, i32, i32, i32, i32, i32, (i32, i32, i32), bool)] = &[
    //FALLEN
    (-747, 55696, 2550, 282, 214, 555, 71, 0, (0, 0, 0), false),
    (-1560, 56180, 2700, 270, 0, 0, 123, 237, (200, 130, 120), false),
    (-1681, 57045, 2851, 186, 0, 0, 101, 242, (0, 0, 0), false),
    (-2219, 57531, 3001, 223, 0, 0, 157, 268, (0, 0, 0), false),
    (-2830, 57258, 3151, 231, 0, 0, 71, 0, (0, 0, 0), false),
    (-2837, 58052, 3393, 238, 0, 0, 169, 263, (0, 0, 0), false),
    (-3609, 57485, 3639, 364, 303, 25, 212, 0, (0, 0, 0), true),
    (-2634, 57197, 3880, 165, 0, 0, 137, 227, (0, 0, 0), false),
    (-2622, 57953, 4123, 262, 0, 0, 138, 203, (0, 0, 0), false),
    (-3203, 57303, 4373, 284, 0, 0, 71, 0, (0, 0, 0), false),
    (-3895, 57806, 4603, 228, 0, 0, 125, 372, (0, 0, 0), false),
    (-3236, 57990, 4842, 240, 0, 0, 163, 257, (0, 0, 0), false),
    (-3457, 57229, 5086, 401, 209, 967, 72, 0, (0, 0, 0), false),
    (-4232, 56630, 5324, 206, 0, 0, 77, 183, (-201, 3, 142), false),
    (-3890, 55934, 5560, 209, 155, 207, 172, 0, (0, 0, 0), true),
    (-3555, 56606, 5810, 248, 0, 0, 127, 284, (0, 0, 0), false),
    (-3531, 57236, 6047, 165, 0, 0, 76, 286, (0, 0, 0), false),
    (-4052, 56752, 6296, 245, 0, 0, 153, 210, (0, 0, 0), false),
    (-3607, 56251, 6546, 206, 0, 0, 98, 232, (0, 0, 0), false),
    (-3936, 55667, 6796, 231, 0, 0, 138, 297, (0, 0, 0), false),
    (-3670, 54891, 7045, 210, 0, 0, 145, 332, (0, 0, 0), false),
    (-3398, 55529, 7291, 185, 0, 0, 160, 290, (0, 0, 0), false),
    (-4137, 55645, 7541, 268, 0, 0, 89, 141, (0, 0, 0), false),
    (-4228, 54808, 7755, 170, 329, 309, 187, 0, (0, 0, 0), true),
    (-3953, 54143, 7945, 217, 0, 0, 93, 284, (-160, 17, 147), false),
    (-3573, 54810, 8172, 212, 0, 0, 89, 157, (0, 0, 0), false),
    (-4166, 54887, 8380, 382, 155, 767, 61, 0, (0, 0, 0), false),
    (-3404, 53925, 8582, 430, 161, 293, 62, 330, (0, 0, 0), false),
    (-3637, 54886, 8829, 235, 211, 550, 100, 0, (0, 0, 0), false),
    (-3038, 54415, 9075, 195, 0, 0, 164, 256, (0, 0, 0), false),
    (-3657, 54068, 9297, 249, 186, 364, 98, 0, (0, 0, 0), false),
    (-3629, 54871, 9547, 170, 155, 245, 128, 0, (0, 0, 0), true),
    (-3194, 54299, 9720, 212, 155, 372, 93, 0, (0, 0, 0), false),
    (-2277, 54292, 9926, 430, 330, 768, 141, 0, (0, 0, 0), false),
    (-3171, 54826, 10079, 269, 0, 0, 120, 156, (0, 0, 0), false),
    (-3297, 55569, 10233, 267, 0, 0, 89, 217, (0, 0, 0), false),
    (-2480, 55119, 10389, 316, 0, 0, 57, 0, (0, 0, 0), false),
    (-2935, 54411, 10563, 213, 0, 0, 110, 165, (0, 0, 0), false),
    (-2369, 54189, 10810, 177, 0, 0, 162, 209, (0, 0, 0), false),
    (-2747, 54962, 11041, 235, 287, 762, 146, 0, (0, 0, 0), true),
    (-2312, 55854, 11245, 275, 0, 0, 129, 261, (191, -90, 216), false),
    (-3116, 55576, 11420, 209, 0, 0, 102, 177, (0, 0, 0), false),
    (-2461, 55240, 11670, 170, 243, 113, 82, 0, (0, 0, 0), false),
    (-2234, 56121, 11920, 235, 0, 0, 130, 139, (0, 0, 0), false),
    (-2895, 56056, 12170, 215, 0, 0, 130, 272, (0, 0, 0), false),
    (-3066, 55448, 12420, 165, 155, 745, 84, 0, (0, 0, 0), false),
    (-2497, 55926, 12670, 252, 0, 0, 94, 135, (0, 0, 0), false),
    (-2446, 56720, 12920, 206, 0, 0, 113, 148, (0, 0, 0), false),
    (-2122, 57602, 13170, 170, 330, 885, 231, 0, (0, 0, 0), true),
    (-1298, 57800, 13420, 225, 0, 0, 140, 268, (0, 0, 0), false),
    (-341, 57858, 13670, 374, 195, 80, 207, 0, (0, 0, 0), false),
    (669, 57962, 13881, 255, 0, 0, 127, 177, (0, 0, 0), false),
    (110, 57325, 14070, 323, 0, 0, 70, 0, (0, 0, 0), false),
    (-548, 57859, 14320, 252, 0, 0, 130, 120, (0, 0, 0), false),
    (-1371, 57884, 14545, 223, 0, 0, 167, 352, (0, 0, 0), false),
    (-479, 57186, 14697, 430, 247, 959, 127, 0, (0, 0, 0), true),
    (190, 57856, 14856, 300, 251, 876, 190, 260, (0, 0, 0), false),
    (-615, 58073, 15091, 217, 0, 0, 121, 214, (0, 0, 0), false),
    (-361, 57428, 15331, 261, 254, 307, 134, 0, (0, 0, 0), false),
    (-1204, 57590, 15492, 222, 0, 0, 102, 244, (0, 0, 0), false),
    (-962, 56589, 15716, 341, 231, 885, 114, 0, (0, 0, 0), false),
    (-674, 57363, 15961, 187, 0, 0, 91, 130, (0, 0, 0), false),
    (-251, 57880, 16111, 224, 179, 381, 121, 0, (0, 0, 0), false),
    (-1095, 57621, 16261, 226, 0, 0, 80, 0, (0, 0, 0), false),
    (-849, 56770, 16411, 345, 0, 0, 77, 0, (0, 0, 0), false),
    (-1753, 56955, 16645, 267, 0, 0, 90, 158, (-22, 146, 207), false),
    (-1521, 56153, 16828, 301, 0, 0, 119, 240, (0, 0, 0), false),
    (-973, 56892, 17078, 170, 285, 899, 74, 0, (0, 0, 0), false),
    (-1374, 57359, 17254, 214, 0, 0, 147, 264, (0, 0, 0), false),
    (-1819, 56727, 17486, 264, 0, 0, 147, 267, (0, 0, 0), false),
    (-996, 56419, 17732, 345, 0, 0, 55, 0, (0, 0, 0), false),
    (-1505, 57248, 17980, 242, 0, 0, 93, 133, (-189, -3, 160), false),
    (-1754, 56492, 18230, 215, 0, 0, 116, 144, (0, 0, 0), false),
    (-1033, 56630, 18480, 203, 0, 0, 99, 160, (-121, 126, 100), false),
    (-1659, 56939, 18730, 213, 0, 0, 88, 0, (0, 0, 0), false),
];

/// **The main line**, from [`FALLEN`], and the exit it ends at.
fn main_line(stands: &mut Vec<Stand>) -> (Vec<usize>, Stand) {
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
        flank: (0, 0, 0),
        deep: 0,
    };
    let line = FALLEN
        .iter()
        .map(|&(x, z, top, a, b, yaw, thick, deep, flank, rest)| {
            let form = if b == 0 {
                Form::Disc { r: a }
            } else {
                Form::Slab {
                    half: a,
                    wide: b,
                    yaw,
                }
            };
            let sort = if rest {
                Sort::Rest
            } else if b == 0 {
                Sort::Float
            } else {
                Sort::Shelf
            };
            stands.push(Stand {
                flank,
                deep,
                ..hung((x, z), top, form, Tier::Line, sort, thick)
            });
            stands.len() - 1
        })
        .collect();
    (line, exit)
}

/// How far under a stone of the line a branch may lie in the way of a slip off
/// it (a fall further than this onto rock costs 150 hp or more), and how near
/// in the plan is "in the way".
const SLIP_DEEP: i32 = 1400;
const SLIP_WIDE: i32 = 200;

/// Does a stone of the line hang in the way of a jump from `a` to `b` (a
/// spring's arc goes high)?
fn over_the_jump(a: &Stand, b: &Stand, stands: &[Stand], line: &[usize]) -> bool {
    let (dx, dz) = (b.at.0 - a.at.0, b.at.1 - a.at.1);
    line.iter().any(|&i| {
        let l = &stands[i];
        l.bottom() < b.high() + 600
            && l.high() > a.top - 100
            && (0..=8).any(|k| {
                let p = (a.at.0 + dx * k / 8, a.at.1 + dz * k / 8);
                dist(p, l.at) < l.reach() + 120
            })
            && l.at != a.at
    })
}

/// Would `s` be what a slip off a stone of the line, high over it, comes down on?
fn under_a_slip(s: &Stand, stands: &[Stand], line: &[usize]) -> bool {
    line.iter().any(|&i| {
        let l = &stands[i];
        l.top - s.top > SLIP_DEEP && gap(&l.poly(), &s.poly()) < SLIP_WIDE
    })
}

/// **A bonus branch**, off the main line at `from`: a side climb at the
/// out-of-reach rule (or the absurd), outward from the line's axis, to a
/// ledge. `steps` is the pattern: `Some(false)` a stone or a root, `Some(true)`
/// a bobbing pair, `None` an absurd stone; the ledge is the last, a slab.
fn branch(
    stands: &mut Vec<Stand>,
    name: &'static str,
    (from, line): (usize, &[usize]),
    steps: &[Option<bool>],
    roots: bool,
    seed0: u32,
) -> Result<Branch, String> {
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
        // Nobody makes an absurd rise from any run, so a bare stone may
        // stand well out, clear of the line's own.
        let top_run = if bare || bare_ledge {
            REACH_RUN + 1500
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
                flank: (0, 0, 0),
                deep: 0,
            }
        };
        let mut found: Option<(Vec<Stand>, i32, (i32, i32))> = None;
        'search: for off in (0..=40).flat_map(|k| [k * 25, -k * 25]) {
            let hdg = heading + off;
            for d in (500..=3200).step_by(50) {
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
                    if !fits
                        || group.iter().any(|s| under_a_slip(s, stands, line))
                        || group.iter().any(|s| {
                            s.high() > LID_TOP - 200
                                || !(bare || bare_ledge)
                                    && before
                                        .iter()
                                        .any(|&p| over_the_jump(&stands[p], s, stands, line))
                        })
                    {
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
        let Some((group, hdg, c)) = found else {
            return Err(format!("no room for {name}, level {lv}"));
        };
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
    Ok(Branch { name, from, levels })
}

/// The branches off the line, and what is at each one's top, each from its
/// place in [`BRANCH_AT`].
fn branches(stands: &mut Vec<Stand>, line: &[usize]) -> Result<Vec<Branch>, String> {
    let steps: Vec<Option<bool>> = BRANCH_FLOATS.iter().map(|&p| Some(p)).collect();
    let plans: [(&'static str, &[Option<bool>], bool, u32); 3] = [
        ("the root climb", &[Some(false); BRANCH_ROOTS], true, 0xE100),
        ("the floating stones", &steps, false, 0xE300),
        ("the bare stones", &[None; BRANCH_BARE], false, 0xE500),
    ];
    plans
        .into_iter()
        .zip(BRANCH_AT)
        .map(|((name, steps, roots, seed), (at, attempt))| {
            let seed = seed + attempt * 0x1100;
            branch(stands, name, (line[at], line), steps, roots, seed)
        })
        .collect()
}

/// A plate of the shore or a ramp: hung at `top`, [`SHORE_PLATE`] thick.
fn plate(at: (i32, i32), top: i32, r: i32) -> Stand {
    hung(
        at,
        top,
        Form::Disc { r },
        Tier::Foot,
        Sort::Float,
        SHORE_PLATE,
    )
}

/// The innermost place along `bearing` from the lookout a plate of `r` and
/// `top` is clear of everything (what the others have made, the apron's top):
/// walking in from far off, so it is the foot's outline at the water.
fn shore_place(
    stands: &[Stand],
    core: &[Stand],
    bearing: i32,
    top: i32,
    r: i32,
) -> Option<(i32, i32)> {
    let mut best = None;
    for d in (900..=3200).rev().step_by(10) {
        let (x, z) = along(bearing, d);
        let at = (CENTRE.0 + x, CENTRE.1 + z);
        let c = plate(at, top, r);
        if clear_of(&c, core, &[]) && apron_gap(&c) >= 100 {
            best = Some(at);
        } else if best.is_some() {
            break;
        }
    }
    best.filter(|&at| clear_of(&plate(at, top, r), stands, &[]))
}

/// A boulder of the foot that stands beside `beside`, at `top`: the nearest
/// place along bearings from `from` round it (alternating either side) that is
/// a hop from it, clear of everything and no wading lane.
fn boulder_beside(
    stands: &[Stand],
    beside: usize,
    top: i32,
    seed: u32,
    from: i32,
) -> Option<Stand> {
    let b = &stands[beside];
    let r = R_LEAST + 40 + pick(seed, 1, R_SPREAD - 40);
    for off in (0..=RAMP_ROUND / 5).flat_map(|k| [k * 5, -k * 5]) {
        for far in (b.radius_at(top) + r..=b.radius_at(top) + r + 800).step_by(10) {
            let (x, z) = along(from + off, far);
            let at = (b.at.0 + x, b.at.1 + z);
            let c = foot_stone(seed, 90, at, top, Form::Disc { r });
            let g = gap(&b.poly(), &c.poly());
            if (CLEAR..=TIER_RUN - 30).contains(&g)
                && at.1 + c.radius_at(BED) < WATER_Z - 300
                && apron_gap(&c) >= 100
                && clear_of(&c, stands, &[])
                && lane_free(&c, stands)
            {
                return Some(c);
            }
        }
    }
    None
}

/// A plate's radius and top, by hash.
fn shore_size(seed: u32) -> (i32, i32) {
    (
        SHORE_R.0 + pick(seed, 1, SHORE_R.1),
        SHORE_TOP.0 + pick(seed, 2, SHORE_TOP.1),
    )
}

/// **The shore, and the ramps off it**: the ring first (each plate a hop from
/// the last, walked round the foot from the south-west by the bearing from
/// the lookout until the land or the sweep's end), then what joins it to the
/// arms.
fn shore(stands: &mut Vec<Stand>) -> (Vec<usize>, Vec<Route>) {
    // The north ramp: two boulders up the tallest low boulder's side (the
    // third step of the arm), so the plates that come round to them reach
    // it in three hops.
    let arm_third = (0..stands.len())
        .filter(|&i| stands[i].sort == Sort::Boulder)
        .max_by_key(|&i| stands[i].top)
        .expect("the foot has boulders");
    let first = SHORE_TOP.0 + SHORE_TOP.1 + RAMP_FIRST;
    let second = first + RAMP_RISE;
    let two = boulder_beside(stands, arm_third, second, 0xF900, RAMP_FROM)
        .expect("the foot has no room for the north ramp's second boulder");
    stands.push(two);
    let two_at = stands.len() - 1;
    let one = boulder_beside(stands, two_at, first, 0xF910, RAMP_FROM)
        .expect("the foot has no room for the north ramp's first boulder");
    stands.push(one);
    let ramp = vec![stands.len() - 1, two_at, arm_third];
    // The foot's own stones on the bed (the spire stands out in the lake on
    // its own, and the hung ones are overhead).
    let core: Vec<Stand> = stands
        .iter()
        .filter(|s| matches!(s.sort, Sort::Boulder | Sort::Pillar))
        .copied()
        .collect();
    let mut ring: Vec<usize> = Vec::new();
    let first = {
        let (r, top) = shore_size(0xF100);
        let mut b = SHORE_SWEEP.0;
        loop {
            if let Some(at) = shore_place(stands, &core, b, top, r) {
                break plate(at, top, r);
            }
            b -= SHORE_STEP;
            assert!(b > SHORE_SWEEP.1, "the shore has no place to start");
        }
    };
    stands.push(first);
    ring.push(stands.len() - 1);
    // Then round the foot's edge: each the next plate a hop from the last,
    // hugging the foot's outline (2.5 to 4 m from its nearest stone on the
    // bed, at the plate's own height), the furthest round the lookout it can
    // go, until the land.
    for k in 1..40u32 {
        let (r, top) = shore_size(0xF100 + k * 17);
        let prev = stands[*ring.last().unwrap()];
        let Form::Disc { r: rp } = prev.form else {
            unreachable!()
        };
        let from = bearing_of(prev.at.0 - CENTRE.0, prev.at.1 - CENTRE.1);
        let mut best: Option<(i32, Stand)> = None;
        // Hugging as tight as it can be: a wider band only where the
        // outline turns away from it.
        for band in [60, 150, 300] {
            for g in [CLEAR, CLEAR + 40, CLEAR + 80] {
                for ang in (0..1000).step_by(8) {
                    let (x, z) = along(ang, rp + r + g);
                    let c = plate((prev.at.0 + x, prev.at.1 + z), top, r);
                    let went =
                        (from - bearing_of(c.at.0 - CENTRE.0, c.at.1 - CENTRE.1)).rem_euclid(1000);
                    let hug = core
                        .iter()
                        .map(|o| gap(&grow(&c, c.top), &grow(o, c.top.min(o.top))))
                        .min()
                        .unwrap_or(i32::MAX);
                    if (1..=150).contains(&went)
                        && hug <= CLEAR + band
                        && apron_gap(&c) >= 100
                        && c.at.1 + r < WATER_Z - 300
                        && clear_of(&c, stands, &[])
                        && best.as_ref().is_none_or(|b| went > b.0)
                    {
                        best = Some((went, c));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        let Some((_, c)) = best else { break };
        stands.push(c);
        ring.push(stands.len() - 1);
        if apron_gap(&c) <= TIER_RUN - 30 {
            break;
        }
    }
    (
        ring,
        vec![Route {
            name: "the north ramp",
            stands: ramp,
        }],
    )
}

/// **The course**, made once.
pub fn course() -> &'static Course {
    static COURSE: std::sync::OnceLock<Course> = std::sync::OnceLock::new();
    crate::lazy::table(&COURSE, || build(super::seam::LAID))
}

/// **The climb as it was before the one-minute one**, built afresh: what one
/// revert, or `seam::LAID` false, brings back. For its own test.
pub fn old() -> Course {
    build(false)
}

fn build(laid_out: bool) -> Course {
    let mut stands = Vec::new();
    let (arms, lookout) = foot(&mut stands);
    let footing = stands.len();
    loose(&mut stands);
    // The shore is the foot's alone, so it is made before what hangs over it.
    let (shore, ramps) = shore(&mut stands);
    // The plate at the cap's place stands higher.
    let near = shore
        .iter()
        .copied()
        .min_by_key(|&i| dist(stands[i].at, CAP.0))
        .expect("the foot has a shore");
    stands[near].top = CAP.1;
    // **The one-minute climb** takes the line's place (`super::seam`):
    // the one place that swaps it in.
    if laid_out {
        return laid(
            Course {
                stands,
                arms,
                lookout,
                shore,
                ramps,
                line: Vec::new(),
                exit: way_out(),
                branches: Vec::new(),
                marks: Vec::new(),
            },
            footing,
        );
    }
    let (line, exit) = main_line(&mut stands);
    let branches =
        branches(&mut stands, &line).unwrap_or_else(|e| panic!("the branches off the line: {e}"));
    let mut marks = Vec::new();
    let mut ledge = |at: (i32, i32), top: i32, cache: bool| {
        marks.push(Mark {
            spot: Spot::Lit,
            at: (at.0 + 130, top, at.1 + 130),
        });
        marks.push(Mark {
            spot: Spot::Dark,
            at: (at.0 - 130, top, at.1 + 130),
        });
        if cache {
            marks.push(Mark {
                spot: Spot::Cache,
                at: (at.0 - 130, top, at.1 - 130),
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
        shore,
        ramps,
        line,
        exit,
        branches,
        marks,
    }
}

/// West of this and north of that, map centimetres, the old foot's boulders
/// go when the one-minute climb is laid: they look like steps beside the first
/// ones and lead nowhere.
const WEST_OF: i32 = -500;
const NORTH_OF: i32 = 54500;
/// **The decoys about the first step** (`docs/world/climb27/README.md`), by
/// where they stood: the old west step, as high as the first step itself; the
/// three boulders north of the start, which made a finished stair to nowhere
/// (the great one on top drew both blind walkers); and the flat plates of the
/// shore on the start's side. **Kept**: the plate `water_exits` wades up to
/// ([`CAP`]), lower than the grass.
const DECOYS: [(i32, i32); 14] = [
    (-785, 53721),
    (-83, 56313),
    (860, 56372),
    (1801, 56490),
    (1273, 54719),
    (-1567, 53983),
    (-2163, 54463),
    (-2260, 55838),
    (-1610, 56114),
    (-1076, 56668),
    (-548, 57216),
    (196, 57291),
    (978, 57251),
    (2332, 55704),
];

/// **Where the old foot's stones that were taken away stood**, and how far
/// out each went: the spray's field keeps off these as it did when they
/// stood, or new square blocks come up out of the lake in their places.
pub const TAKEN: [((i32, i32), i32); 15] = [
    ((-813, 54739), 520),
    ((-785, 53721), 380),
    ((-83, 56313), 560),
    ((860, 56372), 390),
    ((1801, 56490), 430),
    ((1273, 54719), 260),
    ((-1567, 53983), 260),
    ((-2163, 54463), 260),
    ((-2260, 55838), 260),
    ((-1610, 56114), 260),
    ((-1076, 56668), 260),
    ((-548, 57216), 260),
    ((196, 57291), 260),
    ((978, 57251), 260),
    ((2332, 55704), 260),
];

/// How much the climb's first step widens downward, thousandths.
const FIRST_FLARE: i32 = 100;

/// Where the one-minute climb lets a fighter off, on the lid.
fn way_out() -> Stand {
    let ((x, z), half) = super::seam::OUT;
    let form = Form::Slab {
        half,
        wide: half,
        yaw: 0,
    };
    hung((x, z), LID_TOP, form, Tier::Line, Sort::Exit, 0)
}

/// **The one-minute climb** (`super::seam`, `docs/world/climb25/README.md`),
/// on the old foot: the pillar, the lookout on it, the spires, the hung stones
/// of the foot's arm (the first `footing` stands' floats) and the boulders
/// where the new steps are taken away, the line is the seam's stones, and no
/// branch leaves it. The slabs that carry from rest to rest are drifts.
fn laid(mut c: Course, footing: usize) -> Course {
    let gone: Vec<bool> = (0..c.stands.len())
        .map(|i| {
            let s = &c.stands[i];
            matches!(s.sort, Sort::Pillar | Sort::Lookout | Sort::Spire)
                || DECOYS.contains(&s.at)
                || i < footing
                    && (s.sort == Sort::Float
                        || (s.sort == Sort::Boulder && s.at.0 < WEST_OF && s.at.1 > NORTH_OF))
        })
        .collect();
    // Each kept stand's new place.
    let mut to = vec![0; c.stands.len()];
    let mut kept = Vec::new();
    for (i, s) in c.stands.iter().enumerate() {
        to[i] = kept.len();
        if !gone[i] {
            kept.push(*s);
        }
    }
    let keep =
        |v: &[usize]| -> Vec<usize> { v.iter().filter(|&&i| !gone[i]).map(|&i| to[i]).collect() };
    for r in c.arms.iter_mut().chain(c.ramps.iter_mut()) {
        r.stands = keep(&r.stands);
    }
    c.shore = keep(&c.shore);
    c.stands = kept;
    // With no lookout, what asks for the foot's top is given the first rest.
    let first_rest = &super::seam::RESTS[0];
    for s in &super::seam::STONES {
        let (form, sort) = if s.wide == 0 {
            (Form::Disc { r: s.half }, Sort::Float)
        } else {
            let form = Form::Slab {
                half: s.half,
                wide: s.wide,
                yaw: s.yaw,
            };
            (form, Sort::Shelf)
        };
        // The first step stands on the bed, like a boulder that rolled
        // there: nothing hangs over its lips for a swimmer to catch under.
        let (sort, deep) = if s.at == super::seam::STONES[0].at {
            (Sort::Boulder, FIRST_FLARE)
        } else {
            (sort, s.deep)
        };
        if s.at == first_rest.at && s.top == first_rest.top {
            c.lookout = c.stands.len();
        }
        c.line.push(c.stands.len());
        let mut stand = hung(s.at, s.top, form, Tier::Line, sort, deep);
        if sort == Sort::Boulder {
            (stand.spread, stand.deep) = (deep, 0);
        }
        c.stands.push(stand);
    }
    // **Light means "this way" and nothing else**: no crystal, lit or dark,
    // on the lookout or a ledge (`super::seam`'s are the rests').
    c.marks = Vec::new();
    c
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
            let mut under = APRON.2;
            let mut last: Option<usize> = None;
            // The first step: a broad boulder a hand over the apron, a hop
            // from its rim.
            let first = &self.stands[r.stands[0]];
            if first.top - APRON.2 != FIRST_RISE {
                out.push(format!(
                    "the first step is {} over the apron",
                    first.top - APRON.2
                ));
            }
            if !(0..=TIER_RUN).contains(&apron_gap(first)) {
                out.push(format!(
                    "the first step is {} from the apron",
                    apron_gap(first)
                ));
            }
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
    /// [`TIER_RUN`]) from a stand a hop off the apron to the lookout.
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
            .filter(|&&i| self.stands[i].top - APRON.2 <= TIER_RISE)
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
/// what the stops and the growth keep clear of, the lookout's middle and
/// [`FOOT_REACH`] each way.
///
/// It is the foot's old room, not the bounding box of the fewer stones of
/// round 9: the main way's end (`stops::ways`) and what the stops and the growth
/// keep clear of are read off it, and they are other leads' to move (measured:
/// the two boxes cost the picture the same, to the thousand vertices).
pub fn footprint() -> (i32, i32, i32, i32) {
    (
        CENTRE.0 - FOOT_REACH,
        CENTRE.0 + FOOT_REACH,
        CENTRE.1 - FOOT_REACH,
        CENTRE.1 + FOOT_REACH,
    )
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
        .filter(|s| s.bob.is_none() && s.sort != Sort::Pillar)
        .flat_map(|s| s.solids())
        .collect();
    // With the one-minute climb laid the pillar is gone, rock and all.
    if !super::seam::LAID {
        out.extend(pillar());
    }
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
    // The first step's lips (`seam::LIPS`): parts of its boulder, not stands
    // of the way.
    if super::seam::LAID {
        for l in &super::seam::LIPS {
            out.push(Solid::round(
                c(l.at.0),
                c(l.at.1),
                c(BED - 150),
                c(l.top),
                c(l.half + l.deep * (l.top - BED) / 1000),
                c(l.half),
                Material::Rock,
            ));
        }
    }
    let (lo, hi) = SUNK;
    out.push(Solid::cm(lo, hi, Material::Rock));
    out
}

/// **A stone whose top is just under the surface**, in the fall's pool west
/// of the line, clear of where a fall off it comes down: the Engine lead's
/// `water_exits` a1 looks for one (a swimmer pushed at it is lifted onto it
/// and stays), so the lake keeps one whatever the line does.
pub const SUNK: ([i32; 3], [i32; 3]) = ([-3000, BED, 57000], [-2700, -10, 57300]);

/// **The shore plate nearest here stands this high over the surface**: where
/// `water_exits` wades up to a cap east of the foot, as a plate stood there
/// before round 14 made them smaller (the place, and the top).
pub const CAP: ((i32, i32), i32) = ((1805, 55398), 69);

/// **The bobbing stones**, as drifts, in map coordinates.
pub fn drifts() -> Vec<Drift> {
    course().stands.iter().filter_map(Stand::drift).collect()
}

/// **Put the course on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
    plan.drifts.extend(drifts());
    // The one-minute climb's rests, crystals and slabs (`super::seam`).
    if super::seam::LAID {
        plan.extras.extend(super::seam::solids());
        plan.extras.extend(super::seam::outcrop());
        plan.drifts.extend(super::seam::slabs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Where the branches can leave the line**, for [`BRANCH_AT`], after
    /// the line is moved: the places with room nearest each branch's height.
    /// `cargo test --release -p sim --lib branch_places -- --ignored --nocapture`
    #[test]
    #[ignore = "prints the branches' places"]
    fn branch_places() {
        let mut stands = Vec::new();
        let (_, _) = foot(&mut stands);
        loose(&mut stands);
        shore(&mut stands);
        let (line, _) = main_line(&mut stands);
        let steps: Vec<Option<bool>> = BRANCH_FLOATS.iter().map(|&p| Some(p)).collect();
        type Plan<'a> = (&'a str, &'a [Option<bool>], bool, u32, i32);
        let plans: [Plan; 3] = [
            (
                "the root climb",
                &[Some(false); BRANCH_ROOTS],
                true,
                0xE100,
                5,
            ),
            ("the floating stones", &steps, false, 0xE300, 45),
            ("the bare stones", &[None; BRANCH_BARE], false, 0xE500, 34),
        ];
        for (name, steps, roots, seed, near) in plans {
            let mut found = 0;
            for k in 0..140 {
                let at = near + if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 };
                if at < 3 || at >= line.len() as i32 || found == 4 {
                    continue;
                }
                let at = at as usize;
                for attempt in 0..3 {
                    let mark = stands.len();
                    let seed = seed + attempt * 0x1100;
                    let made = branch(&mut stands, "", (line[at], &line), steps, roots, seed);
                    stands.truncate(mark);
                    if made.is_ok() {
                        println!("{name}: ({at}, {attempt})");
                        found += 1;
                        break;
                    }
                }
            }
        }
    }

    /// The quick [`gap`] is the plain one, for discs and slabs of every size
    /// the course uses at every distance from touching to across the bay.
    #[test]
    fn the_quick_gap_is_the_plain_one() {
        let outline = |seed: u32, at: (i32, i32)| {
            if pick(seed, 1, 2) == 0 {
                ring(at, 100 + pick(seed, 2, 1500))
            } else {
                slab(
                    at,
                    60 + pick(seed, 3, 700),
                    60 + pick(seed, 4, 700),
                    pick(seed, 5, 1000),
                )
            }
        };
        let mut apart = 0;
        for seed in 0..20_000u32 {
            let spread = [800, 3000, 12_000][seed as usize % 3];
            let to = |k: u32| pick(seed, k, 2 * spread) - spread;
            let a = outline(seed * 2, (0, 55_000));
            let b = outline(seed * 2 + 1, (to(6), 55_000 + to(7)));
            let quick = gap(&a, &b);
            if quick >= 0 {
                apart += 1;
                assert_eq!(quick, gap_far(&a, &b), "seed {seed}");
            }
        }
        assert!(apart > 10_000, "only {apart} pairs were apart");
    }
}
