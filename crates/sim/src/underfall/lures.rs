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

/// **The wreck** (`docs/world/lures.md` row `L3-2`, the one round-3 stop kept):
/// the point of it a player would say they had got to, standing height.
const WRECK: [Cue; 1] = [cue("the hulk's roof", -37, 3, 90, 3)];

/// **The notch** (F4, `docs/world/fall-lures-a.md`): the floor of the V cut
/// into the first terrace's front (`ledge::TERRACE_ONE`), on the sight line
/// from the wake spot to the fall's foot, at the terrace top (27 m).
const NOTCH: Cue = cue("the notch", -20, 27, 47, 6);

/// **The cart's trail** (F6): the first of the wagon's pieces on the way from
/// the wreck (`cart_trail::PIECES[0]`, (-17, 82) m), on the ground.
const TRAIL: Cue = cue("the cart's trail", -17, 1, 82, 8);

/// Every cue now in the Underfall: the wreck's, the notch and the trail's.
pub fn cues() -> &'static [Cue] {
    &CUES
}

const CUES: [Cue; 3] = [WRECK[0], NOTCH, TRAIL];
