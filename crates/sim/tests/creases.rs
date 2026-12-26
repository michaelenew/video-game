//! **Nobody is held for good where steep ground runs down into a rock**
//! (2026-12-24). Ground too steep to stand on slides a body down it and gives
//! it no jump. Where the bank ends at a rock's face the slide put a Champion
//! into the rock and the rock put them back, to and fro for good, with no key
//! of any use (`arena::slides_nowhere`).

use sim::arena::{ArenaId, Terrain};
use sim::{Class, Fx, Input, V3, World, tuning, valley};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn alone(arena: ArenaId) -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        arena,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}

/// A body let go a metre over the ground, falling and sliding as the resolve
/// has it, no key held: where it is held, if it is never on its feet in the
/// last second and gets nowhere in it.
fn held(ground: &Terrain, x: Fx, z: Fx) -> Option<V3> {
    let mut pos = V3::new(
        x,
        ground.relief_at(sim::atlas::lower_land(x, z)).add(Fx::ONE),
        z,
    );
    let mut vel = V3::ZERO;
    let mut grounded = false;
    let mut from = pos;
    for i in 0..300 {
        if i == 240 {
            from = pos;
        }
        if !grounded {
            vel.y = vel.y.add(tuning::gravity().mul(sim::DT));
        }
        let r = ground.resolve(pos.add(vel.scale(sim::DT)), vel, grounded);
        (pos, vel, grounded) = (r.pos, r.vel, r.grounded);
        if grounded
            && (i >= 240
                || ground
                    .downhill(sim::atlas::lower_land(pos.x, pos.z))
                    .is_none())
        {
            return None;
        }
    }
    (pos.sub(from).len().raw() < Fx::ratio(1, 2).raw()).then_some(pos)
}

/// Every steep place on a map with something solid by it.
fn all_held(w: &World, (x0, x1): (i32, i32), (z0, z1): (i32, i32), every: usize) -> Vec<V3> {
    let (ground, o) = (w.terrain(), w.map_origin());
    let (mut asked, mut found) = (0, Vec::new());
    for z in (z0..z1).step_by(every) {
        for x in (x0..x1).step_by(every) {
            let (lx, lz) = (Fx::from_int(x).sub(o.x), Fx::from_int(z).sub(o.z));
            if !ground.on_land(sim::atlas::lower_land(lx, lz))
                || ground.downhill(sim::atlas::lower_land(lx, lz)).is_none()
            {
                continue;
            }
            asked += 1;
            if let Some(p) = held(&ground, lx, lz) {
                let p = p.add(o);
                // The Underfall's rim, 134 and 158 m up, where nobody can be:
                // two boxes less than a body apart, each putting it into the
                // other. Not a bank, and not what the rule is about.
                if f(p.y) < 100.0 {
                    found.push(p);
                }
            }
        }
    }
    println!("{asked} steep places asked, {} held", found.len());
    for p in found.iter().take(40) {
        println!("  {:.2} {:.2} {:.2}", f(p.x), f(p.y), f(p.z));
    }
    found
}

#[test]
fn no_bank_in_the_underfall_holds_a_body() {
    let w = alone(ArenaId::UNDERFALL);
    assert!(all_held(&w, (-420, 420), (-60, 720), 2).is_empty());
}

#[test]
fn no_bank_in_the_valley_holds_a_body() {
    let w = alone(ArenaId::HEARTH);
    assert!(all_held(&w, (-600, 600), (-600, 600), 3).is_empty());
}

/// The same to a player: let go on a bank over a rock's face with no key, they
/// come to rest on their feet, and space takes them off it.
#[test]
fn a_champion_at_the_foot_of_one_stands_and_jumps() {
    let mut w = alone(ArenaId::UNDERFALL);
    let o = w.map_origin();
    let ground = w.terrain();
    let raw = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let (x, z) = (raw(-6.1).sub(o.x), raw(-70.37).sub(o.z));
    let p = &mut w.players[0];
    p.pos = V3::new(
        x,
        ground.relief_at(sim::atlas::lower_land(x, z)).add(Fx::ONE),
        z,
    );
    p.vel = V3::ZERO;
    p.grounded = false;
    p.falling_from(p.pos.y);
    let mut rest = w.players[0].pos;
    for i in 0..300 {
        w.advance([Input::default(); 2]);
        if i == 240 {
            rest = w.players[0].pos;
        }
    }
    let p = w.players[0];
    assert!(p.grounded, "on their feet at {:?}", p.pos);
    assert_eq!(p.pos, rest, "and at rest");
    let space = Input {
        bits: Input::SPACE,
        ..Input::default()
    };
    let mut top = p.pos.y;
    for _ in 0..40 {
        w.advance([space, Input::default()]);
        top = top.max(w.players[0].pos.y);
    }
    let rose = f(top.sub(p.pos.y));
    assert!(rose > 2.0, "the jump rose {rose:.2} m");
}
