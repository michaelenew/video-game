//! **A slide down a steep bank goes at the pace it is set to, and is never a
//! hold** (2026-12-24). Ground too steep to stand on slid a body at a sixth of
//! what it was set to: it fell from rest between one step of the slide and the
//! next, for up to 37 seconds, with no jump all the way down.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::{Class, Fx, Input, V3, World, tuning, valley};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn alone(class: Class, arena: ArenaId) -> World {
    let mut w = World::arrive([class; 2], valley::Journey::default(), arena, None, 1);
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}

/// Player one a metre over the ground at a map point, let go.
fn let_go(w: &mut World, x: f32, z: f32) {
    let o = w.map_origin();
    let (x, z) = (fx(x).sub(o.x), fx(z).sub(o.z));
    let y = w
        .terrain()
        .relief_at(sim::atlas::lower_land(x, z))
        .add(Fx::ONE);
    let p = &mut w.players[0];
    p.pos = V3::new(x, y, z);
    p.vel = V3::ZERO;
    p.grounded = false;
    p.falling_from(y);
}

/// **The longest bank there is to slide down now**, found and not named: the
/// land is moved by whoever builds on it, and a test of the slide is not a claim
/// on any of it. From every fourteen metres of a map, down the way the land
/// falls until it can be stood on, clear of anything solid. (The 37 seconds were
/// 82 m from (-260, 340) in the Underfall.)
fn longest_bank(w: &World) -> (f32, f32) {
    let (g, o) = (w.terrain(), w.map_origin());
    let mut best = (0.0f32, (0.0f32, 0.0f32));
    for iz in -30..60 {
        for ix in -30..30 {
            let (mx, mz) = (Fx::from_int(ix * 14), Fx::from_int(iz * 14));
            let (mut x, mut z) = (mx.sub(o.x), mz.sub(o.z));
            if !g.on_land(sim::atlas::lower_land(x, z)) {
                continue;
            }
            let from = g.relief_at(sim::atlas::lower_land(x, z));
            let mut low = from;
            for _ in 0..200 {
                let Some(down) = g.downhill(sim::atlas::lower_land(x, z)) else {
                    break;
                };
                let next = (x.add(down.x), z.add(down.z));
                let y = g.relief_at(sim::atlas::lower_land(next.0, next.1));
                let feet = V3::new(next.0, y, next.1);
                let fell = low.sub(y);
                // A step to and fro, a cliff, a thing in the way or the edge.
                let clear = g.on_land(sim::atlas::lower_land(next.0, next.1))
                    && fell > Fx::ZERO
                    && fell < tuning::terrain_cliff()
                    && g.ground_under(feet.add(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO))) == y;
                if !clear {
                    break;
                }
                (x, z, low) = (next.0, next.1, y);
            }
            let drop = f(from.sub(low));
            if g.downhill(sim::atlas::lower_land(x, z)).is_none() && drop > best.0 {
                best = (drop, (f(mx), f(mz)));
            }
        }
    }
    println!("the longest bank: {:.0} m down, from {:?}", best.0, best.1);
    assert!(best.0 > 25.0, "no bank worth sliding down: {best:?}");
    best.1
}

#[test]
fn a_body_goes_down_a_bank_at_the_pace_it_is_set_to_and_pays_nothing() {
    for class in MOVERS {
        let mut w = alone(class, ArenaId::UNDERFALL);
        let from = longest_bank(&w);
        let_go(&mut w, from.0, from.1);
        let full = w.players[0].health;
        for _ in 0..30 {
            w.advance([Input::default(); 2]);
        }
        let (from, mut went, mut frames) = (w.players[0].pos, 0.0, 0);
        while !w.players[0].grounded {
            let was = w.players[0].pos;
            w.advance([Input::default(); 2]);
            went += f(w.players[0].pos.sub(was).len());
            frames += 1;
            assert!(frames < 2400, "{class:?} still sliding");
        }
        let pace = went * 60.0 / frames as f32;
        let down = f(from.y.sub(w.players[0].pos.y));
        println!(
            "{class:?}: {down:.0} m down, {went:.0} m of ground, {frames} frames, {pace:.2} m/s"
        );
        let set = f(tuning::slide_pace());
        assert!((pace - set).abs() < set * 0.15, "{pace} m/s, set to {set}");
        assert_eq!(w.players[0].health, full, "{class:?} paid for a slide");
    }
}

/// Space is a jump off a slide, half a second after the last at most; and
/// no run of them, with the stick into the bank, takes a body up it.
#[test]
fn a_slide_can_be_jumped_off_and_not_climbed() {
    for class in MOVERS {
        let mut w = alone(class, ArenaId::UNDERFALL);
        let from = longest_bank(&w);
        let_go(&mut w, from.0, from.1);
        for _ in 0..60 {
            w.advance([Input::default(); 2]);
        }
        // Keep the stick into the bank as it bends. A fixed heading can carry
        // the fighter across it, skipping off the ground between contacts.
        let g = w.terrain();
        let p = w.players[0].pos;
        let mut down = g
            .downhill(sim::atlas::lower_land(p.x, p.z))
            .expect("on the bank");
        let start = f(p.y);
        let (mut jumps, mut waited, mut longest) = (0, 0, 0);
        let mut best = start;
        for frame in 0..900u32 {
            let up = sim::math::atan2_turns(down.z.neg(), down.x.neg()).raw() as u16;
            // Mashed: three frames down, three up.
            let space = if frame % 6 < 3 { Input::SPACE } else { 0 };
            w.advance([Input::looking_at(Input::W | space, up, 0), Input::default()]);
            let p = &w.players[0];
            if p.grounded {
                break;
            }
            // Over a walkable patch in midair, keep the last uphill heading.
            down = w.terrain().downhill(p.pos).unwrap_or(down);
            best = best.max(f(p.pos.y));
            let touching = p.pos.y.sub(
                w.terrain()
                    .relief_at(sim::atlas::lower_land(p.pos.x, p.pos.z)),
            ) < fx(0.05);
            if p.vel.y.raw() > 0 && waited > 0 {
                jumps += 1;
                waited = 0;
            } else if touching {
                waited += 1;
                longest = longest.max(waited);
            }
        }
        let end = f(w.players[0].pos.y);
        println!(
            "{class:?}: {jumps} jumps, at most {longest} frames on the bank between, {start:.1} m to {end:.1}, highest {best:.1}"
        );
        assert!(jumps >= 2, "{class:?}: {jumps}");
        assert!(longest <= 30, "{class:?} held for {longest} frames");
        assert!(
            best < start + 5.0 && end < start - 3.0,
            "{class:?} climbed it"
        );
    }
}

/// Holding the initial heading crosses the bank obliquely as it bends.
/// Record actual continuous contact too. A fighter skimming above the
/// surface cannot jump until the slide has lasted a sixth of a second.
#[test]
fn a_fixed_heading_does_not_pin_the_champion_on_the_curve() {
    let mut w = alone(Class::Champion, ArenaId::UNDERFALL);
    let (x, z) = longest_bank(&w);
    let_go(&mut w, x, z);
    for _ in 0..60 {
        w.advance([Input::default(); 2]);
    }
    let start = w.players[0].pos;
    let down = w
        .terrain()
        .downhill(sim::atlas::lower_land(start.x, start.z))
        .expect("on the bank");
    let up = sim::math::atan2_turns(down.z.neg(), down.x.neg()).raw() as u16;
    let mut jumps = 0;
    for frame in 0..900 {
        let space = if frame % 6 < 3 { Input::SPACE } else { 0 };
        let sliding = w.players[0].banked;
        let held = usize::from(sliding).min(frame);
        assert!(held <= 30, "held for {held} frames at {frame}");
        w.advance([Input::looking_at(Input::W | space, up, 0), Input::default()]);
        let p = &w.players[0];
        if sliding > 0 && p.vel.y > Fx::ZERO {
            jumps += 1;
        }
        if p.grounded {
            break;
        }
    }
    assert!(jumps >= 2, "{jumps} jumps");
    assert!(w.players[0].pos.y < start.y.sub(fx(3.0)));
}
