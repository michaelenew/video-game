//! Every creature that can be hurt has one health bar, a hit shows once, and
//! none of it goes to the heap (`view::bars`).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::Instant;

use sim::arena::ArenaId;
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Input, World};
use view::bars::{self, Creature, Creatures, Memory, Projected, SLOTS};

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
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn hunt(species: SpeciesId) -> World {
    World::hunt_of([Class::Champion; 2], species)
}

/// The Underfall with its bred creatures warm and some of them awake: a
/// fighter stood by a swarm's home, and then by another's.
fn bred(swarm: bool) -> World {
    sim::breed::world::warm();
    let mut w = World::arrive(
        [Class::Champion; MAX_PLAYERS],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let kind = sim::breed::world::kinds_of(w.arena)
        .find(|&k| (sim::breed::world::genome_of(k).mind.swarm.count > 0) == swarm)
        .expect("the Underfall has swarms and single bodies");
    let (x, z) = sim::breed::homes::home(kind);
    let (x, z) = (sim::Fx::from_int(x), sim::Fx::from_int(z - 6));
    let y = w.terrain().floor_below(w.terrain().over_the_lower(x, z));
    w.players[0].pos = sim::V3::new(x, y, z);
    for _ in 0..30 {
        w.advance([Input::default(); MAX_PLAYERS]);
    }
    w
}

fn count(c: &Creatures, from: usize, to: usize) -> usize {
    c[from..to].iter().flatten().count()
}

fn of(w: &World) -> Creatures {
    bars::collect(w, w, 1.0)
}

#[test]
#[ignore = "lists the bred rows, for picking what to picture"]
fn list_rows() {
    for k in 0..sim::breed::world::ALL {
        let g = sim::breed::world::genome_of(k);
        println!(
            "{k}: swarm {} home {:?} health {} half {:?}",
            g.mind.swarm.count,
            sim::breed::homes::home(k),
            sim::breed::world::health_of(k),
            sim::breed::world::member_half(k)
        );
    }
}

#[test]
fn a_monster_has_one_bar_over_its_crown_and_none_dead() {
    let mut w = hunt(SpeciesId::RIDGEBACK);
    let c = of(&w);
    assert_eq!(count(&c, 0, bars::CRITTERS_AT), 1);
    let bar = c[0].unwrap();
    let m = w.monsters[0].unwrap();
    assert!(
        bar.crown[1] > m.pos.y.raw() as f32 / 65536.0 + 1.0,
        "{bar:?}"
    );
    assert!(bar.big && bar.poise.is_some());
    w.monsters[0].as_mut().unwrap().health = 0;
    assert_eq!(count(&of(&w), 0, bars::CRITTERS_AT), 0);
}

#[test]
fn every_critter_of_a_pack_or_a_herd_has_one_and_none_dead() {
    for species in [SpeciesId::GNAWERS, SpeciesId::LAKESTILTS] {
        let mut w = hunt(species);
        let alive = w.critters.iter().filter(|c| c.alive()).count();
        assert!(alive > 1, "{species:?}");
        assert_eq!(count(&of(&w), bars::CRITTERS_AT, bars::BRED_AT), alive);
        let slot = (0..sim::critter::MAX_CRITTERS)
            .find(|&i| w.critters[i].alive())
            .unwrap();
        w.critters[slot].health = 0;
        w.critters[slot].state = sim::critter::is::DEAD;
        assert!(of(&w)[bars::CRITTERS_AT + slot].is_none());
    }
}

#[test]
fn a_bred_creature_and_a_swarm_have_one_bar_each_and_none_dead() {
    for swarm in [false, true] {
        let mut w = bred(swarm);
        let awake = w.bred.live.iter().filter(|l| l.alive()).count();
        assert!(awake > 0, "swarm {swarm}");
        assert!(
            w.bred
                .live
                .iter()
                .any(|l| l.alive() && sim::breed::world::swarm_of(l).is_some() == swarm)
        );
        let c = of(&w);
        assert_eq!(count(&c, bars::BRED_AT, SLOTS), awake, "one each");
        for l in w.bred.live.iter_mut() {
            l.health = 0;
        }
        assert_eq!(count(&of(&w), bars::BRED_AT, SLOTS), 0);
    }
}

fn hurt(health: i32) -> Creatures {
    let w = hunt(SpeciesId::RIDGEBACK);
    let mut c = of(&w);
    let bar = c[0].as_mut().unwrap();
    bar.full = 7000;
    bar.health = health;
    c
}

#[test]
fn a_small_hit_leaves_a_pale_slice_that_holds_and_then_drains() {
    let mut memory = Memory::default();
    let whole = memory.update(100, &hurt(7000))[0].unwrap();
    assert!(whole.flash == 0.0 && !whole.hurt);
    let struck = memory.update(101, &hurt(6974))[0].unwrap();
    assert!(struck.flash == 1.0 && struck.ghost == 1.0 && struck.share < 1.0);
    let held = memory.update(101 + bars::GHOST_HOLD as u32, &hurt(6974))[0].unwrap();
    assert!(held.ghost == 1.0, "the slice holds for the freeze");
    // It does not outlast the blow: gone within 12 frames of the hold, even
    // for a big hit (the knockdown film's blind reads, 2027-01-02).
    let gone = memory.update(101 + bars::GHOST_HOLD as u32 + 12, &hurt(6974))[0].unwrap();
    assert!(gone.ghost == gone.share, "still draining: {gone:?}");
    let drained = memory.update(300, &hurt(6974))[0].unwrap();
    assert!(drained.ghost == drained.share && drained.hurt);
}

#[test]
fn frames_run_again_do_not_flash_twice() {
    let mut memory = Memory::default();
    memory.update(100, &hurt(7000));
    memory.update(101, &hurt(6800));
    let before = memory.update(108, &hurt(6800))[0].unwrap();
    // A rollback: the hit is taken back, and lands again as the frames are
    // run a second time.
    for (frame, health) in [
        (103, 7000),
        (104, 7000),
        (105, 6800),
        (108, 6800),
        (101, 6800),
    ] {
        let now = memory.update(frame, &hurt(health))[0].unwrap();
        assert!(
            now.flash <= before.flash,
            "flashed again at {frame}: {now:?}"
        );
    }
    // And a real further hit does flash.
    assert_eq!(memory.update(110, &hurt(6700))[0].unwrap().flash, 1.0);
}

fn ahead(n: usize, x: f32, y: f32) -> [Option<Projected>; SLOTS] {
    std::array::from_fn(|i| {
        (i < n).then_some(Projected {
            crown: Some([x, y]),
            lo: [x - 20.0, y],
            hi: [x + 20.0, y + 60.0],
            away: 10.0 + i as f32,
        })
    })
}

#[test]
fn a_crown_off_the_top_holds_the_bar_on_the_screen_and_a_body_off_it_has_none() {
    let c = hurt(6000);
    let fills = Memory::default().update(1, &c);
    let mut p = ahead(1, 150.0, -400.0);
    p[0].as_mut().unwrap().hi[1] = 500.0;
    let bar = bars::layout([1280.0, 760.0], &c, &fills, &p)[0].unwrap();
    assert!(
        bar.held && bar.y >= bars::HUD[1],
        "clear of the HUD: {bar:?}"
    );
    p[0].as_mut().unwrap().hi[1] = -10.0;
    assert!(bars::layout([1280.0, 760.0], &c, &fills, &p)[0].is_none());
}

#[test]
fn a_herd_in_a_heap_stacks_the_hurt_and_drops_the_thin() {
    let w = hunt(SpeciesId::LAKESTILTS);
    let mut c = of(&w);
    for bar in c.iter_mut().flatten() {
        bar.fighting = false;
    }
    let fills = Memory::default().update(1, &c);
    let seen: [Option<Projected>; SLOTS] =
        std::array::from_fn(|i| c[i].map(|_| ahead(1, 600.0, 400.0)[0].unwrap()));
    let thin = bars::layout([1280.0, 760.0], &c, &fills, &seen);
    assert_eq!(
        thin.iter().flatten().count(),
        1,
        "unhurt, one on top of another"
    );
}

#[test]
fn a_heap_struck_at_the_top_of_the_screen_stays_on_it_and_off_the_hud() {
    let w = hunt(SpeciesId::LAKESTILTS);
    let c = of(&w);
    let fills = Memory::default().update(1, &c);
    let seen: [Option<Projected>; SLOTS] =
        std::array::from_fn(|i| c[i].map(|_| ahead(1, 600.0, 70.0)[0].unwrap()));
    let mut c = c;
    for bar in c.iter_mut().flatten() {
        bar.fighting = true;
    }
    for bar in bars::layout([1280.0, 760.0], &c, &fills, &seen)
        .iter()
        .flatten()
    {
        assert!(bar.y >= bars::HUD_TOP[1], "{bar:?}");
    }
}

/// A rendered frame's worth: under a tenth of a millisecond against view's
/// budget of an eighth of a frame, and nothing allocated.
#[test]
fn the_bars_cost_little_and_allocate_nothing() {
    for w in [
        hunt(SpeciesId::LAKESTILTS),
        hunt(SpeciesId::SIEGESHELL),
        bred(true),
        bred(false),
    ] {
        let mut memory = Memory::default();
        let seen = ahead(SLOTS, 640.0, 380.0);
        let draw = |memory: &mut Memory, n: u32| {
            let c = bars::collect(&w, &w, 0.5);
            let fills = memory.update(w.frame + n, &c);
            std::hint::black_box(bars::layout([1280.0, 760.0], &c, &fills, &seen));
        };
        draw(&mut memory, 0);
        let before = ALLOCATIONS.with(Cell::get);
        let started = Instant::now();
        for n in 1..=600 {
            draw(&mut memory, n);
        }
        let each = started.elapsed().as_nanos() / 600;
        assert_eq!(ALLOCATIONS.with(Cell::get) - before, 0);
        println!("{:?}: {each} ns a frame", w.arena.0);
        let budget = 1_000_000_000 / sim::TICK_HZ as u128 / 8;
        assert!(each < budget, "{each} ns");
    }
}

/// No bar lies on the player's own fighter, and one that was lifted off them
/// stays lifted for a moment.
#[test]
fn a_bar_clears_the_players_own_fighter_and_does_not_flicker() {
    let size = [1280.0, 760.0];
    let c = hurt(6000);
    let fills = Memory::default().update(1, &c);
    let own = bars::Own {
        lo: [610.0, 400.0],
        hi: [670.0, 600.0],
    };
    let at = |x: f32, y: f32, own: bars::Own, steady: &mut bars::Steady, frame: u32| {
        bars::layout_clear(
            0.0,
            bars::SIZES,
            size,
            &c,
            &fills,
            &ahead(1, x, y),
            Some(own),
            steady,
            frame,
        )[0]
        .unwrap()
    };
    let usual = |x: f32, y: f32| bars::layout(size, &c, &fills, &ahead(1, x, y))[0].unwrap();
    // Right behind them: over their head.
    let mut steady = bars::Steady::default();
    let bar = at(640.0, 500.0, own, &mut steady, 100);
    assert!(bar.y + bar.h < own.lo[1], "on the fighter: {bar:?}");
    // Beside them: where it was.
    let beside = at(900.0, 500.0, own, &mut bars::Steady::default(), 100);
    assert_eq!(beside.y, usual(900.0, 500.0).y);
    // Come apart, it stays up for a moment, and then goes home.
    let held = at(900.0, 500.0, own, &mut steady, 101);
    assert!(held.y + held.h < own.lo[1], "dropped at once: {held:?}");
    let after = at(900.0, 500.0, own, &mut steady, 100 + bars::HOLD);
    assert_eq!(after.y, usual(900.0, 500.0).y);
    // The fighter high on the screen: it stays on it, under the top.
    let high = bars::Own {
        lo: [610.0, 5.0],
        hi: [670.0, 300.0],
    };
    let top = at(640.0, 200.0, high, &mut bars::Steady::default(), 100);
    assert!(top.y >= bars::MARGIN, "off the screen: {top:?}");
}

/// **In a pack a bar stays with its animal**: none is lifted, one over the
/// fighter is faint, and those that meet stack close.
#[test]
fn a_packs_bars_stay_with_their_animals() {
    let size = [1280.0, 760.0];
    let one = Creature {
        big: false,
        ..hurt(6000)[0].unwrap()
    };
    let mut c: Creatures = [None; SLOTS];
    let mut seen: [Option<Projected>; SLOTS] = [None; SLOTS];
    // Two on the fighter, one clear of them.
    for (i, x) in [(0, 640.0), (1, 650.0), (2, 900.0)] {
        c[i] = Some(one);
        seen[i] = ahead(1, x, 500.0)[0];
    }
    let own = bars::Own {
        lo: [610.0, 400.0],
        hi: [670.0, 600.0],
    };
    let room = 40.0;
    let mut steady = bars::Steady::default();
    let mut lay = |c: &Creatures, frame| {
        let fills = Memory::default().update(1, c);
        let own = Some(own);
        bars::layout_clear(
            room,
            bars::SLIM,
            size,
            c,
            &fills,
            &seen,
            own,
            &mut steady,
            frame,
        )
    };
    let out = lay(&c, 100);
    for (i, bar) in out.iter().take(3).enumerate() {
        let bar = bar.unwrap();
        assert!((500.0 - bar.y) < 40.0, "{i} away from its animal: {bar:?}");
        let faint = if i < 2 { bars::FAINT } else { 1.0 };
        assert!((bar.alpha - faint).abs() < 1e-4, "{i}: {bar:?}");
    }
    // The last of them left: once the pack is over, its bar clears the fighter.
    (c[1], c[2]) = (None, None);
    assert!(lay(&c, 101)[0].unwrap().y > own.lo[1], "jumped at once");
    let alone = lay(&c, 101 + bars::HOLD)[0].unwrap();
    assert!(
        alone.y + alone.h < own.lo[1] && alone.alpha == 1.0,
        "{alone:?}"
    );
}

/// **A bar that mends** (the first hunt's animal, left alive: 3 a second): the
/// regained part is told apart from what it had, from where the mend began; a
/// hit, or a rise that is a whole reset, is not a mend.
#[test]
fn a_bar_that_mends_tells_the_regained_part_and_a_hit_or_a_reset_is_not_one() {
    let mut memory = Memory::default();
    let mut frame = 100;
    let mut at = |memory: &mut Memory, health: i32| {
        frame += 1;
        memory.update(frame, &hurt(health))[0].unwrap()
    };
    let first = at(&mut memory, 4000);
    assert_eq!(first.mending, 0.0);
    let mended = at(&mut memory, 4020);
    assert!(mended.mending > 0.0, "a small rise is a mend");
    assert!((mended.mended_from - 4000.0 / 7000.0).abs() < 1e-4);
    let later = at(&mut memory, 4040);
    assert!(later.mending > 0.0);
    assert!(
        (later.mended_from - 4000.0 / 7000.0).abs() < 1e-4,
        "from where it began"
    );
    // A hit ends it.
    assert_eq!(at(&mut memory, 3900).mending, 0.0);
    // A rise that is a whole reset is not one.
    assert_eq!(at(&mut memory, 7000).mending, 0.0);
    // It stays, still, after the last rise: until a hit or it is whole.
    let mut memory = Memory::default();
    at(&mut memory, 4000);
    assert!(at(&mut memory, 4020).mending > 0.0);
    // (the renderer asks every frame; here every thirty)
    for _ in 0..(bars::MEND_HOLD as u32 + 2) / 30 + 1 {
        frame += 30;
        memory.update(frame, &hurt(4020));
    }
    let still = memory.update(frame, &hurt(4020))[0].unwrap();
    assert_eq!(still.mending, bars::MEND_STILL, "still, no pulse");
    assert!((still.mended_from - 4000.0 / 7000.0).abs() < 1e-4);
    for _ in 0..20 {
        frame += 30;
        memory.update(frame, &hurt(4020));
    }
    let later = memory.update(frame, &hurt(4020))[0].unwrap();
    assert_eq!(
        later.mending,
        bars::MEND_STILL,
        "for as long as it is not hit"
    );
    // Whole ends it.
    frame += 1;
    assert_eq!(memory.update(frame, &hurt(7000))[0].unwrap().mending, 0.0);
}
