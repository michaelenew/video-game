//! **A fighter at sword reach of a big creature keeps the camera behind them.**
//!
//! The rig's arm used to stop at the first step inside a creature's body, so
//! with five metres of animal beside or round the fighter it went to a tenth of
//! its length: the eye on the fighter's back and the screen full of plates
//! (the owner, 2026-12-27). A creature within `camera::CLOSE` is let through
//! now, and drawn away where the arm runs through it (`game::beast::place`).
//!
//! For every place a fighter could stand 2, 3.5 and 5 metres off the body and
//! every way they could look, the arm may not be shorter than it is with the
//! creature taken away, by a tenth of its length or more.

use sim::{Class, Fx, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn arm(world: &World, player: [f32; 3], yaw: f32, with_it: bool) -> f32 {
    let mut rig = CameraRig::new(RigConfig::default());
    let around = Surroundings {
        beasts: if with_it { &world.monsters } else { &[] },
        arena: world.terrain(),
        ..Default::default()
    };
    for _ in 0..90 {
        rig.update_around(1.0 / 60.0, player, yaw, 0.0, around);
    }
    rig.arm_fraction()
}

#[test]
fn a_creature_beside_the_fighter_does_not_take_the_camera_off_their_back() {
    let f = |v: Fx| v.raw() as f32 / 65536.0;
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let mut tried = 0;
    for species in [
        sim::species::SpeciesId::RIDGEBACK,
        sim::species::SpeciesId::MIREBACK,
        sim::species::SpeciesId::BROODMOTHER,
    ] {
        let mut w = World::hunt_of([Class::Champion; 1], species);
        for _ in 0..90 {
            w.advance([Default::default(); 1]);
        }
        let Some(beast) = w.monsters.iter().flatten().next().copied() else {
            continue;
        };
        tried += 1;
        let ground = w.terrain();
        let mut taken = Vec::new();
        for ring in [2.0, 3.5, 5.0] {
            for b in 0..24 {
                let bearing = b as f32 * std::f32::consts::TAU / 24.0;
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
                    let by_it = arm(&w, player, yaw, false) - arm(&w, player, yaw, true);
                    if by_it >= 0.1 {
                        taken.push(format!(
                            "{ring} m off, {b}/24 round, looking {k}/8: {by_it:.2}"
                        ));
                    }
                }
            }
        }
        assert!(
            taken.is_empty(),
            "species {}: the creature took the camera's arm in {} places: {:?}",
            species.0,
            taken.len(),
            &taken[..taken.len().min(5)]
        );
    }
    assert!(tried >= 2, "only {tried} species could be tried");
}
