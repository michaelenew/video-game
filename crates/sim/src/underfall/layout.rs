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
//! - [`ledges`]: the way down, a landing and three ledges that leave the Lip's
//!   face, turn east and fold back under it.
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
use crate::valley::land::{Land, Point, Way, at};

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
/// The lid's top: 55 m of rock over its underside.
pub const SHELF_TOP: i32 = SHELF_UNDER + 55;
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

/// How far a ledge's apron reaches past its sides, and how far under the
/// ledge below it lies.
const APRON_OUT: i32 = 6;
const APRON_UNDER: i32 = 1;
const APRON_THICK: i32 = 2;

/// **The pillars of the way down**, after the landing: `(x, z, wide)` of each
/// one's centre in metres. **The way folds back** (Q6): the first (1) runs
/// straight out from the landing, a hairpin east and further out (2, 20 m
/// across) turns it, and the third comes *back* toward the Lip -- the face 24 m
/// behind it and the rim in sight above -- over the plain where the carcass lies. Every step is
/// a 4 m gap (a plain hop for every mover). The turn is 16 m across so that
/// the fighter and the camera behind them stand away from the column of the
/// ledge they have just left (a 4 m gap to a wall that high cuts the camera,
/// L3/L4).
const PILLARS: [(i32, i32, i32); 3] =
    [(12, FACE + 24, 12), (24, FACE + 36, 20), (36, FACE + 24, 8)];

/// **The way down**: the landing, then three pillars, stepping stones leaving
/// the Lip's face, out, across the turn and back ([`PILLARS`]), from `y = 36`
/// -- a nine-metre drop off the Lip, free to fall -- to `y = 9`, eight metres
/// over the plain.
///
/// Sized from `docs/world/lip/movers.md`: each step is a 9 m drop (a 6 m rise
/// is climbed by every mover) and a 4 m gap (a plain hop for every mover: the
/// full held jump is 4.0 m at worst), ledges 8 m across, one landing 56 x 16 m
/// at the top. (The 12 m drop beside a wall to slide went with the other nine
/// ledges: nothing here costs a fall but a miss.)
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
    for &(x, z, wide) in PILLARS.iter() {
        // Every step is 9 m, the most that costs nothing to fall: the
        // spur is *not climbed* back, because the best jump (Dual mage,
        // 6.0 m) and a catch (2.3 m) reach 8.3 m (`tests/underfall.rs`).
        y -= 9;
        out.push(Ledge {
            x,
            y,
            z,
            wide,
            deep: 8,
            walled: false,
        });
    }
    out
}

/// **The catch aprons, as footprints**: under the gap between each ledge and the next, a
/// slab wider than both, its top a metre under the lower ledge's -- so a
/// missed step (into the gap, or off a side) lands on stone, a drop of ten
/// metres at a step (25 damage of 1000),
/// not on the plain thirty metres down (fall damage is free to 9 m, 25 a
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
            // A slab never roofs a ledge: where the way folds back under its
            // own hairpin, the apron stops a metre short of the ledge it
            // would have covered (that ledge has an apron of its own).
            let (mut lo, mut hi) = (lo, hi);
            for c in l.iter().filter(|c| c.y < top && c.y != a.y && c.y != b.y) {
                let across = c.z - c.deep / 2 < far && c.z + c.deep / 2 > near;
                if across && c.x - c.wide / 2 < hi && c.x + c.wide / 2 > lo {
                    if c.x > (lo + hi) / 2 {
                        hi = c.x - c.wide / 2 - 1;
                    } else {
                        lo = c.x + c.wide / 2 + 1;
                    }
                }
            }
            boxm(
                [lo, top - APRON_THICK, near],
                [hi, top, far],
                Material::Stone,
            )
        })
        .collect()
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
/// wall-jumps. A creature has no wall jump and the ledges are 4 m apart
/// across a void, so by design none comes down the spur to the landing or
/// climbs the chimney -- unverified until the ledge hunter exists.
fn walls() -> Vec<Solid> {
    vec![
        // The chimney: this wall and the face are 4 m apart, 12 m broad, and
        // it stands 3 m over the Lip, so a wall-jump up it ends on a catch.
        boxm(
            [CHIMNEY.0, LIP_Y - 15, FACE + CHIMNEY_GAP],
            [CHIMNEY.1, LIP_Y + 3, FACE + CHIMNEY_GAP + 2],
            Material::Rock,
        ),
    ]
}

/// **The land**: the headwall's foot and the shore plain, the lake (shallows
/// and the deep pool) and the far plain under the Shelf. Everywhere else is
/// mountainside to the land's own ceiling. (The Lip is a block of rock on top
/// of the land: land is the lowest of what is near it, so it cannot hold a
/// ledge 45 m over its neighbour.)
pub fn land() -> Land {
    let way = |points: Vec<Point>, water: Option<i32>| Way {
        points,
        path: false,
        water,
    };
    Land::new(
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
    parts(land).0
}

/// [`extras`], and which of them the renderer does not draw as boxes: the
/// lid's collision (every box but its last, the lid beyond the rent, which
/// the renderer draws the whole lid from, `game::forms`).
pub fn parts(land: &Land) -> (Vec<Solid>, std::ops::Range<usize>) {
    // **The way down is rock** ([`super::ledge`]): the landing, the three
    // pillars, the shelves along the face and the aprons under the gaps, each
    // tiled to its outline. The renderer draws each from the outline as one
    // mesh, hung from the last of its slices (its carrier, which stays in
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
    for (x, z, r, flare) in [
        (-250, 640, 95, 42),
        (-780, 1040, 38, 85),
        (690, 1180, 82, 55),
        (230, 1300, 46, 70),
        (-340, 1210, 64, 48),
    ] {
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
    // plain: a rib of wet rock for now. Not `Material::Water`: the renderer
    // draws every water box as a fall off the lid's edge
    // (`game::forms::MOUTHS`); the Picture lead draws this one's water.
    out.push(boxm([44, -1, FACE], [50, LIP_Y, FACE + 2], Material::Rock));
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
    (out, unseen)
}

/// **The Shelf: a lid of land**, its underside [`SHELF_UNDER`] over the lake
/// and its top [`SHELF_TOP`], from a ragged near rim ([`super::rent::FRONT`])
/// to [`SHELF_END_Z`], cut away over the rent's outline. Boxes that tile what
/// the outline leaves, to within [`SLICE`] metres: a row of columns over the
/// Lip's face, slices across the rent's own reach (each leaves the rent's
/// spans between its boxes), and the lid beyond.
pub fn lid() -> Vec<Solid> {
    use super::rent::{self, Z_FAR, Z_NEAR};
    let mut out = Vec::new();
    let b = |x0: i32, x1: i32, z0: i32, z1: i32| {
        boxm([x0, SHELF_UNDER, z0], [x1, SHELF_TOP, z1], Material::Rock)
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
    let mut run: Option<(i32, i32, rent::Spans)> = None;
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
    let flush = |out: &mut Vec<Solid>, run: Option<(i32, i32, rent::Spans)>| {
        if let Some((z0, z1, s)) = run {
            let mut from = -LID_INNER;
            for &(a, c) in &s.x[..s.n] {
                out.push(b(from, a, z0, z1));
                from = c;
            }
            out.push(b(from, LID_INNER, z0, z1));
        }
    };
    let mut z = Z_NEAR;
    while z < Z_FAR {
        let z1 = (z + SLICE).min(Z_FAR);
        let s = rent::spans(z + (z1 - z) / 2);
        let same = |r: &rent::Spans| r.n == s.n && r.x[..r.n] == s.x[..s.n];
        match run {
            Some((z0, _, ref r)) if same(r) => run = Some((z0, z1, s)),
            _ => {
                flush(&mut out, run.take());
                run = Some((z, z1, s));
            }
        }
        z = z1;
    }
    flush(&mut out, run.take());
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
/// the trail of prints ([`super::signs`]) starts. It is seen from the hairpin
/// above and before the herd is seen near, and the prints lead from it to the
/// water. Solid, as everything that looks solid is (L9).
pub fn carcass(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    let (x0, z0) = (52, 70);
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
