//! **The Brackenmaw** (species 16, `docs/world/creatures/brackenmaw.md`): it is
//! registered; it lives on the Underfall's lake shore, in its den and on its
//! loop, and wakes when somebody is near; every move has a tell of at least
//! sixteen frames; it turns fast to its right and slowly to its left; its neck
//! plate breaks and the Snap shortens; a frame of a fight allocates nothing;
//! two runs agree.

use sim::arena::ArenaId;
use sim::monster::Doing;
use sim::replay::Start;
use sim::species::SpeciesId;
use sim::species::brackenmaw::{self, SNAP};
use sim::state::MAX_PLAYERS;
use sim::underfall;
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

fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

fn underfall() -> World {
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
    // The herd as a pack in the world, with no Meadow, so the hunter has its
    // herd to keep near whatever the distance (`underfall::stock_whole`).
    w.meadow = sim::meadow::Link::OFF;
    sim::underfall::stock_whole(&mut w);
    w
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn metres(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn stand_at(w: &mut World, x: i32, z: i32) {
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    let y = w.terrain().floor_below(V3::new(x, Fx::from_int(130), z));
    w.players[0].pos = V3::new(x, y, z);
}

#[test]
fn it_is_registered_as_species_sixteen() {
    let sp = sim::species::lookup(SpeciesId(16)).expect("species 16 is registered");
    assert_eq!(sp.name, "Brackenmaw");
    assert_eq!(sp.id, SpeciesId::BRACKENMAW);
    assert!(sp.has_body());
    // Withered left foreleg and one breakable neck plate: two breakables.
    assert_eq!(sp.breakables().count(), 2);
    assert!(sp.part_named("plate, neck").is_some());
    assert!(sp.part_named("left flank").is_some());
}

#[test]
fn every_tell_is_at_least_sixteen_frames() {
    let sp = SpeciesId::BRACKENMAW.get();
    assert!(sp.moves.len() >= 6, "a first pass of its moves");
    for (i, decl) in sp.moves.iter().enumerate() {
        let a = sp.attack(i as u8);
        assert!(
            a.startup >= 16,
            "{} has a tell of {} frames",
            decl.name,
            a.startup
        );
        assert!(a.damage > 0, "{} hurts", decl.name);
    }
}

/// Right-handed: every volume sits on its right but the two that cover its
/// left, which sit on it.
#[test]
fn it_strikes_from_its_right_but_for_the_two_that_cover_its_left() {
    let sp = SpeciesId::BRACKENMAW.get();
    for (i, decl) in sp.moves.iter().enumerate() {
        let a = sp.attack(i as u8);
        if decl.lobbed {
            continue;
        }
        let covers = matches!(i as u8, brackenmaw::FLANK_SNAP | brackenmaw::HAUNCH_SWING);
        if covers {
            assert!(a.hit_z.raw() < 0, "{} covers its left", decl.name);
        } else {
            assert!(a.hit_z.raw() >= 0, "{} is from its right", decl.name);
        }
    }
}

#[test]
fn it_stands_on_the_underfall_out_on_the_shore_already_stalking() {
    let mut w = underfall();
    let m = w.monsters[0].expect("the Brackenmaw is on the shore");
    assert_eq!(m.species, SpeciesId::BRACKENMAW);
    assert!(w.pack.is_some(), "and the herd is still there");
    // Its first take is already under way: `Knob::FirstOut` from the herd's
    // home, on the line to its den.
    let (hx, hz) = underfall::HERD_HOME;
    let (dx, dz) = underfall::DEN;
    let out = metres(Fx::from_raw(
        SpeciesId::BRACKENMAW
            .get()
            .own_raw(brackenmaw::Knob::FirstOut as usize),
    ));
    assert!(out > 0.0, "a first stalk begun out on the shore");
    let den = (dx as f64).hypot(dz as f64);
    let want = (
        hx as f64 + dx as f64 / den * out,
        hz as f64 + dz as f64 / den * out,
    );
    assert!((metres(m.pos.x) - want.0).abs() < 0.5, "{:?}", m.pos);
    assert!((metres(m.pos.z) - want.1).abs() < 0.5, "{:?}", m.pos);
    let floor = w
        .terrain()
        .floor_below(V3::new(m.pos.x, Fx::from_int(130), m.pos.z));
    assert!(
        (metres(m.pos.y) - metres(floor)).abs() < 0.2,
        "on the ground"
    );
    // The stalk is on by the second frame.
    w.advance(idle());
    w.advance(idle());
    assert_eq!(
        brackenmaw::looks(&w.monsters[0].unwrap()),
        Some("stalking low")
    );
}

#[test]
fn it_works_its_loop_and_keeps_to_the_shore_with_nobody_near() {
    let mut w = underfall();
    let (hx, hz) = underfall::HERD_HOME;
    let start = w.monsters[0].unwrap().pos;
    let mut farthest = 0.0f64;
    let mut home = false;
    // Its first take waits for a witness (`Knob::WitnessRange`): this test is
    // about the loop, so the take is seen, as by somebody far off the wake
    // range; what happens when nobody sees it is `tests/take.rs`.
    w.advance(idle());
    w.advance(idle());
    brackenmaw::note_witness(w.monsters[0].as_mut().expect("the hunter"));
    for f in 0..6000 {
        w.advance(idle());
        let m = w.monsters[0].expect("not given up");
        assert!(m.alive());
        assert!(
            brackenmaw::at_its_loop(&m),
            "frame {f}: asleep to the world"
        );
        if f % 20 == 19 {
            let off = (metres(m.pos.x) - hx as f64).hypot(metres(m.pos.z) - hz as f64);
            assert!(off < 80.0, "frame {f}: {off:.1} m from the herd's home");
            let floor = w
                .terrain()
                .floor_below(V3::new(m.pos.x, Fx::from_int(130), m.pos.z));
            // Its loop is dry ground. Its first take wades out
            // to the herd, which stands in the shallows, and it wades home
            // from its feed: once it is back up the bank, it keeps to it.
            let looping = brackenmaw::looks(&m).is_none();
            if looping && metres(floor) > 0.0 {
                home = true;
            }
            if home && looping {
                assert!(metres(floor) > -0.2, "frame {f}: in the water");
            }
            farthest = farthest.max(metres(m.pos.sub(start).flat_len()));
        }
    }
    assert!(home, "it came home from its first take");
    assert!(farthest > 10.0, "it walked its loop ({farthest:.1} m out)");
}

#[test]
fn a_fighter_near_wakes_it() {
    let mut w = underfall();
    // It is out on the shore, mid-stalk: stand off it from where it is.
    let at = w.monsters[0].unwrap().pos;
    let (x, z) = (at.x.to_int(), at.z.to_int());
    stand_at(&mut w, x, z - 30);
    for _ in 0..30 {
        w.advance(idle());
    }
    assert!(brackenmaw::at_its_loop(&w.monsters[0].unwrap()), "30 m off");
    let at = w.monsters[0].unwrap().pos;
    stand_at(&mut w, at.x.to_int(), at.z.to_int() - 8);
    for _ in 0..30 {
        w.advance(idle());
    }
    assert!(!brackenmaw::at_its_loop(&w.monsters[0].unwrap()), "8 m off");
}

/// A hunt of its own (the harness's world): the Brackenmaw and a fighter.
fn hunt() -> World {
    World::hunt_of([Class::Champion, Class::Champion], SpeciesId::BRACKENMAW)
}

fn steer_to(w: &World, who: usize) -> Input {
    let me = w.players[who];
    let m = w.monsters[0].unwrap();
    let to = m.pos.sub(me.pos);
    let yaw = sim::math::atan2_turns(to.z, to.x);
    let aim = (yaw.sub(me.carry_yaw).raw() as u32 & 0xFFFF) as u16;
    let mut bits = Input::W;
    if to.flat_len().raw() < Fx::from_int(3).raw() {
        bits |= Input::LEFT;
    }
    Input::looking_at(bits, aim, 0)
}

fn fight_for(frames: u32) -> World {
    let mut w = hunt();
    for _ in 0..frames {
        let mut inputs = [Input::default(); MAX_PLAYERS];
        inputs[0] = steer_to(&w, 0);
        w.advance(inputs);
    }
    w
}

#[test]
fn it_fights_and_a_frame_of_it_allocates_nothing() {
    let mut w = hunt();
    for _ in 0..200 {
        let mut inputs = [Input::default(); MAX_PLAYERS];
        inputs[0] = steer_to(&w, 0);
        w.advance(inputs);
    }
    let mut attacked = false;
    let n = allocations_during(|| {
        for _ in 0..900 {
            let mut inputs = [Input::default(); MAX_PLAYERS];
            inputs[0] = steer_to(&w, 0);
            w.advance(inputs);
            attacked |= w.monsters[0].is_some_and(|m| m.doing.attacking().is_some());
        }
    });
    assert!(attacked, "it threw something in fifteen seconds");
    assert_eq!(n, 0, "a fight allocated {n} times");
}

#[test]
fn two_runs_agree() {
    let a = fight_for(900);
    let b = fight_for(900);
    assert_eq!(a.checksum(), b.checksum());
    let c = fight_for(901);
    assert_ne!(a.checksum(), c.checksum());
}

#[test]
fn the_shore_is_deterministic_too() {
    let run = || {
        let mut w = underfall();
        for _ in 0..1500 {
            w.advance(idle());
        }
        w.checksum()
    };
    assert_eq!(run(), run());
}

#[test]
fn the_neck_plate_breaks_and_the_snap_shortens() {
    let mut w = hunt();
    let plate = SpeciesId::BRACKENMAW
        .get()
        .part_named("plate, neck")
        .unwrap();
    let sp = SpeciesId::BRACKENMAW.get();
    let radius = sp.fight.radius.expect("a radius hook");
    let m = w.monsters[0].as_mut().unwrap();
    let whole = radius(m, SNAP, Fx::from_int(2));
    assert_eq!(whole, Fx::from_int(2));
    assert!(!brackenmaw::plate_broken(m));
    let before = m.health;
    for _ in 0..400 {
        m.take_hit(plate, 100);
        if brackenmaw::plate_broken(m) {
            break;
        }
    }
    assert!(brackenmaw::plate_broken(m), "the plate went");
    assert!(m.health < before, "it was hurt on the way");
    assert!(
        !matches!(m.doing, Doing::Stumble { .. }),
        "a plate is not a leg"
    );
    let cut = radius(m, SNAP, Fx::from_int(2));
    assert!(cut.raw() < whole.raw(), "the Snap reaches less");
    // The other moves are what they were.
    assert_eq!(radius(m, brackenmaw::RAKE, Fx::from_int(2)), whole);
}

/// The fastest it turns, in turns a second, bringing a target 90 degrees off
/// its nose round to it, its grace still holding off its blows.
fn fastest_turn(to_the_right: bool) -> Fx {
    let mut w = hunt();
    let at = w.monsters[0].unwrap().pos;
    let yaw = w.monsters[0].unwrap().yaw;
    let side = if to_the_right {
        yaw.add(sim::math::QUARTER_TURN)
    } else {
        yaw.sub(sim::math::QUARTER_TURN)
    };
    let off = V3::from_turns(side).scale(Fx::from_int(12));
    let spot = V3::new(at.x.add(off.x), at.y, at.z.add(off.z));
    w.players[0].pos = spot;
    w.players[1].pos = spot;
    let mut fastest = Fx::ZERO;
    for _ in 0..36 {
        w.advance(idle());
        fastest = fastest.max(w.monsters[0].unwrap().yaw_rate.abs());
    }
    fastest
}

/// The withered left foreleg, as the shared turn rule reads a broken one: it
/// turns fast toward its right and slowly toward its left.
#[test]
fn it_turns_fast_to_its_right_and_slowly_to_its_left() {
    let right = fastest_turn(true);
    let left = fastest_turn(false);
    assert!(
        left.raw() * 2 < right.raw(),
        "{} turns a second to its right, {} to its left",
        right.raw() as f64 / 65536.0,
        left.raw() as f64 / 65536.0
    );
}

/// What a frame costs at the shore with the herd and the Brackenmaw both
/// there (best of five runs of 600 frames), and that the snapshot is still
/// under its cap. Printed with
/// `cargo test --release -p sim --test brackenmaw -- --nocapture cost`.
#[test]
fn cost_at_the_shore_and_the_size_of_the_world() {
    let bytes = std::mem::size_of::<World>();
    assert!(bytes <= 26 * 1024, "World is {bytes} bytes");
    let mut best = std::time::Duration::MAX;
    for _ in 0..5 {
        let mut w = underfall();
        let (hx, hz) = underfall::HERD_HOME;
        let (dx, dz) = underfall::DEN;
        stand_at(&mut w, hx + dx, hz + dz - 60);
        let start = std::time::Instant::now();
        for _ in 0..600 {
            w.advance(idle());
        }
        best = best.min(start.elapsed());
    }
    println!(
        "World is {bytes} bytes of {}; advance on the shore, herd + Brackenmaw: {:.1} us",
        26 * 1024,
        best.as_secs_f64() * 1e6 / 600.0
    );
}

/// **Its pounce comes down at its mark on open ground**, not as far on as ten
/// frames at its speed carry it: on the shore, with no wall near to cut it
/// short, it flew over her and stood open five metres past her
/// (`docs/world/creatures/shore-hunt.md`, 2026-12-23).
#[test]
fn its_pounce_does_not_fly_past_its_mark_on_the_open_shore() {
    use sim::monster::Doing;
    use sim::species::brackenmaw::POUNCE;
    let mut w = sim::World::arrive(
        [sim::Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[1].health = 0;
    let ground = w.terrain();
    let on = |x: i32, z: i32| {
        let (x, z) = (sim::Fx::from_int(x), sim::Fx::from_int(z));
        sim::V3::new(x, ground.relief_at(sim::atlas::lower_land(x, z)), z)
    };
    let me = on(-6, 260);
    let m = w.monsters[0].as_mut().expect("the maw");
    m.health -= 1;
    m.pursuit.cool = 36_000;
    let (mut landed, mut furthest) = (0, sim::Fx::ZERO);
    let mut leapt: Option<sim::V3> = None;
    for frame in 0..6000 {
        // Sent back out every ten seconds, to come at her again: it leaps
        // from seven metres or so, and rakes from nearer.
        if frame % 600 == 0 {
            let m = w.monsters[0].as_mut().expect("the maw");
            m.pos = on(-6 + frame / 600 - 5, 244);
            m.doing = Doing::Prowl;
            leapt = None;
        }
        w.players[0].health = 1000;
        w.players[0].pos = me;
        w.players[0].vel = sim::V3::ZERO;
        w.advance([sim::Input::default(); 2]);
        let m = w.monsters[0].expect("alive");
        match (m.doing, leapt) {
            (Doing::Active { kind: POUNCE, .. }, None) => leapt = Some(m.pos),
            // Come to rest: where its middle is against the mark.
            (Doing::Recovery { kind: POUNCE, left }, Some(from)) if left < 30 => {
                let (went, to_mark) = (m.pos.sub(from), m.aimed_at().sub(from));
                let along = sim::V3::from_turns(m.yaw);
                let past = went.dot(along).sub(to_mark.dot(along));
                assert!(past.raw() <= 0, "{past:?} past its mark");
                furthest = furthest.max(went.flat_len());
                landed += 1;
                leapt = None;
            }
            _ => {}
        }
    }
    assert!(landed >= 3, "{landed} pounces");
    // And it does still leap.
    assert!(furthest > sim::Fx::from_int(1), "{furthest:?} at most");
}

/// **One flinch, then a blow of its own.** Struck over its flinch threshold
/// every fourteen frames -- quicker than a flinch and a windup together -- it
/// was flinched out of every windup for as long as the fighter went on
/// (2026-12-23). It flinches once, and comes on through the rest until a blow
/// of its own is out.
#[test]
fn a_fighter_who_never_stops_swinging_is_answered() {
    let mut w = World::hunt_of([Class::Champion; MAX_PLAYERS], SpeciesId::BRACKENMAW);
    let part = (0..w.monsters[0].unwrap().sp().parts.len())
        .find(|&i| !w.monsters[0].unwrap().sp().is_weak_point(i))
        .expect("a hard part");
    let (mut flinches, mut out, mut since) = (0, 0, 0);
    for n in 0..1800 {
        let m = w.monsters[0].as_mut().unwrap();
        let was = m.doing;
        // The flinch alone is asked about: it neither dies nor strains.
        (m.health, m.strain, m.poise) = (m.sp().health(), 0, 0);
        let ahead = V3::from_turns(m.yaw).scale(Fx::from_int(3));
        let at = m.pos.add(ahead);
        if n % 14 == 0 {
            m.take_hit(part, 200);
            m.breaks = m.breaks.map(|_| 100_000);
        }
        let struck = m.doing;
        if matches!(struck, Doing::Flinch { .. }) && !matches!(was, Doing::Flinch { .. }) {
            flinches += 1;
            since += 1;
            assert!(since <= 1, "flinched {since} times with no blow of its own");
        }
        w.players[0].health = 1000;
        w.players[0].pos = at;
        w.advance([Input::default(); 2]);
        let now = w.monsters[0].unwrap().doing;
        if matches!(now, Doing::Active { .. }) && !matches!(struck, Doing::Active { .. }) {
            out += 1;
            since = 0;
        }
    }
    println!("{flinches} flinches, {out} blows of its own in thirty seconds");
    assert!(flinches > 3 && out > 6, "{flinches} flinches, {out} blows");
}

/// **A topple is earned from when it is up**: what lands on a soft place
/// while it lies there counts nothing toward the next one.
#[test]
fn blows_while_it_is_down_do_not_put_it_down_again() {
    let mut w = World::hunt_of([Class::Champion; MAX_PLAYERS], SpeciesId::BRACKENMAW);
    let m = w.monsters[0].as_mut().unwrap();
    let soft = (0..m.sp().parts.len())
        .find(|&i| m.sp().is_weak_point(i))
        .expect("a soft place");
    m.poise = m.sp().poise_max();
    m.take_hit(soft, 20);
    assert!(matches!(m.doing, Doing::Toppled { .. }), "{:?}", m.doing);
    for _ in 0..10 {
        m.take_hit(soft, 100);
    }
    assert_eq!(m.poise, 0);
}

/// **It shows what it has lost**: each stage of its health is entered once, by
/// a blow that staggers it, and said once; and hurt, it stands lower.
#[test]
fn each_stage_it_is_worn_down_staggers_it_once_and_shows() {
    use sim::species::brackenmaw::{Worn, said, worn};
    let mut w = World::hunt_of([Class::Champion; MAX_PLAYERS], SpeciesId::BRACKENMAW);
    let m = w.monsters[0].as_mut().unwrap();
    m.breaks = m.breaks.map(|_| 100_000);
    let part = (0..m.sp().parts.len())
        .find(|&i| !m.sp().is_weak_point(i))
        .expect("a hard part");
    let (mut lines, mut stages, mut backs) = (Vec::new(), Vec::new(), Vec::new());
    while m.health > 200 {
        m.doing = Doing::Prowl;
        (m.strain, m.poise) = (0, 0);
        let was = *m;
        m.take_hit(part, 60);
        if worn(m) != worn(&was) {
            assert!(matches!(m.doing, Doing::Stumble { .. }), "{:?}", m.doing);
            stages.push(worn(m));
        } else {
            assert!(!matches!(m.doing, Doing::Stumble { .. }));
        }
        lines.extend(said(&was, m));
        // The same creature at rest, as each stage has it.
        if backs.len() < worn(m) as usize + 1 {
            let mut still = *m;
            still.doing = Doing::Prowl;
            (still.speed, still.beat) = (Fx::ZERO, 0);
            backs.push(still.pose().hips.y);
        }
    }
    assert_eq!(stages, [Worn::Hurt, Worn::Badly, Worn::Beaten]);
    assert_eq!(lines.len(), 3, "{lines:?}");
    println!("{lines:?}, hips at {backs:?}");
    assert!(backs.windows(2).all(|h| h[1] < h[0]), "{backs:?}");
}
