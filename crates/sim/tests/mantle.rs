//! **The mantle** (2026-12-12, the owner: "we need to make it easier to get
//! up places"): a grounded body stopped by ground too steep to walk, or by a
//! box, with a walkable lip within `tuning::mantle_height` over its feet and
//! `tuning::mantle_reach` ahead of it, pulls itself up onto the lip. Its one
//! knob is `MantleHeight`; at nought it is gone.
//!
//! One test, alone in its file: it sets Oven knobs, which are the whole
//! process's.

use sim::arena::{ArenaId, Footing};
use sim::oven::{Scalar, scalar, set_scalar};
use sim::tuning as t;
use sim::{Class, Fx, Input, V3, World};

/// The Oven is the process's: tests that set a knob take turns.
static KNOBS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn saddle(class: Class) -> World {
    World::arrive(
        [class, Class::Bulwark],
        sim::valley::Journey::default(),
        ArenaId::SADDLE,
        Some(0),
        1,
    )
}

fn facing(d: V3) -> u16 {
    let (x, z) = (
        d.x.to_f32_for_render() as f64,
        d.z.to_f32_for_render() as f64,
    );
    ((z.atan2(x) / std::f64::consts::TAU).rem_euclid(1.0) * 65536.0) as u16
}

/// A place in the Saddle with a lip to pull up onto: a body's start on
/// walkable ground a stride below the steep, and the way up it.
fn lips() -> Vec<(V3, V3, Fx)> {
    let mut found = Vec::new();
    let w = saddle(Class::Champion);
    let t = w.terrain();
    let o = w.map_origin();
    let (r, h) = (t::body_radius(), t::body_height());
    for zi in (-60..60).map(|i| i * 4) {
        for xi in (-60..60).map(|i| i * 4) {
            let (x, z) = (Fx::from_int(xi).sub(o.x), Fx::from_int(zi).sub(o.z));
            if t.footing_at(x, z, r, h) != Footing::Mantle {
                continue;
            }
            let down = t.downhill(x, z).unwrap();
            let up = V3::new(down.x.neg(), Fx::ZERO, down.z.neg());
            // Back down the slope to walkable ground, then a couple of
            // metres more: a run-up on the flat.
            // Only a short pitch: the foot of the steep is within a stride of
            // here, and the lip no more than the mantle's height over it.
            let mut at = V3::new(x, Fx::ZERO, z);
            let mut n = 0;
            while t.downhill(at.x, at.z).is_some() && n < 4 {
                at = V3::new(
                    at.x.add(down.x.mul(Fx::ratio(1, 2))),
                    Fx::ZERO,
                    at.z.add(down.z.mul(Fx::ratio(1, 2))),
                );
                n += 1;
            }
            if n >= 4
                || t.relief_at(x, z).sub(t.relief_at(at.x, at.z)).raw() > t::mantle_height().raw()
            {
                continue;
            }
            at = V3::new(
                at.x.add(down.x.mul(Fx::from_int(2))),
                Fx::ZERO,
                at.z.add(down.z.mul(Fx::from_int(2))),
            );
            let lip = t
                .mantle_ahead(V3::new(x, t.relief_at(x, z), z), up, r, h)
                .expect("it was a mantle");
            found.push((at, up, lip.y));
        }
    }
    assert!(!found.is_empty(), "no lip in the Saddle");
    found
}

fn walk_up(at: V3, up: V3, frames: u32) -> V3 {
    let mut w = saddle(Class::Champion);
    let y = w.terrain().relief_at(at.x, at.z);
    w.players[0].pos = V3::new(at.x, y, at.z);
    w.players[0].vel = V3::ZERO;
    w.players[0].grounded = true;
    w.players[1].pos = w.players[0]
        .pos
        .add(V3::new(Fx::from_int(60), Fx::ZERO, Fx::ZERO));
    let aim = facing(up);
    for _ in 0..frames {
        w.advance([Input::looking_at(Input::W, aim, 0), Input::default()]);
    }
    w.players[0].pos
}

#[test]
fn a_lip_is_pulled_up_onto_and_with_the_knob_at_nought_it_is_a_wall() {
    let _turn = KNOBS.lock().unwrap_or_else(|e| e.into_inner());
    // Shipped off (nought): the test turns it on for the walk that mantles.
    let was = scalar(Scalar::MantleHeight);
    let on = Fx::from_int(2).raw();
    set_scalar(Scalar::MantleHeight, on);
    let candidates = lips();
    // The first lip a straight walk up its fall line is carried over: on a
    // slope's face a point can read as a mantle (`footing_at`) and still be
    // walked into a flank, which is the walk's own to say.
    let (mut at, mut up, mut lip_y) = candidates[0];
    let mut with = V3::ZERO;
    for &(a, u, l) in &candidates {
        with = walk_up(a, u, 90);
        (at, up, lip_y) = (a, u, l);
        if with.y.raw() >= l.raw() - Fx::ratio(1, 4).raw() {
            break;
        }
    }
    let y0 = saddle(Class::Champion).terrain().relief_at(at.x, at.z);
    set_scalar(Scalar::MantleHeight, 0);
    let without = walk_up(at, up, 90);
    set_scalar(Scalar::MantleHeight, was);
    let gained = |p: V3| p.y.sub(y0).to_f32_for_render();
    eprintln!(
        "lip at {:.2} up (from {y0:?}): without {:.2} up, with {:.2} up",
        lip_y.sub(y0).to_f32_for_render(),
        gained(without),
        gained(with)
    );
    assert!(
        with.y.raw() >= lip_y.raw() - Fx::ratio(1, 4).raw(),
        "mantling got to {:.2} of a lip at {:.2}",
        gained(with),
        lip_y.sub(y0).to_f32_for_render()
    );
    assert!(
        without.y.raw() < lip_y.raw() - Fx::ratio(1, 2).raw(),
        "the knob at nought still climbed it"
    );
}
