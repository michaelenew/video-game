//! **What a class's jump is, measured by running it** (not written down): the
//! `sim::fightspace::full_jump` recipe, the way the course tests size their
//! hops. The reach grid (`reach.rs`) and the planner's search for a top to hop to
//! (`path.rs`) both ask here, so they agree with each other and with the body.

use std::sync::OnceLock;

use sim::Class;
use sim::class::ALL_CLASSES;

/// How high a class's feet get off flat ground with the jump held to its top,
/// metres.
pub(crate) fn rise(class: Class) -> f32 {
    static RISES: OnceLock<Vec<(Class, f32)>> = OnceLock::new();
    RISES
        .get_or_init(|| {
            ALL_CLASSES
                .iter()
                .map(|&c| (c, sim::fightspace::full_jump(c).to_f32_for_render()))
                .collect()
        })
        .iter()
        .find(|(c, _)| *c == class)
        .map_or(3.9, |(_, r)| *r)
}

/// The rise the planner looks for a landing at: a hand under what the body
/// makes, because the top of a jump is not a place to stand.
pub(crate) fn landing_rise(class: Class) -> f32 {
    rise(class) - 0.3
}
