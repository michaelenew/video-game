//! Frame the actual hunter over the middle of a downhill rush. The same
//! camera should let the hunter read the warning, keep the silhouette
//! and clear the view without moving the eye or the reticle.
use sim::breed::{build::MoveKind, homes::FIRST_HUNT, world};
use sim::{Class, Fx, V3, World};
use view::{CameraRig, camera::sight::Sightline, math};

#[test]
fn a_tell_behind_the_local_player_dims_only_while_the_two_line_up() {
    let mut w = World::versus_in([Class::Champion], sim::arena::ArenaId::PROVING_GROUND);
    let mut camera = CameraRig::new(Default::default());
    let feet = [0.; 3];
    let dt = 1. / 60.;
    let frame = camera.update(dt, feet, 0., 0.);
    let baseline = frame;
    let mut shade = Sightline::default();
    let moves = world::moves_of(FIRST_HUNT).0;
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Charge).map(|s| (i, s)))
        .unwrap();
    let mut animal = world::Live {
        kind: FIRST_HUNT as u8,
        index: index as u8,
        health: 100,
        act: 3,
        act_a: (m.startup / 2) as i16,
        dist: m.reach.raw(),
        ..world::Live::EMPTY
    };
    let mut boxes = [world::PartBox {
        axes: [V3::ZERO; 3],
        name: "",
        centre: V3::ZERO,
        half: V3::ZERO,
    }; sim::beast::MAX_PARTS];
    let count = world::boxes(&animal, 0, V3::ZERO, &mut boxes);
    let face = boxes[..count]
        .iter()
        .find(|b| b.name == "head")
        .unwrap()
        .centre;
    let line = math::sub([0., 1., 0.], frame.eye);
    let behind = math::add(frame.eye, math::scale(line, 3.));
    let raw = |x: f32| (x * 65536.).round() as i32;
    animal.x = raw(behind[0]) - face.x.raw();
    animal.y = raw(behind[1]) - face.y.raw();
    animal.z = raw(behind[2]) - face.z.raw();
    w.bred.on = true;
    w.bred.live[0] = animal;
    for _ in 0..20 {
        let before = shade.dim();
        shade.update(dt, &frame, feet, &w);
        assert!((before..=before + 0.21).contains(&shade.dim()));
    }
    assert!((0.65..=0.73).contains(&shade.dim()));
    // A sideways step lets the local silhouette return, not all at once.
    w.bred.live[0].x += raw(line[2]);
    w.bred.live[0].z -= raw(line[0]);
    for _ in 0..60 {
        let before = shade.dim();
        shade.update(dt, &frame, feet, &w);
        assert!((before - 0.1..=before).contains(&shade.dim()));
    }
    assert_eq!(shade.dim(), 0.);
    assert_eq!(frame, baseline);
    assert_eq!(camera.update(dt, feet, 0., 0.), baseline);
    assert!(Fx::from_raw(animal.y) < Fx::ZERO);
}
