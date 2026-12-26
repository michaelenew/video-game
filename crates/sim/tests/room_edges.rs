//! **A room's raised floor is a wall from outside it.** A room on the map keeps
//! its own floor, and where that ends high over the land beside it there may
//! be no box on its edge. A body that walked or jumped into such an edge was
//! stood on the top of it at once, six metres up in the Saddle against the
//! back of the Cliffs (2026-12-26), because only land asked whether a step was
//! too high.

use sim::arena::Terrain;
use sim::fixed::Fx;
use sim::math::V3;
use sim::tuning as t;

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

/// Every place where the map's rooms end over the land: a point a little
/// outside the edge, and the way in.
fn edges(g: &Terrain) -> Vec<(V3, V3)> {
    let a = sim::atlas::valley();
    let half = Fx::ratio(1, 2);
    let mut out = Vec::new();
    for p in a.places.iter().filter(|p| p.pad) {
        let (lo, hi) = (p.lo, p.hi);
        let (wide, deep) = (hi.0.sub(lo.0).to_int(), hi.1.sub(lo.1).to_int());
        let mut side = |x: Fx, z: Fx, way: V3| {
            let at = V3::new(x, Fx::ZERO, z).sub(way.scale(half)).sub(g.origin());
            out.push((at, way));
        };
        for k in 0..deep {
            let z = lo.1.add(m(k)).add(half);
            side(lo.0, z, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
            side(hi.0, z, V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO));
        }
        for k in 0..wide {
            let x = lo.0.add(m(k)).add(half);
            side(x, lo.1, V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE));
            side(x, hi.1, V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE.neg()));
        }
    }
    out
}

/// Walked into and jumped into, from outside: no frame lifts a body further
/// than a step and the steepest slope would.
#[test]
fn nobody_is_stood_on_top_of_a_room_by_walking_into_it() {
    let a = sim::atlas::valley();
    let g = Terrain::placed(a, sim::arena::ArenaId::HEARTH.get());
    let fast = m(9);
    let run = fast.mul(sim::DT);
    let most = t::terrain_steepest()
        .mul(run)
        .add(t::step_over())
        .add(Fx::ratio(1, 100));
    let (mut asked, mut wrong) = (0, Vec::new());
    for (out, way) in edges(&g) {
        let floor = g.relief_at(V3::new(out.x, m(400), out.z));
        for (up, vy) in [(Fx::ZERO, Fx::ZERO), (Fx::ONE, m(-3))] {
            let mut pos = V3::new(out.x, floor.add(up), out.z);
            let mut vel = V3::new(way.x.mul(fast), vy, way.z.mul(fast));
            let mut stood = up == Fx::ZERO;
            for _ in 0..12 {
                let want = pos.add(vel.scale(sim::DT));
                let r = g.resolve_a_step(want, vel, stood);
                asked += 1;
                let lift = r.pos.y.sub(want.y);
                if lift.raw() > most.raw() {
                    wrong.push((want, lift));
                    break;
                }
                (pos, stood) = (r.pos, r.grounded);
                vel = V3::new(
                    way.x.mul(fast),
                    r.vel.y.sub(m(42).mul(sim::DT)),
                    way.z.mul(fast),
                );
            }
        }
    }
    println!("{asked} steps, {} lifted", wrong.len());
    for (at, lift) in wrong.iter().step_by(wrong.len() / 12 + 1) {
        let p = at.add(g.origin());
        println!("  map ({:?}, {:?}, {:?}) up {lift:?}", p.x, p.y, p.z);
    }
    assert!(asked > 10_000);
    assert!(wrong.is_empty());
}
