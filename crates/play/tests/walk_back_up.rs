//! **The way back up to the wreck** (round 10): a walker who has gone down the
//! terraces, as the blind walkers of round 9 did and lost the spear they left
//! on the landing, gets back by `do goto` (the planner's own grid and
//! rehearsals) from the plain and from the third terrace, to the wreck's
//! pieces, and takes the piece there.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn stand(s: &mut Session, x: f32, z: f32, from: i32) {
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::ratio((x * 100.0) as i32, 100).sub(o.x),
        Fx::from_int(from).sub(o.y),
        Fx::ratio((z * 100.0) as i32, 100).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p).add(o.y);
    s.stand_at(x, y.to_f32_for_render(), z);
    s.run("step 2");
}

/// Ask for `to` until the walker is there (or the planner says it cannot).
fn go(s: &mut Session, to: &str) -> String {
    let mut r = String::new();
    for _ in 0..12 {
        r = s.run(&format!("do goto {to} 10s"));
        if r.contains("woke: arrived") || r.contains("error") {
            break;
        }
    }
    r
}

fn begin(from: (f32, f32, i32)) -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -new -seen -heard");
    s.world_mut().bred.on = false;
    stand(&mut s, from.0, from.1, from.2);
    s
}

/// **The wreck is not refused**: from the plain and from the third terrace
/// the grid that is asked at frame zero (`play`'s `reach`) finds the way back
/// up to the landing, a long way round as it is -- it was "a face 8 m high
/// lies across the way".
#[test]
fn the_wreck_is_no_longer_across_a_face() {
    for from in [(-31.4, 90.3, 12), (-31.4, 65.3, 12)] {
        let mut s = begin(from);
        let r = s.run("do goto -37 30 1s");
        assert!(!r.contains("not_walkable"), "from {from:?}: {r}");
    }
}

/// **`goto` climbs the scramble, leg by leg**: from the foot, a leg to each
/// of the first three boulders of the plain's stair, and the walker is up on
/// the third, five metres over the plain. (`goto` looks for its hops within
/// nine metres of where it stands and walks the straight way otherwise, so it
/// does not find the scramble from the wreck's line, thirty metres off, by
/// itself: a walker who has seen it goes to it.)
#[test]
fn goto_climbs_the_scramble_leg_by_leg() {
    let mut s = begin((-70.4, 72.3, 12));
    for k in &sim::underfall::scramble::BOULDERS[..3] {
        let to = format!("{:.1} {:.1}", k.x as f32 / 100.0, k.z as f32 / 100.0);
        let r = go(&mut s, &to);
        assert!(r.contains("woke: arrived"), "to {to}: {r}");
    }
    let o = s.world().map_origin();
    let y = s.world().players[0].pos.y.add(o.y).to_f32_for_render();
    assert!(y > 5.0, "up on the third boulder, not {y}");
}
