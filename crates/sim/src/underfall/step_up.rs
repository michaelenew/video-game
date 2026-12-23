//! **Where a Novice takes its first class** (`World::may_step_up`,
//! `docs/world/systems/top-reward.md`): the first broken rock by the way out,
//! [`summit::BROKEN`]`[0]`, a few metres from where the climb comes out. The
//! rock is the top's own (the Underfall's); this file only reads it, so the
//! stop follows if the rock moves.

use super::{layout, summit};
use crate::arena::cm;
use crate::fixed::Fx;
use crate::math::V3;

/// **The rock's middle**, on the lid's top, map metres.
pub fn rock() -> V3 {
    let r = summit::BROKEN[0];
    V3::new(cm(r.x), cm(layout::SHELF_TOP * 100), cm(r.z))
}

/// **Is this point (map metres, a body's feet) at the stop**: standing on the
/// lid's top or on the rock, no further than `reach` from the rock's middle on
/// the flat. A body still on the climb is under the lid's top.
pub fn at_the_stop(feet: V3, reach: Fx) -> bool {
    let low = rock();
    let top = cm(summit::BROKEN[0].top);
    // A hair under the top is still standing on it.
    let hair = Fx::ONE.raw() / 8;
    let flat = V3::new(feet.x.sub(low.x), Fx::ZERO, feet.z.sub(low.z));
    feet.y.raw() >= low.y.raw() - hair
        && feet.y.raw() <= top.raw() + hair
        && flat.len().raw() <= reach.raw()
}
