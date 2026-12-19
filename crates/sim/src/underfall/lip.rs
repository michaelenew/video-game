//! **The Lip's edge, as one outline** (the owner, 2026-12-08: "natural
//! terrain needs to have a natural shape to it"). The rim of the block the
//! fighters start on was a ruled line at `z = 25` across 260 m; it is now a
//! broken edge -- bays that have fallen in, spurs between them, a crumbled
//! notch -- and **nothing says where it is but [`EDGE`]**: the collision
//! ([`tier`], [`body`], tiled to it) and the renderer (`game::forms`' bluff,
//! which draws the top, the face and the ledge under it from the same
//! points) both read it, as `rent.rs` is read for the lid.
//!
//! **Data, in whole metres, `x` and `z` only.** Heights are `layout::LIP_Y`
//! and `layout::LANDING_Y`; a few integer queries, nothing in the snapshot.
//!
//! **What it is made of.** Down to the landing's level (`LANDING_Y`, nine
//! metres under the top) the Lip is one block as it was, its face at
//! `layout::FACE` -- so the way down, the footing, the chimney and every
//! drop are exactly what they were. Above that, the top nine metres stand
//! only where [`EDGE`] says: where a bay has fallen in, what is left under it
//! is a ledge at the landing's level, [`BAY_DEEPEST`] metres at the most, and
//! a step off the rim there is the same nine free metres as at the landing.
//! The edge never stands **forward of the face** (`z <= FACE`): the spurs are
//! what the bays leave, so nothing hangs over the landing or the footing.
//!
//! **Where it must stay straight**: the chimney's wall and the face are
//! four metres apart over `layout::CHIMNEY` (`x 0..12`), because that is
//! what a wall-jump climbs; the edge is at the face there and for two metres
//! either side ([`edge_z_cm`]), and at the two ends (the side walls stand on
//! it).
//!
//! **The spawn** stands on the spur at `x -24..-14`, 1.2 m back from the face
//! ([`SPAWN_X`]): off the middle of the basin's line, so the herd and the
//! hunter come at it from either side of the fighter's own body.

use crate::arena::{Material, Solid};

use super::layout::{FACE, LANDING_Y, LIP_Y};

/// The edge, from the west end to the east end, `(x, z)` in metres, `x`
/// ascending. Between two points it is a straight line. Bays up to ten
/// metres deep, none deeper than [`BAY_DEEPEST`]; the steepest run (the
/// notch's wall) is five metres of `z` in one of `x`. **Past `x` +-104 it is
/// at the face**: there the land under the Lip's block climbs the
/// mountainside past the Lip's own top (`layout::land`: 36 m at +-103, 45 m at
/// +-108), so a bay would be buried in it.
pub const EDGE: &[(i32, i32)] = &[
    (-130, 25),
    (-106, 25),
    (-103, 22),
    (-100, 18),
    (-96, 16),
    (-93, 20),
    (-91, 24),
    (-88, 25),
    // A spur, then a bay with a heap fallen into its back.
    (-84, 25),
    (-82, 24),
    (-79, 20),
    (-77, 16),
    (-71, 13),
    (-65, 12),
    (-60, 14),
    (-57, 18),
    (-55, 22),
    (-52, 25),
    // A bay with a heap fallen into its mouth.
    (-50, 24),
    (-48, 20),
    (-45, 17),
    (-41, 16),
    (-38, 19),
    (-36, 23),
    (-34, 25),
    // A stub, a bite taken out of it, and the spawn's spur.
    (-30, 25),
    (-29, 23),
    (-28, 20),
    (-26, 19),
    (-25, 22),
    (-24, 25),
    (-14, 25),
    (-13, 23),
    (-11, 19),
    (-8, 16),
    (-5, 15),
    (-3, 21),
    // The chimney's face: straight, with two metres either side.
    (-2, 25),
    (14, 25),
    (15, 22),
    (17, 17),
    (20, 14),
    (24, 12),
    (30, 13),
    (34, 17),
    (36, 22),
    (40, 25),
    // The small fall's rib stands on the face over `x` 44..50
    // (`layout::extras`), so the edge is at the face there.
    (51, 25),
    (54, 20),
    (58, 16),
    // The crumbled notch: a slot a block fell out of.
    (60, 16),
    (61, 11),
    (63, 11),
    (64, 17),
    (67, 15),
    (72, 18),
    (75, 22),
    (77, 25),
    (84, 25),
    (88, 23),
    (92, 19),
    (96, 18),
    (99, 21),
    (102, 25),
    (130, 25),
];

/// The deepest the edge goes back from the face, in metres. The block behind
/// it, which [`body`] and the carrier in `super::ARENA` fill, starts at
/// `FACE - BAY_DEEPEST - 4`.
pub const BAY_DEEPEST: i32 = 14;

/// Where the carrier box (`super::ARENA`'s first solid, full height) ends in
/// `z`: behind every bay. From here to the face the top is [`tier`] over
/// [`body`].
pub const BACK_Z: i32 = FACE - BAY_DEEPEST - 1;

/// The two spawns' `x`, in whole metres: on the spur, both on level rock.
pub const SPAWN_X: [i32; 2] = [-21, -17];

/// The least and greatest `x` of the edge.
pub const X_WEST: i32 = -130;
pub const X_EAST: i32 = 130;

/// **The edge's `z` at `x`**, in centimetres, for `x` in centimetres: the
/// straight lines between [`EDGE`]'s points. Clamped to the ends.
pub fn edge_z_cm(x: i32) -> i32 {
    let x = x.clamp(X_WEST * 100, X_EAST * 100);
    for w in EDGE.windows(2) {
        let ((x0, z0), (x1, z1)) = (w[0], w[1]);
        let (x0, x1) = (x0 * 100, x1 * 100);
        if x <= x1 {
            return z0 * 100 + (z1 - z0) * 100 * (x - x0) / (x1 - x0);
        }
    }
    EDGE[EDGE.len() - 1].1 * 100
}

/// The edge's `z` at a whole metre of `x`, in metres.
pub fn edge_z(x: i32) -> i32 {
    edge_z_cm(x * 100) / 100
}

/// **The block under the top tier**: the Lip as it was, from [`BACK_Z`] to
/// the face, its top at the landing's level -- the ledge the bays leave, the
/// floor a step off the rim lands on.
pub fn body() -> Solid {
    Solid::cm(
        [X_WEST * 100, -1000, BACK_Z * 100],
        [X_EAST * 100, LANDING_Y * 100, FACE * 100],
        Material::Stone,
    )
}

/// How wide a slice of the edge is, in centimetres.
const STEP: i32 = 50;
/// What the slices' fronts are rounded down to, in centimetres.
const QUANT: i32 = 25;

/// **The top tier, tiled to [`EDGE`]**: boxes from the block's foot (a box that
/// started at the landing's level would hang, a ceiling and not a floor) to the
/// top, from [`BACK_Z`] out to the edge, a half metre of `x` each (run
/// together where the edge is level to within a quarter of a metre). Each
/// front is the *least* the edge is across its slice, rounded down, so a
/// body is never held up over air: the collision is inside the drawn edge by
/// a few tenths of a metre, more on the notch's wall.
pub fn tier() -> Vec<Solid> {
    let mut out = Vec::new();
    let mut run: Option<(i32, i32, i32)> = None;
    let mut x = X_WEST * 100;
    while x < X_EAST * 100 {
        let z = edge_z_cm(x).min(edge_z_cm(x + STEP)) / QUANT * QUANT;
        run = match run {
            Some((x0, _, rz)) if rz == z => Some((x0, x + STEP, rz)),
            other => {
                if let Some((x0, x1, rz)) = other {
                    out.push(slice(x0, x1, rz));
                }
                Some((x, x + STEP, z))
            }
        };
        x += STEP;
    }
    if let Some((x0, x1, rz)) = run {
        out.push(slice(x0, x1, rz));
    }
    out
}

fn slice(x0: i32, x1: i32, z: i32) -> Solid {
    Solid::cm(
        [x0, -1000, BACK_Z * 100],
        [x1, LIP_Y * 100, z],
        Material::Grass,
    )
}

/// **Everything of the Lip that is not the carrier**: the body, then the
/// tier's slices. Hidden from the renderer, which draws the Lip as one mesh
/// from the carrier (`game::forms::bluff`).
pub fn pieces() -> Vec<Solid> {
    let mut out = vec![body()];
    out.extend(tier());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_is_a_function_of_x_that_never_leaves_the_block() {
        assert_eq!(EDGE[0].0, X_WEST);
        assert_eq!(EDGE[EDGE.len() - 1].0, X_EAST);
        for w in EDGE.windows(2) {
            assert!(w[0].0 < w[1].0, "{w:?}: x must ascend");
        }
        for &(x, z) in EDGE {
            assert!(
                (FACE - BAY_DEEPEST..=FACE).contains(&z),
                "({x}, {z}) is off the block"
            );
        }
        const { assert!(BACK_Z < FACE - BAY_DEEPEST) };
    }

    #[test]
    fn it_stands_at_the_face_where_the_chimney_and_the_walls_need_it() {
        let (a, b) = super::super::layout::CHIMNEY;
        for x in (a - 2)..=(b + 2) {
            assert_eq!(edge_z(x), FACE, "the chimney's face at x {x}");
        }
        for x in (X_WEST..=X_WEST + 4).chain(X_EAST - 4..=X_EAST) {
            assert_eq!(edge_z(x), FACE, "the wall's end at x {x}");
        }
        for x in SPAWN_X {
            for dx in -3..=3 {
                assert_eq!(edge_z(x + dx), FACE, "the spawn's spur at x {}", x + dx);
            }
        }
    }

    #[test]
    fn the_edge_is_not_a_ruled_line() {
        // Over the part that stands clear of the mountainside (see `EDGE`).
        let zs: Vec<i32> = (-104..=104).map(edge_z).collect();
        let at_the_face = zs.iter().filter(|&&z| z == FACE).count();
        // Most of it is broken: no more than a third of the metres are at
        // the face, and no run of the face is longer than the chimney's.
        assert!(at_the_face * 3 <= zs.len(), "{at_the_face} of {}", zs.len());
        let mut run = 0;
        let mut longest = 0;
        for &z in &zs {
            run = if z == FACE { run + 1 } else { 0 };
            longest = longest.max(run);
        }
        assert!(longest <= 18, "a run of {longest} m at the face");
    }
}
