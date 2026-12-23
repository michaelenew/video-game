//! **The swim with `water_fight` off**: a swimmer moves and does nothing else,
//! as it was before 2026-12-22. A program of its own because a knob is the
//! whole process's.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::oven::{self, Scalar};
use sim::{Fx, Input, V3, World, tuning, valley, water};

#[test]
fn a_swimmer_cannot_attack_dodge_or_jump_with_the_knob_off() {
    oven::set_scalar(Scalar::WaterFight, 0);
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let f = |v: Fx| v.to_f32_for_render();
    let north = sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16;
    for class in MOVERS {
        let mut w = World::arrive(
            [class, class],
            valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        let p = &mut w.players[0];
        p.pos = V3::new(fx(0.0), fx(-1.3), fx(420.0));
        p.vel = V3::ZERO;
        for _ in 0..90 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        assert!(water::afloat(&w.players[0], &w.terrain()));
        let y = w.players[0].pos.y;
        // Every click and ability key, a dodge, and a jump, held.
        let all = Input::LEFT
            | Input::RIGHT
            | Input::SPECIAL
            | Input::SHIFT
            | Input::W
            | Input::SPACE
            | Input::MECHANIC
            | Input::MIDDLE
            | Input::SIDE_A
            | Input::SIDE_B
            | Input::KEY_F
            | Input::KEY_R;
        let mut max_speed = 0.0f32;
        let mut peak = f(y);
        for frame in 0..180u32 {
            // Press and release so every edge is seen.
            let keys = if frame % 4 < 2 { all } else { Input::W };
            let from = w.players[0].pos;
            w.advance([Input::looking_at(keys, north, 0), Input::new(0)]);
            let p = &w.players[0];
            assert!(
                p.action.actionable(),
                "{class:?}: began something at frame {frame}: {:?}",
                p.action
            );
            max_speed = max_speed.max(f(p.pos.sub(from).flat_len()) * 60.0);
            peak = peak.max(f(p.pos.y));
        }
        let swim = f(tuning::move_speed().mul(tuning::water_swim_speed()));
        assert!(max_speed < swim + 0.5, "{class:?}: moved at {max_speed}");
        assert!(
            peak < f(y) + 0.3,
            "{class:?}: jumped to {peak} from {}",
            f(y)
        );
    }
}
