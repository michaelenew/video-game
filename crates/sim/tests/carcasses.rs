//! **A carcass is never taken away in sight, and the dead never keep the
//! living asleep** (`sim::breed::world`, `Pool::cleared`): one animal after
//! another is killed in front of a fighter who looks on, where a dozen more
//! sleep round him. Every one of the dead lies on where it fell, on every
//! frame, and there is always a living one awake.

use sim::arena::ArenaId;
use sim::breed::world::{self as bw, LIVE};
use sim::{Class, Fx, Input, V3, World};

/// How many are killed: more than the four records and the two places, and
/// as many as sleep within reach of one home, less the one left alive
/// (four since the knots, 2026-12-28: kin lie together with open ground between,
/// so no home has ten within reach; it was nine).
const KILLS: usize = 4;

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Where the most of them sleep within reach (map metres).
fn thick() -> (i32, i32) {
    let near = f(sim::tuning::bred_near()) - 4.0;
    let homes = (0..bw::KINDS).map(sim::breed::homes::home);
    let round = |(x, z): (i32, i32)| {
        let all = (0..bw::KINDS).map(sim::breed::homes::home);
        all.filter(|h| ((h.0 - x) as f32).hypot((h.1 - z) as f32) < near)
            .count()
    };
    let best = homes.max_by_key(|&h| round(h)).unwrap();
    println!("{} sleep round {best:?}", round(best));
    best
}

#[test]
fn four_dead_in_one_view_all_lie_on_and_the_living_still_wake() {
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    let (x, z) = thick();
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    let o = w.map_origin();
    let (x, z) = (x.sub(o.x), z.sub(o.z));
    let floor = |w: &World, x: Fx, z: Fx| {
        w.terrain()
            .floor_below(V3::new(x, Fx::from_int(20).sub(o.y), z))
    };
    let here = V3::new(x, floor(&w, x, z), z);
    // He looks along +x, and does not move.
    let on = |w: &mut World| {
        w.players[0].pos = here;
        w.players[0].vel = V3::ZERO;
        w.players[0].health = 1000;
        w.advance([Input::looking_at(0, 0, 0)]);
    };
    on(&mut w);
    let mut dead: Vec<(usize, bw::Live, Vec<V3>)> = Vec::new();
    let strewn = |w: &World, l: &bw::Live| {
        let mut at = [V3::ZERO; sim::breed::mind::MAX_SWARM];
        let n = bw::swarm_fallen(l, &w.terrain(), &mut at);
        at[..n].to_vec()
    };
    let mut most = 0;
    for kill in 0..KILLS {
        let slot = (0..LIVE)
            .filter(|&s| w.bred.live[s].alive())
            .max_by_key(|&s| bw::is_swarm(w.bred.live[s].kind as usize))
            .unwrap_or_else(|| panic!("nobody is awake after {kill} dead"));
        // In front of him, in a row, nothing on it but the ground.
        let (ax, az) = (
            here.x.add(Fx::from_int(24)),
            here.z.add(Fx::from_int(3 * kill as i32 - 14)),
        );
        let y = floor(&w, ax, az);
        let l = &mut w.bred.live[slot];
        (l.x, l.y, l.z) = (ax.raw(), y.raw(), az.raw());
        (l.act, l.surface) = (0, 0);
        let kind = l.kind as usize;
        w.bred.hurt(slot, 100_000);
        on(&mut w);
        let l = w
            .bred
            .body_of(kind, w.frame as i32, o, &w.terrain(), false)
            .unwrap();
        dead.push((kind, l, strewn(&w, &l)));
        for _ in 0..90 {
            on(&mut w);
            for (kind, was, parts) in &dead {
                let l = w
                    .bred
                    .body_of(*kind, w.frame as i32, o, &w.terrain(), false)
                    .unwrap_or_else(|| panic!("U{kind} is gone, {} dead", dead.len()));
                assert!(!l.alive());
                let moved = f(sim::math::wide_len(l.pos().sub(was.pos())));
                let turned = (l.facing().raw() - was.facing().raw()) as i16 as f32 / 65536.0;
                assert!(moved < 0.1, "U{kind} moved {moved}");
                assert!(turned.abs() < 0.005, "U{kind} turned {turned}");
                let now = strewn(&w, &l);
                assert_eq!(now.len(), parts.len());
                for (a, b) in now.iter().zip(parts) {
                    let far = f(sim::math::wide_flat_dist(*a, *b));
                    assert!(far < 0.15, "one of U{kind}'s swarm moved {far}");
                }
            }
        }
        let held = w.bred.live.iter().filter(|l| l.here() && !l.alive());
        let held = held.count();
        most = most.max(held);
        println!(
            "{} dead: {held} hold a record, {} alive",
            dead.len(),
            w.bred.live.iter().filter(|l| l.alive()).count()
        );
        assert!(held < LIVE, "the dead have every record");
    }
    let swarms = dead.iter().filter(|d| !d.2.is_empty()).count();
    println!("{swarms} of them swarms; at most {most} records with the dead");
    assert!(std::mem::size_of::<bw::Pool>() <= 1024);
}

/// **Out of sight they make way**: the two places and the records are not
/// filled for good.
#[test]
fn killed_out_of_sight_they_give_their_records_up() {
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = Default::default();
    let mut at = w.players[0].pos;
    at.x = Fx::from_int(thick().0).sub(w.map_origin().x);
    at.z = Fx::from_int(thick().1).sub(w.map_origin().z);
    at.y = w.terrain().floor_below(at);
    let mut killed = 0;
    for f in 0..900 {
        w.players[0].pos = at;
        w.players[0].health = 1000;
        // Always the other way from the last of them.
        w.advance([Input::looking_at(0, 0, 0)]);
        if f % 60 == 0
            && killed < KILLS
            && let Some(s) = (0..LIVE).find(|&s| w.bred.live[s].alive())
        {
            let l = &mut w.bred.live[s];
            l.x = at.x.sub(Fx::from_int(15)).raw();
            l.z = at.z.raw();
            w.bred.hurt(s, 100_000);
            killed += 1;
        }
    }
    for _ in 0..5 {
        w.advance([Input::looking_at(0, 0, 0)]);
    }
    let held = w.bred.live.iter().filter(|l| l.here() && !l.alive());
    let held = held.count();
    println!("{killed} killed behind him: {held} records with the dead");
    assert_eq!(killed, KILLS);
    assert!(w.bred.live.iter().any(|l| l.alive()), "the last one sleeps");
}
