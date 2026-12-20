//! **The west way is a goto** (round 11, `docs/world/line11/README.md`): a
//! walker who leaves the landing basin and heads for the fall by the line three
//! rounds of blind walkers took (north up the west bank) is not told that
//! walking stops short: `do goto` to the apron is open from the basin, and it
//! goes on north along the bank.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn begin(x: f32, z: f32) -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -new -seen -heard");
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::ratio((x * 100.0) as i32, 100).sub(o.x),
        Fx::from_int(60).sub(o.y),
        Fx::ratio((z * 100.0) as i32, 100).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p).add(o.y);
    s.stand_at(x, y.to_f32_for_render(), z);
    s.run("step 2");
    s
}

fn at(s: &Session) -> (f32, f32) {
    let o = s.world().map_origin();
    let p = s.world().players[0].pos;
    (
        p.x.add(o.x).to_f32_for_render(),
        p.z.add(o.z).to_f32_for_render(),
    )
}

/// **From the basin to the apron is not refused**, and the first twenty
/// seconds go north up the bank, not into the lake.
#[test]
fn goto_the_apron_from_the_basin_is_not_refused() {
    let mut s = begin(-30.0, 200.0);
    let r = s.run("do goto 3 532 20s");
    assert!(!r.contains("error"), "{r}");
    let (x, z) = at(&s);
    println!("after 20 s: ({x:.1}, {z:.1})");
    assert!(z > 260.0, "only as far as z {z:.0}");
    assert!(x < -10.0 && x > -70.0, "off the bank at x {x:.0}");
}

/// **And from where round 10's walker stood**, the end of the old dry way's
/// west bank at (-40,380), the apron is open too (it was "deep water ... goto
/// does not swim").
#[test]
fn goto_the_apron_from_the_old_dead_end_is_not_refused() {
    let mut s = begin(-40.0, 380.0);
    let r = s.run("do goto 3 532 1s");
    assert!(!r.contains("error"), "{r}");
}
