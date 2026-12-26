//! **The top of the climb** (round 14, `underfall/summit.rs`): where the line
//! up the fall comes out, on the lid by the fall's hole. What it promises:
//!
//! - every mover walks from the course's exit to the rim point on the spur's
//!   tip, and back off it on to the open ground, never dropping and never
//!   stuck;
//! - from the rim point the look down the hole reaches the lake and the fall;
//! - the mountain is on screen as the climber comes out, without turning, and
//!   in sight from the rim point;
//! - it is rounded and turned rock, no box, 25 solids.

mod pilot;

use sim::aim;
use sim::arena::{ArenaId, Shape};
use sim::class::MOVERS;
use sim::underfall::course;
use sim::underfall::summit;
use sim::{Class, Fx, Input, V3, World, valley};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// Map centimetres, as the world's frame.
fn at_cm(w: &World, x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z)).sub(w.map_origin())
}

/// The turn (as `Input` has it) from where a body is to a map point.
fn heading(w: &World, to: (i32, i32)) -> (u16, Fx) {
    let at = w.players[0].pos.add(w.map_origin());
    let (dx, dz) = (cm(to.0).sub(at.x), cm(to.1).sub(at.z));
    let turn = sim::math::atan2_turns(dz, dx).raw() as u16;
    (turn, sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)))
}

/// **Walk a way**, holding forward at each point in turn. `Err` if the body
/// ever drops under the lid (`floor`, centimetres) or does not get to a point.
fn walk(w: &mut World, way: &[(i32, i32)], floor: i32) -> Result<(), String> {
    for &to in way {
        let mut arrived = false;
        for _ in 0..1200 {
            let (aim, left) = heading(w, to);
            if left.raw() < cm(60).raw() {
                arrived = true;
                break;
            }
            w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
            let at = w.players[0].pos.add(w.map_origin());
            if at.y.raw() < cm(floor).raw() {
                return Err(format!("dropped to {at:?} on the way to {to:?}"));
            }
        }
        if !arrived {
            let at = w.players[0].pos.add(w.map_origin());
            return Err(format!("stopped at {at:?} short of {to:?}"));
        }
    }
    Ok(())
}

/// Stand fighter one on the exit, still.
fn on_the_exit(w: &mut World) {
    let exit = course::course().exit;
    let at = at_cm(w, exit.at.0, exit.top, exit.at.1);
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
}

/// **Every mover walks from the exit to the rim point**, back off the spur
/// and on to the open ground: no jump asked, no fall forced, no trap.
#[test]
fn every_mover_walks_to_the_rim_point_and_on() {
    let mut failed = Vec::new();
    for k in MOVERS {
        let mut w = world(k);
        on_the_exit(&mut w);
        let mut out: Vec<(i32, i32)> = summit::WAY[1..].to_vec();
        out.extend(summit::WAY[1..summit::WAY.len() - 1].iter().rev().take(5));
        out.push(summit::OPEN);
        if let Err(e) = walk(&mut w, &out, 18900) {
            failed.push(format!("{}: {e}", k.name()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// The one-minute climb's last leg: from its last rest on to the slab,
/// up, and off it on to the lid.
fn ride_out(w: &mut World) {
    use sim::underfall::seam;
    let m = |v: i32| Fx::ratio(v, 100);
    let rest = seam::RESTS[seam::RESTS.len() - 1]
        .middle()
        .sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = rest;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(rest.y);
    let k = seam::SLABS.len() - 1;
    let slab = seam::slabs()[k];
    let whole = slab.ride_frames();
    let walk = |w: &mut World, to: (i32, i32)| {
        let at = V3::new(m(to.0), Fx::ZERO, m(to.1)).sub(w.map_origin());
        let d = at.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let near = V3::new(d.x, Fx::ZERO, d.z).len().raw() < Fx::ONE.raw() / 2;
        let bits = if near { 0 } else { Input::W };
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
    };
    for _ in 0..1500 {
        if w.lifts[k] == whole {
            break;
        }
        walk(w, seam::SLABS[k].at);
    }
    assert_eq!(w.lifts[k], whole, "the last slab never got to the top");
    for _ in 0..180 {
        walk(w, seam::OUT.0);
    }
    let at = w.players[0].pos.add(w.map_origin());
    assert!(
        w.players[0].grounded && at.y == m(19000),
        "not out on the lid: {at:?}"
    );
}

/// The course's last leg, from its last stone to the exit, is still clear:
/// a hop on the old climb, a ride up on the one-minute one.
#[test]
fn every_mover_makes_the_last_hop() {
    let c = course::course();
    let last = c.stands[*c.line.last().expect("a line")].solid();
    let exit = c.exit.solid();
    let mut failed = Vec::new();
    for k in MOVERS {
        let mut w = world(k);
        if sim::underfall::seam::LAID {
            ride_out(&mut w);
            continue;
        }
        let from = pilot::local(&w, last);
        let to = pilot::local(&w, exit);
        if let Err(e) = pilot::jump(&mut w, from, to) {
            failed.push(format!("{}: {e}", k.name()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Run a question of the world's own ground in a thread of its own (the
/// caches are per thread: `tests/underfall_trail.rs`).
fn cold<T: Send + 'static>(f: impl FnOnce(&World, &aim::Scene) -> T + Send + 'static) -> T {
    std::thread::spawn(move || {
        let w = world(Class::Champion);
        let stones = sim::stones::gather(&w.players);
        let players = w.players;
        let effects = w.effects;
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &players,
            effects: &effects,
            quarry: &w.monsters,
            critters: &sim::critter::Critters::NONE,
            bred: Default::default(),
            arena: &ground,
        };
        f(&w, &scene)
    })
    .join()
    .expect("the sight thread")
}

fn clear(a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
    cold(move |w, scene| aim::line_clear(at_cm(w, a.0, a.1, a.2), at_cm(w, b.0, b.1, b.2), scene))
}

/// Of a grid of points `apart` centimetres apart across a box, how many in a
/// hundred the rim point has a clear line to.
fn seen_pct(x: (i32, i32), y: (i32, i32), z: (i32, i32), apart: usize) -> i32 {
    cold(move |w, scene| {
        let (ex, ey, ez) = summit::VIEW_EYE;
        let eye = at_cm(w, ex, ey, ez);
        let (mut seen, mut all) = (0, 0);
        for px in (x.0..=x.1).step_by(apart) {
            for py in (y.0..=y.1).step_by(apart) {
                for pz in (z.0..=z.1).step_by(apart) {
                    all += 1;
                    seen += i32::from(aim::line_clear(eye, at_cm(w, px, py, pz), scene));
                }
            }
        }
        seen * 100 / all
    })
}

/// **The look down**: from the rim point a third of the lake under the hole
/// is in sight past the stones of the climb, and three quarters of the great
/// fall's water under the far rim (measured 38 and 85; round 13's coil hid
/// more: 29 and 73). (A share of the view, not one line: any one line is
/// some stone's to stand in.)
#[test]
fn the_look_down_from_the_rim_point_is_clear() {
    let lake = seen_pct((-2500, 2500), (0, 0), (54500, 58500), 250);
    let fall = seen_pct((-1000, 1500), (2000, 14000), (58300, 58300), 250);
    println!("in sight from the rim point: {lake}% of the lake, {fall}% of the fall");
    assert!(lake >= 33, "only {lake}% of the lake");
    // 2026-12-24, the coordinator's ruling: with the one-minute climb laid
    // the way you came stands in the view (rests 5 and 6 are straight under
    // the point), which is worth seeing; measured 64.
    let least = if sim::underfall::seam::LAID { 62 } else { 75 };
    assert!(fall >= least, "only {fall}% of the fall");
}

/// The rim point is out over the open hole, with nothing under it.
#[test]
fn the_rim_point_is_over_the_hole() {
    let (x, _, z) = summit::VIEW_EYE;
    assert!(sim::underfall::rent::open_to_sky(x / 100, z / 100));
}

/// The head of the mountain's tall horn, a point just short of its east face
/// (the Shelf's table, `sim::shelf::peak`).
fn peak_head() -> (i32, i32, i32) {
    let top = sim::shelf::peak::PEAK[sim::shelf::peak::TALL - 1];
    (top.x + 800, top.top - 570, top.z)
}

/// **The mountain is on screen as the climber comes out**: stood on the exit
/// facing as the last hop leaves them (west), its head is inside the view and
/// nothing hides it. And the line to it from the rim point is clear of
/// everything solid (the lid's drawn trees, which are not solids, hide it
/// there on screen: `docs/world/top14`).
#[test]
fn the_mountain_is_in_sight() {
    let from_the_exit = cold(|w, scene| {
        let exit = course::course().exit;
        let mut players = *scene.players;
        players[0].pos = at_cm(w, exit.at.0, exit.top, exit.at.1);
        let scene = aim::Scene {
            players: &players,
            ..*scene
        };
        let (x, y, z) = peak_head();
        // West: half a turn from +x. A 45 degree cone.
        let look = Input::looking_at(0, 0x8000, 0);
        let head = at_cm(w, x, y, z);
        aim::on_screen(0, look, head, Fx::ratio(125, 1000), &scene)
            && aim::line_clear(at_cm(w, exit.at.0, exit.top + 160, exit.at.1), head, &scene)
    });
    assert!(from_the_exit, "not seen from the exit");
    assert!(
        clear(summit::VIEW_EYE, peak_head()),
        "not in sight from the rim point"
    );
}

/// **The top is rock**: thirteen solids (the mountain is the Shelf's), none of them a box.
#[test]
fn the_top_is_thirteen_rocks() {
    let s = summit::solids();
    assert_eq!(s.len(), 13);
    for b in &s {
        assert!(!matches!(b.shape, Shape::Box), "a box on the top");
    }
}
