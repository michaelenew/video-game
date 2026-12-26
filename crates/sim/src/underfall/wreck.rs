//! **The wreck** (`docs/world/lures.md` row `L3-2`, kept from round 3): the
//! caravan's wagon on its side on the landing under the spur you wake on, at
//! [`HULK`]: a bed to hop on, a planked wall to hop on again, litter. It came
//! down with you in the collapse (the owner, `docs/world/backlog.md` item 3;
//! `docs/world/wreck8/README.md`): it was 66 m off on the plain, below the
//! terraces, and is now 16 m from the wake spot and in the first look. The
//! other five round-3 stops (root stair, echo ring, drip garden, plug, gouge)
//! were cut 12-16: seen by 4 of 4 blind testers, chosen by 0 of 4
//! (`docs/world/lures3-trials.md`).
//!
//! Sized for a **Novice** (walk 7 m/s, a held jump of about 4 m, no
//! wall-jump, no ability): the bed is [`HULK_BED`] (1.6 m) and the wall
//! [`HULK_WALL`] (3.4 m) over the floor ([`HULK_FLOOR`]). `tests/wreck.rs`
//! walks it. [`PIECES`] is where the Systems lead's wreck pieces lie: the
//! gear along the wagon, the salves down the terraces. A made thing (boxes);
//! nothing is in the snapshot.

use crate::arena::{ArenaId, Material, Solid, Terrain};
use crate::atlas::Plan;
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::Land;

use super::layout::LANDING_Y;

/// The hulk's middle, `(x, z)` metres: on the landing, 13 m from where you
/// wake (`docs/world/wreck8/README.md`).
pub const HULK: (i32, i32) = (-34, 34);
/// The floor the hulk lies on, metres over the lake: the landing's, nine under
/// the Lip ([`LANDING_Y`]).
pub const HULK_FLOOR: i32 = LANDING_Y;
/// The top of the hulk's planked wall, metres (x10).
pub const HULK_WALL: i32 = 34;
/// The top of its bed, metres (x10).
pub const HULK_BED: i32 = 16;

/// **Where the wreck's eight pieces lie**, `(x, z)` in whole map metres. The
/// caravan came down with you: the four that matter (the armour and the
/// weapons) lie on the landing in the hulk's lee and round it, within 12 m of
/// it, and the four salves were thrown down the terraces from it, one on each
/// tier (27, 18 and 9 m) and one at the foot on the plain, each a few metres off
/// the way down and the last by the cart's trail. None is inside a box and
/// each is reachable on foot (`tests/wreck.rs`). Systems' `salvage::WRECK`
/// reads [`pieces`], in this order.
pub const PIECES: [(i32, i32); 8] = [
    (-34, 30),
    (-37, 30),
    (-31, 30),
    (-45, 29),
    (-33, 46),
    (-33, 55),
    (-32, 65),
    (-24, 77),
];

/// A box in centimetres.
fn cm(lo: [i32; 3], hi: [i32; 3], material: Material) -> Solid {
    Solid::cm(lo, hi, material)
}

/// **The pieces, standing on the floor**: each of [`PIECES`] at the height
/// the Underfall's own terrain gives under it (`ground_under`, as the herd's
/// home and the hunter's are found), in map coordinates.
pub fn pieces() -> [V3; 8] {
    stand(PIECES)
}

/// **Where the morph's six parts lie** (`crate::morph_seat::WRECK`, which
/// part is which), `(x, z)` in whole map metres, on the plain round the cage
/// at `(-36, 83)` (`tend::CRATE`). **They did not move with the wagon**
/// (2026-12-19): the cage and its parts are the Systems lead's, and tests walk
/// to them where they are.
pub const PARTS: [(i32, i32); 6] = [
    (-39, 83),
    (-33, 84),
    (-34, 82),
    (-42, 83),
    (-41, 80),
    (-35, 78),
];

/// [`PARTS`] standing on the floor, in map coordinates, as [`pieces`] are.
pub fn parts() -> [V3; 6] {
    stand(PARTS)
}

fn stand<const N: usize>(at: [(i32, i32); N]) -> [V3; N] {
    let atlas = crate::atlas::underfall();
    let place = atlas.placed(ArenaId::UNDERFALL).expect("the Underfall");
    let ground = Terrain::placed(atlas, place.get());
    at.map(|(x, z)| {
        let here = place.from_map(V3::new(Fx::from_int(x), Fx::from_int(100), Fx::from_int(z)));
        let y = ground.ground_under(here);
        place.to_map(V3::new(here.x, y, here.z))
    })
}

/// **Every box of the wreck**, map coordinates, on [`HULK_FLOOR`]. A box
/// that stands on the floor begins 20 cm into it, so that no seam of the rock
/// shows a gap under it.
pub fn solids(_land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    // The hulk. The bed (a sideboard, now the floor), the planked floor
    // standing up behind it, a wheel, litter.
    let (hx, hz) = (HULK.0 * 100, HULK.1 * 100);
    let f = HULK_FLOOR * 100;
    let foot = f - 20;
    let b = f + HULK_BED * 10;
    let w = f + HULK_WALL * 10;
    out.push(cm(
        [hx - 300, foot, hz - 130],
        [hx + 300, b, hz + 130],
        Material::Wood,
    ));
    out.push(cm(
        [hx - 300, foot, hz + 130],
        [hx + 300, w, hz + 230],
        Material::Wood,
    ));
    // The driver's bench at the head, a step on the bed.
    out.push(cm(
        [hx - 300, b, hz - 130],
        [hx - 150, b + 70, hz + 60],
        Material::Wood,
    ));
    // The bows: broken posts, pairs at three places along it, none in the
    // lane up to the wall.
    for (k, bx) in [-200, 20, 220].iter().enumerate() {
        let tall = if k == 1 { 150 } else { 290 };
        out.push(cm(
            [hx + bx, b, hz - 125],
            [hx + bx + 30, b + tall, hz - 95],
            Material::Wood,
        ));
    }
    // The wheel, standing against the wall's far side: hub and two spokes.
    out.push(cm(
        [hx + 380, f + 40, hz + 100],
        [hx + 420, f + 360, hz + 140],
        Material::Wood,
    ));
    out.push(cm(
        [hx + 380, f + 180, hz - 60],
        [hx + 420, f + 220, hz + 280],
        Material::Wood,
    ));
    out.push(cm(
        [hx + 370, f + 170, hz + 90],
        [hx + 430, f + 230, hz + 150],
        Material::Wood,
    ));
    // The tongue and the litter: two crates thrown clear past its end, a metre
    // each. None lies north of the wagon or east of it, where the landing's
    // stop (`stops.rs`) and the way down are.
    out.push(cm(
        [hx - 780, foot, hz - 30],
        [hx - 300, f + 40, hz + 30],
        Material::Wood,
    ));
    for &(dx, dz, e) in &[(-900, -200, 100), (-980, 130, 90)] {
        out.push(cm(
            [hx + dx, foot, hz + dz],
            [hx + dx + e, f + e, hz + dz + e],
            Material::Wood,
        ));
    }
    out
}

/// **Put the wreck on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend(solids(land));
}
