//! **What climbing out of the water costs with the Brackenmaw behind you**
//! (2026-12-24): the scripted hunter never swims, so a shore hunt says nothing
//! of it. A fighter treads water at a boulder in the Underfall's lake while the
//! hunter, some metres behind her, attacks; at a moment of it that differs by the
//! run she climbs out and runs on. Forty runs a line.
//! A reading, printed: `cargo test --release -p hunt --test out_of_the_water --
//! --ignored --nocapture`.

use sim::oven::{self, Scalar};
use sim::state::Grip;
use sim::{Class, Fx, Input, V3, World};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// Health lost, times struck off the climb, and whether she was up in the time.
fn one(class: Class, seed: u32, behind: f32, jumps: bool) -> (i32, u32, bool, u32) {
    let mut w = World::arrive(
        [class; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[1].health = 0;
    w.bred.on = false;
    // The boulder that leans out, climbed from the side it leans to (+z).
    let at = V3::new(fx(13.84), fx(-1.3), fx(491.0));
    let p = &mut w.players[0];
    (p.pos, p.vel, p.grounded) = (at, V3::ZERO, false);
    p.fall_over = at.y;
    let full = p.health;
    let bed = w
        .terrain()
        .ground_under(V3::new(at.x, fx(60.0), at.z.sub(fx(behind))));
    let m = w.monsters[0].as_mut().expect("the hunter");
    m.brain.rng = seed.wrapping_mul(0x9E37_79B9) | 1;
    m.pos = V3::new(at.x, bed, at.z.sub(fx(behind)));
    m.yaw = Fx::ratio(1, 4);
    m.health -= 1;
    m.pursuit.cool = 36_000;
    let aim = sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16;
    let (mut struck, mut up, mut climbing) = (0, None, 0);
    let mut whole = full;
    // Treading water by the bank while it attacks, then out at any moment of it.
    let wait = seed * 11;
    for frame in 0..wait + 90 {
        let was = w.players[0];
        let out = was.ledge.is_some() && was.ledge.grip == Grip::Out;
        climbing += u32::from(out);
        let mut held = if frame < wait { 0 } else { Input::W };
        if frame == wait {
            whole = was.health;
        }
        if jumps && out {
            held |= Input::SPACE;
        }
        w.advance([Input::looking_at(held, aim, 0), Input::default()]);
        let p = &w.players[0];
        struck += u32::from(out && !p.action.actionable());
        if up.is_none() && p.grounded && p.pos.y.raw() > 0 {
            up = Some(frame);
        }
    }
    (whole - w.players[0].health, struck, up.is_some(), climbing)
}

#[test]
#[ignore]
fn a_reading_of_the_climb_with_the_hunter_behind() {
    println!(
        "health lost from the start of the climb out, 1.5 s, a run | struck off the climb, of 40 | up on the bank | frames climbing"
    );
    for class in sim::class::MOVERS {
        for behind in [5.0, 9.0] {
            for (name, quick, slow, jumps) in [
                ("before", 8, 26, false),
                ("now", 24, 40, false),
                ("now, jumping", 24, 40, true),
            ] {
                oven::set_scalar(Scalar::WaterOutQuick, quick);
                oven::set_scalar(Scalar::WaterOutSlow, slow);
                let (mut lost, mut struck, mut up, mut on) = (0, 0, 0, 0);
                for seed in 1..=40 {
                    let r = one(class, seed, behind, jumps);
                    lost += r.0;
                    struck += u32::from(r.1 > 0);
                    up += u32::from(r.2);
                    on += r.3;
                }
                println!(
                    "{class:?} {behind:>4} m {name:>13}: {:>4} | {struck:>2} | {up:>2} | {}",
                    lost / 40,
                    on / 40
                );
            }
        }
    }
}
