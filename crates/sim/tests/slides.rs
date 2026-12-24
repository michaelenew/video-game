//! **A slide down a steep bank goes at the pace it is set to, and is never a
//! hold** (2026-12-24). Ground too steep to stand on slid a body at a sixth of
//! `terrain_slide`: it fell from rest between one step of the slide and the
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
    let y = w.terrain().relief_at(x, z).add(Fx::ONE);
    let p = &mut w.players[0];
    p.pos = V3::new(x, y, z);
    p.vel = V3::ZERO;
    p.grounded = false;
    p.falling_from(y);
}

/// The bank the 37 seconds were measured on: 82 m of it.
const LONG: (f32, f32) = (-260.0, 340.0);

#[test]
fn a_body_goes_down_a_bank_at_the_pace_it_is_set_to_and_pays_nothing() {
    for class in MOVERS {
        let mut w = alone(class, ArenaId::UNDERFALL);
        let_go(&mut w, LONG.0, LONG.1);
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
        let set = f(tuning::terrain_slide());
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
        let_go(&mut w, LONG.0, LONG.1);
        for _ in 0..60 {
            w.advance([Input::default(); 2]);
        }
        // Up the bank is against the way it went.
        let g = w.terrain();
        let p = w.players[0].pos;
        let down = g.downhill(p.x, p.z).expect("on the bank");
        let up = sim::math::atan2_turns(down.z.neg(), down.x.neg()).raw() as u16;
        let start = f(p.y);
        let (mut jumps, mut waited, mut longest) = (0, 0, 0);
        let mut best = start;
        for frame in 0..900u32 {
            // Mashed: three frames down, three up.
            let space = if frame % 6 < 3 { Input::SPACE } else { 0 };
            w.advance([Input::looking_at(Input::W | space, up, 0), Input::default()]);
            let p = &w.players[0];
            if p.grounded {
                break;
            }
            best = best.max(f(p.pos.y));
            let touching = p.pos.y.sub(w.terrain().relief_at(p.pos.x, p.pos.z)) < fx(0.05);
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
