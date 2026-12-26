//! **Nobody is left hanging by the way back up** (round 10,
//! `docs/world/water10/README.md`). A blind walker hung in the air at map
//! `y` 9.5 for 1200 frames after walking off a ledge by the wreck, until a
//! `raw w` freed it. It was caught on a *rim*: the engine lets a body falling
//! beside a box catch its top edge at the hands (`Terrain::ledge_near`), and
//! holds the edge whether or not there is room to climb onto it
//! (`Terrain::room_on_top`, the engine's: a shelf under a roof is gone along
//! hand over hand). The debris heaps against the terraces' faces
//! (`underfall::debris`) were each tread narrower than the one below, so the
//! lower tread's top showed as a strip 0.1 to 0.6 m wide beside the next
//! tread's wall, a rim with no room on it; the walker's only inputs were
//! forward, which presses into a wall that cannot be climbed, and nothing
//! lets go of one.
//!
//! This walks bodies off every tier over the heap's neighbourhood, in four
//! directions, and asks that none ends still on an edge it cannot climb after
//! a push into its wall: 326 of 15,832 such walks did before the heaps' treads
//! were widened one over another (0.5 m on each flank), none of them after.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};

fn novice() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

fn cm(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

/// Walk bodies, off each tier, over `xs` and `zs` (map centimetres, a lattice
/// of `step` each way), in four directions; the ones that end hanging from
/// an edge a push into its wall does not climb: `(x, z, tier, y)` of each.
fn hangs(xs: (i32, i32), zs: (i32, i32), step: (usize, usize)) -> (u32, Vec<(i32, i32, i32, i32)>) {
    let mut w = novice();
    // Nobody else in it: the Brackenmaw on its loop is a third of a frame
    // and no part of the question.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    let o = w.map_origin();
    let (mut walks, mut stuck) = (0, Vec::new());
    for tier in [36, 27, 18, 9] {
        for x in (xs.0..=xs.1).step_by(step.0) {
            for z in (zs.0..=zs.1).step_by(step.1) {
                let probe = V3::new(
                    m(x).sub(o.x),
                    Fx::ratio(tier * 100 + 10, 100).sub(o.y),
                    m(z).sub(o.z),
                );
                let y = cm(w.terrain().ground_under(probe).add(o.y));
                // Standing on this tier here, not under it or on a heap.
                if (y - tier * 100).abs() > 3 {
                    continue;
                }
                for (dx, dz) in [(0, 1), (1, 1), (-1, 1), (1, 0)] {
                    let p = &mut w.players[0];
                    p.pos = V3::new(m(x).sub(o.x), m(y).sub(o.y), m(z).sub(o.z));
                    p.vel = V3::ZERO;
                    p.grounded = true;
                    p.health = p.health.max(1000);
                    let aim = sim::math::atan2_turns(m(dz * 100), m(dx * 100)).raw() as u16;
                    for _ in 0..170 {
                        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
                    }
                    walks += 1;
                    let p = &w.players[0];
                    if !p.ledge.is_some() {
                        continue;
                    }
                    // Into the wall of the edge it holds: does she climb?
                    let n = p.ledge.edge.normal;
                    let into = sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16;
                    // Pushed in until she has climbed it (the edge let go
                    // of: she is up): a body that climbs and walks on across
                    // the top, off its far side and onto another rim, was
                    // never left hanging by the first.
                    for _ in 0..150 {
                        w.advance([Input::looking_at(Input::W, into, 0), Input::new(0)]);
                        if !w.players[0].ledge.is_some() {
                            break;
                        }
                    }
                    if w.players[0].ledge.is_some() {
                        let p = w.players[0].pos;
                        stuck.push((cm(p.x.add(o.x)), cm(p.z.add(o.z)), tier, cm(p.y.add(o.y))));
                    }
                }
            }
        }
    }
    (walks, stuck)
}

/// **Nothing hangs round the heap at the spawn's column** (`x` -21), the one
/// at `x` 79 or the scramble by the wreck's way back: walked off every tier, in four directions, on a lattice over
/// each, a body never ends hanging from a rim it cannot climb.
#[test]
fn nobody_hangs_from_the_heaps() {
    for (name, xs) in [
        ("x -21", (-3400, -1300)),
        ("x 79", (6800, 8000)),
        // And the scramble of slabs by the wreck's way back
        // (`underfall::scramble`, moved in round 11 from x -72..-58 to the
        // wreck's own line, x -64..-42), which has rims of its own.
        ("the scramble, x -64 to -32", (-6700, -3100)),
    ] {
        let (walks, stuck) = hangs(xs, (3000, 7600), (53, 131));
        println!(
            "the heap at {name}: {walks} walks, {} left hanging",
            stuck.len()
        );
        for s in stuck.iter().take(10) {
            println!(
                "  hung at x {} z {} (from tier {}) y {}",
                s.0, s.1, s.2, s.3
            );
        }
        assert!(walks > 1000, "{walks} walks");
        assert!(
            stuck.is_empty(),
            "{} bodies left hanging round the heap at {name}",
            stuck.len()
        );
    }
}

/// **The exact walk of the report, kept**: from the second terrace at map
/// (-30.96, 58.5), `y` 18, walking toward +x +z (W held, looking that way),
/// the body fell onto the heap's flank and hung at (-25.33, 9.47, 64.02) from
/// the edge (-24.76, 11.36, 64.02) for as long as it was left. It lands now.
#[test]
fn the_walk_that_hung_a_blind_walker_lands() {
    let mut w = novice();
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new(m(-3096).sub(o.x), m(1810).sub(o.y), m(5850).sub(o.z));
    p.vel = V3::ZERO;
    p.grounded = false;
    let aim = sim::math::atan2_turns(m(100), m(100)).raw() as u16;
    for _ in 0..500 {
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
    }
    let p = &w.players[0];
    assert!(!p.ledge.is_some(), "still hanging");
    assert!(p.grounded, "in the air at y {}", cm(p.pos.y.add(o.y)));
}

/// **Nothing hangs under the perch at map (89.2, 7.7, 69.9).** The tree there
/// carries a spiral of boards (`underfall::columns`), and its own top, the
/// made trunk standing flush on it, was a rim under a board: no room to climb
/// on to it, and the roof over it kept the hold for good. A neighbour's trunk
/// 2.8 m off ended the same way under the perch. Bodies are sent at the trunk
/// from all round, from under the rim to over the perch, walking and jumping;
/// none ends still holding an edge after being pushed into it.
#[test]
fn nothing_hangs_under_the_perch_by_the_heap() {
    let mut w = novice();
    let o = w.map_origin();
    let (tx, tz) = (8907, 6974);
    let (mut walks, mut stuck) = (0, Vec::new());
    for k in 0..24 {
        let a = k * 65536 / 24;
        let d = V3::from_turns(Fx::from_raw(a));
        for r in [80, 120, 200, 300] {
            // Feet heights, centimetres; 0 is the ground.
            for h in [670, 800, 920, 1070, 0] {
                for jump in [false, true] {
                    let x = m(tx).add(d.x.mul(m(r))).sub(o.x);
                    let z = m(tz).add(d.z.mul(m(r))).sub(o.z);
                    let y = if h == 0 {
                        w.terrain().relief_at(sim::atlas::lower_land(x, z))
                    } else {
                        m(h).sub(o.y)
                    };
                    let p = &mut w.players[0];
                    p.pos = V3::new(x, y, z);
                    p.vel = V3::ZERO;
                    p.grounded = h == 0;
                    p.fall_over = y;
                    p.ledge = sim::state::Ledge::NONE;
                    p.health = 1000;
                    let mut held = 0;
                    for f in 0..440 {
                        let p = &w.players[0];
                        let aim = if p.ledge.is_some() {
                            let n = p.ledge.edge.normal;
                            sim::math::atan2_turns(n.z.neg(), n.x.neg())
                        } else {
                            sim::math::atan2_turns(
                                m(tz).sub(o.z).sub(p.pos.z),
                                m(tx).sub(o.x).sub(p.pos.x),
                            )
                        };
                        let hop = jump && f % 60 < 30 && !p.ledge.is_some() && f < 240;
                        let bits = Input::W | if hop { Input::SPACE } else { 0 };
                        w.advance([Input::looking_at(bits, aim.raw() as u16, 0), Input::new(0)]);
                        if f >= 240 && w.players[0].ledge.is_some() {
                            held += 1;
                        }
                    }
                    walks += 1;
                    if held >= 190 {
                        let p = w.players[0].ledge.edge.at;
                        stuck.push((cm(p.x.add(o.x)), cm(p.y.add(o.y)), cm(p.z.add(o.z))));
                    }
                }
            }
        }
    }
    println!("{walks} walks, {} left hanging", stuck.len());
    for s in stuck.iter().take(10) {
        println!("  hung on x {} y {} z {}", s.0, s.1, s.2);
    }
    assert!(walks >= 960, "{walks} walks");
    assert!(stuck.is_empty(), "{} left hanging", stuck.len());
}
