//! **The open ground** (`docs/world/shelf-r4/`): throwaway lures on the flat
//! of the lid between the climb-out, the tower, the mountain's foot and the
//! sinkhole. Nothing here is worth more than a hop up.
//!
//! **A lure is a file, or a row of [`fauna::HOMES`]**, and one line of
//! [`LURES`]: cutting one is deleting that line (and its file). A lure is
//! three things, any of them empty: rocks and marks (solids), what grows
//! (plants, drawn only: `underfall::growth::drawn`), and its cue.

pub mod bones;
pub mod drag;
pub mod fauna;
pub mod green;
pub mod nest;
pub mod rim;
pub mod run;
pub mod seep;
pub mod spoor;
pub mod thicket;

use crate::arena::Solid;
use crate::underfall::growth::Plant;

/// What a lure puts on the lid.
#[derive(Default)]
pub struct Lure {
    pub solids: Vec<Solid>,
    pub plants: Vec<Plant>,
}

/// A lure's cue: its name in the logs, the point of it on the lid (whole
/// metres), and how near counts as reached.
pub type Spot = (&'static str, (i32, i32), i32);

/// Every lure but the animals: its cue and what builds it.
pub const LURES: [(Spot, fn() -> Lure); 8] = [
    (bones::SPOT, bones::lure),
    (drag::SPOT, drag::lure),
    (green::SPOT, green::lure),
    (nest::SPOT, nest::lure),
    (rim::SPOT, rim::lure),
    (seep::SPOT, seep::lure),
    (spoor::SPOT, spoor::lure),
    (thicket::SPOT, thicket::lure),
];

/// The solids of them all, for the Shelf's plan.
pub fn part() -> super::Part {
    let mut solids = Vec::new();
    for (_, f) in LURES {
        solids.extend(f().solids);
    }
    super::Part {
        solids,
        drifts: Vec::new(),
    }
}

/// What grows of them all, for the two that draw it.
pub fn plants() -> Vec<Plant> {
    let mut out = Vec::new();
    for (_, f) in LURES {
        out.extend(f().plants);
    }
    out
}

/// Every cue: the lures', the animals', the run's.
pub fn spots() -> Vec<Spot> {
    let mut out: Vec<Spot> = LURES.iter().map(|l| l.0).collect();
    out.extend(
        fauna::HOMES
            .iter()
            .map(|h| (h.name, (h.x, h.z), fauna::REACH)),
    );
    out.push(run::SPOT);
    out
}
