//! **The low hill** (`layout::CRAG_LAID` off, `docs/world/hill27`): walked up
//! from three sides and more, its standing stone out of reach of a jump and a
//! grab, and nothing on it holding a body. With the crag laid there is no low
//! hill and these say nothing.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::input::Travel;
use sim::underfall::{layout, perch};
use sim::{Class, Fx, Input, V3, World, valley, water};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn m(v: i32) -> f32 {
    v as f32 / 100.0
}

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}

/// Every mover, and the recruit (a Champion who has not stepped up).
fn bodies() -> Vec<(Class, bool)> {
    let mut out: Vec<(Class, bool)> = MOVERS.iter().map(|&c| (c, false)).collect();
    out.push((Class::Champion, true));
    out
}

fn body(class: Class, recruit: bool) -> World {
    let mut w = world(class);
    if recruit {
        w.advance([
            Input::default().travelling(Travel::NOVICE),
            Input::default(),
        ]);
        assert_eq!(w.players[0].class, sim::Class::Recruit);
    }
    w
}

/// Stand player one at a map point: on the ground there, or at `y`.
fn stand(w: &mut World, x: f32, z: f32, y: Option<f32>) {
    let o = w.map_origin();
    let at = V3::new(fx(x), Fx::ZERO, fx(z)).sub(o);
    let y = y.map(|v| fx(v).sub(o.y)).unwrap_or_else(|| {
        w.terrain()
            .floor_below(V3::new(at.x, Fx::from_int(130), at.z))
    });
    let p = &mut w.players[0];
    p.pos = V3::new(at.x, y, at.z);
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = y;
}

/// Where player one is on the map.
fn at(w: &World) -> [f32; 3] {
    let p = w.players[0].pos.add(w.map_origin());
    [f(p.x), f(p.y), f(p.z)]
}

/// The wire's look from player one toward a map point.
fn toward(w: &World, x: f32, z: f32) -> u16 {
    let p = at(w);
    ((z - p[2]).atan2(x - p[0]) / std::f32::consts::TAU * 65536.0) as i32 as u16
}

/// The builder's lair beside the ring, map metres.
const LAIR: (f32, f32) = (-206.0, 361.0);

#[test]
fn every_body_walks_up_from_three_sides() {
    if layout::CRAG_LAID {
        return;
    }
    // East, south and north of it, on the low ground.
    for (side, from) in [
        ("the east", (-118.0, 350.0)),
        ("the south", (-135.0, 300.0)),
        ("the north", (-175.0, 430.0)),
    ] {
        for (class, recruit) in bodies() {
            let mut w = body(class, recruit);
            stand(&mut w, from.0, from.1, None);
            let health = w.players[0].health;
            let mut up = false;
            // Walking, with a sidestep when something stands in the way.
            let (mut last, mut side_for) = (at(&w), 0);
            for n in 0..3600u32 {
                let p = at(&w);
                if (p[0] - LAIR.0).hypot(p[2] - LAIR.1) < 14.0 && p[1] > 33.0 {
                    up = true;
                    break;
                }
                if n % 30 == 29 {
                    if (p[0] - last[0]).hypot(p[2] - last[2]) < 0.5 {
                        side_for = 45;
                    }
                    last = p;
                }
                let mut keys = Input::W;
                if side_for > 0 {
                    side_for -= 1;
                    keys = Input::A;
                }
                let look = toward(&w, LAIR.0, LAIR.1);
                w.advance([Input::looking_at(keys, look, 0), Input::default()]);
                if w.players[0].health < health {
                    println!("hurt at {:?}, was at {p:?}", at(&w));
                    break;
                }
            }
            let p = at(&w);
            println!("{class:?} recruit {recruit} from {side}: up {up} at {p:?}");
            assert!(up, "{class:?} from {side} stops at {p:?}");
            assert_eq!(w.players[0].health, health, "{class:?} from {side}");
        }
    }
}

/// Jumps and grabs, from every set stone and from the turf all round: nobody
/// gets within two metres of the standing stone's head. The classes' own air
/// moves do (`docs/world/hill27`), and that is allowed.
#[test]
fn no_jump_or_grab_reaches_the_standing_stones_head() {
    if layout::CRAG_LAID {
        return;
    }
    let (sx, sz, _, top, ..) = perch::STANDING;
    let (sx, sz, head) = (m(sx), m(sz), m(top));
    let mut froms: Vec<(f32, f32, Option<f32>)> = perch::SET
        .iter()
        .map(|s| (m(s.x), m(s.z), Some(m(s.top))))
        .collect();
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        froms.push((sx + 5.5 * a.cos(), sz + 5.5 * a.sin(), None));
    }
    for (class, recruit) in bodies() {
        let base = body(class, recruit);
        let mut best = 0.0f32;
        for &(x, z, y) in &froms {
            for start in [0u32, 8, 16, 24, 32, 40] {
                for gap in [12u32, 30] {
                    let mut w = base.clone();
                    stand(&mut w, x, z, y);
                    for i in 0..300u32 {
                        let mut keys = Input::W;
                        if i >= start && (i - start) % gap < gap - 4 {
                            keys |= Input::SPACE;
                        }
                        let look = toward(&w, sx, sz);
                        w.advance([Input::looking_at(keys, look, 0), Input::default()]);
                        best = best.max(at(&w)[1]);
                    }
                }
            }
        }
        println!("{class:?} recruit {recruit}: feet at most {best:.1}, head {head:.1}");
        assert!(best < head - 2.0, "{class:?} recruit {recruit}: {best}");
    }
}

/// Where a body is let go of over the hill: a grid over all of it, and a finer
/// one round the ring and round every big stone.
fn drops() -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 0..40 {
        for k in 0..40 {
            out.push((-240.0 + i as f32 * 3.0, 305.0 + k as f32 * 3.0));
        }
    }
    let mut fine = |x: f32, z: f32, r: i32| {
        for i in -r..=r {
            for k in -r..=r {
                out.push((x + i as f32 * 0.9, z + k as f32 * 0.9));
            }
        }
    };
    fine(m(perch::STANDING.0), m(perch::STANDING.1), 13);
    for b in perch::BOULDERS {
        fine(m(b.0), m(b.1), 7);
    }
    for s in perch::SCARP {
        fine(m(s.x), m(s.z), 6);
    }
    out
}

#[test]
fn a_body_dropped_on_the_hill_is_held_nowhere() {
    if layout::CRAG_LAID {
        return;
    }
    let base = world(Class::Champion);
    let origin = base.map_origin();
    let (mut tried, mut held) = (0, Vec::new());
    for (x, z) in drops() {
        let flat = V3::new(fx(x), Fx::ZERO, fx(z)).sub(origin);
        let under = base
            .terrain()
            .floor_below(V3::new(flat.x, Fx::from_int(130), flat.z));
        let from = V3::new(flat.x, under.add(Fx::from_int(3)), flat.z);
        // Not a place a body can be: inside a stone.
        let clear = base.terrain().resolve(from, V3::ZERO, false);
        if f(clear.pos.sub(from).len()) > 0.02 || clear.grounded {
            continue;
        }
        let mut w = base.clone();
        let p = &mut w.players[0];
        p.pos = from;
        p.grounded = false;
        p.fall_over = from.y;
        p.health = 1_000_000;
        tried += 1;
        // Free, or still on the move: a slide down the west wall's face is
        // long, and holds nobody.
        let mut was = [0.0f32; 3];
        let free = (0..900u32).any(|n| {
            if n == 780 {
                was = self::at(&w);
            }
            w.advance([Input::default(); 2]);
            let p = &w.players[0];
            p.grounded || p.ledge.is_some() || water::afloat(p, &w.terrain())
        });
        let now = self::at(&w);
        let moved = (now[0] - was[0]).hypot(now[2] - was[2]) + (now[1] - was[1]).abs();
        if !free && moved < 0.5 {
            held.push((x, z));
        }
    }
    println!("{tried} drops on the low hill, {} held", held.len());
    assert!(tried > 2000, "only {tried}");
    assert!(held.is_empty(), "held: {held:?}");
}
