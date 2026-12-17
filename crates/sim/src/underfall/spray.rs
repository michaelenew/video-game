//! **A way up beside the great fall, and the den at the top of it** (round 4,
//! `docs/world/up4-ideas-h.md` #3, #4 and #5, `docs/world/stops4-ideas-h.md`
//! #4; the blind testers asked for "a way up the cliffs" and "the den", and
//! nothing beside the fall read as either).
//!
//! **What was measured, and what it changed.** The fall pours through a hole
//! in the lid (`rent::FALL_HOLE`, `x` -38..30) off the notch at `z` 584, as a
//! water box `x` -18..18, `z` 586..598. There is **no wall beside it**: the
//! floor under the lid is the lake's bed, flat at -3 m from `z` 440 to 640
//! across the whole width of the hall (the plunge pool's bank begins east of
//! the fall at `z` 600 and west of `x` -40 at `z` 640), the lid is 135 m over
//! it, and the cliffs the testers saw are that lid's edge. So the wall is
//! built: a crag standing on the flat west of the fall, its face to the
//! wake spot, in steps (the silhouette is the first thing read at 546 m:
//! three tiers, the lowest 31 m, the highest 83 m over the floor), and in
//! the face of the lowest tier the den.
//!
//! **The way up** is four ledges ([`ledges`]) along the foot of that face,
//! rising toward the fall: the first at the west end, where a body comes up
//! from the lake's floor, the last (the porch) under the den's mouth, the
//! nearest to the fall. Each is a pillar from the floor, [`RISE`] higher
//! than the last (2.2 m, 3.5 at the most with the jitter; a Novice's held
//! jump rises 4.0; the first, 3.3 m, stands clear of the lake's surface), a gap of [`GAP`] metres between each (the held jump is
//! 6.3 m long), and the porch is 9.9 m over the floor, so a slab [`spill`] stands in
//! front of it, 3.3 m lower, and a body that steps off the porch pays
//! nothing for the fall (`tuning::fall_free` is 9). The tunnel is a straight shaft, [`TUNNEL_DEEP`]
//! deep, a floor and a roof the height of a hall, with no step in it: the
//! way back is the way in.
//!
//! **The climb up the crag** ([`climb`], 2026-12-17): the crag's silhouette is a
//! stair, so it is one. From the porch a switchback of ledges runs west up the
//! lowest tier's face, east up the middle's, west up the top's and round its
//! west corner, each ledge [`CLIMB_LEDGE`] long, [`CLIMB_GAP`] from the last and
//! [`CLIMB_DEEP`] out of the face, a share of the way up each time (2.4 to
//! 2.8 m a step). Each tier's top is a place to stand and look
//! ([`cairns`]); from the highest, 83 m over the floor, the fall's hole in the
//! lid is in plain view. (`tuning::fall_free` is 9 m and a fall costs 25 a
//! metre past it of 1000: a fall past about 49 m kills, and lands on the floor
//! or a lower tier, both of which walk out.)
//!
//! **The stones in the spray** ([`stones`]): slabs standing out of the
//! lake's floor in front of the fall, by a rule. A jittered grid of cells
//! over the field; a cell holds a stone with a chance that falls off
//! with its distance from the fall's foot, and a stone's height rises toward
//! it, so the field climbs to the fall like a heap of its own spillings. They
//! are low (never over 3.4 m: a held jump gets onto any) and never nearer
//! the ledges than [`CLEAR`].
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

/// **The ledges**: how many, the rise from one to the next and its
/// jitter, the gap between two and its jitter, a ledge's width and depth
/// (with jitter), all in centimetres.
pub const STEPS: usize = 4;
/// The first ledge's rise from the lake's floor: 3.3 m, so that its top stands
/// clear of the water (the lake is 3 m deep under the fall, surface at `y` 0)
/// and the climb begins where it can be seen; the rest [`RISE`].
pub const FIRST_RISE: i32 = 330;
pub const RISE: i32 = 220;
pub const RISE_JITTER: i32 = 20;
pub const GAP: i32 = 260;
pub const GAP_JITTER: i32 = 80;
pub const WIDE: i32 = 900;
pub const WIDE_JITTER: i32 = 100;
pub const DEEP: i32 = 700;
pub const DEEP_JITTER: i32 = 80;
/// The porch is as wide as the mouth and this much more at each side.
pub const PORCH_MARGIN: i32 = 200;
pub const PORCH_DEEP: i32 = 900;
/// **The spill under the porch**: a step down in front of it, this far below
/// it and this deep, so that a body that walks off the porch's front falls
/// 3.3 m and not the 9.9 it is over the floor (`tuning::fall_free` is 9).
pub const SPILL: (i32, i32) = (330, 600);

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

/// **The climb up the crag** ([`climb`]): the same kind of rule as the foot
/// ledges, carried up each tier's face to its top, so that the stair the
/// silhouette promises is one. Each run lays [`CLIMB_LEDGE`] long ledges,
/// [`CLIMB_GAP`] apart, standing [`CLIMB_DEEP`] out of a face, every top
/// the same share of the way from what it starts on to the tier's top
/// (about 2.6 to 2.9 m a step: a Novice's held jump rises 4.0, and 3.5 is
/// the most the plan wants). **No gap**: the ledges touch, a stair along the
/// face, so that nothing is a pit under the camera and every hop is a step up.
/// The three runs go west, east, west -- the
/// way a switchback does -- so a body arrives at the end of one where the
/// next begins; the last run turns the corner of the top tier's west side.
/// Ledge, gap and depth, with jitter, in centimetres.
pub const CLIMB_LEDGE: (i32, i32) = (320, 15);
pub const CLIMB_GAP: (i32, i32) = (0, 0);
pub const CLIMB_DEEP: [(i32, i32); 3] = [(340, 30), (850, 50), (600, 30)];
/// The tops' own jitter about an even rise.
pub const CLIMB_RISE_JITTER: i32 = 15;
/// How many ledges each run of the climb has: along the lowest tier's face
/// (west of the porch), along the middle's (east), along the top's (west)
/// and round the top's west corner.
pub const CLIMB_RUNS: [(usize, usize); 3] = [(14, 0), (14, 0), (11, 3)];
/// How far in front of the top tier's face the first ledge round its corner
/// begins, so that the hop to it is straight sideways.
pub const CLIMB_CORNER: i32 = 100;
/// How far in from the end of a face the first ledge of a run stands.
pub const CLIMB_START: i32 = 200;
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

/// One ledge: `x`, `z` from-to, and the height of its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ledge {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub top: i32,
}

impl Ledge {
    pub fn solid(&self) -> Solid {
        Solid::cm(
            [self.x.0, FOOT, self.z.0],
            [self.x.1, self.top, self.z.1],
            Material::Stone,
        )
    }
}

/// **The ledges**, the first (lowest) to the porch: tops from the floor up,
/// then laid from the porch back along the crag's face, the way up rising
/// toward the fall.
pub fn ledges() -> Vec<Ledge> {
    let mut tops = [0i32; STEPS];
    let mut t = FLOOR;
    for (i, top) in tops.iter_mut().enumerate() {
        t += if i == 0 {
            FIRST_RISE
        } else {
            RISE + jitter(11, i as u32, RISE_JITTER)
        };
        *top = t;
    }
    let mut out = vec![
        Ledge {
            x: (0, 0),
            z: (0, 0),
            top: 0
        };
        STEPS
    ];
    // The porch, under the mouth.
    let last = STEPS - 1;
    out[last] = Ledge {
        x: (MOUTH_X.0 - PORCH_MARGIN, MOUTH_X.1 + PORCH_MARGIN),
        z: (FACE_Z - PORCH_DEEP, FACE_Z),
        top: tops[last],
    };
    for i in (0..last).rev() {
        let s = 100 + i as u32;
        let gap = GAP + jitter(s, 1, GAP_JITTER);
        let wide = WIDE + jitter(s, 2, WIDE_JITTER);
        let deep = DEEP + jitter(s, 3, DEEP_JITTER);
        let x1 = out[i + 1].x.0 - gap;
        out[i] = Ledge {
            x: (x1 - wide, x1),
            z: (FACE_Z - deep, FACE_Z),
            top: tops[i],
        };
    }
    out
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

/// **The climb**, in order from the porch up: the ledges to the top of the
/// lowest tier (west of the porch), along the middle's face (east), and
/// along the top's (west) and round its west corner. See [`CLIMB_LEDGE`].
pub fn climb() -> Vec<Ledge> {
    let mut out: Vec<Ledge> = Vec::new();
    let porch = ledges()[STEPS - 1];
    let mut at = porch.top;
    let mut seed = 300u32;
    for (tier, &(face_n, side_n)) in CLIMB_RUNS.iter().enumerate() {
        let tier = tier as i32;
        let west = tier != 1;
        let face = tier_face(tier);
        let (x0, x1) = tier_x(tier);
        let end = tier_top(tier);
        let steps = (face_n + side_n) as i32 + 1;
        // Where the first ledge's near edge is: from the porch's west end;
        // else a little in from the end of the face the last run left.
        let mut x = match tier {
            0 => porch.x.0 - CLIMB_GAP.0,
            1 => x0 + CLIMB_START,
            _ => x1 - CLIMB_START,
        };
        let mut z = face - CLIMB_CORNER;
        for i in 0..face_n + side_n {
            seed += 1;
            let len = CLIMB_LEDGE.0 + jitter(seed, 1, CLIMB_LEDGE.1);
            let gap = CLIMB_GAP.0 + jitter(seed, 2, CLIMB_GAP.1);
            let deep = CLIMB_DEEP[tier as usize].0 + jitter(seed, 3, CLIMB_DEEP[tier as usize].1);
            let last = i as i32 + 1 == steps;
            let top = at
                + (end - at) * (i as i32 + 1) / steps
                + if last {
                    0
                } else {
                    jitter(seed, 4, CLIMB_RISE_JITTER)
                };
            if i < face_n {
                let (mut a, b) = if west { (x - len, x) } else { (x, x + len) };
                // The last ledge before a corner runs on to it, so the hop
                // round is a step up and not a jump.
                if west && side_n > 0 && i + 1 == face_n {
                    a = a.min(x0);
                }
                out.push(Ledge {
                    x: (a, b),
                    z: (face - deep, face),
                    top,
                });
                x = if west { a - gap } else { b + gap };
            } else {
                // Round the west corner of the face, up its side.
                out.push(Ledge {
                    x: (x0 - deep, x0),
                    z: (z, z + len),
                    top,
                });
                z += len + gap;
            }
        }
        at = end;
    }
    out
}

/// The spill: a slab in front of the porch, [`SPILL`] lower.
pub fn spill() -> Solid {
    let p = ledges()[STEPS - 1];
    Solid::cm(
        [p.x.0, FOOT, p.z.0 - SPILL.1],
        [p.x.1, p.top - SPILL.0, p.z.0],
        Material::Stone,
    )
}

/// The height of the porch and of the tunnel's floor.
pub fn porch_top() -> i32 {
    ledges()[STEPS - 1].top
}

/// **The mouth** as the space a body goes through: `x` from, to; `y` from
/// (the porch), to (under the lintel); `z` from the face to the tunnel's end.
pub fn mouth() -> ([i32; 3], [i32; 3]) {
    let p = porch_top();
    (
        [MOUTH_X.0, p, FACE_Z],
        [MOUTH_X.1, p + MOUTH_H, FACE_Z + TUNNEL_DEEP],
    )
}

/// The crag is **sand-coloured** (`Material::Sand`): the one pale, warm
/// thing in a hall of blue-grey rock, so that it is read from the wake spot
/// before anything else beside the fall. (A burrower may go under it; the
/// ledges, which are what a body stands on, are stone.)
fn rock(lo: [i32; 3], hi: [i32; 3]) -> Solid {
    Solid::cm(lo, hi, Material::Sand)
}

/// **The crag**: tiers in steps, and the den cut in the face of the lowest.
/// Every tier is a column from [`FOOT`], so none hangs; the upper tiers
/// stand behind the tunnel's end, so none is over it.
pub fn crag() -> Vec<Solid> {
    let mut out = Vec::new();
    let (x0, x1) = CRAG_X;
    let p = porch_top();
    let top = FLOOR + BASE_TOP;
    let (mx0, mx1) = MOUTH_X;
    let end = FACE_Z + TUNNEL_DEEP;
    // The lowest tier, round the den.
    out.push(rock([x0, FOOT, FACE_Z], [mx0, top, BACK_Z]));
    out.push(rock([mx1, FOOT, FACE_Z], [x1, top, BACK_Z]));
    out.push(rock([mx0, FOOT, end], [mx1, top, BACK_Z]));
    // The tunnel's floor, the porch's height, and its roof.
    out.push(rock([mx0, FOOT, FACE_Z], [mx1, p, end]));
    out.push(rock([mx0, p + MOUTH_H, FACE_Z], [mx1, top, end]));
    // The corbels that make the top of the hole round.
    for (a, b) in [(mx0, mx0 + CORBEL.0 + 100), (mx1 - CORBEL.0 - 100, mx1)] {
        out.push(rock(
            [a, p + MOUTH_H - CORBEL.1, FACE_Z],
            [b, p + MOUTH_H, end],
        ));
    }
    // The tiers above, set back past the tunnel's end.
    for k in 1..TIERS {
        out.push(rock(
            [x0 + k * TIER_SIDE, FOOT, end + (k - 1) * TIER_BACK],
            [x1 - k * TIER_SIDE, top + k * TIER_RISE, BACK_Z],
        ));
    }
    out
}

/// **The stones in the spray**: one per cell of a jittered grid, by chance,
/// densest and highest at the fall's foot.
pub fn stones() -> Vec<Solid> {
    let route = ledges();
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

/// Is a stone clear of the ledges, the crag and the fall's water by
/// [`CLEAR`]?
fn clear_of(b: &Solid, route: &[Ledge]) -> bool {
    let cm = |v: crate::fixed::Fx| (v.raw() as i64 * 100 / 65536) as i32;
    let (x0, x1, z0, z1) = (cm(b.min.x), cm(b.max.x), cm(b.min.z), cm(b.max.z));
    let apart = |ax: (i32, i32), az: (i32, i32)| {
        x1 + CLEAR <= ax.0 || x0 - CLEAR >= ax.1 || z1 + CLEAR <= az.0 || z0 - CLEAR >= az.1
    };
    route.iter().all(|l| apart(l.x, l.z))
        && apart(
            (route[STEPS - 1].x.0, route[STEPS - 1].x.1),
            (route[STEPS - 1].z.0 - SPILL.1, route[STEPS - 1].z.0),
        )
        && apart(CRAG_X, (FACE_Z, BACK_Z))
        && apart(WATER.0, WATER.1)
}

/// **The cairns**: one on each tier's top, where the view is, off the way:
/// the lowest and middle at the east end (over the lake, the fall beside
/// it), the top's in the middle of its south edge, looking into the fall's
/// hole in the lid.
pub fn cairns() -> Vec<Solid> {
    let mut out = Vec::new();
    for k in 0..TIERS {
        let (x0, x1) = tier_x(k);
        let (cx, cz) = match k {
            0 => (x1 - 150, tier_face(1) - 700),
            1 => (x1 - 100, tier_face(2) - 400),
            _ => ((x0 + x1) / 2, tier_face(2) + 300),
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

/// **The top's broken rim** (the lake-facing edge of the highest tier): two
/// low walls along its south edge with the cairn's gap between, so the edge
/// that looks over the lake is not a bare lip to leap off (a fall past about
/// 49 m kills, `tuning::fall_free`). Under it the middle tier's top is only
/// 26 m down, which a body survives, and the view into the fall's hole is
/// from the gap, a few metres back from the edge.
pub const RIM: (i32, i32, i32) = (100, 60, 900);
pub fn rim() -> Vec<Solid> {
    let (x0, x1) = tier_x(TIERS - 1);
    let face = tier_face(TIERS - 1);
    let top = tier_top(TIERS - 1);
    let (h, t, len) = RIM;
    [(x0 + 400, x0 + 400 + len), (x1 - 400 - len, x1 - 400)]
        .iter()
        .map(|&(a, b)| Solid::cm([a, FOOT, face], [b, top + h, face + t], Material::Rock))
        .collect()
}

/// **Every box**, for the plan.
pub fn solids() -> Vec<Solid> {
    let mut out: Vec<Solid> = ledges().iter().map(Ledge::solid).collect();
    out.extend(climb().iter().map(Ledge::solid));
    out.extend(cairns());
    out.extend(rim());
    out.push(spill());
    out.extend(crag());
    out.extend(stones());
    out
}

/// **Where the way up stands**, as a box in metres `(x0, x1, z0, z1)` that
/// nothing else is to be put in (the growth's table asks).
pub const fn footprint() -> (i32, i32, i32, i32) {
    (-112, 5, 530, 645)
}

/// **Put the way up on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}
