//! One `take <name>` of a wreck piece walks there and takes it, even when the
//! walk is woken on the way (it used to take a second `take`). Since round
//! eight the wagon lies on the landing and the parts on the plain below, so no
//! part lies on this walk any more: what woke it is not asserted.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

/// Stand the fighter on the floor at a map point (metres), wherever a walk
/// would or would not have ended.
fn stand(s: &mut Session, x: i32, z: i32) {
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::from_int(x).sub(o.x),
        Fx::from_int(200),
        Fx::from_int(z).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    s.stand_at(x as f32, y.to_f32_for_render(), z as f32);
    s.run("step 2");
    // The teleport shows the fighter things new to them; a walk is not to be
    // cut short by the first sight of the cage's morph.
    s.run("wake -new -seen");
}

#[test]
fn one_take_of_a_piece_walks_and_takes_it_though_a_part_wakes_the_walk() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    // Placed, not walked to: on the landing, 7 m from the maul.
    stand(&mut s, -24, 31);
    let said = s.run("take maul");
    assert!(said.contains("going for the wheelwright's maul"), "{said}");
    let gear = s.run("gear");
    assert!(gear.contains("maul on lmb"), "{said}\n{gear}");
    let said = s.run("take mail coat");
    let gear = s.run("gear");
    assert!(gear.contains("mail coat: turns"), "{said}\n{gear}");
}
