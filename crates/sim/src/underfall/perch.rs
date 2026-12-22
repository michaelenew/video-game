//! **The crystal hollow on the builder's hill** (round 15,
//! `docs/world/perch15/README.md`): where the climb up the hill ends, on its
//! summit at about y 84. A bonus branch and no way on: the lid is 135 m up
//! and the hole over the wreck is 370 m off to the south. One interest, a
//! knot of crystal standing in a notch of worn rock, open to the lake.
//!
//! - **The horn** ([`HORN`], [`GLINT`]): a leaning column of rock on the
//!   south-west shoulder with crystal at its head. It stands over the curve of
//!   the hill, so it is seen from the ground on the way to the front way.
//! - **The notch** ([`WALL`], [`KNOT`]): rocks of unlike height round the
//!   north, and the crystals in their shelter.
//! - **The tongue** ([`TONGUE`]): two slabs of turned rock out over the east
//!   side, clear of the hill's own curve, looking over the lake and the fall.
//!
//! The land is the hill's (`layout::hill`); every rock is sunk into it. All
//! round or turned (`Shape::Round`, `Shape::Turned`), no box. Level data only;
//! no item, message or creature. Joined into the plan by `super::plan`.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;

use super::summit::{Boulder, Slab, boulder_solid, slab_solid};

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

/// **The horn**, in three leans, each set east of the one under it: each a
/// column `(x, z, foot, top, low, high)` and how many layers it is laid in
/// ([`layers`]). Centimetres, as all of this file.
pub const HORN: [(Boulder, i32); 3] = [
    (rock(-15790, 39290, 7750, 8720, 190, 160), 4),
    (rock(-15730, 39300, 8690, 9130, 160, 130), 2),
    (rock(-15680, 39315, 9100, 9450, 135, 110), 2),
];

/// **The crystal at the horn's head**: what is seen from below.
pub const GLINT: [Boulder; 3] = [
    rock(-15670, 39315, 9400, 10150, 170, 8),
    rock(-15775, 39260, 9320, 9900, 115, 6),
    rock(-15580, 39385, 9320, 9780, 100, 6),
];

/// **The wall of the notch**, west to east along the north: unlike heights, a
/// shoulder on the tallest.
pub const WALL: [(Boulder, i32); 4] = [
    (rock(-15710, 40300, 7650, 8460, 195, 120), 4),
    (rock(-15760, 40200, 7700, 8380, 150, 100), 4),
    (rock(-15390, 40500, 7500, 8390, 190, 110), 5),
    (rock(-15080, 40610, 7500, 8150, 140, 80), 5),
];

/// **A column laid as a stack of boulders**, `n` of them, tapering evenly.
/// No layer is more than twice as tall as its radius: the renderer's worn
/// boulder (`game::forms::shore::boulder`) is drawn for a squat one, and a
/// taller one throws its faces out in long blades.
pub fn layers(column: &Boulder, n: i32) -> Vec<Boulder> {
    let (h, taper) = (column.top - column.foot, column.high - column.low);
    (0..n)
        .map(|i| {
            // Each layer a little off the one under it, so that it is a
            // weathered column and not a neat stack.
            let off = |k: i32| ((i * k) % 5 - 2) * column.high / 8;
            rock(
                column.x + off(3),
                column.z + off(2),
                column.foot + h * i / n,
                column.foot + h * (i + 1) / n,
                column.low + taper * i / n,
                column.low + taper * (i + 1) / n,
            )
        })
        .collect()
}

/// Every boulder of the horn and the wall.
pub fn boulders() -> Vec<Boulder> {
    HORN.iter()
        .chain(&WALL)
        .flat_map(|(c, n)| layers(c, *n))
        .collect()
}

/// **The knot of crystal**, standing in the lee of the wall.
pub const KNOT: [Boulder; 5] = [
    rock(-15650, 40030, 8050, 8690, 90, 6),
    rock(-15560, 40130, 8050, 8530, 65, 5),
    rock(-15710, 39945, 8050, 8420, 55, 5),
    rock(-15545, 39955, 8070, 8320, 40, 4),
    rock(-15480, 40190, 8020, 8350, 45, 4),
];

/// **The tongue**, from its root on the summit out over the east side: a walk.
pub const TONGUE: [Slab; 2] = [
    Slab {
        x: -14760,
        z: 39680,
        foot: 8000,
        top: 8365,
        half: 230,
        wide: 170,
        yaw: -15,
    },
    Slab {
        x: -14420,
        z: 39630,
        foot: 8250,
        top: 8390,
        half: 200,
        wide: 115,
        yaw: 10,
    },
];

/// **The way round the hollow**, `(x, z)` in centimetres, in the order
/// walked: from the summit's middle to the crystals, back and out to the
/// tongue's tip.
pub const WAY: [(i32, i32); 5] = [
    (-15300, 39700),
    (-15550, 39890),
    (-15200, 39780),
    (-14800, 39680),
    (-14330, 39630),
];

/// The crystals, the knot's and the glint's.
pub fn crystals() -> Vec<Solid> {
    GLINT
        .iter()
        .chain(&KNOT)
        .map(|b| {
            let mut s = boulder_solid(b);
            s.material = Material::Crystal;
            s
        })
        .collect()
}

/// Every solid of the hollow, in map centimetres.
pub fn solids() -> Vec<Solid> {
    let mut out: Vec<Solid> = boulders().iter().map(boulder_solid).collect();
    out.extend(TONGUE.iter().map(slab_solid));
    out.extend(crystals());
    out
}

/// **Put the hollow on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
