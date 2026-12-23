//! With `wake new=off` a bot's walk does not stop for what comes into view; the
//! reply still says what did.

use play::{Landmark, Session, set_test_landmarks};
use sim::fixed::Fx;
use sim::math::V3;

/// A walk on which a landmark comes into view: looked over the ground toward
/// it, turned away, then sent there.
fn walk(wake: &str) -> String {
    let mut s = Session::new();
    s.run("start underfall novice");
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::from_int(-24).sub(o.x),
        Fx::from_int(200),
        Fx::from_int(31).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    s.stand_at(-24.0, y.to_f32_for_render(), 31.0);
    s.run("wake -hit -windup -seen");
    s.run("look 0; step 30; obs; look 180; step 30");
    set_test_landmarks(Some(vec![Landmark {
        name: "crag",
        foot: [60.0, 1.0, 31.0],
        half: 0.0,
        top: 80.0,
    }]));
    s.run(wake);
    let r = s.run("go -14 31 20s");
    set_test_landmarks(None);
    r
}

#[test]
fn a_landmark_stops_a_walk_with_new_on_only() {
    let on = walk("wake +new");
    assert!(on.contains("woke: new"), "{on}");
    let off = walk("wake new=off");
    assert!(!off.contains("woke: new"), "{off}");
    assert!(off.contains("came into view on the way: "), "{off}");
    assert!(off.contains("a crag"), "{off}");
}
