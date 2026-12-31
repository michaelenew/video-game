//! Never warn of a shorter run at point blank, or leave the dangerous
//! stripe behind when a player evades and gives chase.
use sim::breed::{
    build::MoveKind,
    homes::{FIRST_HUNT, HARROW_HUNT_MARK},
    world::{self, Live},
};
use sim::{Class, Fx, World, tuning};

#[test]
fn charge_eats_the_lane_from_its_near_end_as_the_body_advances() {
    let mut w = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD);
    assert!(w.begin_harrow_hunt());
    let (x, z) = HARROW_HUNT_MARK;
    let ground = w.terrain();
    let spot = ground.over_the_lower(Fx::from_int(x), Fx::from_int(z));
    let (index, m) = world::moves_of(FIRST_HUNT)
        .0
        .into_iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Charge).map(|s| (i, s)))
        .unwrap();
    let mut l = Live {
        x: spot.x.raw(),
        z: spot.z.raw(),
        y: ground.floor_below(spot).raw(),
        act: 3,
        index: index as u8,
        kind: FIRST_HUNT as u8,
        health: 1000,
        dist: Fx::from_int(3).raw(),
        ..Live::EMPTY
    };
    let cue = |l: &Live| world::stone_cue(l, l.act_a as i32, w.map_origin(), &ground);
    let initial = cue(&l).unwrap().line.unwrap();
    // The pose solver can pull the final surge short of its nominal
    // distance. The warning must pass the bait at 3m and promise the
    // actual planted endpoint to within a centimetre.
    let mut end = l;
    end.act_a = (m.startup + m.active - 1) as i16;
    let run = world::stands(&end).x.sub(spot.x);
    assert!(run > tuning::first_charge_length().mul(Fx::ratio(9, 10)));
    assert!(initial.length.sub(run).abs() < Fx::ratio(1, 100));
    let finish = initial.from.x.add(initial.length);
    let mut live = 0;
    for tick in 0..m.startup + m.active {
        l.act_a = tick as i16;
        let root = world::stands(&l);
        l.y = ground.relief_at(root).raw();
        let travelled = root.x.sub(spot.x).max(Fx::ZERO);
        let Some(c) = cue(&l) else {
            assert!(travelled >= initial.length.sub(Fx::ratio(1, 100)));
            continue;
        };
        let line = c.line.unwrap();
        let behind = line.from.x.sub(initial.from.x);
        if c.live {
            live += 1;
            assert!(
                behind.sub(travelled).abs() < Fx::ratio(1, 100),
                "f{tick}: lane {behind:?} vs body {travelled:?}"
            );
        } else {
            assert_eq!(behind, Fx::ZERO);
        }
        assert!(
            line.from.x.add(line.length).sub(finish).abs() < Fx::ratio(1, 100),
            "tip shifted on f{tick}"
        );
    }
    assert!(live >= m.active - 1);
    l.act_a = (m.startup + m.active) as i16;
    assert!(cue(&l).is_none());
}
