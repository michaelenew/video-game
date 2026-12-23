//! `do goto` does not path along a lake's bed: water over a head is swum
//! (`sim::water`), and a goto does not swim. The place across it is refused
//! at frame zero, in words, the way a face or a drop is.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn stand(s: &mut Session, x: i32, z: i32) {
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::from_int(x).sub(o.x),
        Fx::from_int(12),
        Fx::from_int(z).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    s.stand_at(x as f32, y.to_f32_for_render(), z as f32);
    s.run("step 2");
}

#[test]
fn a_goal_in_deep_water_is_refused_and_says_so() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, 0, 330);
    let r = s.run("do goto 0 420 60s");
    assert!(r.contains("error not_walkable"), "{r}");
    assert!(r.contains("deep water"), "{r}");
    assert!(!r.contains("woke:"), "no time spent: {r}");
}

#[test]
fn a_goto_never_walks_the_bed_of_the_lake() {
    // The straight line from the shallows to (50, 440) crosses the deep
    // channel; the way round it, by the east strip's dry ground, is 1.4 times
    // as long. Asked every three seconds, the walker is never over a head.
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, 0, 330);
    s.run("wake -new -seen -heard");
    let deep = sim::tuning::water_swim_from();
    let mut arrived = false;
    for _ in 0..60 {
        let r = s.run("do goto 50 440 3s");
        let w = s.world();
        let p = w.players[0].pos;
        let d = w.terrain().water_depth_at(p.x, p.z);
        assert!(d.is_none_or(|d| d.raw() < deep.raw()), "in deep water: {r}");
        if r.contains("woke: arrived") {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "never arrived");
}

#[test]
fn a_body_afloat_is_said_to_swim_not_to_be_in_the_air() {
    let mut s = Session::new();
    s.run("start underfall novice");
    stand(&mut s, 0, 420);
    let r = s.run("step 120; obs");
    assert!(r.contains(" swimming @"), "{r}");
    assert!(!r.contains(" air @"), "{r}");
}
