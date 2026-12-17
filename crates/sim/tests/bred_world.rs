//! **The Underfall's dozen in the world** (`sim::breed::world`): the record is
//! small, the place is sane, the creatures wake and rest from the snapshot
//! alone, a rollback cannot tell whether the derived half was warm, a frame
//! with them awake allocates nothing, a change of frame carries them.

use sim::breed::brain::{Brain, Choice, LEAN};
use sim::breed::bred::TABLE;
use sim::breed::homes::{self, Haunt};
use sim::breed::place::Place;
use sim::breed::world::{self, DOZEN, LIVE, Live, Pool};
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

fn m(x: f64) -> f64 {
    x
}

#[test]
fn the_dozen_are_the_first_rows_and_the_record_fits_the_grant() {
    for (k, row) in TABLE.iter().take(DOZEN).enumerate() {
        assert_eq!(row.place, 0, "row {k} is not the Underfall's");
        assert!(row.name.is_empty(), "row {k} is a stand-in");
    }
    assert!(
        TABLE[DOZEN].place != 0 || !TABLE[DOZEN].name.is_empty(),
        "the dozen has a thirteenth"
    );
    let live = std::mem::size_of::<Live>();
    let pool = std::mem::size_of::<Pool>();
    println!(
        "Live {live} B, Pool {pool} B, World {} B",
        std::mem::size_of::<World>()
    );
    assert!(pool <= 512, "{pool} B is over the 512 B grant");
    assert_eq!(LIVE, 4);
    assert!(
        std::mem::size_of::<World>() <= 26 * 1024,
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
    for k in 0..DOZEN {
        let (x, z) = homes::home(k);
        assert!(!seen.contains(&(x, z)), "two creatures share home {x},{z}");
        seen.push((x, z));
        let (fx, fz) = (Fx::from_int(x), Fx::from_int(z));
        let wet = Place::water(&t, fx, fz).is_some();
        match homes::haunt(world::genome_of(k)) {
            Haunt::Shallows => assert!(wet, "{k}: a swimmer's home is dry ({x},{z})"),
            _ => assert!(!wet, "{k}: a land animal's home is wet ({x},{z})"),
        }
        // On the basin's floor, not on a rock or a ledge: within three
        // metres of the lake's surface.
        let floor = Place::floor(&t, fx, fz);
        assert!(
            floor.abs() < Fx::from_int(3),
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

    // Stand a fighter beside the spider's home.
    let t = w.terrain();
    let home = world::home_in(10, w.map_origin(), &t);
    let (x, z) = (home.x, home.z.sub(Fx::from_int(20)));
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(500), z)), z);
    w.advance(idle);
    assert_eq!(w.bred.slot_of(10).map(|s| w.bred.live[s].kind), Some(10));
    let awake = w.bred.live.iter().filter(|l| l.here()).count();
    assert!(awake <= LIVE);
    let health = w.bred.live[w.bred.slot_of(10).unwrap()].health;
    assert_eq!(health as i32, world::health_of(10));

    // Gone: the far side of the basin, and everything goes back to sleep.
    w.players[0].pos = V3::new(Fx::from_int(0), Fx::from_int(45), Fx::from_int(23));
    w.players[1].pos = w.players[0].pos;
    w.advance(idle);
    assert!(w.bred.live.iter().all(|l| !l.here()), "they did not rest");
    // Back it comes, whole.
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(500), z)), z);
    w.advance(idle);
    assert!(w.bred.slot_of(10).is_some());

    // A dead one stays dead.
    let slot = w.bred.slot_of(10).unwrap();
    w.bred.hurt(slot, 5000);
    assert!(w.bred.slain >> 10 & 1 == 1);
    w.players[0].pos = V3::new(Fx::from_int(0), Fx::from_int(45), Fx::from_int(23));
    w.advance(idle);
    w.players[0].pos = V3::new(x, t.floor_below(V3::new(x, Fx::from_int(500), z)), z);
    w.advance(idle);
    assert!(w.bred.slot_of(10).is_none(), "the dead woke again");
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
    for kind in [3usize, 4, 10] {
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
    let cold = std::thread::spawn(|| fight(10, 300)).join().unwrap();
    // Warm: this thread has built it.
    world::warm();
    let warm = fight(10, 300);
    assert_eq!(cold, warm);
    assert_eq!(cold.checksum(), warm.checksum());
    // And one that has been rebuilt under it, as a knob moved and moved back.
    let rebuilt = {
        let mut w = World::bred_hunt([Class::Champion; 2], 10, 6);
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
fn a_frame_with_creatures_awake_allocates_nothing() {
    let mut w = World::bred_hunt([Class::Champion; 2], 10, 6);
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
fn a_change_of_frame_carries_the_live_ones() {
    let w = fight(10, 90);
    let l = w.bred.live[w.bred.slot_of(10).unwrap()];
    let d = V3::new(Fx::from_int(300), Fx::ZERO, Fx::from_int(-120));
    let mut moved = w.clone();
    moved.shift(d);
    let k = moved.bred.live[moved.bred.slot_of(10).unwrap()];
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
    let genome = &TABLE[10].genome;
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
    assert!(w.bred.live.iter().any(Live::alive), "kind {kind} did not wake");
    w
}

#[test]
fn a_path_runs_into_a_bred_creature_and_a_shot_hurts_it() {
    use sim::aim::{self, Contact, Path, Targets};
    for kind in [3usize, 10] {
        let mut w = awake(kind, Class::Elementalist);
        let slot = w.bred.slot_of(kind).expect("live");
        let at = w.bred.live[slot].pos();
        // A line from five metres off, level with its middle, through it.
        let (_, tall) = world::size_of(kind);
        let mid = V3::new(at.x, at.y.add(tall.mul(Fx::ratio(1, 2))), at.z);
        let from = V3::new(mid.x.add(Fx::from_int(6)), mid.y, mid.z);
        let path = Path { from, to: mid };
        let ground = w.terrain();
        let stones = sim::stones::gather(&w.players);
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: w.bred_view(),
            arena: &ground,
        };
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
        assert!(aim::first_along(over, Fx::ZERO, 0, &scene, Targets::none().quarry(true)).is_none());

        // A bolt flown down that line takes health off it.
        let before = w.bred.live[slot].health;
        sim::bolt::light(&mut w.bolts, 0, from, V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO));
        for _ in 0..40 {
            w.advance([Input::default(); 2]);
        }
        let now = w.bred.live[w.bred.slot_of(kind).unwrap_or(slot)].health;
        assert!(now < before, "kind {kind}: a bolt through it did nothing ({before} -> {now})");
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
    let w = awake(10, Class::Elementalist);
    let slot = w.bred.slot_of(10).expect("live");
    let at = w.bred.live[slot].pos();
    let mid = V3::new(at.x, at.y.add(Fx::from_int(2)), at.z);
    let ground = w.terrain();
    let stones = sim::stones::gather(&w.players);
    let scene = aim::Scene {
        stones: &stones,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: w.bred_view(),
        arena: &ground,
    };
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
    let far_miss = time(off(60), V3::new(mid.x.add(Fx::from_int(60)), mid.y, mid.z.add(Fx::from_int(30))));
    let near_miss = time(off(12), V3::new(mid.x.add(Fx::from_int(12)), mid.y.add(Fx::from_int(30)), mid.z));
    let hit = time(off(8), mid);
    println!(
        "first_along against the spider: far miss {:.2} us, near miss {:.2} us, a hit {:.2} us ({} hit)",
        far_miss.0, near_miss.0, hit.0, hit.1
    );
    assert!(hit.1 > 0 && far_miss.1 == 0);
    assert!(hit.0 < 400.0, "a hit costs {:.1} us", hit.0);
    assert!(far_miss.0 < 100.0, "a far miss costs {:.1} us", far_miss.0);
}
