//! **A way up beside the great fall, and the den at the foot of it** (round
//! 4, `docs/world/up4-ideas-h.md` #3, #4 and #5; the blind testers asked for
//! "a way up the cliffs" and "the den"). **Rebuilt on raised land**
//! (2026-12-18, `docs/world/mound6`): the owner's rule is that natural
//! terrain has a natural shape, and the crag of the earlier passes -- a
//! stepped pyramid of boxes, then slopes of boxes standing on the lake's flat
//! bed -- was called, by a blind tester, "a golden shrine with pillars".
//!
//! **Round 12: the hill moved again, to (-160, 380)** (`layout::HILL`; baked
//! numbers translated by -85 m in `x` and +140 m in `z`, the heights kept, the
//! entries and caps re-read off the new ground, 12 cm at the most, the east entry moved 28 cm), so that
//! from the wake spot it is not beside the fall (`tests/underfall_sides.rs`).
//! The coordinates quoted below are round 9's.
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
/// How far east the field stone under the line's sixth reaches.
const SLIP_CLEAR_X: i32 = -3800;

/// The den's face, `z`, and where its back is.
pub const FACE_Z: i32 = 37600;

/// **The den's mouth**, in `x` from, to; its height; how deep the tunnel
/// runs; how far a corbel cuts in at the top (to a rounder hole).
pub const MOUTH_X: (i32, i32) = (-10000, -9200);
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
pub const FOOT_BLOCK: ((i32, i32), (i32, i32)) = ((-9950, -9400), (35300, 35850));
pub const SPILLS: [Slab; 2] = [
    ((-10200, -9480), (36100, 36700), PORCH_TOP - FOOT_RISE),
    ((-9480, -9000), (36300, 36700), PORCH_TOP - FOOT_RISE - 30),
];
/// Blocks that fell beside the foot and lie as they fell: `x`, `z`, height
/// over the floor.
pub const FOOT_SCATTER: [Slab; 3] = [
    ((-10700, -10060), (35400, 35950), 160),
    ((-9320, -8740), (35050, 35550), 220),
    ((-10850, -10350), (36100, 36600), 270),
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
        (-15564, -14839),
        (35386, 36110),
        2444,
        1962,
        ((-15564, -14839), (35386, 35686)),
    ),
    tread(
        (-15260, -14590),
        (35729, 36400),
        2721,
        2121,
        ((-15209, -14884), (35729, 36029)),
    ),
    tread(
        (-14850, -14140),
        (36038, 36750),
        2972,
        2372,
        ((-14722, -14147), (36038, 36338)),
    ),
    tread(
        (-14450, -13750),
        (36410, 37110),
        3238,
        2638,
        ((-14245, -13770), (36413, 36713)),
    ),
    tread(
        (-14200, -13550),
        (36747, 37390),
        3512,
        2912,
        ((-13924, -13574), (36747, 37072)),
    ),
    tread(
        (-13910, -13220),
        (37160, 37850),
        3791,
        3191,
        ((-13633, -13233), (37163, 37463)),
    ),
    tread(
        (-13750, -13070),
        (37515, 38200),
        4060,
        3460,
        ((-13448, -13073), (37515, 37840)),
    ),
    tread(
        (-13630, -12950),
        (37877, 38560),
        4330,
        3730,
        ((-13302, -12952), (37877, 38227)),
    ),
    tread(
        (-13550, -12840),
        (38270, 38980),
        4609,
        4009,
        ((-13148, -12848), (38274, 38774)),
    ),
    tread(
        (-13400, -12760),
        (38830, 39470),
        4895,
        4295,
        ((-13074, -12774), (38831, 39206)),
    ),
    tread(
        (-13370, -12670),
        (39258, 39960),
        5179,
        4579,
        ((-12998, -12673), (39258, 39758)),
    ),
    tread(
        (-13360, -12660),
        (39797, 40500),
        5441,
        4841,
        ((-13013, -12663), (39797, 40272)),
    ),
    tread(
        (-13510, -12810),
        (40317, 41020),
        5694,
        5094,
        ((-13136, -12811), (40317, 41017)),
    ),
    tread(
        (-13890, -13190),
        (40710, 41400),
        5967,
        5367,
        ((-13562, -13212), (41030, 41380)),
    ),
    tread(
        (-14280, -13610),
        (40840, 41510),
        6248,
        5648,
        ((-14027, -13627), (41188, 41488)),
    ),
    tread(
        (-14740, -14060),
        (40870, 41560),
        6520,
        5920,
        ((-14441, -14066), (41199, 41549)),
    ),
    tread(
        (-15230, -14490),
        (40800, 41540),
        6794,
        6194,
        ((-14901, -14501), (41146, 41521)),
    ),
    tread(
        (-15570, -14940),
        (40720, 41360),
        7084,
        6484,
        ((-15325, -14950), (41020, 41345)),
    ),
    tread(
        (-16094, -15360),
        (40410, 41140),
        7366,
        6766,
        ((-16094, -15469), (40835, 41135)),
    ),
    tread(
        (-16293, -15650),
        (40070, 40710),
        7642,
        7042,
        ((-16293, -15968), (40342, 40692)),
    ),
    tread(
        (-16391, -15730),
        (39520, 40180),
        7919,
        7319,
        ((-16391, -16066), (39523, 40173)),
    ),
];
const EAST: [Tread; 27] = [
    tread(
        (-11760, -11030),
        (37610, 38340),
        772,
        413,
        ((-11407, -11032), (37612, 38087)),
    ),
    tread(
        (-11810, -11190),
        (38150, 38770),
        1039,
        546,
        ((-11535, -11210), (38153, 38453)),
    ),
    tread(
        (-11910, -11180),
        (38516, 39250),
        1317,
        717,
        ((-11562, -11187), (38516, 38866)),
    ),
    tread(
        (-11910, -11190),
        (38900, 39620),
        1591,
        991,
        ((-11536, -11211), (38902, 39352)),
    ),
    tread(
        (-11870, -11150),
        (39400, 40120),
        1867,
        1267,
        ((-11492, -11167), (39401, 39926)),
    ),
    tread(
        (-11900, -11240),
        (39968, 40620),
        2110,
        1510,
        ((-11573, -11248), (39968, 40293)),
    ),
    tread(
        (-12010, -11360),
        (40330, 40980),
        2392,
        1792,
        ((-11664, -11364), (40331, 40756)),
    ),
    tread(
        (-12220, -11490),
        (40808, 41530),
        2642,
        2042,
        ((-11792, -11492), (40808, 41233)),
    ),
    tread(
        (-12440, -11760),
        (41260, 41950),
        2918,
        2318,
        ((-12068, -11768), (41464, 41939)),
    ),
    tread(
        (-12790, -12110),
        (41670, 42360),
        3169,
        2569,
        ((-12444, -12119), (41999, 42349)),
    ),
    tread(
        (-13210, -12480),
        (41800, 42530),
        3482,
        2882,
        ((-12937, -12487), (42196, 42521)),
    ),
    tread(
        (-13630, -12980),
        (41860, 42510),
        3753,
        3153,
        ((-13459, -12984), (42210, 42510)),
    ),
    tread(
        (-14170, -13520),
        (41900, 42540),
        4032,
        3432,
        ((-13992, -13542), (42222, 42522)),
    ),
    tread(
        (-14750, -14020),
        (41830, 42560),
        4295,
        3695,
        ((-14575, -14025), (42205, 42555)),
    ),
    tread(
        (-15230, -14610),
        (41810, 42430),
        4574,
        3974,
        ((-14980, -14630), (42108, 42408)),
    ),
    tread(
        (-15720, -15010),
        (41650, 42360),
        4854,
        4254,
        ((-15347, -15022), (42002, 42352)),
    ),
    tread(
        (-16040, -15380),
        (41520, 42170),
        5142,
        4542,
        ((-15764, -15414), (41865, 42165)),
    ),
    tread(
        (-16532, -15810),
        (41210, 41930),
        5393,
        4793,
        ((-16532, -16032), (41605, 41905)),
    ),
    tread(
        (-16930, -16210),
        (40840, 41560),
        5599,
        4999,
        ((-16928, -16503), (41217, 41542)),
    ),
    tread(
        (-17143, -16490),
        (40530, 41190),
        5872,
        5272,
        ((-17143, -16743), (40884, 41184)),
    ),
    tread(
        (-17410, -16690),
        (40110, 40820),
        6155,
        5555,
        ((-17405, -17080), (40381, 40806)),
    ),
    tread(
        (-17522, -16900),
        (39680, 40302),
        6432,
        5832,
        ((-17522, -17197), (39952, 40302)),
    ),
    tread(
        (-17450, -16830),
        (39260, 39890),
        6719,
        6119,
        ((-17448, -17123), (39540, 39865)),
    ),
    tread(
        (-17210, -16480),
        (38757, 39490),
        6973,
        6373,
        ((-17210, -16910), (38757, 39432)),
    ),
    tread(
        (-16712, -16030),
        (38520, 39210),
        7245,
        6645,
        ((-16712, -16262), (38522, 38822)),
    ),
    tread(
        (-16151, -15530),
        (38447, 39070),
        7530,
        6930,
        ((-16151, -15801), (38447, 38772)),
    ),
    tread(
        (-15762, -15100),
        (38508, 39170),
        7810,
        7210,
        ((-15762, -15112), (38508, 38858)),
    ),
];
const NORTH: [Tread; 28] = [
    tread(
        (-17710, -17090),
        (43250, 43870),
        413,
        71,
        ((-17710, -17335), (43551, 43851)),
    ),
    tread(
        (-18040, -17330),
        (42740, 43450),
        688,
        130,
        ((-18036, -17586), (43120, 43445)),
    ),
    tread(
        (-18320, -17610),
        (42280, 42990),
        963,
        363,
        ((-18315, -17940), (42610, 42985)),
    ),
    tread(
        (-18505, -17820),
        (41880, 42570),
        1237,
        637,
        ((-18505, -18080), (42255, 42555)),
    ),
    tread(
        (-18783, -18060),
        (41430, 42160),
        1521,
        921,
        ((-18783, -18333), (41835, 42135)),
    ),
    tread(
        (-18990, -18290),
        (41090, 41780),
        1793,
        1193,
        ((-18986, -18561), (41466, 41766)),
    ),
    tread(
        (-19231, -18570),
        (40680, 41340),
        2077,
        1477,
        ((-19231, -18906), (40979, 41329)),
    ),
    tread(
        (-19450, -18750),
        (40250, 40940),
        2349,
        1749,
        ((-19446, -19096), (40574, 40924)),
    ),
    tread(
        (-19502, -18880),
        (39920, 40540),
        2630,
        2030,
        ((-19502, -19177), (40193, 40518)),
    ),
    tread(
        (-19600, -18920),
        (39430, 40110),
        2902,
        2302,
        ((-19599, -19249), (39732, 40107)),
    ),
    tread(
        (-19520, -18870),
        (39030, 39680),
        3189,
        2589,
        ((-19518, -19193), (39260, 39660)),
    ),
    tread(
        (-19370, -18650),
        (38490, 39210),
        3435,
        2835,
        ((-19368, -19043), (38491, 39191)),
    ),
    tread(
        (-19010, -18380),
        (38200, 38830),
        3724,
        3124,
        ((-19005, -18705), (38204, 38604)),
    ),
    tread(
        (-18674, -17960),
        (37890, 38600),
        4009,
        3409,
        ((-18674, -18374), (37893, 38368)),
    ),
    tread(
        (-18200, -17500),
        (37630, 38330),
        4288,
        3688,
        ((-18197, -17822), (37634, 37984)),
    ),
    tread(
        (-17770, -17140),
        (37530, 38170),
        4578,
        3978,
        ((-17766, -17416), (37534, 37859)),
    ),
    tread(
        (-17260, -16620),
        (37359, 38000),
        4858,
        4258,
        ((-17260, -16885), (37359, 37684)),
    ),
    tread(
        (-16810, -16090),
        (37217, 37930),
        5143,
        4543,
        ((-16806, -16331), (37217, 37542)),
    ),
    tread(
        (-16265, -15560),
        (37158, 37860),
        5428,
        4828,
        ((-16265, -15840), (37158, 37508)),
    ),
    tread(
        (-15810, -15120),
        (37247, 37940),
        5706,
        5106,
        ((-15807, -15357), (37247, 37597)),
    ),
    tread(
        (-15330, -14590),
        (37426, 38160),
        5968,
        5368,
        ((-15328, -14978), (37426, 37751)),
    ),
    tread(
        (-14940, -14200),
        (37740, 38480),
        6248,
        5648,
        ((-14765, -14215), (37741, 38041)),
    ),
    tread(
        (-14710, -14010),
        (38070, 38780),
        6520,
        5920,
        ((-14437, -14012), (38074, 38399)),
    ),
    tread(
        (-14530, -13900),
        (38460, 39090),
        6793,
        6193,
        ((-14233, -13908), (38461, 38786)),
    ),
    tread(
        (-14500, -13770),
        (38820, 39550),
        7068,
        6468,
        ((-14128, -13778), (38824, 39274)),
    ),
    tread(
        (-14470, -13820),
        (39320, 39980),
        7357,
        6757,
        ((-14170, -13820), (39323, 39623)),
    ),
    tread(
        (-14680, -13940),
        (39668, 40400),
        7643,
        7043,
        ((-14278, -13953), (39668, 40393)),
    ),
    tread(
        (-15030, -14310),
        (39900, 40620),
        7918,
        7318,
        ((-14627, -14327), (40122, 40597)),
    ),
];

/// **The three ways up.**
pub const WAYS: [WaySpec; 3] = [
    WaySpec {
        name: "the front way",
        entry: (-14800, 35600, 2148),
        cap: (-15800, 39700, 8152),
        treads: &FRONT,
    },
    WaySpec {
        name: "the east way",
        entry: (-11020, 38280, 433),
        cap: (-15300, 39200, 8146),
        treads: &EAST,
    },
    WaySpec {
        name: "the north way",
        entry: (-17300, 43700, 304),
        cap: (-14900, 40000, 8202),
        treads: &NORTH,
    },
];

/// **The builder's den**, metres (`x`, `z`): where the den's own way meets
/// the plateau, the foot of [`FOOT_BLOCK`]. The maker's home is the nearest
/// good ground to it (`breed::ecology_place`), and its leash is the reach of
/// its work from it ([`work_reach`]).
///
/// **On the low hill** (`layout::CRAG_LAID` off) there are no ways: its work is
/// the unfinished ring on the shelf (`perch::SET`), and it lies beside that, on
/// the level ground at the ring's west.
pub const BUILDER_DEN: (i32, i32) = if super::layout::CRAG_LAID {
    (-97, 350)
} else {
    (-210, 361)
};

/// **How far the builder's work reaches from a point**, whole metres: the way
/// whose entry is nearest the point, and how far its farthest tread is from
/// it, at the tread's far corner (a body stands anywhere on it). The den's own
/// way is the east way; the front way is within it too and the north way,
/// which starts on the far side of the hill, is not. On the low hill, how far
/// the far edge of the ring's furthest stone is.
pub fn work_reach(from: (i32, i32)) -> i32 {
    let dist = |x: i32, z: i32| -> i64 {
        let (dx, dz) = (
            x as i64 - from.0 as i64 * 100,
            z as i64 - from.1 as i64 * 100,
        );
        ((dx * dx + dz * dz) as u64).isqrt() as i64
    };
    if !super::layout::CRAG_LAID {
        let far = super::perch::SET
            .iter()
            .map(|s| dist(s.x, s.z) + s.half.max(s.wide) as i64)
            .max()
            .unwrap_or(0);
        return ((far + 99) / 100) as i32;
    }
    let way = WAYS
        .iter()
        .min_by_key(|w| dist(w.entry.0, w.entry.1))
        .expect("the hill has ways");
    let far = way
        .treads
        .iter()
        .map(|t| {
            dist(t.x.0, t.z.0)
                .max(dist(t.x.0, t.z.1))
                .max(dist(t.x.1, t.z.0))
                .max(dist(t.x.1, t.z.1))
        })
        .max()
        .unwrap_or(0);
    ((far + 99) / 100) as i32
}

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
    crate::lazy::table(&BLOCKS, || {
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
    // The treads are the high crag's (`layout::CRAG_LAID`): the low hill is
    // walked up.
    if super::layout::CRAG_LAID {
        for h in heaps() {
            out.extend(h.boxes.iter().copied());
        }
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
    // Where the climb's decoys stood (`course::TAKEN`), while it is laid.
    if super::seam::LAID {
        for ((x, z), r) in super::course::TAKEN {
            out.push(Ledge {
                x: (x - r, x + r),
                z: (z - r, z + r),
                top: 0,
            });
        }
    }
    out
}

/// How near the climb's first rest the field has nothing that reads out of
/// the water, and how deep a top must be not to: centimetres.
const UNSEEN: (i32, i32) = (3200, -100);

/// Would a stone of the field at `(x, z)` with this top read as a step off
/// the climb's first stones?
fn reads_as_a_step(x: i32, z: i32, top: i32) -> bool {
    let (rx, rz) = super::seam::RESTS[0].at;
    let (dx, dz) = ((x - rx) as i64, (z - rz) as i64);
    let near = dx * dx + dz * dz <= (UNSEEN.0 as i64).pow(2);
    super::seam::LAID && near && top > UNSEEN.1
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
            let mut east = cx + w / 2;
            // The field stone under the line's sixth, 1.2 m under the
            // surface, took the slips off the fifth that the deep water
            // forgives: its east side is trimmed back to where a swimmer
            // still climbs onto it from the wall's side (`water_exits` a2).
            if (-4000..=-3500).contains(&cx) && (57200..=57700).contains(&cz) {
                east = east.min(SLIP_CLEAR_X);
            }
            let b = Solid::cm(
                [cx - w / 2, FOOT, cz - dp / 2],
                [east, top, cz + dp / 2],
                Material::Rock,
            );
            if !clear_of(&b, &route) || reads_as_a_step(cx, cz, top) {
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
