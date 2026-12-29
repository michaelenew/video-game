//! **When a burrower's body meets the surface** (`breed::quarry`): hidden
//! pieces do not meet a fighter's attack, and a piece starts to meet it only
//! when its collision ball reaches above the ground.
//!
//! The quarry keeps its movement and surfacing phase in its own creature
//! record. This module supplies the shared, small geometric rule for whether
//! one of its body balls has emerged; it does not keep a second position or
//! depend on render state.

use crate::fixed::Fx;
use crate::math::{V3, wide_flat_dist};

/// Whether a body ball reaches the open air above `ground`.
///
/// Equality is still buried: a ball tangent to the ground has no exposed
/// volume to hit. `Fx` arithmetic keeps this decision identical in rollback
/// and on both peers.
pub fn reaches_surface(centre: V3, radius: Fx, ground: Fx) -> bool {
    centre.y.add(radius) > ground
}

/// Advance an underground root toward a target, stopping at `clearance`.
///
/// The quarry wants to break out near a fighter, not travel through them and
/// turn around after a later frame. This clamps the step to the remaining
/// distance, preserving the root's height for the caller to settle on its
/// ground. A target already inside the clearance is left to the state machine
/// to handle as a surfacing cue.
pub fn approach(root: V3, target: V3, step: Fx, clearance: Fx) -> V3 {
    let distance = wide_flat_dist(root, target);
    let travel = step
        .max(Fx::ZERO)
        .min(distance.sub(clearance).max(Fx::ZERO));
    if travel == Fx::ZERO || distance == Fx::ZERO {
        return root;
    }
    // Round the remaining offset toward the target. Dividing the travel
    // by the full distance first could truncate it to zero on the final
    // step, leaving the tail permanently outside its surfacing radius.
    let remaining = i64::from(distance.sub(travel).raw());
    let next = |from: Fx, to: Fx| {
        let delta = i64::from(from.raw()) - i64::from(to.raw());
        let offset = delta * remaining / i64::from(distance.raw());
        Fx::from_raw((i64::from(to.raw()) + offset) as i32)
    };
    V3::new(next(root.x, target.x), root.y, next(root.z, target.z))
}
