//! **Harsher ground than the shipped knobs make** (`sim::heave`): a plate that
//! sinks faster than feet follow a falling floor takes the body standing on it
//! down with it, and a step too high to jump is a wall, never a lift up to its
//! top. One test in its own program, because a knob is the whole process's.

use sim::class::MOVERS;
use sim::heave::{self, RANGE_LINE};
use sim::oven::{Scalar, set_scalar};
use sim::state::World;
use sim::{Fx, Input, V3};

#[test]
fn harsh_ground_carries_riders_and_lifts_nobody() {
    set_scalar(Scalar::HeaveCrownDrop, Fx::ratio(3, 2).raw());
    set_scalar(Scalar::HeaveOpenFrames, 4);
    // The throw off (`tests/heave.rs` has it): what is asked here is what
    // carrying a body does, and a plate that stops this hard would throw one.
    set_scalar(Scalar::HeaveThrowShare, 0);
    let idle = [Input::new(0); 2];
    let mut furthest = Fx::ZERO;
    for class in MOVERS {
        for s in [34, 41, 47, 55] {
            let mut w = World::heave_range([class; 2]);
            let (at, _) = heave::along(RANGE_LINE, Fx::from_int(s));
            let at = at.sub(w.map_origin());
            let y = w.terrain().relief_at(V3::new(at.x, Fx::from_int(50), at.z));
            let p = &mut w.players[0];
            p.pos = V3::new(at.x, y, at.z);
            p.vel = V3::ZERO;
            let health = p.health;
            let mut highest = Fx::ZERO;
            for frame in 0..700 {
                w.advance(idle);
                let p = w.players[0];
                assert!(p.grounded, "{class:?} at {s} m left the ground, {frame}");
                assert_eq!(p.health, health, "{class:?} at {s} m was hurt");
                highest = highest.max(p.pos.y);
                furthest = furthest.max(highest.sub(p.pos.y));
            }
        }
    }
    assert!(
        furthest > Fx::from_int(3),
        "nobody was dropped: {furthest:?}"
    );

    // The crown as steep as it was first drawn: steps of seven metres, and
    // jumped into all along it.
    for (knob, v) in [
        (Scalar::HeaveCrownDrop, 85),
        (Scalar::HeaveDoorSteepen, 90),
        (Scalar::HeaveDoorTilt, 55),
        (Scalar::HeaveDoorLift, 90),
    ] {
        set_scalar(knob, Fx::ratio(v, 100).raw());
    }
    set_scalar(Scalar::HeaveOpenFrames, 45);
    let mut settled = World::heave_range([MOVERS[0]; 2]);
    for _ in 0..2200 {
        settled.advance(idle);
    }
    let f = |v: Fx| v.raw() as f64 / 65536.0;
    let ground = |w: &World, at: V3| w.terrain().relief_at(V3::new(at.x, Fx::from_int(50), at.z));
    let mut s = 16;
    while s < 205 {
        for side in [-1, 1] {
            let mut w = settled.clone();
            let (at, way) = heave::along(RANGE_LINE, Fx::from_int(s));
            let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
            let at = at.sub(w.map_origin());
            let from = at.add(across.scale(Fx::from_int(22 * side)));
            let towards = f(at.z.sub(from.z)).atan2(f(at.x.sub(from.x)));
            let aim = (towards / std::f64::consts::TAU * 65536.0).rem_euclid(65536.0) as u16;
            let y = ground(&w, from);
            let p = &mut w.players[0];
            p.pos = V3::new(from.x, y, from.z);
            p.vel = V3::ZERO;
            p.fall_over = Fx::ZERO;
            let mut held = false;
            for _ in 0..600 {
                let before = w.players[0];
                held = (before.grounded && !held)
                    || (held && (before.grounded || before.vel.y > Fx::ZERO));
                let bits = Input::W | if held { Input::SPACE } else { 0 };
                let input = Input {
                    aim,
                    ..Input::new(bits)
                };
                w.advance([input, Input::new(0)]);
                let p = w.players[0];
                // A fall off ground this harsh can kill, and the dead are
                // stood somewhere else.
                if p.health <= 0 || p.pos.sub(before.pos).len() > Fx::from_int(8) {
                    break;
                }
                if !before.grounded && !p.grounded {
                    // A step's worth is walked up in the air as on the ground.
                    let step = f(sim::tuning::step_over()) + 0.25;
                    let most = f(p.vel.y).max(f(before.vel.y)).max(0.0) / 60.0 + step;
                    let rose = f(p.pos.y) - f(before.pos.y);
                    assert!(
                        rose <= most,
                        "lifted {rose:.2} m in the air at {s} m, side {side}"
                    );
                }
            }
        }
        s += 6;
    }
}
