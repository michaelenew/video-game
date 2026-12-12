//! **Lures, ideator A** (`sim::underfall::lures_a`): what round 1 left of it,
//! the bucket at the great fall (A3; A1, A2 and A4 were cut). What is asked,
//! for every mover (`sim::class::MOVERS`, the Bulwark is not one): it can be
//! ridden up and walked off down again, and it pays what it promises (the
//! stand-in cue says `reached`).

use sim::arena::ArenaId;
use sim::underfall::lures_a as la;
use sim::valley;
use sim::{Class, Fx, Input, V3, World};

mod pilot;

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn feet_cm(w: &World) -> (i32, i32, i32) {
    let p = w.players[0].pos;
    let c = |v: Fx| ((v.raw() as i64 * 100 + 32768) >> 16) as i32;
    (c(p.x), c(p.y), c(p.z))
}

// ---------------------------------------------------------------------------

#[test]
fn what_it_costs() {
    let n = la::solids().len();
    println!(
        "lures A: {n} boxes ({} bytes of solids), 1 drift ({} bytes)",
        n * std::mem::size_of::<sim::arena::Solid>(),
        std::mem::size_of::<sim::drift::Drift>()
    );
    assert!(n < 10, "{n} boxes");
    let atlas = sim::atlas::underfall();
    // the bucket, and lure B2's car
    assert_eq!(
        atlas.drifts.len(),
        2,
        "the bucket and the car are on the map"
    );
    assert_eq!(
        atlas.vents.len(),
        0,
        "no updraft is on the map (A2 was cut)"
    );
}

#[test]
fn every_mover_rides_the_bucket_up_and_down() {
    let atlas = sim::atlas::underfall();
    let d = atlas.drifts[0];
    let gallery = la::solids()
        .into_iter()
        .find(|s| {
            let (x, z) = s.middle();
            ((x.raw() + 32768) >> 16) == 5 && ((z.raw() + 32768) >> 16) == 579
        })
        .expect("the gallery's main lump");
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        let mut w = world(class);
        if let Err(e) = pilot::ride(&mut w, &d, gallery) {
            failed.push(format!("{}: up: {e}", class.name()));
            continue;
        }
        if la::reached(w.players[0].pos) != Some("A3 gallery") {
            failed.push(format!(
                "{}: on the gallery but not reached: {:?}",
                class.name(),
                feet_cm(&w)
            ));
        }
        // Down again: wait at the gallery's edge for the deck to come to its
        // head, step on, and stay on it until it is back at the bottom.
        let period = d.period();
        let mut on = false;
        let mut down = false;
        for _ in 0..period * 3 {
            let k = (w.frame.wrapping_add(d.phase as u32)) % period;
            let head =
                k >= (d.wait + d.go) as u32 + 20 && k < (d.wait + d.go + d.stay) as u32 - 200;
            let deck = pilot::drift_now(&w, &d);
            let (dx, dz) = deck.middle();
            let (x, _, z) = feet_cm(&w);
            let keys = if !on && head {
                let a = sim::math::atan2_turns(dz.sub(cm(z)), dx.sub(cm(x))).raw() as u16;
                Input::looking_at(Input::W, a, 0)
            } else if on && k < 40 {
                // Bottom: off the deck, south toward the Lip's side.
                Input::looking_at(Input::W, 0xC000, 0)
            } else {
                Input::new(0)
            };
            w.advance([keys, Input::new(0)]);
            let p = w.players[0].pos;
            let deck = pilot::drift_now(&w, &d);
            if !on
                && p.y.sub(deck.max.y).abs().raw() < cm(30).raw()
                && deck.over(p.x, p.z, Fx::ZERO)
            {
                on = true;
            }
            if on && k < 40 && (p.y.raw() >> 16) < 2 && w.players[0].grounded {
                down = true;
                break;
            }
        }
        if !(on && down) {
            failed.push(format!(
                "{}: down again: on {on}, down {down}, at {:?}",
                class.name(),
                feet_cm(&w)
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn the_bucket_comes_to_the_galleys_height_and_rests_there() {
    let d = sim::atlas::underfall().drifts[0];
    let top = |f: u32| ((d.at(f).max.y.raw() as i64 * 100 + 32768) >> 16) as i32;
    let at_head = d.wait as u32 + d.go as u32 + 10;
    assert_eq!(top(at_head), la::A3_TOP, "level with the gallery");
    assert_eq!(
        top(at_head + d.stay as u32 - 40),
        la::A3_TOP,
        "and it stays"
    );
    assert!(top(0) < 200, "at the bottom, by the water");
}

#[test]
fn the_ends_are_where_the_cues_stand() {
    // Each end is a place a body can be on, and `reached` names it only there.
    let spots = la::spots();
    assert_eq!(spots.len(), 1);
    let on = |x: i32, y: i32, z: i32| la::reached(V3::new(cm(x), cm(y), cm(z)));
    for s in &spots {
        assert_eq!(on(s.x, s.top, s.z), Some(s.id), "{}", s.id);
        assert_eq!(on(s.x, s.top + 2000, s.z), None, "{} in the air", s.id);
        assert_eq!(on(s.x + s.r + 100, s.top, s.z), None, "{} beside it", s.id);
    }
}
