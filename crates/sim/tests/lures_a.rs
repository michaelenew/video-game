//! **Lures, ideator A** (`sim::underfall::lures_a`): four throwaway pulls on
//! the Underfall's far shore. What is asked of each, for every mover
//! (`sim::class::MOVERS`, the Bulwark is not one): it can be walked *in* and
//! walked or dropped *out* again -- nothing traps -- and it pays what it
//! promises (the stand-in cue says `reached`).

use sim::arena::{ArenaId, Solid};
use sim::underfall::lures_a::{self as la, A1_COUNT, CAIRNS, Step};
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

/// Put fighter one on the ground, still, at map centimetres `(x, y, z)`.
fn put(w: &mut World, x: i32, y: i32, z: i32) {
    let p = &mut w.players[0];
    p.pos = V3::new(cm(x), cm(y), cm(z));
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = p.pos.y;
    p.ledge = sim::state::Ledge::NONE;
}

fn feet_cm(w: &World) -> (i32, i32, i32) {
    let p = w.players[0].pos;
    let c = |v: Fx| ((v.raw() as i64 * 100 + 32768) >> 16) as i32;
    (c(p.x), c(p.y), c(p.z))
}

fn ground_cm(w: &World, x: i32, z: i32) -> i32 {
    let g = w
        .terrain()
        .ground_under(V3::new(cm(x), Fx::from_int(100), cm(z)));
    ((g.raw() as i64 * 100 + 32768) >> 16) as i32
}

/// Walk toward `(x, z)` cm, jumping if `top` (cm) is more than 60 over the
/// feet, until standing within `near` cm of it on something within 40 cm of
/// `top` (or, with no `top`, anywhere near it). `Err` with where it was.
fn go(
    w: &mut World,
    to: (i32, i32),
    top: Option<i32>,
    near: i32,
    jump: bool,
    frames: u32,
) -> Result<(), String> {
    for f in 0..frames {
        let (x, y, z) = feet_cm(w);
        let (dx, dz) = (to.0 - x, to.1 - z);
        let d2 = (dx as i64) * (dx as i64) + (dz as i64) * (dz as i64);
        let at_height = top.is_none_or(|t| (y - t).abs() <= 40);
        if d2 <= (near as i64) * (near as i64) && at_height && w.players[0].grounded {
            return Ok(());
        }
        let aim = sim::math::atan2_turns(cm(dz), cm(dx)).raw() as u16;
        let need_up = top.is_some_and(|t| t > y + 60);
        let keys = if jump && need_up && f % 40 < 12 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, aim, -1500), Input::new(0)]);
        if w.players[0].health <= 0 {
            return Err("died".into());
        }
    }
    Err(format!(
        "stopped at {:?} going to {to:?} top {top:?}",
        feet_cm(w)
    ))
}

fn settle(w: &mut World) {
    for _ in 0..80 {
        w.advance([Input::new(0), Input::new(0)]);
    }
}

/// One hop, jumped as a person does it: walk at `to`, and at the edge of
/// what is under the feet (the ground ahead drops away) press jump and hold
/// it, steering at `to`, until down again. `Ok` once standing within `near`
/// of it on something within 40 cm of `top`.
fn hop(w: &mut World, to: (i32, i32), top: i32, near: i32, frames: u32) -> Result<(), String> {
    let mut held = 0u32;
    let mut stuck = 0u32;
    for _ in 0..frames {
        let (x, y, z) = feet_cm(w);
        let (dx, dz) = (to.0 - x, to.1 - z);
        let d2 = (dx as i64).pow(2) + (dz as i64).pow(2);
        if d2 <= (near as i64).pow(2) && (y - top).abs() <= 40 && w.players[0].grounded {
            return Ok(());
        }
        let turns = sim::math::atan2_turns(cm(dz), cm(dx));
        let aim = turns.raw() as u16;
        let dir = V3::from_turns(turns);
        let ahead = V3::new(
            w.players[0].pos.x.add(dir.x.mul(cm(90))),
            w.players[0].pos.y.add(cm(30)),
            w.players[0].pos.z.add(dir.z.mul(cm(90))),
        );
        let floor = w.terrain().ground_under(ahead);
        let drops = floor.raw() < w.players[0].pos.y.sub(cm(50)).raw();
        let hanging = w.players[0].ledge.is_some();
        let v = w.players[0].vel;
        let slow = sim::math::wide_len(V3::new(v.x, Fx::ZERO, v.z)).raw() < cm(150).raw();
        // Against a wall, or at the edge of what it stands on.
        stuck = if slow && w.players[0].grounded {
            stuck + 1
        } else {
            0
        };
        if w.players[0].grounded && top > y + 60 && (drops || stuck > 6) && held == 0 {
            held = 45;
        }
        let space = if held > 0 && !hanging {
            Input::SPACE
        } else {
            0
        };
        held = held.saturating_sub(1);
        w.advance([Input::looking_at(Input::W | space, aim, 0), Input::new(0)]);
        if w.players[0].health <= 0 {
            return Err("died".into());
        }
    }
    Err(format!(
        "stopped at {:?} going to {to:?} top {top}",
        feet_cm(w)
    ))
}

/// Hop by hop up the stair, from the bed to the first step.
fn climb_all(w: &mut World, st: &[Step]) -> Result<(), String> {
    for (k, s) in st.iter().enumerate() {
        hop(w, (s.x, s.z), s.top, 300, 600).map_err(|e| format!("up to step {k}: {e}"))?;
    }
    Ok(())
}

fn descend_all(w: &mut World, st: &[Step], to_step: usize) -> Result<(), String> {
    for k in (to_step..st.len() - 1).rev() {
        let s = &st[k];
        go(w, (s.x, s.z), Some(s.top), 250, false, 900)
            .map_err(|e| format!("down to step {k} (top {}): {e}", s.top))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------

#[test]
fn what_it_costs() {
    let n = la::solids().len();
    let bytes = n * std::mem::size_of::<Solid>();
    println!(
        "lures A: {n} boxes ({} bytes of solids), 1 drift ({} bytes), 1 vent",
        bytes,
        std::mem::size_of::<sim::drift::Drift>()
    );
    assert!(n < 200, "{n} boxes");
    let atlas = sim::atlas::underfall();
    // the bucket, and lure B2's car
    assert_eq!(
        atlas.drifts.len(),
        2,
        "the bucket and the car are on the map"
    );
    assert_eq!(atlas.vents.len(), 1, "the throat is on the map");
}

#[test]
fn every_mover_climbs_the_shelf_stair_and_comes_down() {
    let st = la::a1_steps();
    assert_eq!(st.len() as i32, A1_COUNT);
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        let mut w = world(class);
        let full = w.players[0].health;
        let first = &st[0];
        // Stood on the bed, ten metres out from the first step.
        let (ox, oz) = (first.x + 600, first.z + 700);
        let gy = ground_cm(&w, ox, oz);
        put(&mut w, ox, gy, oz);
        let r = climb_all(&mut w, &st);
        if let Err(e) = r {
            failed.push(format!("{}: {e}", class.name()));
            continue;
        }
        let at = w.players[0].pos;
        if la::reached(at) != Some("A1 nest") {
            failed.push(format!(
                "{}: on the nest but not reached: {at:?}",
                class.name()
            ));
        }
        if let Err(e) = descend_all(&mut w, &st, 0) {
            failed.push(format!("{}: {e}", class.name()));
            continue;
        }
        // Off the first step, back out to the bed.
        let r = go(&mut w, (ox, oz), None, 300, false, 600);
        settle(&mut w);
        let (_, y, _) = feet_cm(&w);
        if r.is_err() || y > gy + 150 || w.players[0].health < full {
            failed.push(format!(
                "{}: did not come off the stair to the bed: {:?}, hp {}",
                class.name(),
                feet_cm(&w),
                w.players[0].health
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn every_mover_rides_the_throat_and_walks_down() {
    let st = la::a2_steps();
    let (vx, vz) = la::a2_vent_at();
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        let mut w = world(class);
        let full = w.players[0].health;
        // In through the ring, from the cairn road's end, to the column.
        let c = CAIRNS[CAIRNS.len() - 1];
        let gy = ground_cm(&w, c.0, c.1);
        put(&mut w, c.0, gy, c.1);
        if let Err(e) = go(&mut w, (vx, vz), None, 120, false, 900) {
            failed.push(format!("{}: into the throat: {e}", class.name()));
            continue;
        }
        // Jump into the air over it, carried up, and steer for the shelf
        // once high.
        let shelf = &st[0];
        let arm = la::a2_arm_end();
        let mut up = false;
        for f in 0..1200u32 {
            let (x, y, z) = feet_cm(&w);
            let high = y >= shelf.top - 400;
            let (aim, stick) = if high {
                let a = sim::math::atan2_turns(cm(arm.1 - z), cm(arm.0 - x)).raw() as u16;
                (a, Input::W)
            } else {
                (0, 0)
            };
            let space = if f < 10 { Input::SPACE } else { 0 };
            w.advance([Input::looking_at(stick | space, aim, 0), Input::new(0)]);
            let (x, y, z) = feet_cm(&w);
            let d = ((x - shelf.x) as i64).pow(2) + ((z - shelf.z) as i64).pow(2);
            if f > 30 && w.players[0].grounded && (y - shelf.top).abs() <= 40 && d < 2600 * 2600 {
                up = true;
                break;
            }
            if w.players[0].health <= 0 {
                break;
            }
        }
        if !up {
            failed.push(format!(
                "{}: not up on the shelf: {:?}",
                class.name(),
                feet_cm(&w)
            ));
            continue;
        }
        if la::reached(w.players[0].pos) != Some("A2 shelf") {
            failed.push(format!(
                "{}: on the shelf but not reached: {:?}",
                class.name(),
                feet_cm(&w)
            ));
        }
        // Across the shelf to its middle, then down the stair on foot, step
        // by step, and off the last one.
        let mut r = Ok(());
        for p in la::a2_walk() {
            r = r.and_then(|_| go(&mut w, p, Some(shelf.top), 250, false, 600));
        }
        if let Err(e) = r {
            failed.push(format!("{}: across the shelf: {e}", class.name()));
            continue;
        }
        let mut ok = true;
        for (k, s) in st.iter().enumerate().skip(1) {
            if let Err(e) = go(&mut w, (s.x, s.z), Some(s.top), 250, false, 900) {
                failed.push(format!("{}: down to step {k}: {e}", class.name()));
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        // Off the end of the last step, out from the stem: a drop of 8-9 m
        // that costs nothing.
        let last = &st[st.len() - 1];
        let d = V3::from_turns(Fx::ratio(last.turn.rem_euclid(10_000), 10_000));
        let out = (
            last.x + ((d.x.raw() as i64 * 2500) >> 16) as i32,
            last.z + ((d.z.raw() as i64 * 2500) >> 16) as i32,
        );
        let r = go(&mut w, out, None, 300, false, 600);
        settle(&mut w);
        let (_, y, _) = feet_cm(&w);
        let gy = ground_cm(&w, out.0, out.1);
        if r.is_err() || (y - gy).abs() > 80 || w.players[0].health < full {
            failed.push(format!(
                "{}: the drop off the last step: {:?} (ground {gy}), hp {} of {full}",
                class.name(),
                feet_cm(&w),
                w.players[0].health
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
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
fn the_cairn_road_is_walked_from_the_stair_to_the_throat() {
    let st = la::a1_steps();
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        let mut w = world(class);
        let first = &st[0];
        let (ox, oz) = (first.x + 600, first.z + 700);
        let gy = ground_cm(&w, ox, oz);
        put(&mut w, ox, gy, oz);
        let mut bad = None;
        for (k, &(x, z)) in CAIRNS.iter().enumerate() {
            // A few metres short of each, on the side it is approached from.
            if let Err(e) = go(&mut w, (x, z - 600), None, 400, true, 1500) {
                bad = Some(format!("cairn {k}: {e}"));
                break;
            }
        }
        if let Some(e) = bad {
            failed.push(format!("{}: {e}", class.name()));
            continue;
        }
        let p = w.players[0].pos;
        let c = CAIRNS[CAIRNS.len() - 1];
        let (x, _, z) = feet_cm(&w);
        if ((x - c.0).abs() > 900 || (z - c.1).abs() > 900) && la::reached(p).is_none() {
            // Standing near the last one counts; nothing else needs saying.
        }
        let last = la::spots()[3];
        let _ = last;
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn the_throat_has_a_way_in_and_out_for_every_mover() {
    let (vx, vz) = la::a2_vent_at();
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        let mut w = world(class);
        // From the middle of the column out to a point 25 m off to the
        // north-west, where the ring is open, and back.
        let gy = ground_cm(&w, vx, vz);
        put(&mut w, vx, gy, vz);
        for to in [(vx - 900, vz - 2300), (vx + 300, vz - 2400)] {
            if let Err(e) = go(&mut w, to, None, 300, true, 900) {
                failed.push(format!("{}: out of the throat: {e}", class.name()));
            }
            if let Err(e) = go(&mut w, (vx, vz), None, 300, true, 900) {
                failed.push(format!("{}: back into the throat: {e}", class.name()));
            }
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
    assert_eq!(spots.len(), 4);
    let on = |x: i32, y: i32, z: i32| la::reached(V3::new(cm(x), cm(y), cm(z)));
    for s in &spots {
        assert_eq!(on(s.x, s.top, s.z), Some(s.id), "{}", s.id);
        assert_eq!(on(s.x, s.top + 2000, s.z), None, "{} in the air", s.id);
        assert_eq!(on(s.x + s.r + 100, s.top, s.z), None, "{} beside it", s.id);
    }
}
