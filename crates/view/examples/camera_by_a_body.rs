//! **What the drawn camera does with a fighter at sword reach of one of the
//! Underfall's bred bodies**, as numbers: for eight ways the fighter may face,
//! how far back the eye ends up, and whether it ended inside the body.
//!
//! ```text
//! cargo run --release -p view --example camera_by_a_body -- <kind> [metres]
//! ```

use sim::{Class, Fx, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind: usize = args.first().and_then(|k| k.parse().ok()).unwrap_or(25);
    let gap: f32 = args.get(1).and_then(|k| k.parse().ok()).unwrap_or(2.0);
    // 100 and up is a creature of the herd, by species number.
    if kind >= 100 {
        return creature(kind - 100, gap);
    }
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
        "kind {kind}: {:.1} m long, {:.1} m high, {n} balls, centre {:.1},{:.1},{:.1}",
        f(length),
        f(height),
        f(middle.x),
        f(middle.y),
        f(middle.z)
    );
    let inside = |p: [f32; 3]| {
        balls[..n].iter().any(|(c, r)| {
            let d = ((p[0] - f(c.x)).powi(2) + (p[1] - f(c.y)).powi(2) + (p[2] - f(c.z)).powi(2))
                .sqrt();
            d < f(*r)
        })
    };
    let ground = w.terrain();
    // Every place the fighter could stand at sword reach, and every way they
    // could look: where the eye is inside the body, or the body is between the
    // eye and the fighter.
    let (mut inside_it, mut between, mut total) = (0, 0, 0);
    for ring in [gap, gap + 1.5, gap + 3.0] {
        for b in 0..24 {
            let bearing = b as f32 * std::f32::consts::TAU / 24.0;
            let mut stand = [f(middle.x), f(middle.z)];
            let mut away = 0.0;
            while balls[..n].iter().any(|(c, r)| {
                let d = ((stand[0] - f(c.x)).powi(2) + (stand[1] - f(c.z)).powi(2)).sqrt();
                d < f(*r) + ring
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
            for k in 0..8 {
                let yaw = k as f32 * std::f32::consts::TAU / 8.0;
                let mut rig = CameraRig::new(RigConfig::default());
                let around = Surroundings {
                    arena: ground,
                    ..Default::default()
                };
                let mut framing = None;
                for _ in 0..90 {
                    framing = Some(rig.update_around(1.0 / 60.0, player, yaw, 0.0, around));
                }
                let fr = framing.unwrap();
                total += 1;
                if inside(fr.eye) {
                    inside_it += 1;
                }
                // The line from the eye to the fighter's middle, in tenths of a metre.
                let to = [player[0], feet + 0.9, player[2]];
                let len = ((to[0] - fr.eye[0]).powi(2)
                    + (to[1] - fr.eye[1]).powi(2)
                    + (to[2] - fr.eye[2]).powi(2))
                .sqrt();
                let steps = (len * 10.0) as usize;
                if (1..steps).any(|s| {
                    let u = s as f32 / steps as f32;
                    inside([
                        fr.eye[0] + (to[0] - fr.eye[0]) * u,
                        fr.eye[1] + (to[1] - fr.eye[1]) * u,
                        fr.eye[2] + (to[2] - fr.eye[2]) * u,
                    ])
                }) {
                    between += 1;
                }
            }
        }
    }
    println!(
        "{total} stands and looks: the eye is inside the body in {inside_it}, the body is between the eye and the fighter in {between}"
    );
}

/// The same for a creature of `World::monsters`, which the camera is told of.
fn creature(species: usize, gap: f32) {
    let mut w = World::hunt_of([Class::Champion; 1], sim::species::SpeciesId(species as u8));
    for _ in 0..90 {
        w.advance([Default::default(); 1]);
    }
    let Some(beast) = w.monsters.iter().flatten().next().copied() else {
        println!("no creature");
        return;
    };
    let f = |v: Fx| v.raw() as f32 / 65536.0;
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    println!(
        "species {species}: at {:.1},{:.1},{:.1}",
        f(beast.pos.x),
        f(beast.pos.y),
        f(beast.pos.z)
    );
    let ground = w.terrain();
    // Every place on rings round it the fighter could stand at sword reach,
    // and every way they could be looking: the worst few.
    let mut worst: Vec<(f32, f32, f32, f32, f32)> = Vec::new();
    for ring in [gap, gap + 1.5, gap + 3.0] {
        for b in 0..24 {
            let bearing = b as f32 * std::f32::consts::TAU / 24.0;
            // Out from the middle until clear of the body by `ring`.
            let mut stand = [f(beast.pos.x), f(beast.pos.z)];
            let mut away = 0.0;
            while beast.contains(
                V3::new(fx(stand[0]), beast.pos.y.add(fx(1.0)), fx(stand[1])),
                fx(ring),
            ) && away < 40.0
            {
                stand = [
                    stand[0] + bearing.cos() * 0.1,
                    stand[1] + bearing.sin() * 0.1,
                ];
                away += 0.1;
            }
            let feet = f(ground.floor_below(V3::new(
                fx(stand[0]),
                beast.pos.y.add(Fx::from_int(3)),
                fx(stand[1]),
            )));
            let player = [stand[0], feet, stand[1]];
            for k in 0..8 {
                let yaw = k as f32 * std::f32::consts::TAU / 8.0;
                let mut rig = CameraRig::new(RigConfig::default());
                let beasts = w.monsters;
                let around = Surroundings {
                    beasts: &beasts,
                    arena: ground,
                    ..Default::default()
                };
                let mut framing = None;
                for _ in 0..90 {
                    framing = Some(rig.update_around(1.0 / 60.0, player, yaw, 0.0, around));
                }
                let fr = framing.unwrap();
                // What a wall alone does, with the creature taken away.
                let mut bare = CameraRig::new(RigConfig::default());
                let nobody = Surroundings {
                    arena: ground,
                    ..Default::default()
                };
                for _ in 0..90 {
                    bare.update_around(1.0 / 60.0, player, yaw, 0.0, nobody);
                }
                // How much of the arm the creature took from what the walls left.
                let by_it = bare.arm_fraction() - rig.arm_fraction();
                worst.push((
                    by_it,
                    ring,
                    bearing.to_degrees(),
                    yaw.to_degrees(),
                    fr.eye[1] - feet,
                ));
            }
        }
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    let bad = worst.iter().filter(|w| w.0 > 0.1).count();
    println!(
        "{bad} of {} stands and looks have the arm shortened by the creature by a tenth or more",
        worst.len()
    );
    for (arm, ring, bearing, yaw, up) in worst.iter().take(8) {
        println!(
            "the creature takes {arm:.2} of the arm: {ring:.1} m off it, on its {bearing:.0} deg side, looking {yaw:.0} deg, eye {up:.1} m up"
        );
    }
}
