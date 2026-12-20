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
/// of the first three slabs of the plain's stair, and the walker is up on
/// the third, five metres over the plain. (`goto` looks for its hops within
/// nine metres of where it stands and walks the straight way otherwise.)
#[test]
fn goto_climbs_the_scramble_leg_by_leg() {
    let mut s = begin((-40.0, 75.0, 12));
    for k in &sim::underfall::scramble::SLABS[..3] {
        let to = format!("{:.1} {:.1}", k.x as f32 / 100.0, k.z as f32 / 100.0);
        let r = go(&mut s, &to);
        assert!(r.contains("woke: arrived"), "to {to}: {r}");
    }
    let o = s.world().map_origin();
    let y = s.world().players[0].pos.y.add(o.y).to_f32_for_render();
    assert!(y > 5.0, "up on the third slab, not {y}");
}

/// **`goto` finds the stair from the walker's own line** (round 11): the
/// wreck is `goto -34 34`, and a blind walker's first try from the plain
/// under the terraces is straight at it, from about (-34,75) or (-55,72)
/// (round 10: twenty thousand frames of "stuck: no nearer the goal"). The
/// stair's foot is on that line now (`scramble.rs`), so the same call
/// arrives.
#[test]
fn goto_the_wreck_from_the_plain_arrives() {
    for from in [(-34.0, 75.0), (-55.0, 72.0)] {
        let mut s = begin((from.0, from.1, 12));
        let mut r = String::new();
        let mut stuck = 0;
        // A walker who is told "stuck" asks again: frames, not calls, are the
        // cap (five minutes of walking).
        while s.world().frame < 300 * 60 {
            r = s.run("do goto -34 34 60s");
            assert!(!r.contains("error"), "from {from:?}: {r}");
            if r.contains("woke: arrived") {
                break;
            }
            stuck += r.contains("woke: stuck") as u32;
        }
        println!(
            "from {from:?}: {} frames, told stuck {stuck} times",
            s.world().frame
        );
        assert!(r.contains("woke: arrived"), "from {from:?}: {r}");
        let o = s.world().map_origin();
        let p = s.world().players[0].pos;
        let (x, z) = (
            p.x.add(o.x).to_f32_for_render(),
            p.z.add(o.z).to_f32_for_render(),
        );
        assert!(
            (x + 34.0).hypot(z - 34.0) < 4.0,
            "from {from:?}: at ({x}, {z})"
        );
    }
}
