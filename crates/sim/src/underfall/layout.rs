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
//! - The Lip: a block of the rim, 260 m by 95 m, its top 120 m over the lake
//!   (its boxes are the place's own table, `super::ARENA`).
//! - [`ledges`]: the way down, a spur of twelve ledges that leaves the Lip's
//!   face and runs out across the slope toward the lake.
//! - [`land`]: the plain at the foot, the lake (shallows round a deep pool)
//!   and the mountainside everywhere else.
//! - The Shelf: a lid of rock 230 m over the lake from 60 m out (over the
//!   Lip's face), 55 m thick, with a rent in it (decision 0006, variant R2).

use crate::arena::{Material, Shape, Solid};
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::{Land, Point, Way, at};

/// The Lip's floor, in metres over the lake.
pub const LIP_Y: i32 = 120;
/// The Lip's front face, in `z`: the rail the way down starts at.
pub const FACE: i32 = 25;
/// Where the Shelf's underside is, and where its edge is (out from the Lip).
pub const SHELF_UNDER: i32 = 230;
/// The lid's top: 55 m of rock over its underside.
pub const SHELF_TOP: i32 = 285;
/// Where the lid starts, in `z`: just past the Lip's face.
pub const SHELF_EDGE_Z: i32 = 60;
/// The far end of the lid, in `z`, and its half-width in `x`.
pub const SHELF_END_Z: i32 = 2300;
pub const SHELF_HALF: i32 = 1500;
/// **The rent** (R2, `docs/world/lip/rent/numbers.md`): the lid is cut away
/// over `x -120..120`, `z 110..420`, and the sky shows through. The great
/// fall pours off its far edge.
pub const RENT: ([i32; 2], [i32; 2]) = ([-120, 120], [110, 420]);

/// **One ledge of the way down**: centre of its top, in metres, and its
/// width (along `x`) and depth (along `z`).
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

/// How far a ledge's apron reaches past its sides, and how far under the
/// ledge below it lies.
const APRON_OUT: i32 = 6;
const APRON_UNDER: i32 = 1;
const APRON_THICK: i32 = 2;

/// Which ledge of the spur is reached by the 12 m drop beside a wall. It is
/// on the first leg, which runs straight out, so the slide wall runs along
/// the drop.
pub const STEP_WALLED: usize = 3;

/// **The pillars of the way down**, after the landing: `(x, z, wide)` of each
/// one's centre in metres. **The way folds back** (Q6, `docs/design/plans/
/// world-engagement.md`): leg A runs out over the slope (1-5), a hairpin
/// east (6, 16 m across) turns it round, leg B (7-8) comes *back* toward the
/// Lip -- the face 48 m behind it, and the rail you started on 80 m over your
/// head, in sight the whole way -- and a second turn east (9, 16 m across)
/// sends leg C (10-11) out again toward the lake, leaning east toward the
/// small fall's noise (`x` 50-58). Every step is a 4 m gap (a plain hop for
/// every mover). The two turns are 16 m across so that the fighter and the
/// camera behind them stand away from the 9 m column of the ledge they have
/// just left (a 4 m gap to a wall that high cuts the camera, L3/L4).
const PILLARS: [(i32, i32, i32); 11] = [
    (6, FACE + 24, 8),
    (10, FACE + 36, 8),
    (14, FACE + 48, 8),
    (16, FACE + 60, 8),
    (16, FACE + 72, 8),
    (32, FACE + 72, 16),
    (34, FACE + 60, 8),
    (34, FACE + 48, 8),
    (50, FACE + 48, 16),
    (50, FACE + 60, 8),
    (50, FACE + 72, 8),
];

/// **The way down**: the landing, then eleven pillars, a spur of stepping
/// stones leaving the Lip's face, running *outward* across the slope (a face
/// that fell straight down would hide every ledge under its own edge), turning
/// back under the Lip at the hairpin ([`PILLARS`]) and out again, from `y =
/// 111` -- a nine-metre drop off the Lip, free to fall -- to `y = 9`.
///
/// Sized from `docs/world/lip/movers.md`: each step is a 9 m drop (a 6 m rise
/// is climbed by every mover) and a 4 m gap (a plain hop for every mover: the
/// full held jump is 4.0 m at worst), ledges 8 m across, one landing 56 x 16 m
/// at the top, and one 12 m drop beside a wall to slide (free fall is 9 m).
pub fn ledges() -> Vec<Ledge> {
    let mut out = Vec::new();
    // The landing: 56 m across, hard under the face, 9 m below the Lip, with
    // the chimney at its west end.
    out.push(Ledge {
        x: -16,
        y: 111,
        z: FACE + 8,
        wide: 56,
        deep: 16,
        walled: true,
    });
    let mut y = 111;
    for (i, &(x, z, wide)) in PILLARS.iter().enumerate() {
        let k = i + 1;
        // A 12 m drop at the third, and a wall to slide beside it. Every
        // other step is 9 m, the most that costs nothing to fall: the
        // spur is *not climbed* back, because the best jump (Dual mage,
        // 6.0 m) and a catch (2.3 m) reach 8.3 m, and a 6 m step was
        // climbed by every mover (`tests/underfall.rs`).
        y -= if k == STEP_WALLED { 12 } else { 9 };
        out.push(Ledge {
            x,
            y,
            z,
            wide,
            deep: 8,
            walled: k == STEP_WALLED,
        });
    }
    out
}

/// **The catch aprons**: under the gap between each ledge and the next, a
/// slab wider than both, its top a metre under the lower ledge's -- so a
/// missed step (into the gap, or off a side) lands on stone, a drop of ten
/// metres at the usual step (25 damage of 1000) and 13 at the 12 m drop (100),
/// not on the plain a hundred metres down (fall damage is free to 9 m, 25 a
/// metre after, deadly at 49). Asserted by `falls_cost_what_the_comments_say`.
pub fn aprons(l: &[Ledge]) -> Vec<Solid> {
    l.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let lo = (a.x - a.wide / 2).min(b.x - b.wide / 2) - APRON_OUT;
            let hi = (a.x + a.wide / 2).max(b.x + b.wide / 2) + APRON_OUT;
            let top = b.y - APRON_UNDER;
            let near = (a.z - a.deep / 2).min(b.z - b.deep / 2);
            let far = (a.z + a.deep / 2).max(b.z + b.deep / 2);
            boxm(
                [lo, top - APRON_THICK, near],
                [hi, top, far],
                Material::Stone,
            )
        })
        .collect()
}

/// The x of the chimney's two ends: the wall stands over the landing's west
/// end, 4 m off the face.
pub const CHIMNEY: (i32, i32) = (-44, -32);
/// How far the chimney's wall stands off the Lip's face.
pub const CHIMNEY_GAP: i32 = 4;

/// The walls of the way down: the chimney that is the way back up (the face
/// is one side of it), the slide beside the 12 m drop, and the footing along
/// the rest of the face.
///
/// **Why only the chimney leads back up, and a hunter cannot take it**: the
/// Lip's face is 9 m over the landing and everything under it; the tallest
/// full jump is 6.0 m (Dual mage) and a catch adds 2.3, so no jump from a
/// ledge reaches the Lip, and one face alone is never wall-jumped (the same
/// wall needs a metre of drop between kicks, `wall_jump_drop`). The chimney is
/// two faces 4 m apart, which are climbed kick by kick -- by a player, who
/// wall-jumps. A creature has no wall jump and the ledges are 4 m apart
/// across a void, so by design none comes down the spur to the landing or
/// climbs the chimney -- unverified until the ledge hunter exists.
fn walls(l: &[Ledge]) -> Vec<Solid> {
    let (before, after) = (l[STEP_WALLED - 1], l[STEP_WALLED]);
    let east = before.x.max(after.x) + 4;
    let mut out = vec![
        // The chimney: this wall and the face are 4 m apart, 12 m broad, and
        // it stands 3 m over the Lip, so a wall-jump up it ends on a catch.
        boxm(
            [CHIMNEY.0, 105, FACE + CHIMNEY_GAP],
            [CHIMNEY.1, LIP_Y + 3, FACE + CHIMNEY_GAP + 2],
            Material::Rock,
        ),
        // The slide: 2 m thick, 16 m long, running along the 12 m drop's
        // east side, flush with the ledges' edges.
        boxm(
            [east, after.y - 2, before.z.min(after.z) - 4],
            [east + 2, before.y + 4, before.z.max(after.z) + 4],
            Material::Rock,
        ),
    ];
    // The footing: the landing's level, four metres deep, along the rest of
    // the face -- a step off the Lip's front anywhere else lands on it (nine
    // metres, free) and not on the plain 111 m down.
    let landing = l[0];
    out.push(boxm(
        [-130, 107, FACE],
        [landing.x - landing.wide / 2, 111, FACE + 4],
        Material::Stone,
    ));
    out.push(boxm(
        [landing.x + landing.wide / 2, 107, FACE],
        [130, 111, FACE + 4],
        Material::Stone,
    ));
    out
}

/// **The land**: the headwall's foot and the shore plain, the lake (shallows
/// and the deep pool) and the far plain under the Shelf. Everywhere else is
/// mountainside to the land's own ceiling. (The Lip is a block of rock on top
/// of the land: land is the lowest of what is near it, so it cannot hold a
/// ledge 120 m over its neighbour.)
pub fn land() -> Land {
    let way = |points: Vec<Point>, water: Option<i32>| Way {
        points,
        path: false,
        water,
    };
    Land::new(
        &[
            // The foot of the headwall and the shore plain, widening toward
            // the lake.
            way(
                vec![
                    at(0, 2500, 100, 3000),
                    at(0, 10000, 100, 8000),
                    at(0, 30000, 100, 14000),
                    at(0, 36000, 100, 20000),
                ],
                None,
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
            // The far plain under the Shelf.
            way(
                vec![
                    at(-30000, 100000, 200, 34000),
                    at(30000, 100000, 200, 34000),
                ],
                None,
            ),
        ],
        Vec::new(),
    )
}

/// The ground's height on the land alone, in whole metres.
fn ground(land: &Land, x: i32, z: i32) -> i32 {
    land.height(m(x), m(z)).raw() >> 16
}

/// **Everything standing on the land** apart from the Lip itself (the
/// place's own table): the way down with its walls and aprons, the Shelf and
/// its stems, the great fall, and the boulders that mark the basin's rim.
pub fn extras(land: &Land) -> Vec<Solid> {
    let l = ledges();
    let mut out = Vec::new();
    // Each ledge stands on a column of its own, to the ground.
    for s in &l {
        out.push(boxm(
            [s.x - s.wide / 2, -2, s.z - s.deep / 2],
            [s.x + s.wide / 2, s.y, s.z + s.deep / 2],
            Material::Sand,
        ));
    }
    out.extend(aprons(&l));
    out.extend(walls(&l));
    // The Shelf: a lid of land, its underside 230 m over the lake, in pieces
    // round the rent (open sky): the strip over the Lip's face, the two
    // sides, and the lid beyond.
    let (rx, rz) = RENT;
    let lid = |lo: [i32; 2], hi: [i32; 2]| {
        boxm(
            [lo[0], SHELF_UNDER, lo[1]],
            [hi[0], SHELF_TOP, hi[1]],
            Material::Rock,
        )
    };
    out.push(lid([-SHELF_HALF, SHELF_EDGE_Z], [SHELF_HALF, rz[0]]));
    out.push(lid([-SHELF_HALF, rz[0]], [rx[0], rz[1]]));
    out.push(lid([rx[1], rz[0]], [SHELF_HALF, rz[1]]));
    out.push(lid([-SHELF_HALF, rz[1]], [SHELF_HALF, SHELF_END_Z]));
    // The stems it stands on.
    for (x, z, r) in [
        (-700, 1000, 60),
        (650, 1100, 55),
        (150, 1350, 70),
        (-300, 1280, 50),
    ] {
        out.push(Solid {
            min: V3::new(m(x - r), m(-5), m(z - r)),
            max: V3::new(m(x + r), m(SHELF_UNDER), m(z + r)),
            material: Material::Rock,
            shape: Shape::Round {
                bottom: m(r),
                top: m(r * 3 / 5),
                hollow: Fx::ZERO,
            },
        });
    }
    // The great fall: a column of water off the rent's far edge into the
    // lake (a stand-in: the renderer will draw a falling river), and a
    // smaller one beside it off the same edge.
    out.push(boxm(
        [-18, 0, rz[1] + 2],
        [18, SHELF_TOP, rz[1] + 14],
        Material::Water,
    ));
    out.push(boxm(
        [50, 0, rz[1] + 2],
        [58, SHELF_TOP, rz[1] + 8],
        Material::Water,
    ));
    out.extend(shore(land));
    out.extend(carcass(land));
    // Boulders on the basin's rim: fallen matter, and the map's extent.
    for (x, z) in [(-1100, -320), (1100, -320), (-1100, 1500), (1100, 1500)] {
        let h = ground(land, x, z);
        out.push(boxm(
            [x - 8, h - 4, z - 8],
            [x + 8, h + 9, z + 8],
            Material::Rock,
        ));
    }
    out
}

/// **Where to stand and watch the herd from cover** (`docs/world/lip/
/// lake-edge-needs.md` 4): two outcrops of bare rock and a stand of reeds on
/// the dry bank, 30-36 m from the herd's home ([`super::HERD_HOME`]) and a
/// dozen metres behind its nearest shallows (the herd wades `x` +-24,
/// `z` 332-372, so none of it stands in its room). Each is taller than a
/// fighter's chest (2.2 m rock, 2.6 m reed), so a fighter behind one is out
/// of the herd's sight and sees it over nothing; the reeds are separate stalks
/// with gaps a body walks through, so it is cover and not a wall (L13: a
/// wall with room round both ends is a step dressed as a barrier -- here
/// nothing pretends to bar a way).
pub fn shore(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    let on = |x0: i32, x1: i32, z0: i32, z1: i32, tall: i32, material: Material| {
        let h = ground(land, (x0 + x1) / 2, (z0 + z1) / 2);
        boxm([x0, h - 2, z0], [x1, h + tall, z1], material)
    };
    // Two outcrops: one just west of the herd's middle line, one east.
    out.push(on(-9, -2, 321, 327, 2, Material::Rock));
    out.push(on(11, 19, 318, 323, 2, Material::Rock));
    // The reeds, west: clumps of stalks 1.2 m wide with 2 m between.
    for k in 0..5 {
        let x = -28 + k * 3;
        out.push(on(x, x + 1, 324, 326, 3, Material::Grass));
    }
    out
}

/// **The first thing the world gives away** (Q4): a wader's old kill at the
/// foot of the way down, bleached ribs in a row on the plain, east of where
/// the trail of prints ([`super::signs`]) starts. It is seen from the hairpin
/// above and before the herd is seen near, and the prints lead from it to the
/// water. Solid, as everything that looks solid is (L9).
pub fn carcass(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    let (x0, z0) = (58, 112);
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
