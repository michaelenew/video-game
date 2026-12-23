//! **No pocket on the Lip holds a body** (the engine lead, 2026-12-23: two
//! places, (-37.7, 36, 34.3) by the wreck's tongue and (-15.2, 18, 54.5)
//! among the fallen boulders of the second tier, that a body "cannot walk or
//! dodge out of"). The measure that found them gave a body half a second after
//! walking into the corner, and half a second is less than the climb it was in
//! the middle of: the rock there is an edge at chest height, a walk into it
//! catches it, and the hands pull the body up onto it. So what is asked here
//! is that every mover, walked into each of those two places and into every
//! such corner of the Lip from where a body walks, is a metre or more away in
//! a second and a half by walking or dodging some way.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::{Class, Fx, Input, V3, World, valley};

fn fx(v: i32) -> Fx {
    Fx::from_int(v)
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
    w.players[1].health = 0;
    w
}

/// Whether a body can be at `feet` at all: nothing pushes it any way.
fn clear(w: &World, feet: V3) -> bool {
    let up = feet.add(V3::new(Fx::ZERO, Fx::ratio(1, 10), Fx::ZERO));
    let got = w.terrain().resolve(up, V3::ZERO, false).pos;
    got.sub(up).flat_len() < Fx::ratio(1, 20) && got.y.sub(up.y).abs() < Fx::ratio(1, 20)
}

/// A map point, given in centimetres, as the world's own.
fn at(w: &World, p: [i32; 3]) -> V3 {
    V3::new(
        Fx::ratio(p[0], 100),
        Fx::ratio(p[1], 100),
        Fx::ratio(p[2], 100),
    )
    .sub(w.map_origin())
}

/// `w` with its first fighter stood at `feet` and walked `heading` (a turn in
/// 65536ths) for `frames`.
fn walked(w: &World, feet: V3, heading: u16, frames: u32) -> World {
    let mut t = w.clone();
    let p = &mut t.players[0];
    (p.pos, p.vel, p.grounded) = (feet, V3::ZERO, true);
    for _ in 0..frames {
        t.advance([Input::looking_at(Input::W, heading, 0), Input::default()]);
    }
    t
}

/// The first way out that takes the body a metre or more in a second and a
/// half, walking or dodging in eight directions; else the furthest any got.
fn way_out(w: &World) -> Result<(), Fx> {
    let from = w.players[0].pos;
    let mut most = Fx::ZERO;
    for keys in [Input::W, Input::W | Input::SHIFT] {
        for k in 0..8u16 {
            let mut now = w.clone();
            for i in 0..90 {
                let mut keys = keys;
                // The dodge is a press.
                if i % 45 >= 3 {
                    keys &= !Input::SHIFT;
                }
                now.advance([Input::looking_at(keys, k * 0x2000, 0), Input::default()]);
                let far = now.players[0].pos.sub(from).flat_len();
                most = most.max(far);
                if far > Fx::ONE {
                    return Ok(());
                }
            }
        }
    }
    Err(most)
}

/// The two places, as they were reported (centimetres).
const POCKETS: [[i32; 3]; 2] = [[-3770, 3600, 3427], [-1523, 1800, 5455]];

#[test]
fn every_mover_walks_out_of_the_two_reported_corners() {
    let mut held = Vec::new();
    for class in MOVERS {
        let w = world(class);
        for p in POCKETS {
            for heading in 0..16u16 {
                for frames in [10, 40, 90] {
                    let t = walked(&w, at(&w, p), heading * 0x1000, frames);
                    if let Err(most) = way_out(&t) {
                        held.push(format!(
                            "{class:?} {p:?} heading {heading} for {frames}: {most:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(held.is_empty(), "{held:#?}");
}

/// Places where a body stands against rock on three ways in eight or more,
/// round the solids of a square of the map (as `tests/stone_corners.rs`
/// finds them): `(feet, the way into the corner)`.
fn corners(w: &World, lo: (i32, i32), hi: (i32, i32)) -> Vec<(V3, u16)> {
    let terr = w.terrain();
    let up = |y: Fx| V3::new(Fx::ZERO, y, Fx::ZERO);
    let r = sim::tuning::body_radius();
    let mut out = Vec::new();
    let mut boxes: Vec<_> = terr
        .near(
            V3::new(fx(lo.0), Fx::ZERO, fx(lo.1)),
            V3::new(fx(hi.0), Fx::ZERO, fx(hi.1)),
        )
        .filter(|s| s.max.y.sub(s.min.y) > Fx::ratio(3, 10))
        .collect();
    boxes.sort_by_key(|s| (s.min.x.raw(), s.min.z.raw(), s.min.y.raw()));
    boxes.dedup_by_key(|s| (s.min.x.raw(), s.min.z.raw(), s.min.y.raw()));
    for s in &boxes {
        let mid = s.min.add(s.max).scale(Fx::ratio(1, 2));
        let half = V3::new(s.max.x.sub(mid.x), Fx::ZERO, s.max.z.sub(mid.z));
        for k in 0..16 {
            let d = V3::from_turns(Fx::ratio(k, 16));
            let reach = half.x.max(half.z).add(r).add(Fx::ratio(1, 2));
            let p = mid.add(d.scale(reach));
            // The footing beside it, at its own foot or at its top.
            for over in [s.min.y.add(fx(2)), s.max.y.add(fx(1))] {
                let feet = V3::new(p.x, terr.floor_below(V3::new(p.x, over, p.z)), p.z);
                if feet.x < fx(lo.0) || feet.x > fx(hi.0) || feet.z < fx(lo.1) || feet.z > fx(hi.1)
                {
                    continue;
                }
                // The Lip and its tiers: nothing on the plain.
                if feet.y < fx(8) {
                    continue;
                }
                let (mut shut, mut open) = (0, V3::ZERO);
                for j in 0..8 {
                    let e = V3::from_turns(Fx::ratio(j, 8));
                    let to = feet.add(e.scale(Fx::ratio(3, 5))).add(up(Fx::ratio(1, 10)));
                    let got = terr.resolve(to, V3::ZERO, false).pos;
                    if got.sub(to).flat_len() > Fx::ratio(1, 10) {
                        shut += 1;
                    } else {
                        open = open.add(e);
                    }
                }
                if (3..8).contains(&shut) && open.flat_len() > Fx::ONE && clear(w, feet) {
                    let out_way = open.normalized();
                    let into =
                        sim::math::atan2_turns(out_way.z.neg(), out_way.x.neg()).raw() as u16;
                    out.push((feet, into));
                }
            }
        }
    }
    out.sort_by_key(|(p, h)| (p.x.raw(), p.z.raw(), p.y.raw(), *h));
    out.dedup();
    out
}

/// A lattice half a metre apart, two metres each way of a reported place, on
/// whatever footing is there, walked eight ways.
fn lattice(w: &World, p: [i32; 3]) -> Vec<(V3, u16)> {
    let terr = w.terrain();
    let mut out = Vec::new();
    for dx in -4..=4 {
        for dz in -4..=4 {
            let q = at(w, [p[0] + dx * 50, p[1] + 200, p[2] + dz * 50]);
            let feet = V3::new(q.x, terr.floor_below(q), q.z);
            if !clear(w, feet) {
                continue;
            }
            for h in 0..8u16 {
                out.push((feet, h * 0x2000));
            }
        }
    }
    out
}

#[test]
fn no_corner_of_the_lip_holds_a_body() {
    let w = world(Class::Champion);
    assert_eq!(w.map_origin(), V3::ZERO, "the test's metres are the map's");
    let mut places = corners(&w, (-130, 24), (130, 78));
    let found = places.len();
    for p in POCKETS {
        places.extend(lattice(&w, p));
    }
    println!("{found} corners, {} walks in all", places.len());
    assert!(found > 500, "{found} corners");
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let held: Vec<String> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..workers)
            .map(|k| {
                let (w, places) = (&w, &places);
                s.spawn(move || {
                    let mut held = Vec::new();
                    for &(feet, into) in places.iter().skip(k).step_by(workers) {
                        let t = walked(w, feet, into, 40);
                        if let Err(most) = way_out(&t) {
                            held.push(format!("{feet:?} into {into}: {most:?}"));
                        }
                    }
                    held
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(held.is_empty(), "{} held: {:#?}", held.len(), held);
}
