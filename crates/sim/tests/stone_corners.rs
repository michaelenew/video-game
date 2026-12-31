//! **Nobody is held between the rock and a stone** (the Shelf lead,
//! 2026-12-23: 30 of 96 stones raised at one corner of the mountain held the
//! Elementalist who raised them, walking, jumping and dodging). The terrain
//! pushes a body out of the rock and into the stone, and the stone pushes it
//! back into the rock (`Terrain::resolve`, then `stones::resolve_body`), and a
//! body the two of them disagree about goes nowhere.

use sim::arena::ArenaId;
use sim::class::{Mechanic, Structure};
use sim::{Class, Fx, Input, V3, World, valley};

fn fx(v: i32) -> Fx {
    Fx::from_int(v)
}

/// At the giant root even a 12 mm overlap could pin a swimmer. A flat
/// wall alone leaves room to slide around the same stone.
#[test]
fn a_shallow_overlap_gives_way_only_in_a_corner() {
    use sim::arena::{Solid, Terrain};
    use sim::stones;

    let mut place = Terrain::bare(ArenaId::PROVING_GROUND.get());
    let radius = sim::tuning::body_radius();
    let feet = V3::new(radius, fx(12), radius);
    let mut stone = Structure::raised(feet);
    stone.age = stone.rise + 1;
    let reach = radius.add(stone.radius());
    let check = |place: &Terrain, axis: V3, wedged: bool| {
        let mut field = [None; stones::MAX_STONES];
        let mut stone = stone;
        stone.at = feet.add(axis.scale(reach.sub(Fx::ratio(12, 1000))));
        field[0] = Some(stone);
        let rock = place.resolve(feet, V3::ZERO, false);
        let pushed = stones::resolve_body(&field, rock.pos, rock.vel, rock.grounded, false);
        assert_ne!(rock.pos, pushed.pos);
        let answer = stones::resolve_against(&field, place, rock, false);
        assert_eq!(answer.pos, if wedged { rock.pos } else { pushed.pos });
    };

    place.raise(Solid::new(
        V3::new(fx(-2), fx(10), fx(-3)),
        V3::new(fx(0), fx(16), fx(3)),
    ));
    check(&place, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), false);
    place.raise(Solid::new(
        V3::new(fx(-3), fx(10), fx(-2)),
        V3::new(fx(3), fx(16), fx(0)),
    ));
    check(
        &place,
        V3::new(Fx::ONE, Fx::ZERO, Fx::ONE).normalized(),
        true,
    );
}

/// Places where a body stands against rock on two sides or more: `(feet, the
/// way out)`, found round the solids of a square of the map.
fn corners(w: &World, lo: (i32, i32), hi: (i32, i32), most: usize) -> Vec<(V3, V3)> {
    let terr = w.terrain();
    let up = |y: Fx| V3::new(Fx::ZERO, y, Fx::ZERO);
    let r = sim::tuning::body_radius();
    let mut out: Vec<(V3, V3)> = Vec::new();
    let at = |x: i32| fx(x);
    let mut boxes: Vec<_> = terr
        .near(
            V3::new(at(lo.0), Fx::ZERO, at(lo.1)),
            V3::new(at(hi.0), Fx::ZERO, at(hi.1)),
        )
        .filter(|s| s.max.y.sub(s.min.y) > fx(1))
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
            let from = V3::new(p.x, s.min.y.add(fx(2)), p.z);
            let feet = V3::new(p.x, terr.floor_below(from), p.z);
            if feet.y.sub(s.min.y).abs() > fx(2) {
                continue;
            }
            // Which ways a step is stopped, and which way is open.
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
            let free = terr.resolve(feet, V3::ZERO, true).pos.sub(feet).flat_len();
            if (3..8).contains(&shut) && open.flat_len() > Fx::ONE && free < Fx::ratio(1, 50) {
                out.push((feet, open.normalized()));
            }
        }
    }
    let every = out.len().div_ceil(most).max(1);
    out.into_iter().step_by(every).collect()
}

/// How far the most a body gets in half a second, walking or dodging. Not
/// jumping: a stone is something to be jumped, and a pocket in the rock that is
/// only jumped out of is not this fault.
fn best_way(w: &World) -> Fx {
    let from = w.players[0].pos;
    let mut most = Fx::ZERO;
    for keys in [Input::W, Input::W | Input::SHIFT] {
        for k in 0..8u16 {
            let mut now = w.clone();
            // Half a second of her own feet: a climb out of the water is not
            // being held, and is not counted (`Grip::Out`).
            let mut moved = 0;
            for _ in 0..90 {
                now.advance([Input::looking_at(keys, k * 0x2000, 0), Input::default()]);
                moved += u32::from(!now.players[0].ledge.is_some());
                if moved == 30 {
                    break;
                }
            }
            let p = now.players[0].pos.sub(from);
            most = most.max(p.flat_len());
        }
        if most > Fx::ONE {
            break;
        }
    }
    most
}

fn held_in(arena: ArenaId, lo: (i32, i32), hi: (i32, i32), most: usize) -> (usize, Vec<String>) {
    let mut w = World::arrive(
        [Class::Elementalist; 2],
        valley::Journey::default(),
        arena,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.players[1].health = 0;
    let mut held = Vec::new();
    let (mut tried, mut alone) = (0, 0);
    for (feet, out) in corners(&w, lo, hi, most) {
        // Into the corner, and one press of the left button there.
        let into = sim::math::atan2_turns(out.z.neg(), out.x.neg()).raw() as u16;
        let mut there = w.clone();
        let p = &mut there.players[0];
        (p.pos, p.vel, p.grounded) = (feet, V3::ZERO, true);
        for _ in 0..40 {
            there.advance([Input::looking_at(Input::W, into, 0), Input::default()]);
        }
        // Rock alone that holds her is another fault, and another test's.
        if best_way(&there) < Fx::ONE {
            alone += 1;
            println!("rock alone at {:?}", feet.add(w.map_origin()));
            continue;
        }
        // A stone out of the ground on the open side, touching her.
        for (off, turn) in [(6, 0), (9, 0), (11, 0), (9, 1), (9, -1)] {
            let mut now = there.clone();
            let feet = now.players[0].pos;
            let side = V3::new(out.z.neg(), Fx::ZERO, out.x).scale(Fx::ratio(turn, 2));
            let way = out.add(side).normalized();
            let mut stone = Structure::raised(feet.add(way.scale(Fx::ratio(off, 10))));
            stone.age = stone.rise + 1;
            let Mechanic::Structures(field) = &mut now.players[0].mechanic else {
                panic!("her stones")
            };
            field[0] = Some(stone);
            for _ in 0..20 {
                now.advance([Input::default(); 2]);
            }
            tried += 1;
            let got = best_way(&now);
            if got < Fx::ratio(3, 5) {
                held.push(format!("{feet:?} stone {off} turn {turn}: {got:?}"));
            }
        }
    }
    println!("{alone} held by rock alone");
    (tried, held)
}

#[test]
fn no_stone_holds_a_body_against_the_rock() {
    let mut all = Vec::new();
    for (arena, lo, hi, most) in [
        (ArenaId::UNDERFALL, (-450, 60), (-250, 700), 400),
        (ArenaId::HEARTH, (-120, -120), (120, 120), 150),
    ] {
        let t = std::time::Instant::now();
        let (tried, held) = held_in(arena, lo, hi, most);
        println!(
            "{lo:?}: {} held of {tried}, {:.1} s",
            held.len(),
            t.elapsed().as_secs_f32()
        );
        for h in held.iter().take(4) {
            println!("   {h}");
        }
        all.extend(held);
    }
    assert!(all.is_empty(), "{} held", all.len());
}
