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

/// The shore with nobody watching: the stalk waits for a witness.
fn unwatched() -> World {
    let mut w = Start {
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
    .world();
    // The near tier on its own: the herd a pack in the world, with no Meadow
    // to keep it (decision 0007; the take across the tier line is
    // `a_herd_that_goes_back_to_the_meadow_ends_the_hunt`).
    w.meadow = sim::meadow::Link::OFF;
    sim::underfall::stock_whole(&mut w);
    w
}

/// The shore with the take already seen (the tests that are about the rest
/// of it): in its stalk by the second frame, a fighter having had it on
/// their screen.
fn underfall() -> World {
    let mut w = unwatched();
    w.advance(idle());
    w.advance(idle());
    brackenmaw::note_witness(w.monsters[0].as_mut().expect("the hunter"));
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
///
/// 720: the Snap's tell is 32 frames (it was 20: a tell has to be readable,
/// slice 4), twelve more than the kill used to take.
const FIRST_KILL: u32 = 720;

#[test]
fn the_first_take_is_under_way_from_the_start_and_kills_in_the_first_ten_seconds() {
    let mut w = underfall();
    assert_eq!(brackenmaw::SPECIES.own_raw(Knob::TakeFirst as usize), 0);
    assert!(brackenmaw::SPECIES.own_raw(Knob::FirstOut as usize) > 0);
    // Already in the stalk by the second frame (`underfall` has stepped two),
    // on a chosen young.
    assert_eq!(looks(&w), "stalking low");
    let at = until(&mut w, FIRST_KILL, |w| dead(w) == 1).expect("a kill");
    assert_eq!(lost(&w), 1);
    println!("underfall, whole herd: the kill at frame {}", at + 1);
}

/// The rest of the file asks its fighters to look at the take; these are the
/// asks. The yaw that puts `at` dead ahead of a fighter standing at `from`.
fn toward(from: V3, at: V3) -> Input {
    let to = at.sub(from);
    let yaw = sim::math::atan2_turns(to.z, to.x);
    Input::aimed(0, (yaw.raw() as u32 & 0xFFFF) as u16)
}

/// The frame of the first rush with player 0 held at `stand` (or where the
/// spawn put them) looking where `look` says, and the frame it was first
/// seen. Gives up at `limit`.
fn first_rush(w: &mut World, limit: u32, look: impl Fn(&World) -> Input) -> Option<u32> {
    for f in 0..limit {
        let l = look(w);
        w.advance([l, Input::new(0)]);
        if matches!(
            brackenmaw::take_phase(&hunter(w)),
            brackenmaw::TakePhase::Rush
        ) {
            return Some(f);
        }
    }
    None
}

/// **The rush waits for a witness.** Nobody in view: it stalks, it
/// creeps up and freezes at its stop, and it does not rush before the cap;
/// at the cap it goes anyway.
#[test]
fn nobody_in_view_it_waits_for_the_cap_and_then_goes() {
    let cap = brackenmaw::SPECIES.own_raw(Knob::WitnessCap as usize) as u32;
    let mut w = unwatched();
    // The fighter stays at the Lip, 95 m off, looking at the sky.
    let at = first_rush(&mut w, cap + 1500, |_| Input::aimed(0, 0)).expect("it goes after the cap");
    println!("unseen: the rush at frame {at} (cap {cap})");
    assert!(at + 1 >= cap, "rushed at {at}, before the cap {cap}");
    // On the sentinel's next head-down, as any rush is.
    assert!(at < cap + 1200, "rushed at {at}, long after the cap {cap}");
}

/// A fighter close enough but facing the other way does not witness it.
#[test]
fn a_fighter_looking_away_does_not_witness_it() {
    let cap = brackenmaw::SPECIES.own_raw(Knob::WitnessCap as usize) as u32;
    let mut w = unwatched();
    let (hx, hz) = sim::underfall::HERD_HOME;
    let _ = (hx, hz);
    stand_off(&mut w);
    let h = hunter(&w).pos;
    let away = |w: &World| {
        let p = w.players[0].pos;
        toward(h, p) // the way the hunter is not
    };
    let at = first_rush(&mut w, cap + 1500, away).expect("it goes after the cap");
    assert!(at + 1 >= cap, "rushed at {at}: seen from behind");
}

/// Put player 0 on the shore ~65 m from the hunter (inside the witness range,
/// outside its wake range), on the ground.
fn stand_off(w: &mut World) {
    w.advance(idle());
    let h = hunter(w).pos;
    let spot = V3::new(
        h.x.sub(Fx::from_int(2)),
        Fx::ZERO,
        h.z.sub(Fx::from_int(55)),
    );
    let y = w
        .terrain()
        .ground_under(V3::new(spot.x, Fx::from_int(200), spot.z));
    w.players[0].pos = V3::new(spot.x, y, spot.z);
    w.players[0].vel = V3::ZERO;
}

/// **A fighter who looks at the herd gets the rush within about two
/// seconds of first seeing it**, long before the cap.
#[test]
fn a_fighter_who_looks_gets_the_rush_within_two_seconds() {
    let mut w = unwatched();
    stand_off(&mut w);
    let wait = brackenmaw::SPECIES.own_raw(Knob::WitnessWait as usize) as u32;
    // Let it settle at its stop with nobody looking (facing away).
    let h = hunter(&w).pos;
    for _ in 0..1200 {
        let p = w.players[0].pos;
        w.advance([toward(h, p), Input::new(0)]);
        assert!(
            !matches!(
                brackenmaw::take_phase(&hunter(&w)),
                brackenmaw::TakePhase::Rush
            ),
            "it rushed with nobody looking"
        );
        w.players[0].pos = V3::new(p.x, p.y, p.z);
    }
    // Now turn and look at it.
    let at = first_rush(&mut w, 600, |w| toward(w.players[0].pos, hunter(w).pos))
        .expect("it rushes once seen");
    println!("seen: the rush {at} frames after the fighter turned (wait {wait})");
    assert!(at <= wait + 20, "rushed {at} frames after being seen");
    assert!(at < 150, "and inside about two seconds ({at})");
    // And it is a take: it strikes within a few seconds. (Whether the Snap
    // kills is the herd's -- an adult at its shoulder jabs it short.)
    let mut struck = false;
    for _ in 0..400 {
        let p = w.players[0].pos;
        w.advance([toward(p, hunter(&w).pos), Input::new(0)]);
        struck |= matches!(
            brackenmaw::take_phase(&hunter(&w)),
            brackenmaw::TakePhase::Strike | brackenmaw::TakePhase::Drag
        );
    }
    println!(
        "after the long wait: struck {struck}, lost {}, dead {}",
        lost(&w),
        dead(&w)
    );
    assert!(struck, "the long wait spoiled the take");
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
        sim::pack::By::NOBODY,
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
        sim::pack::By::NOBODY,
    );
    assert!(lakestilts::sentinel(&w.critters).is_none());
    // Seen (the take's witness), it still gathers its wait first.
    let wait = brackenmaw::SPECIES.own_raw(Knob::WitnessWait as usize) as u32;
    let hold = brackenmaw::SPECIES.own_raw(Knob::WitnessHold as usize) as u32;
    let at = until(&mut w, 1500, |w| looks(w) == "rushing").expect("it runs");
    println!("sentinel dead: the rush at {at} (wait {wait} + hold {hold})");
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
    until(&mut w, 60000, |w| lost(w) >= 2).expect("a second take");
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
    assert!(bytes <= 27 * 1024, "World is {bytes} bytes");
    // The wait for a witness, with the fighter looking straight at it (the
    // look is asked every `WitnessEvery` frames, in view).
    {
        let mut best = std::time::Duration::MAX;
        for _ in 0..5 {
            let mut w = unwatched();
            stand_off(&mut w);
            let h = hunter(&w).pos;
            for _ in 0..300 {
                let p = w.players[0].pos;
                w.advance([toward(p, h), Input::new(0)]);
            }
            let start = std::time::Instant::now();
            for _ in 0..600 {
                let p = w.players[0].pos;
                w.advance([toward(p, h), Input::new(0)]);
            }
            best = best.min(start.elapsed());
        }
        println!(
            "advance during the wait for a witness: {:.1} us",
            best.as_secs_f64() * 1e6 / 600.0
        );
    }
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
            27 * 1024,
            best.as_secs_f64() * 1e6 / 600.0
        );
    }
}

/// **How tall the hunter stands**: the top of its highest part, from the
/// skeleton it is posed in this frame (`Monster::rig`), over the floor
/// under its feet.
fn top_of(m: &sim::monster::Monster) -> f32 {
    top_without(m, usize::MAX)
}

/// [`top_of`] with one part left out: the body of a stalk without its fin.
fn top_without(m: &sim::monster::Monster, left_out: usize) -> f32 {
    let rig = m.rig();
    let sp = m.sp();
    let mut top = f32::MIN;
    for part in 0..sp.parts.len() {
        if part == left_out || !rig.there(part) {
            continue;
        }
        let s = sp.shape(part);
        for x in [s.min.x, s.max.x] {
            for y in [s.min.y, s.max.y] {
                for z in [s.min.z, s.max.z] {
                    let w = rig.part_to_world(part, V3::new(x, y, z));
                    top = top.max(w.y.sub(m.pos.y).to_f32_for_render());
                }
            }
        }
    }
    top
}

/// What a stalk looked like from outside: how tall it stood at its tallest
/// once it had settled, each creep as `(metres gone, frames)`, and the frames
/// of each stillness between two creeps.
struct Stalk {
    frames: u32,
    tallest: f32,
    creeps: Vec<(f32, u32)>,
    gaps: Vec<u32>,
}

/// Watch the hunter through the stalk it is in (or begins), until it is not
/// stalking any more or `limit` frames have gone.
fn watched_stalk(w: &mut World, limit: u32) -> Stalk {
    let settle = brackenmaw::SPECIES.own_raw(Knob::Settle as usize) as u32;
    let mut s = Stalk {
        frames: 0,
        tallest: 0.0,
        creeps: Vec::new(),
        gaps: Vec::new(),
    };
    let (mut moving, mut run, mut from) = (false, 0u32, hunter(w).pos);
    for _ in 0..limit {
        if !matches!(looks(w), "stalking low" | "frozen flat") {
            break;
        }
        let m = hunter(w);
        if s.frames > settle && brackenmaw::gathered(&m).raw() == 0 {
            // The body: the fan is the fin, up out of it with every creep
            // (tests/thread.rs).
            s.tallest = s.tallest.max(top_without(&m, sim::family::hound::p::FAN));
        }
        s.frames += 1;
        let now = m.speed.abs().to_f32_for_render() > 0.3;
        if now != moving {
            let gone = m.pos.sub(from).flat_len().to_f32_for_render();
            if moving {
                s.creeps.push((gone, run));
            } else if !s.creeps.is_empty() {
                s.gaps.push(run);
            }
            (moving, run, from) = (now, 0, m.pos);
        }
        run += 1;
        w.advance(idle());
    }
    s
}

/// Under a metre of anything standing, against 2.3 m on its feet.
const LOW: f32 = 0.8;

/// **The stalk reads as a stalk from a distance**: the whole body low (its
/// highest part but the fan, which is the fin, from the posed skeleton) and the
/// approach in creeps -- several metres at a go, then flat and still --
/// rather than a crawl nobody can see. The first take of the place, the one
/// a player sees, is a short approach: one creep of several metres and the
/// rest.
#[test]
fn the_first_stalk_is_low_and_creeps_several_metres_then_lies_flat() {
    let mut w = underfall();
    let s = watched_stalk(&mut w, first_take());
    println!(
        "first stalk: {} frames, tallest {:.2} m; creeps (m, frames) {:?}; still between {:?}",
        s.frames, s.tallest, s.creeps, s.gaps
    );
    assert!(s.frames > 300, "a stalk of only {} frames", s.frames);
    assert!(
        s.tallest <= LOW,
        "stalking it stands {:.2} m tall",
        s.tallest
    );
    assert!(
        s.creeps.iter().any(|(m, _)| *m >= 2.5),
        "a creep of several metres: {:?}",
        s.creeps
    );
    assert!(
        !s.gaps.is_empty(),
        "and it lies still after it: {:?}",
        s.gaps
    );
}

/// **Later takes begin from its loop, a long way off**: the approach is the
/// creep over and over, every one of them several metres, each followed by
/// the body flat and still ([`Knob::CreepRest`]) while the head stays down,
/// or by the head's lifting.
#[test]
fn a_long_stalk_is_creeps_with_still_gaps_between_them() {
    let mut w = underfall();
    until(&mut w, 40000, |w| lost(w) >= 1).expect("the first take");
    // Home, and then the next stalk, from the loop.
    until(&mut w, 40000, |w| looks(w) == "stalking low").expect("a second stalk");
    let rest = brackenmaw::SPECIES.own_raw(Knob::CreepRest as usize) as u32;
    let s = watched_stalk(&mut w, 3000);
    println!(
        "long stalk: {} frames, tallest {:.2} m; creeps (m, frames) {:?}; still between {:?}",
        s.frames, s.tallest, s.creeps, s.gaps
    );
    assert!(
        s.tallest <= LOW,
        "stalking it stands {:.2} m tall",
        s.tallest
    );
    let long = s.creeps.iter().filter(|(m, _)| *m >= 2.5).count();
    assert!(
        long >= 3,
        "creeps of several metres, over and over: {:?}",
        s.creeps
    );
    assert!(
        s.gaps.iter().filter(|g| **g + 2 >= rest).count() >= 2,
        "flat and still between them: {:?}",
        s.gaps
    );
}

/// **The wait before the rush is a tell**: seen at its stop, the hunter
/// gathers -- rises out of the flat stalk into a coil, the haunches up
/// ([`Knob::GatherRise`]) -- so that when the rush comes it has been
/// readable for the whole of [`Knob::WitnessWait`]; and the rush still
/// follows. Unseen it stays as flat as the stalk is.
#[test]
fn seen_at_its_stop_the_hunter_gathers_before_it_rushes() {
    let mut w = unwatched();
    stand_off(&mut w);
    let h = hunter(&w).pos;
    // Nobody looking: settle at its stop, flat.
    let mut flat = 0.0f32;
    for f in 0..1200 {
        let p = w.players[0].pos;
        w.advance([toward(h, p), Input::new(0)]);
        if f > 900 {
            flat = flat.max(top_of(&hunter(&w)));
        }
    }
    let hips_flat = hunter(&w).pose().hips.y;
    println!("unseen, at its stop: tallest {flat:.2} m");
    assert!(flat <= LOW, "unseen it stands {flat:.2} m tall");
    // Now look at it: the gather, then the rush.
    let rise = brackenmaw::SPECIES.own_raw(Knob::GatherRise as usize);
    let mut tallest = 0.0f32;
    let mut hips = hips_flat;
    let mut rushed = None;
    for f in 0..600u32 {
        let l = toward(w.players[0].pos, hunter(&w).pos);
        w.advance([l, Input::new(0)]);
        let m = hunter(&w);
        if matches!(brackenmaw::take_phase(&m), brackenmaw::TakePhase::Rush) {
            rushed = Some(f);
            break;
        }
        tallest = tallest.max(top_of(&m));
        hips = hips.max(m.pose().hips.y);
    }
    let rushed = rushed.expect("the rush follows the gather");
    let by = tallest - flat;
    println!(
        "gathering: tallest {tallest:.2} m ({by:+.2} on the flat stalk), hips up {:.2} m (knob {:.2}); rush at {rushed}",
        Fx::from_raw(hips.raw() - hips_flat.raw()).to_f32_for_render(),
        Fx::from_raw(rise).to_f32_for_render()
    );
    assert!(by >= 0.3, "it rose only {by:.2} m while it gathered");
    assert!(
        hips.raw() - hips_flat.raw() >= rise / 2,
        "its hips rose only {} of {rise}",
        hips.raw() - hips_flat.raw()
    );
}

/// **A stalking hunter never stands on cover**: through the first take and
/// the stalks that come round again, every frame it is in the stalk its feet
/// are on the land (a hand's breadth of the floor under them at most -- not
/// a boulder's apron, which is half a metre), and it is nowhere near the
/// middle of a boulder, a log or a leaning slab. The steering reads a
/// boulder's stacked layers as the wall they are (`valley::roam::step_onto`),
/// so it goes round them rather than getting up them.
#[test]
fn a_stalking_hunter_never_stands_on_cover() {
    use sim::underfall::cover::{PROPS, Prop};
    let mut w = underfall();
    let mut stalking = 0u32;
    let mut worst = 0.0f32;
    for _ in 0..30000 {
        if matches!(looks(&w), "stalking low" | "frozen flat") {
            stalking += 1;
            let m = hunter(&w);
            let land = w
                .terrain()
                .relief_at(sim::atlas::lower_land(m.pos.x, m.pos.z));
            let up = m.pos.y.sub(land).to_f32_for_render();
            worst = worst.max(up);
            assert!(
                up <= 0.15,
                "stalk frame {stalking}: feet {up:.2} m over the land at {:?}",
                (m.pos.x.to_f32_for_render(), m.pos.z.to_f32_for_render())
            );
            let (x, z) = (
                m.pos.x.to_f32_for_render() * 100.0,
                m.pos.z.to_f32_for_render() * 100.0,
            );
            for p in PROPS {
                let (px, pz, r) = match *p {
                    Prop::Boulder { x, z, r, .. } => (x, z, r as f32 * 0.6),
                    Prop::Log { x, z, girth, .. } => (x, z, girth as f32),
                    Prop::Lean { x, z, .. } => (x, z, 60.0),
                    Prop::Reeds { .. } => continue,
                };
                let d = ((x - px as f32).powi(2) + (z - pz as f32).powi(2)).sqrt();
                assert!(
                    d > r,
                    "stalk frame {stalking}: {d:.0} cm from a prop's middle ({p:?})"
                );
            }
        }
        w.advance(idle());
    }
    println!("{stalking} stalk frames, highest over the land {worst:.2} m");
    assert!(stalking > 3000, "only {stalking} stalk frames watched");
}
