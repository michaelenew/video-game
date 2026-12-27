//! **A low top beside or behind a fighter does not close the camera on them.**
//!
//! The arm stopped at the first step inside a solid, down to a twentieth of
//! its length, so a fighter with a low stack close by had the eye in their
//! chest and their body gone from the screen (the trial's second part). A
//! solid under a fighter's head is looked over, when the arm ends clear above
//! it. A tall wall still holds the arm in, as ever.
//!
//! Every box of the training yard, a fighter just outside each side, looking
//! away from it.

use sim::{Class, Fx, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

/// An arm under this, with a low top the cause, is the fault.
const ARM_FLOOR: f32 = 2.5;

#[test]
fn a_wall_close_behind_does_not_close_the_camera_on_the_fighter() {
    let w = World::yard([Class::Champion; 1], 0);
    let ground = w.terrain();
    let f = |v: Fx| v.raw() as f32 / 65536.0;
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let at = w.players[0].pos;
    let (mut stands, mut short, mut inside) = (0, Vec::new(), 0);
    for gap in [0.3, 0.8, 1.5] {
        for s in ground.solids() {
            let (lo, hi) = (
                [f(s.min.x), f(s.min.y), f(s.min.z)],
                [f(s.max.x), f(s.max.y), f(s.max.z)],
            );
            if (lo[0] - f(at.x)).abs() > 40.0 || (lo[2] - f(at.z)).abs() > 40.0 {
                continue;
            }
            let mid = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
            for (dx, dz) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                let stand = [
                    mid[0] + dx * ((hi[0] - lo[0]) * 0.5 + gap),
                    mid[1] + dz * ((hi[2] - lo[2]) * 0.5 + gap),
                ];
                let feet =
                    f(ground.floor_below(V3::new(fx(stand[0]), fx(hi[1] + 2.0), fx(stand[1]))));
                if feet > lo[1] + 0.3 && feet >= hi[1] - 0.05 {
                    continue;
                }
                let mut rig = CameraRig::new(RigConfig::default());
                let around = Surroundings {
                    arena: ground,
                    ..Default::default()
                };
                let player = [stand[0], feet, stand[1]];
                let mut fr = None;
                for _ in 0..90 {
                    fr = Some(rig.update_around(1.0 / 60.0, player, dz.atan2(dx), 0.0, around));
                }
                let fr = fr.unwrap();
                stands += 1;
                let arm = ((fr.eye[0] - player[0]).powi(2)
                    + (fr.eye[1] - feet - 0.9).powi(2)
                    + (fr.eye[2] - player[2]).powi(2))
                .sqrt();
                if arm < ARM_FLOOR && hi[1] - lo[1] < 1.6 {
                    short.push(format!(
                        "{gap} m off a box at {:.0},{:.0}: {arm:.2}",
                        mid[0], mid[1]
                    ));
                }
                // Inside a solid the camera is held off (`Terrain::seen_around`
                // leaves out a post, a platform or a branch, which are cut away
                // round the line to the fighter instead).
                let eye = V3::new(fx(fr.eye[0]), fx(fr.eye[1]), fx(fr.eye[2]));
                if ground.seen_around(eye, Fx::ONE).any(|s| {
                    eye.y.raw() > s.min.y.raw()
                        && eye.y.raw() < s.max.y.raw()
                        && s.covers_at(eye.x, eye.z, eye.y.clamp(s.min.y, s.max.y), Fx::ZERO)
                }) {
                    inside += 1;
                }
            }
        }
    }
    assert!(stands > 300, "only {stands} stands were tried");
    assert!(
        short.is_empty(),
        "{} of {stands} had the arm under {ARM_FLOOR} m beside a low top: {:?}",
        short.len(),
        &short[..short.len().min(4)]
    );
    assert_eq!(inside, 0, "the eye was put inside a box {inside} times");
}
