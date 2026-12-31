//! **The shape of the one giant trunk a player sees** (`docs/world/trunk25`):
//! its shaft, the swells that keep it from being a tub, the buttress roots and
//! the boughs of its head. One table, read by the simulation (every solid is
//! made from it) and by the drawing (the same functions).
//!
//! **What may stand proud of what.** The functions give the smooth face. Where
//! a body or a camera reaches, the solids stand no more than a step (0.65 m)
//! off it. The boughs, from 66 m up, are out of reach: their sections stand up
//! to 2.5 m off the smooth line. There is no one radius a bearing for the
//! head: between a bough and the shaft there is air. The drawing reads
//! [`shaft_radius`] and [`bough_at`].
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
/// **The crest a root ends at where it runs out into deep water: one nose**,
/// straight sided and round at its end, its top a height a swimmer climbs out
/// on to from any side. A root whose last node stands at this is one. The
/// nose is as wide as that node, and runs from where the crest has come down
/// to [`PAST_NOSE`].
pub const NOSE: i32 = 70;
/// How high the crest slabs behind a nose begin: over what a swimmer climbs,
/// so no slab between is a step out of the water that only one side reaches.
const PAST_NOSE: i32 = 85;
/// Behind a nose, the crest under which there are no flaring tapers (their
/// waist holds a swimmer off) and the slabs stand on the bed.
const NOSE_WALL: i32 = 350;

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
    /// A cleft across it that is jumped: from and to how far along it (from
    /// the bark's end) and the height of its floor. All nought for none.
    pub cleft: (i32, i32, i32),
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
pub const ROOTS: [Root; 12] = [
    Root {
        name: "the long root",
        nodes: &[
            node(25507, 29772, 5600, 320, 700),
            node(24515, 29932, 4000, 460, 1200),
            node(23722, 30049, 2380, 460, 1100),
            node(22426, 30151, 2115, 440, 1080),
            node(20265, 30061, 1340, 480, 1150),
            node(20115, 30055, 1340, 480, 1150),
            node(19970, 30015, 1340, 480, 1150),
            node(18389, 29580, 680, 440, 1000),
            node(18100, 29500, 680, 440, 1000),
            node(17806, 29559, 680, 440, 1000),
            node(16902, 29741, 300, 380, 860),
            node(16300, 29883, 75, 350, 400),
            node(15709, 30023, NOSE, 350, 350),
        ],
        cleft: (6300, 6700, 780),
    },
    Root {
        name: "the far great root",
        nodes: &[
            node(32118, 33865, 6200, 340, 900),
            node(32925, 35612, 4800, 440, 1300),
            node(33451, 37060, 3600, 360, 1100),
            node(32365, 40014, 2100, 360, 1300),
            node(32047, 42315, 900, 240, 900),
            // In deep water here. Keep the last six metres level so
            // swimmers can reach the nose from either side.
            node(33515, 44083, 80, 165, 180),
            node(33898, 44544, NOSE, 140, 140),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "the forked root",
        nodes: &[
            node(26210, 28212, 3800, 280, 800),
            node(23194, 27061, 1700, 220, 750),
            // The old stair past the bend ends in broken wood over it.
            node(21000, 27322, 1600, 250, 790),
            node(20652, 27364, 800, 260, 800),
            // A flat landing where the stair, its fork and the arch meet: two
            // stairs crossing put lips side by side, which stop a walker.
            node(20218, 27115, 800, 260, 800),
            // Low for its last stretch: a nose long enough to stand on.
            node(18547, 26158, 80, 250, 260),
            node(18417, 26083, NOSE, 250, 250),
        ],
        cleft: (5440, 5790, 800),
    },
    Root {
        name: "its fork",
        nodes: &[
            node(20652, 27364, 800, 180, 500),
            node(20617, 26865, 800, 180, 500),
            node(20436, 24270, 400, 140, 380),
            node(19860, 23427, NOSE, 200, 200),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "the east root",
        nodes: &[
            node(33249, 33141, 3600, 240, 750),
            node(35481, 35619, 1500, 240, 800),
            node(35778, 37951, 700, 180, 550),
            node(37164, 39083, -50, 100, 300),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "a small root, south",
        nodes: &[
            node(26756, 26418, 1800, 200, 600),
            node(24572, 23982, 600, 140, 450),
            node(22852, 23368, -50, 80, 200),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "a small root, east",
        nodes: &[
            node(34534, 32286, 1300, 180, 500),
            node(37015, 33446, 600, 130, 400),
            node(37712, 34410, -50, 80, 200),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "a small root, behind",
        nodes: &[
            node(34613, 26443, 1500, 200, 600),
            node(37483, 25584, 500, 130, 450),
            node(38550, 24402, -50, 80, 200),
        ],
        cleft: (0, 0, 0),
    },
    // **The toes**: low spurs a swimmer climbs out on where the walls
    // between the roots are too high for a hand. A flat one is walked back
    // off; the one in the hollow walks up to the fork, and runs on to the
    // shaft so that no swimmer goes round its end. Keep them last.
    Root {
        name: "the toe under the long root",
        nodes: &[
            node(23000, 30600, NOSE, 250, 260),
            node(22500, 32100, NOSE, 250, 250),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "the toe between the roots",
        nodes: &[
            node(20900, 29200, NOSE, 250, 260),
            node(20600, 28000, NOSE, 250, 250),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "its arm toward the lake",
        nodes: &[
            node(20600, 28000, NOSE, 280, 290),
            node(19100, 27800, NOSE, 280, 280),
        ],
        cleft: (0, 0, 0),
    },
    Root {
        name: "the toe in the hollow",
        nodes: &[
            node(20530, 26300, 620, 220, 450),
            node(23136, 25355, 80, 250, 260),
            node(24600, 25200, NOSE, 250, 250),
        ],
        cleft: (0, 0, 0),
    },
];

/// **The head's four boughs**: `(height, x, z, radius)` of each section,
/// `x` and `z` from the trunk's axis, centimetres.
pub const BOUGHS: [Bough; 4] = [
    Bough {
        name: "over the long root",
        rows: [
            (6600, -3381, 355, 2100),
            (7600, -3830, 461, 2143),
            (8600, -4275, 579, 2186),
            (9600, -4718, 711, 2329),
            (10500, -5158, 857, 2571),
            (11500, -5594, 1015, 3114),
            (12500, -6027, 1187, 3857),
            (13500, -6456, 1372, 4800),
        ],
    },
    Bough {
        name: "over the far great root",
        rows: [
            (6600, 880, 3284, 2000),
            (7600, 894, 3664, 2029),
            (8600, 892, 4046, 2157),
            (9600, 872, 4429, 2386),
            (10500, 836, 4814, 2614),
            (11500, 784, 5198, 2943),
            (12500, 714, 5583, 3371),
            (13500, 627, 5967, 4000),
        ],
    },
    Bough {
        name: "behind",
        rows: [
            (6600, 2446, -2362, 2000),
            (7600, 2712, -2517, 2000),
            (8600, 2986, -2662, 2100),
            (9600, 3266, -2797, 2200),
            (10500, 3553, -2922, 2400),
            (11500, 3846, -3036, 2700),
            (12500, 4145, -3140, 3100),
            (13500, 4450, -3233, 3700),
        ],
    },
    Bough {
        name: "south",
        rows: [
            (6600, -2605, -2185, 2000),
            (7600, -2743, -2397, 1957),
            (8600, -2875, -2614, 2014),
            (9600, -2998, -2838, 2171),
            (10500, -3114, -3068, 2429),
            (11500, -3222, -3303, 2686),
            (12500, -3321, -3544, 3143),
            (13500, -3413, -3790, 3700),
        ],
    },
];

/// **The swells of the shaft**, which keep it from being a cylinder:
/// `(x, z)` from the axis, the height each dies into the shaft, its radius at
/// the lake's bed and there.
pub const SWELLS: [(i32, i32, i32, i32, i32); 4] = [
    (-945, 4092, 9600, 3400, 667),
    (-3575, 2895, 8000, 3400, 684),
    (4069, 500, 9000, 4000, 923),
    (-851, -4826, 7000, 3000, 645),
];

/// A point of a limb of the way: where, its top, half its width.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub x: i32,
    pub z: i32,
    pub top: i32,
    pub half: i32,
}

const fn joint(x: i32, z: i32, top: i32, half: i32) -> Joint {
    Joint { x, z, top, half }
}

/// A limb of the way, its joints from where it grows to its tip.
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub name: &'static str,
    pub nodes: &'static [Joint],
}

/// A broad round thing to stand on, against the bark: its middle, its top,
/// its radius at the top and underneath, and how thick.
#[derive(Clone, Copy, Debug)]
pub struct Rest {
    pub name: &'static str,
    pub x: i32,
    pub z: i32,
    pub top: i32,
    pub radius: i32,
    pub under: i32,
    pub deep: i32,
}

const fn rest(name: &'static str, at: (i32, i32), top: i32, r: (i32, i32), deep: i32) -> Rest {
    Rest {
        name,
        x: at.0,
        z: at.1,
        top,
        radius: r.0,
        under: r.1,
        deep,
    }
}

/// **The way up's limbs**: the low limb, run out along; the crown limb,
/// which crosses over it and hangs its end down to it, run in along; and its
/// fork toward the lake and the fall, run out to its end. Joints from the
/// bark (the fork: from the crown limb) to the tip; thinner all the way.
pub const LIMBS: [Limb; 4] = [
    Limb {
        name: "the low limb",
        nodes: &[
            joint(25100, 32660, 2950, 400),
            joint(23050, 33100, 3680, 345),
            joint(22600, 33330, 3780, 335),
            joint(21750, 34450, 4020, 300),
            joint(21000, 36000, 4260, 260),
            joint(19500, 37700, 4280, 190),
            joint(18600, 38400, 3950, 125),
        ],
    },
    Limb {
        name: "the crown limb",
        nodes: &[
            joint(25500, 32500, 5950, 500),
            joint(22700, 33900, 6050, 400),
            joint(21950, 34160, 6040, 370),
            joint(20900, 35150, 5575, 310),
            joint(19900, 36000, 5150, 250),
            joint(19600, 37000, 4815, 210),
            joint(19500, 37700, 4585, 180),
            joint(19450, 38150, 4445, 145),
        ],
    },
    Limb {
        name: "the fork",
        nodes: &[
            joint(22700, 33900, 6050, 300),
            joint(21300, 33700, 6040, 230),
            joint(19500, 33600, 6100, 160),
            joint(17800, 33650, 5980, 90),
        ],
    },
    // **The arched root**: the forked root's stair carried straight on into
    // the burl. From inside the burl down over the bend and into the forked
    // root's back, so that both its ends are buried. Keep it last.
    Limb {
        name: ARCH,
        nodes: &[
            joint(22900, 29910, 2245, 330),
            joint(22700, 29674, 2195, 310),
            joint(21880, 28760, 1580, 280),
            joint(21240, 28030, 1090, 260),
            joint(20850, 27588, 800, 250),
            joint(20652, 27364, 800, 240),
            joint(20450, 27140, 799, 190),
        ],
    },
];

/// The arched root's name: it grows from no bark and has no collar.
pub const ARCH: &str = "the arched root";

/// **The splinters of the broken stair**, behind its face: `(x, z, from, top,
/// radius at the foot, radius at the point)`.
pub const SPLINTERS: [(i32, i32, i32, i32, i32, i32); 2] = [
    (21095, 27385, 1500, 1870, 75, 15),
    (21165, 27200, 1500, 1730, 55, 12),
];

/// The burl and three shelves of fungus, in the order climbed, each against
/// the bark, none the others' size. From the third the low limb is jumped on
/// to.
pub const RESTS: [Rest; 4] = [
    rest("the burl", (23129, 30162), 2120, (800, 600), 360),
    rest("the first shelf", (23815, 30910), 2450, (440, 310), 150),
    rest("the second shelf", (24320, 31550), 2780, (360, 230), 120),
    rest("the third shelf", (24285, 32250), 3110, (420, 260), 140),
];

/// The most a crest slab steps where nobody is meant to walk, and where the
/// way runs.
const STEP: i32 = 65;
const WALKED: i32 = 15;
/// The most one steps on the forked root's stair and its fork.
const TREAD: i32 = 25;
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

/// **A root `s` along its centre line** from the bark's end, its cleft cut.
pub fn root_at(r: &Root, s: i32) -> Node {
    let mut n = root_whole(r, s);
    let (from, to, floor) = r.cleft;
    if s > from && s < to {
        n.crest = n.crest.min(floor);
    }
    n
}

fn root_whole(r: &Root, s: i32) -> Node {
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

/// **Is the head overhead at a map point**, within `air` of it: the shaft at
/// the roof, or a bough high enough to be in the way of what hangs from it.
/// Centimetres.
pub fn head_near(x: i32, z: i32, air: i32) -> bool {
    let off = |dx: i32, dz: i32| hypot((x - AXIS.0 - dx) as i64, (z - AXIS.1 - dz) as i64) as i32;
    off(0, 0) < shaft_round(ROOF) + air
        || BOUGHS.iter().any(|b| {
            b.rows.windows(2).filter(|w| w[0].0 >= HIGH).any(|w| {
                let (a, d) = (w[0], w[1]);
                off((a.1 + d.1) / 2, (a.2 + d.2) / 2) < a.3.max(d.3) + air
            })
        })
}

/// The height from which a bough's sections are up among what hangs.
const HIGH: i32 = 10_500;

/// **The knee in the crotch of the east root and the shaft**: its middle, its
/// top and its half width. Without it the root's flaring flank and the shaft
/// make a crease a falling body hangs in for good; with it there is a floor
/// there, level with the root's crest, to stand on and walk off.
pub const KNEE: (i32, i32, i32, i32) = (35620, 34580, 2200, 500);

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

/// Is this stretch of a root part of a way up, run on foot? The most its
/// crest steps there.
fn walked(k: usize, crest: i32) -> Option<i32> {
    match k {
        0 if crest <= 2600 => Some(WALKED),
        2 | 3 if crest <= 800 => Some(TREAD),
        8.. => Some(TREAD),
        _ => None,
    }
}

/// The lowest a root's crest comes between two places along it.
fn lowest(r: &Root, from: i32, to: i32) -> i32 {
    (0..=(to - from).max(0) / 50)
        .map(|i| root_at(r, from + i * 50).crest)
        .fold(root_at(r, to).crest, i32::min)
}

/// **A root's solids.** Its flanks are round tapers set along it, each from
/// the foot's width at the bed to the width the face has where the taper
/// ends; its crest is turned slabs, a step apart, over them.
pub fn root_solids(k: usize) -> Vec<Solid> {
    let r = &ROOTS[k];
    let len = root_length(r);
    let end = r.nodes[r.nodes.len() - 1];
    let nosed = end.crest == NOSE;
    let mut out = Vec::new();
    // The flanks.
    let mut s = 0;
    loop {
        let n = root_at(r, s);
        // Its top is under the crest as far down the root as its disc runs.
        let mut low = n.crest;
        for _ in 0..3 {
            let out = root_half(&n, low);
            low = low.min(lowest(r, s - out, s + out) - 20);
        }
        if low > -150 && !(nosed && n.crest < NOSE_WALL) && !buried(n.x, n.z, n.foot, low) {
            // No wider at its top than the slabs over it: a rim left showing
            // under them is a ledge a body drops to and cannot leave.
            let mut rim = root_half(&n, low);
            if n.crest - low > 350 {
                rim = rim.min(root_half(&n, n.crest - 60));
            }
            out.push(round(n.x, n.z, (BED, low), (n.foot, rim)));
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
        // The nose has no corner: it is straight.
        if nosed && n.crest < PAST_NOSE {
            continue;
        }
        // Nor the head of a broken face: its disc would stand out past the
        // face, a lip at its foot.
        let (from, to, floor) = r.cleft;
        if to > 0 && s > from - 50 && s < from + 50 && n.crest > floor {
            continue;
        }
        // As the tapers: under the crest as far down the root as it runs.
        // How far it may stand over the root below: less where feet run.
        let proud = if walked(k, n.crest).is_some() { 15 } else { 60 };
        let mut top = n.crest;
        for _ in 0..3 {
            top = top.min(root_at(r, s + root_half(&n, top)).crest + proud);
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
        // Short enough to stand no more than that over the root below.
        let drop = (n.crest - root_at(r, s + 300).crest).max(1);
        let long = (proud * 300 / drop).clamp(30, 120);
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
    let (from, to, floor) = r.cleft;
    let mut tail = len;
    while nosed && tail > 0 && root_at(r, tail).crest < PAST_NOSE {
        tail -= 10;
    }
    let runs = [(if to > 0 { to } else { 0 }, tail), (0, from)];
    for (start, end) in runs {
        let mut far = end;
        while far > start {
            let low = root_at(r, far).crest;
            let step = walked(k, low).unwrap_or(STEP);
            let mut near = far;
            while near > start && far - near < SLAB && root_at(r, near - 10).crest - low <= step {
                near -= 10;
            }
            let near = near.min(far - 10).max(start);
            let up = root_at(r, near).crest - low;
            // The face runs from `low` to `low + up`: the slab's top stands no
            // more than half a metre over it and never under it by a step.
            let top = low
                + if walked(k, low).is_some() {
                    up
                } else {
                    up.min(50)
                };
            let (a, b) = ((near - (far - near).min(LAP)).max(start), far);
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
            let fill = if nosed { NOSE_WALL - 150 } else { 100 };
            let under = if under < fill { BED } else { under };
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
    }
    // The nose: straight sided from where the slabs leave off to its end.
    if nosed {
        let n = root_at(r, tail);
        let (dx, dz) = (end.x - n.x, end.z - n.z);
        let long = hypot(dx as i64, dz as i64) as i32;
        if long > 0 {
            out.push(Solid::turned(
                c((n.x + end.x) / 2),
                c((n.z + end.z) / 2),
                c(BED),
                c(NOSE),
                c(long / 2),
                c(end.half),
                crate::math::atan2_turns(c(dz), c(dx)),
                Material::Wood,
            ));
        }
        out.push(round(end.x, end.z, (BED, NOSE), (end.half, end.half)));
    }
    // The floor of the cleft.
    if to > 0 {
        let (a, b) = (root_at(r, from), root_at(r, to));
        let n = root_at(r, (from + to) / 2);
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        out.push(Solid::turned(
            c((a.x + b.x) / 2),
            c((a.z + b.z) / 2),
            c(BED),
            c(floor),
            c(hypot(dx as i64, dz as i64) as i32 / 2),
            c(root_half(&n, floor)),
            crate::math::atan2_turns(c(dz), c(dx)),
            Material::Wood,
        ));
    }
    out
}

/// How long a limb is, over the flat.
pub fn limb_length(l: &Limb) -> i32 {
    l.nodes
        .windows(2)
        .map(|w| hypot((w[1].x - w[0].x) as i64, (w[1].z - w[0].z) as i64) as i32)
        .sum()
}

/// **A limb `s` along it** from the first of its joints.
pub fn limb_at(l: &Limb, s: i32) -> Joint {
    let mut left = s.max(0) as i64;
    let last = l.nodes.len() - 1;
    for (i, w) in l.nodes.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let len = hypot((b.x - a.x) as i64, (b.z - a.z) as i64);
        if left <= len || i + 1 == last {
            let t = left.min(len);
            return joint(
                lerp(a.x, b.x, t, len),
                lerp(a.z, b.z, t, len),
                lerp(a.top, b.top, t, len),
                lerp(a.half, b.half, t, len),
            );
        }
        left -= len;
    }
    l.nodes[last]
}

/// How thick a limb is where it is this broad: it is round.
pub fn limb_deep(half: i32) -> i32 {
    half * 2
}

/// Where a limb comes out of the bark.
pub fn limb_bark(l: &Limb) -> Joint {
    let out = |n: Joint| {
        let (dx, dz) = (n.x - AXIS.0, n.z - AXIS.1);
        let turn = crate::math::atan2_turns(c(dz), c(dx)).raw() as u16;
        hypot(dx as i64, dz as i64) as i32 - shaft_radius(n.top, turn)
    };
    let len = limb_length(l);
    // From whichever end is the deeper in the wood.
    let up = out(l.nodes[0]) < out(l.nodes[l.nodes.len() - 1]);
    (0..=len / 50)
        .map(|i| limb_at(l, if up { i * 50 } else { len - i * 50 }))
        .find(|&n| out(n) >= 0)
        .unwrap_or(l.nodes[0])
}

/// **The collar a limb grows from**: a swelling as thick as the limb, under
/// its top, narrower underneath. The fork's is the knuckle inside the crown
/// limb where it parts.
pub fn collar(l: &Limb) -> Solid {
    let n = limb_bark(l);
    let deep = limb_deep(n.half);
    round(
        n.x,
        n.z,
        (n.top - 30 - deep, n.top - 30),
        (n.half * 7 / 10, n.half + 100),
    )
}

/// The most a limb's slab is long, and the most one steps to the next.
const LIMB_SLAB: i32 = 350;
const LIMB_STEP: i32 = 10;
/// The most its belly steps: over this a drawn underside cannot lie on it.
const BELLY_STEP: i32 = 30;
/// The arched root's steps, both: coarser, it being only walked.
const ARCH_STEP: i32 = 25;
/// How far down a limb its full width goes, and where its narrower belly
/// begins under that, hundredths of its depth.
const BACK: i32 = 55;
const BELLY: i32 = 45;
/// At and under this half width a limb does not lean in underneath.
const THIN: i32 = 200;

/// **A limb's solids**, leaning in underneath as a round thing does: its
/// back, slabs no more than a walked step apart at its full width; its belly,
/// two thirds as wide, in steps small enough for a drawn face to lie on; a disc at each joint and at its far end;
/// and its collar. A thin end keeps its width all the way down: a body
/// jumping up beside a lip that hung out would hit its head.
pub fn limb_solids(l: &Limb) -> Vec<Solid> {
    let arch = l.name == ARCH;
    let mut out = if arch { vec![] } else { vec![collar(l)] };
    let (walk_step, under_step) = if arch {
        (ARCH_STEP, ARCH_STEP + 5)
    } else {
        (LIMB_STEP, BELLY_STEP)
    };
    for w in l.nodes.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let len = hypot(dx as i64, dz as i64) as i32;
        let rise = (b.top - a.top).abs();
        let long = ((len + LIMB_SLAB - 1) / LIMB_SLAB).max(1);
        let fine = long.max((rise + walk_step - 1) / walk_step);
        let belly = long.max((rise + under_step - 1) / under_step);
        let yaw = crate::math::atan2_turns(c(dz), c(dx));
        // `n` slabs over the stretch, each from and to a share of its depth.
        let mut layer = |n: i32, from: i32, to: i32, wide: i32| {
            for i in 0..n {
                let at = |k: i32| {
                    joint(
                        a.x + dx * k / (2 * n),
                        a.z + dz * k / (2 * n),
                        a.top + (b.top - a.top) * k / (2 * n),
                        a.half + (b.half - a.half) * k / (2 * n),
                    )
                };
                let m = at(2 * i + 1);
                let top = m.top + if arch { 0 } else { 5 };
                let deep = limb_deep(m.half);
                let wide = if m.half <= THIN { 100 } else { wide };
                out.push(Solid::turned(
                    c(m.x),
                    c(m.z),
                    c(top - deep * to / 100),
                    c(top - deep * from / 100),
                    c(len / (2 * n) + 30),
                    c(m.half * wide / 100),
                    yaw,
                    Material::Wood,
                ));
            }
        };
        layer(fine, 0, BACK, 100);
        layer(belly, BELLY, 100, 66);
    }
    let mut s = 0;
    for (i, w) in l.nodes.windows(2).enumerate() {
        s += hypot((w[1].x - w[0].x) as i64, (w[1].z - w[0].z) as i64) as i32;
        let n = w[1];
        // Under the limb either side of the joint, the last under its end.
        let mut top = n.top.min(limb_at(l, s - n.half).top + 10);
        if i + 2 < l.nodes.len() {
            top = top.min(limb_at(l, s + n.half).top + 10);
        }
        // Its flat foot no lower than the underside is a little way either
        // side: on a slope it would hang proud of the drawn face.
        let reach = n.half * 6 / 10;
        let under = n
            .top
            .max(limb_at(l, s - reach).top)
            .max(limb_at(l, s + reach).top)
            - limb_deep(n.half);
        out.push(round(
            n.x,
            n.z,
            (under.min(top - 30), top),
            (n.half * 2 / 3, n.half),
        ));
    }
    out
}

/// A rest as a solid: round, narrower underneath.
pub fn rest_solid(r: &Rest) -> Solid {
    round(r.x, r.z, (r.top - r.deep, r.top), (r.under, r.radius))
}

/// **The way's solids** but the long root: its limbs, then its rests.
pub fn way_solids() -> Vec<Solid> {
    let mut out: Vec<Solid> = LIMBS.iter().flat_map(limb_solids).collect();
    out.extend(RESTS.iter().map(rest_solid));
    out
}

/// **Every solid of the shape** but the shaft itself (`super::layout`).
pub fn solids() -> Vec<Solid> {
    let mut out = swells();
    let (x, z, top, half) = KNEE;
    out.push(round(x, z, (BED, top), (half, half)));
    out.extend(bough_solids());
    out.extend(
        SPLINTERS
            .iter()
            .map(|&(x, z, from, top, r0, r1)| round(x, z, (from, top), (r0, r1))),
    );
    out.extend((0..ROOTS.len()).flat_map(root_solids));
    out.extend(way_solids());
    out
}

/// **Put the shape on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}
