//! **The cart's irons** (`crate::irons`): fired, held, pulled by, cut.

use sim::Class;
use sim::arena::ArenaId;
use sim::breed::quarry;
use sim::cart::{FarEnd, IronState};
use sim::cart_shape as shape;
use sim::fixed::Fx;
use sim::input::{CrewWord, Input, Travel};
use sim::math::{V3, atan2_turns, wide_flat_len, wide_len};
use sim::state::World;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

#[path = "clock/frame_clock.rs"]
mod frame_clock;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

/// The system allocator, counting this thread's trips to it.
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

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

fn metres(v: i32) -> Fx {
    Fx::from_int(v)
}

fn open_up(w: &mut World) {
    w.cart.opening = true;
    w.cart.open = sim::tuning::cart_open_frames() as u16;
}

fn stand(w: &mut World, seat: usize, local: V3) {
    let at = w.cart.at(local);
    let p = &mut w.players[seat];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
}

/// Where the one at engine `k` stands: behind it, on the deck.
fn at_engine(w: &mut World, seat: usize, k: usize) {
    let e = shape::ENGINES[k];
    stand(w, seat, V3::new(e.x.sub(cm(160)), e.y, e.z));
}

/// An open cart on a flat floor, heading along `x`, player one at engine one.
fn on_the_flat() -> World {
    let mut w = World::versus_in([Class::Champion; 8], ArenaId::LAB);
    w.seats = 3;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    for (i, p) in w.players.iter_mut().enumerate() {
        p.pos = V3::new(metres(120), Fx::ZERO, metres(i as i32 * 3));
        p.vel = V3::ZERO;
    }
    w.put_cart(V3::new(metres(200), Fx::ZERO, Fx::ZERO), Fx::ZERO);
    open_up(&mut w);
    at_engine(&mut w, 0, 0);
    w.advance([Input::default(); 2]);
    w
}

/// Looking with the crosshair on `at`.
fn look(w: &World, seat: usize, at: V3) -> Input {
    let p = &w.players[seat];
    let d = at.sub(p.pos);
    let yaw = (atan2_turns(d.z, d.x).raw() as u32 & 0xFFFF) as u16;
    let pitch = sim::aim::look_onto_closely(p.pos, yaw, p.aloft, p.clear, at);
    Input::looking_at(0, yaw, pitch)
}

fn say(w: &mut World, seat: usize, word: CrewWord, look: Input) {
    let mut wire = [Input::default(); 8];
    wire[seat] = look.travelling(Travel::crew(word));
    w.advance(wire);
}

fn idle(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance([Input::default(); 2]);
    }
}

/// Fire engine `k` with seat `k`'s crosshair on `at`, and wait for it.
fn fire(w: &mut World, k: usize, at: V3) -> IronState {
    let aimed = look(w, k, at);
    let word = [CrewWord::FireOne, CrewWord::FireTwo][k];
    say(w, k, word, aimed);
    assert_ne!(w.cart.irons[k].state, IronState::Loose, "did not fire");
    for _ in 0..90 {
        if w.cart.irons[k].state != IronState::Flying {
            break;
        }
        let mut wire = [Input::default(); 8];
        wire[k] = aimed;
        w.advance(wire);
    }
    w.cart.irons[k].state
}

#[test]
fn only_from_the_engine_of_an_open_cart() {
    let mut w = on_the_flat();
    let ahead = V3::new(metres(230), Fx::ZERO, Fx::ZERO);
    w.cart.open = 0;
    w.cart.opening = false;
    let l = look(&w, 0, ahead);
    say(&mut w, 0, CrewWord::FireOne, l);
    assert_eq!(w.cart.irons[0].state, IronState::Loose, "fired shut");
    open_up(&mut w);
    stand(&mut w, 0, V3::new(metres(-4), shape::DECK, Fx::ZERO));
    let l = look(&w, 0, ahead);
    say(&mut w, 0, CrewWord::FireOne, l);
    assert_eq!(w.cart.irons[0].state, IronState::Loose, "fired from afar");
    at_engine(&mut w, 0, 0);
    assert_eq!(fire(&mut w, 0, ahead), IronState::Fast);
}

#[test]
fn it_holds_in_the_ground_and_the_engine_follows_the_crosshair() {
    let mut w = on_the_flat();
    for (x, z) in [(230, 0), (222, 18), (225, -14)] {
        let at = V3::new(metres(x), Fx::ZERO, metres(z));
        w.advance([look(&w, 0, at), Input::default()]);
        let way = w.cart.engine_way(0);
        let want = at.sub(w.cart.at(shape::PIVOTS[0])).normalized();
        assert!(way.dot(want).raw() > cm(99).raw(), "{way:?} not {want:?}");
    }
    let at = V3::new(metres(225), Fx::ZERO, metres(-8));
    assert_eq!(fire(&mut w, 0, at), IronState::Fast);
    let iron = w.cart.irons[0];
    assert_eq!(iron.far, FarEnd::Ground);
    assert!(
        wide_len(iron.at.sub(at)).raw() < metres(1).raw(),
        "{:?}",
        iron.at
    );
}

/// The quarry up and looming, the cart thirty metres short of it.
fn at_the_quarry(strip: bool) -> World {
    let mut w = World::quarry_hunt([Class::Champion; 3], 30, 1);
    let root = w.bred.live[0].pos();
    w.players[1].pos = V3::new(metres(300), Fx::ZERO, root.z);
    w.players[1].health = 0;
    // Wait for it to be up, the one player far enough off.
    for _ in 0..1200 {
        w.players[0].health = 10_000;
        w.advance([Input::default(); 2]);
        if quarry::Tail::of(&w.bred.live[0]).doing() == quarry::Doing::Loom {
            break;
        }
    }
    assert_eq!(
        quarry::Tail::of(&w.bred.live[0]).doing(),
        quarry::Doing::Loom
    );
    let cart_at = V3::new(root.x, root.y, root.z.sub(metres(30)));
    w.put_cart(cart_at, Fx::ratio(1, 4));
    open_up(&mut w);
    at_engine(&mut w, 0, 0);
    if strip {
        for n in 0..quarry::PLATES {
            w.strip_quarry(n);
        }
    }
    w.players[0].health = 10_000;
    w.advance([Input::default(); 2]);
    w
}

#[test]
fn it_holds_in_a_socket_and_follows_it() {
    let mut w = at_the_quarry(true);
    let socket = quarry::socket(&w.bred.live[0], 2).expect("stripped");
    let health = w.bred.live[0].health;
    assert_eq!(fire(&mut w, 0, socket), IronState::Fast);
    let iron = w.cart.irons[0];
    assert_eq!(iron.far, FarEnd::Bred);
    assert!(w.bred.live[0].health < health, "it struck for nothing");
    let n = iron.part as usize;
    let first = iron.at;
    let mut moved = Fx::ZERO;
    for _ in 0..240 {
        w.players[0].health = 10_000;
        at_engine(&mut w, 0, 0);
        w.advance([Input::default(); 2]);
        let iron = w.cart.irons[0];
        assert!(matches!(iron.state, IronState::Fast | IronState::Taut));
        assert_eq!(Some(iron.at), quarry::socket(&w.bred.live[0], n));
        moved = moved.max(wide_len(iron.at.sub(first)));
    }
    assert!(moved.raw() > metres(1).raw(), "it did not move: {moved:?}");
    let told = w.cart_pull();
    assert!(told.irons[0].whole && !told.irons[1].whole);
}

#[test]
fn a_whole_plate_turns_it_away() {
    let mut w = at_the_quarry(false);
    let p = quarry::pieces(&w.bred.live[0])[2];
    let health = w.bred.live[0].health;
    assert_eq!(fire(&mut w, 0, p.at), IronState::Cut);
    assert_eq!(w.bred.live[0].health, health);
}

#[test]
fn it_knocks_a_fighter_and_holds_in_none() {
    let mut w = on_the_flat();
    let at = V3::new(metres(218), Fx::ZERO, Fx::ZERO);
    w.players[1].pos = at;
    let health = w.players[1].health;
    let chest = V3::new(at.x, cm(100), at.z);
    // Look past him at the ground, along the line from the muzzle.
    assert_eq!(fire(&mut w, 0, chest), IronState::Cut);
    assert!(w.players[1].health < health);
}

/// An open cart with irons fast in the ground ahead, `n` of them.
fn anchored(n: usize) -> World {
    let mut w = on_the_flat();
    for k in 0..n {
        at_engine(&mut w, k, k);
        w.advance([Input::default(); 2]);
        let at = V3::new(metres(228), Fx::ZERO, metres(k as i32 * 4 - 2));
        assert_eq!(fire(&mut w, k, at), IronState::Fast);
    }
    w
}

/// Frames from the first line going taut to 19.5 m/s, the far ends running
/// straight ahead at 20.
fn to_twenty(w: &mut World) -> u32 {
    w.tow_irons(V3::new(metres(20), Fx::ZERO, Fx::ZERO));
    let mut taut = None;
    for f in 0..1500 {
        idle(w, 1);
        if taut.is_none() && w.cart.irons[0].state == IronState::Taut {
            taut = Some(f);
        }
        if wide_flat_len(w.cart.vel).raw() >= cm(1950).raw() {
            return f - taut.expect("never taut");
        }
    }
    panic!("never made it: {:?}", w.cart.vel);
}

#[test]
fn from_rest_to_twenty_in_about_1_8_seconds() {
    let mut w = anchored(2);
    let two = to_twenty(&mut w);
    println!("two lines: {two} frames to 19.5 m/s");
    assert!((90..=126).contains(&two), "{two}");
    // And it follows: at speed, the lines a settled length.
    idle(&mut w, 300);
    let told = w.cart_pull();
    assert!(told.speed.sub(metres(20)).abs().raw() < metres(1).raw());
    for k in 0..2 {
        let long = wide_flat_len(w.cart.irons[k].at.sub(w.cart.at(shape::PIVOTS[k])));
        assert!(long.sub(w.cart.irons[k].paid).abs().raw() < metres(3).raw());
    }
}

/// One iron tows the open cart, well behind whatever runs with it.
#[test]
fn one_line_tows_it_at_a_slower_pace() {
    for run in [17, 21] {
        let mut w = anchored(1);
        w.tow_irons(V3::new(metres(run), Fx::ZERO, Fx::ZERO));
        let mut taut = 0;
        while w.cart.irons[0].state != IronState::Taut {
            idle(&mut w, 1);
            taut += 1;
            assert!(taut < 300, "never taut");
        }
        idle(&mut w, 180);
        let at_three = wide_flat_len(w.cart.vel);
        idle(&mut w, 180);
        let at_six = wide_flat_len(w.cart.vel);
        println!("one line, tail at {run}: {at_three:?} at 3 s, {at_six:?} at 6 s");
        for v in [at_three, at_six] {
            assert!(
                v.raw() > metres(6).raw() && v.raw() < metres(9).raw(),
                "{v:?}"
            );
        }
    }
}

/// The drum gives line under strain up to all it has, and there holds: the
/// line never breaks, and the cart is hauled after it.
#[test]
fn a_line_at_its_end_holds() {
    let mut w = anchored(1);
    w.tow_irons(V3::new(metres(20), Fx::ZERO, Fx::ZERO));
    let end = sim::tuning::cart_line_end();
    let mut was = Fx::ZERO;
    for _ in 0..1500 {
        idle(&mut w, 1);
        let iron = w.cart.irons[0];
        assert!(iron.paid.raw() <= end.raw());
        assert!(matches!(iron.state, IronState::Fast | IronState::Taut));
        was = iron.paid;
    }
    assert_eq!(was, end);
    let v = wide_flat_len(w.cart.vel);
    assert!(v.sub(metres(20)).abs().raw() < metres(1).raw(), "{v:?}");
}

#[test]
fn the_drum_winds_slack_back_in() {
    let mut w = anchored(1);
    w.cart.irons[0].paid = metres(60);
    idle(&mut w, 60);
    let paid = w.cart.irons[0].paid;
    let want = metres(60).sub(sim::tuning::cart_line_reel());
    assert!(paid.sub(want).abs().raw() < cm(20).raw(), "{paid:?}");
    idle(&mut w, 900);
    // To the slack it is left, past the far end; never under what a line
    // pays out to.
    let long = wide_flat_len(w.cart.irons[0].at.sub(w.cart.at(shape::PIVOTS[0])));
    let least = long
        .add(sim::tuning::cart_line_loose())
        .max(sim::tuning::cart_line_out());
    assert!(w.cart.irons[0].paid.sub(least).abs().raw() < cm(20).raw());
}

#[test]
fn two_lines_pull_apart_and_the_cart_takes_the_sum() {
    let mut w = anchored(2);
    // Both ends run, one each way off the line ahead.
    w.cart.irons[0].vel = V3::new(metres(10), Fx::ZERO, metres(-8));
    w.cart.irons[1].vel = V3::new(metres(10), Fx::ZERO, metres(8));
    for _ in 0..600 {
        idle(&mut w, 1);
        let told = w.cart_pull();
        if told.irons.iter().all(|i| i.taut) {
            let [a, b] = told.irons;
            assert!(a.pull.z.raw() < 0 && b.pull.z.raw() > 0, "{a:?} {b:?}");
            assert_eq!(a.pull, w.cart.line_pull(0));
            assert!(w.cart.vel.z.abs().raw() < metres(2).raw());
            return;
        }
    }
    panic!("never both taut");
}

#[test]
fn it_stops_from_six_in_about_two_seconds() {
    let mut w = on_the_flat();
    w.cart.open = 0;
    w.cart.opening = false;
    w.cart.vel = V3::new(metres(6), Fx::ZERO, Fx::ZERO);
    let mut frames = 0;
    while w.cart.vel != V3::ZERO {
        idle(&mut w, 1);
        frames += 1;
        assert!(frames < 600);
    }
    assert!((105..=135).contains(&frames), "{frames}");
}

#[test]
fn a_dragged_cart_turns_to_face_the_pull() {
    let mut w = anchored(2);
    w.tow_irons(V3::new(metres(8), Fx::ZERO, metres(16)));
    idle(&mut w, 420);
    let way = atan2_turns(w.cart.vel.z, w.cart.vel.x);
    let off = sim::math::wrap_turns(way.sub(w.cart.heading)).abs();
    assert!(off.raw() < Fx::ratio(20, 360).raw(), "{off:?}");
    assert!(w.cart.heading.raw() > Fx::ratio(30, 360).raw());
}

#[test]
fn a_cut_line_is_gone_and_the_engine_loaded_again() {
    let mut w = anchored(1);
    w.tow_irons(V3::new(metres(20), Fx::ZERO, Fx::ZERO));
    idle(&mut w, 200);
    at_engine(&mut w, 0, 0);
    say(&mut w, 0, CrewWord::CutOne, Input::default());
    assert_eq!(w.cart.irons[0].state, IronState::Cut);
    assert!(!w.cart_pull().irons[0].whole);
    let speed = wide_flat_len(w.cart.vel);
    idle(&mut w, 30);
    assert!(wide_flat_len(w.cart.vel).raw() < speed.raw());
    idle(&mut w, sim::tuning::cart_load_frames() as u32);
    assert_eq!(w.cart.irons[0].state, IronState::Loose);
    at_engine(&mut w, 0, 0);
    w.advance([Input::default(); 2]);
    let at = w.cart.at(V3::new(metres(30), Fx::ZERO, Fx::ZERO));
    let at = V3::new(at.x, Fx::ZERO, at.z);
    assert_eq!(fire(&mut w, 0, at), IronState::Fast);
}

#[test]
fn the_bear_only_shears_the_line_under_its_foreleg() {
    for side in [0, 1] {
        for miss in [false, true] {
            let mut w = anchored(2);
            let at = shape::PIVOTS[side];
            stand(&mut w, 1, V3::new(metres(-5), shape::DECK, cm(-90)));
            stand(&mut w, 0, V3::new(cm(-130), shape::DECK, at.z));
            let aim = Input::looking_at(0, if miss { 32768 } else { 0 }, 0);
            w.advance([aim.travelling(Travel::ABILITY), Input::default()]);
            for _ in 0..120 {
                if w.effects
                    .iter()
                    .flatten()
                    .any(|e| e.kind == sim::effects::EffectKind::Bear && e.bear_strikes())
                {
                    break;
                }
                assert!(w.cart.irons.iter().all(|i| i.state != IronState::Cut));
                w.advance([aim, Input::default()]);
            }
            assert!(
                w.effects
                    .iter()
                    .flatten()
                    .any(|e| e.kind == sim::effects::EffectKind::Bear && e.bear_strikes())
            );
            assert_eq!(
                w.cart.irons[side].state == IronState::Cut,
                !miss,
                "side {side} miss {miss}"
            );
            assert_ne!(w.cart.irons[1 - side].state, IronState::Cut);
            assert_eq!(w.cart.sheared, if miss { 0 } else { 1 << side });
            if !miss {
                idle(&mut w, sim::tuning::cart_load_frames() as u32);
                assert_eq!(w.cart.irons[side].state, IronState::Loose);
                assert_eq!(w.cart.sheared, 0);
            }
        }
    }
}

#[test]
fn the_snap_throws_the_loose_and_never_the_lashed() {
    let mut w = anchored(2);
    stand(&mut w, 1, V3::new(metres(-5), shape::DECK, metres(1)));
    stand(&mut w, 2, V3::new(metres(-4), shape::DECK, metres(-1)));
    say(&mut w, 2, CrewWord::Lash, Input::default());
    assert!(w.cart.lashed & 4 != 0);
    w.tow_irons(V3::new(metres(20), Fx::ZERO, Fx::ZERO));
    let mut thrown = false;
    for f in 0..600 {
        idle(&mut w, 1);
        thrown |= !w.cart.under_foot(&w.players[1]) && w.players[1].grounded;
        let l = w.cart.local(w.players[2].pos);
        let (x, z) = shape::LASH[2];
        let off = wide_len(l.sub(V3::new(x, shape::DECK, z)));
        assert!(off.raw() < cm(5).raw(), "frame {f}: {l:?}");
    }
    assert!(thrown, "nobody loose was thrown off");
}

/// Swung or slid sideways, it stops at a wall as it does nose first.
#[test]
fn it_does_not_go_sideways_through_a_wall() {
    let mut w = on_the_flat();
    // A tall face of the lab to slide into, from the side that looks at it.
    let ground = w.terrain();
    let solids = &w.arena.get().solids;
    let wall = solids
        .iter()
        .filter(|s| s.max.y.raw() > metres(3).raw() && s.max.z.sub(s.min.z).raw() > metres(2).raw())
        .find(|s| {
            let z = s.min.z;
            let x = sim::math::midpoint(s.min.x, s.max.x);
            (3..14).all(|d| {
                (-9..=9).all(|a| {
                    let p = V3::new(x.add(metres(a)), metres(20), z.sub(metres(d)));
                    ground.floor_below(p).abs().raw() < cm(20).raw()
                })
            })
        })
        .expect("a wall with room before it");
    let x = sim::math::midpoint(wall.min.x, wall.max.x);
    let face = wall.min.z;
    w.put_cart(V3::new(x, Fx::ZERO, face.sub(metres(8))), Fx::ZERO);
    open_up(&mut w);
    w.cart.open = 0;
    w.cart.opening = false;
    for _ in 0..240 {
        w.cart.vel = V3::new(Fx::ZERO, Fx::ZERO, metres(12));
        idle(&mut w, 1);
    }
    let edge = w.cart.pos.z.add(shape::DECK_HALF_WIDE);
    println!("stopped {:?} short of {face:?}", face.sub(edge));
    assert!(
        edge.raw() <= face.add(cm(30)).raw(),
        "through: {edge:?} {face:?}"
    );
    assert!(edge.raw() > face.sub(metres(2)).raw(), "stopped far off");
}

/// A frame of a drag, from a save, played twice; no allocation; what it costs.
#[test]
fn a_rollback_in_mid_pull_agrees_and_a_frame_allocates_nothing() {
    let mut w = anchored(2);
    stand(&mut w, 2, V3::new(metres(-3), shape::DECK, metres(1)));
    w.tow_irons(V3::new(metres(18), Fx::ZERO, metres(6)));
    idle(&mut w, 90);
    assert!(w.cart.irons[0].state == IronState::Taut);
    let save = w.clone();
    let wire = |f: u32| {
        let mut wire = [Input::default(); 8];
        wire[0] = Input::aimed(if f % 50 < 9 { Input::SPACE } else { 0 }, (f * 41) as u16);
        if f == 40 {
            wire[0] = wire[0].travelling(Travel::crew(CrewWord::CutOne));
        }
        wire
    };
    let run = |w: &mut World| -> Vec<u64> {
        (0..300)
            .map(|f| {
                w.advance(wire(f));
                w.checksum()
            })
            .collect()
    };
    let first = run(&mut w);
    let mut again = save.clone();
    assert_eq!(run(&mut again), first);

    let time = |from: &World| {
        let mut best = u128::MAX;
        for _ in 0..20 {
            let mut w = from.clone();
            let before = ALLOCATIONS.with(Cell::get);
            let start = frame_clock::now();
            for f in 0..300 {
                w.advance(wire(f));
            }
            best = best.min(start.elapsed_ns() / 300);
            assert_eq!(ALLOCATIONS.with(Cell::get), before, "allocated");
        }
        best
    };
    let mut bare = save.clone();
    bare.cart = Default::default();
    println!(
        "a frame: {} ns without a cart, {} ns dragged by two lines",
        time(&bare),
        time(&save)
    );
}
