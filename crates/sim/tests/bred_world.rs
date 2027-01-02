//! **The Underfall's dozen in the world** (`sim::breed::world`): the record is
//! small, the place is sane, the creatures wake and rest from the snapshot
//! alone, a rollback cannot tell whether the derived half was warm, a frame
//! with them awake allocates nothing, a change of frame carries them.

use sim::breed::brain::{Brain, Choice, LEAN};
use sim::breed::bred::TABLE;
use sim::breed::homes::{self, Haunt};
use sim::breed::place::Place;
use sim::breed::world::{self, KINDS, LIVE, Live, Pool};
use sim::fixed::Fx;
use sim::state::World;
use sim::{Class, Input, V3};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

/// A stable place to exercise the full awake limit as home tables move. Try
/// each home and pair midpoint, then keep the point with the most homes in
/// reach.
fn densest_home_spot(homes: &[V3], near: Fx) -> V3 {
    let mut best = homes[0];
    let mut most = 0;
    let mut consider = |at: V3| {
        let count = homes
            .iter()
            .filter(|&&home| sim::math::wide_flat_dist(at, home) <= near)
            .count();
        if count > most {
            most = count;
            best = at;
        }
    };
    for &a in homes {
        consider(a);
    }
    for (i, &a) in homes.iter().enumerate() {
        for &b in &homes[i + 1..] {
            consider(a.add(b).scale(Fx::ratio(1, 2)));
        }
    }
    best
}

/// **The kind these tests fight when any hunter will do**: a huge hunter of
/// the Underfall that goes by sight (row 14 of the magic round's table:
/// huge/hunt/charge, sees in the dark, a frill; a large body to hit and to be
/// hit by: it winds up, strikes and flinches the way row 20 of round 4's did).
/// A rebake that moves it moves this (it went from row 13 to row 20 in the
/// neck-fix rebake, and to 14 in this one, each time the same kind of body):
/// `the_hunter_is_the_body_these_tests_say` says what to look for.
const HUNTER: usize = 14;

fn m(x: f64) -> f64 {
    x
}

/// The kind these tests fight is what the comment above says it is.
#[test]
fn the_hunter_is_the_body_these_tests_say() {
    let g = &TABLE[HUNTER].genome;
    assert!(g.mind.hunts() && g.mind.fear == sim::breed::Fear::Fight);
    assert!(g.mind.senses.eyes == sim::breed::Eyes::Sharp);
    assert_eq!(
        sim::breed::habitat::Band::of(g),
        sim::breed::habitat::Band::Huge
    );
    assert_eq!(g.organ.primary(), sim::breed::School::None);
    const { assert!(HUNTER < KINDS) };
}

#[test]
fn the_dozen_are_the_first_rows_and_the_record_fits_the_grant() {
    for (k, row) in TABLE.iter().take(KINDS).enumerate() {
        assert_eq!(row.place, 0, "row {k} is not the Underfall's");
        assert!(row.name.is_empty(), "row {k} is a stand-in");
    }
    assert!(
        TABLE[KINDS].place != 0 || !TABLE[KINDS].name.is_empty(),
        "the dozen has a thirteenth"
    );
    let live = std::mem::size_of::<Live>();
    let pool = std::mem::size_of::<Pool>();
    println!(
        "Live {live} B, Pool {pool} B, World {} B",
        std::mem::size_of::<World>()
    );
    assert!(pool <= 1024, "{pool} B is over the 1 KiB grant");
    assert_eq!(LIVE, 8);
    assert!(
        std::mem::size_of::<World>() <= 27 * 1024,
        "the snapshot cap"
    );
}

#[test]
fn every_home_is_footing_in_its_own_haunt_and_far_from_the_start() {
    let w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    let t = w.terrain();
    let spawns = [w.players[0].pos, w.players[1].pos];
    let mut seen = Vec::new();
    for k in 0..KINDS {
        let (x, z) = homes::home(k);
        assert!(!seen.contains(&(x, z)), "two creatures share home {x},{z}");
        seen.push((x, z));
        let (fx, fz) = (Fx::from_int(x), Fx::from_int(z));
        let wet = Place::water(&t, sim::atlas::lower_land(fx, fz)).is_some();
        match homes::haunt(world::genome_of(k)) {
            Haunt::Shallows => assert!(wet, "{k}: a swimmer's home is dry ({x},{z})"),
            // The water as it is, up its banks and all: the table was laid
            // again on that ground (2026-12-23), so nobody is excepted.
            _ => assert!(!wet, "{k}: a land animal's home is under water ({x},{z})"),
        }
        // On the basin's floor, not on a rock or a ledge: within three
        // metres of the lake's surface. The builder's is up on the hill, by
        // its ring (`tests/builder.rs`).
        let floor = Place::floor(&t, sim::atlas::lower_land(fx, fz));
        let up =
            sim::breed::habitat::builds(world::genome_of(k)) && !sim::underfall::layout::CRAG_LAID;
        // Nor the lookout's shelf, the climb's first rest, 5.5 m over the
        // lake (`underfall::shelf`, kind `homes::LANE_KIND`).
        let shelf = k == homes::LANE_KIND && floor.abs() < Fx::from_int(7);
        assert!(
            up || shelf || floor.abs() < Fx::from_int(3),
            "{k}: home ({x},{z}) is {} m up",
            floor.raw() as f64 / 65536.0
        );
        // And nowhere a fighter could wake it from the start.
        for s in spawns {
            let d = sim::math::wide_len(s.sub(V3::new(fx, Fx::ZERO, fz)));
            assert!(
                d > sim::tuning::bred_near().mul(Fx::ratio(3, 2)),
                "{k}: home ({x},{z}) is {} m from the start",
                d.raw() as f64 / 65536.0
            );
        }
    }
    let _ = m(0.0);
}

#[test]
fn the_table_has_a_home_for_every_kind_and_no_two_are_stacked() {
    // Round 4: thirty-seven kinds. A haunt's table must hold as many as the
    // genes send there (a table that ran out would wrap and stack two), and
    // every pair of homes, across the three haunts, is at least
    // `MIN_SPACING` apart.
    let crowd = homes::crowd();
    for (h, (&n, &room)) in crowd.iter().zip(homes::CAPACITY.iter()).enumerate() {
        assert!(n <= room, "haunt {h}: {n} kinds, {room} homes");
    }
    assert_eq!(crowd.iter().sum::<usize>(), KINDS);
    let all: Vec<(i32, i32)> = (0..KINDS).map(homes::home).collect();
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate().skip(i + 1) {
            let d2 = (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
            assert!(
                d2 >= homes::MIN_SPACING.pow(2),
                "kinds {i} and {j} sleep {} m apart ({a:?}, {b:?})",
                (d2 as f64).sqrt()
            );
        }
    }
}

#[test]
fn the_eight_nearest_are_awake_and_a_nearer_one_sends_the_farthest_back_to_rest() {
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    let t = w.terrain();
    let origin = w.map_origin();
    let near = sim::tuning::bred_near();
    let idle = [Input::default(); 2];
    let stand = |w: &mut World, x: Fx, z: Fx| {
        let at = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(130), z)), z);
        w.players[0].pos = at;
        w.players[1].pos = at;
    };
    let homes: Vec<V3> = (0..KINDS)
        .map(|k| {
            let h = world::home_in(k, origin, &t);
            V3::new(h.x, Fx::ZERO, h.z)
        })
        .collect();
    let awake_of = |w: &World| -> Vec<usize> {
        let mut v: Vec<usize> = w
            .bred
            .live
            .iter()
            .filter(|l| l.here())
            .map(|l| l.kind as usize)
            .collect();
        v.sort();
        v
    };

    // Across two fighters' nearby home clusters, at least eight homes are in
    // reach. (A few
    // steps east of where this stood: the den rule moved the huge ones off the
    // east bank, 2026-12-23, and at x 0 fewer were left in reach. West
    // of the wreck since 2026-12-24: two lairs left the east for it,
    // `homes::SETTLED`.)
    // Between the west hunters' knot and the scavengers' (the knots,
    // 2026-12-28, `homes::KNOTS`: kin in groups with open ground between,
    // so the middle of the floor is no longer in reach of everything).
    let densest = densest_home_spot(&homes, near);
    let (ax, az) = (densest.x, densest.z);
    stand(&mut w, ax, az);
    let first = w.players[0].pos;
    let second_home = homes
        .iter()
        .filter(|h| sim::math::wide_len(first.sub(**h)) > near)
        .min_by_key(|h| sim::math::wide_len(first.sub(**h)).raw())
        .copied()
        .expect("a second cluster home");
    let second_x = second_home.x.add(Fx::from_int(2));
    w.players[1].pos = V3::new(
        second_x,
        t.floor_below(V3::new(second_x, Fx::from_int(130), second_home.z)),
        second_home.z,
    );
    let here = w.players[0].pos;
    let in_reach = homes
        .iter()
        .filter(|h| {
            sim::math::wide_len(here.sub(**h)) <= near
                || sim::math::wide_len(w.players[1].pos.sub(**h)) <= near
        })
        .count();
    assert!(
        in_reach >= LIVE,
        "only {in_reach} homes in reach of both fighters"
    );
    w.advance(idle);
    let mut want: Vec<(i32, usize)> = (0..KINDS)
        .filter(|&k| {
            sim::math::wide_len(here.sub(homes[k])) <= near
                || sim::math::wide_len(w.players[1].pos.sub(homes[k])) <= near
        })
        .map(|k| {
            (
                sim::math::wide_len(here.sub(homes[k]))
                    .min(sim::math::wide_len(w.players[1].pos.sub(homes[k])))
                    .raw(),
                k,
            )
        })
        .collect();
    want.sort();
    let mut want: Vec<usize> = want.iter().take(LIVE).map(|p| p.1).collect();
    want.sort();
    assert_eq!(
        awake_of(&w),
        want,
        "the eight nearest homes are the eight awake"
    );

    // Walk to the home of a sleeper that is not among them: it is now the
    // nearest, the slots are full, and the farthest of the eight goes back.
    let newcomer = (0..KINDS)
        .filter(|k| !want.contains(k))
        .min_by_key(|&k| sim::math::wide_len(here.sub(homes[k])).raw())
        .unwrap();
    let before = awake_of(&w);
    let to = homes[newcomer];
    stand(&mut w, to.x.add(Fx::from_int(2)), to.z);
    let here = w.players[0].pos;
    let farthest = *w
        .bred
        .live
        .iter()
        .filter(|l| l.here())
        .max_by_key(|l| (sim::math::wide_len(here.sub(l.pos())).raw(), l.kind))
        .map(|l| &l.kind)
        .unwrap() as usize;
    w.advance(idle);
    let after = awake_of(&w);
    assert!(after.len() <= LIVE);
    assert!(
        after.contains(&newcomer),
        "the nearer one did not wake: {after:?}"
    );
    assert!(
        !after.contains(&farthest) || before == after,
        "the farthest ({farthest}) stayed awake: {before:?} -> {after:?}"
    );
    // Nothing asleep within reach is nearer than the farthest awake.
    let far_awake = w
        .bred
        .live
        .iter()
        .filter(|l| l.here())
        .map(|l| sim::math::wide_len(here.sub(l.pos())))
        .max_by_key(|d| d.raw())
        .unwrap();
    for (k, home) in homes.iter().enumerate() {
        if after.contains(&k) || w.bred.slain >> k & 1 != 0 {
            continue;
        }
        let d = sim::math::wide_len(here.sub(*home));
        assert!(
            d.raw() + Fx::from_int(1).raw() >= far_awake.raw() || d > near,
            "kind {k} sleeps {} m off while one awake is {} m",
            d.raw() as f64 / 65536.0,
            far_awake.raw() as f64 / 65536.0
        );
    }
    // The one sent back is whole when it wakes again: back where it was.
    stand(&mut w, ax, az);
    w.advance(idle);
    for l in w.bred.live.iter().filter(|l| l.here()) {
        assert_eq!(l.health as i32, world::health_of(l.kind as usize));
        assert_eq!(l.act, 0, "a creature woke in the middle of a move");
    }
    // The pool at its size and the rule at its most: never more than eight.
    assert!(w.bred.live.iter().filter(|l| l.here()).count() <= LIVE);
}

#[test]
fn nobody_wakes_at_the_start_and_a_fighter_coming_wakes_the_nearest_and_leaving_rests_them() {
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    assert!(w.bred.on);
    let idle = [Input::default(); 2];
    for _ in 0..30 {
        w.advance(idle);
    }
    assert_eq!(
        w.bred,
        Pool {
            on: true,
            ..Pool::NONE
        },
        "something woke at the start"
    );
    assert_eq!(w.checksum(), {
        let mut c = w.clone();
        c.bred.on = true;
        c.checksum()
    });

    // Stand a fighter beside the hunter's home: three metres off, so it is
    // the nearest of the many homes this far into the basin.
    let t = w.terrain();
    let home = world::home_in(HUNTER, w.map_origin(), &t);
    let (x, z) = (home.x, home.z.sub(Fx::from_int(3)));
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(130), z)), z);
    w.advance(idle);
    assert_eq!(
        w.bred.slot_of(HUNTER).map(|s| w.bred.live[s].kind),
        Some(HUNTER as u8)
    );
    let awake = w.bred.live.iter().filter(|l| l.here()).count();
    assert!(awake <= LIVE);
    let health = w.bred.live[w.bred.slot_of(HUNTER).unwrap()].health;
    assert_eq!(health as i32, world::health_of(HUNTER));

    // Gone: the far side of the basin, and everything goes back to sleep.
    w.players[0].pos = V3::new(Fx::from_int(0), Fx::from_int(45), Fx::from_int(-20));
    w.players[1].pos = w.players[0].pos;
    w.advance(idle);
    assert!(w.bred.live.iter().all(|l| !l.here()), "they did not rest");
    // Back it comes, whole.
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(130), z)), z);
    w.advance(idle);
    assert!(w.bred.slot_of(HUNTER).is_some());

    // A dead one stays dead.
    let slot = w.bred.slot_of(HUNTER).unwrap();
    w.bred.hurt(slot, 5000);
    assert!(w.bred.slain >> HUNTER & 1 == 1);
    w.players[0].pos = V3::new(Fx::from_int(0), Fx::from_int(45), Fx::from_int(-20));
    w.advance(idle);
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(130), z)), z);
    w.advance(idle);
    assert!(w.bred.slot_of(HUNTER).is_none(), "the dead woke again");
}

/// A scripted fight with one kind: walks at it and swings, with the other
/// buttons pressed at random.
fn script(frame: u32) -> [Input; 2] {
    let bits = match frame % 120 {
        0..=39 => Input::W,
        40..=49 => Input::LEFT,
        50..=69 => Input::A,
        70..=79 => Input::LEFT | Input::W,
        80..=99 => Input::D | Input::SHIFT,
        _ => Input::S,
    };
    [
        Input::looking_at(bits, ((frame * 7) % 400) as u16, -300),
        Input::default(),
    ]
}

fn fight(kind: usize, frames: u32) -> World {
    let mut w = World::bred_hunt([Class::Champion; 2], kind, 6);
    for f in 0..frames {
        w.advance(script(f));
    }
    w
}

#[test]
fn a_fight_with_a_bred_creature_is_the_same_fight_twice_and_after_a_rollback() {
    for kind in [3usize, 4, HUNTER] {
        let a = fight(kind, 360);
        let b = fight(kind, 360);
        assert_eq!(a, b, "kind {kind}: two runs differ");
        assert_eq!(a.checksum(), b.checksum());
        assert!(a.bred.stirring(), "kind {kind}: nothing stirred");

        // The core rollback property: restore, replay, arrive in the same place.
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 6);
        for f in 0..180 {
            w.advance(script(f));
        }
        let snapshot = w.clone();
        for f in 180..360 {
            w.advance(script(f));
        }
        let mut again = snapshot;
        for f in 180..360 {
            again.advance(script(f));
        }
        assert_eq!(w, again, "kind {kind}: a replay from a snapshot differs");
    }
}

#[test]
fn a_rollback_cannot_tell_whether_the_derived_half_was_warm() {
    // Cold: a fresh thread builds each kind the frame it first needs it.
    let cold = std::thread::spawn(|| fight(HUNTER, 300)).join().unwrap();
    // Warm: this thread has built it.
    world::warm();
    let warm = fight(HUNTER, 300);
    assert_eq!(cold, warm);
    assert_eq!(cold.checksum(), warm.checksum());
    // And one that has been rebuilt under it, as a knob moved and moved back.
    let rebuilt = {
        let mut w = World::bred_hunt([Class::Champion; 2], HUNTER, 6);
        for f in 0..300 {
            if f == 150 {
                let s = sim::oven::Scalar::BreedPause;
                let v = sim::oven::scalar(s);
                sim::oven::set_scalar(s, v + 1);
                sim::oven::set_scalar(s, v);
            }
            w.advance(script(f));
        }
        w
    };
    assert_eq!(cold, rebuilt);
}

#[test]
fn warming_every_kind_takes_what_the_load_can_bear() {
    // Round 4: thirty-seven kinds at about 4 ms each. A fresh thread builds
    // them all once; the number is printed for the report and bounded so a
    // change of kind (a build that scans, a cache that never holds) is seen.
    use std::time::Instant;
    let (ms, warm) = std::thread::spawn(|| {
        assert!(!world::is_warm());
        let t0 = Instant::now();
        world::warm();
        (t0.elapsed().as_secs_f64() * 1000.0, world::is_warm())
    })
    .join()
    .unwrap();
    println!(
        "warm(): {KINDS} kinds in {ms:.0} ms ({:.1} ms each)",
        ms / KINDS as f64
    );
    println!(
        "derived halves: {} B a thread ({} B a kind)",
        world::derived_bytes(),
        world::derived_bytes() / KINDS
    );
    assert!(warm);
    assert!(ms < 2000.0, "{ms:.0} ms to warm the Underfall's kinds");
}

/// The kinds of the Underfall that are swarms, by their genes.
fn swarms() -> Vec<usize> {
    (0..KINDS)
        .filter(|&k| TABLE[k].genome.mind.swarm.count > 0)
        .collect()
}

#[test]
fn an_awake_swarm_is_its_count_of_members_the_same_every_time_and_never_in_a_solid() {
    let swarms = swarms();
    assert!(swarms.len() >= 3, "{swarms:?}");
    let mut mites = [V3::ZERO; 255];
    let mut again = [V3::ZERO; 255];
    for kind in swarms {
        let count = TABLE[kind].genome.mind.swarm.count as usize;
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
        for _ in 0..90 {
            w.advance([Input::default(); 2]);
        }
        let slot = w.bred.slot_of(kind).expect("the swarm woke");
        let l = w.bred.live[slot];
        assert!(l.alive());
        let ground = w.terrain();
        let now = w.frame as i32;
        let n = world::swarm_members(&l, now, &ground, &mut mites);
        assert_eq!(n, count, "kind {kind}: a swarm of {count} drew {n}");
        // The same every time, and the same from a copy of the world.
        let m = world::swarm_members(&l, now, &ground, &mut again);
        assert_eq!((n, &mites[..n]), (m, &again[..m]));
        let copy = w.clone();
        let m = world::swarm_members(&copy.bred.live[slot], now, &copy.terrain(), &mut again);
        assert_eq!((n, &mites[..n]), (m, &again[..m]));
        // And they move: another frame, another place for most of them.
        world::swarm_members(&l, now + 7, &ground, &mut again);
        assert!(
            mites[..n]
                .iter()
                .zip(&again[..n])
                .filter(|(a, b)| a != b)
                .count()
                > n / 2,
            "kind {kind}: the swarm stood still"
        );
        // Never inside a solid: where it woke, and standing along the foot
        // of the terrace and the bowl's edges, where there is something to
        // be inside.
        let mut spots = vec![(l.pos().x, l.pos().z)];
        for x in (-60..=70).step_by(10) {
            for z in [76, 78, 82] {
                spots.push((Fx::from_int(x), Fx::from_int(z)));
            }
        }
        for (x, z) in spots {
            let y = ground.floor_below(V3::new(x, Fx::from_int(130), z));
            let mut at = l;
            at.x = x.raw();
            at.y = y.raw();
            at.z = z.raw();
            for frame in [now, now + 11, now + 23] {
                let n = world::swarm_members(&at, frame, &ground, &mut mites);
                assert_eq!(n, count);
                for (i, p) in mites[..n].iter().enumerate() {
                    let where_ = (
                        p.x.raw() as f64 / 65536.0,
                        p.y.raw() as f64 / 65536.0,
                        p.z.raw() as f64 / 65536.0,
                    );
                    // Not inside a solid: over its footprint (its own shape,
                    // round or boxed) and between its bottom and its top.
                    for solid in ground.near(*p, *p) {
                        let inside = solid.over(p.x, p.z, Fx::ZERO)
                            && p.y > solid.min.y
                            && p.y < solid.max.y
                            && !ground.hangs(&solid);
                        assert!(
                            !inside,
                            "kind {kind}: member {i} is inside a solid at {where_:?}: {:?} to {:?} (swarm at {:?})",
                            (
                                solid.min.x.raw() as f64 / 65536.0,
                                solid.min.y.raw() as f64 / 65536.0,
                                solid.min.z.raw() as f64 / 65536.0
                            ),
                            (
                                solid.max.x.raw() as f64 / 65536.0,
                                solid.max.y.raw() as f64 / 65536.0,
                                solid.max.z.raw() as f64 / 65536.0
                            ),
                            (x.raw() as f64 / 65536.0, z.raw() as f64 / 65536.0)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_dead_swarm_is_one_body_and_a_swarm_is_hit_as_one() {
    let kind = swarms()[0];
    let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let slot = w.bred.slot_of(kind).expect("woke");
    // One health for the whole swarm: a blow takes it off the record, and
    // the members are the one body's, not separately killable.
    let full = w.bred.live[slot].health;
    let dealt = w.bred.hurt(slot, 1);
    assert_eq!(w.bred.live[slot].health, full - dealt as i16);
    assert!(world::swarm_of(&w.bred.live[slot]).is_some());
    w.bred.hurt(slot, 100_000);
    assert!(world::swarm_of(&w.bred.live[slot]).is_none());
    let mut mites = [V3::ZERO; 255];
    let ground = w.terrain();
    assert_eq!(
        world::swarm_members(&w.bred.live[slot], w.frame as i32, &ground, &mut mites),
        0
    );
    // And what a blow meets is the ground they are spread on, in a few balls
    // whatever the count of its members: hardly a member drawn is out of one.
    let w = World::bred_hunt([Class::Champion; 2], kind, 12);
    let mut w = w;
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
    let n = world::balls(
        &w.bred.live[w.bred.slot_of(kind).unwrap()],
        w.frame as i32,
        w.map_origin(),
        &mut balls,
    );
    assert!(n > 0 && n <= world::MAX_BALLS);
    assert!(n < TABLE[kind].genome.mind.swarm.count as usize);
    let l = &w.bred.live[w.bred.slot_of(kind).unwrap()];
    let ground = w.terrain();
    let count = world::swarm_members(l, w.frame as i32, &ground, &mut mites);
    let missed = mites[..count]
        .iter()
        .filter(|m| {
            balls[..n].iter().all(|(c, r)| {
                let d = V3::new(m.x.sub(c.x), Fx::ZERO, m.z.sub(c.z));
                d.flat_len() > r.add(Fx::ratio(1, 4))
            })
        })
        .count();
    println!("{missed} of {count} members are in no ball");
    assert!(
        count > 0 && missed * 10 <= count,
        "{missed} of {count} missed"
    );
}

#[test]
fn a_frame_with_creatures_awake_allocates_nothing() {
    let mut w = World::bred_hunt([Class::Champion; 2], HUNTER, 6);
    for f in 0..60 {
        w.advance(script(f));
    }
    assert!(w.bred.live.iter().any(Live::here));
    let n = allocations_during(|| {
        for f in 60..360 {
            w.advance(script(f));
        }
    });
    assert_eq!(n, 0, "{n} allocations in 300 frames with a creature awake");
}

#[test]
fn a_frame_in_the_wood_with_creatures_awake_allocates_nothing() {
    use sim::arena::ArenaId;
    // The Wood's kinds are built as a world of the valley is (the Needle's, the
    // town's, any): no frame builds one.
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        ArenaId::WOOD,
        Some(0),
        2,
    );
    assert!(
        world::is_wood_warm(),
        "arriving did not build the Wood's kinds"
    );
    w.players[1].health = 0;
    // A fighter at a creature's home, so it is up and has somebody to go at.
    let k = KINDS + 10;
    let (x, z) = homes::home(k);
    let t = w.terrain();
    let (px, pz) = (Fx::from_int(x), Fx::from_int(z - 6));
    w.players[0].pos = V3::new(px, t.floor_below(V3::new(px, Fx::from_int(130), pz)), pz);
    for f in 0..60 {
        w.advance(script(f));
    }
    assert!(
        w.bred.live.iter().any(Live::here),
        "nothing woke in the Wood"
    );
    let n = allocations_during(|| {
        for f in 60..360 {
            w.advance(script(f));
        }
    });
    assert_eq!(
        n, 0,
        "{n} allocations in 300 frames with a Wood creature awake"
    );
}

#[test]
fn a_change_of_frame_carries_the_live_ones() {
    let w = fight(HUNTER, 90);
    let l = w.bred.live[w.bred.slot_of(HUNTER).unwrap()];
    let d = V3::new(Fx::from_int(300), Fx::ZERO, Fx::from_int(-120));
    let mut moved = w.clone();
    moved.shift(d);
    let k = moved.bred.live[moved.bred.slot_of(HUNTER).unwrap()];
    assert_eq!(k.pos(), l.pos().add(d));
    assert_eq!(k.health, l.health);
    assert_eq!(
        k.brain, l.brain,
        "its glances are off its home, which moves with it"
    );
}

#[test]
fn a_lean_brain_that_is_kept_and_resumed_every_frame_chooses_as_one_that_is_not() {
    // The same brain in the world's mode, once run through and once put into
    // a record and taken back out each frame: it must make the same choices.
    let genome = &TABLE[HUNTER].genome;
    let kit = |a: &sim::breed::actor::Actor| Brain::new(a, 77).lean();
    let mut a = sim::breed::actor::Actor::new(genome, V3::ZERO, Fx::from_int(0));
    let mut run = kit(&a);
    let mut b = a;
    let mut kept = kit(&b);
    let mut saved = kept.keep(0, V3::ZERO);
    let target = |now: i32| V3::new(Fx::from_int(5), Fx::ZERO, Fx::from_int(now / 40 - 3));
    let mut choices = Vec::new();
    for now in 0..600 {
        run.glance(now, target(now), V3::ZERO);
        let c = run.think(&a, now);
        Brain::act(c, &mut a);
        a.step();

        kept.resume(&saved, now, V3::ZERO, None);
        kept.glance(now, target(now), V3::ZERO);
        let c2 = kept.think(&b, now);
        Brain::act(c2, &mut b);
        b.step();
        saved = kept.keep(now + 1, V3::ZERO);
        // Positions are kept to a centimetre, so a chosen aim may differ in
        // the last bits; the move and the gait do not.
        assert_eq!(
            std::mem::discriminant(&c),
            std::mem::discriminant(&c2),
            "frame {now}: {c:?} against {c2:?}"
        );
        if let (Choice::Strike { index: i, .. }, Choice::Strike { index: j, .. }) = (c, c2) {
            assert_eq!(i, j, "frame {now}");
        }
        choices.push(c);
    }
    assert!(
        choices.iter().any(|c| matches!(c, Choice::Strike { .. })),
        "it never struck: the test proved nothing"
    );
    assert_eq!(LEAN, 3);
}

fn awake(kind: usize, class: Class) -> World {
    let mut w = World::bred_hunt([class; 2], kind, 12);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    assert!(
        w.bred.live.iter().any(Live::alive),
        "kind {kind} did not wake"
    );
    w
}

#[test]
fn a_path_runs_into_a_bred_creature_and_a_shot_hurts_it() {
    use sim::aim::{self, Contact, Path, Targets};
    for kind in [3usize, HUNTER] {
        let mut w = awake(kind, Class::Elementalist);
        let slot = w.bred.slot_of(kind).expect("live");
        let at = w.bred.live[slot].pos();
        // A line from five metres off, level with its middle, through it.
        let _ = at;
        let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
        let n = world::balls(
            &w.bred.live[slot],
            w.frame as i32,
            w.map_origin(),
            &mut balls,
        );
        assert!(n > 0);
        let mid = balls[0].0;
        let from = V3::new(mid.x.add(Fx::from_int(6)), mid.y, mid.z);
        let path = Path { from, to: mid };
        let ground = w.terrain();
        let stones = sim::stones::gather(&w.players);
        let scene = w.scene(&stones, &ground);
        let met = aim::first_along(path, Fx::ZERO, 0, &scene, Targets::none().quarry(true));
        assert!(
            matches!(met, Some(Contact::Bred { slot: s, .. }) if s == slot),
            "kind {kind}: a path through it met {met:?}"
        );
        // And a line well over it meets nothing.
        let over = Path {
            from: V3::new(from.x, from.y.add(Fx::from_int(60)), from.z),
            to: V3::new(mid.x, mid.y.add(Fx::from_int(60)), mid.z),
        };
        assert!(
            aim::first_along(over, Fx::ZERO, 0, &scene, Targets::none().quarry(true)).is_none()
        );

        // A bolt flown down that line takes health off it.
        let before = w.bred.live[slot].health;
        sim::bolt::light(
            &mut w.bolts,
            0,
            from,
            V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO),
        );
        for _ in 0..40 {
            w.advance([Input::default(); 2]);
        }
        let now = w.bred.live[w
            .bred
            .slot_of(kind)
            .expect("it has gone to rest: nothing is being measured")]
        .health;
        assert!(
            now < before,
            "kind {kind}: a bolt through it did nothing ({before} -> {now})"
        );
    }
}

/// **What a path's meeting the dozen costs**: a ray that misses every body is
/// the coarse sphere alone; one that meets a body poses it (`balls`) once.
/// The bounds are the budget's habit -- generous, a change of kind and not of
/// degree -- and the printed numbers are what the report quotes.
#[test]
fn what_a_path_costs_against_the_dozen() {
    use sim::aim::{self, Path, Targets};
    use std::time::Instant;
    let w = awake(HUNTER, Class::Elementalist);
    let slot = w.bred.slot_of(HUNTER).expect("live");
    let mid = {
        let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
        world::balls(
            &w.bred.live[slot],
            w.frame as i32,
            w.map_origin(),
            &mut balls,
        );
        balls[0].0
    };
    let ground = w.terrain();
    let stones = sim::stones::gather(&w.players);
    let scene = w.scene(&stones, &ground);
    let time = |from: V3, to: V3| {
        let path = Path { from, to };
        let n = 2000;
        let t0 = Instant::now();
        let mut hit = 0;
        for _ in 0..n {
            if aim::first_along(path, Fx::ZERO, 0, &scene, Targets::none().quarry(true)).is_some() {
                hit += 1;
            }
        }
        (t0.elapsed().as_nanos() as f64 / n as f64 / 1000.0, hit)
    };
    let off = |dx: i32| V3::new(mid.x.add(Fx::from_int(dx)), mid.y, mid.z);
    let far_miss = time(
        off(60),
        V3::new(
            mid.x.add(Fx::from_int(60)),
            mid.y,
            mid.z.add(Fx::from_int(30)),
        ),
    );
    let near_miss = time(
        off(12),
        V3::new(
            mid.x.add(Fx::from_int(12)),
            mid.y.add(Fx::from_int(30)),
            mid.z,
        ),
    );
    let hit = time(off(8), mid);
    println!(
        "first_along against the spider: far miss {:.2} us, near miss {:.2} us, a hit {:.2} us ({} hit)",
        far_miss.0, near_miss.0, hit.0, hit.1
    );
    assert!(hit.1 > 0 && far_miss.1 == 0);
    assert!(hit.0 < 400.0, "a hit costs {:.1} us", hit.0);
    assert!(far_miss.0 < 100.0, "a far miss costs {:.1} us", far_miss.0);
}

// ---------------------------------------------------------------------------
// A flinch, hunters that fight, clingers on the face
// ---------------------------------------------------------------------------

use sim::breed::strike::{self, Beat};

/// The fighter's input to walk toward `to`.
fn walk_toward(w: &World, who: usize, to: V3) -> Input {
    walk_to(w, who, to, Fx::ratio(3, 2))
}

/// [`walk_toward`], stopping `within` metres of it.
fn walk_to(w: &World, who: usize, to: V3, within: Fx) -> Input {
    let p = &w.players[who];
    let d = V3::new(to.x.sub(p.pos.x), Fx::ZERO, to.z.sub(p.pos.z));
    if d.flat_len().raw() < within.raw() {
        return Input::default();
    }
    let aim = sim::math::atan2_turns(d.z, d.x);
    Input::looking_at(
        Input::W,
        (aim.sub(p.carry_yaw).raw() as u32 & 0xFFFF) as u16,
        0,
    )
}

#[test]
fn a_hit_flinches_a_creature_and_loses_it_the_windup_it_was_in() {
    use sim::tuning;
    let mut w = World::bred_hunt([Class::Champion; 2], HUNTER, 6);
    let (moves, count) = world::moves_of(HUNTER);
    let spec_of = |l: &Live| moves[..count][l.index as usize].expect("a move");
    // Frames of the fight until it has begun a windup.
    let mut windup = None;
    for f in 0..900 {
        w.advance(script(f));
        let Some(s) = w.bred.slot_of(HUNTER) else {
            continue;
        };
        let l = w.bred.live[s];
        if l.act == 3 && strike::beat(&spec_of(&l), l.act_a as i32) == Beat::Windup && l.act_a > 2 {
            windup = Some(s);
            break;
        }
    }
    let slot = windup.expect("the spider never wound up a move");
    let full = world::health_of(HUNTER);
    // The fighters' own blows on the way to the windup may have flinched it
    // already, and a flinch's grace holds off the next: which body is hit
    // when is the fight's, not the flinch's, so this starts it ungraced.
    w.bred.live[slot].grace = 0;

    // Too small a blow does nothing but hurt.
    let small = (full as i64 * tuning::bred_flinch_least().raw() as i64 / 65536) as i32 / 2;
    w.bred.hurt(slot, small.max(1));
    assert_eq!(w.bred.live[slot].stun, 0, "a scratch flinched it");
    assert_eq!(w.bred.live[slot].act, 3);

    // A blow worth a tenth of its health holds it, scaled, within the cap.
    let tenth = full / 10;
    w.bred.hurt(slot, tenth);
    let held = w.bred.live[slot].stun as i32;
    let want = tuning::bred_flinch_base() + tuning::bred_flinch_scale() / 10;
    assert!(held >= tuning::bred_flinch_base() && held <= tuning::bred_flinch_max());
    assert!((held - want).abs() <= 2, "held {held}, want about {want}");
    // And the windup is gone the frame after.
    w.advance([Input::default(); 2]);
    let l = w.bred.live[slot];
    assert_ne!(l.act, 3, "the windup it was in survived a flinch");
    // It is held the whole flinch and does not begin a move in it.
    for _ in 1..held {
        let l = w.bred.live[slot];
        assert_ne!(l.act, 3);
        w.advance([Input::default(); 2]);
    }
    // A second blow right after it has let go does not hold it again.
    for _ in 0..4 {
        w.advance([Input::default(); 2]);
    }
    let l = w.bred.live[slot];
    assert_eq!(l.stun, 0);
    assert!(l.grace > 0, "no grace after a flinch");
    w.bred.hurt(slot, tenth);
    assert_eq!(w.bred.live[slot].stun, 0, "flinched twice in its grace");

    // A bigger blow holds longer, up to the cap.
    let mut a = w.clone();
    a.bred.live[slot].grace = 0;
    let mut b = a.clone();
    a.bred.hurt(slot, full / 20);
    b.bred.hurt(slot, full / 3);
    assert!(a.bred.live[slot].stun <= b.bred.live[slot].stun);
    assert!(b.bred.live[slot].stun as i32 <= tuning::bred_flinch_max());
}

/// At the ford a hunter can stop the raised hoof, then either stay at the
/// ribs and keep stabbing or leave the ground on the next warning.
#[test]
fn the_ford_hunter_plants_again_after_an_interrupted_stomp() {
    use sim::breed::{actor, build::MoveKind};
    const FORD: usize = 4;
    let mut w = World::bred_hunt([Class::Recruit, Class::Champion], FORD, 2).seated(1);
    let idle = [Input::default(); 2];
    w.advance(idle);
    let slot = w.bred.slot_of(FORD).unwrap();
    let l = w.bred.live[slot];
    // Half a metre behind the middle, beside the raised leg.
    let at = l.pos().add(actor::spin(
        V3::new(Fx::ratio(-1, 2), Fx::ZERO, Fx::ratio(-8, 5)),
        l.facing(),
    ));
    w.players[0].pos.x = at.x;
    w.players[0].pos.z = at.z;
    w.bred.hurt(slot, 1);
    while w.bred.live[slot].act != 3 || w.bred.live[slot].act_a < 10 {
        assert!(w.frame < 60, "no stomp");
        w.advance(idle);
    }
    let first = w.bred.live[slot];
    let spec = world::moves_of(FORD).0[usize::from(first.index)].unwrap();
    assert_eq!(spec.kind, MoveKind::Stomp);
    let hit = world::health_of(FORD) / 10;
    w.bred.hurt(slot, hit);
    let stun = w.bred.live[slot].stun;
    assert!(stun > 0);
    let start = w.frame;
    for _ in 0..stun {
        w.advance(idle);
        assert_ne!(w.bred.live[slot].act, 3);
    }
    while w.bred.live[slot].act != 3 {
        assert!(
            w.frame - start < u32::from(first.brain.rest),
            "still paying for the cancelled stomp"
        );
        w.advance(idle);
    }
    let mut jump = w.clone();
    let hp = w.players[0].health;
    // Jump late enough to still be in the air when the shock reaches the bank.
    assert!(spec.startup - 5 >= i32::from(sim::tuning::HUMAN_REACTION_FRAMES));
    for t in 1..spec.startup + spec.active {
        let l = w.bred.live[slot];
        assert_eq!((l.act, l.index, i32::from(l.act_a)), (3, first.index, t));
        if t < spec.startup {
            assert_eq!(w.players[0].health, hp, "hit during the new warning");
        }
        if t == 10 {
            w.bred.hurt(slot, hit);
            jump.bred.hurt(slot, hit);
        }
        w.advance(idle);
        let bits = if t == spec.startup - 5 {
            Input::SPACE
        } else {
            0
        };
        jump.advance([Input::looking_at(bits, 0, 0), Input::default()]);
    }
    assert!(w.players[0].health < hp, "stamped the wrong flank");
    assert_eq!(jump.players[0].health, hp, "jump did not clear the stomp");
}

#[test]
fn a_blow_in_the_active_frames_does_not_flinch_it() {
    let mut w = World::bred_hunt([Class::Champion; 2], HUNTER, 6);
    let (moves, count) = world::moves_of(HUNTER);
    for f in 0..900 {
        w.advance(script(f));
        let Some(s) = w.bred.slot_of(HUNTER) else {
            continue;
        };
        let l = w.bred.live[s];
        if l.act != 3 {
            continue;
        }
        let spec = moves[..count][l.index as usize].expect("a move");
        if strike::beat(&spec, l.act_a as i32) == Beat::Strike {
            w.bred.hurt(s, world::health_of(HUNTER) / 5);
            assert_eq!(w.bred.live[s].stun, 0, "a live blow was interrupted");
            return;
        }
    }
    panic!("it never struck");
}

#[test]
fn every_hunter_of_the_dozen_begins_a_move_against_a_fighter_it_senses() {
    // The ones with no prey's fear and no scavenger's restraint: the genes,
    // not a list of names. (The ambushers wait for the fighter to be in
    // reach, as they do; this fighter walks at them.)
    let hunters: Vec<usize> = (0..KINDS)
        .filter(|&k| TABLE[k].genome.mind.hunts())
        .collect();
    assert!(hunters.len() >= 4, "{hunters:?}");
    // What the other tests fight: a clinger, an ambusher on the floor, and
    // the hunter they fight when any will do.
    let clings = |k: usize| sim::breed::plan::assess(&TABLE[k].genome).caps.clings;
    assert!(hunters.iter().any(|&k| clings(k)), "no clinger hunts");
    assert!(
        hunters
            .iter()
            .any(|&k| TABLE[k].genome.mind.ambush && !clings(k)),
        "no ambusher on the floor hunts"
    );
    assert!(hunters.contains(&HUNTER), "row {HUNTER} is a hunt-diet row");
    let limit = 20 * 60;
    for &kind in &hunters {
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 24);
        w.players[1].health = 0;
        let mut began = None;
        let mut woke = None;
        for f in 0..limit {
            let to = match w.bred.slot_of(kind) {
                Some(s) => w.bred.live[s].pos(),
                None => {
                    let t = w.terrain();
                    world::home_in(kind, w.map_origin(), &t)
                }
            };
            let go = walk_toward(&w, 0, to);
            w.advance([go, Input::default()]);
            if let Some(s) = w.bred.slot_of(kind) {
                woke.get_or_insert(f);
                if w.bred.live[s].act == 3 {
                    began = Some(f);
                    break;
                }
            }
        }
        assert!(
            began.is_some(),
            "row {kind} ({}) never began a move in {limit} frames (woke {woke:?})",
            TABLE[kind].description
        );
    }
}

#[test]
fn prey_still_flees_and_a_den_guard_still_guards() {
    // Prey: what flocks or flees from what is larger is not a hunter, and the
    // first of them that is no swarm and no magic is the one fought here.
    for (k, row) in TABLE.iter().take(KINDS).enumerate() {
        if row.genome.mind.fear != sim::breed::Fear::Fight {
            assert!(!row.genome.mind.hunts(), "row {k} is prey");
        }
    }
    let prey = (0..KINDS)
        .find(|&k| {
            let g = &TABLE[k].genome;
            g.mind.fear == sim::breed::Fear::Flock
                && g.mind.swarm.count == 0
                && g.organ.primary() == sim::breed::School::None
        })
        .expect("a kind that flocks");
    let mut w = World::bred_hunt([Class::Champion; 2], prey, 12);
    w.players[1].health = 0;
    let mut began = false;
    for f in 0..600 {
        let to = w
            .bred
            .slot_of(prey)
            .map_or(V3::ZERO, |s| w.bred.live[s].pos());
        let go = if f > 60 {
            walk_toward(&w, 0, to)
        } else {
            Input::default()
        };
        w.advance([go, Input::default()]);
        if w.bred
            .slot_of(prey)
            .is_some_and(|s| w.bred.live[s].act == 3)
        {
            began = true;
        }
    }
    assert!(!began, "prey picked a fight");

    // Every den guard of the table (round 4: one, row 23, which runs from the
    // large). One that fights is fought by a fighter inside its leash, as
    // row 8 of round 3 was; one that fears the fighter does not come out
    // after it, and **keeps to its leash** -- which is what the den's origin
    // in the record is for: the glances are off the home, and a creature
    // woken, kept and resumed every frame still knows where home is.
    let guards: Vec<usize> = (0..KINDS)
        .filter(|&k| TABLE[k].genome.mind.den > Fx::ZERO)
        .collect();
    assert!(!guards.is_empty(), "no den guard in the table");
    for kind in guards {
        let fights = TABLE[kind].genome.mind.fear == sim::breed::Fear::Fight;
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 3);
        w.players[1].health = 0;
        let t = w.terrain();
        let home = world::home_in(kind, w.map_origin(), &t);
        let leash = TABLE[kind].genome.mind.den.mul(world::size_of(kind).0);
        let (mut began, mut out) = (false, Fx::ZERO);
        for f in 0..900 {
            let to = w
                .bred
                .slot_of(kind)
                .map_or(V3::ZERO, |s| w.bred.live[s].pos());
            let go = walk_toward(&w, 0, to);
            w.advance([go, Input::default()]);
            if let Some(s) = w.bred.slot_of(kind) {
                let l = w.bred.live[s];
                if f > 20 && l.act == 3 {
                    began = true;
                }
                let d = sim::math::wide_flat_len(l.pos().sub(home));
                out = out.max(d);
            }
        }
        if fights {
            assert!(began, "a den guard did not guard");
        } else {
            // Slack: the leash is the ground it chases to, and it turns for
            // home some way short; a body length and a few metres.
            let slack = world::size_of(kind).0.add(Fx::from_int(4));
            assert!(
                out <= leash.add(slack),
                "row {kind} wandered {} m from its den (leash {} m)",
                out.raw() as f64 / 65536.0,
                leash.raw() as f64 / 65536.0
            );
        }
    }
}

#[test]
fn a_clinger_wakes_on_the_face_and_drops_on_a_fighter_walking_beneath() {
    use sim::breed::build::MoveKind;
    // Every clinger of the table, by its genes (round 6: there is one, the
    // wall has the one home a clinger may keep, `homes::capacity_of`).
    let clingers: Vec<usize> = (0..KINDS)
        .filter(|&k| sim::breed::plan::assess(&TABLE[k].genome).caps.clings)
        .collect();
    assert!(!clingers.is_empty(), "no clinger in the table");
    for kind in clingers {
        let ((cx, cz, rise), _) = sim::breed::homes::perch(kind).expect("a perch");
        let (px, pz) = (cx as f32 / 100.0, cz as f32 / 100.0);
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 6);
        w.players[1].health = 0;
        let t = w.terrain();
        let o = w.map_origin();
        let floor_at = |x: Fx, z: Fx| t.floor_below(V3::new(x, Fx::from_int(130), z));
        // A fighter on the floor below the face, a step out from it, who
        // walks along its foot from one side to beneath the creature and
        // stays there.
        // The foot of the face where it is a floor, a body's width off it.
        let under = Fx::from_raw((px * 65536.0) as i32).sub(o.x);
        let mut foot_z = Fx::from_raw(((pz + 0.35) * 65536.0) as i32).sub(o.z);
        while floor_at(under, foot_z).raw() > Fx::from_int(3).raw() {
            foot_z = foot_z.add(Fx::ratio(1, 10));
        }
        // From out in the basin, straight in at the face.
        let out = foot_z.add(Fx::from_int(8));
        w.players[0].pos = V3::new(under, floor_at(under, out), out);
        let (moves, count) = world::moves_of(kind);
        let drop = (0..count)
            .find(|&k| moves[k].is_some_and(|m| m.kind == MoveKind::Drop))
            .expect("a clinger has a drop");
        let health0 = w.players[0].health;
        let (mut off_floor, mut dropped, mut landed) = (false, false, false);
        for _ in 0..(25 * 60) {
            let to = V3::new(under, w.players[0].pos.y, foot_z);
            let go = walk_to(&w, 0, to, Fx::ratio(1, 5));
            w.advance([go, Input::default()]);
            let Some(s) = w.bred.slot_of(kind) else {
                continue;
            };
            let l = w.bred.live[s];
            if !off_floor {
                let ground = floor_at(l.pos().x, foot_z);
                off_floor =
                    l.surface & 3 == 1 && l.pos().y.sub(ground).raw() > Fx::from_int(3).raw();
                assert!(
                    off_floor,
                    "kind {kind} woke on the floor: surface {} at {:.2} over {:.2} (rise {rise})",
                    l.surface,
                    l.pos().y.raw() as f32 / 65536.0,
                    ground.raw() as f32 / 65536.0
                );
            }
            if l.act == 3 && l.index as usize == drop {
                dropped = true;
            }
            if dropped && w.players[0].health < health0 {
                landed = true;
                break;
            }
        }
        assert!(off_floor, "kind {kind} never woke");
        assert!(dropped, "kind {kind} never dropped");
        // A blind clinger drops on a sound or a scent, and it hangs facing
        // the way it was put (the basin): the fighter's side of it the drop
        // is thrown to is the sense's own to find (the neck-fix rebake's
        // row 3 is the first one, and it lets go facing the wall). Only
        // one that sees is held to landing it.
        if TABLE[kind].genome.mind.senses.eyes == sim::breed::Eyes::None {
            continue;
        }
        assert!(
            landed,
            "kind {kind}: its drop did not land on a fighter walking beneath it"
        );
    }
}

#[test]
fn every_perch_is_a_place_the_wall_holds_a_body() {
    use sim::breed::place::Place;
    let w = World::bred_hunt([Class::Champion; 2], 3, 6);
    let t = w.terrain();
    let o = w.map_origin();
    let cm = |v: i32| Fx::from_raw(((v as i64 * 65536) / 100) as i32);
    let mut seen = 0;
    for kind in 0..KINDS {
        let Some(((x, z, rise), normal)) = homes::perch(kind) else {
            continue;
        };
        seen += 1;
        let (px, pz) = (cm(x).sub(o.x), cm(z).sub(o.z));
        let at = V3::new(
            px,
            t.floor(sim::atlas::lower_land(px, pz)).add(cm(rise)),
            pz,
        );
        // The normal is the turn of +z, out of the cliff.
        assert_eq!(normal, 16384);
        let held = t.wall(at, V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE), Fx::ONE);
        assert!(
            held.raw() >= Fx::ratio(1, 2).raw(),
            "row {kind}: the face does not hold a body at ({}, {})",
            x / 100,
            z / 100
        );
    }
    assert!(seen >= 2, "the two clingers have perches");
}

/// **Wounds outlast a rest** (`Pool::wounds`): a creature sent back to rest
/// -- because every fighter left, or because a nearer one woke and took its
/// slot -- wakes with what it had lost (to the nearest quarter), not whole.
/// Walking toward another creature is not a way to heal one.
#[test]
fn a_wound_outlasts_a_rest() {
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    let t = w.terrain();
    let origin = w.map_origin();
    let idle = [Input::default(); 2];
    let stand = |w: &mut World, x: Fx, z: Fx| {
        let at = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(130), z)), z);
        w.players[0].pos = at;
        w.players[1].pos = at;
    };
    let homes: Vec<V3> = (0..KINDS)
        .map(|k| {
            let h = world::home_in(k, origin, &t);
            V3::new(h.x, Fx::ZERO, h.z)
        })
        .collect();
    // Two nearby home clusters give the eight awake slots enough candidates.
    let densest = densest_home_spot(&homes, sim::tuning::bred_near());
    stand(&mut w, densest.x, densest.z);
    let near = sim::tuning::bred_near();
    let first = w.players[0].pos;
    let second_home = homes
        .iter()
        .filter(|h| sim::math::wide_len(first.sub(**h)) > near)
        .min_by_key(|h| sim::math::wide_len(first.sub(**h)).raw())
        .copied()
        .expect("a second cluster home");
    let second_x = second_home.x.add(Fx::from_int(2));
    w.players[1].pos = V3::new(
        second_x,
        t.floor_below(V3::new(second_x, Fx::from_int(130), second_home.z)),
        second_home.z,
    );
    w.advance(idle);
    let here = w.players[0].pos;
    let there = w.players[1].pos;
    let awake: Vec<usize> = w
        .bred
        .live
        .iter()
        .filter(|l| l.here())
        .map(|l| l.kind as usize)
        .collect();
    assert_eq!(awake.len(), LIVE);
    // The nearest sleeper not awake: standing at its home, it is nearer than
    // any of the eight, so the farthest of them goes back.
    let newcomer = (0..KINDS)
        .filter(|k| !awake.contains(k))
        .min_by_key(|&k| sim::math::wide_len(here.sub(homes[k])).raw())
        .unwrap();
    let to = homes[newcomer];
    let far_one = *awake
        .iter()
        .max_by_key(|&&k| sim::math::wide_len(to.sub(homes[k])).raw())
        .unwrap();
    // Half its health gone.
    let full = world::health_of(far_one);
    let slot = w.bred.slot_of(far_one).unwrap();
    w.bred.hurt(slot, full / 2);
    let left = w.bred.live[slot].health as i32;
    assert!(left < full && left > 0);

    // A nearer one wakes and takes its slot.
    stand(&mut w, to.x.add(Fx::from_int(2)), to.z);
    w.advance(idle);
    assert!(w.bred.slot_of(newcomer).is_some());
    assert!(
        w.bred.slot_of(far_one).is_none(),
        "{far_one} was not sent back to rest"
    );
    assert_eq!(w.bred.wound_of(far_one), 2, "half is two quarters");

    // Back it comes, as hurt as it went.
    w.players[0].pos = here;
    w.players[1].pos = there;
    w.advance(idle);
    if let Some(s) = w.bred.slot_of(far_one) {
        let h = w.bred.live[s].health as i32;
        assert_eq!(h, full - full * 2 / 4, "it woke whole-ish: {h} of {full}");
        assert!(h < full);
    }

    // And every fighter leaving rests one the same way: the far side of the
    // basin, then back.
    let Some(s) = w.bred.slot_of(far_one) else {
        panic!("{far_one} did not wake again at the middle");
    };
    w.bred.hurt(s, full / 4);
    let quarters_before = w.bred.live[s].health as i32;
    w.players[0].pos = V3::new(Fx::from_int(0), Fx::from_int(45), Fx::from_int(-20));
    w.players[1].pos = w.players[0].pos;
    w.advance(idle);
    assert!(w.bred.live.iter().all(|l| !l.here()), "they did not rest");
    assert!(w.bred.wound_of(far_one) >= 2);
    w.players[0].pos = here;
    w.players[1].pos = there;
    w.advance(idle);
    if let Some(s) = w.bred.slot_of(far_one) {
        let h = w.bred.live[s].health as i32;
        assert!(h < full, "it came back whole after every fighter left");
        assert!(h <= quarters_before + full / 8);
    }

    // The record is two bits a kind and costs the pool eight bytes.
    assert!(std::mem::size_of::<Pool>() <= 1024);
    // And a wound the pool holds is hashed (a rest nobody can undo).
    let mut c = w.clone();
    c.bred.wounds = [0; 2];
    assert_ne!(c.checksum(), w.checksum());
}

/// **A creature is struck where it is in the middle of a rush**, not only near
/// where it set off: every ball of it lies inside the coarse sphere round
/// where it stands, whatever it is doing, and a swarm's members go with it.
#[test]
fn a_rushing_creature_is_struck_where_it_is() {
    let (mut furthest, mut strikes) = (Fx::ZERO, 0);
    for kind in 0..KINDS {
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
        for _ in 0..900 {
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
            let Some(slot) = w.bred.slot_of(kind) else {
                continue;
            };
            let l = w.bred.live[slot];
            if l.act != 3 || !l.alive() {
                continue;
            }
            strikes += 1;
            let at = world::stands(&l);
            furthest = furthest.max(at.sub(l.pos()).flat_len());
            let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
            let n = world::balls(&l, w.frame as i32, w.map_origin(), &mut balls);
            let bound = world::bound_of(kind);
            for (c, r) in &balls[..n] {
                let out = c.sub(at).len();
                assert!(out <= bound.add(*r), "kind {kind}: {out:?} of {bound:?}");
            }
        }
    }
    println!("{strikes} frames of a move, {furthest:?} m from where one began");
    assert!(furthest > Fx::from_int(6), "nothing rushed: {furthest:?}");
}

/// **Death has a clock**: from the frame it dies a creature lies where it was,
/// its clock counting, knocked away from the fighter; and when its record is
/// wanted for the living it lies on in the same place.
#[test]
fn the_dead_lie_where_they_fell_and_their_clock_runs() {
    let mut w = World::bred_hunt([Class::Champion; 2], HUNTER, 6);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let slot = w.bred.slot_of(HUNTER).expect("awake");
    let was = world::stands(&w.bred.live[slot]);
    w.bred.hurt(slot, 100_000);
    assert_eq!(w.bred.live[slot].died(), Some(0));
    assert_eq!(w.bred.live[slot].pos(), was, "it dies where it stood");
    let from = w.players[0].pos;
    for f in 1..=700u16 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let l = w.bred.live[slot];
        assert_eq!(l.died(), Some(f.min(world::LAIN)));
        assert_eq!(l.pos(), was);
    }
    let l = w.bred.live[slot];
    let way = V3::from_turns(l.knocked());
    let out = was.sub(from);
    assert!(
        way.x.mul(out.x).add(way.z.mul(out.z)) > Fx::ZERO,
        "toward them"
    );
    // Everybody leaves: the record goes, and the body does not.
    for p in w.players.iter_mut() {
        p.pos.x = p.pos.x.add(Fx::from_int(150));
        p.fall_over = p.pos.y;
    }
    w.advance([Input::default(); 2]);
    assert!(w.bred.slot_of(HUNTER).is_none(), "its record is free");
    let lies = w.bred.lying(w.map_origin())[0].expect("a carcass");
    assert_eq!(lies.kind as usize, HUNTER);
    assert_eq!(lies.died(), Some(world::LAIN));
    assert!(
        lies.pos().sub(was).len() < Fx::ratio(1, 5),
        "{:?}",
        lies.pos()
    );
    assert!(std::mem::size_of::<Pool>() <= 1024);
}

/// **The mites eat what you kill** (row 0, a scavenging swarm): a carcass
/// 12 m or 28 m off is under them in good time, they draw in over it, a
/// fighter standing there is not hurt, and when it is gone they go home.
#[test]
fn a_scavenging_swarm_goes_to_a_carcass_and_home_again() {
    const MITES: usize = 0;
    const OTHER: usize = 12;
    assert!(world::genome_of(MITES).mind.flocks_to_the_dead());
    let flat = |a: V3, b: V3| sim::math::wide_flat_dist(a, b);
    for (metres, seconds) in [(12, 20), (28, 40)] {
        let mut w = World::bred_hunt([Class::Champion; 2], MITES, 30);
        w.bred.slain &= !(1u64 << OTHER);
        w.bred.slain |= 1u64 << homes::TEACHER;
        w.players[1].health = 0;
        let step = |w: &mut World, frames: u32| {
            for _ in 0..frames {
                w.advance([Input::default(); 2]);
            }
        };
        step(&mut w, 30);
        let mites = w.bred.slot_of(MITES).expect("the mites are awake");
        let other = w.bred.slot_of(OTHER).expect("its neighbour is awake");
        let home = w.bred.live[mites].pos();
        let whole = world::swarm_of(&w.bred.live[mites]).unwrap().spread;
        // The neighbour, dead `metres` from the mites on the dry side, by the
        // foot of the terraces.
        let origin = w.map_origin();
        let middle = V3::new(
            Fx::from_int(60).sub(origin.x),
            home.y,
            Fx::from_int(84).sub(origin.z),
        );
        let way = V3::new(middle.x.sub(home.x), Fx::ZERO, middle.z.sub(home.z)).normalized();
        let mut at = home.add(way.scale(Fx::from_int(metres)));
        at.y = w
            .terrain()
            .floor_below(V3::new(at.x, Fx::from_int(130), at.z));
        let l = &mut w.bred.live[other];
        (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
        let health = i32::from(l.health);
        w.bred.hurt(other, health);
        let fighter = w.players[0].health;
        step(&mut w, seconds * 60);
        let l = w.bred.live[mites];
        assert!(
            flat(l.pos(), at) < Fx::from_int(2),
            "{metres} m: not on it after {seconds} s, {} raw off",
            flat(l.pos(), at).raw()
        );
        let spread = world::swarm_of(&l).unwrap().spread;
        assert!(spread < Fx::from_int(2), "not drawn in: {}", spread.raw());
        // Standing in them costs nothing.
        w.players[0].pos = at;
        step(&mut w, 600);
        assert_eq!(w.players[0].health, fighter, "bitten over the carcass");
        // The carcass is gone: home, and spread out again.
        w.players[0].pos = home.add(way.scale(Fx::from_int(45)));
        w.bred.live[other] = world::Live::EMPTY;
        step(&mut w, (seconds + 10) * 60);
        let l = w.bred.live[w.bred.slot_of(MITES).expect("still awake")];
        assert!(
            flat(l.pos(), home) <= Fx::from_int(2),
            "{metres} m: not home"
        );
        assert_eq!(world::swarm_of(&l).unwrap().spread, whole);
    }
}

/// **The curious scavengers that go about alone eat too** (rows 21, 25 and
/// 28): each walks to a carcass 20 m off and waits on it, leaves it to deal
/// with a fighter who strikes it there, and goes home when it is gone.
#[test]
fn a_curious_scavenger_eats_goes_home_and_still_fights() {
    let flat = |a: V3, b: V3| sim::math::wide_flat_dist(a, b);
    for kind in [21, 25, 28] {
        assert!(world::genome_of(kind).mind.leaves_off_to_eat(), "{kind}");
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 30);
        w.players[1].health = 0;
        let step = |w: &mut World, frames: u32| {
            for _ in 0..frames {
                w.advance([Input::default(); 2]);
            }
        };
        step(&mut w, 60);
        let me = w.bred.slot_of(kind).expect("awake");
        let home = w.bred.live[me].pos();
        // A dead spindly scavenger, 20 m off to the west, where the ground
        // lies open for all three.
        let way = V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO);
        let mut at = home.add(way.scale(Fx::from_int(20)));
        at.y = w
            .terrain()
            .floor_below(V3::new(at.x, Fx::from_int(130), at.z));
        // The fighter well behind it, so that nobody is by either.
        let far = home.sub(way.scale(Fx::from_int(30)));
        w.players[0].pos = far;
        let other = (0..LIVE).find(|&s| s != me).unwrap();
        w.bred.live[other] = Live {
            kind: 1,
            x: at.x.raw(),
            y: at.y.raw(),
            z: at.z.raw(),
            ..Live::EMPTY
        };
        w.bred.slain |= 1 << 1;
        step(&mut w, 40 * 60);
        let me = w.bred.slot_of(kind).expect("still awake");
        let off = flat(w.bred.live[me].pos(), at);
        assert!(off < Fx::from_int(4), "{kind}: {} raw off", off.raw());
        // Nobody by it and the carcass gone: home.
        let carcass = w.bred.live[other];
        w.players[0].pos = far;
        w.bred.live[other] = Live::EMPTY;
        step(&mut w, 90 * 60);
        let me = w.bred.slot_of(kind).expect("still awake");
        let off = flat(w.bred.live[me].pos(), home);
        assert!(
            off <= Fx::from_int(3),
            "{kind}: {} raw from home",
            off.raw()
        );
        // Back on it, and struck as it eats: it leaves off for the one who
        // did it.
        w.bred.live[other] = carcass;
        step(&mut w, 40 * 60);
        let me = w.bred.slot_of(kind).expect("still awake");
        let mut beside = w.bred.live[me].pos();
        beside.x = beside.x.add(Fx::from_int(5));
        let health = w.players[0].health;
        w.players[0].pos = beside;
        w.bred.hurt(me, 10);
        let at_meal = w.bred.live[me].pos();
        let (mut moved, mut gone) = (false, Fx::ZERO);
        for _ in 0..600 {
            w.players[0].health = health;
            step(&mut w, 1);
            let l = w.bred.live[w.bred.slot_of(kind).expect("awake")];
            moved |= l.act == 3;
            gone = gone.max(flat(l.pos(), at_meal));
        }
        // A fighter strikes back; one that runs, runs.
        assert!(
            moved || gone > Fx::from_int(5),
            "{kind}: ate on through a blow"
        );
    }
}

/// **Kin are met together** (`homes::KNOTS`, 2026-12-28): the Underfall's kinds
/// lie in groups, each tight (the median kind's nearest group-mate is within
/// fifteen metres), with open ground between (no two groups' middles within
/// seventy metres, and the median group's nearest neighbour eighty or so).
#[test]
fn kin_lie_together_with_open_ground_between() {
    let at = |k: usize| homes::home(k);
    let d =
        |a: (i32, i32), b: (i32, i32)| (((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)) as f64).sqrt();
    let mut near = Vec::new();
    let mut middles = Vec::new();
    for g in homes::KNOTS {
        for &k in g {
            let nearest = g
                .iter()
                .filter(|&&j| j != k)
                .map(|&j| d(at(k), at(j)))
                .fold(f64::MAX, f64::min);
            near.push(nearest);
        }
        let n = g.len() as f64;
        middles.push((
            (g.iter().map(|&k| at(k).0 as f64).sum::<f64>() / n) as i32,
            (g.iter().map(|&k| at(k).1 as f64).sum::<f64>() / n) as i32,
        ));
    }
    near.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let inside = near[near.len() / 2];
    let mut gaps: Vec<f64> = (0..middles.len())
        .map(|i| {
            (0..middles.len())
                .filter(|&j| j != i)
                .map(|j| d(middles[i], middles[j]))
                .fold(f64::MAX, f64::min)
        })
        .collect();
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("knots: median nearest group-mate {inside:.1} m, nearest middles {gaps:.0?}");
    assert!(inside <= 15.0, "median nearest group-mate {inside} m");
    assert!(gaps[0] >= 70.0, "two groups' middles {} m apart", gaps[0]);
    assert!(gaps[gaps.len() / 2] >= 70.0);
    // Every kind is in at most one group, and each swarm kind is in one.
    let mut seen = Vec::new();
    for g in homes::KNOTS {
        for &k in g {
            assert!(!seen.contains(&k), "{k} is in two groups");
            seen.push(k);
        }
    }
    for k in [0, 5, 8, 19] {
        assert!(seen.contains(&k), "swarm {k} is in no group");
    }
}
