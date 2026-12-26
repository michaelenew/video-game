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
        let d = w.terrain().water_depth_at(sim::atlas::lower_land(p.x, p.z));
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

/// **A swimmer hits what the crosshair is on**, close by and a few metres off,
/// a big body and one a foot high that dives: the look down at something in
/// the water beside her is steep, and a swing followed it into the deep and a
/// shot went to the bed behind it (`aim::swing_afloat`, `aim::skillshot_path`,
/// 2026-12-23).
#[test]
fn a_swimmer_hits_what_the_crosshair_is_on() {
    use sim::Fx;
    let mut missed = Vec::new();
    for (class, button, gaps) in [
        ("bloodmage", "lmb", &[2.3f32][..]),
        ("bloodmage", "rmb", &[2.3]),
        ("dualmage", "lmb", &[2.3, 6.0]),
        ("elementalist", "lmb", &[2.3, 6.0]),
        ("elementalist", "rmb", &[2.3, 6.0]),
    ] {
        for kind in [4usize, 5, 20] {
            for &gap in gaps {
                let mut s = play::Session::new();
                s.run(&format!("start underfall_deep {class}"));
                // Held in front of her at the depth it keeps for itself.
                let hold = |s: &mut play::Session| {
                    let w = s.world_mut();
                    let me = w.players[0].pos;
                    let i = w.bred.slot_of(kind).expect("awake");
                    let l = &mut w.bred.live[i];
                    l.x = me.x.raw();
                    l.z = me.z.raw() + (gap * Fx::ONE.raw() as f32) as i32;
                };
                for _ in 0..12 {
                    hold(&mut s);
                    s.run("step 5");
                }
                hold(&mut s);
                s.run(&format!("look at b{kind}; step 25"));
                hold(&mut s);
                s.run(&format!("look at b{kind}; step 2"));
                let health = |s: &play::Session| {
                    let b = &s.world().bred;
                    // Gone from the pool is a kill or a sleep, and a sleep is no blow landed.
                    match b.slot_of(kind) {
                        Some(i) => i32::from(b.live[i].health),
                        None if b.slain >> kind & 1 != 0 => 0,
                        None => panic!("b{kind} went to rest, not down"),
                    }
                };
                let was = health(&s);
                s.run(&format!("raw {button} 4; step 60"));
                if health(&s) >= was {
                    missed.push(format!("{class} {button} at kind {kind}, {gap} m"));
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}
