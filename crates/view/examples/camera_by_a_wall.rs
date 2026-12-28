//! **What the drawn camera does with a fighter backed against a wall or a low
//! top**, as numbers: for every box of the training yard, a fighter stands just
//! outside each of its sides, looking away from it, and the arm's length is
//! printed for the worst.
//!
//! ```text
//! cargo run --release -p view --example camera_by_a_wall -- [gap metres] [course number]
//! ```

use sim::{Class, Fx, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let gap: f32 = args.first().and_then(|a| a.parse().ok()).unwrap_or(0.8);
    let course: usize = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    let w = World::yard([Class::Champion; 1], course);
    let ground = w.terrain();
    let f = |v: Fx| v.raw() as f32 / 65536.0;
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let mut rows: Vec<(f32, f32, String)> = Vec::new();
    let mut inside = 0;
    let at = w.players[0].pos;
    for s in ground.solids() {
        let (lo, hi) = (
            [f(s.min.x), f(s.min.y), f(s.min.z)],
            [f(s.max.x), f(s.max.y), f(s.max.z)],
        );
        // Near the fighter's start, so the yard's own boxes and nobody else's.
        if (lo[0] - f(at.x)).abs() > 40.0 || (lo[2] - f(at.z)).abs() > 40.0 {
            continue;
        }
        let height = hi[1] - lo[1];
        let mid = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
        // A side's middle, and the way out of it: -x, +x, -z, +z.
        for (k, (dx, dz)) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            let edge = [
                mid[0] + dx * (hi[0] - lo[0]) * 0.5,
                mid[1] + dz * (hi[2] - lo[2]) * 0.5,
            ];
            let stand = [edge[0] + dx * gap, edge[1] + dz * gap];
            let feet = f(ground.floor_below(V3::new(fx(stand[0]), fx(hi[1] + 2.0), fx(stand[1]))));
            // Standing on the floor beside it, not on it.
            if feet > lo[1] + 0.3 && feet >= hi[1] - 0.05 {
                continue;
            }
            // Looking away from the box, so it is behind the fighter.
            let yaw = dz.atan2(dx);
            let mut rig = CameraRig::new(RigConfig::default());
            let around = Surroundings {
                arena: ground,
                ..Default::default()
            };
            let player = [stand[0], feet, stand[1]];
            let mut fr = None;
            for _ in 0..90 {
                fr = Some(rig.update_around(1.0 / 60.0, player, yaw, 0.0, around));
            }
            let fr = fr.unwrap();
            // Is the eye inside a box?
            if ground.solids().any(|s| {
                (f(s.min.x)..f(s.max.x)).contains(&fr.eye[0])
                    && (f(s.min.y)..f(s.max.y)).contains(&fr.eye[1])
                    && (f(s.min.z)..f(s.max.z)).contains(&fr.eye[2])
            }) {
                inside += 1;
            }
            let arm = ((fr.eye[0] - player[0]).powi(2)
                + (fr.eye[1] - feet - 0.9).powi(2)
                + (fr.eye[2] - player[2]).powi(2))
            .sqrt();
            rows.push((
                arm,
                height,
                format!(
                    "box {:.0},{:.0} {:.1} m high, side {k}: arm {arm:.2} m, eye {:.1} m up; stand {:.2},{:.2} yaw {yaw:.3}",
                    mid[0],
                    mid[1],
                    height,
                    fr.eye[1] - feet,
                    stand[0],
                    stand[1]
                ),
            ));
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let short = rows.iter().filter(|r| r.0 < 2.5).count();
    println!(
        "{} stands, {short} with the arm under 2.5 m (the full arm is about 9 m), {inside} with the eye inside a box",
        rows.len()
    );
    for r in rows
        .iter()
        .filter(|r| r.2.starts_with("box 3,-9 ") || r.2.starts_with("box 0,-15 1.2"))
        .take(6)
    {
        println!("  {}", r.2);
    }
}
