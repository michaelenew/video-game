//! **A way up beside the great fall, and the den at the foot of it** (round
//! 4, `docs/world/up4-ideas-h.md` #3, #4 and #5; the blind testers asked for
//! "a way up the cliffs" and "the den"). **Rebuilt on raised land**
//! (2026-12-18, `docs/world/mound6`): the owner's rule is that natural
//! terrain has a natural shape, and the crag of the earlier passes -- a
//! stepped pyramid of boxes, then slopes of boxes standing on the lake's flat
//! bed -- was called, by a blind tester, "a golden shrine with pillars".
//!
//! **Round 9: the builder's hill moved, 350 m from the fall** (the owner's
//! standing principle, `docs/world/underfall-sections.md`, "Something with
//! intent lives here"): the one sign of intent in the Underfall is the hill with
//! its ordered spiral of treads and its den, unexplained, as a stop on the
//! crossing -- on the neck's west bank (`layout::HILL`), on a plateau a metre
//! over the lake ([`HILL_FLOOR`]) -- and the mound it stood on by the fall is
//! plain rubble (`layout::RUBBLE`). **Every number below is where it stands now**
//! (the baked tables were translated by +30 m in `x`, -364 m in `z` and +4 m in
//! height, and the ground under the entries and caps re-read); `FLOOR` is the
//! lake's bed under the fall, where the stones of the spray still stand.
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
/// **The hill's ground**, `y`: the plateau the hill stands on (`layout::HILL`), flat at a metre over the lake. The treads, the den and the foot of its way are laid on it.
pub const HILL_FLOOR: i32 = 100;
/// How far down a pillar goes, so it never hangs over a sloping bank.
const FOOT: i32 = -1000;

/// The den's face, `z`, and where its back is.
pub const FACE_Z: i32 = 23600;

/// **The den's mouth**, in `x` from, to; its height; how deep the tunnel
/// runs; how far a corbel cuts in at the top (to a rounder hole).
pub const MOUTH_X: (i32, i32) = (-1500, -700);
pub const MOUTH_H: i32 = 700;
pub const TUNNEL_DEEP: i32 = 1800;
pub const CORBEL: (i32, i32) = (100, 200);
/// The den's shell: how far the walls stand out of each side of the tunnel
/// and over the roof of the mouth, and the height of its top.
pub const SHELL_SIDE: i32 = 450;
pub const SHELL_TOP: i32 = 2400;

/// **The foot of the porch way**: a block at the lake's bed, the spill, the
/// porch. Each rises [`FOOT_RISE`] over the last (a Novice's held jump rises
/// 4.0; the first stands 30 cm clear of the water, which is at `y` 0).
pub const FOOT_RISE: i32 = 330;
pub const PORCH_TOP: i32 = HILL_FLOOR + 3 * FOOT_RISE;
/// The porch is as wide as the mouth and this much more at each side.
pub const PORCH_MARGIN: i32 = 200;
pub const PORCH_DEEP: i32 = 900;
/// A slab: `x`, `z`, and a height (a top, or over the floor).
pub type Slab = ((i32, i32), (i32, i32), i32);

/// The first block of the foot, and the two spilled slabs under the porch
/// (`x`, `z`; the second is the lower and lies beside the first, an
/// alternative way and the loose end of a spill).
pub const FOOT_BLOCK: ((i32, i32), (i32, i32)) = ((-1450, -900), (21300, 21850));
pub const SPILLS: [Slab; 2] = [
    ((-1700, -980), (22100, 22700), PORCH_TOP - FOOT_RISE),
    ((-980, -500), (22300, 22700), PORCH_TOP - FOOT_RISE - 30),
];
/// Blocks that fell beside the foot and lie as they fell: `x`, `z`, height
/// over the floor.
pub const FOOT_SCATTER: [Slab; 3] = [
    ((-2200, -1560), (21400, 21950), 160),
    ((-820, -240), (21050, 21550), 220),
    ((-2350, -1850), (22100, 22600), 270),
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
        (-7064, -6339),
        (21386, 22110),
        2444,
        1962,
        ((-7064, -6339), (21386, 21686)),
    ),
    tread(
        (-6760, -6090),
        (21729, 22400),
        2721,
        2121,
        ((-6709, -6384), (21729, 22029)),
    ),
    tread(
        (-6350, -5640),
        (22038, 22750),
        2972,
        2372,
        ((-6222, -5647), (22038, 22338)),
    ),
    tread(
        (-5950, -5250),
        (22410, 23110),
        3238,
        2638,
        ((-5745, -5270), (22413, 22713)),
    ),
    tread(
        (-5700, -5050),
        (22747, 23390),
        3512,
        2912,
        ((-5424, -5074), (22747, 23072)),
    ),
    tread(
        (-5410, -4720),
        (23160, 23850),
        3791,
        3191,
        ((-5133, -4733), (23163, 23463)),
    ),
    tread(
        (-5250, -4570),
        (23515, 24200),
        4060,
        3460,
        ((-4948, -4573), (23515, 23840)),
    ),
    tread(
        (-5130, -4450),
        (23877, 24560),
        4330,
        3730,
        ((-4802, -4452), (23877, 24227)),
    ),
    tread(
        (-5050, -4340),
        (24270, 24980),
        4609,
        4009,
        ((-4648, -4348), (24274, 24774)),
    ),
    tread(
        (-4900, -4260),
        (24830, 25470),
        4895,
        4295,
        ((-4574, -4274), (24831, 25206)),
    ),
    tread(
        (-4870, -4170),
        (25258, 25960),
        5179,
        4579,
        ((-4498, -4173), (25258, 25758)),
    ),
    tread(
        (-4860, -4160),
        (25797, 26500),
        5441,
        4841,
        ((-4513, -4163), (25797, 26272)),
    ),
    tread(
        (-5010, -4310),
        (26317, 27020),
        5694,
        5094,
        ((-4636, -4311), (26317, 27017)),
    ),
    tread(
        (-5390, -4690),
        (26710, 27400),
        5967,
        5367,
        ((-5062, -4712), (27030, 27380)),
    ),
    tread(
        (-5780, -5110),
        (26840, 27510),
        6248,
        5648,
        ((-5527, -5127), (27188, 27488)),
    ),
    tread(
        (-6240, -5560),
        (26870, 27560),
        6520,
        5920,
        ((-5941, -5566), (27199, 27549)),
    ),
    tread(
        (-6730, -5990),
        (26800, 27540),
        6794,
        6194,
        ((-6401, -6001), (27146, 27521)),
    ),
    tread(
        (-7070, -6440),
        (26720, 27360),
        7084,
        6484,
        ((-6825, -6450), (27020, 27345)),
    ),
    tread(
        (-7594, -6860),
        (26410, 27140),
        7366,
        6766,
        ((-7594, -6969), (26835, 27135)),
    ),
    tread(
        (-7793, -7150),
        (26070, 26710),
        7642,
        7042,
        ((-7793, -7468), (26342, 26692)),
    ),
    tread(
        (-7891, -7230),
        (25520, 26180),
        7919,
        7319,
        ((-7891, -7566), (25523, 26173)),
    ),
];
const EAST: [Tread; 27] = [
    tread(
        (-3260, -2530),
        (23610, 24340),
        772,
        413,
        ((-2907, -2532), (23612, 24087)),
    ),
    tread(
        (-3310, -2690),
        (24150, 24770),
        1039,
        546,
        ((-3035, -2710), (24153, 24453)),
    ),
    tread(
        (-3410, -2680),
        (24516, 25250),
        1317,
        717,
        ((-3062, -2687), (24516, 24866)),
    ),
    tread(
        (-3410, -2690),
        (24900, 25620),
        1591,
        991,
        ((-3036, -2711), (24902, 25352)),
    ),
    tread(
        (-3370, -2650),
        (25400, 26120),
        1867,
        1267,
        ((-2992, -2667), (25401, 25926)),
    ),
    tread(
        (-3400, -2740),
        (25968, 26620),
        2110,
        1510,
        ((-3073, -2748), (25968, 26293)),
    ),
    tread(
        (-3510, -2860),
        (26330, 26980),
        2392,
        1792,
        ((-3164, -2864), (26331, 26756)),
    ),
    tread(
        (-3720, -2990),
        (26808, 27530),
        2642,
        2042,
        ((-3292, -2992), (26808, 27233)),
    ),
    tread(
        (-3940, -3260),
        (27260, 27950),
        2918,
        2318,
        ((-3568, -3268), (27464, 27939)),
    ),
    tread(
        (-4290, -3610),
        (27670, 28360),
        3169,
        2569,
        ((-3944, -3619), (27999, 28349)),
    ),
    tread(
        (-4710, -3980),
        (27800, 28530),
        3482,
        2882,
        ((-4437, -3987), (28196, 28521)),
    ),
    tread(
        (-5130, -4480),
        (27860, 28510),
        3753,
        3153,
        ((-4959, -4484), (28210, 28510)),
    ),
    tread(
        (-5670, -5020),
        (27900, 28540),
        4032,
        3432,
        ((-5492, -5042), (28222, 28522)),
    ),
    tread(
        (-6250, -5520),
        (27830, 28560),
        4295,
        3695,
        ((-6075, -5525), (28205, 28555)),
    ),
    tread(
        (-6730, -6110),
        (27810, 28430),
        4574,
        3974,
        ((-6480, -6130), (28108, 28408)),
    ),
    tread(
        (-7220, -6510),
        (27650, 28360),
        4854,
        4254,
        ((-6847, -6522), (28002, 28352)),
    ),
    tread(
        (-7540, -6880),
        (27520, 28170),
        5142,
        4542,
        ((-7264, -6914), (27865, 28165)),
    ),
    tread(
        (-8032, -7310),
        (27210, 27930),
        5393,
        4793,
        ((-8032, -7532), (27605, 27905)),
    ),
    tread(
        (-8430, -7710),
        (26840, 27560),
        5599,
        4999,
        ((-8428, -8003), (27217, 27542)),
    ),
    tread(
        (-8643, -7990),
        (26530, 27190),
        5872,
        5272,
        ((-8643, -8243), (26884, 27184)),
    ),
    tread(
        (-8910, -8190),
        (26110, 26820),
        6155,
        5555,
        ((-8905, -8580), (26381, 26806)),
    ),
    tread(
        (-9022, -8400),
        (25680, 26302),
        6432,
        5832,
        ((-9022, -8697), (25952, 26302)),
    ),
    tread(
        (-8950, -8330),
        (25260, 25890),
        6719,
        6119,
        ((-8948, -8623), (25540, 25865)),
    ),
    tread(
        (-8710, -7980),
        (24757, 25490),
        6973,
        6373,
        ((-8710, -8410), (24757, 25432)),
    ),
    tread(
        (-8212, -7530),
        (24520, 25210),
        7245,
        6645,
        ((-8212, -7762), (24522, 24822)),
    ),
    tread(
        (-7651, -7030),
        (24447, 25070),
        7530,
        6930,
        ((-7651, -7301), (24447, 24772)),
    ),
    tread(
        (-7262, -6600),
        (24508, 25170),
        7810,
        7210,
        ((-7262, -6612), (24508, 24858)),
    ),
];
const NORTH: [Tread; 28] = [
    tread(
        (-9210, -8590),
        (29250, 29870),
        413,
        71,
        ((-9210, -8835), (29551, 29851)),
    ),
    tread(
        (-9540, -8830),
        (28740, 29450),
        688,
        130,
        ((-9536, -9086), (29120, 29445)),
    ),
    tread(
        (-9820, -9110),
        (28280, 28990),
        963,
        363,
        ((-9815, -9440), (28610, 28985)),
    ),
    tread(
        (-10005, -9320),
        (27880, 28570),
        1237,
        637,
        ((-10005, -9580), (28255, 28555)),
    ),
    tread(
        (-10283, -9560),
        (27430, 28160),
        1521,
        921,
        ((-10283, -9833), (27835, 28135)),
    ),
    tread(
        (-10490, -9790),
        (27090, 27780),
        1793,
        1193,
        ((-10486, -10061), (27466, 27766)),
    ),
    tread(
        (-10731, -10070),
        (26680, 27340),
        2077,
        1477,
        ((-10731, -10406), (26979, 27329)),
    ),
    tread(
        (-10950, -10250),
        (26250, 26940),
        2349,
        1749,
        ((-10946, -10596), (26574, 26924)),
    ),
    tread(
        (-11002, -10380),
        (25920, 26540),
        2630,
        2030,
        ((-11002, -10677), (26193, 26518)),
    ),
    tread(
        (-11100, -10420),
        (25430, 26110),
        2902,
        2302,
        ((-11099, -10749), (25732, 26107)),
    ),
    tread(
        (-11020, -10370),
        (25030, 25680),
        3189,
        2589,
        ((-11018, -10693), (25260, 25660)),
    ),
    tread(
        (-10870, -10150),
        (24490, 25210),
        3435,
        2835,
        ((-10868, -10543), (24491, 25191)),
    ),
    tread(
        (-10510, -9880),
        (24200, 24830),
        3724,
        3124,
        ((-10505, -10205), (24204, 24604)),
    ),
    tread(
        (-10174, -9460),
        (23890, 24600),
        4009,
        3409,
        ((-10174, -9874), (23893, 24368)),
    ),
    tread(
        (-9700, -9000),
        (23630, 24330),
        4288,
        3688,
        ((-9697, -9322), (23634, 23984)),
    ),
    tread(
        (-9270, -8640),
        (23530, 24170),
        4578,
        3978,
        ((-9266, -8916), (23534, 23859)),
    ),
    tread(
        (-8760, -8120),
        (23359, 24000),
        4858,
        4258,
        ((-8760, -8385), (23359, 23684)),
    ),
    tread(
        (-8310, -7590),
        (23217, 23930),
        5143,
        4543,
        ((-8306, -7831), (23217, 23542)),
    ),
    tread(
        (-7765, -7060),
        (23158, 23860),
        5428,
        4828,
        ((-7765, -7340), (23158, 23508)),
    ),
    tread(
        (-7310, -6620),
        (23247, 23940),
        5706,
        5106,
        ((-7307, -6857), (23247, 23597)),
    ),
    tread(
        (-6830, -6090),
        (23426, 24160),
        5968,
        5368,
        ((-6828, -6478), (23426, 23751)),
    ),
    tread(
        (-6440, -5700),
        (23740, 24480),
        6248,
        5648,
        ((-6265, -5715), (23741, 24041)),
    ),
    tread(
        (-6210, -5510),
        (24070, 24780),
        6520,
        5920,
        ((-5937, -5512), (24074, 24399)),
    ),
    tread(
        (-6030, -5400),
        (24460, 25090),
        6793,
        6193,
        ((-5733, -5408), (24461, 24786)),
    ),
    tread(
        (-6000, -5270),
        (24820, 25550),
        7068,
        6468,
        ((-5628, -5278), (24824, 25274)),
    ),
    tread(
        (-5970, -5320),
        (25320, 25980),
        7357,
        6757,
        ((-5670, -5320), (25323, 25623)),
    ),
    tread(
        (-6180, -5440),
        (25668, 26400),
        7643,
        7043,
        ((-5778, -5453), (25668, 26393)),
    ),
    tread(
        (-6530, -5810),
        (25900, 26620),
        7918,
        7318,
        ((-6127, -5827), (26122, 26597)),
    ),
];

/// **The three ways up.**
pub const WAYS: [WaySpec; 3] = [
    WaySpec {
        name: "the front way",
        entry: (-6300, 21600, 2136),
        cap: (-7300, 25700, 8142),
        treads: &FRONT,
    },
    WaySpec {
        name: "the east way",
        entry: (-2500, 24300, 433),
        cap: (-6800, 25200, 8146),
        treads: &EAST,
    },
    WaySpec {
        name: "the north way",
        entry: (-8800, 29700, 302),
        cap: (-6400, 26000, 8208),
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
            top: HILL_FLOOR + FOOT_RISE,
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
        top: HILL_FLOOR,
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
    l.top == HILL_FLOOR || WAYS.iter().any(|w| l.top == w.entry.2 || l.top == w.cap.2)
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
            [x.1, HILL_FLOOR + h, z.1],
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
    (-140, 10, 175, 330)
}

/// **Put the way up on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}
