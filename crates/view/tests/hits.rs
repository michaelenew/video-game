//! Every hit is one number, a killing blow's too, a hit made again by a
//! rollback is not two, and a swing that met nothing is known for one
//! (`view::hits`).

use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Input, World};
use view::hits::{Drawn, Hits, Show, UP};

fn hunt() -> World {
    World::hunt_of([Class::Champion; 2], SpeciesId::RIDGEBACK)
}

fn up(h: &Hits) -> Vec<Drawn> {
    h.numbers(0.0).collect()
}

fn hurt(w: &mut World, by: i32) {
    w.monsters[0].as_mut().unwrap().health -= by;
}

#[test]
fn nine_fast_hits_are_nine_numbers_in_a_column() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    for _ in 0..9 {
        for _ in 0..5 {
            w.frame += 1;
            h.frame(&w, 0, 60);
        }
        w.frame += 1;
        hurt(&mut w, 8);
        h.frame(&w, 0, 60);
    }
    let n = up(&h);
    assert_eq!(n.len(), 9);
    assert!(n.iter().all(|d| d.amount == 8 && !d.heavy), "{n:?}");
    // Each is clear of the last: over it, or beside it.
    for pair in n.windows(2) {
        let (dx, dy) = (
            (pair[0].off[0] - pair[1].off[0]).abs(),
            (pair[0].off[1] - pair[1].off[1]).abs(),
        );
        assert!(dx > 10.0 && dy > 10.0, "{pair:?}");
    }
    let blow = h.struck(0).unwrap();
    assert_eq!((blow.ago, blow.amount, blow.by), (0, 8, None));
    assert_eq!(h.struck(1), None);
}

#[test]
fn the_switch_turns_on_what_it_says() {
    let on = |w| (Show::parse(w).body(), Show::parse(w).numbers());
    assert_eq!(on("both"), (true, true));
    assert_eq!(on("body"), (true, false));
    assert_eq!(on("stream"), (false, true));
    for word in ["off", "", "nonsense"] {
        assert_eq!(on(word), (false, false));
    }
}

#[test]
fn a_heavy_blow_is_twice_the_size() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    for by in [2, 60] {
        w.frame += 10;
        hurt(&mut w, by);
        h.frame(&w, 0, 60);
    }
    w.frame += 10;
    h.frame(&w, 0, 60);
    let n = up(&h);
    assert!(!n[0].heavy && n[1].heavy, "{n:?}");
    assert!(n[1].size > n[0].size * 1.8, "{n:?}");
}

#[test]
fn the_blow_that_kills_has_its_number() {
    let (mut w, mut h) = (hunt(), Hits::default());
    w.monsters[0].as_mut().unwrap().health = 12;
    h.frame(&w, 0, 60);
    for _ in 0..4 {
        w.frame += 1;
        w.monsters[0].as_mut().unwrap().health = 0;
        h.frame(&w, 0, 60);
    }
    assert_eq!(up(&h).iter().map(|d| d.amount).collect::<Vec<_>>(), [12]);
}

#[test]
fn a_hit_made_again_is_one_number() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    w.frame += 20;
    let before = w.clone();
    hurt(&mut w, 30);
    h.frame(&w, 0, 60);
    // Taken back, and landed again eight frames on.
    let mut w = before;
    w.frame -= 4;
    h.frame(&w, 0, 60);
    w.frame += 12;
    hurt(&mut w, 30);
    h.frame(&w, 0, 60);
    assert_eq!(up(&h).len(), 1);
    w.frame += UP + 5;
    h.frame(&w, 0, 60);
    assert_eq!(up(&h).len(), 0);
}

/// The Champion's sword at the empty air, by the simulation's own swing.
#[test]
fn a_swing_at_nothing_is_a_miss_and_one_that_lands_is_not() {
    for near in [false, true] {
        let (mut w, mut h) = (hunt(), Hits::default());
        let m = w.monsters[0].unwrap().pos;
        let p = &mut w.players[0];
        let away = if near { 3 } else { 14 };
        p.pos = sim::V3::new(m.x.sub(sim::Fx::from_int(away)), p.pos.y, m.z);
        let mut missed = false;
        for f in 0..90 {
            let mut input = Input::aimed(0, 0);
            if (4..8).contains(&f) {
                input.bits |= Input::LEFT;
            }
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = input;
            w.advance(all);
            h.frame(&w, 0, 60);
            missed |= h.miss() > 0.0;
        }
        let by = h.struck(0).and_then(|b| b.by);
        assert_eq!(by.map(|b| (b.seat, b.effect)), near.then_some((0, None)));
        assert_eq!(missed, !near, "near {near}: {:?}", up(&h));
    }
}

/// Something thrown is known for whose it is, and which it was. The fan's two
/// blades go out to either side, so she is tried at every turn of the look.
#[test]
fn a_thrown_blade_that_lands_is_its_throwers() {
    let mut landed = 0;
    for turn in -6..=6 {
        let mut w = World::hunt_of([Class::ShadowReaver; 2], SpeciesId::RIDGEBACK);
        let mut h = Hits::default();
        let m = w.monsters[0].unwrap().pos;
        w.players[0].pos = sim::V3::new(m.x.sub(sim::Fx::from_int(7)), w.players[0].pos.y, m.z);
        let full = w.monsters[0].unwrap().health;
        for f in 0..60 {
            let bits = if (4..8).contains(&f) {
                Input::MIDDLE
            } else {
                0
            };
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = Input::aimed(bits, (turn * 1_000i32) as u16);
            w.advance(all);
            h.frame(&w, 0, 60);
        }
        assert_eq!(h.struck(0).is_some(), w.monsters[0].unwrap().health < full);
        if let Some(blow) = h.struck(0) {
            let by = blow.by.expect("somebody threw it");
            assert!(by.seat == 0 && by.effect.is_some(), "{by:?}");
            landed += 1;
        }
    }
    assert!(landed > 0, "no blade landed at any turn");
}

#[test]
#[ignore = "which presses to film"]
fn which_presses() {
    let classes = [Class::Champion];
    for class in classes {
        for (n, bits) in [
            ("L", Input::LEFT),
            ("M", Input::MIDDLE),
            ("R", Input::RIGHT),
        ] {
            for walk in [150, 160, 170, 180, 190, 200, 220] {
                let mut w = World::hunt_of([class; 2], SpeciesId::RIDGEBACK);
                let mut h = Hits::default();
                let (mut said, mut n9, mut miss) = (String::new(), 0, 0);
                for f in 0..500 {
                    let mut all = [Input::default(); MAX_PLAYERS];
                    let aim = {
                        let (m, p) = (w.monsters[0].map(|m| m.pos), w.players[0].pos);
                        let _ = (m, p);
                        0
                    };
                    let keys = if f < walk {
                        Input::W
                    } else if f % 8 < 4 {
                        bits
                    } else {
                        0
                    };
                    all[0] = Input::aimed(keys, aim);
                    w.advance(all);
                    h.frame(&w, 0, 60);
                    if h.miss() == 1.0 {
                        miss += 1;
                    }
                    for s in 0..view::bars::SLOTS {
                        if let Some(b) = h.struck(s).filter(|b| b.ago == 0) {
                            said += &format!("{}@{f} ", b.amount);
                            n9 += 1;
                        }
                    }
                }
                println!(
                    "{class:?} {n} walk {walk}: {n9} hits {miss} misses: {}",
                    &said[..said.len().min(170)]
                );
            }
        }
    }
}

/// The blow that takes the last health says so: not one of the same weight
/// that leaves some, and a rollback that lands it again is not a second.
#[test]
fn only_the_blow_that_kills_is_a_kill_and_once() {
    let (mut w, mut h) = (hunt(), Hits::default());
    w.monsters[0].as_mut().unwrap().health = 24;
    h.frame(&w, 0, 60);
    w.frame += 20;
    hurt(&mut w, 12);
    h.frame(&w, 0, 60);
    assert!(!h.struck(0).unwrap().killed);
    w.frame += 20;
    let before = w.clone();
    hurt(&mut w, 12);
    h.frame(&w, 0, 60);
    assert!(h.struck(0).unwrap().killed);
    // Taken back, and landed again eight frames on.
    let mut w = before;
    w.frame -= 4;
    h.frame(&w, 0, 60);
    w.frame += 12;
    hurt(&mut w, 12);
    h.frame(&w, 0, 60);
    let blow = h.struck(0).unwrap();
    assert_eq!((blow.ago, blow.amount, blow.killed), (8, 12, true));
    assert_eq!(up(&h).iter().filter(|d| d.amount == 12).count(), 2);
}
