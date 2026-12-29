//! **A kill is told as dead, and the mites that come to it as over it**, and only while on the
//! screen: a walker could not tell a kill from a thing that had left the picture.

use play::Session;
use sim::breed::{homes, world};
use sim::{Class, Fx, Input, V3, World};

const MITES: usize = 0;
const OTHER: usize = 12;

#[test]
fn a_kill_lies_dead_and_the_mites_crowd_over_it() {
    // As `sim/tests/bred_world.rs` lays it: a neighbour dead 12 m from the mites.
    let mut w = World::bred_hunt([Class::Champion; 2], MITES, 30);
    w.bred.slain &= !(1u64 << OTHER);
    w.bred.slain |= 1u64 << homes::TEACHER;
    w.players[1].health = 0;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    let mites = w.bred.slot_of(MITES).expect("the mites are awake");
    let other = w.bred.slot_of(OTHER).expect("its neighbour is awake");
    let home = w.bred.live[mites].pos();
    let origin = w.map_origin();
    let middle = V3::new(origin.x.neg(), home.y, Fx::from_int(96).sub(origin.z));
    let way = V3::new(middle.x.sub(home.x), Fx::ZERO, middle.z.sub(home.z)).normalized();
    // The pit's floor, not the bowl's over it.
    let ground = |w: &World, at: V3| V3 {
        y: w.terrain()
            .floor_below(V3::new(at.x, home.y.add(Fx::from_int(8)), at.z)),
        ..at
    };
    let at = ground(&w, home.add(way.scale(Fx::from_int(12))));
    let l = &mut w.bred.live[other];
    (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
    let health = i32::from(l.health);
    w.bred.hurt(other, health);
    // The fighter 8 m beyond it, looking back at it.
    let stand = ground(&w, home.add(way.scale(Fx::from_int(20))));
    w.players[0].pos = stand;

    let mut s = Session::new();
    s.run("start underfall champion");
    *s.world_mut() = w;
    let o = s.world().map_origin();
    let map = |v: Fx, o: Fx| v.add(o).to_f32_for_render();
    let look = format!(
        "look at {:.1} {:.1}; step 30",
        map(at.x, o.x),
        map(at.z, o.z)
    );
    s.run(&look);
    let r = s.run("obs");
    println!("{r}");
    assert!(r.contains("LYING DEAD"), "{r}");
    assert!(!r.contains("crowded over a dead body"), "not yet: {r}");
    for _ in 0..20 {
        s.run("step 60");
    }
    s.run(&look);
    let r = s.run("obs");
    println!("{r}");
    assert!(r.contains("crowded over a dead body"), "{r}");
    assert!(world::genome_of(MITES).mind.flocks_to_the_dead());
    // Turned away, neither is told.
    s.run("look +180; step 60");
    let r = s.run("obs");
    assert!(!r.contains("LYING DEAD"), "{r}");
}
