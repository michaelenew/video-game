//! Every hit is one number, a killing blow's too, a hit made again by a
//! rollback is not two, and a swing that met nothing is known for one
//! (`view::hits`).

use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Input, World};
use view::hits::{Drawn, Hits, Style, UP};

fn hunt() -> World {
    World::hunt_of([Class::Champion; 2], SpeciesId::RIDGEBACK)
}

fn up(h: &Hits) -> Vec<Drawn> {
    h.numbers(Style::Stream, 0.0).collect()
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
    assert_eq!(h.total(Style::Small, 0), Some((72, 1.0)));
    assert_eq!(h.numbers(Style::Off, 0.0).count(), 0);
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
        assert_eq!(missed, !near, "near {near}: {:?}", up(&h));
    }
}
