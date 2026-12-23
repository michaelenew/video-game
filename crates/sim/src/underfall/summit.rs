//! **The top of the climb** (round 14, `docs/world/top14/README.md`): where
//! the line up the fall comes out, on the lid by the fall's hole. The owner's
//! rule is that natural ground has a natural shape, so everything here is
//! rounded or turned rock (`Shape::Round`, `Shape::Turned`, drawn as worn
//! stone) and none of it is a box. Level data only; no message, item or
//! system.
//!
//! **The lid's top cannot be land**: the land is a height under each point of
//! the map, and under the lid that point is the cave's floor. The lid stays
//! the flat ground, and rock is put over it where the climber stands and
//! looks:
//!
//! - **The spur** ([`SPUR`]): six slabs of rock from the hole's western rim
//!   out over the hole, hooked at its end, stepping up a little to a narrow tip.
//!   The tip looks north over the whole pit: the lake, the climb and the
//!   great fall coming down under the far rim. It is the rim point, and it
//!   ends in the air.
//! - **The broken rim** ([`BROKEN`], [`RISE`]): tumbled rocks along the edge
//!   on the way there, and boulders rising away to the north-west.
//! - **The far thing** (the Shelf's, `crate::shelf::peak`): a leaning, two-horned mountain 360 m out to
//!   the west, seen ahead as the climber steps off the last stone. Nothing is
//!   built there.
//!
//! Joined into the plan by `super::plan` after the roof.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;

/// The lid's top, in centimetres (`layout::SHELF_TOP`, 190 m).
const TOP: i32 = 19000;

/// A slab of turned rock: middle `(x, z)`, its foot and top, half its length
/// along `yaw`, half its width across, `yaw` in thousandths of a turn from
/// `+x`. Centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub x: i32,
    pub z: i32,
    pub foot: i32,
    pub top: i32,
    pub half: i32,
    pub wide: i32,
    pub yaw: i32,
}

/// A boulder: middle `(x, z)`, its foot and top, its radius at each.
/// Centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Boulder {
    pub x: i32,
    pub z: i32,
    pub foot: i32,
    pub top: i32,
    pub low: i32,
    pub high: i32,
}

#[allow(clippy::too_many_arguments)]
const fn slab(x: i32, z: i32, foot: i32, top: i32, half: i32, wide: i32, yaw: i32) -> Slab {
    Slab {
        x,
        z,
        foot,
        top,
        half,
        wide,
        yaw,
    }
}

const fn rock(x: i32, z: i32, foot: i32, top: i32, low: i32, high: i32) -> Boulder {
    Boulder {
        x,
        z,
        foot,
        top,
        low,
        high,
    }
}

/// **The spur**, from its root on the lid's rim out to its tip over the hole:
/// narrower as it goes, each a little higher than the last (no step over
/// 40 cm, a walk).
pub const SPUR: [Slab; 6] = [
    slab(-3300, 54000, 18700, 19035, 260, 230, 0),
    slab(-2870, 53900, 18780, 19070, 260, 190, -40),
    slab(-2430, 53680, 18800, 19100, 260, 170, -90),
    slab(-2000, 53420, 18820, 19125, 260, 150, -60),
    slab(-1590, 53320, 18860, 19140, 230, 120, 20),
    slab(-1240, 53470, 18910, 19155, 220, 80, 140),
];

/// **The broken rim** on the way to the spur: tumbled rocks along the hole's
/// edge, no two the same size, each one walked round.
pub const BROKEN: [Boulder; 3] = [
    rock(-2680, 56500, 18850, 19120, 210, 140),
    rock(-2920, 55550, 18850, 19070, 250, 200),
    rock(-3140, 54800, 18850, 19210, 180, 80),
];

/// **The rising ground** to the north-west of where the climb comes out.
pub const RISE: [Boulder; 4] = [
    rock(-3150, 58150, TOP - 60, 19260, 340, 250),
    rock(-3750, 58000, TOP - 90, 19430, 480, 310),
    rock(-4600, 58550, TOP - 120, 19700, 720, 420),
    rock(-3900, 56150, TOP - 70, 19190, 280, 210),
];

/// **The mountain moved to `crate::shelf::peak`** (round 15) and is raised
/// from there. This copy is kept only until the drawing reads that one; then
/// it goes. What it is:
///
/// **The mountain**: a tall horn leaning south in eight worn courses, and a
/// short one north of it in four, with sky between their heads. About 360 m
/// west of where the climb comes out; it stands on the lid.
pub const PEAK: [Boulder; 12] = [
    rock(-38000, 54300, TOP - 100, 20090, 4800, 4100),
    rock(-38350, 53900, 19940, 21130, 4100, 3200),
    rock(-37900, 53300, 20980, 22170, 3000, 2700),
    rock(-38200, 52750, 22020, 23210, 2750, 2000),
    rock(-38000, 52050, 23060, 24250, 1950, 1700),
    rock(-38250, 51500, 24100, 25290, 1750, 1050),
    rock(-38100, 50900, 25140, 26330, 1100, 850),
    rock(-38200, 50400, 26180, 27370, 800, 150),
    rock(-37600, 60300, TOP - 100, 20090, 3500, 2700),
    rock(-37450, 60550, 19940, 21130, 2450, 2000),
    rock(-37700, 60850, 20980, 22170, 1900, 1100),
    rock(-37600, 61200, 22020, 23000, 1000, 150),
];

fn c(v: i32) -> Fx {
    crate::arena::cm(v)
}

/// A slab as a solid.
pub fn slab_solid(s: &Slab) -> Solid {
    Solid::turned(
        c(s.x),
        c(s.z),
        c(s.foot),
        c(s.top),
        c(s.half),
        c(s.wide),
        Fx::ratio(s.yaw, 1000),
        Material::Rock,
    )
}

/// A boulder as a solid.
pub fn boulder_solid(b: &Boulder) -> Solid {
    Solid::round(
        c(b.x),
        c(b.z),
        c(b.foot),
        c(b.top),
        c(b.low),
        c(b.high),
        Material::Rock,
    )
}

/// Every solid of the top, in map centimetres. **Not the mountain**: it is
/// the Shelf's now (`crate::shelf::peak`), raised from its own table.
pub fn solids() -> Vec<Solid> {
    let mut out: Vec<Solid> = SPUR.iter().map(slab_solid).collect();
    out.extend(BROKEN.iter().chain(&RISE).map(boulder_solid));
    out
}

/// **The way from the last stone to the rim point**, `(x, z)` in centimetres,
/// in the order walked: from the exit, south along the rim, on to the spur and
/// out to its tip.
pub const WAY: [(i32, i32); 9] = [
    (-2400, 57400),
    (-3000, 56400),
    (-3450, 55000),
    (-3430, 54020),
    (-2870, 53900),
    (-2430, 53690),
    (-2000, 53430),
    (-1590, 53325),
    (-1140, 53560),
];

/// **The open ground** beyond: a point to walk on to, west of the rim.
pub const OPEN: (i32, i32) = (-6000, 55500);

/// **The eye at the rim point**: a standing body's on the spur's tip
/// (`stops::EYE`, 160 cm over its feet), out at the tip's very end.
pub const VIEW_EYE: (i32, i32, i32) = (-1090, SPUR[5].top + 160, 53650);

/// **Put the top on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
