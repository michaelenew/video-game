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

#[cfg(test)]
mod tests {
    use super::*;

    /// The jump the grid and the planner ask is the class's own, run.
    #[test]
    fn the_rise_is_the_measured_full_jump() {
        // The movers: the Bulwark is not one (CLAUDE.md), and jumps 2.7 m.
        for c in sim::class::MOVERS {
            let run = sim::fightspace::full_jump(c).to_f32_for_render();
            assert_eq!(rise(c), run, "{c:?}");
            assert!(rise(c) > 3.5, "{c:?} jumps {}", rise(c));
        }
        // A Dual mage springs higher than a Champion walks up.
        assert!(rise(Class::DualMage) > rise(Class::Champion) + 1.0);
    }
}
