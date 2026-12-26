//! **The hunter above the water, and where it went** (slice 4, after blind
//! walk 7): the fan stands out of the water as a fin during the stalk, and a
//! hurt hunter goes home by a set way and leaves a thread. Printed with
//! `cargo test --release -p sim --test thread -- --nocapture`.

use sim::arena::ArenaId;
use sim::family::hound::p;
use sim::replay::Start;
use sim::species::brackenmaw::{self, Knob, TakePhase};
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3, World};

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

/// Metres the top of the fan stands over the lake's surface.
fn fin_over_water(m: &sim::monster::Monster) -> f32 {
    brackenmaw::fin_tip(m)
        .y
        .sub(Fx::from_int(sim::underfall::SURFACE))
        .to_f32_for_render()
}

fn fan_top(m: &sim::monster::Monster) -> f32 {
    let rig = m.rig();
    let s = m.sp().shape(p::FAN);
    let mut top = f32::MIN;
    for x in [s.min.x, s.max.x] {
        for y in [s.min.y, s.max.y] {
            for z in [s.min.z, s.max.z] {
                top = top.max(
                    rig.part_to_world(p::FAN, V3::new(x, y, z))
                        .y
                        .to_f32_for_render(),
                );
            }
        }
    }
    top - Fx::from_int(sim::underfall::SURFACE).to_f32_for_render()
}

/// How far over the water the fin must stand while it creeps: the Look
/// lead's bound for a stalk to read at seventy metres.
const FIN_OVER: f32 = 0.5;
/// Flat along the back is no more than this over the surface.
const FLAT_OVER: f32 = 0.1;

/// **The fan is a fin**: it stands up out of the water with every creep
/// (at least [`FIN_OVER`] over the surface), lies flat when the head is up and
/// it freezes, rises highest and shivers when it gathers (seen at its stop),
/// and drops as the rush begins.
#[test]
fn the_fan_stands_out_of_the_water_in_a_creep_flat_in_a_freeze_highest_in_the_gather() {
    let mut w = unwatched();
    let (mut creep_top, mut freeze_top) = (f32::MIN, f32::MIN);
    let (mut up, mut pulses, mut was_up) = (0u32, 0u32, false);
    let (mut creeping, mut frozen) = (0u32, 0u32);
    let (mut wake_still, mut wake_moving) = (0u32, 0u32);
    let full =
        Fx::from_raw(brackenmaw::SPECIES.own_raw(Knob::FinSpeed as usize)).to_f32_for_render();
    // Creeps and freezes, nobody watching (in its stalk from the second frame).
    w.advance(idle());
    w.advance(idle());
    let mut creep_tip = f32::MIN;
    let settle = brackenmaw::SPECIES.own_raw(Knob::Settle as usize) as u32;
    for f in 0..620u32 {
        w.advance(idle());
        let m = hunter(&w);
        assert_eq!(brackenmaw::take_phase(&m), TakePhase::Stalk);
        let top = fan_top(&m);
        let moving = m.speed.abs().to_f32_for_render();
        if moving >= full && brackenmaw::looks(&m) == Some("stalking low") {
            creeping += 1;
            creep_top = creep_top.max(top);
            creep_tip = creep_tip.max(fin_over_water(&m));
            // The fin is on its way up for the first frames of a creep.
            if moving >= full * 1.5 {
                assert!(
                    top >= FIN_OVER,
                    "creeping at {moving:.1} m/s the fin is only {top:.2} m over the water"
                );
            }
            assert!(brackenmaw::wake(&m).is_some(), "a creep leaves no wake");
            wake_moving += 1;
        }
        if f > settle + 10
            && moving < 0.01
            && brackenmaw::gathered(&m).raw() == 0
            && brackenmaw::fin(&m).raw() == 0
        {
            frozen += 1;
            freeze_top = freeze_top.max(top);
            assert!(brackenmaw::wake(&m).is_none(), "a wake from a still body");
            wake_still += 1;
        }
        if was_up && top <= FLAT_OVER {
            pulses += 1;
        }
        if top >= FIN_OVER {
            up += 1;
            was_up = true;
        } else if top <= FLAT_OVER {
            was_up = false;
        }
    }
    println!(
        "creep: {creeping} frames, fin up to {creep_top:.2} m over the water; freeze: {frozen} frames, fan no higher than {freeze_top:.2} m; {pulses} pulses ({up} frames up); wake {wake_moving} moving / {wake_still} still"
    );
    assert!(creeping > 20 && frozen > 100, "{creeping} {frozen}");
    assert!(
        creep_top >= FIN_OVER,
        "the fin only reached {creep_top:.2} m"
    );
    assert!(
        creep_tip >= FIN_OVER - 0.1,
        "the fin's tip (the wake's place) only reached {creep_tip:.2} m"
    );
    assert!(
        freeze_top <= FLAT_OVER,
        "frozen, the fan is {freeze_top:.2} m up"
    );
    assert!(pulses >= 2, "the fin came up and went down {pulses} times");

    // Seen at its stop: it gathers, the fin rises highest and shivers.
    brackenmaw::note_witness(w.monsters[0].as_mut().unwrap());
    let (mut gather_top, mut low, mut high) = (f32::MIN, f32::MAX, f32::MIN);
    let mut rushed = false;
    for _ in 0..900u32 {
        w.advance(idle());
        let m = hunter(&w);
        if brackenmaw::take_phase(&m) == TakePhase::Rush {
            rushed = true;
            break;
        }
        if brackenmaw::gathered(&m).raw() >= Fx::ratio(9, 10).raw() {
            let top = fan_top(&m);
            gather_top = gather_top.max(top);
            low = low.min(top);
            high = high.max(top);
        }
    }
    assert!(rushed, "the rush follows the gather");
    println!(
        "gather: fan up to {gather_top:.2} m over the water (a creep {creep_top:.2}); shivers {:.2} m",
        high - low
    );
    assert!(
        gather_top >= creep_top + 0.3,
        "the gather ({gather_top:.2}) is not the highest ({creep_top:.2})"
    );
    assert!(high - low >= 0.02, "no shiver: {:.3} m", high - low);
    // And it drops as the rush begins.
    for _ in 0..settle {
        w.advance(idle());
    }
    assert_eq!(
        brackenmaw::fin(&hunter(&w)).raw(),
        0,
        "the fin is still up {settle} frames into the rush"
    );
}

// ---------------------------------------------------------------------------
// Where it went: a hurt hunter goes home by the way and leaves a thread
// ---------------------------------------------------------------------------

use sim::underfall::{self, trail};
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

fn met(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Metres from `m` to a point of the map, along the ground.
fn flat_to(m: &sim::monster::Monster, x: i32, z: i32) -> f32 {
    let (dx, dz) = (met(m.pos.x) - x as f32, met(m.pos.z) - z as f32);
    dx.hypot(dz)
}

fn way(i: usize) -> (i32, i32) {
    let (hx, hz) = underfall::HERD_HOME;
    let (dx, dz) = underfall::WAY_HOME[i];
    (hx + dx, hz + dz)
}

fn den() -> (i32, i32) {
    way(underfall::WAY_HOME.len() - 1)
}

fn put_on_the_ground(w: &mut World, x: i32, z: i32) -> V3 {
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    // From under the roof (2026-12-16: the pit is roofed, its top is 190 m):
    // asked from 200 m the answer is the roof's top.
    let y = w.terrain().ground_under(V3::new(x, Fx::from_int(100), z));
    V3::new(x, y, z)
}

/// The shore with the hunter hurt to `percent` of its health and awake, a
/// fighter standing `near` metres from it who cannot be hurt, the first take
/// called off.
fn awake_at(percent: i32, near: i32) -> World {
    let mut w = unwatched();
    w.advance(idle());
    w.advance(idle());
    brackenmaw::call_off(w.monsters[0].as_mut().unwrap(), 60000);
    let at = hunter(&w).pos;
    let spot = put_on_the_ground(&mut w, met(at.x) as i32 - near, met(at.z) as i32);
    w.players[0].pos = spot;
    w.players[0].health = 10_000_000;
    for _ in 0..4 {
        w.advance(idle());
    }
    assert!(!brackenmaw::at_its_loop(&hunter(&w)), "it is awake");
    let max = hunter(&w).sp().health();
    w.monsters[0].as_mut().unwrap().health = max * percent / 100;
    w
}

fn marks_of(w: &World) -> Vec<trail::Mark> {
    trail::marks(w).collect()
}

/// **The way home is open**: every leg of it is ground a fighter walks
/// (`aim::walk_toward`, the one question of footing), the den is where the
/// hunter's own den is, and a hunter set going from any of a spread of
/// places -- the herd's middle, the shallows either side, the reeds' edge,
/// the dry bank -- gets to its den by it, through the new growth, and rests.
#[test]
fn the_way_home_is_open_to_a_fighter_on_foot_and_to_the_hunter_from_anywhere_on_the_shore() {
    let w = unwatched();
    assert_eq!(
        underfall::WAY_HOME[underfall::WAY_HOME.len() - 1],
        underfall::DEN,
        "it ends at the den"
    );
    let ground = w.terrain();
    let field = sim::stones::gather(&w.players);
    let scene = sim::aim::Scene {
        stones: &field,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: &ground,
    };
    for i in 0..underfall::WAY_HOME.len() - 1 {
        let (a, b) = (way(i), way(i + 1));
        let from = V3::new(
            Fx::from_int(a.0),
            ground.ground_under(V3::new(
                Fx::from_int(a.0),
                Fx::from_int(200),
                Fx::from_int(a.1),
            )),
            Fx::from_int(a.1),
        );
        let to = V3::new(
            Fx::from_int(b.0),
            ground.ground_under(V3::new(
                Fx::from_int(b.0),
                Fx::from_int(200),
                Fx::from_int(b.1),
            )),
            Fx::from_int(b.1),
        );
        let got = sim::aim::walk_toward(from, to, &scene)
            .unwrap_or_else(|| panic!("a fighter can stand at way point {i} but not walk on"));
        let short = (met(got.x) - b.0 as f32).hypot(met(got.z) - b.1 as f32);
        println!("leg {i}: {a:?} -> {b:?}: a fighter walks to {short:.2} m of it");
        assert!(short <= 1.0, "leg {i} is closed {short:.1} m short");
    }
    // The hunter, from a spread of places.
    let starts = [
        (0, 125),
        (25, 120),
        (-12, 110),
        (-34, 104),
        (15, 118),
        (-5, 138),
        (-30, 96),
        (-44, 100),
    ];
    for (x, z) in starts {
        let mut w = unwatched();
        w.advance(idle());
        w.advance(idle());
        let spot = put_on_the_ground(&mut w, x, z);
        {
            let m = w.monsters[0].as_mut().unwrap();
            m.pos = spot;
            m.health = m.sp().health() / 5;
            brackenmaw::go_home(m);
        }
        let mut got = None;
        for f in 0..4000u32 {
            w.advance(idle());
            if brackenmaw::resting(&hunter(&w)) {
                got = Some(f);
                break;
            }
        }
        let m = hunter(&w);
        let (dx, dz) = den();
        println!(
            "from ({x},{z}): resting at the den after {got:?} frames, {:.1} m from it",
            flat_to(&m, dx, dz)
        );
        assert!(got.is_some(), "from ({x},{z}) it never got home");
        assert!(
            flat_to(&m, dx, dz) <= 4.0,
            "from ({x},{z}) it rests off its den"
        );
    }
}

/// **It breaks off, and goes home by the way, leaving a thread, and rests.**
/// Hurt below [`Knob::BreakOff`] it leaves the fight between blows; there is
/// a mark every [`Knob::MarkEvery`] metres from where it left to the den;
/// and it lies there, alive, with its hurt.
#[test]
fn a_hurt_hunter_breaks_off_goes_home_leaving_a_thread_and_rests_alive_at_its_den() {
    let line = brackenmaw::SPECIES.own_raw(Knob::BreakOff as usize);
    let every = met(Fx::from_raw(
        brackenmaw::SPECIES.own_raw(Knob::MarkEvery as usize),
    ));
    // Above the line it fights on.
    let mut w = awake_at(line + 5, 8);
    for _ in 0..200 {
        w.advance(idle());
    }
    assert!(
        !brackenmaw::going_home(&hunter(&w)),
        "it broke off at {}% of its health",
        line + 5
    );
    // Below it, it goes.
    let mut w = awake_at(line - 5, 8);
    let left_at = {
        let mut at = None;
        for _ in 0..200 {
            w.advance(idle());
            if brackenmaw::going_home(&hunter(&w)) {
                at = Some(hunter(&w).pos);
                break;
            }
        }
        at.expect("it broke off")
    };
    // A blow on the way does not turn it: it goes on, hurt the more.
    w.monsters[0].as_mut().unwrap().health -= 60;
    for _ in 0..30 {
        w.advance(idle());
        assert!(
            brackenmaw::going_home(&hunter(&w)),
            "a blow on the way home turned it to fight"
        );
    }
    let hurt = hunter(&w).health;
    let (mut seen_home, mut frames) = (false, 0u32);
    while !brackenmaw::resting(&hunter(&w)) && frames < 4000 {
        w.advance(idle());
        seen_home |= brackenmaw::going_home(&hunter(&w));
        frames += 1;
    }
    assert!(
        seen_home && brackenmaw::resting(&hunter(&w)),
        "{frames} frames and not home"
    );
    let m = hunter(&w);
    let (dx, dz) = den();
    println!(
        "broke off at ({:.0},{:.0}) with {hurt} health, rests at the den after {frames} frames, {:.1} m from it",
        met(left_at.x),
        met(left_at.z),
        flat_to(&m, dx, dz)
    );
    assert!(flat_to(&m, dx, dz) <= 4.0);
    assert!(
        m.alive() && m.health == hurt,
        "resting, alive, as hurt as it was"
    );
    assert_eq!(brackenmaw::take_phase(&m), TakePhase::Rest);
    // The thread: marks from where it left to the den, a few metres apart.
    let marks = marks_of(&w);
    let left = (met(left_at.x) * 100.0, met(left_at.z) * 100.0);
    println!(
        "the thread: {} marks, {} blood and {} drag, first {:.1} m from where it left, last {:.1} m from the den",
        marks.len(),
        marks
            .iter()
            .filter(|m| m.kind == trail::Kind::Blood)
            .count(),
        marks.iter().filter(|m| m.kind == trail::Kind::Drag).count(),
        (marks[0].x as f32 - left.0).hypot(marks[0].z as f32 - left.1) / 100.0,
        (marks.last().unwrap().x as f32 - dx as f32 * 100.0)
            .hypot(marks.last().unwrap().z as f32 - dz as f32 * 100.0)
            / 100.0
    );
    assert!(marks.len() >= 8, "only {} marks", marks.len());
    assert!(marks.iter().any(|m| m.kind == trail::Kind::Blood));
    assert!(marks.iter().any(|m| m.kind == trail::Kind::Drag));
    assert!(
        (marks[0].x as f32 - left.0).hypot(marks[0].z as f32 - left.1) / 100.0 <= every + 1.0,
        "the thread does not begin where it left"
    );
    for pair in marks.windows(2) {
        let gap = ((pair[1].x - pair[0].x) as f32).hypot((pair[1].z - pair[0].z) as f32) / 100.0;
        assert!(
            gap >= every * 0.5 && gap <= every * 2.0,
            "marks {gap:.1} m apart (every {every:.1})"
        );
    }
    let last = marks.last().unwrap();
    assert!(
        ((last.x as f32 / 100.0) - dx as f32).hypot((last.z as f32 / 100.0) - dz as f32)
            <= 2.0 * every + 3.0,
        "the thread stops short of the den"
    );
    // It lies there: nothing wakes it that is far, for a long while.
    for _ in 0..1200 {
        w.advance(idle());
    }
    assert!(brackenmaw::resting(&hunter(&w)), "it did not stay");
    assert_eq!(hunter(&w).health, hurt);
}

/// **Found, it fights again** -- and does not break off a second time: it
/// has nowhere left to go. A fighter far from it does not wake it.
#[test]
fn found_at_its_den_it_fights_again_and_does_not_flee_twice() {
    let mut w = awake_at(20, 8);
    let mut frames = 0;
    while !brackenmaw::resting(&hunter(&w)) && frames < 4000 {
        w.advance(idle());
        frames += 1;
    }
    assert!(brackenmaw::resting(&hunter(&w)));
    let (dx, dz) = den();
    let wake = met(Fx::from_raw(
        brackenmaw::SPECIES.own_raw(Knob::RestWake as usize),
    ));
    // A fighter outside its notice, the other side of the bank.
    let far = put_on_the_ground(&mut w, dx + (wake as i32) + 12, dz);
    w.players[0].pos = far;
    for _ in 0..300 {
        w.advance(idle());
    }
    assert!(
        brackenmaw::resting(&hunter(&w)),
        "woken from {} m",
        wake + 12.0
    );
    // One that comes to it.
    let near = put_on_the_ground(&mut w, dx + (wake as i32) - 4, dz);
    w.players[0].pos = near;
    let mut woke = None;
    for f in 0..300u32 {
        w.advance(idle());
        if !brackenmaw::at_its_loop(&hunter(&w)) {
            woke = Some(f);
            break;
        }
    }
    println!("found at {} m: awake after {woke:?} frames", wake - 4.0);
    assert!(woke.is_some(), "found, it did not stir");
    // Awake and hurt to a fifth, and it fights: it does not go home again.
    let mut struck = false;
    for _ in 0..900 {
        w.advance(idle());
        let m = hunter(&w);
        assert!(!brackenmaw::going_home(&m), "it ran a second time");
        struck |= matches!(m.doing, sim::monster::Doing::Startup { .. });
    }
    assert!(struck, "found, it did not fight");
}

/// **Hurt, and it has lost the fighter**: nobody near for
/// [`Knob::LostFrames`], and it goes home; unhurt, it does not.
#[test]
fn hurt_and_with_nobody_near_it_goes_home_unhurt_it_does_not() {
    let lost = brackenmaw::SPECIES.own_raw(Knob::LostFrames as usize) as u32;
    // Hurt to half, a fighter near: no break. Then the fighter is gone.
    let mut w = awake_at(60, 8);
    let h = hunter(&w).pos;
    let far = put_on_the_ground(&mut w, met(h.x) as i32 - 80, met(h.z) as i32);
    w.players[0].pos = far;
    let mut went = None;
    for f in 0..lost + 300 {
        w.advance(idle());
        if brackenmaw::going_home(&hunter(&w)) {
            went = Some(f);
            break;
        }
    }
    let went = went.expect("it lost the fighter and did not go home");
    println!("lost the fighter: went home after {went} frames (LostFrames {lost})");
    assert!(went + 10 >= lost && went <= lost + 120);
    // The same, unhurt: it stays where it is, awake.
    let mut w = awake_at(100, 8);
    let h = hunter(&w).pos;
    let far = put_on_the_ground(&mut w, met(h.x) as i32 - 80, met(h.z) as i32);
    w.players[0].pos = far;
    for _ in 0..lost + 300 {
        w.advance(idle());
        assert!(!brackenmaw::going_home(&hunter(&w)), "unhurt it went home");
    }
}

/// **One that only gave a chase up has its fight left**: struck on the way
/// home at nine tenths of its health, it turns on whoever is there and swings;
/// beaten down to its break-off, or struck by nobody near, it goes on limping.
/// A tester caught one at 91% and killed it from there in fifty blows with no
/// answer (2026-12-23).
#[test]
fn struck_on_its_way_home_with_its_fight_left_it_turns() {
    // (health %, how far the fighter is) -> does it turn?
    for (percent, near, turns) in [(90, 4, true), (30, 4, false), (90, 90, false)] {
        let mut w = awake_at(90, 8);
        let m = w.monsters[0].as_mut().unwrap();
        m.health = m.sp().health() * percent / 100;
        brackenmaw::go_home(m);
        let h = hunter(&w).pos;
        let spot = put_on_the_ground(&mut w, met(h.x) as i32 - near, met(h.z) as i32);
        w.players[0].pos = spot;
        w.advance(idle());
        assert!(brackenmaw::going_home(&hunter(&w)), "near alone turned it");
        w.monsters[0].as_mut().unwrap().health -= 100;
        let mut swung = false;
        for _ in 0..300 {
            w.advance(idle());
            swung |= matches!(hunter(&w).doing, sim::monster::Doing::Startup { .. });
        }
        assert_eq!(swung, turns, "at {percent}% with a fighter {near} m off");
    }
}

/// **A dead hunter leaves no thread**: killed on its way home, with marks on
/// the ground, the ring is cleared on the next frame.
#[test]
fn a_hunter_that_dies_on_its_way_home_takes_its_thread_with_it() {
    let mut w = awake_at(20, 8);
    let mut frames = 0;
    while marks_of(&w).len() < 4 && frames < 4000 {
        w.advance(idle());
        frames += 1;
    }
    assert!(marks_of(&w).len() >= 4, "it never laid a thread");
    assert!(brackenmaw::going_home(&hunter(&w)));
    w.monsters[0].as_mut().unwrap().health = 0;
    w.advance(idle());
    assert!(!hunter(&w).alive(), "it is dead");
    assert!(
        marks_of(&w).is_empty() && w.trail.is_blank(),
        "{} marks outlived the hunter",
        marks_of(&w).len()
    );
}

/// **The thread moves with the world**: a change of frame shifts every mark
/// by the same, and nothing else changes in it.
#[test]
fn a_change_of_frame_moves_the_thread_with_it() {
    let mut w = awake_at(20, 8);
    let mut frames = 0;
    while !brackenmaw::resting(&hunter(&w)) && frames < 4000 {
        w.advance(idle());
        frames += 1;
    }
    let before = marks_of(&w);
    assert!(before.len() >= 8);
    let d = V3::new(Fx::from_int(-96), Fx::ZERO, Fx::from_int(48));
    w.shift(d);
    let after = marks_of(&w);
    assert_eq!(before.len(), after.len());
    for (b, a) in before.iter().zip(after.iter()) {
        assert_eq!(
            (a.x - b.x, a.z - b.z),
            (-9600, 4800),
            "a mark did not move with the world"
        );
        assert_eq!((a.kind, a.yaw, a.size), (b.kind, b.yaw, b.size));
    }
}

/// **Nothing about it allocates, and the snapshot stays under its cap**: a
/// frame of the way home and of the rest, and the size of the world.
#[test]
fn the_way_home_and_the_rest_allocate_nothing_and_the_world_stays_under_its_cap() {
    let bytes = std::mem::size_of::<World>();
    println!(
        "World is {bytes} bytes ({} of them the thread); cap {}",
        trail::Trail::BYTES,
        26 * 1024
    );
    assert!(bytes <= 26 * 1024, "World is {bytes} bytes");
    let mut w = awake_at(20, 8);
    // Frames to break off, and then a few to be on the way.
    for _ in 0..40 {
        w.advance(idle());
    }
    let before = ALLOCATIONS.with(Cell::get);
    for _ in 0..1500 {
        w.advance(idle());
    }
    let n = ALLOCATIONS.with(Cell::get) - before;
    assert!(
        brackenmaw::going_home(&hunter(&w)) || brackenmaw::resting(&hunter(&w)),
        "{:?}",
        brackenmaw::take_phase(&hunter(&w))
    );
    assert_eq!(n, 0, "{n} allocations in 1500 frames of the way home");
}

// ---------------------------------------------------------------------------
// The kick can fire
// ---------------------------------------------------------------------------

use sim::critter::is;
use sim::species::lakestilts as l;

/// The Underfall's herd with nobody hunting it, settled.
fn the_herd() -> World {
    let mut w = unwatched();
    w.monsters[0] = None;
    for _ in 0..120 {
        w.advance(idle());
    }
    w
}

fn kicking(w: &World) -> Vec<usize> {
    (0..sim::critter::MAX_CRITTERS)
        .filter(|i| {
            let c = &w.critters[*i];
            c.alive() && c.state == is::STARTUP && c.act == l::KICK
        })
        .collect()
}

fn adults_of(w: &World) -> Vec<usize> {
    (0..sim::critter::MAX_CRITTERS)
        .filter(|i| w.critters[*i].alive() && w.critters[*i].kind == l::ADULT)
        .collect()
}

/// **The herd's kick can fire** (the Look lead's note: `CornerPress` 1.5 m
/// against the herd's own spacing of 2 m, so no adult was ever cornered by
/// the rest of the herd). An adult with another standing behind it, a
/// fighter two metres in front, kicks after its tell and the kick lands on a
/// fighter who stays; an adult on the herd's outer edge, with the lake open
/// behind it, does not.
#[test]
fn an_adult_with_the_herd_at_its_back_kicks_a_fighter_two_metres_in_front_of_it() {
    let press = met(Fx::from_raw(
        l::SPECIES.own_raw(l::Knob::CornerPress as usize),
    ));
    let mut w = the_herd();
    // The closest pair of adults: one with another at its back.
    let adults = adults_of(&w);
    let gap = |a: usize, b: usize| met(w.critters[a].pos.sub(w.critters[b].pos).flat_len());
    let (a, b) = adults
        .iter()
        .flat_map(|a| adults.iter().map(move |b| (*a, *b)))
        .filter(|(a, b)| a != b)
        .min_by(|x, y| gap(x.0, x.1).total_cmp(&gap(y.0, y.1)))
        .unwrap();
    println!(
        "the herd's spacing: closest adults {:.2} m apart; CornerPress {press:.2} m",
        gap(a, b)
    );
    assert!(
        press > gap(a, b),
        "CornerPress {press:.2} m is no more than the herd's own spacing {:.2} m",
        gap(a, b)
    );
    let (pa, pb) = (w.critters[a].pos, w.critters[b].pos);
    let away = V3::new(pa.x.sub(pb.x), Fx::ZERO, pa.z.sub(pb.z)).normalized();
    let from = pa.add(away.scale(Fx::from_int(2)));
    let spot = put_on_the_ground(
        &mut w,
        met(from.x).round() as i32,
        met(from.z).round() as i32,
    );
    let before = w.players[0].health;
    let (mut began, mut landed) = (None, None);
    for f in 0..400u32 {
        w.players[0].pos = spot;
        w.players[0].vel = V3::ZERO;
        w.advance(idle());
        if began.is_none() && kicking(&w).contains(&a) {
            began = Some(f);
        }
        if landed.is_none() && w.players[0].health < before {
            landed = Some(f);
        }
    }
    println!("kick began at frame {began:?}, landed at {landed:?}");
    let began = began.expect("the adult with the herd behind it did not kick");
    let landed = landed.expect("the kick landed on nobody");
    assert!(landed >= began + 16, "a tell of {} frames", landed - began);

    // An adult on the outer edge of the herd, a fighter between it and the
    // herd: the lake is open behind the adult, so nothing corners it.
    let mut w = the_herd();
    let adults = adults_of(&w);
    let middle = adults
        .iter()
        .fold(V3::ZERO, |s, i| s.add(w.critters[*i].pos))
        .scale(Fx::ratio(1, adults.len() as i32));
    let outer = *adults
        .iter()
        .max_by_key(|i| w.critters[**i].pos.sub(middle).flat_len().raw())
        .unwrap();
    let po = w.critters[outer].pos;
    let out = V3::new(po.x.sub(middle.x), Fx::ZERO, po.z.sub(middle.z)).normalized();
    let from = po.sub(out.scale(Fx::from_int(2)));
    let spot = put_on_the_ground(
        &mut w,
        met(from.x).round() as i32,
        met(from.z).round() as i32,
    );
    for _ in 0..200 {
        w.players[0].pos = spot;
        w.players[0].vel = V3::ZERO;
        w.advance(idle());
        assert!(
            !kicking(&w).contains(&outer),
            "an adult with the open lake behind it kicked"
        );
    }
}
