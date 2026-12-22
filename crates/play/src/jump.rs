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

/// **The highest edge a class gets onto with a held jump**, metres above the
/// ground it jumps from: the measured jump's top, and over that the hands'
/// reach for an edge (`sim::state` catches one whose top is between
/// `ledge_reach_low` and `ledge_reach_high` over the feet of a body no longer
/// rising), from which a pull-up climbs on to it. Only the top of something
/// solid with a clear face and room to stand: land too steep to walk is a
/// slope, not an edge. `the_hands_take_a_jump_to_the_catch_limit` runs it.
pub(crate) fn catch_rise(class: Class) -> f32 {
    rise(class) + crate::m(sim::tuning::ledge_reach_high())
}

/// **How high a class gets, as every reply says it.** The catch limit is cut
/// to the tenth below, so what is told is never more than the body makes.
pub(crate) fn words(class: Class) -> String {
    format!(
        "a held jump clears {:.1} m, and the hands catch an edge up to {:.1} m",
        rise(class),
        (catch_rise(class) * 10.0).floor() / 10.0
    )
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

    /// The limit told is the body's: on the range's tower (12 m to its top, a
    /// clean face), a fighter standing that far under the top jumps, catches
    /// and pulls up from just inside the limit, and not from just past it.
    #[test]
    fn the_hands_take_a_jump_to_the_catch_limit() {
        use sim::arena::ArenaId;
        use sim::fixed::Fx;
        use sim::{Input, V3, World};
        // Looking -z, into the tower's north face at z = 6.
        const SOUTH: u16 = 49152;
        let up = |class: Class, h: f32| {
            let mut w = World::versus_in([class; 2], ArenaId::RANGE);
            let p = &mut w.players[0];
            let top = Fx::from_int(12);
            let under = Fx::from_raw((h * 65536.0) as i32);
            p.pos = V3::new(Fx::from_int(20), top.sub(under), Fx::ratio(655, 100));
            p.vel = V3::ZERO;
            p.grounded = true;
            w.players[1].pos = V3::new(Fx::from_int(-100), Fx::ZERO, Fx::ZERO);
            for i in 0..240 {
                let jump = if i < 60 { Input::SPACE } else { 0 };
                w.advance([Input::aimed(Input::W | jump, SOUTH), Input::default()]);
                let p = w.players[0];
                if p.grounded && i > 10 {
                    return p.pos.y == top;
                }
            }
            false
        };
        for c in ALL_CLASSES {
            let limit = (catch_rise(c) * 10.0).floor() / 10.0;
            assert!(up(c, limit), "{c:?} does not get up {limit} m");
            assert!(up(c, rise(c) + 0.3), "{c:?} misses just over its jump");
            assert!(!up(c, catch_rise(c) + 0.15), "{c:?} gets up past {limit} m");
        }
    }
}
