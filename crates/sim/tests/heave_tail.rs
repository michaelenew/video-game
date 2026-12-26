//! **The quarry's tail breaks the ground it goes under** (`sim::heave`,
//! `sim::breed::quarry`): the head of the breaking is where the tail is, and
//! where it comes up there is a hole that stays, with sides anybody walks out
//! of.

use sim::breed::quarry::{self, Doing, Tail};
use sim::class::MOVERS;
use sim::{Fx, Input, V3, World};

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn root(w: &World) -> V3 {
    w.bred.live[0].pos()
}

fn doing(w: &World) -> Doing {
    Tail::of(&w.bred.live[0]).doing()
}

/// The scene run until the tail is up and the hole it came out of is open.
fn up() -> World {
    let mut w = World::quarry_on_the_line([MOVERS[0]; 2]);
    for _ in 0..1200 {
        for p in w.players.iter_mut().take(2) {
            p.health = 1000;
        }
        w.advance([Input::default(); 2]);
        if doing(&w) == Doing::Loom && !w.heave.opening(w.frame) {
            return w;
        }
    }
    panic!("it never came up");
}

#[test]
fn the_ground_follows_the_tail() {
    let mut w = World::quarry_on_the_line([MOVERS[0]; 2]);
    let mut seen_up = 0;
    for _ in 0..900 {
        for p in w.players.iter_mut().take(2) {
            p.health = 1000;
        }
        let (_, at) = quarry::on_the_line(&w.bred.live[0]).expect("on its line");
        w.advance([Input::default(); 2]);
        assert_eq!(w.heave.head(), at, "the head is not where the tail was");
        seen_up += (doing(&w) != Doing::Under) as u32;
    }
    assert!(seen_up > 100, "up for {seen_up} frames");
    assert_eq!(w.heave.holes(), 1);
}

#[test]
fn it_comes_up_out_of_a_hole_that_stays() {
    let mut w = up();
    let at = root(&w);
    let deep = |w: &World| {
        let g = w.terrain();
        f(g.relief_at(at)) - f(g.still_at(at))
    };
    let was = deep(&w);
    println!("{was:.2} m deep");
    assert!((-3.6..=-3.3).contains(&was), "{was}");
    // They go sixty metres off, so it dives and goes on; and long after.
    let ground = w.terrain();
    for p in w.players.iter_mut().take(2) {
        p.pos = at.add(V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(-60)));
        p.pos.y = ground.floor_below(p.pos.add(V3::new(Fx::ZERO, Fx::from_int(20), Fx::ZERO)));
    }
    for _ in 0..900 {
        // Kept alive: a new round has new ground.
        for p in w.players.iter_mut().take(2) {
            p.health = 1000;
        }
        w.advance([Input::default(); 2]);
        assert!(w.heave.holes() > 0, "the round began again");
    }
    assert!(
        sim::math::wide_flat_dist(root(&w), at) > Fx::from_int(12),
        "it never left"
    );
    assert!((deep(&w) - was).abs() < 0.01, "{was} and then {}", deep(&w));
}

/// Put in its middle, everybody walks out, whichever way they go, and is
/// never under the ground.
#[test]
fn the_hole_is_walked_out_of() {
    let start = up();
    let at = root(&start);
    let mut slowest = 0;
    let mut jumped = 0;
    for class in MOVERS {
        for k in 0..12 {
            let mut w = start.clone();
            w.players[0] = World::quarry_on_the_line([class; 2]).players[0];
            w.bred.live[0].health = 0;
            w.players[1].pos.x = at.x.add(Fx::from_int(60));
            let floor = w.terrain().relief_at(at);
            w.players[0].pos = V3::new(at.x, floor, at.z);
            w.players[0].vel = V3::ZERO;
            w.players[0].fall_over = floor;
            let yaw = (k * 65536 / 12) as u16;
            let health = w.players[0].health;
            let mut out = None;
            for n in 0..600 {
                // Walking; after three seconds, jumping as well.
                let hop = n > 180 && n % 40 < 8;
                let b = Input::W | if hop { Input::SPACE } else { 0 };
                w.advance([Input::looking_at(b, yaw, 0), Input::default()]);
                let me = &w.players[0];
                assert!(
                    f(me.pos.y) > f(w.terrain().relief_at(me.pos)) - 0.05,
                    "{class:?} {k}: under the ground"
                );
                if sim::math::wide_flat_dist(me.pos, at) > Fx::from_int(10) {
                    out = Some(n);
                    break;
                }
            }
            let n = out.unwrap_or_else(|| panic!("{class:?} way {k} is still in it"));
            slowest = slowest.max(n);
            jumped += (n > 180) as u32;
            assert_eq!(w.players[0].health, health, "{class:?} {k} was hurt");
        }
    }
    println!("out in {slowest} frames at most; {jumped} of 60 had to jump");
}

/// A rollback over its breaking out ends where the first run did.
#[test]
fn the_same_again() {
    let mut w = World::quarry_on_the_line([MOVERS[0], MOVERS[1]]);
    let input =
        |n: u32| Input::looking_at(if n % 90 < 15 { Input::W } else { 0 }, (n * 37) as u16, 0);
    let mut rolled = 0;
    for n in 0..1500u32 {
        let saved = w.clone();
        for k in 0..8 {
            w.advance([input(n * 7 + k), Input::default()]);
        }
        w = saved.clone();
        let mut again = saved;
        w.advance([input(n), input(n + 5)]);
        again.advance([input(n), input(n + 5)]);
        assert_eq!(w.checksum(), again.checksum(), "frame {n}");
        rolled += w.heave.holes();
    }
    assert!(rolled > 0, "no hole opened in it");
}

/// **Dragged along with its root out, it leaves a slot**: from its hole to where
/// it went under again, as deep as a slot is but for the slope it ends in,
/// and never opened again behind it.
#[test]
fn what_is_dragged_leaves_a_slot() {
    let mut w = World::quarry_ride_on_the_line([MOVERS[0]; 2]);
    let far = |w: &World| quarry::on_the_line(&w.bred.live[0]).expect("on its line").1;
    let (mut ran, mut still, mut from, mut to) = (0, 0, None, Fx::ZERO);
    for _ in 0..2400 {
        for p in w.players.iter_mut().take(2) {
            p.health = 1000;
        }
        w.advance([Input::default(); 2]);
        if doing(&w) == Doing::Run {
            ran += 1;
            from.get_or_insert(far(&w));
        }
        // It goes on a while as it pulls up or goes under.
        let on = far(&w);
        if ran > 0 && on == to {
            still += 1;
        }
        to = on;
        if still > 120 {
            break;
        }
    }
    let from = from.expect("it never ran");
    let long = f(to) - f(from);
    println!("ran {ran} frames, {long:.1} m");
    assert!(long > 40.0, "{long} m");
    assert_eq!(w.heave.holes(), 1, "one hole, dragged");
    let ramp = f(sim::tuning::heave_slot_ramp());
    let deep = f(sim::tuning::heave_slot_deep());
    let dug = |w: &World, s: f64| {
        let at = sim::heave::along(1, Fx::from_raw((s * 65536.0) as i32)).0;
        let hole = w.heave.hole_at(w.frame, at.x, at.z);
        hole.map_or(0.0, |d| f(d.by))
    };
    let mut s = f(from) + ramp + 1.0;
    while s < f(to) - ramp - 1.0 {
        let d = dug(&w, s);
        assert!((d + deep).abs() < 0.1, "{d} at {s}");
        s += 1.0;
    }
    assert!(dug(&w, f(to) + 1.0).abs() < 0.01, "past its end");
}

/// Put anywhere in the slot, everybody walks out of it whichever way they
/// go.
#[test]
fn the_slot_is_walked_out_of() {
    let mut start = World::quarry_on_the_line([MOVERS[0]; 2]);
    start.bred.live[0].health = 0;
    // Dragged seventy metres, by hand, with the ground long settled.
    for k in 0..=140 {
        start
            .heave
            .advance(start.frame + k, Some(Fx::ratio(k as i32, 2)));
        start
            .heave
            .open(Fx::ratio(20 + k as i32, 2), start.frame + k);
    }
    start.heave.shut();
    start.heave.held = true;
    start.frame += 2000;
    let origin = start.map_origin();
    let mut slowest = 0;
    for class in MOVERS {
        for s in [12, 30, 45, 62, 76] {
            for k in 0..8 {
                let mut w = start.clone();
                w.players[0] = World::quarry_on_the_line([class; 2]).players[0];
                let on = sim::heave::along(1, Fx::from_int(s)).0.sub(origin);
                let ground = w.terrain();
                let y = ground.relief_at(ground.over_the_lower(on.x, on.z));
                let at = V3::new(on.x, y, on.z);
                w.players[0].pos = at;
                w.players[0].fall_over = y;
                w.players[1].pos.x = at.x.add(Fx::from_int(60));
                let yaw = (k * 65536 / 8) as u16;
                let mut out = None;
                for n in 0..900 {
                    let hop = n > 180 && n % 40 < 8;
                    let b = Input::W | if hop { Input::SPACE } else { 0 };
                    w.advance([Input::looking_at(b, yaw, 0), Input::default()]);
                    let me = &w.players[0];
                    let p = me.pos.add(origin);
                    assert!(
                        f(me.pos.y) > f(w.terrain().relief_at(me.pos)) - 0.05,
                        "{class:?} at {s}, {k}: under the ground"
                    );
                    if w.heave.hole_at(w.frame, p.x, p.z).is_none() {
                        out = Some(n);
                        break;
                    }
                }
                let n = out.unwrap_or_else(|| panic!("{class:?} at {s}, way {k}: still in it"));
                slowest = slowest.max(n);
            }
        }
    }
    println!("out in {slowest} frames at most");
}

/// **The cart is dragged down the slot behind it**: it goes along, lies on the
/// broken ground and not in the ground that was there, comes up and down no
/// quicker than it may, and keeps everybody lashed to it, unhurt by the
/// ground. And the same again after a rollback.
#[test]
fn the_cart_is_dragged_over_what_it_broke() {
    let mut w = World::quarry_ride_on_the_line(MOVERS);
    let from = w.cart.pos;
    let most = f(sim::tuning::cart_rides()) / 60.0 + 0.001;
    let whole: Vec<_> = w.players.iter().map(|p| p.health).collect();
    let (mut low, mut high) = (0.0f64, 0.0f64);
    for n in 0..700u32 {
        let was = w.cart.pos.y;
        let mut again = w.clone();
        let input = [Input::looking_at(0, (n * 91) as u16, 0); 2];
        w.advance(input);
        again.advance(input);
        assert_eq!(w.checksum(), again.checksum(), "frame {n}");
        let rose = f(w.cart.pos.y.sub(was)).abs();
        assert!(rose <= most, "frame {n}: {rose} m at once");
        let ground = w.terrain();
        let at = w.cart.pos;
        let off = f(at.y) - f(ground.relief_at(at));
        (low, high) = (low.min(off), high.max(off));
        assert_eq!(w.cart.lashed, 0b11111, "frame {n}");
    }
    let went = f(sim::math::wide_flat_dist(from, w.cart.pos));
    println!("went {went:.0} m; its middle {low:.1} to {high:.1} m off the ground");
    assert!(went > 90.0, "{went} m");
    assert!(low > -1.6 && high < 3.0, "{low} to {high}");
    let now: Vec<_> = w.players.iter().map(|p| p.health).collect();
    assert_eq!(whole, now, "somebody was hurt");
}

/// **Whoever only stands on its deck goes up and down with it**: never in the
/// air over it but when it throws them, nor through it.
#[test]
fn who_stands_on_the_deck_rides_the_broken_ground() {
    let mut w = World::quarry_ride_on_the_line(MOVERS);
    w.cart.lashed &= !0b11;
    let (mut stood, mut off, mut on_ridge) = (0, 0.0f64, 0);
    for n in 0..700u32 {
        w.advance([Input::default(); 2]);
        for i in 0..2 {
            let p = &w.players[i];
            if !w.cart.under_foot(p) {
                // Thrown off: put back in the middle of the deck.
                let at = w
                    .cart
                    .at(V3::new(Fx::from_int(-3), Fx::ZERO, Fx::from_int(i as i32)));
                let deck = w.cart.deck();
                let p = &mut w.players[i];
                p.pos = V3::new(at.x, deck.deck_top(at.x, at.z), at.z);
                p.vel = V3::ZERO;
                p.fall_over = p.pos.y;
                p.health = 1000;
                continue;
            }
            let over = f(p.pos.y) - f(w.cart.deck().deck_top(p.pos.x, p.pos.z));
            assert!(over > -0.15, "frame {n}: {over} m into the deck");
            if p.grounded {
                stood += 1;
                off = off.max(over.abs());
            }
        }
        on_ridge += (f(w.terrain().plate_lift(w.cart.pos)).abs() > 0.5) as u32;
    }
    println!("stood {stood} frames of 1400, {off:.2} m off at most; {on_ridge} on broken ground");
    assert!(stood > 1000, "{stood}");
    assert!(off < 0.15, "{off}");
    assert!(on_ridge > 400);
}
