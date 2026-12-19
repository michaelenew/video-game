//! **A way up beside the great fall, and the den at the foot of it** (round
//! 4, `docs/world/up4-ideas-h.md` #3, #4 and #5; the blind testers asked for
//! "a way up the cliffs" and "the den"). **Rebuilt on raised land**
//! (2026-12-18, `docs/world/mound6`): the owner's rule is that natural
//! terrain has a natural shape, and the crag of the earlier passes -- a
//! stepped pyramid of boxes, then slopes of boxes standing on the lake's flat
//! bed -- was called, by a blind tester, "a golden shrine with pillars".
//!
//! **The builder's mound** (2026-12-19, the owner): the hill is the work of a
//! stone-school animal of this place that sets stones with its crusted
//! forelimbs. Its order against the pit's randomness is the point: the three
//! spiral ways up are its way up, and the den in the mound is its. It is a
//! **bonus lookout** beside the fall, about 100 m west of the foot of the
//! fall's course (`super::course`), which is the Novice's main line to the lip
//! and out. It is not the caravan's collapse and not a talus.
//!
//! **What stands here now is a hill, and it is the land** (`layout::mounds`,
//! `valley::land::Mound`): a broad low dome off the lake's bed, walkable all
//! round (its steepest 0.82), and on it a crag of rock 58 m higher, a wall
//! of a gradient of about 1.9 to 2.4 between a gentle foot and a gentle top,
//! with two smaller shoulders so the outline is not one cone. The summit is
//! about 80 m over the bed. Nothing in this file draws it or shapes it.
//!
//! **What this file adds to it, and all of it**:
//!
//! - **The ways up** ([`WAYS`], [`routes`]): three, from the foot of the hill
//!   to its summit, each a line of [`Tread`]s -- a box a body can stand on,
//!   the part of its top that stands over the land -- laid down the hill by
//!   a tool that walked the real land (`shots/tools/treads.rs`) and **baked
//!   here as level data**, in centimetres. A tread rises 2.0 to 3.3 m over the
//!   one before (a Novice's held jump rises 4.0 and is 6.3 m long) and its
//!   stand is 3 by 3 m at the least, within 4.2 m of the next. On the wall a
//!   way that rises that little a hop is a spiral round the hill, 80 to 100
//!   m of it: the **front way** climbs the east side from the dome's
//!   south and crosses the back; the **east way** goes up the east foot,
//!   round the north and down the west flank; the **north way** starts in
//!   the north-west shallows and rises round the west and the south. They
//!   share no tread.
//! - **The den** ([`den`]): the porch, the mouth and the 18 m tunnel, a
//!   roofed block of boxes at the hill's east foot (the land over a tunnel
//!   cannot be a ceiling: a heightfield has no under), `x` -53 to -29.
//!   The den's way ([`den_way`]: the foot block, the spill, the porch) is a
//!   branch off the bed.
//! - **The stones in the spray** ([`stones`]): slabs standing out of the
//!   lake's floor in front of the fall, by a rule: a jittered grid, a chance
//!   that falls off with the distance from the fall's foot, and a height that
//!   rises toward it. Low (never over 3.4 m: a held jump gets onto any).
//!
//! **Data and rules, no I/O, nothing in the snapshot.** Every box is 0.3 m
//! thick or more (the renderer panics under 0.24). All in centimetres.

use crate::arena::{Material, Solid};

/// The lake's floor under the fall, `y`: the land there is flat at -3 m.
pub const FLOOR: i32 = -300;
/// How far down a pillar goes, so it never hangs over a sloping bank.
const FOOT: i32 = -1000;

/// The den's face, `z`, and where its back is.
pub const FACE_Z: i32 = 60000;

/// **The den's mouth**, in `x` from, to; its height; how deep the tunnel
/// runs; how far a corbel cuts in at the top (to a rounder hole).
pub const MOUTH_X: (i32, i32) = (-4500, -3700);
pub const MOUTH_H: i32 = 700;
pub const TUNNEL_DEEP: i32 = 1800;
pub const CORBEL: (i32, i32) = (100, 200);
/// The den's shell: how far the walls stand out of each side of the tunnel
/// and over the roof of the mouth, and the height of its top.
pub const SHELL_SIDE: i32 = 450;
pub const SHELL_TOP: i32 = 2000;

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

/// One stand: `x`, `z` from-to, and the height of its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ledge {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub top: i32,
}

impl Ledge {
    /// The stand as a box a test can put a body on: a pillar from the floor, of
    /// rock. (A tread's own rock is [`Heap::boxes`], none of them a pillar.)
    pub fn solid(&self) -> Solid {
        Solid::cm(
            [self.x.0, FOOT, self.z.0],
            [self.x.1, self.top, self.z.1],
            Material::Rock,
        )
    }
}

// ---------------------------------------------------------------------------
// The ways: level data, baked from a walk of the land
// ---------------------------------------------------------------------------

/// A rectangle on the ground: `x` from-to, `z` from-to, centimetres.
pub type Rect = ((i32, i32), (i32, i32));

/// **One tread of a way up**: the box of rock (`x`, `z`, its top and its
/// bottom -- a tread is never more than 6 m thick, and its downhill edge
/// stands out of the slope, a ledge), and the **stand**, the part of its top
/// the next tread does not cover and the land does not rise over.
#[derive(Clone, Copy, Debug)]
pub struct Tread {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub top: i32,
    pub bottom: i32,
    pub stand: Rect,
}

const fn tread(x: (i32, i32), z: (i32, i32), top: i32, bottom: i32, stand: Rect) -> Tread {
    Tread {
        x,
        z,
        top,
        bottom,
        stand,
    }
}

/// **A way**: where it is entered (a point on the ground, `x`, `z` and the
/// ground's height there), where it is left onto the summit's ground, and its
/// treads in order, bottom to top.
#[derive(Clone, Copy, Debug)]
pub struct WaySpec {
    pub name: &'static str,
    pub entry: (i32, i32, i32),
    pub cap: (i32, i32, i32),
    pub treads: &'static [Tread],
}

const FRONT: [Tread; 21] = [
    tread(
        (-10064, -9339),
        (57786, 58510),
        2044,
        1562,
        ((-10064, -9339), (57786, 58086)),
    ),
    tread(
        (-9760, -9090),
        (58129, 58800),
        2321,
        1721,
        ((-9709, -9384), (58129, 58429)),
    ),
    tread(
        (-9350, -8640),
        (58438, 59150),
        2572,
        1972,
        ((-9222, -8647), (58438, 58738)),
    ),
    tread(
        (-8950, -8250),
        (58810, 59510),
        2838,
        2238,
        ((-8745, -8270), (58813, 59113)),
    ),
    tread(
        (-8700, -8050),
        (59147, 59790),
        3112,
        2512,
        ((-8424, -8074), (59147, 59472)),
    ),
    tread(
        (-8410, -7720),
        (59560, 60250),
        3391,
        2791,
        ((-8133, -7733), (59563, 59863)),
    ),
    tread(
        (-8250, -7570),
        (59915, 60600),
        3660,
        3060,
        ((-7948, -7573), (59915, 60240)),
    ),
    tread(
        (-8130, -7450),
        (60277, 60960),
        3930,
        3330,
        ((-7802, -7452), (60277, 60627)),
    ),
    tread(
        (-8050, -7340),
        (60670, 61380),
        4209,
        3609,
        ((-7648, -7348), (60674, 61174)),
    ),
    tread(
        (-7900, -7260),
        (61230, 61870),
        4495,
        3895,
        ((-7574, -7274), (61231, 61606)),
    ),
    tread(
        (-7870, -7170),
        (61658, 62360),
        4779,
        4179,
        ((-7498, -7173), (61658, 62158)),
    ),
    tread(
        (-7860, -7160),
        (62197, 62900),
        5041,
        4441,
        ((-7513, -7163), (62197, 62672)),
    ),
    tread(
        (-8010, -7310),
        (62717, 63420),
        5294,
        4694,
        ((-7636, -7311), (62717, 63417)),
    ),
    tread(
        (-8390, -7690),
        (63110, 63800),
        5567,
        4967,
        ((-8062, -7712), (63430, 63780)),
    ),
    tread(
        (-8780, -8110),
        (63240, 63910),
        5848,
        5248,
        ((-8527, -8127), (63588, 63888)),
    ),
    tread(
        (-9240, -8560),
        (63270, 63960),
        6120,
        5520,
        ((-8941, -8566), (63599, 63949)),
    ),
    tread(
        (-9730, -8990),
        (63200, 63940),
        6394,
        5794,
        ((-9401, -9001), (63546, 63921)),
    ),
    tread(
        (-10070, -9440),
        (63120, 63760),
        6684,
        6084,
        ((-9825, -9450), (63420, 63745)),
    ),
    tread(
        (-10594, -9860),
        (62810, 63540),
        6966,
        6366,
        ((-10594, -9969), (63235, 63535)),
    ),
    tread(
        (-10793, -10150),
        (62470, 63110),
        7242,
        6642,
        ((-10793, -10468), (62742, 63092)),
    ),
    tread(
        (-10891, -10230),
        (61920, 62580),
        7519,
        6919,
        ((-10891, -10566), (61923, 62573)),
    ),
];
const EAST: [Tread; 27] = [
    tread(
        (-6260, -5530),
        (60010, 60740),
        372,
        13,
        ((-5907, -5532), (60012, 60487)),
    ),
    tread(
        (-6310, -5690),
        (60550, 61170),
        639,
        146,
        ((-6035, -5710), (60553, 60853)),
    ),
    tread(
        (-6410, -5680),
        (60916, 61650),
        917,
        317,
        ((-6062, -5687), (60916, 61266)),
    ),
    tread(
        (-6410, -5690),
        (61300, 62020),
        1191,
        591,
        ((-6036, -5711), (61302, 61752)),
    ),
    tread(
        (-6370, -5650),
        (61800, 62520),
        1467,
        867,
        ((-5992, -5667), (61801, 62326)),
    ),
    tread(
        (-6400, -5740),
        (62368, 63020),
        1710,
        1110,
        ((-6073, -5748), (62368, 62693)),
    ),
    tread(
        (-6510, -5860),
        (62730, 63380),
        1992,
        1392,
        ((-6164, -5864), (62731, 63156)),
    ),
    tread(
        (-6720, -5990),
        (63208, 63930),
        2242,
        1642,
        ((-6292, -5992), (63208, 63633)),
    ),
    tread(
        (-6940, -6260),
        (63660, 64350),
        2518,
        1918,
        ((-6568, -6268), (63864, 64339)),
    ),
    tread(
        (-7290, -6610),
        (64070, 64760),
        2769,
        2169,
        ((-6944, -6619), (64399, 64749)),
    ),
    tread(
        (-7710, -6980),
        (64200, 64930),
        3082,
        2482,
        ((-7437, -6987), (64596, 64921)),
    ),
    tread(
        (-8130, -7480),
        (64260, 64910),
        3353,
        2753,
        ((-7959, -7484), (64610, 64910)),
    ),
    tread(
        (-8670, -8020),
        (64300, 64940),
        3632,
        3032,
        ((-8492, -8042), (64622, 64922)),
    ),
    tread(
        (-9250, -8520),
        (64230, 64960),
        3895,
        3295,
        ((-9075, -8525), (64605, 64955)),
    ),
    tread(
        (-9730, -9110),
        (64210, 64830),
        4174,
        3574,
        ((-9480, -9130), (64508, 64808)),
    ),
    tread(
        (-10220, -9510),
        (64050, 64760),
        4454,
        3854,
        ((-9847, -9522), (64402, 64752)),
    ),
    tread(
        (-10540, -9880),
        (63920, 64570),
        4742,
        4142,
        ((-10264, -9914), (64265, 64565)),
    ),
    tread(
        (-11032, -10310),
        (63610, 64330),
        4993,
        4393,
        ((-11032, -10532), (64005, 64305)),
    ),
    tread(
        (-11430, -10710),
        (63240, 63960),
        5199,
        4599,
        ((-11428, -11003), (63617, 63942)),
    ),
    tread(
        (-11643, -10990),
        (62930, 63590),
        5472,
        4872,
        ((-11643, -11243), (63284, 63584)),
    ),
    tread(
        (-11910, -11190),
        (62510, 63220),
        5755,
        5155,
        ((-11905, -11580), (62781, 63206)),
    ),
    tread(
        (-12022, -11400),
        (62080, 62702),
        6032,
        5432,
        ((-12022, -11697), (62352, 62702)),
    ),
    tread(
        (-11950, -11330),
        (61660, 62290),
        6319,
        5719,
        ((-11948, -11623), (61940, 62265)),
    ),
    tread(
        (-11710, -10980),
        (61157, 61890),
        6573,
        5973,
        ((-11710, -11410), (61157, 61832)),
    ),
    tread(
        (-11212, -10530),
        (60920, 61610),
        6845,
        6245,
        ((-11212, -10762), (60922, 61222)),
    ),
    tread(
        (-10651, -10030),
        (60847, 61470),
        7130,
        6530,
        ((-10651, -10301), (60847, 61172)),
    ),
    tread(
        (-10262, -9600),
        (60908, 61570),
        7402,
        6802,
        ((-10262, -9612), (60908, 61258)),
    ),
];
const NORTH: [Tread; 28] = [
    tread(
        (-12210, -11590),
        (65650, 66270),
        13,
        -329,
        ((-12210, -11835), (65951, 66251)),
    ),
    tread(
        (-12540, -11830),
        (65140, 65850),
        288,
        -270,
        ((-12536, -12086), (65520, 65845)),
    ),
    tread(
        (-12820, -12110),
        (64680, 65390),
        563,
        -37,
        ((-12815, -12440), (65010, 65385)),
    ),
    tread(
        (-13005, -12320),
        (64280, 64970),
        837,
        237,
        ((-13005, -12580), (64655, 64955)),
    ),
    tread(
        (-13283, -12560),
        (63830, 64560),
        1121,
        521,
        ((-13283, -12833), (64235, 64535)),
    ),
    tread(
        (-13490, -12790),
        (63490, 64180),
        1393,
        793,
        ((-13486, -13061), (63866, 64166)),
    ),
    tread(
        (-13731, -13070),
        (63080, 63740),
        1677,
        1077,
        ((-13731, -13406), (63379, 63729)),
    ),
    tread(
        (-13950, -13250),
        (62650, 63340),
        1949,
        1349,
        ((-13946, -13596), (62974, 63324)),
    ),
    tread(
        (-14002, -13380),
        (62320, 62940),
        2230,
        1630,
        ((-14002, -13677), (62593, 62918)),
    ),
    tread(
        (-14100, -13420),
        (61830, 62510),
        2502,
        1902,
        ((-14099, -13749), (62132, 62507)),
    ),
    tread(
        (-14020, -13370),
        (61430, 62080),
        2789,
        2189,
        ((-14018, -13693), (61660, 62060)),
    ),
    tread(
        (-13870, -13150),
        (60890, 61610),
        3035,
        2435,
        ((-13868, -13543), (60891, 61591)),
    ),
    tread(
        (-13510, -12880),
        (60600, 61230),
        3324,
        2724,
        ((-13505, -13205), (60604, 61004)),
    ),
    tread(
        (-13174, -12460),
        (60290, 61000),
        3609,
        3009,
        ((-13174, -12874), (60293, 60768)),
    ),
    tread(
        (-12700, -12000),
        (60030, 60730),
        3888,
        3288,
        ((-12697, -12322), (60034, 60384)),
    ),
    tread(
        (-12270, -11640),
        (59930, 60570),
        4178,
        3578,
        ((-12266, -11916), (59934, 60259)),
    ),
    tread(
        (-11760, -11120),
        (59759, 60400),
        4458,
        3858,
        ((-11760, -11385), (59759, 60084)),
    ),
    tread(
        (-11310, -10590),
        (59617, 60330),
        4743,
        4143,
        ((-11306, -10831), (59617, 59942)),
    ),
    tread(
        (-10765, -10060),
        (59558, 60260),
        5028,
        4428,
        ((-10765, -10340), (59558, 59908)),
    ),
    tread(
        (-10310, -9620),
        (59647, 60340),
        5306,
        4706,
        ((-10307, -9857), (59647, 59997)),
    ),
    tread(
        (-9830, -9090),
        (59826, 60560),
        5568,
        4968,
        ((-9828, -9478), (59826, 60151)),
    ),
    tread(
        (-9440, -8700),
        (60140, 60880),
        5848,
        5248,
        ((-9265, -8715), (60141, 60441)),
    ),
    tread(
        (-9210, -8510),
        (60470, 61180),
        6120,
        5520,
        ((-8937, -8512), (60474, 60799)),
    ),
    tread(
        (-9030, -8400),
        (60860, 61490),
        6393,
        5793,
        ((-8733, -8408), (60861, 61186)),
    ),
    tread(
        (-9000, -8270),
        (61220, 61950),
        6668,
        6068,
        ((-8628, -8278), (61224, 61674)),
    ),
    tread(
        (-8970, -8320),
        (61720, 62380),
        6957,
        6357,
        ((-8670, -8320), (61723, 62023)),
    ),
    tread(
        (-9180, -8440),
        (62068, 62800),
        7243,
        6643,
        ((-8778, -8453), (62068, 62793)),
    ),
    tread(
        (-9530, -8810),
        (62300, 63020),
        7518,
        6918,
        ((-9127, -8827), (62522, 62997)),
    ),
];

/// **The three ways up.**
pub const WAYS: [WaySpec; 3] = [
    WaySpec {
        name: "the front way",
        entry: (-9300, 58000, 1748),
        cap: (-10300, 62100, 7725),
        treads: &FRONT,
    },
    WaySpec {
        name: "the east way",
        entry: (-5500, 60700, 52),
        cap: (-9800, 61600, 7723),
        treads: &EAST,
    },
    WaySpec {
        name: "the north way",
        entry: (-11800, 66100, -96),
        cap: (-9400, 62400, 7785),
        treads: &NORTH,
    },
];

/// How far a pad (the ground a way is entered from or left onto) is across,
/// as a stand a test can put a body on: a point and a little.
pub const PAD: i32 = 40;

/// The most a walk onto the summit's ground may climb, centimetres.
pub const WALK_UP: i32 = 80;

/// A way as laid: its boxes (the rock itself), its stands, and the ground
/// it is entered from and left onto, each as a ledge.
#[derive(Clone, Debug)]
pub struct Heap {
    pub name: &'static str,
    pub boxes: Vec<Solid>,
    pub stands: Vec<Ledge>,
    pub entry: Ledge,
    pub exit: Ledge,
}

/// A way as laid.
pub fn heap(w: &WaySpec) -> Heap {
    let pad = |p: (i32, i32, i32)| Ledge {
        x: (p.0 - PAD, p.0 + PAD),
        z: (p.1 - PAD, p.1 + PAD),
        top: p.2,
    };
    Heap {
        name: w.name,
        boxes: w
            .treads
            .iter()
            .map(|t| {
                Solid::cm(
                    [t.x.0, t.bottom, t.z.0],
                    [t.x.1, t.top, t.z.1],
                    Material::Rock,
                )
            })
            .collect(),
        stands: w
            .treads
            .iter()
            .map(|t| Ledge {
                x: t.stand.0,
                z: t.stand.1,
                top: t.top,
            })
            .collect(),
        entry: pad(w.entry),
        exit: pad(w.cap),
    }
}

/// The ways as laid.
pub fn heaps() -> Vec<Heap> {
    WAYS.iter().map(heap).collect()
}

/// **Which way a box is part of**, as an index into [`WAYS`], for what draws
/// a tread as a heap of fallen rock rather than as the block its box is.
pub fn which_heap(s: &Solid) -> Option<usize> {
    static BLOCKS: std::sync::OnceLock<Vec<(Solid, usize)>> = std::sync::OnceLock::new();
    BLOCKS
        .get_or_init(|| {
            let mut out = Vec::new();
            for (i, h) in heaps().iter().enumerate() {
                for b in &h.boxes {
                    out.push((*b, i));
                }
                // And a stand's own pillar ([`Ledge::solid`]), which is on no
                // plan but is what the renderer's tests build a heap block
                // from (`game::forms::rubble`).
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

/// **A way from the foot of the hill to the top**: its stands in order and
/// how each is left.
#[derive(Clone, Debug)]
pub struct Route {
    pub name: &'static str,
    /// Every stand: the ground it is entered from, the treads, the ground it
    /// is left onto.
    pub stands: Vec<Ledge>,
    /// How stand `i` is left for stand `i + 1`.
    pub hops: Vec<Hop>,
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
        x: (fx.0 + 100, fx.0 + 100 + 300),
        z: (fz.0 - 150 - 300, fz.0 - 150),
        top: FLOOR,
    }
}

/// **The den's way**: the bed, the foot's block, the spill and the porch. A
/// branch off the bed and no route to the top.
pub fn den_way() -> Route {
    let mut stands = vec![foot_pad()];
    stands.extend(foot());
    let hops = vec![Hop::Jump; stands.len() - 1];
    Route {
        name: "the den's way",
        stands,
        hops,
    }
}

/// **The three routes**, each a way from the ground to the summit's.
pub fn routes() -> Vec<Route> {
    heaps()
        .into_iter()
        .map(|h| {
            let mut stands = vec![h.entry];
            stands.extend(h.stands.iter().copied());
            stands.push(h.exit);
            // The last is a walk where the summit's ground is level with the
            // top tread, a jump onto it where it stands over it.
            let mut hops = vec![Hop::Jump; stands.len() - 1];
            let n = stands.len();
            if n >= 2 && stands[n - 1].top - stands[n - 2].top <= WALK_UP {
                hops[n - 2] = Hop::Walk;
            }
            Route {
                name: h.name,
                stands,
                hops,
            }
        })
        .collect()
}

/// A stand that is a place on the ground and no block of its own: a pad.
pub fn is_pad(l: &Ledge) -> bool {
    l.top == FLOOR || WAYS.iter().any(|w| l.top == w.entry.2 || l.top == w.cap.2)
}

// ---------------------------------------------------------------------------
// The den
// ---------------------------------------------------------------------------

fn sand(x: (i32, i32), z: (i32, i32), top: i32) -> Solid {
    Solid::cm([x.0, FOOT, z.0], [x.1, top, z.1], Material::Rock)
}

/// **The den**: the tunnel's floor (the porch's height) and its roof, the
/// wall at its end, the corbels that make the top of the hole round, and a
/// shell round them, a block that steps in as it rises. Its walls stand over
/// the ground beside it, and the land over the tunnel stays under the floor.
pub fn den() -> Vec<Solid> {
    let mut out = Vec::new();
    let p = PORCH_TOP;
    let (mx0, mx1) = MOUTH_X;
    let end = FACE_Z + TUNNEL_DEEP;
    let (wx0, wx1) = (mx0 - SHELL_SIDE, mx1 + SHELL_SIDE);
    let roof = p + MOUTH_H;
    // The tunnel's floor, in the porch's height, and the corbels.
    out.push(sand((mx0, mx1), (FACE_Z, end), p));
    for (a, b) in [(mx0, mx0 + CORBEL.0 + 100), (mx1 - CORBEL.0 - 100, mx1)] {
        out.push(Solid::cm(
            [a, roof - CORBEL.1, FACE_Z],
            [b, roof, end],
            Material::Rock,
        ));
    }
    // The walls beside the tunnel and the one at its end, to the roof.
    out.push(sand((wx0, mx0), (FACE_Z - 150, end + 500), roof));
    out.push(sand((mx1, wx1), (FACE_Z - 150, end + 500), roof));
    out.push(sand((mx0, mx1), (end, end + 500), roof));
    // The roof: over the walls and the hole, then one more block over it, in
    // from the edges, and a small one, so the top is a slope of steps.
    out.push(Solid::cm(
        [wx0, roof, FACE_Z - 150],
        [wx1, roof + 450, end + 500],
        Material::Rock,
    ));
    out.push(Solid::cm(
        [wx0 + 220, roof + 450 - 100, FACE_Z + 150],
        [wx1 - 160, SHELL_TOP, end + 300],
        Material::Rock,
    ));
    out.push(Solid::cm(
        [wx0 + 560, SHELL_TOP - 100, FACE_Z + 600],
        [wx1 - 520, SHELL_TOP + 280, end - 200],
        Material::Rock,
    ));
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

/// **The ground the den and the foot of its way keep clear**, `x` and `z` from,
/// to (centimetres): the shell, the porch and the foot's blocks and a margin.
pub const fn den_clear() -> (i32, i32, i32, i32) {
    let foot_z = FOOT_BLOCK.1;
    (
        MOUTH_X.0 - SHELL_SIDE - 300,
        MOUTH_X.1 + SHELL_SIDE + 300,
        foot_z.0 - 600,
        FACE_Z + TUNNEL_DEEP + 800,
    )
}

/// **The mouth** as the space a body goes through: `x` from, to; `y` from
/// (the porch), to (under the lintel); `z` from the face to the tunnel's end.
pub fn mouth() -> ([i32; 3], [i32; 3]) {
    (
        [MOUTH_X.0, PORCH_TOP, FACE_Z],
        [MOUTH_X.1, PORCH_TOP + MOUTH_H, FACE_Z + TUNNEL_DEEP],
    )
}

/// **The blocks of every way**, and what lies at the foot of the porch way:
/// the foot's own, the other spill, and the blocks that fell beside it.
pub fn blocks() -> Vec<Solid> {
    let mut out: Vec<Solid> = Vec::new();
    for h in heaps() {
        out.extend(h.boxes.iter().copied());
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

/// **The crag's boxes that are not a way**: the den.
pub fn crag() -> Vec<Solid> {
    den()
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
    // The fall's course (`super::course`): its foot is a cluster of its own
    // stones, and the field's low ones keep clear of each.
    for s in super::course::course().stands.iter() {
        if s.top < super::course::LOOKOUT_TOP + 1000 {
            let r = s.radius_at(FLOOR).max(match s.form {
                super::course::Form::Slab { half, wide, .. } => half.max(wide),
                _ => 0,
            });
            out.push(Ledge {
                x: (s.at.0 - r, s.at.0 + r),
                z: (s.at.1 - r, s.at.1 + r),
                top: s.top,
            });
        }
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

/// Is a stone clear of the way up, the den and the fall's water by
/// [`CLEAR`]?
fn clear_of(b: &Solid, route: &[Ledge]) -> bool {
    let cm = |v: crate::fixed::Fx| (v.raw() as i64 * 100 / 65536) as i32;
    let (x0, x1, z0, z1) = (cm(b.min.x), cm(b.max.x), cm(b.min.z), cm(b.max.z));
    let apart = |ax: (i32, i32), az: (i32, i32)| {
        x1 + CLEAR <= ax.0 || x0 - CLEAR >= ax.1 || z1 + CLEAR <= az.0 || z0 - CLEAR >= az.1
    };
    route.iter().all(|l| apart(l.x, l.z))
        && apart(
            (MOUTH_X.0 - SHELL_SIDE, MOUTH_X.1 + SHELL_SIDE),
            (FACE_Z - 150, FACE_Z + TUNNEL_DEEP + 500),
        )
        && apart(WATER.0, WATER.1)
}

/// **Every box**, for the plan.
pub fn solids() -> Vec<Solid> {
    let mut out = crag();
    out.extend(blocks());
    out.extend(stones());
    out
}

/// **Where the way up stands**, as a box in metres `(x0, x1, z0, z1)` that
/// nothing else is to be put in (the growth's table asks): the hill, its
/// foot's shallows and the den.
pub const fn footprint() -> (i32, i32, i32, i32) {
    (-170, 5, 530, 700)
}

/// **Put the way up on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}
