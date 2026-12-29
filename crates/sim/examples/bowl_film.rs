//! Direct the recorded bowl take without changing a single input.
//! cargo run --release -p sim --example bowl_film -- bowl.replay take
use sim::{
    Fx, V3, World,
    breed::quarry,
    heave,
    replay::{Tape, Unfed},
    scene::*,
};
use std::{env, fmt::Write, fs};

type Point = [f32; 3];
fn point(p: V3) -> Point {
    [
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    ]
}
fn add(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}
fn mix(a: Point, b: Point, u: f32) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}
fn ease(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

#[derive(Clone, Copy)]
struct Shot {
    id: usize,
    eye: Point,
    at: Point,
}
/// Come down along the last stretch of the trail, behind the Recruit.
/// Cut to the two people speaking. Let the sledge pass the eye, then
/// follow on foot as the haulers stop at the site of the next take.
fn march(w: &World) -> Shot {
    let cart = point(w.cart.pos);
    let hunter = |i: usize| add(point(w.players[i].pos), [0., 1.3, 0.]);
    let (a, b) = w.cart.axes();
    let (a, b) = (point(a), point(b));
    let relative =
        |p: Point, x: f32, y: f32, z: f32| add(p, [a[0] * x + b[0] * z, y, a[2] * x + b[2] * z]);
    let progress = 190. - cart[0];
    let recruit = hunter(RECRUIT);
    let dace = hunter(DACE);
    let (id, eye, at) = if progress < 84. {
        let k = ease(progress / 80.);
        (
            0,
            mix(
                relative(cart, -43., 24., -3.),
                relative(recruit, -4.5, 1.7, -2.1),
                k,
            ),
            mix(
                relative(cart, 22., 0., 0.),
                mix(recruit, add(cart, [0., 2.4, 0.]), 0.6),
                k,
            ),
        )
    } else if progress < 147. {
        (
            1,
            relative(dace, 6.7, 2.1, 7.4),
            mix(dace, hunter(MAREN), 0.4),
        )
    } else if progress < 187. {
        (2, relative(cart, 5.2, 3.2, -14.2), add(cart, [0., 2.8, 0.]))
    } else if progress < 245. {
        let past_grove = ease((progress - 213.) / 23.);
        (
            3,
            mix(
                relative(cart, -15.5, 5.5, -4.5),
                relative(cart, -13.5, 3.7, 10.5),
                past_grove,
            ),
            relative(mix(dace, recruit, 0.4), 0., 0., -2.5 * (1. - past_grove)),
        )
    } else {
        (
            4,
            add(recruit, [1., 1.8, 4.3]),
            add(recruit, [-1.8, 0., -1.8]),
        )
    };
    Shot { id, eye, at }
}

fn shot(w: &World) -> Shot {
    let f = w.frame as usize;
    let cart = point(w.cart.pos);
    let hunter = |i: usize| add(point(w.players[i].pos), [0., 1.2, 0.]);
    let recruit = hunter(RECRUIT);
    let body = &w.bred.live[0];
    let root = point(body.pos());
    let plates = quarry::pieces(body);
    let plate = |i: usize| point(plates[i].at);
    let shot = |id, at, offset| Shot {
        id,
        at,
        eye: add(at, offset),
    };
    let arc = |from: usize, to: usize| ease((f as f32 - from as f32) / (to - from) as f32);
    let deck = |id, offset, at| {
        let (ahead, side) = w.cart.axes();
        let [x, y, z]: Point = offset;
        let a = point(ahead);
        let b = point(side);
        Shot {
            id,
            at,
            eye: add(cart, [a[0] * x + b[0] * z, y, a[2] * x + b[2] * z]),
        }
    };
    // Keep the gunners and the falling prow in the same deck frame,
    // including the pitch and roll measured by the simulation.
    let aboard = |id, from: [i32; 3], to: [i32; 3]| {
        let local = |[x, y, z]: [i32; 3]| {
            point(w.cart.at(V3::new(
                Fx::ratio(x, 10),
                Fx::ratio(y, 10),
                Fx::ratio(z, 10),
            )))
        };
        Shot {
            id,
            eye: local(from),
            at: local(to),
        }
    };
    match f {
        // Descend down the last stretch of the trail behind the crew.
        0..=118 => shot(
            0,
            mix(recruit, add(root, [0., 2., 0.]), 0.3),
            mix([36., 16., 35.], [20., 8., 23.], arc(0, 118)),
        ),
        119..=291 => shot(
            1,
            mix(recruit, add(root, [0., 6., 0.]), 0.55),
            [22., 11., -20.],
        ),
        292..=401 => shot(
            2,
            mix(hunter(DACE), plate(10), 0.5),
            mix([14., 8., -13.], [8., 4., -7.], arc(345, 418)),
        ),
        402..=504 => shot(20, mix(hunter(DACE), hunter(REAVER), 0.5), [6.93, 7., 4.]),
        505..=658 => shot(3, mix(hunter(MAREN), plate(10), 0.48), [0., 13.2, 22.]),
        // Hold both hunters across the path of the sweep. Cut on the
        // Reaver clearing it to see the edge meet Dace's sword.
        659..=736 => shot(
            4,
            mix(hunter(REAVER), hunter(DACE), 0.50),
            mix([2., 8., 22.], [0., 5., 15.], arc(659, 736)),
        ),
        737..=770 => {
            let tail = quarry::Tail::of(body);
            let kick = tail.repelled_at().map_or(0., |when| {
                let age = (tail.frame() - when) as f32;
                0.62 * (1. - (age / 20.).min(1.))
            });
            shot(
                18,
                add(hunter(DACE), [0., 0., -0.60]),
                [4.0 + kick, 3., 6.93],
            )
        }
        771..=894 => shot(
            19,
            mix(hunter(REAVER), add(root, [0., 28., 0.]), 0.42),
            [27., 10., -19.],
        ),
        895..=986 => shot(
            5,
            mix(hunter(ELEMENTALIST), plate(GRIPPED), 0.5),
            [12., 10., -14.],
        ),
        987..=1063 => shot(6, mix(hunter(REAVER), plate(PLATE), 0.62), [16., 12., -16.]),
        1064..=1163 => shot(7, mix(hunter(BLOOD), plate(PLATE), 0.67), [14., 7., -12.]),
        1164..=1310 => shot(8, mix(cart, plate(GRIPPED), 0.50), [15., 18., 10.]),
        1311..=1530 => deck(
            9,
            [-6., 3.5, 5.],
            mix(recruit, add(cart, [0., 2., 0.]), 0.5),
        ),
        1531..=1799 => shot(10, mix(cart, root, 0.51), [83., 45., 16.]),
        1800..=2100 => deck(11, [-11., 5., -5.], mix(cart, root, 0.16)),
        2101..=2399 => shot(12, mix(cart, root, 0.50), [72., 49., 46.]),
        // Establish the roof under the striking half, then cut to the drums.
        2400..=2620 => shot(
            13,
            mix(add(root, [0., 4., 0.]), [-69., 191., 63.], 0.55),
            [34., 28., 28.],
        ),
        2621..=2719 => aboard(14, [4, 85, -17], [0, 25, 0]),
        2720..=3220 => {
            // Follow the same moving crest the game's terrain uses. The
            // camera backs out to hold the curve between tail and mountain.
            let s = w.heave.head().sub(Fx::from_int(27)).max(Fx::ZERO);
            let front = point(heave::along(heave::BODY_LINE, s).0);
            let at = mix([-34., 192., 30.], [front[0], 198., front[2]], 0.73);
            shot(
                15,
                at,
                mix([38., 36., 52.], [144., 130., 164.], arc(2720, 3200)),
            )
        }
        3221..=3499 => shot(16, mix(cart, [-48., 177., 40.], 0.40), [33., 33., 14.]),
        _ => aboard(17, [80, 100, -60], [14, 26, 10]),
    }
}

// The collision tree is only a trunk. Keep a six metre horizontal
// margin around the central ray in both tracking shots where the old
// camera passed through crowns. Inspect the edges on film separately.
fn crossing_grove(eye: Point, at: Point) -> Option<usize> {
    let dx = at[0] - eye[0];
    let dz = at[2] - eye[2];
    let length2 = (dx * dx + dz * dz).max(1e-6);
    sim::underfall::bowl::TREES
        .iter()
        .position(|&(x, z, _, _)| {
            let x = x as f32 * 0.01 - eye[0];
            let z = z as f32 * 0.01 - eye[2];
            let t = ((dx * x + dz * z) / length2).clamp(0., 1.);
            (x - t * dx).hypot(z - t * dz) < 6.
        })
}

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let path = args.next().ok_or("expected bowl.replay and output stem")?;
    let stem = args.next().ok_or("expected output stem")?;
    let tape = Tape::from_text(&fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    let start = tape.world()?;
    if !start.roof_intact() {
        return Err("expected an intact upper bowl".into());
    }
    let approaching = tape.start.scene == Some(sim::replay::Scene::Column);
    let direct = if approaching { march } else { shot };
    let mut shots = vec![direct(&start)];
    let end = tape.play(&mut Unfed, |_, _, w| shots.push(direct(w)))?;
    let arrived = if approaching {
        column::arrived(&end)
    } else {
        end.into_the_pit() && end.frame == 3687
    };
    if tape.matched(&end) != Some(true) || !arrived {
        return Err("the track requires a verified approach or 61.45s fall".into());
    }
    let mut track = String::new();
    let mut largest = 0f32;
    let mut prev = None;
    for (frame, framing) in shots.iter().enumerate() {
        // Ease tracking noise with a symmetric window, never across a cut.
        let (mut eye, mut at, mut n) = ([0.; 3], [0.; 3], 0.);
        for q in &shots[frame.saturating_sub(7)..(frame + 8).min(shots.len())] {
            if q.id == framing.id {
                n += 1.;
                eye = mix(eye, q.eye, 1. / n);
                at = mix(at, q.at, 1. / n);
            }
        }
        if approaching
            && matches!(framing.id, 0 | 3)
            && let Some(tree) = crossing_grove(eye, at)
        {
            return Err(format!("camera crosses tree {tree} at tick {frame}"));
        }
        if let Some(Shot { id, eye: p, .. }) = prev
            && framing.id == id
        {
            largest = largest.max((0..3).map(|k| (eye[k] - p[k]).powi(2)).sum::<f32>().sqrt());
        }
        prev = Some(Shot {
            id: framing.id,
            eye,
            at,
        });
        let [x, y, z] = eye;
        let [u, v, w] = at;
        writeln!(track, "{x:.4} {y:.4} {z:.4} {u:.4} {v:.4} {w:.4}").unwrap();
    }
    fs::write(format!("{stem}.track"), track).map_err(|e| e.to_string())?;
    println!(
        "{} frames, max within-shot movement {:.2} m/tick",
        shots.len(),
        largest
    );
    Ok(())
}
