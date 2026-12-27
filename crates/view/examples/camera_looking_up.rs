//! **What the arm does as the player looks up**, on open ground with nothing
//! near, and beside one of the Underfall's bodies: arm length, how far the rig
//! has gone first-person (`Framing::first_person`), how much of the body is
//! taken away, and the eye's height.
//!
//! ```text
//! cargo run --release -p view --example camera_looking_up
//! ```

use sim::{Class, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn row(label: &str, ground: &sim::arena::Terrain, player: [f32; 3], yaw: f32) {
    println!("{label}");
    for pitch in [-0.3f32, 0.0, 0.05, 0.1, 0.15, 0.2, 0.3, 0.5] {
        let mut rig = CameraRig::new(RigConfig::default());
        let around = Surroundings {
            arena: *ground,
            ..Default::default()
        };
        let mut fr = None;
        for _ in 0..90 {
            fr = Some(rig.update_around(1.0 / 60.0, player, yaw, pitch, around));
        }
        let fr = fr.unwrap();
        let arm = ((fr.eye[0] - player[0]).powi(2)
            + (fr.eye[1] - player[1] - 0.9).powi(2)
            + (fr.eye[2] - player[2]).powi(2))
        .sqrt();
        println!(
            "  look {pitch:+.2} rad: arm {arm:.1} m, eye {:.1} m up, first-person {:.2}, body taken away {:.2}",
            fr.eye[1] - player[1],
            fr.first_person,
            fr.hidden
        );
    }
}

fn main() {
    let w = World::yard([Class::Champion; 1], 0);
    let at = w.players[0].pos;
    let f = |v: sim::Fx| v.raw() as f32 / 65536.0;
    let ground = w.terrain();
    let feet = f(ground.floor_below(V3::new(at.x, at.y.add(sim::Fx::from_int(3)), at.z)));
    row(
        "open ground (the training yard's start, nothing near)",
        &ground,
        [f(at.x), feet, f(at.z)],
        0.0,
    );
}
