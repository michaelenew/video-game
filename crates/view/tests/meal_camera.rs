//! The endpoints the regular camera cleared need not be the intermediate
//! point chosen during a meal. Exercise the actual geometry check.
#[test]
fn the_close_up_cannot_move_the_eye_into_a_solid_or_below_ground() {
    use sim::{Class, World};
    use view::camera::clear_eye;
    let world = World::with_classes([Class::Champion; 2]);
    let arena = world.terrain();
    assert!(clear_eye([0., 30., 0.], &arena));
    assert!(!clear_eye([0., -1., 0.], &arena));
    let solid = arena.solids().next().expect("an obstacle");
    let middle = solid.min.add(solid.max).scale(sim::Fx::ratio(1, 2));
    let inside = [middle.x, middle.y, middle.z].map(sim::Fx::to_f32_for_render);
    assert!(!clear_eye(inside, &arena));
}
