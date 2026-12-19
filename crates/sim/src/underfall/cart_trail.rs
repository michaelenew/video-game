//! **The cart's trail** (F6, `docs/world/fall-lures-a.md`; the build is in
//! `docs/world/trail7/README.md`): the caravan's wagon was dragged off from
//! the wreck toward the fall, and what it shed lies along the way as a line a
//! newcomer follows. (The wreck itself now lies up on the landing
//! (`wreck.rs`); the trail starts where the way down comes out onto the plain,
//! the foot of the salves it threw down the terraces.) Broken crates, a wheel, a dragged plank: boxes only, no
//! loot, no items.
//!
//! **A line, not a field.** The cut cairn road (A4, `docs/world/lures.md`) was
//! eleven stones 400 m across the plain, 500 to 1300 m out, and six blind
//! walkers never saw one. So the trail starts at the wreck, where the way
//! down comes out onto the plain, and each piece is in sight of the one before
//! from standing height. [`PIECES`] is the chain: found by a search along the
//! main way (`stops::ways`) that accepts a link only if the sight holds with
//! ten centimetres either way on both heights, then written down;
//! `tests/underfall_trail.rs` checks every link again. Each is at most about
//! 38 m from the last, and the chain stops where the ground goes under a knee
//! of water, so the fall's foot is not in it. From the Lip itself the terraces
//! hide the wreck (`docs/world/col6/README.md`), so the first look at the line
//! is from the way off the terraces, not from the balcony.
//!
//! **Level data**: the positions are a table, as the wreck's pieces are; the
//! height of each is the land's own ([`layout::land`]), so a change to the
//! ground moves the pieces with it. Nothing is in the snapshot.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::valley::land::Land;

use super::layout;

/// What a piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Two split crates, one with its lid off beside it.
    Crates,
    /// A cart wheel, stood on its rim against the ground.
    Wheel,
    /// A plank dragged along the way.
    Plank,
}

/// **The chain**, map centimetres, from the wreck's east side along the main
/// way (the first piece is four metres south of the walk from the way's foot
/// to the wreck, so that walk is not blocked), each in sight of the one before from standing height (the search that
/// found it is the probe described in `docs/world/trail7/README.md`;
/// `tests/underfall_trail.rs` checks every link again). It stops where the
/// ground goes under a knee of water: nothing past the shallows is walked. The
/// kind goes round Crates, Wheel, Plank from the first.
pub const PIECES: [(i32, i32); 11] = [
    (-1700, 8200),
    (633, 7943),
    (4398, 7641),
    (6134, 11041),
    (6231, 14241),
    (6365, 18115),
    (5794, 21873),
    (5402, 25668),
    (4818, 29423),
    (4234, 33178),
    (3650, 36933),
];

/// How high a crate stands, centimetres.
pub const CRATE: i32 = 100;
/// How high a wheel's rim stands, centimetres.
pub const WHEEL: i32 = 140;
/// How thick a plank is, centimetres.
pub const PLANK: i32 = 12;
/// The lowest ground a piece may stand on, centimetres (the shallows are a
/// knee deep, 70 cm; nothing deeper is walked).
pub const SHALLOWEST: i32 = -100;

/// One piece of the trail: where its middle stands on the ground (map
/// centimetres) and what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub y: i32,
    /// Along the way here: true for a run east-west, false north-south.
    pub across_x: bool,
}

fn cm_of(v: crate::fixed::Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

/// The pieces, in order from the wreck, on the land as it is. Pieces standing
/// on ground deeper than [`SHALLOWEST`] are not put (there are none, by test).
pub fn pieces(land: &Land) -> Vec<Piece> {
    let at: Vec<(i32, i32)> = PIECES.to_vec();
    (0..at.len())
        .map(|i| {
            let (x, z) = at[i];
            // Its way: toward the next piece, or from the last one.
            let (a, b) = if i + 1 < at.len() {
                (at[i], at[i + 1])
            } else {
                (at[i - 1], at[i])
            };
            let y = cm_of(land.height(
                crate::fixed::Fx::from_raw((x as i64 * 65536 / 100) as i32),
                crate::fixed::Fx::from_raw((z as i64 * 65536 / 100) as i32),
            ));
            Piece {
                kind: match i % 3 {
                    0 => Kind::Crates,
                    1 => Kind::Wheel,
                    _ => Kind::Plank,
                },
                x,
                z,
                y,
                across_x: (b.0 - a.0).abs() > (b.1 - a.1).abs(),
            }
        })
        .collect()
}

/// The boxes of one piece.
fn piece_boxes(p: &Piece, out: &mut Vec<Solid>) {
    let cm = |lo: [i32; 3], hi: [i32; 3]| Solid::cm(lo, hi, Material::Wood);
    let (x, z, y) = (p.x, p.z, p.y - 10);
    match p.kind {
        Kind::Crates => {
            out.push(cm([x - 60, y, z - 55], [x + 60, y + CRATE + 10, z + 55]));
            // The broken one's lid, off it and on the ground beside.
            out.push(cm([x + 20, y, z - 40], [x + 80, y + 40, z + 20]));
        }
        Kind::Wheel => {
            // Stood on its rim, its plane across the way.
            if p.across_x {
                out.push(cm([x - 10, y, z - 70], [x + 10, y + WHEEL + 10, z + 70]));
            } else {
                out.push(cm([x - 70, y, z - 10], [x + 70, y + WHEEL + 10, z + 10]));
            }
        }
        Kind::Plank => {
            if p.across_x {
                out.push(cm([x - 200, y, z - 15], [x + 200, y + PLANK + 10, z + 15]));
            } else {
                out.push(cm([x - 15, y, z - 200], [x + 15, y + PLANK + 10, z + 200]));
            }
        }
    }
}

/// **Every box of the trail**, map coordinates.
pub fn solids(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    for p in pieces(land) {
        piece_boxes(&p, &mut out);
    }
    out
}

/// **Put the trail on the plan**: one call from [`super::plan`], after the
/// stops and before the roof.
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend(solids(land));
}

/// The pieces on the land as [`layout::land`] makes it (for the tests, the
/// cues and the report).
pub fn spots() -> Vec<Piece> {
    pieces(&layout::land())
}
