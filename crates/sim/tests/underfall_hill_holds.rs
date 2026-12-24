//! **A hold on the hill's front way is never a trap** (round 15, two blind
//! walks: one hung by the hands off a tread's edge and never got up). From a
//! grid of places on every tread, a Novice (the Champion's body) jumps with
//! the look up to 60 degrees either side of the next tread; wherever that
//! ends hanging, there is room on the top and pushing straight into the face
//! climbs it.
//!
//! **What it does not promise**: a stick more than 45 degrees off straight
//! in is read by the game as going along the edge (`state::lean_against`),
//! for every ledge there is.

use sim::arena::ArenaId;
use sim::underfall::spray::{self, Ledge};
use sim::{Class, Fx, Input, V3, World, valley};

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

/// The fighter's feet in map metres.
fn feet(w: &World) -> (f32, f32, f32) {
    let p = w.players[0].pos.add(w.map_origin());
    let m = |v: Fx| v.to_f32_for_render();
    (m(p.x), m(p.y), m(p.z))
}

fn stand(w: &mut World, x: i32, y: i32, z: i32) {
    let at = V3::new(cm(x), cm(y), cm(z)).sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
    p.ledge = sim::state::Ledge::NONE;
    p.action = sim::state::Action::Free;
    p.health = 1000;
}

/// The look from the fighter's feet to a map point.
fn toward(w: &World, x: i32, z: i32) -> u16 {
    let at = w.players[0].pos.add(w.map_origin());
    sim::math::atan2_turns(cm(z).sub(at.z), cm(x).sub(at.x)).raw() as u16
}

fn degrees(d: i32) -> u16 {
    (d * 65536 / 360).rem_euclid(65536) as u16
}

fn hold(w: &mut World, keys: u16, look: u16, frames: u32) {
    for _ in 0..frames {
        w.advance([Input::looking_at(keys, look, 0), Input::new(0)]);
    }
}

/// Run and jump, held, until on `top` or above, or hanging, or neither in
/// time.
fn jump(w: &mut World, look: u16, top: i32) {
    for _ in 0..260 {
        hold(w, Input::W | Input::SPACE, look, 1);
        let up = feet(w).1 >= (top - 10) as f32 / 100.0;
        if w.players[0].grounded && up || w.players[0].ledge.is_some() {
            break;
        }
    }
    // The catch settles into the hang.
    if w.players[0].ledge.is_some() {
        hold(w, Input::W | Input::SPACE, look, 40);
    }
}

/// Pushing straight into the face held: does it climb on to the top?
fn pushes_up(w: &mut World) -> Result<(), String> {
    let edge = w.players[0].ledge.edge;
    if !w.terrain().room_on_top(edge) {
        return Err(format!("no room on top at {:?}", feet(w)));
    }
    let top = edge.at.y.add(w.map_origin().y).to_f32_for_render();
    let n = edge.normal;
    let look = sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16;
    let at = feet(w);
    if !up_it_goes(w, look) || (feet(w).1 - top).abs() > 0.1 {
        return Err(format!("not up from {at:?}: at {:?}", feet(w)));
    }
    Ok(())
}

/// Push with the look held until the hold is over; did it end standing?
/// (The stick is let go then, or it walks on off the far side.)
fn up_it_goes(w: &mut World, look: u16) -> bool {
    for _ in 0..120 {
        hold(w, Input::W, look, 1);
        if !w.players[0].ledge.is_some() {
            return w.players[0].grounded;
        }
    }
    false
}

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    // Nobody else in it: the Brackenmaw on its loop is a third of a frame and
    // no part of the question.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn middle(l: &Ledge) -> (i32, i32) {
    ((l.x.0 + l.x.1) / 2, (l.z.0 + l.z.1) / 2)
}

#[test]
fn no_front_way_edge_leaves_a_novice_hanging_who_pushes_on() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's treads.
    }
    let mut w = world();
    let route = &spray::routes()[0];
    let (mut hangs, mut failed) = (0, Vec::new());
    for (i, p) in route.stands.windows(2).enumerate() {
        let (a, b) = (p[0], p[1]);
        if b.top - a.top < 100 {
            continue; // The walk off the last tread.
        }
        let (mx, mz) = middle(&b);
        // Three by three places on the stand, a body's width in.
        let across = |r: (i32, i32), k: i32| r.0 + 35 + (r.1 - r.0 - 70).max(0) * k / 2;
        for (tx, tz) in (0..3).flat_map(|x| (0..3).map(move |z| (x, z))) {
            let (x, z) = (across(a.x, tx), across(a.z, tz));
            for off in (-60..=60).step_by(15) {
                stand(&mut w, x, a.top, z);
                let look = toward(&w, mx, mz).wrapping_add(degrees(off));
                jump(&mut w, look, b.top);
                if !w.players[0].ledge.is_some() {
                    continue;
                }
                // An edge far below is a fall saved, not this step's.
                let edge = w.players[0].ledge.edge.at.y.add(w.map_origin().y);
                if edge.to_f32_for_render() < (a.top - 150) as f32 / 100.0 {
                    continue;
                }
                hangs += 1;
                if let Err(e) = pushes_up(&mut w) {
                    failed.push(format!("step {i} from ({x}, {z}) off {off}: {e}"));
                }
            }
        }
    }
    assert!(hangs > 0, "the scan caught no edge at all");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The blind walk's hold**: from the tread at 65.2 m, looking 228 degrees,
/// caught on the edge of the next. It climbs for a body that turns to the
/// next tread and pushes.
#[test]
fn the_blind_walks_hold_climbs_toward_the_next_tread() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The high crag's treads.
    }
    let mut w = world();
    stand(&mut w, -14140, 6520, 41100);
    // Held 50 frames and let go, as they did.
    hold(&mut w, Input::W | Input::SPACE, degrees(228), 50);
    hold(&mut w, 0, degrees(228), 70);
    let at = feet(&w);
    assert!(w.players[0].ledge.is_some(), "not caught: {at:?}");
    assert!(
        (at.0 + 144.34).abs() < 0.1 && (at.2 - 411.65).abs() < 0.3,
        "{at:?}"
    );
    let (mx, mz) = middle(&spray::routes()[0].stands[17]);
    let look = toward(&w, mx, mz);
    let got = up_it_goes(&mut w, look);
    let up = feet(&w);
    assert!(got && up.1 > 67.8, "still below: {up:?}");
}
