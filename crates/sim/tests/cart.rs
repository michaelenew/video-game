//! **The cart** (`crate::cart`): stood on, hauled, turned, carried on.

use sim::Class;
use sim::arena::ArenaId;
use sim::cart::Cart;
use sim::cart_shape as shape;
use sim::fixed::Fx;
use sim::input::{CrewWord, Input, Travel};
use sim::math::{V3, wide_flat_len};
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

/// A world on a flat floor with a cart at `deg` degrees, clear of both.
fn with_cart(deg: i32) -> World {
    let mut w = World::versus_in([Class::Champion; 8], ArenaId::LAB);
    w.seats = 3;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    let at = V3::new(metres(200), Fx::ZERO, metres(0));
    for (i, p) in w.players.iter_mut().enumerate() {
        p.pos = V3::new(metres(170), Fx::ZERO, metres(i as i32 * 3));
        p.vel = V3::ZERO;
    }
    w.put_cart(at, Fx::ratio(deg, 360));
    w
}

fn stand(w: &mut World, seat: usize, local: V3) {
    let at = w.cart.at(local);
    let p = &mut w.players[seat];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
}

fn run(w: &mut World, frames: u32, a: Input) {
    for _ in 0..frames {
        w.advance([a, Input::default()]);
    }
}

fn near(a: V3, b: V3, tol: Fx) -> bool {
    wide_flat_len(a.sub(b)).raw() <= tol.raw() && a.y.sub(b.y).abs().raw() <= tol.raw()
}

#[test]
fn the_deck_holds_at_every_corner_at_every_heading() {
    for deg in [0, 30, 45, 90, 137, 225, 300] {
        for (x, z) in [
            (62, 22),
            (62, -22),
            (-62, 22),
            (-62, -22),
            (30, 0),
            (-40, 24),
        ] {
            let mut w = with_cart(deg);
            let local = V3::new(Fx::ratio(x, 10), shape::DECK, Fx::ratio(z, 10));
            stand(&mut w, 0, local);
            run(&mut w, 60, Input::default());
            let p = w.players[0];
            assert!(p.grounded, "{deg} deg ({x},{z}): in the air at {:?}", p.pos);
            assert!(
                near(p.pos, w.cart.at(local), cm(5)),
                "{deg} deg ({x},{z}): {:?} not {:?}",
                p.pos,
                w.cart.at(local)
            );
        }
    }
}

#[test]
fn nobody_stands_on_air_past_the_edge() {
    for deg in [0, 30, 45, 90] {
        // Well clear of a body's radius past each side and end.
        for (x, z) in [(71, 0), (-71, 0), (0, 31), (0, -31), (71, 31), (-71, -31)] {
            let mut w = with_cart(deg);
            let local = V3::new(Fx::ratio(x, 10), shape::DECK, Fx::ratio(z, 10));
            stand(&mut w, 0, local);
            run(&mut w, 90, Input::default());
            let y = w.players[0].pos.y;
            assert!(y.raw() < cm(5).raw(), "{deg} deg ({x},{z}): held at {y:?}");
        }
    }
}

/// Walking straight at a side from the ground: stopped there, not on it and
/// not through it.
#[test]
fn every_side_is_a_wall_from_the_ground() {
    for deg in [0, 30, 45, 90] {
        for (x, z, turn) in [
            (90, 0, 180),
            (-90, 0, 0),
            (0, 50, 270),
            (0, -50, 90),
            (20, 50, 270),
        ] {
            let mut w = with_cart(deg);
            let from = V3::new(Fx::ratio(x, 10), Fx::ZERO, Fx::ratio(z, 10));
            stand(&mut w, 0, from);
            let aim = ((deg + turn) % 360) as u32 * 65536 / 360;
            run(&mut w, 90, Input::aimed(Input::W, aim as u16));
            let l = w.cart.local(w.players[0].pos);
            let inside = l.x.abs().raw() < shape::DECK_HALF.raw()
                && l.z.abs().raw() < shape::DECK_HALF_WIDE.raw();
            assert!(!inside, "{deg} deg from ({x},{z}): walked in to {l:?}");
            assert!(
                w.players[0].pos.y.raw() < cm(20).raw(),
                "{deg} deg from ({x},{z}): walked up to {:?}",
                w.players[0].pos.y
            );
        }
    }
}

/// And off every side from the top: down to the floor.
#[test]
fn walking_off_every_side_comes_down() {
    for deg in [0, 30, 45, 90] {
        for (x, z, turn) in [(55, 0, 0), (-55, 0, 180), (20, 15, 90), (20, -15, 270)] {
            let mut w = with_cart(deg);
            stand(
                &mut w,
                0,
                V3::new(Fx::ratio(x, 10), shape::DECK, Fx::ratio(z, 10)),
            );
            let aim = ((deg + turn) % 360) as u32 * 65536 / 360;
            run(&mut w, 90, Input::aimed(Input::W, aim as u16));
            let p = w.players[0];
            assert!(
                p.grounded && p.pos.y.raw() < cm(5).raw(),
                "{deg} deg from ({x},{z}): at {:?}",
                p.pos
            );
        }
    }
}

#[test]
fn a_jump_gets_on() {
    for deg in [0, 45] {
        let mut w = with_cart(deg);
        stand(&mut w, 0, V3::new(Fx::ZERO, Fx::ZERO, Fx::ratio(45, 10)));
        let aim = ((deg + 270) % 360) as u32 * 65536 / 360;
        run(
            &mut w,
            25,
            Input::aimed(Input::W | Input::SPACE, aim as u16),
        );
        run(&mut w, 60, Input::default());
        let p = w.players[0];
        assert!(
            w.cart.under_foot(&p),
            "{deg} deg: at {:?}",
            w.cart.local(p.pos)
        );
    }
}

/// Seat one's word on the frame, then nothing.
fn say(w: &mut World, seat: usize, word: CrewWord) {
    let mut wire = [Input::default(); 8];
    wire[seat] = wire[seat].travelling(Travel::crew(word));
    w.advance(wire);
}

/// Seat two takes up the line from ahead of the nose.
fn take_up(w: &mut World, seat: usize, side: i32) {
    stand(
        w,
        seat,
        shape::NOSE.add(V3::new(
            metres(3),
            Fx::ZERO.sub(shape::NOSE.y),
            metres(side),
        )),
    );
    say(w, seat, CrewWord::Haul);
    assert!(
        w.cart.hauling & (1 << seat) != 0,
        "did not take up the line"
    );
}

#[test]
fn hauled_it_follows_at_a_walk_and_turns_with_a_rider_in_place() {
    for deg in [0, 45] {
        let mut w = with_cart(deg);
        w.seats = 2;
        let on = V3::new(metres(3), shape::DECK, Fx::ratio(1, 4));
        stand(&mut w, 0, on);
        take_up(&mut w, 1, 0);
        // Hauled straight, then round a quarter turn to the right.
        let aim = |d: i32| ((d % 360) as u32 * 65536 / 360) as u16;
        let start = w.cart.pos;
        let mut speed = Fx::ZERO;
        for f in 0..900 {
            let way = deg + (f.max(300) - 300).min(360) / 4;
            w.advance([Input::default(), Input::aimed(Input::W, aim(way))]);
            if f == 299 {
                speed = wide_flat_len(w.cart.vel);
            }
            let p = w.players[0];
            assert!(p.grounded, "{deg}: the rider left the deck on frame {f}");
            let l = w.cart.local(p.pos);
            assert!(
                near(l, on, cm(8)),
                "{deg}: the rider crept to {l:?} by frame {f}"
            );
        }
        println!(
            "{deg} deg: hauled at {} mm/s, went {} m, heading {} degrees",
            speed.mul(metres(1000)).to_int(),
            wide_flat_len(w.cart.pos.sub(start)).to_int(),
            w.cart.heading.mul(metres(360)).to_int()
        );
        assert!(speed.raw() > metres(5).raw() && speed.raw() < cm(680).raw());
        let turned = w.cart.heading.mul(metres(360)).to_int() - deg;
        assert!((70..=100).contains(&turned), "turned {turned}");
        // Let go: it stops.
        say(&mut w, 1, CrewWord::Haul);
        run(&mut w, 150, Input::default());
        assert_eq!(w.cart.vel, V3::ZERO);
    }
}

#[test]
fn two_haulers_pull_more_than_one() {
    let go = |two: bool| {
        let mut w = with_cart(0);
        w.seats = 3;
        take_up(&mut w, 1, 1);
        if two {
            take_up(&mut w, 2, -1);
        }
        for _ in 0..60 {
            w.advance([
                Input::default(),
                Input::aimed(Input::W, 0),
                Input::aimed(Input::W, 0),
            ]);
        }
        wide_flat_len(w.cart.vel)
    };
    assert!(go(true).raw() > go(false).raw());
}

#[test]
fn a_jump_off_a_hauled_cart_keeps_its_speed() {
    let mut w = with_cart(0);
    w.seats = 3;
    stand(&mut w, 0, V3::new(Fx::ZERO, shape::DECK, metres(1)));
    take_up(&mut w, 1, 0);
    for _ in 0..240 {
        w.advance([Input::default(), Input::aimed(Input::W, 0)]);
    }
    let before = w.cart.local(w.players[0].pos);
    for f in 0..90 {
        let a = if f < 20 { Input::SPACE } else { 0 };
        w.advance([Input::new(a), Input::aimed(Input::W, 0)]);
    }
    let after = w.cart.local(w.players[0].pos);
    println!("jumped from {before:?} to {after:?}");
    assert!(w.cart.under_foot(&w.players[0]), "left behind at {after:?}");
}

#[test]
fn it_opens_and_holds_the_lashed() {
    let mut w = with_cart(30);
    w.seats = 3;
    stand(&mut w, 0, V3::new(Fx::ZERO, shape::DECK, Fx::ZERO));
    say(&mut w, 0, CrewWord::Open);
    run(&mut w, 300, Input::default());
    assert_eq!(w.cart.openness(), Fx::ONE);
    say(&mut w, 0, CrewWord::Lash);
    run(&mut w, 30, Input::new(Input::W));
    let (x, z) = shape::LASH[0];
    assert!(near(
        w.players[0].pos,
        w.cart.at(V3::new(x, shape::DECK, z)),
        cm(2)
    ));
    say(&mut w, 0, CrewWord::Lash);
    run(&mut w, 30, Input::new(Input::W));
    assert!(!near(
        w.players[0].pos,
        w.cart.at(V3::new(x, shape::DECK, z)),
        cm(30)
    ));
}

#[test]
fn a_word_from_out_of_reach_does_nothing() {
    let mut w = with_cart(0);
    for word in [CrewWord::Haul, CrewWord::Open, CrewWord::Lash] {
        say(&mut w, 0, word);
    }
    assert_eq!(
        (w.cart.hauling, w.cart.lashed, w.cart.opening),
        (0, 0, false)
    );
}

#[test]
fn a_replay_from_a_save_is_the_same() {
    let mut w = with_cart(20);
    w.seats = 3;
    stand(&mut w, 0, V3::new(metres(2), shape::DECK, Fx::ZERO));
    take_up(&mut w, 1, 1);
    let inputs = |f: u32| {
        [
            Input::aimed(
                if f % 70 < 20 {
                    Input::SPACE | Input::W
                } else {
                    Input::A
                },
                (f * 90) as u16,
            ),
            Input::aimed(Input::W, (f * 37) as u16),
        ]
    };
    for f in 0..100 {
        w.advance(inputs(f));
    }
    let save = w.clone();
    let first: Vec<u64> = (100..300)
        .map(|f| {
            w.advance(inputs(f));
            w.checksum()
        })
        .collect();
    w = save.clone();
    for (k, f) in (100..300).enumerate() {
        w.advance(inputs(f));
        assert_eq!(w.checksum(), first[k], "frame {f}");
    }
}

#[test]
fn a_world_without_one_keeps_nothing_of_it() {
    let w = World::new();
    assert_eq!(w.cart, Cart::default());
}

#[test]
fn a_change_of_frame_moves_it() {
    let mut w = with_cart(10);
    let was = w.cart.pos;
    let d = V3::new(metres(5), metres(1), metres(-3));
    w.shift(d);
    assert_eq!(w.cart.pos, was.add(d));
}

/// The crosshair meets the deck, slope and all.
#[test]
fn a_ray_meets_the_deck() {
    for deg in [0, 45] {
        let mut c = Cart::new(V3::ZERO, Fx::ratio(deg, 360));
        c.pitch = (cm(10).raw() >> 2) as i16;
        for x in [-5, 0, 5] {
            let want = c.at(V3::new(metres(x), shape::DECK, metres(1)));
            let from = V3::new(want.x, metres(20), want.z);
            let down = V3::new(Fx::ZERO, Fx::ONE.neg(), Fx::ZERO);
            let hit = sim::math::ray_hits_solid(from, down, &c.deck(), Fx::ZERO).expect("missed");
            assert!(metres(20).sub(hit).sub(want.y).abs().raw() <= cm(2).raw());
        }
        let past = c.at(V3::new(metres(8), Fx::ZERO, Fx::ZERO));
        let from = V3::new(past.x, metres(20), past.z);
        let down = V3::new(Fx::ZERO, Fx::ONE.neg(), Fx::ZERO);
        assert!(sim::math::ray_hits_solid(from, down, &c.deck(), Fx::ZERO).is_none());
    }
}

/// Hauled over the valley's rolling land, it lies on it, and what is stood on
/// it stays on it.
#[test]
fn it_stays_on_the_land() {
    let mut w = World::hunt_in([Class::Champion; 3], [None; 2], sim::valley::START);
    w.seats = 3;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    // The first stretch of open sloping ground near the town.
    let here = w.players[0].pos;
    let ground = w.terrain();
    let open = |at: V3| {
        let up = V3::new(at.x, metres(1000), at.z);
        let h = ground.floor_below(up);
        (h.sub(ground.relief_at(up)).abs().raw() < cm(5).raw() && ground.downhill(up).is_none())
            .then_some(h)
    };
    let mut found = None;
    'look: for r in 1..60 {
        for k in 0..32 {
            let turn = Fx::ratio(k, 32);
            let fwd = V3::from_turns(turn);
            let from = here.add(fwd.scale(metres(r * 8)));
            let clear = (-12..=48).all(|u| {
                (-6..=6).all(|z| {
                    let side = V3::new(fwd.z.neg(), Fx::ZERO, fwd.x);
                    open(from.add(fwd.scale(metres(u))).add(side.scale(metres(z)))).is_some()
                })
            });
            if !clear {
                continue;
            }
            let ahead = from.add(fwd.scale(metres(36)));
            let rise = ground
                .relief_at(V3::new(ahead.x, metres(1000), ahead.z))
                .sub(ground.relief_at(V3::new(from.x, metres(1000), from.z)));
            if rise.abs().raw() > metres(2).raw() {
                found = Some((from, turn, rise));
                break 'look;
            }
        }
    }
    let (from, turn, rise) = found.expect("no open slope near the town");
    w.put_cart(from, turn);
    let on = V3::new(metres(-3), shape::DECK, metres(1));
    stand(&mut w, 0, on);
    take_up(&mut w, 1, 0);
    let aim = (turn.raw() as u32 & 0xFFFF) as u16;
    let mut worst = Fx::ZERO;
    let mut went = Fx::ZERO;
    for f in 0..300 {
        w.advance([Input::default(), Input::aimed(Input::W, aim)]);
        let p = w.players[0];
        assert!(p.grounded, "the rider left the deck on frame {f}");
        assert!(near(w.cart.local(p.pos), on, cm(10)), "crept on frame {f}");
        let under = w.terrain();
        for (x, z) in [(70, 20), (70, -20), (-70, 20), (-70, -20)] {
            let e = w
                .cart
                .at(V3::new(Fx::ratio(x, 10), Fx::ZERO, Fx::ratio(z, 10)));
            worst = worst.max(e.y.sub(under.relief_at(e)).abs());
        }
        went = wide_flat_len(w.cart.pos.sub(from));
    }
    println!(
        "slope: rise {} cm over 36 m, went {} m, skid ends at most {} cm off the ground",
        rise.mul(metres(100)).to_int(),
        went.to_int(),
        worst.mul(metres(100)).to_int()
    );
    assert!(went.raw() > metres(15).raw());
    assert!(worst.raw() < cm(60).raw());
}

#[test]
fn every_word_crosses_the_wire() {
    for word in CrewWord::ALL {
        assert_eq!(
            Travel::crew(word).destination(),
            Some(sim::input::Destination::Crew(word))
        );
    }
}

/// A frame with a cart under way allocates nothing; what it costs is printed
/// beside the same frame without one.
#[test]
fn a_frame_with_a_cart_allocates_nothing() {
    let time = |cart: bool| {
        let mut w = with_cart(30);
        if cart {
            stand(&mut w, 0, V3::new(metres(2), shape::DECK, Fx::ZERO));
            take_up(&mut w, 1, 0);
        } else {
            w.cart = Cart::default();
        }
        let wire = [
            Input::aimed(Input::A, 0),
            Input::aimed(Input::W, 6000),
            Input::default(),
        ];
        let mut best = u128::MAX;
        for _ in 0..20 {
            let mut run = w.clone();
            let before = ALLOCATIONS.with(Cell::get);
            let start = frame_clock::now();
            for _ in 0..600 {
                run.advance(wire);
            }
            best = best.min(start.elapsed_ns() / 600);
            assert_eq!(ALLOCATIONS.with(Cell::get), before, "allocated");
            if cart {
                assert!(run.cart.vel != V3::ZERO, "stood still");
            }
        }
        best
    };
    println!(
        "a frame: {} ns without a cart, {} ns with one hauled",
        time(false),
        time(true)
    );
}

/// A cart held up in the air is a deck to whoever is on it, and nothing to
/// whoever is under it or beside it below its edge.
#[test]
fn under_a_raised_deck_is_the_ground() {
    for deg in [0, 45] {
        let mut w = with_cart(deg);
        w.cart.pos.y = metres(6);
        let t = w.terrain();
        let mid = w.cart.at(V3::ZERO);
        let low = V3::new(mid.x, Fx::ZERO, mid.z);
        let top = w.cart.at(V3::new(Fx::ZERO, shape::DECK, Fx::ZERO));
        for y in [Fx::ZERO, metres(3), metres(6)] {
            let at = V3::new(mid.x, y, mid.z);
            assert_eq!(t.ground_under(at), Fx::ZERO, "{deg}: from {y:?}");
            assert_eq!(t.floor_below(at), Fx::ZERO);
        }
        assert_eq!(t.ground_under(top), top.y);
        assert_eq!(t.floor_below(top), top.y);
        // Walking through underneath.
        stand(&mut w, 0, V3::new(metres(-9), Fx::ZERO, Fx::ZERO));
        w.players[0].pos.y = Fx::ZERO;
        let start = w.players[0].pos;
        run(
            &mut w,
            120,
            Input::aimed(Input::W, (deg as u32 * 65536 / 360) as u16),
        );
        let p = w.players[0];
        assert_eq!(p.pos.y, Fx::ZERO, "{deg}: lifted");
        assert!(wide_flat_len(p.pos.sub(start)).raw() > metres(10).raw());
        assert!(wide_flat_len(low.sub(p.pos)).raw() < metres(12).raw());
    }
}

/// Stood on, walked up and walked down at the steepest the cart lies.
#[test]
fn a_rider_holds_the_steepest_deck() {
    let most = sim::tuning::cart_steepest();
    for deg in [0, 30, 45, 90] {
        for pitch in [most, most.neg()] {
            // Forward from behind the drums, and back from ahead of them.
            for (x, turn) in [(0, 0), (35, 180)] {
                let mut w = with_cart(deg);
                w.cart.pos.y = metres(6);
                w.cart.pitch = (pitch.raw() >> 2) as i16;
                let on = V3::new(Fx::ratio(x, 10), shape::DECK, Fx::ZERO);
                stand(&mut w, 0, on);
                run(&mut w, 60, Input::default());
                let p = w.players[0];
                assert!(p.grounded, "{deg}: fell standing");
                assert!(near(p.pos, w.cart.at(on), cm(5)), "{deg}: {:?}", p.pos);
                let aim = ((deg + turn) % 360) as u32 * 65536 / 360;
                for f in 0..28 {
                    w.advance([Input::aimed(Input::W, aim as u16), Input::default()]);
                    let p = w.players[0];
                    let l = w.cart.local(p.pos);
                    assert!(p.grounded, "{deg} {turn}: left the deck on frame {f}");
                    assert!(
                        l.y.sub(shape::DECK).abs().raw() < cm(8).raw(),
                        "{deg} {turn}: off the plane at {l:?} on frame {f}"
                    );
                }
                let went = w.cart.local(w.players[0].pos).x.sub(on.x).abs();
                assert!(went.raw() > metres(2).raw(), "{deg}: went {went:?}");
            }
        }
    }
}

#[test]
fn a_turn_moves_bow_and_stern_in_opposite_directions() {
    let mut cart = Cart::new(V3::ZERO, Fx::ZERO);
    cart.vel = V3::new(metres(2), Fx::ZERO, Fx::ZERO);
    let at = |along| V3::new(metres(along), shape::DECK, Fx::ZERO);
    assert_eq!(cart.deck_velocity(at(5)), cart.vel);
    cart.turn = Fx::ratio(1, 4);
    assert_eq!(cart.deck_velocity(at(0)), cart.vel);
    // A quarter turn per second gives a tangential speed of pi m/s at 2 m.
    let bow = cart.deck_velocity(at(2)).sub(cart.vel);
    let stern = cart.deck_velocity(at(-2)).sub(cart.vel);
    assert!(bow.z > cm(313) && bow.z < cm(315));
    assert!(wide_flat_len(bow.add(stern)) < cm(1));
    cart.heading = Fx::ratio(1, 4);
    let rotated = cart.deck_velocity(at(2)).sub(cart.vel);
    assert!(rotated.x < cm(-313) && rotated.x > cm(-315));
    assert!(rotated.z.abs() < cm(1));
}
