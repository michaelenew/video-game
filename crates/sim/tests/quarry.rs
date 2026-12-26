//! **The quarry's tail** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`, step 1).

use sim::breed::quarry::{self, Doing, Plate, Tail};
use sim::{Class, Fx, Input, V3, World, tuning as t};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn alone(standoff: i32, seed: u32) -> World {
    let mut w = World::quarry_hunt([Class::Champion; 2], standoff, seed);
    w.players[1].health = 0;
    w
}

/// The record gives back what was put in it, whatever it is doing.
#[test]
fn it_is_kept_in_the_record_whole() {
    let mut w = alone(20, 3);
    for _ in 0..1500 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let mut l = w.bred.live[0];
        let tail = Tail::of(&l);
        tail.keep(&mut l);
        assert_eq!(l, w.bred.live[0]);
        assert_eq!(Tail::of(&l), tail);
    }
}

/// **It comes up, stands over him and strikes, and every blow is told**: no
/// harm but what follows a warning of most of a second; it is the length of a
/// tail in every pose above the ground; and no piece of it leaps.
#[test]
fn it_rises_and_strikes_and_never_without_warning() {
    let mut w = alone(20, 1);
    let (mut slams, mut sweeps, mut hurts) = (0, 0, 0);
    let mut last: Option<[quarry::Piece; quarry::PLATES]> = None;
    for _ in 0..6000 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let pieces = quarry::pieces(&l);
        if let Some(was) = last {
            for (a, b) in was.iter().zip(&pieces) {
                let d = f(sim::math::wide_len(a.at.sub(b.at)));
                assert!(d < 5.0, "a piece went {d} m in a frame, {:?}", tail.doing());
            }
        }
        last = Some(pieces);
        slams += (tail.doing() == Doing::Slam && tail.frame() == 1) as i32;
        sweeps += (tail.doing() == Doing::Sweep && tail.frame() == 1) as i32;
        if w.players[0].health < 1000 {
            hurts += 1;
            assert!(tail.frame() >= 45, "{:?} {}", tail.doing(), tail.frame());
        }
        if matches!(tail.doing(), Doing::Loom | Doing::Slam | Doing::Sweep) && tail.frame() > 20 {
            let long: f32 = pieces.iter().map(|p| 2.0 * f(p.long)).sum();
            assert!((26.0..46.0).contains(&long), "{long} m, {:?}", tail.doing());
        }
    }
    println!("{slams} slams, {sweeps} sweeps, hurt {hurts} times standing still");
    assert!(slams > 3 && sweeps > 3 && hurts > 5);
}

/// **A plate goes whole, cracked, off**, never two at one blow, and only the
/// one that was struck; opened it breaks the sooner; then its socket is there.
#[test]
fn a_plate_cracks_and_then_comes_off_and_leaves_a_socket() {
    let mut w = alone(20, 1);
    while !Tail::of(&w.bred.live[0]).down() {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    }
    let from = w.players[0].pos;
    let n = quarry::workable(&w.bred.live[0], from).expect("a plate within reach");
    let at = quarry::pieces(&w.bred.live[0])[n].at;
    let blows = |mut w: World, open: bool| {
        let mut seen = vec![Plate::Whole];
        for k in 1..100 {
            if open {
                let mut tail = Tail::of(&w.bred.live[0]);
                tail.open_plate(n, Fx::ONE);
                tail.keep(&mut w.bred.live[0]);
            }
            w.bred.hurt_at(0, 60, at);
            let now = Tail::of(&w.bred.live[0]).plate(n);
            if *seen.last().unwrap() != now {
                seen.push(now);
            }
            if now == Plate::Off {
                assert_eq!(seen, [Plate::Whole, Plate::Cracked, Plate::Off]);
                assert!(quarry::socket(&w.bred.live[0], n).is_some());
                for m in (0..quarry::PLATES).filter(|&m| m != n) {
                    assert_eq!(Tail::of(&w.bred.live[0]).plate(m), Plate::Whole);
                    assert!(quarry::socket(&w.bred.live[0], m).is_none());
                }
                return k;
            }
        }
        panic!("it never came off");
    };
    let (shut, open) = (blows(w.clone(), false), blows(w, true));
    println!("{shut} blows of 60, {open} with it held open");
    assert!(open < shut);
}

/// **It is held only when it is down**, frees itself in time, and is not held
/// again at once.
#[test]
fn it_is_held_while_it_is_down_and_tears_free() {
    let mut w = alone(20, 1);
    let mut held = 0;
    let mut asked_up = 0;
    for _ in 0..4000 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let mut tail = Tail::of(&w.bred.live[0]);
        if tail.doing() == Doing::Held {
            held += 1;
            continue;
        }
        if held > 0 {
            break;
        }
        let down = tail.down();
        let took = tail.hold();
        assert_eq!(took, down);
        asked_up += !down as i32;
        tail.keep(&mut w.bred.live[0]);
    }
    assert!(asked_up > 100);
    assert!((held - t::quarry_hold()).abs() <= 1, "held {held} frames");
    let mut tail = Tail::of(&w.bred.live[0]);
    assert!(!tail.hold(), "held again at once");
}

/// It can be killed, and lies there.
#[test]
fn it_dies_and_lies_down() {
    let mut w = alone(20, 1);
    for _ in 0..400 {
        w.advance([Input::default(); 2]);
    }
    for _ in 0..200 {
        w.bred.hurt_at(0, 1000, V3::ZERO);
    }
    assert!(!w.bred.live[0].alive());
    for _ in 0..200 {
        w.advance([Input::default(); 2]);
    }
    let high = quarry::pieces(&w.bred.live[0])
        .iter()
        .map(|p| f(p.at.y.sub(w.bred.live[0].pos().y)))
        .fold(0.0, f32::max);
    assert!(high < 4.0, "it lies {high} m high");
}
