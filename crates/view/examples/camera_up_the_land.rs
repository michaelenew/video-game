//! **Looking up on the land of the Underfall's valley**: for stands on level
//! ground, facing up a slope and facing down one, how long the drawn arm is at
//! each look up, and whether the drawn eye or the aimed one ends in the land.
//!
//! ```text
//! cargo run --release -p view --example camera_up_the_land
//! ```

use sim::{Class, Fx, Input, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn main() {
    let mut w = World::arrive(
        [Class::Champion; 2],
        Default::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    let (g, o) = (w.terrain(), w.map_origin());
    let relief =
        |x: f32, z: f32| f(g.relief_at(sim::atlas::lower_land(fx(x).sub(o.x), fx(z).sub(o.z))));
    /// Where a fighter stands and which way he faces: x, z, yaw.
    type Stand = (f32, f32, f32);
    let mut kinds: [(&str, Vec<Stand>); 3] = [
        ("level", Vec::new()),
        ("facing up a slope", Vec::new()),
        ("facing down a slope", Vec::new()),
    ];
    for z in (60..640).step_by(10) {
        for x in (-300..0).step_by(10) {
            let (xf, zf) = (x as f32, z as f32);
            let lz = sim::atlas::lower_land(fx(xf).sub(o.x), fx(zf).sub(o.z));
            if !g.on_land(lz) || g.water_depth_at(lz).is_some() || g.downhill(lz).is_some() {
                continue;
            }
            for k in 0..8 {
                let yaw = k as f32 * std::f32::consts::TAU / 8.0;
                let (c, s) = (yaw.cos(), yaw.sin());
                let ahead = relief(xf + 4.0 * c, zf + 4.0 * s) - relief(xf, zf);
                let behind = relief(xf, zf) - relief(xf - 4.0 * c, zf - 4.0 * s);
                let rise = (ahead + behind) * 0.5;
                // Gentle enough to walk, steep enough to matter: 4 m rise in
                // 8 m is the most (a walk's own limit is about that).
                let at = if rise.abs() < 0.2 {
                    Some(0)
                } else if rise > 1.0 && rise < 3.0 {
                    Some(1)
                } else if rise < -1.0 && rise > -3.0 {
                    Some(2)
                } else {
                    None
                };
                if let Some(i) = at {
                    kinds[i].1.push((xf, zf, yaw));
                }
            }
        }
    }
    for (name, stands) in &kinds {
        let step = (stands.len() / 60).max(1);
        println!("{name}: {} stands, every {step}th", stands.len());
        for pitch in [0.0f32, 0.1, 0.15, 0.3, 0.5] {
            let (mut arms, mut drawn_in, mut aimed_in, mut n) = (Vec::new(), 0, 0, 0);
            for &(x, z, yaw) in stands.iter().step_by(step) {
                let mut v = w.clone();
                let lz = sim::atlas::lower_land(fx(x).sub(o.x), fx(z).sub(o.z));
                let y = g.relief_at(lz);
                {
                    let p = &mut v.players[0];
                    p.pos = V3::new(fx(x).sub(o.x), y, fx(z).sub(o.z));
                    p.vel = V3::ZERO;
                    p.grounded = true;
                }
                let look = Input::looking_at(
                    0,
                    view::aim_from_radians(yaw),
                    view::pitch_from_radians(pitch),
                );
                for _ in 0..5 {
                    v.advance([look, Input::new(0)]);
                }
                let p = v.players[0];
                let mut rig = CameraRig::new(RigConfig::default());
                let around = Surroundings {
                    aloft: f(p.aloft),
                    clear: f(p.clear),
                    arena: v.terrain(),
                    ..Default::default()
                };
                let pos = [f(p.pos.x), f(p.pos.y), f(p.pos.z)];
                let mut fr = None;
                for _ in 0..60 {
                    fr = Some(rig.update_around(1.0 / 60.0, pos, yaw, pitch, around));
                }
                let fr = fr.unwrap();
                let arm = ((fr.eye[0] - pos[0]).powi(2)
                    + (fr.eye[1] - pos[1] - 0.9).powi(2)
                    + (fr.eye[2] - pos[2]).powi(2))
                .sqrt();
                arms.push(arm);
                n += 1;
                let land = f(v
                    .terrain()
                    .relief_at(V3::new(fx(fr.eye[0]), p.pos.y, fx(fr.eye[2]))));
                if fr.eye[1] < land {
                    drawn_in += 1;
                }
                let aimed =
                    sim::camera::eye_under(p.pos, look, p.aloft, p.clear, p.over, &v.terrain());
                if f(aimed.y) < f(v.terrain().relief_at(aimed)) {
                    aimed_in += 1;
                }
            }
            arms.sort_by(|a, b| a.total_cmp(b));
            println!(
                "  look {pitch:+.2}: arm median {:.1} m, shortest {:.1} m; drawn eye in the land {drawn_in}/{n}, aimed eye in the land {aimed_in}/{n}",
                arms[arms.len() / 2],
                arms[0]
            );
        }
    }
}
