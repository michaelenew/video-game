//! **The camera check judges the camera, not the route**
//! (`view::camcheck`, `docs/design/level-design.md`, "The play check").

use sim::{Class, World};
use view::camcheck::{Kind, walk};

fn terrain(name: &str) -> sim::arena::Terrain {
    let a = sim::arena::named(name).expect("a registered arena");
    World::versus_in([Class::Champion; sim::state::MAX_PLAYERS], a.id).terrain()
}

/// The Shrine is an open court, walled low, with four columns the camera
/// passes: a walk across it and a turn at each stop is a clean pass.
#[test]
fn an_open_court_passes() {
    let r = walk(
        &terrain("shrine"),
        &[
            [-11.0, 0.0, 2.0],
            [0.0, -5.0, 2.0],
            [5.0, 5.0, 2.0],
            [-5.0, 8.0, 2.0],
        ],
        &Default::default(),
    );
    assert!(r.passes(), "{}", r.text());
    assert_eq!(r.count(Kind::Jump), 0, "{}", r.text());
}

/// A route drawn through the side of a platform puts the fighter where a
/// body cannot be. Those frames are counted apart and not judged, so a bad
/// route is reported as one rather than as the camera's fault.
#[test]
fn a_route_through_a_solid_is_skipped_not_blamed() {
    // The proving ground's west platform runs x -9 to -5, z -4 to 4, 1.5 m
    // tall; this stop stands on its edge, half inside it.
    let r = walk(
        &terrain("proving_ground"),
        &[[0.0, 0.0, 1.0], [-5.0, 0.0, 1.0]],
        &Default::default(),
    );
    assert!(r.inside > 0, "{}", r.text());
    assert!(r.passes(), "{}", r.text());
}

/// **The Underfall's cliffs keep the camera out**: along the foot of the
/// face, whichever way she looks, the drawn eye is in no rock. They are drawn
/// as sculpted meshes rather than boxes, and were taken for a grown tree's
/// wood, which the camera passes through: the eye sat inside the cliff and a
/// fight beside it was a grey screen (three blind walks, 2026-12-23).
#[test]
fn the_eye_is_never_inside_the_underfalls_rock() {
    use sim::{Fx, V3};
    let ground = terrain("underfall");
    let f = |v: Fx| v.to_f32_for_render();
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let mut stood = 0;
    for step in 0..60 {
        let (x, z) = (-60.0 + step as f32 * 2.0, 69.5);
        let feet = V3::new(
            fx(x),
            ground.relief_at(sim::atlas::lower_land(fx(x), fx(z))),
            fx(z),
        );
        let clear = |at: V3, pad: f32| {
            !ground.around(at, Fx::ONE).any(|s| {
                at.y.raw() > s.min.y.raw()
                    && at.y.raw() < s.max.y.raw()
                    && s.covers_at(at.x, at.z, at.y, fx(pad))
            })
        };
        let chest = V3::new(feet.x, feet.y.add(Fx::ONE), feet.z);
        if !clear(chest, 0.45) {
            continue;
        }
        stood += 1;
        for turn in 0..24 {
            let yaw = turn as f32 * std::f32::consts::TAU / 24.0;
            let mut rig = view::CameraRig::new(view::camera::RigConfig::default());
            let eye = rig
                .update_around(
                    1.0 / 60.0,
                    [f(feet.x), f(feet.y), f(feet.z)],
                    yaw,
                    0.0,
                    view::Surroundings {
                        arena: ground,
                        ..Default::default()
                    },
                )
                .eye;
            // Small loose stones are drawn see-through round the line.
            let at = V3::new(fx(eye[0]), fx(eye[1]), fx(eye[2]));
            let inside = ground.around(at, Fx::ONE).any(|s| {
                s.holds_the_camera()
                    && at.y.raw() > s.min.y.raw()
                    && at.y.raw() < s.max.y.raw()
                    && s.covers_at(at.x, at.z, at.y, Fx::ZERO)
            });
            assert!(
                !inside,
                "at ({x}, {z}) turned {turn}/24 the eye {eye:?} is in rock"
            );
        }
    }
    assert!(stood > 20, "only {stood} places to stand");
}
