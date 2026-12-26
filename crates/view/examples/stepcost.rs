//! **What the slope work costs** (2026-12-12): microseconds per simulation
//! step and per camera frame, walking up the Underfall's basin side and back,
//! so the slope band, the one slope limit, the eye's rise and the footing are
//! all on the path. Built in two trees -- the base and this one -- and run
//! alternately by the caller; it knows nothing about either.
//!
//! ```text
//! cargo run --release -p view --example stepcost
//! ```
use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn main() {
    let mut w = World::arrive(
        [Class::Champion, Class::Bulwark],
        Default::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let mut rig = CameraRig::new(RigConfig::default());
    let (mut sim_ns, mut view_ns, mut n) = (0u128, 0u128, 0u32);
    for lap in 0..40 {
        let ground = w.terrain();
        let y = ground.relief_at(sim::atlas::lower_land(fx(140.0), fx(285.0)));
        w.players[0].pos = V3::new(fx(140.0), y, fx(285.0));
        w.players[0].vel = V3::ZERO;
        w.players[0].grounded = true;
        w.players[1].pos = V3::new(fx(220.0), y, fx(285.0));
        for f in 0..120 {
            // Up the slope for the first half, back down for the second.
            let yaw = if f < 60 { -0.077 } else { 3.064 };
            let t0 = std::time::Instant::now();
            w.advance([
                Input::looking_at(
                    Input::W,
                    view::aim_from_radians(yaw),
                    view::pitch_from_radians(0.7),
                ),
                Input::default(),
            ]);
            let t1 = std::time::Instant::now();
            let p = &w.players[0];
            rig.update_around(
                1.0 / 60.0,
                [
                    p.pos.x.to_f32_for_render(),
                    p.pos.y.to_f32_for_render(),
                    p.pos.z.to_f32_for_render(),
                ],
                yaw,
                0.7,
                Surroundings {
                    aloft: p.aloft.to_f32_for_render(),
                    clear: p.clear.to_f32_for_render(),
                    over: p.over,
                    arena: w.terrain(),
                    ..Default::default()
                },
            );
            let t2 = std::time::Instant::now();
            if lap >= 4 {
                sim_ns += (t1 - t0).as_nanos();
                view_ns += (t2 - t1).as_nanos();
                n += 1;
            }
        }
    }
    println!(
        "sim step {:.2} us   camera frame {:.2} us   ({n} frames)",
        sim_ns as f64 / n as f64 / 1000.0,
        view_ns as f64 / n as f64 / 1000.0
    );
}
