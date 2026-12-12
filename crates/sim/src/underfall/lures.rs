//! **The cues a round of lures leaves in the Underfall**, which the rig
//! reads (`play`'s `lure seen` / `lure reached` lines, `docs/world/lures.md`).
//! Round 1 was cut whole, so there are none: this is the one place a cue is
//! listed when a round has them again.

use crate::fixed::Fx;
use crate::math::V3;

/// One thing worth telling a tester was seen or reached: a name, a point in
/// map metres, and how near the feet must be for it to count as reached.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub name: &'static str,
    pub at: V3,
    pub reach: Fx,
}

/// Every cue now in the Underfall. None.
pub fn cues() -> &'static [Cue] {
    &[]
}
