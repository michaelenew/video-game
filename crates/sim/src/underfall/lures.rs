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

const fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

const fn cue(name: &'static str, x: i32, y: i32, z: i32, reach: i32) -> Cue {
    Cue {
        name,
        at: V3::new(m(x), m(y), m(z)),
        reach: m(reach),
    }
}

/// **Round 3, ideator A** (`docs/world/lures.md` rows `L3-1` .. `L3-6`): the
/// point of each stop a player would say they had got to, standing height.
const ROUND_3_A: [Cue; 6] = [
    cue("the root gallery", -70, 8, 200, 4),
    cue("the hulk's roof", -37, 3, 90, 3),
    cue("the ring's stone", 30, 3, 290, 4),
    cue("the drip garden's crown", -33, 8, 564, 4),
    cue("the plug's ledge", -154, 13, 252, 4),
    cue("the gouge's floor", -50, 0, 291, 5),
];

/// Every cue now in the Underfall: round 3's.
pub fn cues() -> &'static [Cue] {
    &ROUND_3_A
}
