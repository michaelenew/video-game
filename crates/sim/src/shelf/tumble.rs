//! **A1 Tumble**: a ridge of tumbled grey rock rising away to the west of the
//! climb-out, dark against the pale plate, from the near ground's lumps (3 m)
//! to the crow rock (11 m) at its far end, whose top gives the mountain's
//! whole west face. Scree steps no higher than 2.7 m, free drops, and a way
//! round at lid level the whole length.
//!
//! One outline, as data (metres, long axis west-north-west); the rock follows
//! it by [`Fill`]: lumps on a jittered grid as wide as the edge allows, tall
//! by a ramp along the axis that falls toward the edge. A second pass drops
//! small rocks round it in clusters. The ridge was drawn to start at the
//! exit's shoulder, 20 m from the climb-out, and ends at the crow rock.

use super::{Part, kit::*};
use crate::arena::Material;

/// The outline, metres.
pub const OUTLINE: &[(i32, i32)] = &[
    (-46, 556),
    (-50, 548),
    (-58, 542),
    (-68, 544),
    (-76, 538),
    (-88, 540),
    (-98, 548),
    (-108, 553),
    (-119, 560),
    (-126, 570),
    (-122, 580),
    (-112, 584),
    (-104, 581),
    (-94, 579),
    (-86, 583),
    (-76, 580),
    (-70, 572),
    (-60, 574),
    (-52, 570),
    (-47, 564),
];

/// Where the ridge starts and ends along x (cm) for its ramp.
pub const FROM_X: i32 = -4600;
pub const TO_X: i32 = -12600;
/// Lump pitch, how far one strays, radius range and share of the edge taken.
pub const SPACING: i32 = 300;
pub const JITTER: i32 = 80;
pub const R_MIN: i32 = 200;
pub const R_MAX: i32 = 380;
pub const SHARE: i32 = 900;
pub const CLEAR: i32 = 90;
/// Height at the near end and at the crow rock; the least at the edge; how
/// far from the edge a lump is full height; the lumpiness (+- cm).
pub const NEAR_TOP: i32 = 300;
pub const FAR_TOP: i32 = 1100;
pub const EDGE_TOP: i32 = 140;
pub const FULL_AT: i32 = 1500;
pub const LUMPY: i32 = 50;
/// The crow rock: middle, radius and top.
pub const CROW: (i32, i32) = (-9800, 55000);
pub const CROW_R: i32 = 420;
pub const CROW_TOP: i32 = 1030;
/// **The gap**: the ridge is broken down to loose rubble along the line from
/// the climb-out to the mountain's foot, where the way goes through, so the
/// stair's first stones are seen from where the climb lets a player out. The
/// sides of the gap, as how far `z` spreads from the climb-out's for every
/// metre west of it, per mille, and the most that stands in it.
pub const GAP_FROM: (i32, i32) = (-2400, 57400);
pub const GAP_SIDES: (i32, i32) = (-145, 62);
pub const GAP_TOP: i32 = 110;

/// Is a spot in the gap, or within `by` of its sides?
pub fn in_gap(x: i32, z: i32, by: i32) -> bool {
    let west = (GAP_FROM.0 - x).max(0);
    let off = z - GAP_FROM.1;
    off > west * GAP_SIDES.0 / 1000 - by && off < west * GAP_SIDES.1 / 1000 + by
}

/// The scatter: grid pitch, how near the ridge it falls, the share of
/// clusters kept (per mille), radius range, height range.
pub const SCATTER: i32 = 620;
pub const SCATTER_NEAR: i32 = 1500;
pub const CLUSTER: i32 = 420;
pub const ROCK_R: (i32, i32) = (40, 120);
pub const ROCK_H: (i32, i32) = (35, 90);

/// **Rocks set into the notches between two lumps**, where an Elementalist's
/// own raised stone pinned her against both, and into one slot: middle, radius and height over
/// the lid, centimetres. Found by `tests/shelf.rs`, which tries every corner.
pub const PLUGS: [(i32, i32, i32, i32); 9] = [
    // Two holes beside the crow rock.
    (-9350, 55250, 150, 260),
    (-9650, 55550, 150, 240),
    (-9950, 55550, 150, 210),
    (-12254, 56663, 150, 180),
    (-7222, 57187, 150, 200),
    (-9196, 57820, 150, 225),
    (-7579, 57755, 150, 165),
    (-8526, 58084, 150, 195),
    // A slot no body fits and one could drop into, held every way (the
    // flood's lone cell): too narrow for `fill_pits`, which asks for 30 cm.
    (-11439, 57113, 150, 450),
];

/// The Underfall's walk on from the rim to the open ground passes the ridge's
/// east end (`underfall::summit`, the last leg of its way to `OPEN`): no rock
/// comes within this of that line, centimetres, past its own radius.
pub const PASS: i32 = 120;

/// The ridge and its rocks.
pub fn part() -> Part {
    let outline = metres(OUTLINE);
    let height = |x: i32, z: i32, e: i32, n: i32| {
        if dist((x, z), CROW) < CROW_R + 300 {
            return 0;
        }
        let along = ((FROM_X - x) * 1000 / (FROM_X - TO_X)).clamp(0, 1000);
        let spine = NEAR_TOP + (FAR_TOP - NEAR_TOP) * along / 1000;
        let share = e.min(FULL_AT) * 1000 / FULL_AT;
        let h = EDGE_TOP + (spine - EDGE_TOP) * share / 1000;
        let h = h + (n - 500) * LUMPY / 500;
        if in_gap(x, z, 250) {
            // Broken low: rubble of uneven heights.
            (GAP_TOP * n / 1000).max(30)
        } else {
            h
        }
    };
    let mut solids = Fill {
        outline: &outline,
        seed: 0xa1,
        spacing: SPACING,
        jitter: JITTER,
        r_min: R_MIN,
        r_max: R_MAX,
        share: SHARE,
        clear: CLEAR,
        height: &height,
        keep: &|_, _, _| true,
        material: Material::Rock,
    }
    .solids();
    solids.push(lump_from(
        CROW.0,
        CROW.1,
        TOP - SINK,
        TOP + CROW_TOP,
        CROW_R,
        Material::Rock,
    ));
    // The crow rock is flat on top: a wide top, not a dome.
    if let Some(last) = solids.last_mut() {
        *last = crate::arena::Solid::round(
            crate::arena::cm(CROW.0),
            crate::arena::cm(CROW.1),
            crate::arena::cm(TOP - SINK),
            crate::arena::cm(TOP + CROW_TOP),
            crate::arena::cm(CROW_R + 60),
            crate::arena::cm(CROW_R - 40),
            Material::Rock,
        );
    }
    // The scatter round it.
    let (x0, z0, x1, z1) = bounds(&outline);
    let mut z = z0 - SCATTER_NEAR;
    while z <= z1 + SCATTER_NEAR {
        let mut x = x0 - SCATTER_NEAR;
        while x <= x1 + SCATTER_NEAR {
            let (px, pz) = (x + jit(0xa2, x, z, 220), z + jit(0xa3, x, z, 220));
            // A cluster is a coarse cell kept or not.
            let cluster = noise(0xa4, px.div_euclid(2200), pz.div_euclid(2200)) < CLUSTER;
            let near = edge(&outline, px, pz);
            if cluster && !inside(&outline, px, pz) && near <= SCATTER_NEAR && pz > 53800 {
                let n = noise(0xa5, x, z);
                let r = ROCK_R.0 + (ROCK_R.1 - ROCK_R.0) * n / 1000;
                let h = ROCK_H.0 + (ROCK_H.1 - ROCK_H.0) * noise(0xa6, x, z) / 1000;
                solids.push(lump(px, pz, h, r, Material::Rock));
            }
            x += SCATTER;
        }
        z += SCATTER;
    }
    // The way goes through the gap on bare ground.
    solids.retain(super::way::leaves);
    // A plug is wanted only where the rock still stands round it.
    solids.extend(PLUGS.map(|(x, z, r, h)| lump(x, z, h, r, Material::Rock)));
    let pass = [
        crate::underfall::summit::WAY[3],
        crate::underfall::summit::OPEN,
    ];
    let cm_of = |v: crate::fixed::Fx| ((v.raw() as i64 * 100) >> 16) as i32;
    solids.retain(|s| {
        let (x0, x1) = (cm_of(s.min.x), cm_of(s.max.x));
        let (z0, z1) = (cm_of(s.min.z), cm_of(s.max.z));
        edge(&pass, (x0 + x1) / 2, (z0 + z1) / 2) > (x1 - x0).max(z1 - z0) / 2 + PASS
    });
    let (x0, z0, x1, z1) = bounds(&outline);
    fill_pits(
        &mut solids,
        (
            x0 - SCATTER_NEAR,
            z0 - SCATTER_NEAR,
            x1 + SCATTER_NEAR,
            z1 + SCATTER_NEAR,
        ),
        LANE,
    );
    Part {
        solids,
        drifts: Vec::new(),
    }
}
