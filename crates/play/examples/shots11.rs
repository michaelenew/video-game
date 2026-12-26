//! **Round 11's pictures, from the Novice's own camera** (`docs/world/line11/
//! README.md`): `cargo run --release -p play --example shots11 -- DIR`
//! writes the quick eye's picture of each place, standing the Novice there
//! (swimming where the place is water over a head) and looking where the
//! table says: `name x z yaw pitch`, yaw 0 toward +x and 90 toward +z.

use sim::fixed::Fx;
use sim::math::V3;

/// `(file, x, z, yaw, pitch, in deep water)`.
const SHOTS: [(&str, f32, f32, f32, f32, bool); 11] = [
    ("1_the_line_from_the_basin", -30.0, 204.0, 90.0, 1.0, false),
    (
        "2a_from_the_old_dead_end_toward_the_fall",
        -40.0,
        380.0,
        78.0,
        3.0,
        false,
    ),
    (
        "2b_from_the_old_dead_end_the_land_ahead",
        -40.0,
        380.0,
        86.0,
        0.0,
        false,
    ),
    ("3_arriving_at_the_apron", -12.0, 522.0, 52.0, 3.0, false),
    (
        "4a_the_rubble_from_the_end_of_the_way",
        -14.0,
        520.0,
        137.0,
        4.0,
        false,
    ),
    ("4b_the_rubble_framed", -14.0, 520.0, 143.0, 5.0, false),
    (
        "4c_the_rubble_from_the_water",
        -72.0,
        572.0,
        132.0,
        6.0,
        true,
    ),
    ("4d_the_rubble_close", -88.0, 588.0, 132.0, 8.0, true),
    (
        "5a_the_stair_from_the_basin",
        -34.0,
        90.0,
        230.0,
        9.0,
        false,
    ),
    (
        "5b_the_stair_from_the_west",
        -56.0,
        84.0,
        300.0,
        14.0,
        false,
    ),
    ("5c_the_foot_of_the_stair", -40.0, 82.0, 270.0, 14.0, false),
];

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("a directory for the pictures");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, x, z, yaw, pitch, deep) in SHOTS {
        let mut s = play::Session::new();
        s.set_shots(std::env::temp_dir().join("shots11"));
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
            let d = ground
                .water_depth_at(sim::atlas::lower_land(probe.x, probe.z))
                .unwrap();
            y = ground
                .relief_at(sim::atlas::lower_land(probe.x, probe.z))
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
