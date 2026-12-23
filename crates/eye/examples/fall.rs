//! **A bred creature dying**, as the testers' picture draws it: eight frames of
//! its fall, ten apart, to `target/fall_U<kind>_<n>.png`.
//!
//! ```text
//! cargo run --release -p eye --example fall -- 14 25 0
//! ```

use sim::{Class, Fx, Input, V3, World};

fn main() {
    let kinds: Vec<usize> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    for kind in kinds {
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 9);
        for _ in 0..40 {
            w.advance([Input::default(); 2]);
        }
        let Some(slot) = w.bred.slot_of(kind) else {
            println!("U{kind:02} did not wake");
            continue;
        };
        // Looked at from the side.
        let l = w.bred.live[slot];
        let across = V3::from_turns(l.facing().add(Fx::ratio(1, 4)));
        let me = l.pos().add(across.scale(Fx::from_int(9)));
        let y = w
            .terrain()
            .ground_under(me.add(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO)));
        w.bred.hurt(slot, 100_000);
        let to = l.pos().sub(me);
        let yaw = sim::math::atan2_turns(to.z, to.x).raw() as f32 / 65536.0 * 360.0;
        let mut opts = eye::Options::new(420, 200);
        opts.look = Some(eye::Look::degrees(yaw, -8.0));
        opts.overlay = false;
        for shot in 0..8 {
            w.players[0].pos = V3::new(me.x, y, me.z);
            w.players[0].health = 1000;
            let out = format!("target/fall_U{kind:02}_{shot}.png");
            eye::draw_with(&w, 0, &opts)
                .write_png(&out)
                .expect("writing the png");
            for _ in 0..10 {
                w.advance([Input::default(); 2]);
            }
        }
        println!("target/fall_U{kind:02}_0..7.png");
    }
}
