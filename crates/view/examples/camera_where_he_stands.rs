//! **Where on the screen the fighter stands** at sword reach of one of the
//! Underfall's bred bodies, looking straight at it, for a few looks up and
//! down. The picture's top is 0 and its bottom 1; the fighter's head and
//! feet are projected through the framing's eye and look.
//!
//! ```text
//! cargo run --release -p view --example camera_where_he_stands -- <kind> [metres]
//! ```

use sim::{Class, Fx, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind: usize = args.first().and_then(|k| k.parse().ok()).unwrap_or(25);
    let gap: f32 = args.get(1).and_then(|k| k.parse().ok()).unwrap_or(2.0);
    let mut w = World::bred_hunt([Class::Champion; 1], kind, 12);
    for _ in 0..90 {
        w.advance([Default::default(); 1]);
    }
    let Some(slot) = w.bred.live.iter().position(|l| l.alive()) else {
        println!("kind {kind} did not wake");
        return;
    };
    let l = w.bred.live[slot];
    let mut balls = [(V3::ZERO, Fx::ZERO); sim::breed::world::MAX_BALLS];
    let n = sim::breed::world::balls(&l, w.frame as i32, w.map_origin(), &mut balls);
    let f = |v: Fx| v.raw() as f32 / 65536.0;
    let middle = sim::breed::world::stands(&l);
    let (length, height) = sim::breed::world::size_of(kind);
    println!(
        "kind {kind}: {:.1} m long, {:.1} m high",
        f(length),
        f(height)
    );
    let ground = w.terrain();
    let cfg = RigConfig::default();
    let tan = (cfg.fov * 0.5).tan();
    println!("vertical field of view {:.0} degrees", cfg.fov.to_degrees());
    for pitch in [-0.3f32, -0.15, 0.0, 0.15, 0.3] {
        let mut rows: Vec<(f32, f32, f32)> = Vec::new();
        for b in 0..24 {
            let bearing = b as f32 * std::f32::consts::TAU / 24.0;
            let mut stand = [f(middle.x), f(middle.z)];
            let mut away = 0.0;
            while balls[..n].iter().any(|(c, r)| {
                let d = ((stand[0] - f(c.x)).powi(2) + (stand[1] - f(c.z)).powi(2)).sqrt();
                d < f(*r) + gap
            }) && away < 40.0
            {
                stand = [
                    stand[0] + bearing.cos() * 0.1,
                    stand[1] + bearing.sin() * 0.1,
                ];
                away += 0.1;
            }
            let feet = f(ground.floor_below(V3::new(
                Fx::from_raw((stand[0] * 65536.0) as i32),
                middle.y.add(Fx::from_int(3)),
                Fx::from_raw((stand[1] * 65536.0) as i32),
            )));
            let player = [stand[0], feet, stand[1]];
            // Facing the body.
            let yaw = (f(middle.z) - stand[1]).atan2(f(middle.x) - stand[0]);
            let mut rig = CameraRig::new(cfg);
            let around = Surroundings {
                arena: ground,
                ..Default::default()
            };
            let mut fr = None;
            for _ in 0..90 {
                fr = Some(rig.update_around(1.0 / 60.0, player, yaw, pitch, around));
            }
            let fr = fr.unwrap();
            let fwd = [
                fr.look_at[0] - fr.eye[0],
                fr.look_at[1] - fr.eye[1],
                fr.look_at[2] - fr.eye[2],
            ];
            let fl = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
            let fwd = [fwd[0] / fl, fwd[1] / fl, fwd[2] / fl];
            // Up, square to forward, toward the sky.
            let dot = fwd[1];
            let up = [-fwd[0] * dot, 1.0 - fwd[1] * dot, -fwd[2] * dot];
            let ul = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2]).sqrt();
            let up = [up[0] / ul, up[1] / ul, up[2] / ul];
            let project = |p: [f32; 3]| {
                let v = [p[0] - fr.eye[0], p[1] - fr.eye[1], p[2] - fr.eye[2]];
                let depth = v[0] * fwd[0] + v[1] * fwd[1] + v[2] * fwd[2];
                let rise = v[0] * up[0] + v[1] * up[1] + v[2] * up[2];
                0.5 - 0.5 * (rise / depth.max(0.01)) / tan
            };
            let head = project([player[0], feet + 1.8, player[2]]);
            let toes = project([player[0], feet, player[2]]);
            let arm = ((fr.eye[0] - player[0]).powi(2)
                + (fr.eye[1] - feet - 0.9).powi(2)
                + (fr.eye[2] - player[2]).powi(2))
            .sqrt();
            rows.push((head, toes, arm));
        }
        rows.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mid = rows[rows.len() / 2];
        let low = rows[rows.len() - 1];
        println!(
            "look {:+.2} rad: median fighter head at {:.2}, feet at {:.2} (arm {:.1} m); lowest feet at {:.2}",
            pitch, mid.0, mid.1, mid.2, low.1
        );
    }
}
