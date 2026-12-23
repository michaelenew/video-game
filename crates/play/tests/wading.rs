//! **A wader held by a low step jumps out** (the bot's own walking never gets a body with its
//! feet in the water up a step; a held jump does). Two places on the Underfall's lake shore.
use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// How far the water comes up the walker's legs, metres.
fn wet_to(s: &Session) -> f32 {
    let w = s.world();
    let p = w.players[0].pos;
    sim::water::wet(&w.terrain(), p).map_or(0.0, |x| m(x.surface.sub(p.y).min(x.depth)))
}

/// Stood in the water over the waist at (x, z), having looked all the way round.
fn waist_deep(x: f32, z: f32) -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(x).sub(o.x), f(-0.3).sub(o.y), f(z).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(x, y + 0.02, z);
    s.run("step 10");
    for pitch in [0, -30] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("obs");
        }
    }
    assert!(
        wet_to(&s) >= 0.9,
        "over the waist at {x},{z}: {}",
        wet_to(&s)
    );
    s
}

/// Run the bot until it is out, at most `secs` game seconds: the seconds it took.
fn out_after(s: &mut Session, command: &str, secs: u32) -> Option<u32> {
    for t in 1..=secs {
        let r = s.run(&format!("{command} 1s"));
        if std::env::var("WADE_SAY").is_ok() {
            println!("{t}: {:.2} {r}", wet_to(s));
        }
        if wet_to(s) < 0.5 {
            return Some(t);
        }
    }
    None
}

#[test]
fn a_bot_held_by_a_low_step_in_the_water_jumps_out() {
    for (x, z) in [(18.0, 548.0), (-88.0, 592.0)] {
        for command in ["go course", "climb course"] {
            let mut s = waist_deep(x, z);
            let from = s.world().players[0].pos;
            let out = out_after(&mut s, command, 8);
            // Or well on its way: since 2026-12-23 a go whose only way is over
            // deep water swims it whole, and does not climb out to begin.
            let gone = s.world().players[0].pos.sub(from).flat_len();
            assert!(
                out.is_some() || (command == "go course" && gone > sim::Fx::from_int(15)),
                "{command} from {x},{z}: still wet to {:.2} m",
                wet_to(&s)
            );
        }
    }
}

/// The same from `get away`: the flight begins with the same swim out.
#[test]
fn a_flight_from_the_water_jumps_out_too() {
    let mut s = waist_deep(18.0, 548.0);
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    // A threat seen ahead, then gone: what is remembered is where it was.
    let p = V3::new(
        f(34.0).sub(o.x),
        Fx::from_int(60).sub(o.y),
        f(548.0).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    if let Some(mon) = s.world_mut().monsters[0].as_mut() {
        mon.pos = V3::new(p.x, y, p.z);
    }
    s.run("look 0 0");
    s.run("step 2");
    s.run("obs");
    if let Some(mon) = s.world_mut().monsters[0].as_mut() {
        mon.pos = V3::new(mon.pos.x.add(Fx::from_int(600)), mon.pos.y, mon.pos.z);
    }
    s.run("step 1");
    let out = out_after(&mut s, "get away", 8);
    assert!(out.is_some(), "still wet to {:.2} m", wet_to(&s));
}
