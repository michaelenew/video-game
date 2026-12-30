//! `take <name>` takes the named piece when it is within reach, whatever lies
//! nearer (the world's own button takes the nearest, so the tool steps up to
//! it); and it never takes anything else.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn stand(s: &mut Session, x: f32, z: f32) {
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
    let p = V3::new(f(x).sub(o.x), Fx::from_int(200), f(z).sub(o.z));
    let y = s.world().terrain().ground_under(p);
    s.stand_at(x, y.to_f32_for_render(), z);
    s.run("step 30");
}

#[test]
fn a_named_piece_in_reach_is_taken_though_another_is_nearer() {
    for start in ["start underfall novice", "start underfall novice morph"] {
        let mut s = Session::new();
        s.run(start);
        // The boiled jerkin lies at -34,30 and the guard's spear at -37,30:
        // 0.7 m and 2.3 m from here.
        stand(&mut s, -34.7, 30.2);
        let said = s.run("take guard's spear");
        let gear = s.run("gear");
        assert!(gear.contains("spear on lmb"), "{start}: {said}\n{gear}");
        assert!(!gear.contains("jerkin"), "{start}: {said}\n{gear}");
    }
}

#[test]
fn a_named_piece_out_of_reach_takes_nothing() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, -33.5, 30.0);
    let said = s.run("take mail coat");
    let gear = s.run("gear");
    assert!(said.contains("nothing taken"), "{said}");
    assert!(!gear.contains("jerkin"), "{said}\n{gear}");
}

#[test]
fn a_bare_interaction_on_the_summit_ignores_the_remembered_wreck() {
    let mut s = Session::new();
    s.run("start underfall novice morph");
    stand(&mut s, -34.7, 30.2);
    let seen = s.run("look 0 -30; step 30; obs");
    assert!(seen.contains("boiled jerkin"), "{seen}");
    stand(&mut s, -49.7, 574.5);
    let bare = s.run("take");
    assert!(bare.starts_with("error nothing_near"), "{bare}");
    let named = s.run("take jerkin");
    assert!(named.starts_with("error out_of_reach"), "{named}");
}
