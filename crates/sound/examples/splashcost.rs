//! What the water's splashes cost a simulation tick: the two queries the
//! cues ask (`World::splashes`, `World::spent_in_water`) and `cues` whole, in
//! the Underfall with nothing in flight and with every pool of shots full.
//!
//! `cargo run --release -p sound --example splashcost`

use std::hint::black_box;
use std::time::Instant;

use sim::effects::EffectKind;
use sim::math::V3;
use sim::{Class, Fx, Input, World};
use sound::cue::{Cues, cues};

/// Microseconds a call: the best and the median of 200 batches.
fn time(mut f: impl FnMut()) -> (f64, f64) {
    const EACH: usize = 100;
    let mut all: Vec<f64> = (0..200)
        .map(|_| {
            let from = Instant::now();
            for _ in 0..EACH {
                f();
            }
            from.elapsed().as_secs_f64() * 1e6 / EACH as f64
        })
        .collect();
    all.sort_by(f64::total_cmp);
    (all[0], all[all.len() / 2])
}

/// A Fan in the air, to fill the effects' pool with.
fn fan() -> sim::effects::Effect {
    for button in [
        Input::LEFT,
        Input::RIGHT,
        Input::MIDDLE,
        Input::SHIFT,
        Input::SPACE,
    ] {
        let mut w = World::with_classes([Class::ShadowReaver, Class::Champion]);
        for frame in 0..90 {
            let press = if frame < 20 { button } else { 0 };
            w.advance([Input::new(press), Input::default()]);
            let found = w.effects.iter().flatten();
            if let Some(e) = found.into_iter().find(|e| e.kind == EffectKind::ShadowFan) {
                return *e;
            }
        }
    }
    panic!("no Fan");
}

/// The Underfall with two fighters swimming in the lake.
fn lake() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Elementalist],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    let (x, z) = (Fx::from_int(-30), Fx::from_int(548));
    let surface = w
        .terrain()
        .water_surface_at(sim::atlas::lower_land(x, z))
        .expect("the lake");
    for (i, p) in w.players.iter_mut().take(2).enumerate() {
        p.pos = V3::new(x, surface.sub(Fx::ONE), z.add(Fx::from_int(3 * i as i32)));
    }
    w
}

/// Every pool of flying things full, each a step short of its range and
/// crossing the surface: `before` and the frame after it, where `gone` says
/// whether they all ran out.
fn full(base: &World, gone: bool) -> (World, World) {
    let surface = base
        .terrain()
        .water_surface_at(sim::atlas::lower_land(Fx::from_int(-30), Fx::from_int(548)))
        .unwrap();
    let mut before = base.clone();
    let template = fan();
    let at = |i: usize, up: i32| {
        V3::new(
            Fx::from_int(-30 + (i % 8) as i32),
            surface.add(Fx::ratio(up, 10)),
            Fx::from_int(548 + (i / 8) as i32),
        )
    };
    let down = V3::new(Fx::ratio(6, 10), Fx::ratio(-8, 10), Fx::ZERO);
    for (i, b) in before.bolts.iter_mut().enumerate() {
        *b = Some(sim::bolt::FireBolt {
            pos: at(i, 2),
            dir: down,
            owner: 1,
            travelled: sim::tuning::fire_bolt_range().sub(Fx::ratio(1, 10)),
        });
    }
    for (i, s) in before.debris.iter_mut().enumerate() {
        *s = Some(sim::debris::Shard {
            pos: at(i, -30),
            dir: down,
            owner: 1,
            travelled: sim::tuning::debris_range().sub(Fx::ratio(1, 10)),
        });
    }
    for (i, e) in before.effects.iter_mut().enumerate() {
        let mut fan = template;
        fan.pos = at(i, -20);
        fan.age = if gone { fan.life - 1 } else { 1 };
        *e = Some(fan);
    }
    let mut after = before.clone();
    after.frame += 1;
    if gone {
        after.bolts = Default::default();
        after.debris = [None; _];
        after.effects = [None; _];
    } else {
        for b in after.bolts.iter_mut().flatten() {
            b.pos = b.pos.add(b.dir.scale(Fx::ratio(1, 2)));
            b.travelled = b.travelled.add(Fx::ratio(1, 20));
        }
        for s in after.debris.iter_mut().flatten() {
            s.travelled = s.travelled.add(Fx::ratio(1, 20));
        }
        for e in after.effects.iter_mut().flatten() {
            e.age += 1;
        }
    }
    (before, after)
}

fn main() {
    let base = lake();
    let mut next = base.clone();
    next.advance([Input::default(), Input::default()]);
    let mut out = Cues::default();
    let show = |what: &str, (best, mid): (f64, f64)| {
        println!("{what:<38} best {best:8.3} us   typical {mid:8.3} us");
    };
    show(
        "terrain(), built once",
        time(|| {
            black_box(black_box(&next).terrain());
        }),
    );
    for (name, before, after) in [
        ("idle", base.clone(), next.clone()),
        {
            let (b, a) = full(&base, false);
            ("full, all flying", b, a)
        },
        {
            let (b, a) = full(&base, true);
            ("full, all run out", b, a)
        },
    ] {
        let mut n = [0usize; 2];
        after.splashes(&before, |_| n[0] += 1);
        after.spent_in_water(&before, |_| n[1] += 1);
        println!("-- {name}: {} crossings, {} run out", n[0], n[1]);
        show(
            "splashes",
            time(|| after.splashes(black_box(&before), |at| _ = black_box(at))),
        );
        show(
            "spent_in_water",
            time(|| after.spent_in_water(black_box(&before), |at| _ = black_box(at))),
        );
        show(
            "cues, whole",
            time(|| cues(black_box(&before), &after, &mut out)),
        );
    }
}
