//! **The take** (`species::brackenmaw::take`, docs/world/creatures/brackenmaw.md C1,
//! decision 0105): the Brackenmaw takes a Lakestilt from the water while nobody
//! is near, and the herd answers. Printed with
//! `cargo test --release -p sim --test take -- --nocapture`.

mod meadow_script;

use sim::arena::ArenaId;
use sim::critter::is;
use sim::replay::Start;
use sim::species::brackenmaw::{self, Knob};
use sim::species::lakestilts::{self, Mood};
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3, World};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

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

fn underfall() -> World {
    let mut w = Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
    }
    .tidied()
    .world();
    // The near tier on its own: the herd a pack in the world, with no Meadow
    // to keep it (decision 0007; the take across the tier line is
    // `a_herd_that_goes_back_to_the_meadow_ends_the_hunt`).
    w.meadow = sim::meadow::Link::OFF;
    sim::underfall::stock_whole(&mut w);
    w
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn hunter(w: &World) -> sim::monster::Monster {
    w.monsters[0].expect("the hunter")
}

fn looks(w: &World) -> &'static str {
    brackenmaw::looks(&hunter(w)).unwrap_or("-")
}

fn mood(w: &World) -> Mood {
    lakestilts::mood(&w.pack.unwrap())
}

fn dead(w: &World) -> usize {
    w.critters.iter().filter(|c| c.state == is::DEAD).count()
}

fn lost(w: &World) -> u8 {
    w.pack.unwrap().lost
}

/// Step until `done`, at most `limit` frames; the frame it was met on.
fn until(w: &mut World, limit: u32, mut done: impl FnMut(&World) -> bool) -> Option<u32> {
    for f in 0..limit {
        w.advance(idle());
        if done(w) {
            return Some(f);
        }
    }
    None
}

/// A window that holds the first take from the start (it is begun at frame
/// 0, see [`FIRST_KILL`]); the tests that step to a phase search inside it.
fn first_take() -> u32 {
    1500
}

/// **The first take is the first thing that happens**: blind players stay
/// 20-65 s on the Underfall and leave the Lip by frame 900-1800, so the kill
/// is in the first ten seconds.
const FIRST_KILL: u32 = 700;

#[test]
fn the_first_take_is_under_way_from_the_start_and_kills_in_the_first_ten_seconds() {
    let mut w = underfall();
    assert_eq!(brackenmaw::SPECIES.own_raw(Knob::TakeFirst as usize), 0);
    assert!(brackenmaw::SPECIES.own_raw(Knob::FirstOut as usize) > 0);
    // Already in the stalk by the second frame, on a chosen young.
    w.advance(idle());
    w.advance(idle());
    assert_eq!(looks(&w), "stalking low");
    let at = until(&mut w, FIRST_KILL, |w| dead(w) == 1).expect("a kill");
    assert_eq!(lost(&w), 1);
    println!("underfall, whole herd: the kill at frame {}", at + 1);
}

/// The same from the world a player at the true spawn gets: the Meadow
/// driving it, the herd promoted into the world on the first frames.
#[test]
fn the_first_take_from_the_true_start_kills_before_frame_seven_hundred() {
    let (mut w, _) = meadow_script::world_hunted();
    // The true spawn, not the far ends the Meadow's own scripts start from.
    let spawn = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        2,
    );
    for i in 0..2 {
        w.players[i].pos = spawn.players[i].pos;
    }
    let mut m = sim::meadow::Meadow::open(&w);
    let (mut stalk, mut rush, mut kill) = (None, None, None);
    for f in 0..FIRST_KILL {
        meadow_script::make(&mut w, &mut m, idle());
        match looks(&w) {
            "stalking low" if stalk.is_none() => stalk = Some(f),
            "rushing" if rush.is_none() => rush = Some(f),
            _ => {}
        }
        if dead(&w) == 1 && kill.is_none() {
            kill = Some(f);
            break;
        }
    }
    println!("true start: stalk {stalk:?} rush {rush:?} kill {kill:?}");
    assert!(stalk.is_some_and(|f| f < 60), "stalking from the start");
    assert!(rush.is_some_and(|f| f <= 600), "rush by frame 600");
    assert!(kill.is_some(), "a kill before frame {FIRST_KILL}");
}

#[test]
fn it_never_rushes_into_an_alert_herd_and_it_freezes_when_the_head_lifts() {
    let mut w = underfall();
    let (mut froze, mut crept, mut rushes, mut ups) = (0, 0, 0, 0);
    let mut last = "-";
    for _ in 0..first_take() {
        w.advance(idle());
        let now = looks(&w);
        if now == "rushing" && last != "rushing" {
            rushes += 1;
            assert_ne!(mood(&w), Mood::Alert, "rushed into an alert herd");
        }
        // Moving only while the sentinel's head is down.
        if now == "stalking low" {
            crept += 1;
            // (The head's flag moves in the herd's own step, a frame behind.)
            let s = lakestilts::sentinel(&w.critters).unwrap();
            ups = if lakestilts::head_is_down(&w.critters[s]) {
                0
            } else {
                ups + 1
            };
            assert!(ups <= 1, "crept with its head up");
        }
        froze += (now == "frozen flat") as u32;
        last = now;
    }
    assert!(
        rushes >= 1 && crept > 0 && froze > 0,
        "{rushes} {crept} {froze}"
    );
}

#[test]
fn a_startled_herd_calls_it_off() {
    let mut w = underfall();
    until(&mut w, first_take(), |w| looks(w) == "stalking low").expect("a stalk");
    // A blow on a wader that is not the sentinel: the herd bolts.
    let t = w
        .critters
        .iter()
        .position(|c| c.alive() && !c.has(sim::critter::flag::LEADER))
        .unwrap();
    sim::pack::hurt(
        &mut w.pack,
        &mut w.critters,
        t,
        1,
        V3::ZERO,
        Fx::ZERO,
        Fx::ZERO,
    );
    until(&mut w, 400, |w| looks(w) == "head up, facing you").expect("the bluff");
    // The hunt is off: nothing is taken, and it goes home hungry.
    let at = until(&mut w, 3000, |w| looks(w) == "-").expect("it gives up");
    assert!(at > 0);
    for _ in 0..3000 {
        w.advance(idle());
    }
    assert_eq!(dead(&w), 0, "no kill, no carcass");
    assert!(brackenmaw::at_its_loop(&hunter(&w)));
}

#[test]
fn a_dead_sentinel_makes_the_rush_early() {
    let mut w = underfall();
    until(&mut w, first_take(), |w| looks(w) == "stalking low").expect("a stalk");
    let s = lakestilts::sentinel(&w.critters).unwrap();
    sim::pack::hurt(
        &mut w.pack,
        &mut w.critters,
        s,
        30000,
        V3::ZERO,
        Fx::ZERO,
        Fx::ZERO,
    );
    assert!(lakestilts::sentinel(&w.critters).is_none());
    until(&mut w, 30, |w| looks(w) == "rushing").expect("it runs at once");
}

#[test]
fn the_killed_wader_lies_dead_and_the_herd_mourns_after_the_hunter_leaves() {
    let mut w = underfall();
    until(&mut w, first_take(), |w| dead(w) == 1).expect("a take");
    // The herd is startled away from the hunter and does not come to the
    // body while it feeds.
    let mut mourned_while_feeding = false;
    let mut mourning = None;
    for f in 0..14000 {
        w.advance(idle());
        let at_it = brackenmaw::feeding_at(&w).is_some();
        if mood(&w) == Mood::Mourning {
            mourned_while_feeding |= at_it;
            mourning.get_or_insert(f);
        }
        // Visibly dead the whole while.
        let body = w.critters.iter().find(|c| c.state == is::DEAD);
        if mourning.is_none() {
            assert!(body.is_some_and(|b| b.timer > 0), "the body is gone at {f}");
        }
        if mourning.is_some_and(|m| f > m + 300) {
            break;
        }
    }
    assert!(mourning.is_some(), "the herd came back");
    assert!(!mourned_while_feeding);
    assert!(brackenmaw::feeding_at(&w).is_none(), "the hunter has left");
    assert!(dead(&w) == 1);
}

#[test]
fn a_herd_that_goes_back_to_the_meadow_ends_the_hunt() {
    let mut w = underfall();
    until(&mut w, first_take(), |w| looks(w) == "stalking low").expect("a stalk");
    // The herd is gone from the world (the Meadow has it back); the hunter
    // is still the place's, and the hunt is off.
    w.pack = None;
    w.critters = sim::critter::Critters::NONE;
    w.lore = sim::lore::Lore::NONE;
    w.advance(idle());
    w.advance(idle());
    assert!(brackenmaw::looks(&hunter(&w)).is_none(), "the hunt is off");
}

#[test]
fn it_can_happen_again_later() {
    let mut w = underfall();
    until(&mut w, 40000, |w| lost(w) >= 2).expect("a second take");
}

#[test]
fn a_take_and_the_feed_allocate_nothing_and_two_runs_agree() {
    let mut w = underfall();
    for _ in 0..60 {
        w.advance(idle());
    }
    let before = ALLOCATIONS.with(Cell::get);
    for _ in 0..(first_take() + 4000) {
        w.advance(idle());
    }
    assert_eq!(ALLOCATIONS.with(Cell::get) - before, 0);
    assert_eq!(lost(&w), 1, "it was a take that was measured");
    let run = || {
        let mut w = underfall();
        for _ in 0..(first_take() + 4000) {
            w.advance(idle());
        }
        w.checksum()
    };
    assert_eq!(run(), run());
}

/// Put `n` adults at the hunter's shoulder as it rushes, and play the strike.
fn jabbed(n: usize) -> World {
    let mut w = underfall();
    until(&mut w, first_take(), |w| looks(w) == "rushing").expect("a rush");
    let adults: Vec<usize> = w
        .critters
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            c.alive() && c.kind == lakestilts::ADULT && !c.has(sim::critter::flag::LEADER)
        })
        .map(|(i, _)| i)
        .collect();
    for _ in 0..200 {
        let at = hunter(&w).pos;
        for (k, i) in adults.iter().take(n).enumerate() {
            let (dx, dz) = if k == 0 { (1, 0) } else { (0, -1) };
            w.critters[*i].pos =
                V3::new(at.x.add(Fx::from_int(dx)), at.y, at.z.add(Fx::from_int(dz)));
        }
        w.advance(idle());
    }
    w
}

#[test]
fn one_jab_hurts_the_young_and_it_lives_and_two_make_the_take_fail() {
    let w = jabbed(1);
    assert_eq!(lost(&w), 0, "one jab: the young lives");
    assert!(hunter(&w).health < 7000, "the jab is damage taken");
    let w = jabbed(2);
    assert_eq!(lost(&w), 0, "two jabs: the Snap misses");
    assert!(hunter(&w).health < 7000 - 7000 * 5 / 100, "two jabs taken");
    assert_eq!(dead(&w), 0);
}

/// What a frame costs through the stalk and through the feed (best of five
/// runs of 600 frames), and that the snapshot is under its cap. Printed with
/// `cargo test --release -p sim --test take -- --nocapture cost`.
#[test]
fn cost_through_the_stalk_and_the_feed() {
    let bytes = std::mem::size_of::<World>();
    assert!(bytes <= 26 * 1024, "World is {bytes} bytes");
    for (name, until_looks) in [("stalk", "stalking low"), ("feed", "feeding")] {
        let mut best = std::time::Duration::MAX;
        for _ in 0..5 {
            let mut w = underfall();
            until(&mut w, 20000, |w| looks(w) == until_looks).expect("the phase");
            let start = std::time::Instant::now();
            for _ in 0..600 {
                w.advance(idle());
            }
            best = best.min(start.elapsed());
        }
        println!(
            "World is {bytes} bytes of {}; advance during the {name}: {:.1} us",
            26 * 1024,
            best.as_secs_f64() * 1e6 / 600.0
        );
    }
}
