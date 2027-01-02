//! **The Span**: a ruined stone viaduct standing free of the city's wall,
//! north of the training yard and of the through road
//! (`docs/design/plans/camp-shelf.md`, sections 2 and 3). Not the Shelf tier
//! (`crate::shelf`): in code and in the world this is the Span.
//!
//! It is terrain the Recruit is drawn to and cannot cross until the class
//! advancement (the owner, 2027-01-02: "the motif of 'up' ... terrain we can
//! entice the player to but not allow them to reach without their class
//! advancement"). A stair of two fallen blocks, a first deck with room to run
//! on, **a gap of 12.0 m with the floor below**, and a second deck 2.0 m
//! higher that ends in a broad pad to stand on and look from. Every step of
//! the stair is within one held jump; the gap is not: the directed Recruit is
//! caught at 10.2 m on a 2.0 m rise (`tests/span_gap.rs`), and every class of
//! [`crate::class::MOVERS`] crosses 15.9 m with the move its courses teach
//! (`tests/harrow_span.rs`). The Bulwark is not considered.
//!
//! **The two lips are combs**: a slab 1.6 m thick (under the wall jump's
//! 1.7 m of face, [`crate::tuning::wall_face_high`]) over piers 50 cm wide
//! with 67 cm between them, which no body can enter. Two facing plain faces
//! 12 m apart are climbed by wall jumps; these are never faces
//! (`Terrain::wall_face`), so nobody has to play the danger to be spared it.
//!
//! **The way down is a drop**: off the pad's east end, a third comb, to a low
//! block ([`DESCENT`], 7.0 m, inside the 9 m free fall) and on to the floor.
//! A plain face that tall is climbed from below by one jump, one wall jump and
//! a catch (measured, `tests/harrow_span.rs`), so the pad's east end is a
//! comb too: the way down is not a way up.
//!
//! Centimetres, the yard's frame (the map's). The decks stand 4 m wide at
//! z -28 to -24 m; the through road keeps 4.5 m south of them
//! ([`super::land::EAST`]). Footed 3 m under the floor so the land never shows
//! a gap, as the wall is. No light, no lantern and no banner of the lit way's
//! colours is on it: movement is the lure.

use crate::arena::Material::Stone;
use crate::arena::Solid;
use crate::harrow::{Kind, Row};

/// How far down the masonry starts.
pub const FOOT: i32 = -300;
/// The decks' sides, north and south.
pub const Z_NORTH: i32 = -2800;
pub const Z_SOUTH: i32 = -2400;

/// The first block of the stair, fallen: the top a Recruit jumps onto from
/// the floor. West and east faces, top.
pub const S1_WEST: i32 = -400;
pub const S1_EAST: i32 = 0;
pub const S1_TOP: i32 = 230;
/// The second block.
pub const S2_EAST: i32 = 400;
pub const S2_TOP: i32 = 460;
/// The first deck: 11.4 m of run-up and the trainees' lane, to where its lip
/// begins.
pub const D1_TOP: i32 = 700;
pub const D1_LIP: i32 = 1540;
/// Where the first deck's lip ends: the last place to stand before the gap.
pub const D1_EDGE: i32 = 1600;
/// The far deck's lip begins: **12.0 m** of air from [`D1_EDGE`].
pub const D2_EDGE: i32 = 2800;
/// The gap, centimetres.
pub const GAP: i32 = D2_EDGE - D1_EDGE;
/// The far deck's top, 2.0 m over the first.
pub const D2_TOP: i32 = 900;
/// Where the far deck's body begins and ends.
pub const D2_BODY: i32 = 2860;
pub const D2_END: i32 = 4000;
/// The pad: broad, the reward's view. Its last [`LIP`] cm, at the east, are a
/// comb.
pub const PAD_END: i32 = 4600;
pub const PAD_NORTH: i32 = -3000;
pub const PAD_SOUTH: i32 = -2300;
/// The block the pad is left by: west and east faces, north and south, top.
pub const DESCENT_WEST: i32 = 4600;
pub const DESCENT_EAST: i32 = 5200;
pub const DESCENT_NORTH: i32 = -2800;
pub const DESCENT_SOUTH: i32 = -2400;
pub const DESCENT_TOP: i32 = 200;

/// How deep a lip is, along the deck.
pub const LIP: i32 = 60;
/// A lip's slab is this thick, under the wall jump's 1.7 m.
pub const SLAB: i32 = 160;
/// A pier is this wide; [`PIERS`] stand under a deck's lip and [`PAD_PIERS`]
/// under the pad's, spaced evenly so the first stands on the north edge and
/// the last on the south, never more than 90 cm between (a body is 100 cm).
pub const PIER: i32 = 50;
pub const PIERS: i32 = 4;
pub const PAD_PIERS: i32 = 6;

const fn block(kind: Kind, x: (i32, i32), y: (i32, i32), z: (i32, i32)) -> Row {
    Row::cm(kind, [x.0, y.0, z.0], [x.1, y.1, z.1], Stone)
}

/// A deck's box, from the foot to `top`, across the deck's width.
const fn deck(x0: i32, x1: i32, top: i32) -> Row {
    block(Kind::Span, (x0, x1), (FOOT, top), (Z_NORTH, Z_SOUTH))
}

/// One lip pier's z range: `k` of [`PIERS`], from the north edge to the south.
pub const fn pier_z(k: i32) -> (i32, i32) {
    let run = Z_SOUTH - Z_NORTH - PIER;
    let a = Z_NORTH + run * k / (PIERS - 1);
    (a, a + PIER)
}

/// One of the pad's piers' z range.
pub const fn pad_pier_z(k: i32) -> (i32, i32) {
    let run = PAD_SOUTH - PAD_NORTH - PIER;
    let a = PAD_NORTH + run * k / (PAD_PIERS - 1);
    (a, a + PIER)
}

/// A lip's slab, over its piers.
const fn slab(x0: i32, x1: i32, top: i32) -> Row {
    block(
        Kind::SpanSlab,
        (x0, x1),
        (top - SLAB, top),
        (Z_NORTH, Z_SOUTH),
    )
}

/// A lip's pier `k`, from the foot to the slab's underside.
const fn lip_pier(x0: i32, x1: i32, top: i32, k: i32) -> Row {
    block(
        Kind::SpanPier,
        (x0, x1),
        (FOOT, top - SLAB),
        pier_z(k),
    )
}

const fn pad_pier(k: i32) -> Row {
    block(
        Kind::SpanPier,
        (PAD_END - LIP, PAD_END),
        (FOOT, D2_TOP - SLAB),
        pad_pier_z(k),
    )
}

/// **Every box of the Span**, in order: the stair and decks, the lips' slabs,
/// the piers under them, the pad and the block below it.
pub const ROWS: [Row; 23] = [
    deck(S1_WEST, S1_EAST, S1_TOP),
    deck(S1_EAST, S2_EAST, S2_TOP),
    deck(S2_EAST, D1_LIP, D1_TOP),
    // The first lip: slab, then its four piers.
    slab(D1_LIP, D1_EDGE, D1_TOP),
    lip_pier(D1_LIP, D1_EDGE, D1_TOP, 0),
    lip_pier(D1_LIP, D1_EDGE, D1_TOP, 1),
    lip_pier(D1_LIP, D1_EDGE, D1_TOP, 2),
    lip_pier(D1_LIP, D1_EDGE, D1_TOP, 3),
    // The far lip.
    slab(D2_EDGE, D2_BODY, D2_TOP),
    lip_pier(D2_EDGE, D2_BODY, D2_TOP, 0),
    lip_pier(D2_EDGE, D2_BODY, D2_TOP, 1),
    lip_pier(D2_EDGE, D2_BODY, D2_TOP, 2),
    lip_pier(D2_EDGE, D2_BODY, D2_TOP, 3),
    deck(D2_BODY, D2_END, D2_TOP),
    // The pad, broader than the deck, and its east lip.
    block(
        Kind::Span,
        (D2_END, PAD_END - LIP),
        (FOOT, D2_TOP),
        (PAD_NORTH, PAD_SOUTH),
    ),
    block(
        Kind::SpanSlab,
        (PAD_END - LIP, PAD_END),
        (D2_TOP - SLAB, D2_TOP),
        (PAD_NORTH, PAD_SOUTH),
    ),
    pad_pier(0),
    pad_pier(1),
    pad_pier(2),
    pad_pier(3),
    pad_pier(4),
    pad_pier(5),
    block(
        Kind::Span,
        (DESCENT_WEST, DESCENT_EAST),
        (FOOT, DESCENT_TOP),
        (DESCENT_NORTH, DESCENT_SOUTH),
    ),
];

pub(crate) fn put(out: &mut Vec<Solid>) {
    out.extend(ROWS.iter().map(Row::solid));
}
