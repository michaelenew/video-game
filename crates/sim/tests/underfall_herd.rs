//! **The Lakestilts on the Underfall's lake** (`sim::underfall::stock`,
//! `docs/world/creatures/notes/lakestilts-underfall.md`): the herd stands on
//! the shallow rim, homed there, while nobody is near; its trail of signs
//! leads to it from the foot of the way down; a frame of it allocates nothing;
//! two runs agree. Also prints what it costs (`cargo test --release -p sim
//! --test underfall_herd -- --nocapture`).

use sim::arena::ArenaId;
use sim::critter::{Critters, flag};
use sim::replay::Start;
use sim::state::MAX_PLAYERS;
use sim::underfall::{self, signs};
use sim::{Class, Fx, Input, V3, World};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::Instant;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

fn bump() {
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

/// The world `--underfall` starts: the game's own way in (`Start::world`).
fn underfall() -> World {
    Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world()
}

/// The herd as a pack in the world, as the near tier alone runs it: the
/// Meadow (`tests/meadow.rs`) is what brings it in in the game, and these are
/// about the pack once it is in.
fn near() -> World {
    let mut w = underfall();
    w.meadow = sim::meadow::Link::OFF;
    underfall::stock_whole(&mut w);
    w
}

fn without_herd() -> World {
    let mut w = near();
    w.pack = None;
    w.critters = Critters::NONE;
    w.lore = sim::lore::Lore::NONE;
    w
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

/// Stand the first fighter at `(x, z)` on the ground.
fn stand_at(w: &mut World, x: i32, z: i32) {
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    let y = w.terrain().floor_below(V3::new(x, Fx::from_int(1000), z));
    w.players[0].pos = V3::new(x, y, z);
}

fn metres(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn floor_at(w: &World, at: V3) -> Fx {
    w.terrain()
        .floor_below(V3::new(at.x, Fx::from_int(1000), at.z))
}

#[test]
fn the_herd_is_on_the_rim_and_homed_there() {
    let w = near();
    let pack = w.pack.expect("the Underfall has its herd");
    assert_eq!(pack.species, sim::species::SpeciesId::LAKESTILTS);
    let present = w.critters.iter().filter(|c| c.present()).count();
    assert_eq!(present, 10, "seven adults and three young");
    let (hx, hz) = underfall::HERD_HOME;
    assert_eq!(pack.home.x.to_int(), hx);
    assert_eq!(pack.home.z.to_int(), hz);
    // Seen as animals from the Lip, not specks: the herd is 60-120 m off
    // the rail and forty-five down.
    let rail = w.players[0].pos;
    let (dx, dz) = (
        (pack.home.x.raw() - rail.x.raw()) as f64 / 65536.0,
        (pack.home.z.raw() - rail.z.raw()) as f64 / 65536.0,
    );
    let far = dx.hypot(dz);
    assert!((60.0..=120.0).contains(&far), "{far} m from the Lip");
}

#[test]
fn it_stays_on_its_rim_and_on_the_ground_with_nobody_near() {
    let mut w = near();
    // The herd on its own: the hunter's first take now begins at frame 0
    // and kills inside this window (`tests/take.rs`).
    w.monsters[0] = None;
    let (hx, hz) = underfall::HERD_HOME;
    let home = V3::new(Fx::from_int(hx), Fx::ZERO, Fx::from_int(hz));
    for f in 0..1200 {
        w.advance(idle());
        if f % 20 != 19 {
            continue;
        }
        assert!(w.pack.is_some(), "frame {f}: the herd is not given up");
        for (i, c) in w.critters.iter().enumerate().filter(|(_, c)| c.present()) {
            assert!(c.alive(), "frame {f}: critter {i} died by itself");
            let off = metres(c.pos.sub(home).flat_len());
            assert!(
                off <= 45.0,
                "frame {f}: critter {i} is {off:.1} m from home"
            );
            let floor = floor_at(&w, c.pos);
            // Wading, not swimming: the shallows are 0.7 m, the deep water 3.
            assert!(
                metres(floor) > -1.2,
                "frame {f}: critter {i} is over deep water ({:.2} m)",
                metres(floor)
            );
            assert!(
                (metres(c.pos.y) - metres(floor)).abs() < 0.2 && !c.has(flag::AIRBORNE),
                "frame {f}: critter {i} is off the ground (y {:.2}, floor {:.2})",
                metres(c.pos.y),
                metres(floor)
            );
        }
    }
}

#[test]
fn the_first_sign_leads_from_the_foot_of_the_way_down_to_the_herd() {
    let w = near();
    let t = w.terrain();
    let mut last = None::<(i32, i32)>;
    for s in signs::SIGNS.iter() {
        let (x, z) = (Fx::ratio(s.x, 100), Fx::ratio(s.z, 100));
        let floor = t.floor_below(V3::new(x, Fx::from_int(1000), z));
        assert!(
            metres(floor) > -1.0 && metres(floor) < 3.0,
            "a mark at ({}, {}) m is on {:.1} m ground",
            s.x / 100,
            s.z / 100,
            metres(floor)
        );
        if s.kind == signs::Kind::Print {
            if let Some((_, pz)) = last {
                assert!(s.z > pz - 150, "the prints go on toward the water");
            }
            last = Some((s.x, s.z));
        }
    }
    let first = signs::SIGNS[0];
    // The foot of the way down: the third terrace's front, under the print.
    let third = &underfall::ledge::ROCKS[underfall::ledge::of_ledge(3)];
    let (_, front) = underfall::ledge::bounds_cm(third, first.x).expect("a way down");
    let d = (first.z - front) / 100;
    assert!(
        (0..=30).contains(&d),
        "the first print is {d} m from the foot"
    );
    let (hx, hz) = underfall::HERD_HOME;
    let end = signs::SIGNS[..signs::SIGNS.len() - 4]
        .last()
        .expect("prints");
    let d = ((end.x / 100 - hx).pow(2) + (end.z / 100 - hz).pow(2)).isqrt();
    assert!(d <= 40, "the last print is {d} m from the herd");
}

#[test]
fn a_frame_of_the_herd_on_the_underfall_allocates_nothing() {
    let mut w = near();
    // Warm up, then count: quiet, then somebody walking in on it.
    for _ in 0..60 {
        w.advance(idle());
    }
    let quiet = allocations_during(|| {
        for _ in 0..600 {
            w.advance(idle());
        }
    });
    assert_eq!(quiet, 0, "a quiet herd allocates");
    stand_at(&mut w, 0, 98);
    let sprint = [
        Input::looking_at(
            Input::W,
            sim::math::atan2_turns(Fx::from_int(34), Fx::ZERO).raw() as u16,
            0,
        ),
        Input::new(0),
    ];
    let startled = allocations_during(|| {
        for _ in 0..900 {
            w.advance(sprint);
        }
    });
    assert_eq!(startled, 0, "a startled herd allocates");
}

#[test]
fn the_underfall_with_its_herd_is_deterministic() {
    let run = || {
        let mut w = near();
        for f in 0..900 {
            if f == 400 {
                stand_at(&mut w, 0, 100);
            }
            w.advance(idle());
        }
        w
    };
    let (a, b) = (run(), run());
    assert_eq!(a.checksum(), b.checksum());
    let moved = a.critters.iter().filter(|c| c.present()).any(|c| {
        let home = V3::new(
            Fx::from_int(underfall::HERD_HOME.0),
            c.pos.y,
            Fx::from_int(underfall::HERD_HOME.1),
        );
        c.pos.sub(home).flat_len().raw() > 0
    });
    assert!(moved, "the herd did something");
}

// ---------------------------------------------------------------------------
// What it costs
// ---------------------------------------------------------------------------

fn per_step(build: &dyn Fn() -> World, script: &[[Input; 2]]) -> u128 {
    let mut best = u128::MAX;
    for _ in 0..5 {
        let mut w = build();
        let started = Instant::now();
        for inputs in script {
            w.advance(*inputs);
        }
        std::hint::black_box(w.checksum());
        best = best.min(started.elapsed().as_nanos() / script.len() as u128);
    }
    best
}

/// Printed, not asserted beyond a catastrophe: the per-step cost on the Lip
/// and at the shore, with the herd and without.
#[test]
fn what_the_herd_costs_on_the_underfall() {
    let script = vec![idle(); 600];
    let on_lip = |herd: bool| move || if herd { near() } else { without_herd() };
    let at_shore = |herd: bool, z: i32| {
        move || {
            let mut w = if herd { near() } else { without_herd() };
            stand_at(&mut w, 0, z);
            w
        }
    };
    // Half way down: on the hairpin's wide ledge (`x` 22, `z` 49, 18 m up),
    // 85 m from the herd with the way folded back under the Lip.
    let mid_way = |herd: bool| {
        move || {
            let mut w = if herd { underfall() } else { without_herd() };
            w.players[0].pos = V3::new(Fx::from_int(22), Fx::from_int(18), Fx::from_int(49));
            w
        }
    };
    // The herd's pack stepped, but not the species' own frame (its sight,
    // its moods, its heads): what the generic pack alone costs.
    let packed = || {
        let mut w = near();
        w.lore = sim::lore::Lore::NONE;
        w
    };
    println!(
        "pack only, no species frame: {:.1} us",
        per_step(&packed, &script) as f64 / 1000.0
    );
    // Standing among the shore's cover, the named spots of
    // `sim::underfall::cover::SPOTS` (boulders, leaning slabs, reeds, logs in
    // reach of the broad phase).
    let at_spot = |herd: bool, x: i32, z: i32| {
        move || {
            let mut w = if herd { near() } else { without_herd() };
            stand_at(&mut w, x, z);
            w
        }
    };
    let rows: [(&str, u128, u128); 6] = [
        (
            "Lip (101 m off)",
            per_step(&on_lip(true), &script),
            per_step(&on_lip(false), &script),
        ),
        (
            "mid-way down (80 m off)",
            per_step(&mid_way(true), &script),
            per_step(&mid_way(false), &script),
        ),
        (
            "cover, 40 m off",
            per_step(&at_shore(true, 85), &script),
            per_step(&at_shore(false, 85), &script),
        ),
        (
            "east heap (cover table)",
            per_step(&at_spot(true, 19, 94), &script),
            per_step(&at_spot(false, 19, 94), &script),
        ),
        (
            "west heap (cover table)",
            per_step(&at_spot(true, -17, 95), &script),
            per_step(&at_spot(false, -17, 95), &script),
        ),
        (
            "shore, 25 m off (seen)",
            per_step(&at_shore(true, 100), &script),
            per_step(&at_shore(false, 100), &script),
        ),
    ];
    let profile = if cfg!(debug_assertions) {
        "dev"
    } else {
        "release"
    };
    for (name, with, without) in rows {
        println!(
            "{profile:7} {name:24} with {:6.1} us  without {:6.1} us  herd {:6.1} us",
            with as f64 / 1000.0,
            without as f64 / 1000.0,
            (with as f64 - without as f64) / 1000.0
        );
        assert!(with < 2_000_000, "a step costs {with} ns");
    }
}

/// **A death on the Underfall stands you back up there**: the herd is not a
/// hunt you lost, so nobody wakes in Hearth and the herd is still on its rim.
#[test]
fn a_death_on_the_underfall_stands_you_back_up_there() {
    let mut w = near();
    w.players[0].health = 0;
    let mut stood = false;
    for _ in 0..1200 {
        w.advance(idle());
        assert!(underfall::is(w.arena), "woke outside the Underfall");
        if w.players[0].health > 0 {
            stood = true;
            break;
        }
    }
    assert!(stood, "never stood back up");
    assert!(w.pack.is_some(), "the herd went with the death");
}

// ---------------------------------------------------------------------------
// A resident herd is not a hunt (`World::resident`, `World::creatures_here`)
// ---------------------------------------------------------------------------

/// The herd is a creature here and not a hunt: the place is peaceful to the
/// fighters, and the herd is still there to be struck.
#[test]
fn the_herd_is_creatures_here_and_not_a_hunt() {
    let w = near();
    // The herd, and its hunter on its loop in slot 0: both the place's own.
    assert!(w.pack.is_some());
    assert!(w.monsters[0].is_some_and(|m| m.species == sim::species::SpeciesId::BRACKENMAW));
    assert!(w.monsters[1..].iter().all(Option::is_none));
    assert!(w.creatures_here());
    assert!(w.resident());
    assert!(!w.hunting(), "a resident herd is not a hunt");
    assert!(
        w.peaceful(),
        "the Underfall is a reach while the herd lives"
    );
    assert!(!w.pvp(), "fighters do not hurt each other there");
    // Still true a while in, with nobody near it.
    let mut w = w;
    for _ in 0..120 {
        w.advance(idle());
    }
    assert!(w.resident() && !w.hunting() && w.pack.is_some());
}

/// Fast travel is not refused for the herd's being there: a cairn asked for is
/// the seat's checkpoint, as in a reach; in a real hunt it is refused.
#[test]
fn travel_works_on_the_underfall_and_not_in_a_hunt() {
    let k = 0u8;
    let box_ = sim::valley::cairns()[k as usize] as u16;
    let go = Input {
        travel: sim::input::Travel::cairn(k),
        ..Input::new(0)
    };
    let mut w = near();
    w.advance([go, Input::new(0)]);
    assert_eq!(
        w.valley.cairn[0],
        box_ + 1,
        "the Underfall refused the cairn"
    );
    assert!(w.players[0].health > 0 && w.pack.is_some());

    let mut hunt = World::hunt_of([Class::Champion; 2], sim::species::SpeciesId::LAKESTILTS);
    assert!(hunt.hunting() && !hunt.resident());
    hunt.valley.on = true;
    let before = hunt.valley.cairn[0];
    hunt.advance([go, Input::new(0)]);
    assert_eq!(hunt.valley.cairn[0], before, "a hunt let somebody travel");
}

/// A hurt fighter is stood back up and healed nowhere here, but the herd can
/// be hurt: a blow lands on a wader and takes its health.
#[test]
fn the_herd_can_still_be_hurt() {
    let mut w = near();
    let (idx, c) = w
        .critters
        .iter()
        .enumerate()
        .find(|(_, c)| c.present() && c.alive())
        .map(|(i, c)| (i, *c))
        .expect("a live wader");
    let full = c.health;
    // Stand a Champion beside the wader, facing it, and swing until it is hurt.
    let at = c.pos;
    let mut hurt = false;
    for slot in 0..4 {
        let mut w2 = w.clone();
        w2.players[0].pos = V3::new(at.x.sub(Fx::from_int(2)), at.y, at.z);
        w2.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
        for f in 0..180 {
            let mut i = Input::new(0);
            i.bits = if f % 30 == 0 { 1 << slot } else { 0 };
            w2.advance([i, Input::new(0)]);
            if w2.critters.iter().any(|c| c.present() && c.health < full)
                || w2
                    .critters
                    .iter()
                    .filter(|c| c.present() && c.alive())
                    .count()
                    < 10
            {
                hurt = true;
                break;
            }
        }
        if hurt {
            break;
        }
    }
    let _ = (&mut w, idx);
    assert!(hurt, "nothing a Champion did hurt the herd");
}

/// Killing every wader credits no hunt, and nothing ends: no round over.
#[test]
fn killing_the_herd_credits_no_hunt() {
    let mut w = near();
    for c in w.critters.iter_mut() {
        c.health = 0;
    }
    for _ in 0..600 {
        w.advance(idle());
        assert_eq!(w.hunt_won(), None, "the herd's death was a hunt won");
        assert!(!w.hunting());
        assert!(
            matches!(w.phase, sim::state::Phase::Fighting),
            "the round ended on the Underfall"
        );
        assert!(underfall::is(w.arena), "left the Underfall");
    }
}

/// An ordinary hunt of the same pack, in an ordinary room, is a hunt.
#[test]
fn a_hunt_of_the_same_pack_elsewhere_is_still_a_hunt() {
    let w = World::hunt_of([Class::Champion; 2], sim::species::SpeciesId::LAKESTILTS);
    assert!(w.pack.is_some() || w.monsters.iter().any(Option::is_some));
    assert!(w.creatures_here());
    assert!(!w.resident());
    assert!(w.hunting());
}

/// **Beating the shore's hunter leaves its herd**: a woken Brackenmaw is a
/// hunt, and killing it ends that hunt without taking the waders with it.
#[test]
fn beating_the_hunter_leaves_the_herd() {
    let mut w = near();
    let m = w.monsters[0].expect("the hunter is stocked");
    // Stand beside it: it wakes, and the shore is a hunt.
    let at = V3::new(m.pos.x.add(Fx::from_int(4)), m.pos.y, m.pos.z);
    w.players[0].pos = at;
    let mut woke = false;
    for _ in 0..240 {
        w.advance(idle());
        woke |= w.hunting();
    }
    assert!(woke, "the hunter never woke with a fighter at 4 m");
    if let Some(m) = w.monsters[0].as_mut() {
        m.health = 0;
    }
    for _ in 0..600 {
        w.advance(idle());
    }
    assert!(underfall::is(w.arena));
    assert!(w.pack.is_some(), "the herd went with the hunter");
}

/// **The Lip with no herd, alone** (run with `--release --ignored
/// --nocapture`): the number the herd test's first row prints, without the
/// rest of its rows. Best of nine runs of 600.
#[test]
#[ignore]
fn step_cost_on_the_lip_without_the_herd() {
    let script = vec![idle(); 600];
    let mut best = u128::MAX;
    for _ in 0..9 {
        best = best.min(per_step(&without_herd, &script));
    }
    println!("lip no herd: {:.2} us", best as f64 / 1000.0);
}
