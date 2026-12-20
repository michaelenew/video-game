//! **Round 10's pictures, from the Novice's own camera** (`docs/world/water10/
//! README.md`): `cargo run --release -p play --example shots10 -- DIR`
//! writes the quick eye's picture of each place, standing the Novice there
//! (swimming where the place is water over a head) and looking where the
//! table says: `name x z yaw pitch`, yaw 0 toward +x and 90 toward +z.

use sim::fixed::Fx;
use sim::math::V3;

/// `(file, x, z, yaw, pitch, in deep water)`.
const SHOTS: [(&str, f32, f32, f32, f32, bool); 6] = [
    ("1a_swimming_to_the_apron", 17.0, 500.0, 90.0, 4.0, true),
    ("1b_climbing_onto_the_apron", -5.5, 531.5, 75.0, -3.0, false),
    (
        "2a_the_way_back_up_from_the_plain",
        -61.0,
        80.0,
        239.0,
        14.0,
        false,
    ),
    (
        "2b_the_way_back_up_from_the_third_terrace",
        -62.0,
        64.0,
        232.0,
        20.0,
        false,
    ),
    (
        "3_the_approach_with_the_rubble",
        -20.0,
        480.0,
        80.0,
        6.0,
        false,
    ),
    ("3b_the_approach_closer", 6.0, 505.0, 100.0, 8.0, false),
];

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("a directory for the pictures");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, x, z, yaw, pitch, deep) in SHOTS {
        let mut s = play::Session::new();
        s.set_shots(&dir);
        s.run("start underfall novice");
        s.run("wake -new -seen -heard");
        s.world_mut().bred.on = false;
        let o = s.world().map_origin();
        let probe = V3::new(
            Fx::ratio((x * 100.0) as i32, 100).sub(o.x),
            Fx::from_int(60).sub(o.y),
            Fx::ratio((z * 100.0) as i32, 100).sub(o.z),
        );
        let ground = s.world().terrain();
        let mut y = ground.ground_under(probe).add(o.y).to_f32_for_render();
        if deep {
            let d = ground.water_depth_at(probe.x, probe.z).unwrap();
            y = ground
                .relief_at(probe.x, probe.z)
                .add(d)
                .add(o.y)
                .sub(sim::tuning::water_float())
                .to_f32_for_render();
        }
        s.stand_at(x, y, z);
        s.run("step 2");
        s.run(&format!("look {yaw} {pitch}"));
        s.run("step 40");
        let said = s.run("eye 960x540");
        let from = said.trim().trim_start_matches("eye: ").to_string();
        let to = format!("{dir}/{name}.png");
        if std::fs::copy(&from, &to).is_err() {
            println!("{name}: {said}");
        } else {
            println!("{name}: {to}");
        }
    }
}
