//! **The cues a round of lures leaves in the Underfall**, which the rig
//! reads (`play`'s `lure seen` / `lure reached` lines, `docs/world/lures.md`).
//! Round 1 was cut whole, so there are none: this is the one place a cue is
//! listed when a round has them again.

use std::sync::OnceLock;

use crate::fixed::Fx;
use crate::math::V3;

use super::wreck;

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
const WRECK: [Cue; 1] = [cue(
    "the hulk's roof",
    wreck::HULK.0,
    wreck::HULK_FLOOR + 3,
    wreck::HULK.1 + 2,
    3,
)];

/// **The cart's trail** (F6): the first of the wagon's pieces on the way from
/// the plain's foot of the way down (`cart_trail::PIECES[0]`, (-17, 82) m), on the ground.
const TRAIL: Cue = cue("the cart's trail", -17, 1, 82, 8);

/// Every cue now in the Underfall: the wreck's, the cart's trail's, and the
/// open ground's on the lid (`crate::shelf::open`).
pub fn cues() -> &'static [Cue] {
    static ALL: OnceLock<Vec<Cue>> = OnceLock::new();
    crate::lazy::table(&ALL, || {
        let mut out = CUES.to_vec();
        out.extend(
            crate::shelf::open::spots()
                .into_iter()
                .map(|(name, (x, z), reach)| cue(name, x, super::layout::SHELF_TOP + 1, z, reach)),
        );
        out
    })
}

const CUES: [Cue; 2] = [WRECK[0], TRAIL];
