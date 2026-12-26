//! **Fighting while swimming** (`tuning::water_fight`, on since 2026-12-22).
//! What it is turned off is `tests/water_off.rs`.
//!
//! With it on a swimmer throws her clicks and abilities, lands them on
//! another body in the water, dodges, stays on the swim's line, is never left
//! in a move that cannot end, gets out at a bank, and allocates nothing.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sim::arena::ArenaId;
use sim::class::{ALL_CLASSES, MOVERS};
use sim::state::Action;
use sim::{Class, Fx, Input, V3, World, tuning, valley, water};

struct Counting;
thread_local!(static ALLOCS: Cell<u64> = const { Cell::new(0) });
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Counting = Counting;

fn on() {
    assert!(tuning::water_fight(), "on as built");
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// The yaw toward +z, the way the tests face.
fn north() -> u16 {
    sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16
}

/// Where the lake is over a head (`tests/water.rs`).
const DEEP: (f32, f32) = (0.0, 420.0);

/// Both fighters swimming, settled: the second `apart` metres north of the
/// first.
fn swimmers(class: Class, apart: f32) -> World {
    let mut w = World::arrive(
        [class, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    for (i, p) in w.players.iter_mut().enumerate() {
        let z = DEEP.1 + apart * i as f32;
        p.pos = V3::new(fx(DEEP.0), fx(-1.3), fx(z));
        p.vel = V3::ZERO;
        p.grounded = false;
    }
    for _ in 0..60 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    assert!(water::afloat(&w.players[0], &w.terrain()));
    w
}

/// `buttons`, looking at the second fighter's chest.
fn at_them(w: &World, buttons: u32) -> Input {
    let (me, them) = (&w.players[0], &w.players[1]);
    let chest = V3::new(them.pos.x, them.pos.y.add(fx(1.2)), them.pos.z);
    let d = chest.sub(me.pos);
    let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
    let pitch = sim::aim::look_onto(me.pos, yaw, me.aloft, me.clear, chest);
    Input::looking_at(buttons as _, yaw, pitch)
}

/// The presses a player has: a name, the buttons, and how long they are held.
fn presses() -> Vec<(&'static str, u32, u32)> {
    let k = |b| b as u32;
    let (l, m, r) = (k(Input::LEFT), k(Input::MIDDLE), k(Input::RIGHT));
    let space = k(Input::SPACE);
    vec![
        ("LMB", l, 1),
        ("LMB held", l, 90),
        ("MMB", m, 1),
        ("MMB held", m, 90),
        ("RMB", r, 1),
        ("RMB held", r, 90),
        ("Q", k(Input::SPECIAL), 1),
        ("E", k(Input::MECHANIC), 1),
        ("F", k(Input::KEY_F), 1),
        ("R", k(Input::KEY_R), 1),
        ("side B", k(Input::SIDE_B), 1),
        ("space+LMB", space | l, 1),
        ("space+MMB", space | m, 1),
        ("space+RMB", space | r, 1),
    ]
}

/// The line a swimmer's feet are held on at `at`.
fn line(w: &World, at: V3) -> f32 {
    let wet = water::wet(&w.terrain(), at).expect("water");
    f(water::swim_line(&wet))
}

/// Press it, then let the fighter be for `after` frames, checking every frame
/// that she is on the line and not standing. Returns what she began, how many
/// frames until she was free again, and the health the other lost.
fn press(w: &mut World, class: Class, buttons: u32, hold: u32) -> (Vec<&'static str>, u32, i32) {
    let health = w.players[1].health;
    let mut began: Vec<&'static str> = Vec::new();
    let mut free_at = 0;
    for frame in 0..600u32 {
        let keys = if frame < hold { buttons } else { 0 };
        let input = at_them(w, keys);
        w.advance([input, Input::new(0)]);
        let p = &w.players[0];
        if let Some(kind) = p.action.attack_kind() {
            let name = sim::moves::get(class, kind).name;
            if !began.contains(&name) {
                began.push(name);
            }
        }
        if matches!(p.action, Action::Dodge { .. }) && !began.contains(&"dodge") {
            began.push("dodge");
        }
        if !p.action.actionable() {
            free_at = frame + 1;
        }
        let off = f(p.pos.y) - line(w, p.pos);
        assert!(
            off.abs() < 0.12,
            "{class:?}: {off} off the line at frame {frame}, {:?} after {began:?}",
            p.action
        );
        assert!(!p.grounded, "{class:?}: standing on the lake");
    }
    (began, free_at, health - w.players[1].health)
}

#[test]
fn every_press_in_the_water_ends_and_stays_on_the_line() {
    on();
    for class in ALL_CLASSES {
        let mut threw = 0;
        for (name, buttons, hold) in presses() {
            let mut w = swimmers(class, 3.0);
            let (began, free_at, hurt) = press(&mut w, class, buttons, hold);
            eprintln!("| {class:?} | {name} | {began:?} | free after {free_at}f | {hurt} |");
            assert!(free_at < 400, "{class:?} {name}: stuck, {began:?}");
            threw += began.len();
        }
        assert!(threw > 2, "{class:?} threw {threw} things");
    }
}

/// A bred creature that swims (row 4 of the table), woken at home and held
/// over a head `apart` metres north of a settled swimmer.
fn with_a_creature(class: Class, apart: f32) -> (World, usize, V3) {
    let mut w = World::bred_hunt([class; 2], SWIMMING_KIND, 16);
    w.players[1].health = 0;
    for _ in 0..30 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let slot = w.bred.slot_of(SWIMMING_KIND).expect("woken");
    let at = V3::new(fx(DEEP.0), fx(-1.0), fx(DEEP.1 + apart));
    let p = &mut w.players[0];
    p.pos = V3::new(fx(DEEP.0), fx(-1.3), fx(DEEP.1));
    p.vel = V3::ZERO;
    p.grounded = false;
    (w, slot, at)
}

const SWIMMING_KIND: usize = 4;

/// The creature held where it is put, one press at it: what it lost.
fn hurt_it(class: Class, apart: f32, buttons: u32, hold: u32) -> i16 {
    let (mut w, slot, at) = with_a_creature(class, apart);
    let health = w.bred.live[slot].health;
    for frame in 0..180u32 {
        let l = &mut w.bred.live[slot];
        (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
        w.players[0].health = 1000;
        let me = w.players[0];
        let d = at.sub(me.pos);
        let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let pitch = sim::aim::look_onto(me.pos, yaw, me.aloft, me.clear, at);
        let keys = if frame >= 30 && frame < 30 + hold {
            buttons
        } else {
            0
        };
        w.advance([Input::looking_at(keys as _, yaw, pitch), Input::new(0)]);
    }
    health
        - w.bred.live[w
            .bred
            .slot_of(SWIMMING_KIND)
            .expect("it has gone to rest: nothing is being measured")]
        .health
}

/// The two new left clicks land.
#[test]
fn the_left_click_over_deep_water_lands() {
    on();
    for class in [Class::ShadowReaver, Class::Elementalist] {
        let best = [2.0, 3.0, 4.5, 8.0]
            .into_iter()
            .map(|apart| hurt_it(class, apart, Input::LEFT as u32, 1))
            .max()
            .unwrap_or(0);
        eprintln!("{class:?}: left click took {best}");
        assert!(best > 0, "{class:?}");
    }
}

/// Each swimmer's presses against that creature; the most any one of them
/// took off it.
#[test]
fn each_swimmer_lands_a_blow_on_a_body_in_the_water() {
    on();
    for class in MOVERS {
        let mut best = (0, "");
        for apart in [2.0, 3.0, 4.5, 8.0] {
            for (name, buttons, hold) in presses() {
                let hurt = hurt_it(class, apart, buttons, hold);
                if hurt > best.0 {
                    best = (hurt, name);
                }
            }
        }
        eprintln!("{class:?}: {} with {}", best.0, best.1);
        assert!(best.0 > 0, "{class:?} hurt nothing from the water");
    }
}

#[test]
fn a_swimmer_dodges_a_short_burst_along_the_surface() {
    on();
    for class in MOVERS {
        let mut w = swimmers(class, 30.0);
        let from = w.players[0].pos;
        let y = f(from.y);
        let mut dodged = false;
        for frame in 0..tuning::dodge_frames() + 1 {
            let keys = if frame == 0 {
                Input::SHIFT | Input::D
            } else {
                Input::D
            };
            w.advance([Input::looking_at(keys, north(), 0), Input::new(0)]);
            dodged |= matches!(w.players[0].action, Action::Dodge { .. });
            assert!((f(w.players[0].pos.y) - y).abs() < 0.05);
        }
        let gone = f(w.players[0].pos.sub(from).flat_len());
        eprintln!("{class:?}: dodged {gone:.2} m");
        assert!(dodged, "{class:?} did not dodge");
        assert!(gone > 0.3, "{class:?} went {gone}");
    }
}

/// A long mash of everything, then a swim for the shore.
#[test]
fn after_fighting_she_gets_out_at_a_bank_and_the_same_after_a_rollback() {
    on();
    for class in MOVERS {
        let mut w = swimmers(class, 3.0);
        let mut copy = None;
        let mut script = Vec::new();
        let all = presses();
        for frame in 0..1200u32 {
            let (_, buttons, hold) = all[(frame as usize / 40) % all.len()];
            let keys = if frame % 40 < hold.min(30) {
                buttons
            } else {
                Input::W as u32
            };
            script.push(at_them(&w, keys));
            if frame == 600 {
                copy = Some(w.clone());
            }
            w.advance([script[frame as usize], Input::new(0)]);
        }
        let mut again: World = copy.expect("copied halfway");
        for input in &script[600..] {
            again.advance([*input, Input::new(0)]);
        }
        assert_eq!(w.state_checksum(), again.state_checksum(), "{class:?}");
        // To the bar's dry ground, as `tests/water.rs` swims there.
        let mut out = false;
        for _ in 0..5000u32 {
            let p = w.players[0].pos;
            let d = V3::new(fx(0.0).sub(p.x), Fx::ZERO, fx(500.0).sub(p.z));
            let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
            w.advance([Input::looking_at(Input::W, yaw, 0), Input::new(0)]);
            let t = w.terrain();
            let p = &w.players[0];
            let deep = t
                .water_depth_at(sim::atlas::lower_land(p.pos.x, p.pos.z))
                .map_or(0.0, f);
            if deep == 0.0 && p.grounded {
                out = true;
                break;
            }
        }
        assert!(out, "{class:?}: still in at {:?}", w.players[0].pos);
    }
}

#[test]
fn a_swimmer_fighting_allocates_nothing() {
    on();
    for class in MOVERS {
        let mut w = swimmers(class, 3.0);
        let all = presses();
        // Once round to warm whatever is built the first time.
        for counted in [false, true] {
            let before = ALLOCS.with(Cell::get);
            for frame in 0..600u32 {
                let (_, buttons, hold) = all[(frame as usize / 40) % all.len()];
                let keys = if frame % 40 < hold.min(30) {
                    buttons
                } else {
                    0
                };
                let input = at_them(&w, keys);
                w.advance([input, Input::new(0)]);
            }
            if counted {
                assert_eq!(ALLOCS.with(Cell::get) - before, 0, "{class:?}");
            }
        }
    }
}

/// A move that was waiting for a floor, fallen into deep water, is called
/// off rather than held for ever.
#[test]
fn a_plunge_into_deep_water_ends() {
    on();
    for (class, button) in [
        (Class::ShadowReaver, Input::LEFT),
        (Class::Elementalist, Input::LEFT),
    ] {
        let mut w = swimmers(class, 30.0);
        let p = &mut w.players[0];
        p.pos.y = fx(8.0);
        p.fall_over = fx(8.0);
        let mut started = false;
        for frame in 0..300u32 {
            let keys = if frame == 2 { button } else { 0 };
            w.advance([Input::looking_at(keys, north(), -8000), Input::new(0)]);
            started |= w.players[0].action.attack_kind().is_some();
        }
        assert!(started, "{class:?} threw nothing falling");
        assert!(w.players[0].action.actionable(), "{class:?} is stuck");
    }
}

/// **Left click over deep water**, for the two whose own wants a floor: the
/// Reaver's ground slash with its step along the surface, the Elementalist's
/// Air bolt. Held, it comes again.
#[test]
fn a_left_click_that_wants_a_floor_is_answered_over_deep_water() {
    on();
    for (class, wanted, steps) in [
        (Class::ShadowReaver, sim::moves::reaver::REAVE, true),
        (
            Class::Elementalist,
            sim::moves::elementalist::AIR_BOLT,
            false,
        ),
    ] {
        for hold in [1u32, 120] {
            let mut w = swimmers(class, 30.0);
            let y = f(w.players[0].pos.y);
            let from = w.players[0].pos;
            let swim = f(tuning::move_speed().mul(tuning::water_swim_speed()));
            let (mut thrown, mut was_free) = (0, true);
            for frame in 0..180u32 {
                let keys = if frame < hold { Input::LEFT } else { 0 };
                let before = w.players[0].pos;
                w.advance([Input::looking_at(keys, north(), 0), Input::new(0)]);
                let p = &w.players[0];
                let kind = p.action.attack_kind();
                if let Some(kind) = kind {
                    assert_eq!(kind, wanted, "{class:?}");
                    thrown += u32::from(was_free);
                }
                was_free = kind.is_none();
                assert!((f(p.pos.y) - y).abs() < 0.05, "{class:?}: left the line");
                let speed = f(p.pos.sub(before).flat_len()) * 60.0;
                assert!(speed < swim + 0.05, "{class:?}: moved at {speed}");
            }
            let gone = f(w.players[0].pos.sub(from).flat_len());
            eprintln!("{class:?}: held {hold}, thrown {thrown}, went {gone:.2} m");
            assert!(thrown >= 1, "{class:?} threw nothing");
            assert!(hold == 1 || thrown > 1, "{class:?}: held, threw once");
            assert_eq!(gone > 0.1, steps, "{class:?} went {gone}");
        }
    }
}

/// **A stone she is holding churning does not wait for her in the lake**: the
/// left button still down as she goes over her head lets it erupt, and the
/// click is the Air bolt.
#[test]
fn a_held_raise_carried_into_deep_water_is_let_go() {
    on();
    let mut w = swimmers(Class::Elementalist, 30.0);
    w.players[0].charging_stone = 0;
    for _ in 0..90 {
        w.advance([Input::looking_at(Input::LEFT, north(), 0), Input::new(0)]);
        let p = &w.players[0];
        assert!(
            p.action
                .attack_kind()
                .is_none_or(|k| k == sim::moves::elementalist::AIR_BOLT),
            "{:?}",
            p.action
        );
    }
    assert_ne!(w.players[0].charging_stone, 0);
}

/// Ten seconds of one button pressed as often as a hand can: how many times
/// each move began. `space` jumps again whenever it can as well.
fn thrown_in_ten_seconds(
    class: Class,
    button: u32,
    wet: bool,
    space: bool,
) -> Vec<(&'static str, u32)> {
    let mut w = if wet {
        swimmers(class, 6.0)
    } else {
        let mut w = World::arrive(
            [class, Class::Champion],
            valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        for (i, p) in w.players.iter_mut().enumerate() {
            p.pos = V3::new(fx(0.0), fx(0.0), fx(250.0 + 6.0 * i as f32));
            p.vel = V3::ZERO;
            p.grounded = true;
        }
        for _ in 0..60 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        w
    };
    let mut out: Vec<(&'static str, u32)> = Vec::new();
    let mut before = None;
    for frame in 0..600u32 {
        w.players[0].health = 750;
        let mut keys = if frame % 4 < 2 { button } else { 0 };
        if space && frame % 8 < 6 {
            keys |= Input::SPACE as u32;
        }
        let input = at_them(&w, keys);
        w.advance([input, Input::new(0)]);
        let p = &w.players[0];
        let now = p.action.attack_kind();
        if let Some(kind) = now
            && (before != now
                || matches!(p.action, Action::Startup { left, .. } if left == sim::moves::get(class, kind).startup)
                || matches!(p.action, Action::Channel { held: 0, .. }))
        {
            let name = sim::moves::get(class, kind).name;
            match out.iter_mut().find(|e| e.0 == name) {
                Some(e) => e.1 += 1,
                None => out.push((name, 1)),
            }
        }
        before = now;
    }
    out
}

/// **Water gives nobody more than dry land does** (2026-12-22): for every
/// class and every button, no more moves begin in ten seconds over deep water
/// than the same button gives on land, standing or jumping, whichever gives
/// more. One exception, the owner's: the Elementalist's left click is the Air
/// bolt there, held to what her Bolt on `Q` gives on land.
#[test]
fn ten_seconds_in_deep_water_throws_no_more_than_on_land() {
    on();
    let total = |v: &[(&'static str, u32)]| v.iter().map(|e| e.1).sum::<u32>();
    for class in ALL_CLASSES {
        let q = thrown_in_ten_seconds(class, Input::SPECIAL as u32, false, false);
        for (name, b, hold) in presses() {
            if hold > 1 || b & Input::SPACE as u32 != 0 {
                continue;
            }
            let wet = thrown_in_ten_seconds(class, b, true, false);
            let stand = thrown_in_ten_seconds(class, b, false, false);
            let jump = thrown_in_ten_seconds(class, b, false, true);
            eprintln!("{class:?} {name}: water {wet:?} | stand {stand:?} | jumping {jump:?}");
            let mut land = total(&stand).max(total(&jump));
            if class == Class::Elementalist && b == Input::LEFT as u32 {
                land = land.max(total(&q));
            }
            assert!(
                total(&wet) <= land,
                "{class:?} {name}: {wet:?} in the water, {land} on land"
            );
        }
    }
}
