//! **S1 the drover**: a boulder that walks. Within a minute of the climb-out
//! something is moving where nothing moved in the whole Underfall: a mossy
//! boulder, 4.8 m across and 3 m tall, pacing the plate between the mat's
//! north edge and the peg, dwelling at each end. It is a drift: a function
//! of the frame, never in the snapshot. Standing on its back carries you;
//! at the far stop its back is level with a spot 2.5 m from the peg's lowest
//! ledge (6 m up), which a plain jump clears: it is the way up to the peg
//! for anyone without a dash.
//!
//! Round 1 simplification: a drift goes between two stops, so the five
//! waypoint loop of the idea is one straight line, out and back, 18 s a leg
//! and 6 s at each end.

use super::{Part, kit::*, peg};
use crate::arena::Material;

/// Where it stands at its near stop, centimetres (past the mat's north edge,
/// 70 m from the climb-out).
pub const NEAR: (i32, i32) = (-4000, 64200);
/// Its size: radius at the foot, height.
pub const R: i32 = 240;
pub const HIGH: i32 = 300;
/// How far from the ledge's edge its own edge stops at the far end.
pub const GAP: i32 = 250;
/// The frames of a leg (18 s), of a dwell (6 s).
pub const LEG: u16 = 1080;
pub const DWELL: u16 = 360;

/// Where it stops at the far end: out from the peg along the lowest ledge's
/// bearing.
pub fn far() -> (i32, i32) {
    let turn = peg::FIRST_TURN;
    polar(peg::PEG, turn, peg::first_edge() + GAP + R)
}

/// The drover.
pub fn part() -> Part {
    let body = lump(NEAR.0, NEAR.1, HIGH, R, Material::Grass);
    let f = far();
    Part {
        solids: Vec::new(),
        drifts: vec![drift(
            body,
            (f.0 - NEAR.0, 0, f.1 - NEAR.1),
            DWELL,
            LEG,
            DWELL,
            LEG,
            0,
        )],
    }
}
