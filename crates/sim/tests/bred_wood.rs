//! **The Great Wood's creatures** (`sim::breed::homes`, `sim::breed::world`):
//! the table's thirty-one rows for place 1, asleep at fixed points of the
//! valley map, waking by the Underfall's rule (the four nearest a fighter)
//! when the world is in the Wood and resting when it is not.
//!
//! **One pool serves both places** (`world::kinds_of`): the Wood's rows are
//! the ones that may wake while the world is in the Wood, so only one place's
//! creatures are live at a time and the pool is the four records it was.

use sim::arena::ArenaId;
use sim::arena::wood::{GIANTS, WAY};
use sim::breed::bred::TABLE;
use sim::breed::homes::{self, Haunt};
use sim::breed::place::Place;
use sim::breed::world::{self, ALL, KINDS, LIVE, WOOD_KINDS};
use sim::fixed::Fx;
use sim::{Class, Input, V3, World};

fn wood() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        ArenaId::WOOD,
        Some(0),
        2,
    );
    w.monsters = Default::default();
    w
}

fn metres(v: i32) -> Fx {
    Fx::from_int(v)
}

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

#[test]
fn the_wood_has_thirty_one_kinds_a_pool_serves_both_places_and_the_record_is_the_same() {
    assert_eq!(WOOD_KINDS, 31, "the Great Wood's rows");
    assert_eq!(ALL, KINDS + WOOD_KINDS);
    for (k, row) in TABLE.iter().enumerate().take(ALL).skip(KINDS) {
        assert_eq!(row.place, 1, "row {k} is not the Wood's");
    }
    assert_eq!(world::kinds_of(ArenaId::WOOD), KINDS..ALL);
    assert_eq!(world::kinds_of(ArenaId::UNDERFALL), 0..KINDS);
    assert_eq!(world::kinds_of(ArenaId::HEARTH), 0..0);
    let pool = std::mem::size_of::<sim::breed::world::Pool>();
    println!(
        "Live {} B, Pool {pool} B, World {} B",
        std::mem::size_of::<world::Live>(),
        std::mem::size_of::<World>()
    );
    assert!(pool <= 1024, "{pool} B is over the 1 KiB grant");
}

#[test]
fn every_wood_home_is_level_walkable_spaced_apart_and_far_from_the_ways_in() {
    let w = wood();
    assert_eq!(w.arena, ArenaId::WOOD);
    assert!(
        w.bred.on,
        "a world of the valley keeps the Wood's creatures"
    );
    let t = w.terrain();
    let origin = w.map_origin();
    let near = sim::tuning::bred_near();
    let body = sim::tuning::body_height();
    let wide = sim::tuning::body_radius();
    // Where fighters come in: the marks they arrive on, the seam, the road.
    let mut ways: Vec<V3> = w
        .players
        .iter()
        .take(2)
        .map(|p| p.pos.add(origin))
        .collect();
    ways.push(V3::new(cm(1400), Fx::ZERO, cm(-14250)));
    ways.extend(WAY.iter().map(|p| V3::new(cm(p.x), Fx::ZERO, cm(p.z))));
    let mut seen: Vec<(i32, i32)> = Vec::new();
    for k in KINDS..ALL {
        let (x, z) = homes::home(k);
        assert!(!seen.contains(&(x, z)), "two creatures share home {x},{z}");
        for &(ox, oz) in &seen {
            let d2 = (x - ox).pow(2) + (z - oz).pow(2);
            assert!(
                d2 >= homes::MIN_SPACING.pow(2),
                "row {k} at ({x},{z}) is {} m from another",
                (d2 as f64).sqrt()
            );
        }
        seen.push((x, z));
        let (fx, fz) = (metres(x).sub(origin.x), metres(z).sub(origin.z));
        // Dry, and level: the floor within a metre of the clearing's, and of
        // itself three metres every way round.
        assert!(
            Place::water(&t, sim::atlas::lower_land(fx, fz)).is_none(),
            "row {k}: wet"
        );
        let floor = Place::floor(&t, sim::atlas::lower_land(fx, fz));
        assert!(
            floor.abs().raw() < metres(1).raw(),
            "row {k}: ({x},{z}) is {} m up",
            floor.raw() as f64 / 65536.0
        );
        for (dx, dz) in [(3, 0), (-3, 0), (0, 3), (0, -3)] {
            let e = Place::floor(
                &t,
                sim::atlas::lower_land(fx.add(metres(dx)), fz.add(metres(dz))),
            );
            assert!(
                e.sub(floor).abs().raw() < Fx::ratio(1, 2).raw(),
                "row {k}: ({x},{z}) is not level"
            );
        }
        // Walkable: a body stood there is not pushed out of a solid.
        let feet = V3::new(fx, floor.add(Fx::ratio(1, 4)), fz);
        let stood = t.resolve_sized(feet, V3::ZERO, true, wide, body).pos;
        let moved =
            sim::math::wide_len(V3::new(stood.x.sub(feet.x), Fx::ZERO, stood.z.sub(feet.z)));
        assert!(
            moved.raw() < Fx::ratio(1, 4).raw(),
            "row {k}: ({x},{z}) is in a solid ({} m out)",
            moved.raw() as f64 / 65536.0
        );
        assert!(
            !Place::buried(&t, V3::new(fx, floor.add(Fx::ratio(3, 2)), fz)),
            "row {k}: ({x},{z}) is buried"
        );
        // Clear of every giant's trunk and of where the ways in are.
        // (The grove is the one haunt at a trunk's foot: nine metres off it.)
        let clear = if homes::haunt_of(k) == Haunt::Grove {
            8
        } else {
            14
        };
        for g in GIANTS.iter() {
            let d = sim::math::wide_len(V3::new(fx.sub(cm(g.x)), Fx::ZERO, fz.sub(cm(g.z))));
            assert!(
                d.raw() > cm(g.radius).add(metres(clear)).raw(),
                "row {k}: ({x},{z}) is {} m from a trunk",
                d.raw() as f64 / 65536.0 - g.radius as f64 / 100.0
            );
        }
        for way in &ways {
            let d = sim::math::wide_len(V3::new(fx.sub(way.x), Fx::ZERO, fz.sub(way.z)));
            assert!(
                d.raw() > near.mul(Fx::ratio(3, 2)).raw(),
                "row {k}: ({x},{z}) is {} m from a way in",
                d.raw() as f64 / 65536.0
            );
        }
    }
    assert_eq!(seen.len(), WOOD_KINDS);
}

#[test]
fn a_wood_creature_has_its_haunt_by_its_genes_and_each_table_holds_what_is_sent() {
    let crowd = homes::wood_crowd();
    for (i, (&n, &room)) in crowd.iter().zip(homes::WOOD_CAPACITY.iter()).enumerate() {
        assert!(n <= room, "wood haunt {i}: {n} kinds, {room} homes");
    }
    assert_eq!(crowd.iter().sum::<usize>(), WOOD_KINDS);
    println!("wood haunts [grove, burrow, clearing, wild]: {crowd:?}");
    for k in KINDS..ALL {
        let caps = sim::breed::plan::assess(world::genome_of(k)).caps;
        let h = homes::haunt_of(k);
        match h {
            Haunt::Grove => assert!(caps.flies || caps.clings, "row {k} is no tree-dweller"),
            Haunt::Burrow => assert!(caps.burrows && !caps.flies, "row {k} does not burrow"),
            Haunt::Clearing => {
                assert!(
                    !caps.flies && !caps.burrows,
                    "row {k}: a grazer that digs or flies"
                )
            }
            Haunt::Wild => assert!(!caps.flies && !caps.burrows && !caps.clings),
            other => panic!("row {k} is homed in {other:?}, which is not the Wood's"),
        }
    }
    // Every kind a rule sends to a haunt is somewhere, none left stacked.
    assert!(
        crowd.iter().all(|&n| n > 0),
        "a haunt with nobody: {crowd:?}"
    );
}

fn awake_of(w: &World) -> Vec<usize> {
    let mut v: Vec<usize> = w
        .bred
        .live
        .iter()
        .filter(|l| l.here())
        .map(|l| l.kind as usize)
        .collect();
    v.sort();
    v
}

#[test]
fn nobody_wakes_at_the_gate_walking_in_wakes_the_nearest_four_and_walking_out_rests_them() {
    let mut w = wood();
    w.players[1].health = 0;
    let idle = [Input::default(); 2];
    for _ in 0..30 {
        w.advance(idle);
    }
    assert!(awake_of(&w).is_empty(), "something woke at the gate");
    assert_eq!(w.bred.slain, 0);
    // The checksum is what it was before there were any: nothing stirs.
    assert!(!w.bred.stirring());

    // **Walk in**, down the clearing's middle, from the gate.
    let target = (cm(0), cm(-30000));
    let mut woke = false;
    for _ in 0..3200 {
        let feet = w.players[0].pos.add(w.map_origin());
        let (dx, dz) = (target.0.sub(feet.x), target.1.sub(feet.z));
        if sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() < Fx::ratio(3, 2).raw() {
            break;
        }
        let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, -1500), Input::new(0)]);
        let n = awake_of(&w);
        assert!(n.len() <= LIVE);
        assert!(
            n.iter().all(|&k| (KINDS..ALL).contains(&k)),
            "an Underfall kind woke in the Wood: {n:?}"
        );
        woke |= !n.is_empty();
    }
    assert!(woke, "walking into the Wood woke nobody");
    assert_eq!(w.arena, ArenaId::WOOD);
    // Settle a few frames standing, then: the nearest home in reach is awake,
    // never more than four are, and every one awake is within `bred_far`.
    for _ in 0..4 {
        w.players[0].vel = V3::ZERO;
        w.advance(idle);
    }
    let here = w.players[0].pos;
    let origin = w.map_origin();
    let t = w.terrain();
    let near = sim::tuning::bred_near();
    let far = sim::tuning::bred_far();
    let flat = |a: V3, b: V3| sim::math::wide_len(V3::new(a.x.sub(b.x), Fx::ZERO, a.z.sub(b.z)));
    let home = |k: usize| world::home_in(k, origin, &t);
    let nearest = (KINDS..ALL)
        .filter(|&k| w.bred.slain >> k & 1 == 0)
        .min_by_key(|&k| (flat(here, home(k)).raw(), k))
        .unwrap();
    let got = awake_of(&w);
    assert!(
        flat(here, home(nearest)) <= near,
        "not in reach of any home"
    );
    assert!(
        got.contains(&nearest),
        "the nearest home's creature ({nearest}) sleeps: {got:?}"
    );
    assert!(got.len() <= LIVE);
    for l in w.bred.live.iter().filter(|l| l.here()) {
        assert!(
            flat(here, l.pos()) <= far,
            "{} is awake {} m off",
            l.kind,
            flat(here, l.pos()).raw() as f64 / 65536.0
        );
    }

    // **Walk out**: the fighters back at the gate, further than `bred_far`
    // from every home, and every one goes back to rest.
    let gate = V3::new(cm(1300), Fx::ZERO, cm(-15000));
    let up = w
        .terrain()
        .floor_below(V3::new(gate.x, metres(500), gate.z));
    w.players[0].pos = V3::new(gate.x, up, gate.z);
    w.players[1].pos = w.players[0].pos;
    w.advance(idle);
    assert!(awake_of(&w).is_empty(), "they did not rest at the gate");
    assert!(
        w.bred.live.iter().all(|l| !l.here()),
        "a record is left standing"
    );
}

#[test]
fn a_live_wood_creature_is_carried_across_a_change_of_frame() {
    let atlas = sim::atlas::valley();
    let from = atlas.placed(ArenaId::WOOD).unwrap().at;
    // The nearest other place with an origin of its own.
    let other_place = atlas
        .places
        .iter()
        .filter(|p| p.arena != ArenaId::WOOD && p.at != from)
        .min_by_key(|p| sim::math::wide_len(p.at.sub(from)).raw())
        .copied()
        .unwrap();
    let other = other_place.at;
    let mut w = wood();
    w.players[1].health = 0;
    // A fighter at a home: the creature wakes.
    let k = KINDS + 2;
    let (x, z) = homes::home(k);
    let t = w.terrain();
    let at = V3::new(metres(x), Fx::ZERO, metres(z - 3));
    w.players[0].pos = V3::new(at.x, t.floor_below(V3::new(at.x, metres(500), at.z)), at.z);
    w.players[1].pos = w.players[0].pos;
    for _ in 0..40 {
        w.advance([Input::default(); 2]);
    }
    let live = awake_of(&w);
    assert!(live.contains(&k), "kind {k} did not wake: {live:?}");
    let slot = w.bred.slot_of(k).unwrap();
    let before = w.bred.live[slot];

    // The world in the Needle's coordinates: every position shifted by what
    // the origins differ by, as a crossing does.
    let d = from.sub(other);
    let mut moved = w.clone();
    moved.shift(d);
    moved.arena = other_place.arena;
    let carried = moved.bred.live[moved.bred.slot_of(k).unwrap()];
    assert_eq!(
        carried.pos(),
        before.pos().add(d),
        "the creature did not move with the frame"
    );
    assert_eq!(carried.health, before.health);
    assert_eq!(
        carried.brain, before.brain,
        "its glances are off its home, which moves with it"
    );
    // It is in the same place on the map either way.
    assert_eq!(
        carried.pos().add(other),
        before.pos().add(from),
        "a different place on the map"
    );

    // And played on, the frame comes back home on its own and the creature
    // is exactly where the one that never moved is.
    let idle = [Input::default(); 2];
    for _ in 0..30 {
        w.advance(idle);
        moved.advance(idle);
    }
    assert_eq!(
        moved.arena, w.arena,
        "the world did not come back to the Wood"
    );
    assert_eq!(moved.bred, w.bred, "a creature the shift forgot");
}
