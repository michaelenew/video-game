//! **S4 the welling**: what the water is. The waterfall's source, a mound
//! 130 m north of the climb-out where the mat rises into a swollen ring of
//! grey rock with a bright seep in its top bowl, and a hanging root swinging
//! over it (a drift, a four-second period). Three tiers a hop apart (2.5, 3
//! and 3 m lip to lip), each a different outline; a body that misses the last
//! hop off the root lands on the middle tier, a 3 m drop. The top tier is a
//! rim with a walk-in gap on the south-west (lee) side. The seep pool, the
//! runnel's trail and the half-wall before the brink are drawn things and
//! were cut.

use super::{Part, kit::*};
use crate::arena::Material;

/// The mound's middle, centimetres, and the ellipse's half axes, its tilt
/// (thousandths of a turn, long axis north-east).
pub const AT: (i32, i32) = (-7000, 70000);
pub const SEMI: (i32, i32) = (1400, 900);
pub const TILT: i32 = 125;
/// The outline's points, and the wobble in them (per mille either way).
pub const POINTS: i32 = 16;
pub const WOBBLE: i32 = 110;
/// Each tier: its share of the base outline (per mille) and its top.
pub const TIERS: [(i32, i32); 3] = [(1000, 250), (700, 550), (430, 850)];
pub const SPACING: i32 = 330;
pub const JITTER: i32 = 70;
pub const R_MIN: i32 = 150;
pub const R_MAX: i32 = 270;
pub const SHARE: i32 = 700;
pub const LUMPY: i32 = 35;
/// The top tier is a rim this wide, with the lee gap this far (thousandths of
/// a turn) either side of the south-west.
pub const RIM: i32 = 400;
pub const LEE_TURN: i32 = 625;
pub const LEE_GAP: i32 = 90;
/// The root: its bearing, size, height, how far it stands off the rim at its
/// inner stop, its swing and its frames (4 s period).
pub const ROOT_TURN: i32 = 125;
pub const ROOT_HALF: i32 = 100;
pub const ROOT_WIDE: i32 = 90;
pub const ROOT_TOP: i32 = 700;
pub const ROOT_THICK: i32 = 90;
pub const ROOT_OFF: i32 = 260;
pub const ROOT_SWING: i32 = 300;
pub const ROOT_GO: u16 = 120;

/// The base outline of the mound: an ellipse, wobbled, tilted.
pub fn base() -> Vec<(i32, i32)> {
    (0..POINTS)
        .map(|j| {
            let turn = 1000 * j / POINTS;
            let (c, s) = dir(turn);
            let (a, b) = (SEMI.0 as i64, SEMI.1 as i64);
            let (bc, as_) = (b * c as i64, a * s as i64);
            let r = a * b * 1000 / isqrt(bc * bc + as_ * as_).max(1);
            let r = r * (1000 + jit(0xc1, j, 0, WOBBLE)) as i64 / 1000;
            let (x, z) = ((r * c as i64 / 1000) as i32, (r * s as i64 / 1000) as i32);
            let (tc, ts) = dir(TILT);
            (
                AT.0 + (x * tc - z * ts) / 1000,
                AT.1 + (x * ts + z * tc) / 1000,
            )
        })
        .collect()
}

/// A tier's outline: the base scaled about its middle, each point pushed a
/// little differently so no two tiers are alike.
pub fn tier(k: usize) -> Vec<(i32, i32)> {
    base()
        .iter()
        .enumerate()
        .map(|(j, &(x, z))| {
            let f = TIERS[k].0 * (1000 + jit(0xc2 + k as u32, j as i32, 1, 80)) as i32 / 1000;
            (AT.0 + (x - AT.0) * f / 1000, AT.1 + (z - AT.1) * f / 1000)
        })
        .collect()
}

/// The mound.
pub fn part() -> Part {
    let outlines: Vec<_> = (0..3).map(tier).collect();
    let mut solids = Vec::new();
    for k in 0..3 {
        let top = TIERS[k].1;
        let upper = outlines.get(k + 1);
        let keep = |x: i32, z: i32, e: i32| {
            if k == 0 && upper.is_some_and(|u| inside(u, x, z)) {
                return false;
            }
            if k == 2 {
                if e > RIM {
                    return false;
                }
                let bearing = heading(x - AT.0, z - AT.1).rem_euclid(1000);
                if (bearing - LEE_TURN).abs() < LEE_GAP {
                    return false;
                }
            }
            true
        };
        solids.extend(
            Fill {
                outline: &outlines[k],
                seed: 0xc4 + k as u32,
                spacing: SPACING,
                jitter: JITTER,
                r_min: R_MIN,
                r_max: R_MAX,
                share: SHARE,
                clear: 100,
                height: &|_, _, _, n| top + (n - 500) * LUMPY / 500,
                keep: &keep,
                material: Material::Rock,
            }
            .solids(),
        );
    }
    let (x0, z0, x1, z1) = bounds(&outlines[0]);
    fill_pits(&mut solids, (x0, z0, x1, z1), LANE);
    // The root over the seep, swinging in toward the rim.
    let mut r = 0;
    while inside(
        &outlines[2],
        polar(AT, ROOT_TURN, r).0,
        polar(AT, ROOT_TURN, r).1,
    ) {
        r += 50;
    }
    let inner = r + ROOT_OFF;
    let (p, q) = (
        polar(AT, ROOT_TURN, inner + ROOT_SWING),
        polar(AT, ROOT_TURN, inner),
    );
    let root = slab(
        p.0,
        p.1,
        TOP + ROOT_TOP - ROOT_THICK,
        TOP + ROOT_TOP,
        ROOT_HALF,
        ROOT_WIDE,
        ROOT_TURN,
        Material::Wood,
    );
    Part {
        solids,
        drifts: vec![drift(
            root,
            (q.0 - p.0, 0, q.1 - p.1),
            0,
            ROOT_GO,
            0,
            ROOT_GO,
            0,
        )],
    }
}
