//! **Who built the spiral** (`docs/world/creatures/magic/stone.md`, "The
//! builder"; backlog 8): the Underfall's one sign of intent, the ordered spiral
//! of stones up the hill by its den, has a maker among the baked kinds. It is
//! found by its traits, never by row: the table is re-baked and rows move.

use sim::breed::bred::TABLE;
use sim::breed::build::length_m;
use sim::breed::habitat;
use sim::breed::homes;
use sim::breed::place::Place;
use sim::breed::stone::{self, Attack};
use sim::breed::world::{self, KINDS};
use sim::breed::{Fear, Magic, School};
use sim::fixed::Fx;
use sim::underfall::spray;
use sim::{Class, Input, V3, World};

/// The Underfall's kinds that [`habitat::builds`].
fn builders() -> Vec<usize> {
    (0..KINDS)
        .filter(|&k| TABLE[k].name.is_empty() && habitat::builds(&TABLE[k].genome))
        .collect()
}

fn the_builder() -> usize {
    let b = builders();
    assert_eq!(b.len(), 1, "the Underfall has one builder, found {b:?}");
    b[0]
}

#[test]
fn the_underfall_has_one_builder_and_it_wears_the_stone_hurl_look() {
    let k = the_builder();
    let g = &TABLE[k].genome;
    assert_eq!(g.organ.magic, Magic::Stone);
    assert_eq!(g.organ.schools.primary, School::Stone);
    // Its first look is the crusted forelimb: the Hurl's.
    assert_eq!(stone::attacks(g)[0], Some(Attack::Hurl), "not a hurler");
    assert_eq!(School::Stone.looks()[0].name, "look.stone.crusted_forelimb");
    // It fights what it meets (it is not prey), is no scavenger or swarm.
    assert_eq!(g.mind.fear, Fear::Fight);
    assert!(!g.mind.scavenger && g.mind.swarm.count == 0);
    // Big enough to have set a tread: Large, three metres and more.
    assert!(length_m(g.sliders.size) >= habitat::BUILDER_LENGTH);
    // And it guards a den: a leash the generator gave it for its work.
    assert!(g.mind.den > Fx::ZERO, "no den gene");
    assert_eq!(g.mind.den, habitat::builder_leash(g));
    // The kind lives in the web: a kind that died out would leave the spiral
    // with no maker.
    assert!(sim::breed::ecology_baked::PLACED[k].lives, "it died out");
}

#[test]
fn its_home_is_the_den_by_the_spiral_and_the_spiral_is_within_its_leash() {
    let k = the_builder();
    let g = &TABLE[k].genome;
    let (hx, hz) = homes::home(k);
    let (dx, dz) = spray::BUILDER_DEN;
    let off = (((hx - dx).pow(2) + (hz - dz).pow(2)) as f64).sqrt();
    assert!(
        off <= 12.0,
        "home ({hx},{hz}) is {off} m from the den's foot"
    );
    // The home is footing: dry, and on the floor of the basin or, with the low
    // hill, up on its shelf by the ring.
    let w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    let t = w.terrain();
    let (fx, fz) = (Fx::from_int(hx), Fx::from_int(hz));
    assert!(
        Place::water(&t, sim::atlas::lower_land(fx, fz)).is_none(),
        "its home is wet"
    );
    let floor = Place::floor(&t, sim::atlas::lower_land(fx, fz));
    if sim::underfall::layout::CRAG_LAID {
        assert!(floor.abs() < Fx::from_int(3));
    } else {
        let foot = sim::underfall::perch::SET.iter().map(|s| s.foot).max();
        let off = floor.sub(Fx::ratio(foot.unwrap(), 100)).abs();
        assert!(
            off < Fx::from_int(4),
            "{} m off the ring's ground",
            off.to_int()
        );
        // At home beside it: a few of its own lengths from the ring's middle.
        let (cx, cz) = (-193, 360);
        let d = (((cx - hx).pow(2) + (cz - hz).pow(2)) as f64).sqrt();
        assert!(d < 20.0, "{d} m from the ring's middle");
    }
    // Its leash, in metres, reaches the farthest tread of the way beside the
    // den, and the front way too.
    let leash = length_m(g.sliders.size).mul(g.mind.den);
    let reach = spray::work_reach((hx, hz));
    assert!(
        leash >= Fx::from_int(reach),
        "the leash is {} m and the work reaches {reach} m",
        leash.raw() as f64 / 65536.0
    );
    // With the low hill (`layout::CRAG_LAID` off) the work is the builder's
    // ring on its shelf (`underfall::perch::SET`); no tread stands.
    let ring = if sim::underfall::layout::CRAG_LAID {
        &[][..]
    } else {
        &sim::underfall::perch::SET[..]
    };
    for s in ring {
        let (cx, cz) = (s.x / 100, s.z / 100);
        let d = Fx::from_int((((cx - hx).pow(2) + (cz - hz).pow(2)) as f64).sqrt() as i32);
        assert!(d <= leash, "a set stone at ({cx},{cz}) is out of its leash");
    }
    let ways = if sim::underfall::layout::CRAG_LAID {
        &spray::WAYS[..2]
    } else {
        &[]
    };
    for way in ways {
        for t in way.treads {
            let (cx, cz) = ((t.x.0 + t.x.1) / 200, (t.z.0 + t.z.1) / 200);
            let d = Fx::from_int((((cx - hx).pow(2) + (cz - hz).pow(2)) as f64).sqrt() as i32);
            assert!(
                d <= leash,
                "{}: a tread at ({cx},{cz}) is out of its leash",
                way.name
            );
        }
    }
    // The leash is not the whole hill: with the crag, the north way's far foot
    // is out of it, so the maker does not own every stone on the mound. On the
    // low hill it keeps to its ring and no further.
    if sim::underfall::layout::CRAG_LAID {
        let north = spray::WAYS[2].entry;
        let far = (((north.0 / 100 - hx).pow(2) + (north.1 / 100 - hz).pow(2)) as f64).sqrt();
        assert!(
            far as i32 > leash.to_int(),
            "the leash covers the whole hill"
        );
    } else {
        assert!(leash.to_int() < 40, "{} m of leash", leash.to_int());
    }
}

fn arrive() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    w
}

fn stand(w: &mut World, at: V3) {
    let t = w.terrain();
    let y = t.floor_below(V3::new(at.x, Fx::from_int(130), at.z));
    w.players[0].pos = V3::new(at.x, y, at.z);
    w.players[1].pos = w.players[0].pos;
}

fn toward(w: &World, to: V3) -> Input {
    let p = &w.players[0];
    let d = V3::new(to.x.sub(p.pos.x), Fx::ZERO, to.z.sub(p.pos.z));
    let aim = sim::math::atan2_turns(d.z, d.x);
    Input::looking_at(
        Input::W,
        (aim.sub(p.carry_yaw).raw() as u32 & 0xFFFF) as u16,
        0,
    )
}

#[test]
fn it_keeps_to_its_den_for_a_passer_by_and_defends_it_up_close() {
    let k = the_builder();
    let mut w = arrive();
    let t = w.terrain();
    let home = world::home_in(k, w.map_origin(), &t);
    let off = |d: i32, dz: i32| {
        V3::new(
            home.x.add(Fx::from_int(d)),
            Fx::ZERO,
            home.z.add(Fx::from_int(dz)),
        )
    };
    // A passer-by thirty metres off, walking across: inside the wake, outside
    // what it feels (twenty). It wakes, and does nothing about it.
    // On the low hill that is the far side of its ring: the shelf falls away on
    // the others.
    let past = |side: i32| {
        if sim::underfall::layout::CRAG_LAID {
            off(side, -34)
        } else {
            off(32, side)
        }
    };
    stand(&mut w, past(0));
    let idle = [Input::default(); 2];
    let mut woke = false;
    let mut nearest = i64::MAX;
    for f in 0..240 {
        let side = past(if (f / 60) % 2 == 0 { 9 } else { -9 });
        let mut a = idle;
        a[0] = toward(&w, side);
        w.advance(a);
        if let Some(s) = w.bred.slot_of(k) {
            woke = true;
            let l = w.bred.live[s];
            let d = sim::math::wide_len(l.pos().sub(home)).raw() as i64;
            assert!(
                d < Fx::from_int(1).raw() as i64,
                "it left its den for a passer-by"
            );
            let to_us = sim::math::wide_len(l.pos().sub(w.players[0].pos)).raw() as i64;
            nearest = nearest.min(to_us);
        }
    }
    assert!(woke, "it never woke for somebody thirty metres off");
    assert!(nearest > Fx::from_int(25).raw() as i64);
    // Somebody who walks up to it is met. (On the low hill, along the shelf and
    // not through the ring's stones.)
    if !sim::underfall::layout::CRAG_LAID {
        stand(&mut w, off(2, 11));
    }
    let mut met = false;
    for _ in 0..600 {
        let mut a = idle;
        a[0] = toward(&w, home);
        w.advance(a);
        if let Some(s) = w.bred.slot_of(k) {
            let l = w.bred.live[s];
            if l.act != 0 || sim::math::wide_len(l.pos().sub(home)) > Fx::ratio(3, 2) {
                met = true;
                break;
            }
        }
    }
    assert!(met, "it did nothing for a fighter at its door");
}
