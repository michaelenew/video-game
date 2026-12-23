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

/// Turn to look at a piece that lies about.
fn glance(s: &mut Session, name: &str) {
    let o = s.world().map_origin();
    let at = sim::wreck::ground(s.world())
        .into_iter()
        .find(|(p, _)| p.name().contains(name))
        .map(|(_, at)| at.add(o))
        .expect("it lies there");
    let f = |v: Fx| v.to_f32_for_render();
    s.run(&format!("look at {:.1} {:.1}; step 20", f(at.x), f(at.z)));
    println!("{}", s.run("obs"));
}

#[test]
fn one_take_of_a_piece_walks_and_takes_it_though_a_part_wakes_the_walk() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    // Placed, not walked to: on the landing, 13 m from the spear.
    stand(&mut s, -24, 31);
    // The maul is behind the wagon and has never been on the screen: not told, not taken
    // (it was, at anything under twelve metres, until 2026-12-23).
    let said = s.run("take maul");
    assert!(said.contains("nothing_near"), "{said}");
    glance(&mut s, "spear");
    let said = s.run("take spear");
    assert!(said.contains("going for the guard's spear"), "{said}");
    let gear = s.run("gear");
    assert!(gear.contains("spear on lmb"), "{said}\n{gear}");
    glance(&mut s, "mail coat");
    let said = s.run("take mail coat");
    let gear = s.run("gear");
    assert!(gear.contains("mail coat: turns"), "{said}\n{gear}");
}
