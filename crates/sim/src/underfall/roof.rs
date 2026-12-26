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

use super::layout::{ROOF_TOP, SHELF_UNDER, SLICE};
use super::rent::{self, Z_FAR, Z_NEAR};
use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;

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

/// **The roof's boxes overlap by two centimetres where two meet.** A box
/// covers the points strictly inside it (`Solid::covers_at`), so where two
/// only met, a point exactly on the seam had no ground under it, and a body
/// put there fell through the roof. A box reaches past a side of itself only
/// where **the whole of that side** is met by rock, so the outline round a
/// hole is where it was. Two and not one: the drawing's own test
/// (`game::forms::summit`) reads a point within 1 mm divided by the overlap
/// of a sliver as inside it, 10 cm for one centimetre.
///
/// `boxes` are some of the roof's, out of the lid's, [`near_boxes`] and
/// [`infill_boxes`]; what they meet is looked for in all three.
pub(super) fn lap(boxes: &mut [Solid]) {
    let by = Fx::ratio(1, 50);
    let mut all = super::layout::lid_boxes();
    all.extend(near_boxes());
    all.extend(infill_boxes());
    for s in boxes {
        let was = *s;
        let (x, z) = ((was.min.x, was.max.x), (was.min.z, was.max.z));
        let met = |side: (Fx, Fx), on: &dyn Fn(&Solid) -> Option<(Fx, Fx)>| {
            covered(side, all.iter().filter_map(on).collect())
        };
        let east = met(z, &|o| (o.min.x == x.1).then_some((o.min.z, o.max.z)));
        let mut west = met(z, &|o| (o.max.x == x.0).then_some((o.min.z, o.max.z)));
        let mut south = met(x, &|o| (o.min.z == z.1).then_some((o.min.x, o.max.x)));
        let mut north = met(x, &|o| (o.max.z == z.0).then_some((o.min.x, o.max.x)));
        // Grown two ways it gains the corner between them as well, which
        // neither side's neighbour need cover: give one of the two up there.
        let half = Fx::from_raw(by.raw() / 2);
        let rock = |px: Fx, pz: Fx| all.iter().any(|o| o.over(px, pz, Fx::ZERO));
        let (e, w) = (x.1.add(half), x.0.sub(half));
        let (so, no) = (z.1.add(half), z.0.sub(half));
        if west && north && !rock(w, no) {
            north = false;
        }
        if east && north && !rock(e, no) {
            north = false;
        }
        if west && south && !rock(w, so) {
            west = false;
        }
        if east && south && !rock(e, so) {
            south = false;
        }
        if east {
            s.max.x = s.max.x.add(by);
        }
        if west {
            s.min.x = s.min.x.sub(by);
        }
        if south {
            s.max.z = s.max.z.add(by);
        }
        if north {
            s.min.z = s.min.z.sub(by);
        }
    }
}

/// Is the whole of `from..to` in the `spans`?
fn covered((from, to): (Fx, Fx), mut spans: Vec<(Fx, Fx)>) -> bool {
    spans.sort_unstable_by_key(|s| s.0.raw());
    let mut at = from;
    for (a, c) in spans {
        if a.raw() <= at.raw() && c.raw() > at.raw() {
            at = c;
        }
    }
    at.raw() >= to.raw()
}

/// A roof box, in whole metres. Its underside is 30 cm under the lid's, so
/// that where it meets the lid's mesh the two are not one plane.
fn slab(x0: i32, x1: i32, z0: i32, z1: i32) -> Solid {
    Solid::cm(
        [x0 * 100, SHELF_UNDER * 100 - 30, z0 * 100],
        [x1 * 100, ROOF_TOP * 100, z1 * 100],
        Material::Rock,
    )
}

/// **The near roof**: columns over the Lip's side of the lid's near rim, cut
/// as the lid's own are (`layout::lid`), so the two meet along the rim; in
/// the new hole's reach, only back to its back edge.
pub fn near() -> Vec<Solid> {
    let mut out = near_boxes();
    lap(&mut out);
    out
}

/// [`near`] before [`lap`].
pub(super) fn near_boxes() -> Vec<Solid> {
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

/// What is left of `from..to` once the `holes` are cut from it (the holes in
/// any order).
pub(super) fn less(from: i32, to: i32, mut holes: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    holes.sort_unstable();
    let mut out = Vec::new();
    let mut at = from;
    for (a, c) in holes {
        if a > at && at < to {
            out.push((at, a.min(to)));
        }
        at = at.max(c);
    }
    if at < to {
        out.push((at, to));
    }
    out
}

/// **The rent, filled but for the fall's hole**: slices across it, as the
/// lid's are; and round the hole, the rows of its torn rim
/// ([`rent::torn_rows`]).
pub fn infill() -> Vec<Solid> {
    let mut out = infill_boxes();
    lap(&mut out);
    out
}

/// [`infill`] before [`lap`].
pub(super) fn infill_boxes() -> Vec<Solid> {
    let mut out = Vec::new();
    // Centimetres throughout.
    let (wx0, wx1) = (rent::TORN_X.0 * 100, rent::TORN_X.1 * 100);
    let spans = |z_cm: i32| {
        let r = rent::spans(z_cm / 100);
        r.x[..r.n]
            .iter()
            .map(|&(a, c)| (a * 100, c * 100))
            .collect::<Vec<_>>()
    };
    let mut rows = Vec::new();
    let mut z = Z_NEAR;
    while z < Z_FAR {
        let z1 = (z + SLICE).min(Z_FAR);
        let mut v = Vec::new();
        for (a, c) in spans((z + (z1 - z) / 2) * 100) {
            // The torn rows have the ground between the window's sides.
            if z >= rent::TORN_Z {
                v.extend(less(a, c, vec![(wx0, wx1)]));
            } else {
                v.push((a, c));
            }
        }
        rows.push((z * 100, z1 * 100, v));
        z = z1;
    }
    join(&mut out, rows);
    let mut rows = Vec::new();
    for (z0, z1, holes) in rent::torn_rows() {
        let mut v = Vec::new();
        for (a, c) in rent::rent_of_row(z0 + (z1 - z0) / 2, &holes) {
            v.extend(less(a.max(wx0), c.min(wx1), holes.clone()));
        }
        rows.push((z0, z1, v));
    }
    join(&mut out, rows);
    out
}

/// Boxes for rows in centimetres, a row that is the same as the last joined
/// to it.
fn join(out: &mut Vec<Solid>, rows: Vec<Run>) {
    let mut run: Option<Run> = None;
    let mut flush = |run: Option<Run>| {
        if let Some((z0, z1, v)) = run {
            for (a, c) in v {
                out.push(Solid::cm(
                    [a, SHELF_UNDER * 100 - 30, z0],
                    [c, ROOF_TOP * 100, z1],
                    Material::Rock,
                ));
            }
        }
    };
    for (z0, z1, v) in rows {
        match run {
            Some((from, _, ref prev)) if *prev == v => run = Some((from, z1, v)),
            _ => {
                flush(run.take());
                run = Some((z0, z1, v));
            }
        }
    }
    flush(run.take());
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
                [x[1] * 100, ROOF_TOP * 100, (WALL_Z + WALL_DEEP) * 100],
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
