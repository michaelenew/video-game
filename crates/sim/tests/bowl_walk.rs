//! **The bowl walked** on the joined map: the recruit and every mover over it
//! on foot.
//!
//! ```text
//! cargo test --release -p sim --test bowl_walk -- --nocapture
//! ```

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::underfall::bowl;
use sim::{Class, Fx, Input, V3, World, valley};

type P = (f64, f64);

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// A walker: a class, or the recruit.
#[derive(Clone, Copy, Debug)]
enum Who {
    Recruit,
    Of(Class),
}

fn walkers() -> Vec<Who> {
    std::iter::once(Who::Recruit)
        .chain(MOVERS.into_iter().map(Who::Of))
        .collect()
}

fn world(who: Who) -> World {
    let class = match who {
        Who::Of(c) => c,
        Who::Recruit => Class::Champion,
    };
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    if matches!(who, Who::Recruit) {
        w.players[0].kit = sim::salvage::Carry::novice();
    }
    w
}

/// Where the fighter's feet are, on the map.
fn feet(w: &World) -> (P, f64) {
    let p = w.players[0].pos.add(w.map_origin());
    ((f(p.x), f(p.z)), f(w.players[0].pos.y))
}

fn put(w: &mut World, at: P) {
    let o = w.map_origin();
    let mut pos = V3::new(q(at.0).sub(o.x), Fx::from_int(400), q(at.1).sub(o.z));
    pos.y = w.terrain().ground_under(pos);
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = true;
}

/// One frame toward a point: forward, a hop now and then, and a side step
/// while `aside` runs.
fn step(w: &mut World, goal: P, frame: u32, aside: &mut u32) {
    let (here, _) = feet(w);
    let aim = sim::math::atan2_turns(q(goal.1 - here.1), q(goal.0 - here.0)).raw() as u16;
    let mut keys = Input::W;
    if *aside > 0 {
        *aside -= 1;
        keys |= if (frame / 600) % 2 == 0 {
            Input::A
        } else {
            Input::D
        };
    }
    if frame % 90 == 89 {
        keys |= Input::SPACE;
    }
    w.players[0].health = w.players[0].health.max(1000);
    w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
}

/// Walk from point to point; frames taken, or where it was held.
fn walk(who: Who, line: &[P]) -> Result<u32, String> {
    let mut w = world(who);
    put(&mut w, line[0]);
    let (mut frame, mut aside) = (0u32, 0u32);
    for &goal in &line[1..] {
        let (mut best, mut since) = (f64::MAX, frame);
        loop {
            let (here, y) = feet(&w);
            if y < f64::from(bowl::DATUM) / 100.0 - 10.0 {
                return Err(format!("fell at {here:?} on the way to {goal:?}"));
            }
            let d = (goal.0 - here.0).hypot(goal.1 - here.1);
            if d < 2.5 {
                break;
            }
            if d < best - 0.5 {
                (best, since) = (d, frame);
            } else if frame - since > 120 && aside == 0 {
                // Against something: go round it.
                aside = 40;
            }
            if frame - since > 900 || frame > 60 * 600 {
                return Err(format!("held at {here:?} ({y:.1}) on the way to {goal:?}"));
            }
            step(&mut w, goal, frame, &mut aside);
            frame += 1;
        }
    }
    Ok(frame)
}

fn m(p: (i32, i32)) -> P {
    (p.0 as f64 / 100.0, p.1 as f64 / 100.0)
}

fn legs() -> Vec<(&'static str, Vec<P>)> {
    let climb = m(bowl::CLIMB_OUT);
    let camp = m(bowl::CAMP);
    let tail = m(bowl::TAIL);
    let saddle = (575.0, 338.0);
    let rim = (-92.0, 68.0);
    // Round the south and west, from beside the new hole.
    let body: Vec<P> = bowl::BODY[1..].iter().map(|&p| m(p)).collect();
    let mut out_east = vec![climb, (-48.0, 535.0), (-48.0, 470.0), (10.0, 440.0)];
    out_east.extend(bowl::TRAIL.iter().rev().skip(5).map(|&p| m(p)));
    let mut drag = vec![tail];
    drag.extend(bowl::RUN[1..6].iter().map(|&p| m(p)));
    vec![
        ("climb-out to camp", vec![climb, camp]),
        (
            "camp to the mountain's foot",
            vec![camp, (-180.0, 585.0), (-322.0, 575.0)],
        ),
        (
            "climb-out to the tail's place",
            vec![climb, (-39.0, 537.0), (-37.0, 422.0), tail],
        ),
        (
            "climb-out to the new hole",
            vec![
                climb,
                (-39.0, 537.0),
                (-37.0, 422.0),
                (-32.0, 354.0),
                (-31.0, 172.0),
                (-31.0, 92.0),
            ],
        ),
        (
            "mountain to the new hole",
            vec![
                (-322.0, 540.0),
                (-285.0, 419.0),
                (-191.0, 247.0),
                (-125.0, 138.0),
                rim,
            ],
        ),
        ("the drag to the new hole's rim", drag),
        ("along the body's line", body),
        ("climb-out out by the east saddle", {
            out_east.push(saddle);
            out_east
        }),
        (
            "the upper ford, and back",
            vec![(-50.0, 726.0), (8.0, 743.0), (-50.0, 726.0)],
        ),
        (
            "the lower ford, and back",
            vec![(-54.0, 617.0), (-16.0, 655.0), (-54.0, 617.0)],
        ),
        (
            "into the deep of the river and out",
            vec![
                (-150.0, 770.0),
                (-130.0, 794.0),
                (-85.0, 812.0),
                (-56.0, 778.0),
                (-85.0, 752.0),
            ],
        ),
    ]
}

#[test]
fn every_leg_is_walked_by_everybody() {
    let mut failed = Vec::new();
    for (name, line) in legs() {
        let far: f64 = line
            .windows(2)
            .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
            .sum();
        let mut times = Vec::new();
        for who in walkers() {
            match walk(who, &line) {
                Ok(frames) => times.push((who, frames / 60)),
                Err(e) => failed.push(format!("{name}, {who:?}: {e}")),
            }
        }
        println!("{name}: {far:.0} m, seconds {times:?}");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

fn inside(p: P, poly: &[P]) -> bool {
    let mut r = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            r = !r;
        }
    }
    r
}

/// Straight out at the ridges from all round the middle, hopping, for forty
/// seconds each: nobody gets over the crest but by the saddle.
#[test]
fn nobody_gets_over_the_crest() {
    let crest: Vec<P> = bowl::CREST.iter().map(|c| m((c.0, c.1))).collect();
    let foot: Vec<P> = bowl::FOOT.iter().map(|&p| m(p)).collect();
    let mut over = Vec::new();
    let mut highest = 0.0f64;
    for who in walkers() {
        for k in 0..32 {
            let a = k as f64 * std::f64::consts::TAU / 32.0;
            let dir = (a.cos(), a.sin());
            let mut t = 0.0;
            while inside((dir.0 * t, 300.0 + dir.1 * t), &foot) {
                t += 5.0;
            }
            let start = (dir.0 * (t - 60.0), 300.0 + dir.1 * (t - 60.0));
            // The saddle is the way out.
            if (dir.0 * t - 480.0).hypot(300.0 + dir.1 * t - 318.0) < 150.0 {
                continue;
            }
            let mut w = world(who);
            put(&mut w, start);
            let goal = (dir.0 * 1200.0, 300.0 + dir.1 * 1200.0);
            let mut aside = 0;
            for frame in 0..60 * 40 {
                step(&mut w, goal, frame, &mut aside);
                let (here, y) = feet(&w);
                highest = highest.max(y - f64::from(bowl::DATUM) / 100.0);
                if !inside(here, &crest) {
                    over.push(format!(
                        "{who:?} at {:.0} degrees: {here:?}",
                        a.to_degrees()
                    ));
                    break;
                }
            }
        }
    }
    println!("the highest anybody got: {highest:.0} m over the floor");
    assert!(over.is_empty(), "{over:#?}");
}

/// **Nobody gets up the river's notch and over.** Every mover and the recruit,
/// forward with a jump at every landing (and weaving), from the foot of the
/// fall and both its banks, at headings up the water and either side of it,
/// for thirty seconds each.
///
/// Found 2026-12-26 by `examples/bowl_escape.rs`: from (-240, 885), walking
/// and jumping alone went up the fall and over a dry cut in the ridge at
/// about (-255, 939), 16 to 23 m up, which the thirty-two headings above
/// missed. The ridge stands whole behind the water now.
#[test]
fn nobody_gets_up_the_notch() {
    const STARTS: [P; 6] = [
        (-240.0, 885.0),
        (-228.0, 888.0),
        (-254.0, 882.0),
        (-232.0, 912.0),
        (-258.0, 906.0),
        (-246.0, 912.0),
    ];
    let mut over = Vec::new();
    let mut highest = 0.0f64;
    for who in walkers() {
        for start in STARTS {
            for goal_x in [-300.0, -262.0, -225.0] {
                for weave in 0..3u32 {
                    let mut w = world(who);
                    w.monsters = [None; sim::monster::MAX_MONSTERS];
                    put(&mut w, start);
                    let mut held = 0;
                    for frame in 0..60 * 30 {
                        let (here, y) = feet(&w);
                        let y = y - f64::from(bowl::DATUM) / 100.0;
                        highest = highest.max(y);
                        // Down the far side of the ridge, or on top of it.
                        if here.1 > 975.0 {
                            over.push(format!("{who:?} from {start:?}: at {here:?}, {y:.0} m"));
                            break;
                        }
                        let aim = sim::math::atan2_turns(q(1060.0 - here.1), q(goal_x - here.0))
                            .raw() as u16;
                        let mut keys = Input::W;
                        if weave > 0 {
                            let left = (frame / (45 * weave)) % 2 == 0;
                            keys |= if left { Input::A } else { Input::D };
                        }
                        if held == 0 && w.players[0].grounded {
                            held = 30;
                        }
                        // Held for the jump, then let go to press again.
                        if held > 1 {
                            keys |= Input::SPACE;
                        }
                        held = u32::saturating_sub(held, 1);
                        w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
                    }
                }
            }
        }
    }
    println!("the highest anybody got at the notch: {highest:.0} m over the floor");
    assert!(
        over.is_empty(),
        "{} got over: {:#?}",
        over.len(),
        &over[..over.len().min(6)]
    );
}
