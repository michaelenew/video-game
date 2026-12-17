//! **A way up beside the great fall, and the den at the top of it** (round 4,
//! `docs/world/up4-ideas-h.md` #3, #4 and #5, `docs/world/stops4-ideas-h.md`
//! #4; the blind testers asked for "a way up the cliffs" and "the den", and
//! nothing beside the fall read as either). **Rebuilt as broken rock**
//! (2026-12-17, `docs/world/crag5`): the owner's rule is that natural terrain
//! has a natural shape, and the crag of the first two passes was a stepped
//! pyramid of flat faces with one straight stair across it.
//!
//! **What was measured, and what it changed.** The fall pours through a hole
//! in the lid (`rent::FALL_HOLE`, `x` -38..30) off the notch at `z` 584, as a
//! water box `x` -18..18, `z` 586..598. There is **no wall beside it**: the
//! floor under the lid is the lake's bed, flat at -3 m from `z` 440 to 640
//! across the whole width of the hall, the lid is 135 m over it, and the
//! cliffs the testers saw are that lid's edge. So the wall is built: a crag
//! standing on the flat west of the fall, its face to the wake spot, in
//! three tiers (the silhouette is the first thing read at 546 m: the
//! lowest 31 m, the highest 83 m over the floor), and in the face of the
//! lowest tier the den.
//!
//! **The rule: a tier is a set of strips, dressed in rows, with heaps
//! slid down its faces.** Nothing here is a face of one flat plane.
//!
//! - **The mass** ([`mass`]): each tier is its top plane cut into *strips*
//!   -- a ring of them round the front and the two sides, [`RING`] deep, each
//!   a random width ([`STRIP_W`]) and set back by a random amount
//!   ([`RECESS`]), so the lip of every tier is a notched line and not a
//!   straight one -- round a core. Every strip's top is the tier's top, so the
//!   top is one level place to walk.
//! - **The dressing** ([`cladding`]): in front of the strips, two rows of
//!   blocks of every size, fronts out by a different amount each: a *skirt*
//!   low on the face with leaning outcrops (narrow, standing far out, high)
//!   and slumps (wide, low, spilled) among its plain blocks, and a *middle*
//!   row above it set back and sometimes toothed. Their tops are the rock
//!   shelves, none the same depth or width as its neighbour.
//! - **The heaps** ([`heap`]): the ways up. Where a slide of rubble has
//!   come down a face, it has filled a *gully* ([`HeapSpec`]: the strips are
//!   set back [`GULLY`] there, the dressing leaves it) and lies in it in
//!   two or three treads one above another, each tread a short run of
//!   blocks of its own sizes, going the other way from the tread below it:
//!   a switchback of tumbled blocks, no two the same, never a straight
//!   stair. A heap's blocks rise 2.4 to 3.4 m each (a Novice's held jump rises
//!   4.0) and the last stands under the top by 2 m, a hop onto the level.
//!   Those on a tier's top stand a metre or less apart; **those on the lake's
//!   bed touch**: a slot between two pillars there is a pit
//!   (`tests/no_traps.rs`).
//! - **Three routes** ([`routes`]), from the lake's bed to the top, each made
//!   of one heap a tier: the **porch way** (up the spill and onto the den's
//!   porch, west along the lowest face, up the front of the middle tier and
//!   the top's), the **west flank** and the **east flank** (up each side of
//!   the lowest tier from the lake's floor, up the sides of the others).
//!   They share nothing but the plateaus they cross.
//!
//! The den is cut in the face of the lowest tier as ever: a mouth [`MOUTH_X`]
//! wide and [`MOUTH_H`] high, [`TUNNEL_DEEP`] deep, with the porch in front
//! of it ([`porch`]), 9.9 m over the floor, and the spill below it, 3.3 m
//! lower, so that a body that steps off the porch pays nothing for the fall
//! (`tuning::fall_free` is 9). Up through the tiers the top's view gap
//! looks into the fall's hole in the lid.
//!
//! **The dive**: a body that runs off the middle tier (54 m up) and jumps
//! carries twenty metres of run before it reaches the water (measured, every
//! mover, eight ways, with and without a dodge: `tests/fall_way.rs`,
//! `a_dive_off_the_upper_tiers_lands_on_rock`), so a shelf twelve metres wide
//! does not keep it from the lake. What does is what stands out round the
//! lowest tier: the heaps, the dressing and two **spurs** ([`SPURS`]), the
//! back stretch of its top built out at each side. From over 44 m (a fall
//! into the lake from over it is death: `tuning::fall_free` 9 m, 25 a metre
//! past it, health 1000) every dive lands on rock, off every edge and
//! the back too: a leap north comes down on the **talus** ([`talus`]), four
//! rows of slumped blocks behind the crag, 19 m, 15 m, 8 m and 4.5 m over the
//! floor, which a body on the bank reaches only by the chute at its south
//! (`layout`, the pool's slumped banks).
//!
//! **The stones in the spray** ([`stones`]): slabs standing out of the
//! lake's floor in front of the fall, by a rule. A jittered grid of cells
//! over the field; a cell holds a stone with a chance that falls off
//! with its distance from the fall's foot, and a stone's height rises toward
//! it, so the field climbs to the fall like a heap of its own spillings. They
//! are low (never over 3.4 m: a held jump gets onto any) and never nearer
//! the way up than [`CLEAR`].
//!
//! **Data and rules, no I/O, nothing in the snapshot.** Every box is 0.3 m
//! thick or more (the renderer panics under 0.24). All in centimetres.

use crate::arena::{Material, Solid};

/// The lake's floor under the fall, `y`: the land there is flat at -3 m.
pub const FLOOR: i32 = -300;
/// How far down a pillar goes, so it never hangs over a sloping bank.
const FOOT: i32 = -1000;

/// The crag's face, `z`, and where its back is (the plunge pool's bank is
/// past `z` 640 on this side).
pub const FACE_Z: i32 = 60000;
pub const BACK_Z: i32 = 64000;
/// The crag's width: `x` from, to. West of the fall's water (`x` -18..18).
pub const CRAG_X: (i32, i32) = (-11000, -2600);
/// The height of the lowest tier above the floor, and of each tier over the
/// one below it.
pub const BASE_TOP: i32 = 3100;
pub const TIER_RISE: i32 = 2600;
/// How many tiers stand: the lowest, then two set back.
pub const TIERS: i32 = 3;
/// How far each tier above the first is drawn in at the sides, and how much
/// further back its face is than the tier below it.
pub const TIER_SIDE: i32 = 1200;
pub const TIER_BACK: i32 = 1000;

/// **The den's mouth**, in `x` from, to; its height; how deep the tunnel
/// runs; how far a corbel cuts in at the top (to a rounder hole).
pub const MOUTH_X: (i32, i32) = (-4500, -3700);
pub const MOUTH_H: i32 = 700;
pub const TUNNEL_DEEP: i32 = 1800;
pub const CORBEL: (i32, i32) = (100, 200);

/// **The foot of the porch way**: a block at the lake's bed, the spill, the
/// porch. Each rises [`FOOT_RISE`] over the last (a Novice's held jump rises
/// 4.0; the first stands 30 cm clear of the water, which is at `y` 0).
pub const FOOT_RISE: i32 = 330;
pub const PORCH_TOP: i32 = FLOOR + 3 * FOOT_RISE;
/// The porch is as wide as the mouth and this much more at each side.
pub const PORCH_MARGIN: i32 = 200;
pub const PORCH_DEEP: i32 = 900;
/// A slab: `x`, `z`, and a height (a top, or over the floor).
pub type Slab = ((i32, i32), (i32, i32), i32);

/// The first block of the foot, and the two spilled slabs under the porch
/// (`x`, `z`; the second is the lower and lies beside the first, an
/// alternative way and the loose end of a spill).
pub const FOOT_BLOCK: ((i32, i32), (i32, i32)) = ((-4450, -3900), (57700, 58250));
pub const SPILLS: [Slab; 2] = [
    ((-4700, -3980), (58500, 59100), PORCH_TOP - FOOT_RISE),
    ((-3980, -3500), (58700, 59100), PORCH_TOP - FOOT_RISE - 30),
];
/// Blocks that fell beside the foot and lie as they fell: `x`, `z`, height
/// over the floor.
pub const FOOT_SCATTER: [Slab; 3] = [
    ((-5200, -4560), (57800, 58350), 160),
    ((-3820, -3240), (57450, 57950), 220),
    ((-5350, -4850), (58500, 59000), 270),
];

/// **The spray field**: where the fall's foot is (`x`, `z`) and the reach of
/// the field about it, the box the cells fill, the cell, how far a stone
/// stands off its cell's middle, the chance at the fall (percent), a
/// stone's size and its height over the floor (least, and the rise at the
/// fall's foot).
pub const FOOT_AT: (i32, i32) = (0, 59000);
pub const REACH: i32 = 5600;
pub const FIELD_X: (i32, i32) = (-6000, 4500);
pub const FIELD_Z: (i32, i32) = (53600, 58200);
pub const CELL: i32 = 700;
pub const OFF: i32 = 200;
pub const CHANCE: i32 = 85;
pub const STONE_SIZE: (i32, i32) = (300, 250);
pub const STONE_LOW: i32 = 100;
pub const STONE_RISE: i32 = 300;
/// A stone's top is never over this above the floor.
pub const STONE_MAX: i32 = 340;
/// How near the route and the fall's water a stone may stand.
pub const CLEAR: i32 = 400;
/// The great fall's water box in `x` and `z` (`layout`, `rent::FALLS`).
pub const WATER: ((i32, i32), (i32, i32)) = ((-1800, 1800), (58600, 59800));

/// **The mass**: how deep the ring of strips is, how wide a strip is (least,
/// most), how far a strip's front may be set back, and how far back it
/// is in a gully.
pub const RING: i32 = 600;
pub const STRIP_W: (i32, i32) = (700, 1500);
pub const RECESS: i32 = 320;
pub const GULLY: (i32, i32) = (260, 320);

/// **The spurs**: the lowest tier's back stretch is built out at each side
/// (west, east), a shelf for a body that jumps off the tier above to come
/// down on, in pieces of [`SPUR_W`] along the side: from `z`, least out,
/// the spread of it, and how far under the top.
pub const SPURS: [(i32, i32, i32, i32); 2] = [(62200, 750, 250, 40), (61800, 1050, 350, 40)];
pub const SPUR_W: (i32, i32) = (700, 1300);

/// **The back's talus**: what has slumped off the back of the crag, in rows
/// going down and away from it -- from the back's foot, each row's top (over
/// the floor), its least depth and how much deeper a block may run. A body
/// that leaps north off the upper tiers carries twenty-odd metres of run,
/// and behind the crag there is the lake: this is the rock it comes down on
/// instead. The rows are 7-8 m apart, not a stair: nobody climbs the back of
/// the crag from the lake, and what is on the talus gets down to the bank by
/// the chute at its south (`layout`). Along `x` the blocks are [`TALUS_W`]
/// wide, each its own depth and a few centimetres of its own height.
pub const TALUS_ROWS: [(i32, i32, i32); 4] = [
    (1900, 800, 400),
    (1500, 700, 500),
    (800, 800, 500),
    (450, 1800, 800),
];
pub const TALUS_W: (i32, i32) = (800, 1600);
pub const TALUS_X: (i32, i32) = (-12800, -1900);
/// The talus stands on the bank behind the crag, which falls away to the
/// plunge pool's floor, so its blocks go down to it.
pub const TALUS_FOOT: i32 = -3200;

/// **The dressing**: each row's block widths (least, most), how far out of
/// the face a block's front is (least, and the spread), and how high up the
/// tier its top is (percent of the tier's height, least and the spread). The
/// back of every block stands [`BACKV`] inside the face, in the strips.
pub const BACKV: i32 = RECESS + 30;
pub const SKIRT_W: (i32, i32) = (500, 950);
pub const SKIRT_OUT: (i32, i32) = (100, 350);
pub const SKIRT_UP: (i32, i32) = (18, 30);
/// A leaning outcrop in a skirt (one in five): narrow, standing far out,
/// high. A slump (one in five): wide, low, spilled.
pub const OUTCROP_W: (i32, i32) = (300, 120);
pub const OUTCROP_OUT: (i32, i32) = (450, 350);
pub const OUTCROP_UP: (i32, i32) = (42, 25);
pub const SLUMP_OUT: (i32, i32) = (300, 400);
pub const SLUMP_HIGH: (i32, i32) = (250, 200);
pub const MIDDLE_W: (i32, i32) = (800, 1500);
pub const MIDDLE_OUT: (i32, i32) = (-100, 350);
pub const MIDDLE_UP: (i32, i32) = (52, 30);
/// A tooth in the middle row (one in six): narrow and high.
pub const TOOTH_W: (i32, i32) = (300, 100);
pub const TOOTH_UP: (i32, i32) = (80, 8);

/// **The heaps**: a tread's blocks are this wide (least, spread) along the
/// face unless a heap says otherwise, each tread's blocks this deep (least,
/// spread), the gap between treads (least, spread), the gap between a
/// tread's blocks along the face (spread), how far under the top the last
/// block stands (least, spread), and the jitter of a block's rise.
pub const BLOCK_DEEP: (i32, i32) = (340, 100);
pub const TREAD_GAP: (i32, i32) = (60, 80);
pub const BLOCK_GAP: i32 = 120;
pub const LAST_UNDER: (i32, i32) = (180, 80);
pub const RISE_JITTER: i32 = 25;
/// The pad a heap is entered from and left to (the level in front of its
/// first block, the level over the lip beside its last): this many cm square.
pub const PAD: i32 = 300;

/// A cairn on each tier's top, in the clear of the way: its side and height
/// ([`cairns`]).
pub const CAIRN: (i32, i32) = (140, 150);

fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A value in `-r..=r`.
fn jitter(seed: u32, k: u32, r: i32) -> i32 {
    (mix(seed, k) % (2 * r as u32 + 1)) as i32 - r
}

/// A value in `lo..=lo + spread`.
fn pick(seed: u32, k: u32, lo: i32, spread: i32) -> i32 {
    lo + (mix(seed, k) % (spread as u32 + 1)) as i32
}

/// One stand: `x`, `z` from-to, and the height of its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ledge {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub top: i32,
}

impl Ledge {
    /// The block a stand is: a pillar from the floor, of rock.
    pub fn solid(&self) -> Solid {
        Solid::cm(
            [self.x.0, FOOT, self.z.0],
            [self.x.1, self.top, self.z.1],
            Material::Rock,
        )
    }
}

/// The height of tier `k`'s top (0 the lowest).
pub fn tier_top(k: i32) -> i32 {
    FLOOR + BASE_TOP + k * TIER_RISE
}

/// The face of tier `k` (0 the lowest): its `z`.
pub fn tier_face(k: i32) -> i32 {
    if k == 0 {
        FACE_Z
    } else {
        FACE_Z + TUNNEL_DEEP + (k - 1) * TIER_BACK
    }
}

/// Tier `k`'s `x` from, to.
pub fn tier_x(k: i32) -> (i32, i32) {
    (CRAG_X.0 + k * TIER_SIDE, CRAG_X.1 - k * TIER_SIDE)
}

// ---------------------------------------------------------------------------
// Faces: the frame a tier's dressing and heaps are laid in
// ---------------------------------------------------------------------------

/// Which side of a tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    West,
    East,
    /// The crag's back, `z` 640: dressed like the rest, for what is seen from
    /// the lake behind it (no heap climbs it).
    Back,
}

/// **A face** of tier `tier`: `u` runs along it, `v` out of it (the front's
/// goes to -`z`, the west's to -`x`, the east's to +`x`, the back's to +`z`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub tier: i32,
    pub side: Side,
}

impl Face {
    /// Where the face's plane stands (`z` for the front, `x` for a side).
    pub fn plane(self) -> i32 {
        match self.side {
            Side::Front => tier_face(self.tier),
            Side::West => tier_x(self.tier).0,
            Side::East => tier_x(self.tier).1,
            Side::Back => BACK_Z,
        }
    }

    /// What the tier stands on: the lake's floor, or the tier below's top.
    pub fn base(self) -> i32 {
        if self.tier == 0 {
            FLOOR
        } else {
            tier_top(self.tier - 1)
        }
    }

    pub fn top(self) -> i32 {
        tier_top(self.tier)
    }

    /// How far along the face goes: the front's `x`, a side's `z`.
    pub fn span(self) -> (i32, i32) {
        match self.side {
            Side::Front | Side::Back => tier_x(self.tier),
            _ => (tier_face(self.tier), BACK_Z),
        }
    }

    /// The `x` and `z` of the box `u` from-to along the face and `v` from-to
    /// out of it.
    pub fn rect(self, u: (i32, i32), v: (i32, i32)) -> ((i32, i32), (i32, i32)) {
        let p = self.plane();
        match self.side {
            Side::Front => (u, (p - v.1, p - v.0)),
            Side::West => ((p - v.1, p - v.0), u),
            Side::East => ((p + v.0, p + v.1), u),
            Side::Back => (u, (p + v.0, p + v.1)),
        }
    }
}

// ---------------------------------------------------------------------------
// A heap: the way up a face
// ---------------------------------------------------------------------------

/// **A heap's rule**: the face, where along it the first block stands and
/// which way that tread goes (`dir` +1 or -1 along `u`), how many blocks each
/// of up to three treads has (outermost, the lowest, first), how wide a
/// block is, a seed, what it is climbed from and (for a climb from the
/// lake's floor, which must clear the water) the first rise, else 0.
#[derive(Clone, Copy, Debug)]
pub struct HeapSpec {
    pub face: Face,
    pub u_at: i32,
    pub dir: i32,
    pub legs: [usize; 3],
    pub wide: (i32, i32),
    pub seed: u32,
    pub y_in: i32,
    pub first_rise: i32,
}

/// A heap as laid: its blocks, from the first up; the along-the-face extent
/// of the gully it lies in and how far back the face is set there; the pad it
/// is entered from (the level below, in front of the first block) and the pad
/// it is left onto (the level above, behind the lip).
#[derive(Clone, Debug)]
pub struct Heap {
    pub spec: HeapSpec,
    pub stands: Vec<Ledge>,
    pub u: (i32, i32),
    pub gully: i32,
    pub entry: Ledge,
    pub exit: Ledge,
}

/// Lay a heap by its rule.
pub fn heap(s: &HeapSpec) -> Heap {
    let f = s.face;
    let top = f.top();
    let treads = s.legs.iter().filter(|&&n| n > 0).count();
    let n: usize = s.legs.iter().sum();
    let bed = f.tier == 0;
    let gully = pick(s.seed, 90, GULLY.0, GULLY.1 - GULLY.0);
    let y_target = top - pick(s.seed, 91, LAST_UNDER.0, LAST_UNDER.1);
    // Where each tread stands out of the face: the last (nearest) is let into
    // the strips by 30 cm, and each tread outside it is a little further.
    let mut vr = [(0, 0); 3];
    let mut v = -(gully + 30);
    for j in (0..treads).rev() {
        let d = pick(s.seed, 80 + j as u32, BLOCK_DEEP.0, BLOCK_DEEP.1);
        vr[j] = (v, v + d);
        v += d + if bed {
            0
        } else {
            pick(s.seed, 85 + j as u32, TREAD_GAP.0, TREAD_GAP.1)
        };
    }
    // The tops: an even share of the climb, each a little off it.
    let mut tops = vec![0; n];
    let first = if s.first_rise > 0 {
        s.y_in + s.first_rise
    } else {
        0
    };
    for (i, t) in tops.iter_mut().enumerate() {
        let i32i = i as i32;
        *t = if i + 1 == n {
            y_target
        } else if s.first_rise > 0 {
            first
                + (y_target - first) * i32i / (n as i32 - 1)
                + if i == 0 {
                    0
                } else {
                    jitter(s.seed, 60 + i as u32, RISE_JITTER)
                }
        } else {
            s.y_in
                + (y_target - s.y_in) * (i32i + 1) / n as i32
                + jitter(s.seed, 60 + i as u32, RISE_JITTER)
        };
    }
    let mut stands = Vec::new();
    let mut u = s.u_at;
    let mut dir = s.dir;
    let (mut umin, mut umax) = (i32::MAX, i32::MIN);
    let mut at = 0;
    let mut first_u = (0, 0);
    let mut last_u = (0, 0);
    for j in 0..treads {
        for b in 0..s.legs[j] {
            let key = (j * 8 + b) as u32;
            let w = pick(s.seed, 10 + key, s.wide.0, s.wide.1 - s.wide.0);
            let (a, e) = if dir > 0 { (u, u + w) } else { (u - w, u) };
            let front = vr[j].1 + jitter(s.seed, 30 + key, 40);
            let (x, z) = f.rect((a, e), (vr[j].0, front));
            stands.push(Ledge {
                x,
                z,
                top: tops[at],
            });
            if at == 0 {
                first_u = (a, e);
            }
            at += 1;
            umin = umin.min(a);
            umax = umax.max(e);
            last_u = (a, e);
            let gap = if bed {
                0
            } else {
                (mix(s.seed, 50 + key) % BLOCK_GAP as u32) as i32
            };
            u = if dir > 0 { e + gap } else { a - gap };
        }
        // The next tread begins over where this one ended, going back.
        let slip = (mix(s.seed, 70 + j as u32) % 160) as i32;
        u = if dir > 0 {
            last_u.1 - slip
        } else {
            last_u.0 + slip
        };
        dir = -dir;
    }
    let mid = |p: (i32, i32)| (p.0 + p.1) / 2;
    let (e0, e1) = (mid(first_u) - PAD / 2, mid(first_u) + PAD / 2);
    let (x0, z0) = f.rect((e0, e1), (vr[0].1 + 150, vr[0].1 + 150 + PAD));
    let entry = Ledge {
        x: x0,
        z: z0,
        top: s.y_in,
    };
    let (l0, l1) = (mid(last_u) - PAD / 2, mid(last_u) + PAD / 2);
    let (x1, z1) = f.rect((l0, l1), (-gully - PAD, -gully));
    let exit = Ledge { x: x1, z: z1, top };
    Heap {
        spec: *s,
        stands,
        u: (umin, umax),
        gully,
        entry,
        exit,
    }
}

/// **The nine heaps**, in the order of the routes: the porch way's three,
/// the west flank's, the east flank's. Each tier's heap stands on the level
/// below it.
pub fn specs() -> [HeapSpec; 9] {
    let fr = |tier| Face {
        tier,
        side: Side::Front,
    };
    let we = |tier| Face {
        tier,
        side: Side::West,
    };
    let ea = |tier| Face {
        tier,
        side: Side::East,
    };
    let h = |face: Face, u_at, dir, legs, wide, seed, y_in, first_rise| HeapSpec {
        face,
        u_at,
        dir,
        legs,
        wide,
        seed,
        y_in,
        first_rise,
    };
    [
        // The porch way: west from the porch up the lowest face, east up the
        // middle's, up the top's.
        h(fr(0), -4900, -1, [3, 2, 2], (360, 480), 301, PORCH_TOP, 0),
        h(fr(1), -8600, 1, [3, 3, 2], (360, 480), 302, tier_top(0), 0),
        h(fr(2), -7000, 1, [4, 4, 0], (320, 390), 303, tier_top(1), 0),
        // The west flank.
        h(
            we(0),
            60200,
            1,
            [4, 3, 3],
            (360, 480),
            331,
            FLOOR,
            FOOT_RISE,
        ),
        h(we(1), 62350, 1, [4, 4, 0], (340, 400), 312, tier_top(0), 0),
        h(we(2), 63900, -1, [4, 4, 0], (330, 400), 313, tier_top(1), 0),
        // The east flank.
        h(
            ea(0),
            59850,
            1,
            [4, 3, 3],
            (360, 480),
            321,
            FLOOR,
            FOOT_RISE,
        ),
        h(ea(1), 63700, -1, [4, 4, 0], (340, 400), 322, tier_top(0), 0),
        h(ea(2), 63700, -1, [4, 4, 0], (330, 400), 323, tier_top(1), 0),
    ]
}

/// **Which heap is this solid a block of**, if any: the index into
/// [`specs`], for the renderer to draw it as fallen rock (as
/// `debris::heap` does for the Lip's rubble) rather than as the pillar its
/// box is.
pub fn which_heap(s: &Solid) -> Option<usize> {
    static BLOCKS: std::sync::OnceLock<Vec<(Solid, usize)>> = std::sync::OnceLock::new();
    BLOCKS
        .get_or_init(|| {
            let mut out = Vec::new();
            for (i, h) in heaps().iter().enumerate() {
                for l in &h.stands {
                    out.push((l.solid(), i));
                }
            }
            out
        })
        .iter()
        .find(|(b, _)| b == s)
        .map(|&(_, i)| i)
}

/// The heaps as laid.
pub fn heaps() -> Vec<Heap> {
    specs().iter().map(heap).collect()
}

// ---------------------------------------------------------------------------
// The routes
// ---------------------------------------------------------------------------

/// How one stand is left for the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hop {
    /// A jump, up or down.
    Jump,
    /// A walk across a level.
    Walk,
}

/// **A way from the lake's bed to the top**: its stands in order and how each
/// is left.
#[derive(Clone, Debug)]
pub struct Route {
    pub name: &'static str,
    /// Every stand: blocks, and the pads where a level is stood on.
    pub stands: Vec<Ledge>,
    /// How stand `i` is left for stand `i + 1`.
    pub hops: Vec<Hop>,
}

/// The lake's bed under a heap that is climbed from it, as a pad.
fn bed_pad(h: &Heap) -> Ledge {
    h.entry
}

/// The porch: the stand in front of the den's mouth.
pub fn porch() -> Ledge {
    Ledge {
        x: (MOUTH_X.0 - PORCH_MARGIN, MOUTH_X.1 + PORCH_MARGIN),
        z: (FACE_Z - PORCH_DEEP, FACE_Z),
        top: PORCH_TOP,
    }
}

/// **The foot**: the block at the bed, the first spilled slab and the porch,
/// each [`FOOT_RISE`] over the last.
pub fn foot() -> Vec<Ledge> {
    let (fx, fz) = FOOT_BLOCK;
    let (sx, sz, st) = SPILLS[0];
    vec![
        Ledge {
            x: fx,
            z: fz,
            top: FLOOR + FOOT_RISE,
        },
        Ledge {
            x: sx,
            z: sz,
            top: st,
        },
        porch(),
    ]
}

/// A flat pad in front of the foot's first block, on the bed, to hop up from.
pub fn foot_pad() -> Ledge {
    let (fx, fz) = FOOT_BLOCK;
    Ledge {
        x: (fx.0 + 100, fx.0 + 100 + PAD),
        z: (fz.0 - 150 - PAD, fz.0 - 150),
        top: FLOOR,
    }
}

/// **The three routes.**
pub fn routes() -> Vec<Route> {
    let hs = heaps();
    let mut out = Vec::new();
    for (r, name) in ["the porch way", "the west flank", "the east flank"]
        .iter()
        .enumerate()
    {
        let mut stands: Vec<Ledge> = Vec::new();
        let mut hops: Vec<Hop> = Vec::new();
        let put = |l: Ledge, how: Hop, stands: &mut Vec<Ledge>, hops: &mut Vec<Hop>| {
            if !stands.is_empty() {
                hops.push(how);
            }
            stands.push(l);
        };
        for t in 0..3 {
            let h = &hs[r * 3 + t];
            if r == 0 && t == 0 {
                put(foot_pad(), Hop::Jump, &mut stands, &mut hops);
                for l in foot() {
                    put(l, Hop::Jump, &mut stands, &mut hops);
                }
            } else if t == 0 {
                put(bed_pad(h), Hop::Jump, &mut stands, &mut hops);
            } else {
                put(h.entry, Hop::Walk, &mut stands, &mut hops);
            }
            for l in &h.stands {
                put(*l, Hop::Jump, &mut stands, &mut hops);
            }
            put(h.exit, Hop::Jump, &mut stands, &mut hops);
        }
        out.push(Route { name, stands, hops });
    }
    out
}

/// A stand that is a place on a level and no block of its own: a pad.
pub fn is_pad(l: &Ledge) -> bool {
    l.top == FLOOR || (0..TIERS).any(|k| l.top == tier_top(k))
}

// ---------------------------------------------------------------------------
// The mass: strips, round a core, the den cut in the lowest
// ---------------------------------------------------------------------------

fn sand(x: (i32, i32), z: (i32, i32), top: i32) -> Solid {
    Solid::cm([x.0, FOOT, z.0], [x.1, top, z.1], Material::Sand)
}

/// A run from `a` to `b` cut into spans of random width `w` (least, most),
/// a sliver at the end taken by the last.
fn spans(seed: u32, a: i32, b: i32, w: (i32, i32)) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let mut u = a;
    let mut k = 0;
    while u < b {
        let mut e = u + pick(seed, k, w.0, w.1 - w.0);
        if b - e < w.0 / 2 + 100 {
            e = b;
        }
        out.push((u, e.min(b)));
        u = e;
        k += 1;
    }
    out
}

/// **Where a face is held**: a run of it with a set-back of its own, one a
/// heap's gully and one the yard a heap above stands in (level, so the
/// ground it is entered from is there).
fn held(face: Face) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    for h in heaps() {
        let s = h.spec;
        if s.face == face {
            out.push((h.u.0 - 100, h.u.1 + 100, h.gully));
        }
        // The yard: the face of the tier below, along the same run.
        if s.face.tier == face.tier + 1 && s.face.side == face.side {
            out.push((h.u.0 - 300, h.u.1 + 300, 0));
        }
    }
    out.sort();
    // The earlier holds its ground where two meet.
    let mut kept: Vec<(i32, i32, i32)> = Vec::new();
    for (a, b, r) in out {
        let a = kept.last().map_or(a, |p| a.max(p.1));
        if b > a {
            kept.push((a, b, r));
        }
    }
    kept
}

/// The strips of a run `a`..`b` of `face`, each with the recess of its front:
/// the held runs one each, the rest cut by [`STRIP_W`].
fn strips(face: Face, a: i32, b: i32, seed: u32) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    let mut at = a;
    let mut k = 0;
    let cut = |from: i32, to: i32, out: &mut Vec<(i32, i32, i32)>, k: &mut u32| {
        for (p, q) in spans(seed + *k, from, to, STRIP_W) {
            *k += 1;
            out.push((p, q, pick(seed, 500 + p as u32, 0, RECESS)));
        }
    };
    for (h0, h1, r) in held(face) {
        let (h0, h1) = (h0.max(a), h1.min(b));
        if h1 <= h0 {
            continue;
        }
        if h0 > at {
            cut(at, h0, &mut out, &mut k);
        }
        out.push((h0, h1, r));
        at = h1;
    }
    if at < b {
        cut(at, b, &mut out, &mut k);
    }
    // No sliver: a strip under 3 m wide is taken into the one before it (or
    // the one after, at the start).
    let mut merged: Vec<(i32, i32, i32)> = Vec::new();
    for s in out {
        match merged.last_mut() {
            Some(prev) if s.1 - s.0 < 300 => prev.1 = s.1,
            _ => merged.push(s),
        }
    }
    if merged.len() > 1 && merged[0].1 - merged[0].0 < 300 {
        let first = merged.remove(0);
        merged[0].0 = first.0;
    }
    merged
}

/// The strips of tier `k`'s front, as `(from, to, set-back)` in `x` and cm,
/// the mouth left out of the lowest and its neighbours standing true.
fn front_strips(k: i32) -> Vec<(i32, i32, i32)> {
    let (x0, x1) = tier_x(k);
    let (mx0, mx1) = MOUTH_X;
    let front = Face {
        tier: k,
        side: Side::Front,
    };
    let seed = 1000 + k as u32 * 100;
    let mut runs = vec![(x0 + RING, x1 - RING)];
    if k == 0 {
        runs = vec![(x0 + RING, mx0), (mx1, x1 - RING)];
    }
    let mut out = Vec::new();
    for (a, b) in runs {
        for (u0, u1, r) in strips(front, a, b, seed) {
            // Next to the mouth the front stands true.
            let r = if k == 0 && (u1 == mx0 || u0 == mx1) {
                0
            } else {
                r
            };
            out.push((u0, u1, r));
        }
    }
    out
}

/// **The mass of every tier**, den and all.
pub fn mass() -> Vec<Solid> {
    let mut out = Vec::new();
    let p = PORCH_TOP;
    let (mx0, mx1) = MOUTH_X;
    let end = FACE_Z + TUNNEL_DEEP;
    for k in 0..TIERS {
        let (x0, x1) = tier_x(k);
        let n0 = tier_face(k);
        let top = tier_top(k);
        let seed = 1000 + k as u32 * 100;
        // The front's strips.
        for (u0, u1, r) in front_strips(k) {
            out.push(sand((u0, u1), (n0 + r, n0 + RING), top));
        }
        // The sides' strips run the whole depth, corner to back.
        let west = Face {
            tier: k,
            side: Side::West,
        };
        let east = Face {
            tier: k,
            side: Side::East,
        };
        for (u0, u1, r) in strips(west, n0, BACK_Z, seed + 40) {
            out.push(sand((x0 + r, x0 + RING), (u0, u1), top));
        }
        for (u0, u1, r) in strips(east, n0, BACK_Z, seed + 70) {
            out.push(sand((x1 - RING, x1 - r), (u0, u1), top));
        }
        // The core.
        let (cx0, cx1, cz0) = (x0 + RING, x1 - RING, n0 + RING);
        if k == 0 {
            out.push(sand((cx0, mx0), (cz0, BACK_Z), top));
            out.push(sand((mx1, cx1), (cz0, BACK_Z), top));
        } else {
            out.push(sand((cx0, cx1), (cz0, BACK_Z), top));
        }
    }
    // The spurs: the lowest tier's back stretch, out to each side.
    let (x0, x1) = tier_x(0);
    for (side, &(z0, least, spread, under)) in SPURS.iter().enumerate() {
        for (i, (a, b)) in spans(900 + side as u32, z0, BACK_Z, SPUR_W)
            .into_iter()
            .enumerate()
        {
            let out_by = pick(900 + side as u32, 100 + i as u32, least, spread);
            let top = tier_top(0) - under - (i as i32 % 3) * 7;
            let x = if side == 0 {
                (x0 - out_by, x0 + RING + 100)
            } else {
                (x1 - RING - 100, x1 + out_by)
            };
            out.push(sand(x, (a, b), top));
        }
    }
    // The den: the tunnel's floor (the porch's height) and its roof, the
    // wall at its end, and the corbels that make the top of the hole round.
    out.push(sand((mx0, mx1), (FACE_Z, end), p));
    out.push(Solid::cm(
        [mx0, p + MOUTH_H, FACE_Z],
        [mx1, tier_top(0), end],
        Material::Sand,
    ));
    out.push(sand((mx0, mx1), (end, BACK_Z), tier_top(0)));
    for (a, b) in [(mx0, mx0 + CORBEL.0 + 100), (mx1 - CORBEL.0 - 100, mx1)] {
        out.push(Solid::cm(
            [a, p + MOUTH_H - CORBEL.1, FACE_Z],
            [b, p + MOUTH_H, end],
            Material::Sand,
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// The dressing
// ---------------------------------------------------------------------------

/// **One face's dressing**: the skirt and the middle row, skipping `skip`.
fn dress(face: Face, skip: &[(i32, i32)], out: &mut Vec<Solid>) {
    let (a, b) = face.span();
    // The back is one wall to the bed, each tier's dressing on it a share of
    // the whole way up.
    let base = if face.side == Side::Back {
        FLOOR
    } else {
        face.base()
    };
    let high = face.top() - base;
    let seed = 2000 + face.tier as u32 * 100 + face.side as u32 * 10;
    let skipped = |u0: i32, u1: i32| skip.iter().any(|&(s0, s1)| u1 > s0 && u0 < s1);
    let block = |u: (i32, i32), out_v: i32, y: i32, out: &mut Vec<Solid>| {
        let (x, z) = face.rect(u, (-BACKV, out_v));
        out.push(Solid::cm([x.0, FOOT, z.0], [x.1, y, z.1], Material::Sand));
    };
    // The skirt, low on the face.
    for (i, (u0, u1)) in spans(seed, a, b, SKIRT_W).into_iter().enumerate() {
        let s = seed + 7 * i as u32;
        if skipped(u0, u1) {
            continue;
        }
        match mix(s, 1) % 10 {
            // A leaning outcrop: narrow, standing far out, high.
            6 | 7 => {
                let w = pick(s, 2, OUTCROP_W.0, OUTCROP_W.1);
                let c = (u0 + u1) / 2;
                let up = pick(s, 4, OUTCROP_UP.0, OUTCROP_UP.1);
                block(
                    (c - w / 2, c + w / 2),
                    pick(s, 3, OUTCROP_OUT.0, OUTCROP_OUT.1),
                    base + high * up / 100,
                    out,
                );
            }
            // A slump: wide, low, spilled out of the face.
            8 | 9 => block(
                (u0, u1),
                pick(s, 3, SLUMP_OUT.0, SLUMP_OUT.1),
                base + pick(s, 4, SLUMP_HIGH.0, SLUMP_HIGH.1),
                out,
            ),
            _ => block(
                (u0, u1),
                pick(s, 3, SKIRT_OUT.0, SKIRT_OUT.1),
                base + high * pick(s, 4, SKIRT_UP.0, SKIRT_UP.1) / 100,
                out,
            ),
        }
    }
    // The middle row, set further back, with a tooth now and then.
    for (i, (u0, u1)) in spans(seed + 3, a, b, MIDDLE_W).into_iter().enumerate() {
        let s = seed + 3 + 11 * i as u32;
        if skipped(u0, u1) {
            continue;
        }
        if mix(s, 1) % 6 == 0 {
            let w = pick(s, 2, TOOTH_W.0, TOOTH_W.1);
            let c = (u0 + u1) / 2;
            block(
                (c - w / 2, c + w / 2),
                pick(s, 3, 0, 300),
                base + high * pick(s, 4, TOOTH_UP.0, TOOTH_UP.1) / 100,
                out,
            );
        } else {
            block(
                (u0, u1),
                pick(s, 3, MIDDLE_OUT.0, MIDDLE_OUT.1),
                base + high * pick(s, 4, MIDDLE_UP.0, MIDDLE_UP.1) / 100,
                out,
            );
        }
    }
}

/// **The dressing of every face**: the skirt and the middle row, leaving
/// every heap's gully, the den's mouth and the porch clear.
pub fn cladding() -> Vec<Solid> {
    let mut out = Vec::new();
    let hs = heaps();
    for k in 0..TIERS {
        for side in [Side::Front, Side::West, Side::East, Side::Back] {
            let face = Face { tier: k, side };
            let mut skip: Vec<(i32, i32)> = hs
                .iter()
                .filter(|h| h.spec.face == face)
                .map(|h| (h.u.0 - 250, h.u.1 + 250))
                .collect();
            if k == 0 && side == Side::Front {
                skip.push((MOUTH_X.0 - 500, MOUTH_X.1 + 500));
            }
            // The next tier's front stands over the tunnel's end.
            if k == 1 && side == Side::Front {
                skip.push((MOUTH_X.0 - 100, MOUTH_X.1 + 100));
            }
            dress(face, &skip, &mut out);
        }
    }
    out
}

/// **The talus behind the crag**: rows of blocks, each row lower than the
/// last and every block its own width, depth and height, under the back where
/// a leap from the upper tiers comes down.
pub fn talus() -> Vec<Solid> {
    let mut out = Vec::new();
    let mut z = BACK_Z - 100;
    for (r, &(up, depth, spread)) in TALUS_ROWS.iter().enumerate() {
        let seed = 7000 + r as u32 * 10;
        let mut next = i32::MAX;
        for (i, (a, b)) in spans(seed, TALUS_X.0, TALUS_X.1, TALUS_W)
            .into_iter()
            .enumerate()
        {
            let i = i as u32;
            let end = z + depth + pick(seed, 20 + i, 0, spread);
            let top = FLOOR + up + jitter(seed, 40 + i, 120);
            out.push(Solid::cm([a, TALUS_FOOT, z], [b, top, end], Material::Rock));
            next = next.min(end - 150);
        }
        z = next;
    }
    out
}

/// **The blocks of every heap**, and what lies at the foot of the porch way:
/// the foot's own, the other spill, and the blocks that fell beside it.
pub fn blocks() -> Vec<Solid> {
    let mut out: Vec<Solid> = Vec::new();
    for h in heaps() {
        out.extend(h.stands.iter().map(Ledge::solid));
    }
    for l in foot() {
        if l.top != PORCH_TOP && l.top != SPILLS[0].2 {
            out.push(l.solid());
        }
    }
    out.push(spill(0));
    out.push(spill(1));
    out.push(porch().solid());
    for &(x, z, h) in &FOOT_SCATTER {
        out.push(Solid::cm(
            [x.0, FOOT, z.0],
            [x.1, FLOOR + h, z.1],
            Material::Rock,
        ));
    }
    out
}

/// A spilled slab under the porch.
pub fn spill(i: usize) -> Solid {
    let (x, z, top) = SPILLS[i];
    Solid::cm([x.0, FOOT, z.0], [x.1, top, z.1], Material::Rock)
}

/// The height of the porch and of the tunnel's floor.
pub fn porch_top() -> i32 {
    PORCH_TOP
}

/// **The mouth** as the space a body goes through: `x` from, to; `y` from
/// (the porch), to (under the lintel); `z` from the face to the tunnel's end.
pub fn mouth() -> ([i32; 3], [i32; 3]) {
    (
        [MOUTH_X.0, PORCH_TOP, FACE_Z],
        [MOUTH_X.1, PORCH_TOP + MOUTH_H, FACE_Z + TUNNEL_DEEP],
    )
}

/// **The crag**: the mass, the den and the dressing.
pub fn crag() -> Vec<Solid> {
    let mut out = mass();
    out.extend(cladding());
    out
}

/// Every stand of the way up that is a block, for what keeps clear of it.
fn way() -> Vec<Ledge> {
    let mut out: Vec<Ledge> = foot();
    out.push(foot_pad());
    out.push(Ledge {
        x: SPILLS[1].0,
        z: SPILLS[1].1,
        top: SPILLS[1].2,
    });
    for h in heaps() {
        out.extend(h.stands.iter().copied());
    }
    out
}

/// **The stones in the spray**: one per cell of a jittered grid, by chance,
/// densest and highest at the fall's foot.
pub fn stones() -> Vec<Solid> {
    let route = way();
    let mut out = Vec::new();
    let (nx, nz) = (
        (FIELD_X.1 - FIELD_X.0) / CELL,
        (FIELD_Z.1 - FIELD_Z.0) / CELL,
    );
    for i in 0..nx {
        for j in 0..nz {
            let s = 5000 + (i * 97 + j) as u32;
            let cx = FIELD_X.0 + i * CELL + CELL / 2 + jitter(s, 1, OFF);
            let cz = FIELD_Z.0 + j * CELL + CELL / 2 + jitter(s, 2, OFF);
            let (dx, dz) = ((cx - FOOT_AT.0) as i64, (cz - FOOT_AT.1) as i64);
            let d = (dx * dx + dz * dz).isqrt() as i32;
            let near = (REACH - d).max(0);
            if near == 0 || (mix(s, 3) % 100) as i32 >= CHANCE * near / REACH {
                continue;
            }
            let w = STONE_SIZE.0 + (mix(s, 4) % STONE_SIZE.1 as u32) as i32;
            let dp = STONE_SIZE.0 + (mix(s, 5) % STONE_SIZE.1 as u32) as i32;
            let top = (FLOOR + STONE_LOW + near * STONE_RISE / REACH + jitter(s, 6, 30))
                .min(FLOOR + STONE_MAX);
            let b = Solid::cm(
                [cx - w / 2, FOOT, cz - dp / 2],
                [cx + w / 2, top, cz + dp / 2],
                Material::Rock,
            );
            if !clear_of(&b, &route) {
                continue;
            }
            out.push(b);
        }
    }
    out
}

/// Is a stone clear of the way up, the crag and the fall's water by
/// [`CLEAR`]?
fn clear_of(b: &Solid, route: &[Ledge]) -> bool {
    let cm = |v: crate::fixed::Fx| (v.raw() as i64 * 100 / 65536) as i32;
    let (x0, x1, z0, z1) = (cm(b.min.x), cm(b.max.x), cm(b.min.z), cm(b.max.z));
    let apart = |ax: (i32, i32), az: (i32, i32)| {
        x1 + CLEAR <= ax.0 || x0 - CLEAR >= ax.1 || z1 + CLEAR <= az.0 || z0 - CLEAR >= az.1
    };
    route.iter().all(|l| apart(l.x, l.z))
        && apart(CRAG_X, (FACE_Z, BACK_Z))
        && apart(WATER.0, WATER.1)
}

/// **The cairns**: one on each tier's top, where the view is, off the way:
/// the lowest and middle on the plateau behind the lip toward the fall, the
/// top's back and to one side of the view gap (the camera of a body standing in
/// it looks out over the lake and is behind it, so nothing stands there),
/// clear of all three ways' last stands.
pub fn cairns() -> Vec<Solid> {
    let mut out = Vec::new();
    for k in 0..TIERS {
        let (x0, x1) = tier_x(k);
        let (cx, cz) = match k {
            0 => (x1 - 800, FACE_Z + 800),
            1 => (x1 - 800, tier_face(2) - 500),
            _ => ((x0 + x1) / 2 + 400, tier_face(2) + 850),
        };
        let top = tier_top(k);
        out.push(Solid::cm(
            [cx - CAIRN.0 / 2, top - 100, cz - CAIRN.0 / 2],
            [cx + CAIRN.0 / 2, top + CAIRN.1, cz + CAIRN.0 / 2],
            Material::Rock,
        ));
    }
    out
}

/// **The top's broken rim** (the lake-facing edge of the highest tier): a low
/// parapet on the lip of each strip of the top's front, [`RIM`] high and thick,
/// so the edge that looks over the lake is not a bare line to leap off (a fall
/// past about 49 m kills, `tuning::fall_free`) -- except where a heap comes up
/// onto the top, which is the view gap, and into the fall's hole from it. A
/// parapet is a low box on the strip, not a pillar from the floor (a pillar is
/// drawn as a spire its whole height).
pub const RIM: (i32, i32, i32) = (100, 60, 100);
pub fn rim() -> Vec<Solid> {
    let k = TIERS - 1;
    let face = tier_face(k);
    let top = tier_top(k);
    let (h, t, under) = RIM;
    let held = held(Face {
        tier: k,
        side: Side::Front,
    });
    front_strips(k)
        .into_iter()
        .filter(|&(u0, u1, _)| !held.iter().any(|&(h0, h1, _)| u1 > h0 && u0 < h1))
        .map(|(u0, u1, r)| {
            Solid::cm(
                [u0 + 40, top - under, face + r + 20],
                [u1 - 40, top + h, face + r + 20 + t],
                Material::Rock,
            )
        })
        .collect()
}

/// **Every box**, for the plan.
pub fn solids() -> Vec<Solid> {
    let mut out = crag();
    out.extend(blocks());
    out.extend(talus());
    out.extend(cairns());
    out.extend(rim());
    out.extend(stones());
    out
}

/// **Where the way up stands**, as a box in metres `(x0, x1, z0, z1)` that
/// nothing else is to be put in (the growth's table asks).
pub const fn footprint() -> (i32, i32, i32, i32) {
    (-128, 5, 530, 700)
}

/// **Put the way up on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}
