//! **The shape of the one giant trunk a player sees** (`docs/world/trunk25`):
//! its shaft, the swells that keep it from being a tub, the buttress roots and
//! the boughs of its head. One table, read by the simulation (every solid is
//! made from it) and by the drawing (the same functions).
//!
//! **What may stand proud of what.** The functions give the smooth face. Where
//! a body or a camera reaches, the solids stand no more than a step (0.65 m)
//! off it. The boughs, from 66 m up, are out of reach: their sections stand up
//! to 1.4 m off the smooth line.
//!
//! **Data and pure functions, integers only**: lengths are centimetres, `x`
//! and `z` are map centimetres, heights are over the lake. A bearing is a
//! 16-bit turn, 0 toward +x, a quarter toward +z.

use super::layout::STEMS;
use crate::arena::{Material, Solid};
use crate::fixed::Fx;
use crate::math::V3;

/// The trunk's axis, map centimetres.
pub const AXIS: (i32, i32) = (STEMS[0].0 * 100, STEMS[0].1 * 100);
/// The shaft's foot and head, heights.
pub const FOOT: i32 = -500;
pub const ROOF: i32 = super::layout::SHELF_UNDER * 100;
/// What a root's flanks stand on, under the lake's bed.
pub const BED: i32 = -400;

/// A point of a root's centre line: where, how high its crest is, and half
/// its width at the crest and at the bed. Between two, everything is straight.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: i32,
    pub z: i32,
    pub crest: i32,
    pub half: i32,
    pub foot: i32,
}

const fn node(x: i32, z: i32, crest: i32, half: i32, foot: i32) -> Node {
    Node {
        x,
        z,
        crest,
        half,
        foot,
    }
}

/// A buttress root, from inside the bark out to where it dives in the lake.
#[derive(Clone, Copy, Debug)]
pub struct Root {
    pub name: &'static str,
    pub nodes: &'static [Node],
}

/// A bough of the head: rows of `(height, x, z, radius)`, `x` and `z` from
/// the axis. It begins inside the shaft and goes out into the roof.
#[derive(Clone, Copy, Debug)]
pub struct Bough {
    pub name: &'static str,
    pub rows: [(i32, i32, i32, i32); 8],
}

/// **The buttress roots**, bunched and uneven, a wide bare bay between the
/// long root and the far great one, toward the wake ledge.
pub const ROOTS: [Root; 8] = [
    Root {
        name: "the long root",
        nodes: &[
            node(-19897, 63733, 5600, 320, 700),
            node(-18318, 63533, 4000, 460, 1200),
            node(-17543, 63348, 2400, 420, 1050),
            node(-15897, 62721, 1700, 480, 1150),
            node(-14116, 63430, 1000, 400, 950),
            node(-12482, 64218, 400, 440, 980),
            node(-10962, 63510, -150, 220, 400),
        ],
    },
    Root {
        name: "the far great root",
        nodes: &[
            node(-26418, 59635, 6200, 340, 900),
            node(-27225, 57888, 4800, 440, 1300),
            node(-27751, 56440, 3600, 360, 1100),
            node(-26665, 53486, 2100, 360, 1300),
            node(-26347, 51185, 900, 240, 900),
            node(-28198, 48956, 100, 140, 400),
        ],
    },
    Root {
        name: "the forked root",
        nodes: &[
            node(-20510, 65288, 3800, 280, 800),
            node(-17494, 66439, 1700, 220, 750),
            node(-14952, 66136, 800, 260, 800),
            node(-12350, 67627, -50, 100, 300),
        ],
    },
    Root {
        name: "its fork",
        nodes: &[
            node(-14952, 66136, 800, 180, 500),
            node(-14736, 69230, 400, 140, 380),
            node(-13950, 70380, -50, 80, 200),
        ],
    },
    Root {
        name: "the west root",
        nodes: &[
            node(-27549, 60359, 3600, 240, 750),
            node(-29781, 57881, 1500, 240, 800),
            node(-30078, 55549, 700, 180, 550),
            node(-31464, 54417, -50, 100, 300),
        ],
    },
    Root {
        name: "a small root, north",
        nodes: &[
            node(-21056, 67082, 1800, 200, 600),
            node(-18872, 69518, 600, 140, 450),
            node(-17152, 70132, -50, 80, 200),
        ],
    },
    Root {
        name: "a small root, west",
        nodes: &[
            node(-28834, 61214, 1300, 180, 500),
            node(-31315, 60054, 600, 130, 400),
            node(-32012, 59090, -50, 80, 200),
        ],
    },
    Root {
        name: "a small root, behind",
        nodes: &[
            node(-28913, 67057, 1500, 200, 600),
            node(-31783, 67916, 500, 130, 450),
            node(-32850, 69098, -50, 80, 200),
        ],
    },
];

/// **The head's four boughs**: `(height, x, z, radius)` of each section,
/// `x` and `z` from the trunk's axis, centimetres.
pub const BOUGHS: [Bough; 4] = [
    Bough {
        name: "over the long root",
        rows: [
            (6600, 3381, -355, 2100),
            (7600, 3654, -439, 2320),
            (8600, 3924, -532, 2540),
            (9600, 4193, -632, 2860),
            (10500, 4459, -740, 3280),
            (11500, 4723, -857, 4000),
            (12500, 4984, -982, 4920),
            (13500, 5243, -1114, 6040),
        ],
    },
    Bough {
        name: "over the far great root",
        rows: [
            (6600, -880, -3284, 2000),
            (7600, -865, -3546, 2150),
            (8600, -839, -3809, 2400),
            (9600, -802, -4072, 2750),
            (10500, -753, -4335, 3100),
            (11500, -693, -4598, 3550),
            (12500, -621, -4860, 4100),
            (13500, -538, -5122, 4850),
        ],
    },
    Bough {
        name: "behind",
        rows: [
            (6600, -2446, 2362, 2000),
            (7600, -2676, 2483, 2050),
            (8600, -2911, 2595, 2200),
            (9600, -3152, 2699, 2350),
            (10500, -3399, 2795, 2600),
            (11500, -3650, 2881, 2950),
            (12500, -3906, 2959, 3400),
            (13500, -4166, 3027, 4050),
        ],
    },
    Bough {
        name: "north",
        rows: [
            (6600, 2605, 2185, 2000),
            (7600, 2749, 2401, 1950),
            (8600, 2885, 2624, 2000),
            (9600, 3014, 2853, 2150),
            (10500, 3134, 3088, 2400),
            (11500, 3247, 3329, 2650),
            (12500, 3351, 3575, 3100),
            (13500, 3446, 3827, 3650),
        ],
    },
];

/// **The swells of the shaft**, which keep it from being a cylinder:
/// `(x, z)` from the axis, the height each dies into the shaft, its radius at
/// the lake's bed and there.
pub const SWELLS: [(i32, i32, i32, i32, i32); 4] = [
    (945, -4092, 9600, 4000, 667),
    (3575, -2895, 8000, 3400, 684),
    (-4069, -500, 9000, 4000, 923),
    (851, 4826, 7000, 3000, 645),
];

/// The most a crest slab steps where nobody is meant to walk, and where the
/// way runs.
const STEP: i32 = 65;
const WALKED: i32 = 20;
/// The longest slab of a crest, and how far one runs on under the next.
const SLAB: i32 = 450;
const LAP: i32 = 150;

fn hypot(x: i64, z: i64) -> i64 {
    (x * x + z * z).isqrt()
}

fn lerp(a: i32, b: i32, t: i64, len: i64) -> i32 {
    a + ((b - a) as i64 * t / len.max(1)) as i32
}

/// How long a root's centre line is.
pub fn root_length(r: &Root) -> i32 {
    r.nodes
        .windows(2)
        .map(|w| hypot((w[1].x - w[0].x) as i64, (w[1].z - w[0].z) as i64) as i32)
        .sum()
}

/// **A root `s` along its centre line** from the bark's end.
pub fn root_at(r: &Root, s: i32) -> Node {
    let mut left = s.max(0) as i64;
    let last = r.nodes.len() - 1;
    for (i, w) in r.nodes.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let len = hypot((b.x - a.x) as i64, (b.z - a.z) as i64);
        if left <= len || i + 1 == last {
            let t = left.min(len);
            return node(
                lerp(a.x, b.x, t, len),
                lerp(a.z, b.z, t, len),
                lerp(a.crest, b.crest, t, len),
                lerp(a.half, b.half, t, len),
                lerp(a.foot, b.foot, t, len),
            );
        }
        left -= len;
    }
    r.nodes[last]
}

/// Half a root's width at a height, `n` being its section.
pub fn root_half(n: &Node, y: i32) -> i32 {
    lerp(
        n.foot,
        n.half,
        (y.clamp(BED, n.crest.max(BED)) - BED) as i64,
        (n.crest - BED) as i64,
    )
}

/// The smooth shaft's radius at a height, without its swells.
fn shaft_round(y: i32) -> i32 {
    let (_, _, r, flare) = STEMS[0];
    lerp(
        r * 100,
        r * flare,
        (y.clamp(FOOT, ROOF) - FOOT) as i64,
        (ROOF - FOOT) as i64,
    )
}

/// How far from the axis along a bearing a circle reaches: 0 if the ray from
/// the axis misses it.
fn reach(turn: u16, x: i32, z: i32, r: i32) -> i32 {
    let d = V3::from_turns(Fx::from_raw(turn as i32));
    let (c, s) = (d.x.raw() as i64, d.z.raw() as i64);
    let (x, z, r) = (x as i64, z as i64, r as i64);
    let along = (x * c + z * s) >> 16;
    let off = ((x * s - z * c) >> 16).abs();
    if off >= r {
        return 0;
    }
    (along + (r * r - off * off).isqrt()).max(0) as i32
}

/// **The shaft's radius** at a height and a bearing, its swells counted.
pub fn shaft_radius(y: i32, turn: u16) -> i32 {
    SWELLS
        .iter()
        .filter(|w| y <= w.2)
        .map(|&(x, z, top, r0, r1)| {
            let r = lerp(r0, r1, (y.max(FOOT) - FOOT) as i64, (top - FOOT) as i64);
            reach(turn, x, z, r)
        })
        .fold(shaft_round(y), i32::max)
}

/// **A bough's section** at a height: its middle from the axis and its
/// radius; `None` under it and over the roof.
pub fn bough_at(b: &Bough, y: i32) -> Option<(i32, i32, i32)> {
    b.rows.windows(2).find_map(|w| {
        let (a, c) = (w[0], w[1]);
        (y >= a.0 && y <= c.0).then(|| {
            let (t, len) = ((y - a.0) as i64, (c.0 - a.0) as i64);
            (
                lerp(a.1, c.1, t, len),
                lerp(a.2, c.2, t, len),
                lerp(a.3, c.3, t, len),
            )
        })
    })
}

/// **The trunk's outline**: the shaft and the boughs together.
pub fn trunk_radius(y: i32, turn: u16) -> i32 {
    BOUGHS
        .iter()
        .filter_map(|b| bough_at(b, y))
        .map(|(x, z, r)| reach(turn, x, z, r))
        .fold(shaft_radius(y, turn), i32::max)
}

fn c(v: i32) -> Fx {
    crate::arena::cm(v)
}

fn round(x: i32, z: i32, y: (i32, i32), r: (i32, i32)) -> Solid {
    Solid::round(c(x), c(z), c(y.0), c(y.1), c(r.0), c(r.1), Material::Wood)
}

/// Is a disc wholly inside the shaft's wood at a height?
fn buried(x: i32, z: i32, r: i32, y: i32) -> bool {
    hypot((x - AXIS.0) as i64, (z - AXIS.1) as i64) as i32 + r < shaft_round(y)
}

/// The shaft's swells, as solids.
pub fn swells() -> Vec<Solid> {
    SWELLS
        .iter()
        .map(|&(x, z, top, r0, r1)| round(AXIS.0 + x, AXIS.1 + z, (FOOT, top), (r0, r1)))
        .collect()
}

/// The boughs, as solids: a round taper between each row and the next.
pub fn bough_solids() -> Vec<Solid> {
    BOUGHS
        .iter()
        .flat_map(|b| {
            b.rows.windows(2).map(|w| {
                let (a, d) = (w[0], w[1]);
                round(
                    AXIS.0 + (a.1 + d.1) / 2,
                    AXIS.1 + (a.2 + d.2) / 2,
                    (a.0, d.0),
                    (a.3, d.3),
                )
            })
        })
        .collect()
}

/// Is this stretch of a root part of the way up, run on foot?
fn walked(k: usize, crest: i32) -> bool {
    k == 0 && crest <= 2500
}

/// **A root's solids.** Its flanks are round tapers set along it, each from
/// the foot's width at the bed to the width the face has where the taper
/// ends; its crest is turned slabs, a step apart, over them.
pub fn root_solids(k: usize) -> Vec<Solid> {
    let r = &ROOTS[k];
    let len = root_length(r);
    let mut out = Vec::new();
    // The flanks.
    let mut s = 0;
    loop {
        let n = root_at(r, s);
        // Its top is under the crest as far down the root as its disc runs.
        let mut low = n.crest;
        for _ in 0..3 {
            let out = root_half(&n, low);
            low = low.min(root_at(r, s + out).crest - 20);
        }
        if low > -150 && !buried(n.x, n.z, n.foot, low) {
            out.push(round(n.x, n.z, (BED, low), (n.foot, root_half(&n, low))));
        }
        if s >= len {
            break;
        }
        // Scallops between two tapers no more than half a metre deep.
        let gap = 2 * ((n.half as i64 * 100).isqrt() as i32);
        s = (s + gap.max(100)).min(len);
    }
    // The outer corner of each bend, which no slab's square end fills.
    let mut s = 0;
    for w in r.nodes.windows(2).take(r.nodes.len() - 2) {
        s += hypot((w[1].x - w[0].x) as i64, (w[1].z - w[0].z) as i64) as i32;
        let n = w[1];
        // As the tapers: under the crest as far down the root as it runs.
        let mut top = n.crest;
        for _ in 0..3 {
            top = top.min(root_at(r, s + root_half(&n, top)).crest + 60);
        }
        if !buried(n.x, n.z, n.half, top) {
            out.push(round(
                n.x,
                n.z,
                (BED, top),
                (root_half(&n, BED), root_half(&n, top)),
            ));
        }
        // A short slab across the corner at the crest's own height, lying
        // halfway between the two headings.
        let (a, b) = (root_at(r, s - 300), root_at(r, s + 300));
        // Short enough to stand no more than 0.6 m over the root below.
        let drop = (n.crest - root_at(r, s + 300).crest).max(1);
        let long = (60 * 300 / drop).clamp(30, 120);
        if !buried(n.x, n.z, n.half, n.crest) {
            out.push(Solid::turned(
                c(n.x),
                c(n.z),
                c((top - 150).max(BED)),
                c(n.crest),
                c(long),
                c(n.half),
                crate::math::atan2_turns(c(b.z - a.z), c(b.x - a.x)),
                Material::Wood,
            ));
        }
    }
    // The crest, from the tip in: a slab ends where the crest has risen a
    // step, or at the longest a slab may be.
    let mut far = len;
    while far > 0 {
        let low = root_at(r, far).crest;
        let step = if walked(k, low) { WALKED } else { STEP };
        let mut near = far;
        while near > 0 && far - near < SLAB && root_at(r, near - 10).crest - low <= step {
            near -= 10;
        }
        let near = near.min(far - 10).max(0);
        let up = root_at(r, near).crest - low;
        // The face runs from `low` to `low + up`: the slab's top stands no
        // more than half a metre over it and never under it by a step.
        let top = low + if walked(k, low) { up } else { up.min(50) };
        let (a, b) = ((near - (far - near).min(LAP)).max(0), far);
        let (pa, pb) = (root_at(r, a), root_at(r, b));
        // About the middle of the chord, so that at a bend neither end runs
        // on past the line.
        // As wide as the face is a little way down it.
        let half = root_half(&root_at(r, (a + b) / 2), low - 60);
        let mid = node((pa.x + pb.x) / 2, (pa.z + pb.z) / 2, 0, half, 0);
        let (dx, dz) = (pb.x - pa.x, pb.z - pa.z);
        let half_long = hypot(dx as i64, dz as i64) as i32 / 2;
        // Down into the taper under it.
        let under = root_at(r, far + mid.half).crest.min(low) - 150;
        // Near the lake it is filled to the bed: nothing to swim under.
        let under = if under < 100 { BED } else { under };
        if !buried(mid.x, mid.z, half_long + mid.half, under) {
            out.push(Solid::turned(
                c(mid.x),
                c(mid.z),
                c(under),
                c(top),
                c(half_long.max(10)),
                c(mid.half),
                crate::math::atan2_turns(c(dz), c(dx)),
                Material::Wood,
            ));
        }
        far = near;
    }
    out
}

/// **Every solid of the shape** but the shaft itself (`super::layout`).
pub fn solids() -> Vec<Solid> {
    let mut out = swells();
    out.extend(bough_solids());
    out.extend((0..ROOTS.len()).flat_map(root_solids));
    out
}

/// **Put the shape on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}
