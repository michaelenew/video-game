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
