//! **The Underfall's Lip, as map data**: the *balcony* (`docs/world/lip/balcony.md`,
//! decision `docs/world/decisions/0005_the_lip_is_the_balcony.md`).
//!
//! Level data, like an arena's table of boxes: where things stand and how big,
//! sized against the movers' numbers (`docs/world/lip/movers.md`) and judged by
//! `tests/underfall.rs` walking it with every mover. Not tuning.
//!
//! **Coordinates** are map metres: `+z` is out across the basin from the Lip,
//! `+x` to the Lip's right, `+y` up, and the lake's surface is `y = 0`.
//!
//! - The Lip: a block of the rim, 260 m by 95 m, its top 45 m over the plain
//!   (its boxes are the place's own table, `super::ARENA`).
//! - [`ledges`]: the way down, a landing and three terraces under it, each
//!   nine metres lower and wider than the one above, going out from the Lip's
//!   face toward the herd.
//! - [`land`]: the plain at the foot, the lake (shallows round a deep pool)
//!   and the mountainside everywhere else.
//! - The Shelf: a lid of rock 150 m over the lake from 60 m out (over the
//!   Lip's face), 55 m thick, with a rent in it (decision 0006, variant R2).
//!
//! **Start dense** (the owner, 2026-12-08: "330 m is far too many ... start
//! dense, give space when things are too on top of each other"): everything
//! that can be reached is within about a hundred metres of the spawn -- the
//! way down, the carcass and its prints, the cover on the bank, the herd in
//! the shallows 100 m off -- and what is far stays far as a sight: the lid,
//! the falls, the stems, the lake's deep water. The lid came down with the
//! Lip (`SHELF_UNDER` is `LIP_Y` plus 90), so it still reads about 100 m
//! over the eye.

use crate::arena::{Material, Shape, Solid};
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::{Land, Mound, Point, Way, at, mound};

/// The Lip's floor, in metres over the lake. **45**: the first frame looks
/// down about 24 degrees onto the herd 100 m off (it was 120 m, a herd 330 m
/// away at 20 degrees: a speck). Five nine-metre drops to the plain.
pub const LIP_Y: i32 = 45;
/// The landing: nine metres under the Lip, the most a fall costs nothing from.
pub const LANDING_Y: i32 = LIP_Y - 9;
/// The Lip's front face, in `z`: the rail the way down starts at.
pub const FACE: i32 = 25;
/// Where the Shelf's underside is, and where its edge is (out from the Lip).
/// 90 m over the Lip (it was 105: lowered so the far edge of the rent is under
/// the top of the first frame and the sky shows over it); 50 m over the
/// Strider's head (85 m), the least it may clear.
pub const SHELF_UNDER: i32 = LIP_Y + 90;
/// **The grass over the pit**, 55 m over the roof's underside: what stands on
/// top is at this height. The ground itself is the bowl's land
/// ([`super::bowl`]), and its rim's and caps' boxes round the holes.
pub const SHELF_TOP: i32 = SHELF_UNDER + 55;
/// **Where the roof's boxes top out**, buried under the grass: a body on the
/// bowl stands on the land, and there is no second floor under its feet.
pub const ROOF_TOP: i32 = SHELF_TOP - 10;
/// **The height that divides the pit's ground from the ground on its roof**,
/// metres: in the middle of the rock between them, where nothing ever is
/// (`atlas::Upper::above`).
pub const UPPER_FROM: i32 = 160;
/// Where the lid starts, in `z`: just past the Lip's face.
pub const SHELF_EDGE_Z: i32 = 60;
/// The far end of the lid, in `z`, and its half-width in `x`.
pub const SHELF_END_Z: i32 = 2300;
pub const SHELF_HALF: i32 = 1500;
/// **The rent** is [`super::rent::OUTLINE`]: the lid is cut away over that
/// closed, irregular outline (a torn, lobed break, not a rectangle) and the
/// sky shows through. The great fall and the small one pour off notches in
/// it ([`super::rent::FALLS`]).
///
/// How finely the lid's collision follows the outline: the lid is cut in
/// slices this deep along `z`, each as long as the rent leaves it, so a box
/// is never further than this from where the outline is.
pub const SLICE: i32 = 5;
/// How far out from the middle of the lid the slices round the rent run: past
/// it the lid is one box a side, out on the mountain (see [`lid`]). The rent
/// is nowhere further than 141 m from the middle.
pub const LID_INNER: i32 = 180;

/// **One ledge of the way down**: centre of its top, in metres, and its
/// width (along `x`) and depth (along `z`). **These are footprints**, the
/// boxes the way was sized in and that every rock's outline lies inside
/// (`super::ledge`, `tests/underfall_rocks.rs`); what a body stands on is the outline.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub wide: i32,
    pub deep: i32,
    /// A wall stands at its side (a slide, or a chimney).
    pub walled: bool,
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

/// A box in whole metres.
pub fn boxm(lo: [i32; 3], hi: [i32; 3], material: Material) -> Solid {
    Solid::cm(
        [lo[0] * 100, lo[1] * 100, lo[2] * 100],
        [hi[0] * 100, hi[1] * 100, hi[2] * 100],
        material,
    )
}

/// **The tiers of the way down**: the landing at the top, then three
/// terraces, each a band along the Lip's face, nine metres under the last and
/// reaching eight metres out past the front of the one above it
/// ([`super::ledge`], where the outlines are). `(half the width, the
/// furthest `z` its front reaches)`: from `x` -108 to 108 and out to 52, -116
/// to 116 and 62, -124 to 124 and 73 -- so that every edge of every one, the
/// spawn's spur and the footing along the face included, drops nine metres
/// onto rock, which costs nothing (`tests/underfall_catch.rs`: a body walking
/// off an edge is carried about six metres by the time it has fallen nine).
///
/// **The way folds no more** (the rig's route search, 2026-12-08): it went
/// out, turned at a hairpin, and came back toward the Lip over the plain
/// where the carcass lies, so that a walker following it at the first take's
/// frame was facing away from the shore. It now goes the way the herd is:
/// off the landing's front, down the three terraces, and on across the plain,
/// every leg facing the water, the herd in sight from the second terrace on
/// (`tests/underfall_catch.rs`).
const TERRACES: [(i32, i32); 3] = [(108, 52), (116, 62), (124, 73)];

/// **The way down**: the landing, then the three terraces, from `y = 36`
/// -- a nine-metre drop off the Lip, free to fall -- to `y = 9`, eight metres
/// over the plain.
///
/// Sized from `docs/world/lip/movers.md`: each step is a 9 m drop (a 6 m rise
/// is climbed by every mover), and a tier is never climbed back: the best
/// jump (Dual mage, 6.0 m) and a catch (2.3 m) reach 8.3 m
/// (`tests/underfall.rs`). The landing is 56 x 16 m at the top, with the
/// chimney at its east end. **These are footprints**, the boxes the rocks'
/// outlines lie inside (`tests/underfall_rocks.rs`); what a body stands on is the
/// outline.
pub fn ledges() -> Vec<Ledge> {
    let mut out = Vec::new();
    // The landing: 56 m across, hard under the face, 9 m below the Lip, with
    // the chimney at its east end.
    out.push(Ledge {
        x: -16,
        y: LANDING_Y,
        z: FACE + 8,
        wide: 56,
        deep: 16,
        walled: true,
    });
    let mut y = LANDING_Y;
    for &(half, front) in TERRACES.iter() {
        // Every step is 9 m, the most that costs nothing to fall.
        y -= 9;
        let deep = front + 1 - FACE;
        out.push(Ledge {
            x: 0,
            y,
            z: FACE + deep / 2,
            wide: half * 2,
            deep: deep / 2 * 2,
            walled: false,
        });
    }
    out
}

/// The x of the chimney's two ends: the wall stands over the landing's east
/// end, 4 m off the face. **It was at the west end (`x` -44..-32), and the
/// spawn was moved off the herd's line to `x` -21** (2026-12-08, the first
/// frame): twelve metres to one side of the fighter, a three-metre dark wall
/// 18 m tall filled the right fifth of the picture. At the east end it is
/// out of the frame, and the Lip's edge is straight over it
/// (`super::lip`).
pub const CHIMNEY: (i32, i32) = (0, 12);
/// How far the chimney's wall stands off the Lip's face.
pub const CHIMNEY_GAP: i32 = 4;

/// The walls of the way down: the chimney that is the way back up (the face
/// is one side of it) and the footing along
/// the rest of the face.
///
/// **Why only the chimney leads back up, and a hunter cannot take it**: the
/// Lip's face is 9 m over the landing and everything under it; the tallest
/// full jump is 6.0 m (Dual mage) and a catch adds 2.3, so no jump from a
/// ledge reaches the Lip, and one face alone is never wall-jumped (the same
/// wall needs a metre of drop between kicks, `wall_jump_drop`). The chimney is
/// two faces 4 m apart, which are climbed kick by kick -- by a player, who
/// wall-jumps. A creature has no wall jump and each tier is a 9 m wall
/// over the next, so by design none climbs the way, or the chimney --
/// unverified until the ledge hunter exists.
fn walls() -> Vec<Solid> {
    // The chimney: this wall and the face are 4 m apart, 12 m broad, and it
    // stands 3 m over the Lip, so a wall-jump up it ends on a catch. Rock
    // with a natural outline that leans back as it rises (`super::crag`).
    super::crag::slices(&super::crag::CRAGS[0])
}

/// **The land**: the headwall's foot and the shore plain, the lake (shallows
/// and the deep pool) and the far plain under the Shelf. Everywhere else is
/// mountainside to the land's own ceiling. (The Lip is a block of rock on top
/// of the land: land is the lowest of what is near it, so it cannot hold a
/// ledge 45 m over its neighbour.)
pub fn land() -> Land {
    land_with(&mounds())
}

/// [`land`] with these mounds: for the tool that shapes them.
pub fn land_with(mounds: &[Mound]) -> Land {
    let way = |points: Vec<Point>, water: Option<i32>| Way {
        points,
        path: false,
        water,
    };
    Land::raised(
        &[
            // The foot of the headwall and the shore plain: 110 m across at
            // the face (room for the way down's foot and the carcass),
            // widening toward the lake.
            way(
                vec![
                    at(0, 2500, 100, 5500),
                    at(0, 10000, 100, 9000),
                    at(0, 30000, 100, 14000),
                    at(0, 36000, 100, 20000),
                ],
                None,
            ),
            // The near shallows: a bowl that opens off the plain 100 m from
            // the face and runs out to meet the lake. 0.7 m, knee deep,
            // where the waders stand; the herd has 48 x 40 m of it at
            // `HERD_HOME`. Wandering on purpose: no two widths alike.
            way(
                vec![
                    at(-400, 12800, -70, 3000),
                    at(400, 14200, -70, 3800),
                    at(-400, 16000, -70, 4600),
                    at(800, 18600, -70, 6000),
                    at(-600, 22200, -70, 8200),
                    at(400, 26200, -70, 11000),
                ],
                Some(70),
            ),
            // The eastern arm of the lake. The long root ends in open
            // water within a short swim of the islands on the east way.
            way(
                vec![at(30700, 29500, -300, 15900), at(28800, 35200, -300, 13300)],
                Some(300),
            ),
            // The lake's shallows: 0.7 m, knee deep, where the waders stand.
            way(
                vec![at(-6000, 54500, -70, 21500), at(6000, 54500, -70, 21500)],
                Some(70),
            ),
            // The deep water inside them: 3 m, not to be waded.
            way(
                vec![at(-4000, 54500, -300, 15000), at(4000, 54500, -300, 15000)],
                Some(300),
            ),
            // The deep pool under the great fall: 30 m.
            way(
                vec![at(-1000, 73000, -3000, 7000), at(1000, 73000, -3000, 7000)],
                Some(3000),
            ),
            // **The way out of the pool** (`tests/no_traps.rs`: the owner,
            // 2026-12-12, walked into the pool under the great fall and could
            // not get out). The pool's bank is one steep wall all the way
            // round, 27 m of it at a slope of 1.3 and more, and the one
            // place the land's per-axis rule lets a body up it is a
            // diagonal nobody walks. This is a slide of fallen ground,
            // a chute worn into the north bank where the shallows' ground
            // meets it: from the lake's shelf at 3 m under, down to the
            // pool's floor at 30 m, a slope of 0.35 to 0.45 the whole way,
            // well inside what a body walks (1.05). It is a *path* to the
            // land (`Way::path`): the one kind of way that holds the ground
            // up to its floor, so the bank is filled where the wall would
            // have stood over it, and its sides fall off at 45 degrees. It
            // bends as it goes and its width is nobody's: 30 m at the top,
            // a bottleneck 22 m across a third of the way down, 24 m at the
            // foot (widened from 22, 12 and 18, with the slumps beside it).
            Way {
                points: vec![
                    at(3400, 60000, -300, 1500),
                    at(2600, 62200, -1350, 1100),
                    at(1600, 64400, -2300, 1100),
                    at(900, 66700, -2990, 1200),
                ],
                path: true,
                water: None,
            },
            // **Slumped banks** (`tests/no_traps.rs`: a walker who picks a
            // direction gets out, the blind tester's five minutes): the
            // chute above was one exit in a bowl 200 m across. Round the
            // rest of it the bank has slid in nine broad places, each a
            // fan of fallen ground from the lip down onto the pool's floor,
            // 40 to 60 m across, filling the wall at 0.4 to 0.55 where the
            // bank itself runs at 1.4. They are paths for the land's sake
            // (the kind of way that holds the ground up to its floor) and
            // are not made alike: each bends, narrows and widens its own
            // way, and between them the old bank stands as broken cliff.
            slump(&[
                (12800, 73000, -100, 2500),
                (10400, 73300, -900, 2300),
                (8100, 72700, -2000, 2100),
                (5900, 73000, -3000, 2000),
            ]),
            slump(&[
                (7600, 64800, -300, 3000),
                (6700, 66800, -1100, 2700),
                (5200, 68800, -2100, 2700),
                (3800, 70100, -3000, 2200),
            ]),
            // The back of the crag (`underfall::spray::talus`) stands over
            // the bank this one climbed, from 640 to 690: it now comes up
            // to the talus's lowest row, 1.5 m over the water, and the
            // talus is the lip it ends on.
            slump(&[
                (-4400, 68000, 100, 2400),
                (-3800, 70000, -900, 2300),
                (-2800, 71800, -2000, 2300),
                (-1200, 73200, -3000, 2400),
            ]),
            slump(&[
                (-12900, 73300, -100, 3400),
                (-10300, 73000, -900, 3000),
                (-8200, 73400, -2000, 2700),
                (-5800, 73000, -3000, 2000),
            ]),
            slump(&[
                (-9200, 82000, 0, 4200),
                (-8000, 79800, -1000, 4000),
                (-5600, 77800, -2100, 3400),
                (-3800, 76400, -3000, 2400),
            ]),
            slump(&[
                (-1200, 83800, 100, 3600),
                (-300, 81600, -900, 3200),
                (-900, 79400, -2000, 3000),
                (-100, 77600, -3000, 2300),
            ]),
            slump(&[
                (8600, 81200, 0, 3200),
                (7000, 79300, -1000, 2900),
                (5300, 78000, -2100, 3000),
                (4000, 76500, -3000, 2400),
            ]),
            slump(&[
                (-2600, 63200, -350, 3000),
                (-2100, 65200, -1200, 2700),
                (-1700, 67200, -2200, 2800),
                (-900, 69200, -3000, 2300),
            ]),
            slump(&[
                (4600, 83600, 150, 2200),
                (3800, 81400, -900, 2000),
                (2300, 79600, -2000, 2200),
                (1500, 77800, -3000, 2000),
            ]),
            plateau(),
            bank(),
            // The far plain under the Shelf.
            way(
                vec![
                    at(-30000, 100000, 200, 34000),
                    at(30000, 100000, 200, 34000),
                ],
                None,
            ),
        ],
        super::shelf::pads(),
        mounds,
    )
}

/// **The apron at the fall's foot** (round 9, the owner's "this isn't a game
/// about swimming"): a rounded, dry stand of the land's own, where the
/// crossing ends and the way up the fall ([`super::course`]) begins. It is
/// the first of [`CROSSING`]: a broad low mound raised off the lake's floor
/// (3 m under), joined to both of the dry ways across. Everything is in map
/// centimetres.
///
/// **The contract with the course**: inside `radius` of the centre the ground
/// is between 50 and 160 cm over the lake's surface (`y` 0), `top` at the
/// middle, so a stand there is dry; its far side (toward the fall, `+z`, its
/// north edge in the plans) is where the course's first step rises. Held by
/// `tests/underfall_land.rs`.
#[derive(Clone, Copy, Debug)]
pub struct Apron {
    pub x: i32,
    pub z: i32,
    pub radius: i32,
    pub top: i32,
}

pub const APRON: Apron = Apron {
    x: 300,
    z: 54000,
    radius: 700,
    top: 125,
};

/// **The crossing's land**: the lake becomes pools and channels between
/// natural land bridges (round 9, `docs/world/land9/README.md`). Each is a
/// mound -- `(x, z, radius, height)` in map centimetres, raised on whatever
/// the land is there (the shallows 0.7 m under, the deep water 3 m) -- of a
/// size solved so that the ground over a way is 0.8 to 2 m over the lake's
/// surface and every way's width, bends and lobes differ: a bar along the cart's trail
/// through the shallows of the neck and on over the lake to [`APRON`]
/// (the main way); a second, east of it, from the east bank round the pool;
/// two links between them, a spur west, and islets. Generated once by
/// `docs/world/land9/crossing.py` and baked here as level data.
pub const CROSSING: [(i32, i32, i32, i32); 110] = [
    (300, 54000, 3400, 400),
    (6550, 15980, 1400, 134),
    (6200, 16990, 1310, 157),
    (6350, 18010, 1260, 162),
    (5900, 18890, 1080, 162),
    (5570, 19630, 820, 148),
    (5520, 20310, 810, 161),
    (5560, 20970, 820, 161),
    (5580, 21630, 850, 159),
    (5470, 22310, 870, 160),
    (5560, 23040, 950, 153),
    (5810, 23700, 1020, 149),
    (5880, 24490, 1060, 137),
    (5650, 25300, 1270, 117),
    (5370, 26220, 1550, 136),
    (5250, 27430, 1530, 150),
    (4960, 28570, 900, 145),
    (4920, 29290, 840, 139),
    (5160, 29900, 870, 151),
    (5390, 30620, 870, 145),
    (5370, 31340, 1010, 107),
    (5100, 32070, 1680, 124),
    (4240, 33100, 2130, 160),
    (4330, 34730, 2110, 145),
    (3680, 36230, 2070, 164),
    (3880, 37760, 1160, 162),
    (4140, 38660, 970, 147),
    (4370, 39430, 1000, 274),
    (4700, 40180, 1340, 193),
    (4910, 41220, 2200, 339),
    (4600, 42940, 2300, 426),
    (3450, 44300, 1200, 372),
    (2640, 44780, 1150, 310),
    (1890, 45240, 1560, 229),
    (1090, 46160, 2250, 427),
    (540, 47770, 1300, 383),
    (540, 48840, 1110, 362),
    (540, 49710, 1150, 213),
    (510, 50580, 1800, 271),
    (550, 51990, 2580, 193),
    (11180, 33060, 1260, 86),
    (10680, 33880, 870, 168),
    (10260, 34500, 870, 143),
    (9780, 35070, 1080, 134),
    (9190, 35660, 1370, 131),
    (8430, 36360, 1500, 155),
    (7480, 37110, 1380, 156),
    (7050, 38120, 1280, 136),
    (6950, 39090, 1220, 221),
    (7270, 40020, 1130, 359),
    (7690, 40800, 1130, 338),
    (8060, 41640, 1280, 340),
    (8180, 42610, 1460, 338),
    (7790, 43650, 1560, 309),
    (7180, 44660, 1680, 343),
    (6780, 45940, 1690, 296),
    (6380, 47230, 1920, 292),
    (5540, 48390, 2070, 250),
    (4310, 49450, 2380, 344),
    (2900, 50690, 1900, 337),
    (2020, 51920, 1270, 215),
    (1450, 52730, 1340, 54),
    (5640, 40350, 1290, 157),
    (6510, 39750, 1270, 229),
    (6200, 21300, 1110, 161),
    (7100, 21220, 960, 139),
    (7860, 21370, 1030, 175),
    (3010, 35210, 1770, 80),
    (2230, 36350, 1440, 140),
    (7000, 46600, 1290, 76),
    (6470, 45660, 1600, 101),
    (5890, 44560, 1350, 310),
    (5600, 44000, 1110, 105),
    (-200, 47600, 1430, 127),
    (-1270, 47160, 1830, 360),
    (-2630, 46600, 1400, 234),
    (-3400, 46300, 1370, 309),
    (4790, 24150, 2600, 168),
    (6450, 30280, 2600, 153),
    (3110, 34750, 2600, 17),
    (5530, 39350, 2600, 307),
    (3760, 42100, 2600, 109),
    (2660, 46030, 2600, 262),
    (-540, 50030, 2600, 313),
    (5600, 42800, 900, 96),
    (4000, 45400, 1100, 298),
    (3000, 48200, 1200, 330),
    (-4000, 44000, 900, 393),
    (9200, 38000, 800, 151),
    (2000, 40200, 800, 394),
    (7000, 35000, 700, 174),
    (1400, 30000, 900, 166),
    (3000, 25000, 800, 143),
    (2600, 19600, 800, 161),
    (8500, 30000, 700, 148),
    (-2600, 41600, 700, 394),
    (-2000, 50000, 900, 261),
    (4600, 52000, 800, 386),
    (11050, 33250, 900, 35),
    (4150, 49580, 1930, 35),
    (2830, 50770, 1450, 35),
    (2680, 50910, 1290, 37),
    (-390, 47540, 1160, 35),
    (-1470, 47050, 1490, 38),
    (-2060, 46770, 1330, 37),
    (5770, 17530, 900, 42),
    (5090, 22370, 900, 27),
    (3170, 37080, 900, 65),
    (4110, 43640, 900, 27),
    (5960, 47930, 900, 22),
];

/// **The main way**, down the middle of the bar along the cart's trail and over the lake to the apron, map centimetres.
pub const MAIN_WAY: [(i32, i32); 62] = [
    (7000, 15000),
    (6733, 15578),
    (6453, 16190),
    (6243, 16755),
    (5774, 17526),
    (5866, 18187),
    (6030, 18706),
    (5687, 19261),
    (5537, 19917),
    (5527, 20519),
    (5760, 21265),
    (5375, 21758),
    (5095, 22369),
    (5600, 23133),
    (5811, 23704),
    (5894, 24296),
    (5964, 24686),
    (5148, 25046),
    (4804, 25876),
    (5354, 26787),
    (5249, 27429),
    (5074, 28065),
    (5142, 28409),
    (5291, 29025),
    (5334, 29888),
    (5371, 30498),
    (5405, 31114),
    (5265, 31746),
    (4910, 32304),
    (4884, 32905),
    (4633, 33481),
    (4391, 33950),
    (4364, 34621),
    (4103, 35229),
    (3844, 35773),
    (3144, 36431),
    (3165, 37083),
    (3847, 37661),
    (4038, 38250),
    (4193, 38861),
    (4404, 39521),
    (4659, 40084),
    (4851, 40679),
    (4915, 41328),
    (4893, 42017),
    (4758, 42605),
    (4478, 43152),
    (4106, 43642),
    (3626, 44146),
    (3137, 44521),
    (2556, 44819),
    (2014, 45136),
    (1567, 45553),
    (1181, 46024),
    (850, 46617),
    (636, 47251),
    (531, 47847),
    (530, 48478),
    (529, 49185),
    (546, 49840),
    (551, 50462),
    (398, 50783),
];
/// **The other way**: down the east bank, then the second bridge to the apron, map centimetres.
pub const OTHER_WAY: [(i32, i32); 37] = [
    (6000, 11000),
    (7200, 13500),
    (8600, 16200),
    (9200, 20000),
    (11000, 22200),
    (12200, 24500),
    (12700, 28500),
    (12300, 31600),
    (11745, 32313),
    (11176, 33059),
    (10681, 33883),
    (10129, 34672),
    (9488, 35371),
    (8825, 36007),
    (8072, 36626),
    (7378, 37250),
    (7047, 38116),
    (6950, 39087),
    (7273, 40024),
    (7730, 40899),
    (8092, 41739),
    (8169, 42721),
    (7840, 43566),
    (7314, 44409),
    (6944, 45320),
    (6713, 46218),
    (6420, 47139),
    (5959, 47930),
    (5315, 48607),
    (4627, 49196),
    (3912, 49768),
    (3202, 50401),
    (2552, 51080),
    (2022, 51915),
    (1507, 52657),
    (300, 54000),
    (300, 54000),
];

/// **The west way** (round 11, `docs/world/line11/README.md`): dry land under
/// the line a walker takes. Three rounds of blind walkers left the landing
/// basin and went due north up the west bank toward the fall; the bank ended
/// in deep water at z 380 and they swam. This carries the bank on, over the
/// shallows and the deep water, bending and pinching (9 to 30 m of dry
/// ground), with a pool of the lake left on its east side, to the apron's
/// south-west rim (a mound each: `(x, z, radius, height)`, map centimetres,
/// solved against the land as it was, so the ground is 0.9 to 1.5 m over the
/// lake's surface along the line).
pub const WEST_WAY_MOUNDS: [(i32, i32, i32, i32); 17] = [
    (-3660, 32700, 1500, 185),
    (-4020, 33730, 1120, 150),
    (-4310, 34470, 970, 135),
    (-4550, 35130, 1050, 138),
    (-4790, 35880, 1240, 109),
    (-4860, 36800, 1490, 150),
    (-4630, 37870, 1970, 37),
    (-4030, 39120, 2530, 235),
    (-3300, 40700, 2390, 425),
    (-3730, 42330, 1360, 341),
    (-4150, 43280, 1130, 326),
    (-3610, 45130, 1760, 423),
    (-2470, 47200, 1490, 17),
    (-2140, 48230, 1700, 340),
    (-1660, 49410, 1780, 162),
    (-1450, 50710, 1690, 149),
    (-1310, 51950, 1710, 292),
];

/// **The west way's line**, from the landing basin up over the builder's
/// hill's flank (existing land) and on along [`WEST_WAY_MOUNDS`] to the rim of
/// [`APRON`]: map centimetres, beside [`MAIN_WAY`] and [`OTHER_WAY`]. It
/// meets the apron on its south-west side, at z 535 m, nothing of it north of
/// 540 m.
pub const WEST_WAY: [(i32, i32); 30] = [
    (-3000, 20000),
    (-3000, 25000),
    (-3000, 30000),
    (-3600, 30600),
    (-3583, 31502),
    (-3615, 32417),
    (-3871, 33371),
    (-4232, 34243),
    (-4550, 35134),
    (-4830, 36109),
    (-4836, 37018),
    (-4598, 37976),
    (-4221, 38844),
    (-3620, 39617),
    (-3290, 40500),
    (-3429, 41411),
    (-3734, 42332),
    (-4128, 43195),
    (-4034, 44103),
    (-3685, 44969),
    (-3186, 45820),
    (-2692, 46645),
    (-2374, 47511),
    (-2074, 48397),
    (-1695, 49315),
    (-1471, 50253),
    (-1411, 51231),
    (-1271, 52179),
    (-1200, 52500),
    (-200, 53500),
];

/// **The builder's hill** (round 9): the one sign of intent in the Underfall
/// (`docs/world/underfall-sections.md`, "Something with intent lives here"),
/// moved off the fall to a stop on the crossing, 350 m from it, on the
/// neck's west bank, where the plain meets the shallows. **Round 12 moved it
/// again**, 85 m west and 140 m on (it stood at (-75, 240), 16 degrees off the
/// fall from the wake spot and touching it: "the spiral right beside the
/// fall", the owner), to the west shore's shallows at (-160, 380): 12 degrees
/// clear of the fall from the wake spot, 264 m from it, and small against the
/// west wall instead of lit against the fall
/// (`tests/underfall_sides.rs`, `docs/world/sides12/README.md`). Every number
/// of [`super::spray`] was translated with it. Its ground is a
/// plateau, flat at [`super::spray::HILL_FLOOR`] over the lake (a way that
/// holds the ground up to its floor, `Way::path`, so the treads laid on it
/// keep what they were laid on), 108 m across, with the dome, the crag and its
/// two shoulders raised on it exactly as they were raised on the fall's bed.
pub const HILL: (i32, i32) = (-16000, 38000);
/// Where the hill stood before round 12 (round 9's place): its plateau is kept as [`bank`].
pub const HILL_WAS: (i32, i32) = (-7500, 24000);

/// **Is the high crag laid**: the switch between the 83 m crag with its
/// treaded ways (`true`, kept whole) and the low hill (`false`), which leaves
/// the great trunk's foot in sight from the wake ledge
/// (`docs/world/hill27/README.md`).
pub const CRAG_LAID: bool = false;

/// **The low hill**: a spur running out from the west wall, its summit a
/// broad shelf some 37 m up at about (-200, 360); a south-east shoulder with
/// a dry hollow beside it, a swell on the north flank, the wall's rock
/// breaking through (`super::perch`). Walkable all round and from the shore
/// to the summit; **no higher, because a higher one is a ramp up the west
/// wall** (at 50 m a body walks on to 67 m of the rim). `(x, z, radius,
/// height)` in map centimetres; the broadest first.
pub const LOW_HILL: [(i32, i32, i32, i32); 6] = [
    (-23280, 36530, 7840, 2480),
    (-19290, 36250, 6390, 1750),
    (-17000, 35440, 5120, 1200),
    // The south-east shoulder.
    (-14600, 32600, 4000, 1500),
    // The hollow beside it.
    (-14500, 36300, 3000, -400),
    // The north flank's swell.
    (-16000, 40800, 3600, 1000),
];

/// **The mounds of the hill**, in map centimetres: the dome, the crag, its two
/// shoulders and the hollow.
pub fn hill() -> Vec<Mound> {
    let (x, z) = HILL;
    if !CRAG_LAID {
        return LOW_HILL
            .iter()
            .map(|&(x, z, r, h)| mound(x, z, r, h))
            .collect();
    }
    vec![
        // The dome: a broad low hill, walkable all round (steepest 0.82),
        // which the crag stands on.
        mound(x, z, 6200, 3400),
        // The crag itself, off the dome's middle toward the bank: 58 m of
        // rock on its 34 m, a wall (steepest 1.9 of its own, about 2.4 with
        // the dome under it) except on its cap.
        mound(x + 900, z + 2200, 4600, 5800),
        // A west shoulder, lower, and a back-east knuckle: so the outline
        // is not one cone.
        mound(x - 2700, z + 1400, 3000, 1650),
        mound(x + 3900, z + 3600, 3200, 1750),
        // The hollow in the plateau at the hill's north-east foot, where the
        // east way's fifth to eighth treads stand over what was the pool's
        // trench when the hill stood by the fall (a negative mound: a tarn
        // 6 m deep at its middle, 16 m of radius).
        mound(x + 4380, z + 2850, 1600, -600),
    ]
}

/// **The rubble by the fall** (round 9, made a pile in round 11): what the
/// mound by the fall is now, a heap of fallen rock off the lake's floor, 40 m
/// across, no middle and no order. Nine low lumps of unlike size and height
/// (4 m at the most: they were 5.4, and read as one smooth cone from the
/// main way), which overlap and stand as islets, under [`RUBBLE_STONES`]:
/// ten big boulders where they fell and sixty-odd more, from a half-metre of
/// scree to the size of a cart, over all of it, so the heap's outline is
/// broken stone and not a hill. Map centimetres: `(x, z, radius, height)`.
pub const RUBBLE: [(i32, i32, i32, i32); 9] = [
    (-10027, 60120, 904, 332),
    (-10722, 60016, 531, 300),
    (-9325, 60265, 854, 387),
    (-10764, 59628, 755, 292),
    (-10758, 61384, 512, 372),
    (-9108, 59504, 881, 345),
    (-12081, 58247, 847, 296),
    (-11272, 58653, 1013, 354),
    (-10725, 60785, 769, 348),
];

/// **The loose boulders of the rubble**: `(x, z, foot radius, height, crown
/// percent of the foot)`, standing on the heap's ground wherever they fell:
/// the ten of round 9 are the biggest, the rest scree and cobbles at
/// random (`docs/world/line11/README.md`).
pub const RUBBLE_STONES: [(i32, i32, i32, i32, i32); 72] = [
    (-9656, 59739, 316, 280, 68),
    (-10916, 61467, 313, 465, 82),
    (-9233, 60103, 307, 402, 57),
    (-9069, 60408, 296, 264, 56),
    (-9055, 59566, 280, 276, 75),
    (-10712, 59701, 275, 300, 71),
    (-9588, 60411, 268, 205, 65),
    (-10486, 59897, 257, 320, 65),
    (-9632, 59969, 242, 336, 75),
    (-10858, 60115, 239, 322, 63),
    (-9586, 60202, 148, 206, 83),
    (-9495, 60199, 137, 212, 66),
    (-9400, 60215, 131, 123, 59),
    (-10675, 60080, 128, 135, 71),
    (-9635, 60090, 126, 172, 65),
    (-10747, 61310, 120, 156, 61),
    (-9398, 60320, 103, 126, 64),
    (-10606, 59873, 102, 95, 57),
    (-9747, 60246, 100, 125, 82),
    (-10839, 59958, 99, 124, 63),
    (-9294, 59886, 90, 78, 60),
    (-9327, 59998, 88, 86, 70),
    (-10559, 59990, 87, 99, 72),
    (-9511, 59933, 83, 75, 81),
    (-9318, 60236, 77, 79, 52),
    (-9309, 60288, 76, 113, 82),
    (-9538, 60009, 74, 104, 75),
    (-9729, 60322, 72, 104, 75),
    (-10599, 59755, 71, 97, 73),
    (-10784, 59824, 71, 63, 52),
    (-9208, 59902, 70, 72, 79),
    (-9514, 60280, 70, 74, 52),
    (-9694, 60181, 66, 86, 82),
    (-9696, 60106, 66, 84, 59),
    (-10761, 60059, 65, 97, 85),
    (-10775, 59954, 65, 67, 58),
    (-10646, 59960, 64, 79, 62),
    (-9244, 59951, 64, 73, 58),
    (-9459, 60033, 63, 95, 80),
    (-10839, 59847, 62, 58, 78),
    (-9468, 59886, 61, 81, 74),
    (-9414, 59945, 59, 90, 55),
    (-9471, 60122, 59, 62, 82),
    (-9392, 59881, 58, 74, 75),
    (-10642, 60017, 58, 55, 52),
    (-9276, 59988, 55, 70, 63),
    (-9532, 60094, 55, 72, 64),
    (-10744, 60016, 54, 82, 69),
    (-9826, 60215, 54, 61, 72),
    (-10597, 59947, 53, 46, 55),
    (-10672, 59904, 51, 58, 69),
    (-10643, 59827, 49, 58, 53),
    (-10688, 59934, 49, 61, 54),
    (-9700, 60060, 48, 41, 64),
    (-10689, 59996, 47, 72, 64),
    (-10749, 59868, 46, 42, 56),
    (-9478, 60299, 46, 66, 61),
    (-10804, 59907, 46, 55, 57),
    (-9294, 59942, 45, 64, 52),
    (-10580, 60063, 45, 68, 77),
    (-9388, 59983, 44, 42, 77),
    (-9766, 60145, 44, 62, 78),
    (-10714, 59840, 42, 51, 68),
    (-9343, 59901, 41, 59, 56),
    (-9414, 60050, 41, 49, 54),
    (-10484, 60009, 40, 43, 59),
    (-10611, 59798, 38, 44, 84),
    (-10531, 60051, 38, 36, 84),
    (-9469, 59997, 37, 56, 58),
    (-9408, 60125, 36, 34, 53),
    (-9448, 59954, 36, 49, 72),
    (-9379, 59915, 36, 37, 71),
];

/// The rubble's boulders as solids on the land: each sunk 0.6 m into the
/// ground under its middle.
pub fn rubble_stones(land: &Land) -> Vec<Solid> {
    RUBBLE_STONES
        .iter()
        .map(|&(x, z, r, h, crown)| {
            let g = land.height(Fx::ratio(x, 100), Fx::ratio(z, 100));
            let y0 = g.sub(Fx::ratio(60, 100));
            Solid::round(
                Fx::ratio(x, 100),
                Fx::ratio(z, 100),
                y0,
                g.add(Fx::ratio(h, 100)),
                Fx::ratio(r, 100),
                Fx::ratio(r * crown, 10000),
                Material::Rock,
            )
        })
        .collect()
}

/// **The plunge pool**: what the fall has dug out of the lake's bed at the
/// climb's foot, `(x, z, radius, height)` in map centimetres, the heights
/// down. Two bays, west and east of the pillar's foot at (3.5, 552), running
/// out into the deep water north of `z` 561: the climb's hung stones, 12 to
/// 22 m up, stood over a metre of water or less, and a fall off one killed.
/// Over [`crate::tuning`]'s swimming depth a fall is free.
///
/// The bed is 1.8 to 3 m down in both bays. The apron ([`APRON`]) and the
/// jumping places south of `z` 547 are within a hand of where they were, and
/// the bank between is walkable all along, for it is a swimmer's way out.
/// Fitted to those rather than drawn (2026-12-23), and held to them by
/// `tests/underfall_plunge.rs`.
pub const PLUNGE: [(i32, i32, i32, i32); 15] = [
    (-1429, 54406, 378, -178),
    (-1312, 54718, 258, -92),
    (-1518, 55088, 600, -121),
    (-845, 55373, 702, -103),
    (-962, 55235, 567, -95),
    (-195, 55271, 590, -255),
    (-861, 55970, 555, -12),
    (554, 55698, 616, -94),
    (593, 55207, 513, -207),
    (1013, 55112, 364, -60),
    (1244, 55337, 650, -146),
    (1867, 55333, 713, -65),
    (922, 55844, 626, -36),
    (-196, 55859, 566, -110),
    // Past the waist round the flared stone at (12.7, 547.2), so that a body
    // pressed against it from the pool is hoisted onto it.
    (1290, 55000, 330, -22),
];

/// **The mounds of the land**: the hill's, the rubble's, the crossing's, the
/// west way's, then the plunge pool's.
pub fn mounds() -> Vec<Mound> {
    let mut out = hill();
    out.extend(RUBBLE.iter().map(|&(x, z, r, h)| mound(x, z, r, h)));
    out.extend(CROSSING.iter().map(|&(x, z, r, h)| mound(x, z, r, h)));
    out.extend(
        WEST_WAY_MOUNDS
            .iter()
            .map(|&(x, z, r, h)| mound(x, z, r, h)),
    );
    out.extend(PLUNGE.iter().map(|&(x, z, r, h)| mound(x, z, r, h)));
    out
}

/// **The hill's plateau**: a way with a short middle and a half-width of 54 m
/// at the hill's height over the lake; the ground is held up flat to it and
/// falls away at 45 degrees into the shallows. (`Way::path` is the one kind
/// of way that holds the ground up; its dirt is a patch under the den's
/// porch.)
fn plateau() -> Way {
    let (x, z) = HILL;
    Way {
        points: vec![
            at(x + 2600, z + 500, super::spray::HILL_FLOOR, 5400),
            at(x + 2600, z + 3000, super::spray::HILL_FLOOR, 5400),
        ],
        path: true,
        water: None,
    }
}

/// **The west bank where the hill stood** (round 12): the old hill's plateau, kept when the hill
/// moved (`HILL_WAS`). Round 11's west way carries the bank on over the shallows at `z` 300 to 330
/// and was dry there only because that plateau held the ground up; without it the way is wading.
/// The same stadium as [`plateau`] was: flat at the hill's floor, 54 m of half-width.
fn bank() -> Way {
    let (x, z) = HILL_WAS;
    Way {
        points: vec![
            at(x + 2600, z + 500, super::spray::HILL_FLOOR, 5400),
            at(x + 2600, z + 3000, super::spray::HILL_FLOOR, 5400),
        ],
        path: true,
        water: None,
    }
}

/// One slumped bank of the pool ([`land`]): a trodden-kind way, from the
/// lip down onto the floor, as (x, z, floor, half-width) in centimetres.
fn slump(points: &[(i32, i32, i32, i32)]) -> Way {
    Way {
        points: points.iter().map(|&(x, z, y, h)| at(x, z, y, h)).collect(),
        path: true,
        water: None,
    }
}

/// The ground's height on the land alone, in whole metres.
fn ground(land: &Land, x: i32, z: i32) -> i32 {
    land.height(m(x), m(z)).raw() >> 16
}

/// **Everything standing on the land** apart from the Lip itself (the
/// place's own table): the way down with its walls, the Shelf and
/// its stems, the great fall, and the boulders that mark the basin's rim.
pub fn extras(land: &Land) -> Vec<Solid> {
    parts(land).0
}

/// [`extras`], and which of them the renderer does not draw as boxes: the
/// lid's collision (every box but its last, the lid beyond the rent, which
/// the renderer draws the whole lid from, `game::forms`).
pub fn parts(land: &Land) -> (Vec<Solid>, std::ops::Range<usize>) {
    // **The way down is rock** ([`super::ledge`]): the landing, the footing
    // along the face and the three terraces under them, each tiled to its
    // outline. The renderer draws each from the outline as one
    // mesh, hung from the broadest of its slices (its carrier, which stays in
    // view; the others, `rest`, go with the hidden range below).
    let (carriers, rest) = super::ledge::pieces();
    let mut out = carriers;
    out.extend(walls());
    let first = out.len();
    // The Lip's block and the tiles of its broken edge, then the lid: all
    // of it drawn as meshes from the boxes after it, not as boxes.
    out.extend(rest);
    out.extend(super::lip::pieces());
    out.extend(lid());
    let unseen = first..out.len() - 1;
    // The stems it stands on: no two alike in girth, in how far they flare
    // to the lid (percent of the foot's radius at the top), or in how they
    // are spaced; one stands much nearer than the rest, out on the lake's
    // shoulder, so the others are seen to be far.
    for (x, z, r, flare) in STEMS {
        out.push(Solid {
            min: V3::new(m(x - r), m(-5), m(z - r)),
            max: V3::new(m(x + r), m(SHELF_UNDER), m(z + r)),
            material: Material::Rock,
            shape: Shape::Round {
                bottom: m(r),
                top: m(r * flare / 100),
                hollow: Fx::ZERO,
            },
        });
    }
    // The great fall and the small one: a column of water off the tip of
    // each notch in the rent (a stand-in: the renderer draws a falling
    // river), a couple of metres past it.
    for (f, depth) in super::rent::FALLS.iter().zip([12, 6]) {
        out.push(boxm(
            [f.x[0], 0, f.tip + 2],
            [f.x[1], SHELF_TOP, f.tip + 2 + depth],
            Material::Water,
        ));
    }
    // **The spill**: the channel a small fall will run down, 6 m wide, cut
    // in the Lip's own face at the foot of the way (x 44..50), 45 m into the
    // plain: a rib of wet rock for now, an outline that leans back as it rises
    // (`super::crag`). Not `Material::Water`: the renderer
    // draws every water box as a fall off the lid's edge
    // (`game::forms::MOUTHS`); the Picture lead draws this one's water.
    out.extend(super::crag::slices(&super::crag::CRAGS[1]));
    out.extend(rubble_stones(land));
    out.extend(shore(land));
    out.extend(carcass(land));
    // What grows and lies on the ground: the trunks, boulders and big logs
    // a body collides with ([`super::growth`]).
    out.extend(super::growth::solids());
    // Boulders on the basin's rim: fallen matter, and the map's extent.
    for (x, z) in [(-1100, -320), (1100, -320), (-1100, 1500), (1100, 1500)] {
        let h = ground(land, x, z);
        out.push(boxm(
            [x - 8, h - 4, z - 8],
            [x + 8, h + 9, z + 8],
            Material::Rock,
        ));
    }
    (out, unseen)
}

/// **The five great trunks**: (x, z), the radius at the foot, and the radius
/// at the roof as a percent of it. The shaft of each is one tapering column
/// from the lake's bed to the roof's underside; the first, the one a player
/// sees, has its shape in [`super::root`].
pub const STEMS: [(i32, i32, i32, i32); 5] = [
    (307, 295, 76, 52),
    (-780, 1040, 38, 85),
    (690, 1180, 82, 55),
    (230, 1300, 46, 70),
    (-340, 1210, 64, 48),
];

/// A row of the lid: `z` from and to, and `x` spans, in cm.
type Row = (i32, i32, Vec<(i32, i32)>);

/// **The Shelf: a lid of land**, its underside [`SHELF_UNDER`] over the lake
/// and its top [`ROOF_TOP`], under the grass, from a ragged near rim ([`super::rent::FRONT`])
/// to [`SHELF_END_Z`], cut away over the rent's outline. Boxes that tile what
/// the outline leaves, to within [`SLICE`] metres: a row of columns over the
/// Lip's face, slices across the rent's own reach (each leaves the rent's
/// spans between its boxes), and the lid beyond.
pub fn lid() -> Vec<Solid> {
    let mut out = lid_boxes();
    // All but the last, which the renderer knows by where it ends
    // (`game::forms`, the lid's carrier).
    let last = out.len() - 1;
    super::roof::lap(&mut out[..last]);
    out
}

/// [`lid`] before its boxes are lapped over each other ([`super::roof::lap`]).
pub(super) fn lid_boxes() -> Vec<Solid> {
    use super::rent::{self, Z_FAR, Z_NEAR};
    let mut out = Vec::new();
    let b = |x0: i32, x1: i32, z0: i32, z1: i32| {
        boxm([x0, SHELF_UNDER, z0], [x1, ROOF_TOP, z1], Material::Rock)
    };
    // The near rim: columns between the rim's points, each as deep as the
    // rim is at its furthest in the column and no more than `SLICE` out of
    // true.
    for w in rent::FRONT.windows(2) {
        let ((x0, z0), (x1, z1)) = (w[0], w[1]);
        let cols = ((z1 - z0).abs() + SLICE - 2) / (SLICE - 1);
        let cols = cols.max(1);
        for c in 0..cols {
            let (xa, xb) = (x0 + (x1 - x0) * c / cols, x0 + (x1 - x0) * (c + 1) / cols);
            let rim = rent::front_z(xa).max(rent::front_z(xb));
            out.push(b(xa, xb, rim, Z_NEAR));
        }
    }
    // The rent's reach: a slice at a time, the lid on either side of what the
    // outline leaves open, a slice that is the same as the last joined to it.
    //
    // **The lid's outer sides are boxes of their own**, out from
    // `LID_INNER` and in chunks, so that the middle of each is over the land
    // its chunk is over. Whether a box hangs is asked of the land under its
    // *middle* (`Terrain::hangs`), and the middle of a slice 1500 m across
    // is on the mountainside, 190 m up: the lid over the shore (`x
    // -1500..-10`, `z 110..115`, and every slice round the rent) was read as
    // a mass standing on the mountain, not a roof, so a thing put down
    // anywhere on the lake's shore under it, even from under the lid, was set
    // on its top at y 190 (`tests/underfall.rs`,
    // `what_is_under_the_lid_is_the_shore_from_under_it`; the Meadow's herd
    // at (-243, 545) stands in the lake's shallows). The slices round the
    // rent run only as far as `LID_INNER`, where the middle of each is over
    // the lake's land, and the chunks beyond it are 60 m wide as far as the
    // shallows reach (`x` +-420), where the land climbs to the mountain.
    for side in [-1, 1] {
        let xs = [LID_INNER, 240, 300, 360, 420, SHELF_HALF];
        let zs = [Z_NEAR, 230, 350, 470, Z_FAR];
        for xw in xs.windows(2) {
            for zw in zs.windows(2) {
                let (x0, x1) = (xw[0] * side, xw[1] * side);
                out.push(b(x0.min(x1), x0.max(x1), zw[0], zw[1]));
            }
        }
    }
    // Rows in centimetres: the lid between `from` and `to` on either side of
    // what is open, a row that leaves the same boxes as the last joined to it.
    let tile = |out: &mut Vec<Solid>, from: i32, to: i32, rows: Vec<Row>| {
        let mut run: Option<Row> = None;
        let mut flush = |run: Option<Row>| {
            if let Some((z0, z1, lid)) = run {
                for (a, c) in lid {
                    out.push(Solid::cm(
                        [a, SHELF_UNDER * 100, z0],
                        [c, ROOF_TOP * 100, z1],
                        Material::Rock,
                    ));
                }
            }
        };
        for (z0, z1, open) in rows {
            let lid = super::roof::less(from, to, open);
            match run {
                Some((first, _, ref prev)) if *prev == lid => run = Some((first, z1, lid)),
                _ => {
                    flush(run.take());
                    run = Some((z0, z1, lid));
                }
            }
        }
        flush(run.take());
    };
    let open_at = |z_cm: i32| {
        let s = rent::spans(z_cm / 100);
        s.x[..s.n]
            .iter()
            .map(|&(a, c)| (a * 100, c * 100))
            .collect::<Vec<_>>()
    };
    let (wx0, wx1) = (rent::TORN_X.0 * 100, rent::TORN_X.1 * 100);
    let mut rows = Vec::new();
    let mut z = Z_NEAR;
    while z < Z_FAR {
        let z1 = (z + SLICE).min(Z_FAR);
        let mut open = open_at((z + (z1 - z) / 2) * 100);
        // Round the fall's hole the torn rows below have the ground.
        if z >= rent::TORN_Z {
            open.push((wx0, wx1));
        }
        rows.push((z * 100, z1 * 100, open));
        z = z1;
    }
    tile(&mut out, -LID_INNER * 100, LID_INNER * 100, rows);
    // **The torn rim of the fall's hole**, cut finely to its own line: the
    // lid outside both the rent and the hole (the rent's part of the rows is
    // `super::roof::infill`'s).
    let rows = rent::torn_rows()
        .into_iter()
        .map(|(z0, z1, mut holes)| {
            holes.extend(rent::rent_of_row(z0 + (z1 - z0) / 2, &holes));
            (z0, z1, holes)
        })
        .collect();
    tile(&mut out, wx0, wx1, rows);
    // Beyond the rent, to the lid's end, where the falls leave.
    out.push(b(-SHELF_HALF, SHELF_HALF, Z_FAR, SHELF_END_Z));
    out
}

/// **Where to stand and watch the herd from cover** (`docs/world/lip/
/// lake-edge-needs.md` 4): the bank's boulders, leaning slabs, reed beds and
/// driftwood, 26-37 m from the herd's home ([`super::HERD_HOME`]) and out of
/// its room. All of it is [`super::cover::PROPS`], one table that the
/// collision here and the drawing (`game::arenas`) both read; the places to
/// stand are [`super::cover::SPOTS`].
pub fn shore(land: &Land) -> Vec<Solid> {
    super::cover::solids(land)
}

/// **The first thing the world gives away** (Q4): a wader's old kill at the
/// foot of the way down, bleached ribs in a row on the plain, by where
/// the trail of prints ([`super::signs`]) starts. It is seen from the third terrace
/// and the plain before the herd is seen near, and the prints lead from it to the
/// water. Solid, as everything that looks solid is (L9).
pub fn carcass(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    let (x0, z0) = (8, 78);
    let h = ground(land, x0, z0);
    // The spine, low and long, and six ribs standing off it.
    out.push(boxm(
        [x0, h - 1, z0],
        [x0 + 6, h + 1, z0 + 1],
        Material::Sand,
    ));
    for k in 0..6 {
        let x = x0 + k;
        out.push(Solid::cm(
            [x * 100, (h - 1) * 100, (z0 + 1) * 100],
            [x * 100 + 30, (h + 2) * 100, (z0 + 1) * 100 + 40],
            Material::Sand,
        ));
    }
    out
}
