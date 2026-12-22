//! **The roof of the pit** (the owner, 2026-12-16: "I still see the sky from
//! the underfall"). The Underfall is the old tunnels of something enormous,
//! roofed, with exactly two holes in the roof: the great fall's, an old
//! widened leak ([`rent::FALL_HOLE`]), and the new one the player fell
//! through, over the Lip and out to the wreck ([`rent::NEW_HOLE_BACK`] to
//! the lid's front rim [`rent::FRONT`]). Daylight comes in down those two and
//! nowhere else; the rest of the light is the crystals' ([`super::crystals`]).
//!
//! **Why the sky showed.** The Shelf ([`super::layout::lid`]) was a lid a
//! kilometre across with a *rent* in it 270 m by 470 m ([`rent::OUTLINE`]):
//! the middle of the basin was open to the sky by design, the Lip and its
//! terraces had no lid over them at all (it began at z 60), and behind the
//! fall the land ran out flat to a valley under the lid's far half. The lid
//! is still the lid, its boxes unchanged; **this module closes what it
//! leaves**, with boxes of the same rock at the same height:
//!
//! - the **near roof**: from z [`BACK_Z`], where the mountain behind the Lip
//!   is higher than the roof, out to the lid's near rim -- except between
//!   the new hole's back edge and that rim;
//! - the **rent's infill**: the rent, but for the fall's hole;
//! - the **back wall**: across the flat ground behind the pool, to the
//!   mountains either side, floor to roof, so the pit ends.
//!
//! All of it is boxes in the plan, found through `arena::Terrain` like any
//! others: a roof is a thing a body is under, the eye is held under
//! (`camera::eye_under`), and the sky (`Terrain::ground_under` from above)
//! is its top. Nothing in the snapshot, nothing per frame.

use super::layout::{SHELF_TOP, SHELF_UNDER, SLICE};
use super::rent::{self, Z_FAR, Z_NEAR};
use crate::arena::{Material, Solid};
use crate::atlas::Plan;

/// Where the near roof starts, in `z`: the mountain behind the Lip is over
/// 170 m from here back, above the roof's top.
pub const BACK_Z: i32 = -190;
/// Where the near roof is cut in two, in `z`: the mountain's side of it is
/// one box, the pit's side another.
pub const SPLIT_Z: i32 = -70;
/// The back wall's near face, in `z`, ragged by [`WALL_JAG`]: 90 m behind
/// the far edge of the pool's slumped banks (z 870, the last walk-out) and
/// 380 m behind the great fall's foot (z 583), so the pit closes not long
/// after the fall and its pool. `tests/no_traps.rs` holds its flood to over
/// 130 000 cells reaching z 940, just short of this face; the land beyond
/// (out to z 1400) is left unreachable, the wall running floor to roof the
/// whole width of the pit, so nothing walks round it. It stood at 1150.
pub const WALL_Z: i32 = 960;
/// The wall's thickness, and how far each of its chunks may stand off the
/// line (metres).
pub const WALL_DEEP: i32 = 24;
pub const WALL_JAG: [i32; 10] = [0, 6, 2, 9, 4, 0, 7, 3, 8, 1];
/// Where the wall's chunks end in `x`: the land is over 160 m by +-760.
pub const WALL_X: [i32; 11] = [-800, -600, -450, -300, -150, 0, 150, 300, 450, 600, 800];

/// A roof box, in whole metres. Its underside is 30 cm under the lid's, so
/// that where it meets the lid's mesh the two are not one plane.
fn slab(x0: i32, x1: i32, z0: i32, z1: i32) -> Solid {
    Solid::cm(
        [x0 * 100, SHELF_UNDER * 100 - 30, z0 * 100],
        [x1 * 100, SHELF_TOP * 100, z1 * 100],
        Material::Rock,
    )
}

/// **The near roof**: columns over the Lip's side of the lid's near rim, cut
/// as the lid's own are (`layout::lid`), so the two meet along the rim; in
/// the new hole's reach, only back to its back edge.
pub fn near() -> Vec<Solid> {
    let mut out = Vec::new();
    let (hx0, hx1) = rent::NEW_HOLE_X;
    for w in rent::FRONT.windows(2) {
        let ((x0, z0), (x1, z1)) = (w[0], w[1]);
        let in_hole = x0 >= hx0 && x1 <= hx1;
        let cols = if in_hole {
            ((x1 - x0) + 3) / 4
        } else {
            ((z1 - z0).abs() + SLICE - 2) / (SLICE - 1)
        };
        let cols = cols.max(1);
        for c in 0..cols {
            let (xa, xb) = (x0 + (x1 - x0) * c / cols, x0 + (x1 - x0) * (c + 1) / cols);
            if xa == xb {
                continue;
            }
            let rim = rent::front_z(xa).max(rent::front_z(xb));
            let top = if in_hole {
                let back = |x: i32| rent::new_hole_back(x).unwrap_or(rim);
                back(xa).max(back(xb)).min(rim)
            } else {
                rim
            };
            // Cut at [`SPLIT_Z`]: a box is a ceiling only where the floor
            // under its *middle* is under it (`Terrain::hangs`), and the
            // middle of one running back into the mountain is on the
            // mountain.
            if top > SPLIT_Z {
                out.push(slab(xa, xb, BACK_Z, SPLIT_Z));
                out.push(slab(xa, xb, SPLIT_Z, top));
            } else {
                out.push(slab(xa, xb, BACK_Z, top));
            }
        }
    }
    out
}

/// A run of equal slices: `z` from, `z` to, and the spans filled.
type Run = (i32, i32, Vec<(i32, i32)>);

/// **The rent, filled but for the fall's hole**: slices across it, as the
/// lid's are, each the rent's spans less the hole's.
pub fn infill() -> Vec<Solid> {
    let mut out = Vec::new();
    let mut run: Option<Run> = None;
    let flush = |out: &mut Vec<Solid>, run: Option<Run>| {
        if let Some((z0, z1, v)) = run {
            for (a, c) in v {
                out.push(slab(a, c, z0, z1));
            }
        }
    };
    let mut z = Z_NEAR;
    while z < Z_FAR {
        let z1 = (z + SLICE).min(Z_FAR);
        let mid = z + (z1 - z) / 2;
        let r = rent::spans(mid);
        let h = rent::spans_in(rent::FALL_HOLE, mid);
        let mut v: Vec<(i32, i32)> = Vec::new();
        for &(a, c) in &r.x[..r.n] {
            let mut from = a;
            for &(ha, hc) in &h.x[..h.n] {
                if hc <= from || ha >= c {
                    continue;
                }
                if ha > from {
                    v.push((from, ha));
                }
                from = from.max(hc);
            }
            if from < c {
                v.push((from, c));
            }
        }
        match run {
            Some((z0, _, ref prev)) if *prev == v => run = Some((z0, z1, v)),
            _ => {
                flush(&mut out, run.take());
                run = Some((z, z1, v));
            }
        }
        z = z1;
    }
    flush(&mut out, run.take());
    out
}

/// **The back wall**: floor to roof across the flat ground behind the pool,
/// in chunks that stand off the line by a few metres each, so the pit has an
/// end that is rock and not a ruled line.
pub fn wall() -> Vec<Solid> {
    WALL_X
        .windows(2)
        .zip(WALL_JAG)
        .map(|(x, jag)| {
            Solid::cm(
                [x[0] * 100, -1000, (WALL_Z + jag) * 100],
                [x[1] * 100, SHELF_TOP * 100, (WALL_Z + WALL_DEEP) * 100],
                Material::Rock,
            )
        })
        .collect()
}

/// Everything this module adds, for the plan.
pub fn solids() -> Vec<Solid> {
    let mut out = near();
    out.extend(infill());
    out.extend(wall());
    out
}

/// **Put the roof on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_spans_the_flat_and_the_roof_spans_the_lid() {
        assert_eq!(WALL_X.len(), WALL_JAG.len() + 1);
        assert!(near().len() < 400, "{}", near().len());
        assert!(infill().len() < 400, "{}", infill().len());
    }
}
