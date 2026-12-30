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
    let recruit = hunter(RECRUIT);
    let dace = hunter(DACE);
    let maren = hunter(MAREN);
    let (id, eye, at) = match w.frame {
        0..=178 => {
            let k = ease(w.frame as f32 / 178.);
            (
                0,
                mix(
                    relative(cart, -24., 15., 4.),
                    relative(recruit, -4., 1.5, 2.),
                    k,
                ),
                mix(relative(cart, 16., 0., 0.), mix(recruit, cart, 0.2), k),
            )
        }
        179..=345 => (1, relative(dace, 1.6, 1.3, 5.5), mix(dace, maren, 0.13)),
        346..=465 => (2, relative(maren, 3., 0.4, -3.5), maren),
        466..=655 => (
            3,
            relative(recruit, -3.9, 1.1, -4.),
            mix(recruit, dace, 0.14),
        ),
        _ => {
            // Keep the cart and the waiting party on opposite sides
            // of the road as the Recruit draws level with the haulers.
            let k = ease((w.frame as f32 - 720.) / 175.);
            (
                4,
                add(recruit, mix([4.5, 2.85, 9.], [11., 3.35, 5.5], k)),
                add(mix(recruit, dace, 0.16 + 0.21 * k), [0., -0.15, 0.]),
            )
        }
    };
    Shot { id, eye, at }
}

fn sweep(w: &World) -> Shot {
    let hunter = |i: usize| add(point(w.players[i].pos), [0., 1.2, 0.]);
    let at = mix(hunter(REAVER), hunter(DACE), 0.50);
    let arc = ease((w.frame as f32 - 928.) / (1005. - 928.));
    Shot {
        id: 4,
        at,
        eye: add(at, mix([2., 11., 22.], [0., 10., 16.], arc)),
    }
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
        // Pick up Dace and the Recruit where the last bend left them.
        // The Reaver breaks ranks. Show what she sees before naming it.
        0..=72 => shot(0, mix(hunter(DACE), recruit, 0.46), [12., 0.8, -0.5]),
        73..=191 => {
            let p = hunter(REAVER);
            Shot {
                id: 28,
                eye: add(p, [4.2, 2.3, 5.5]),
                at: mix(p, root, 0.47),
            }
        }
        192..=261 => shot(29, add(root, [0., 0.62, 0.]), [1.7, 0.72, 3.4]),
        262..=376 => shot(
            30,
            mix(hunter(REAVER), add(root, [0., 0.6, 0.]), 0.52),
            mix([12., 2.8, 3.], [7.6, 1.5, 2.], arc(262, 322)),
        ),
        377..=452 => shot(
            1,
            mix(hunter(REAVER), add(root, [0., 6., 0.]), 0.56),
            mix([11., 4., 6.], [18., 5., 10.], arc(378, 419)),
        ),
        453..=594 => shot(
            21,
            mix(hunter(GUNNERS[1]), add(root, [0., 5., 0.]), 0.27),
            [19., 8., -10.],
        ),
        595..=670 => shot(
            2,
            mix(hunter(DACE), plate(10), 0.5),
            mix([14., 8., -13.], [8., 4., -7.], arc(614, 687)),
        ),
        // The near flank of the shell hides one hunter in any
        // broadside view. Go with Dace's blade, then cross to the
        // Reaver trying to jump the roll. Keep the hit and landing.
        671..=773 => shot(
            20,
            add(mix(hunter(DACE), hunter(REAVER), 0.48), [0., -0.05, 0.]),
            mix([7., 4., -7.], [4., 2.7, -6.], arc(671, 720)),
        ),
        774..=932 => {
            let at = mix(
                add(hunter(REAVER), [0., -0.05, 0.]),
                [-103., 193., 314.],
                0.18,
            );
            Shot {
                id: 3,
                eye: add(at, mix([-11., 2., 5.], [-8., 0.45, 3.], arc(774, 854))),
                at: add(at, [0., 0.6, 0.]),
            }
        }
        // Hold both hunters across the path of the sweep. Cut on the
        // Reaver clearing it to see the edge meet Dace's sword.
        933..=1005 => sweep(w),
        1006..=1039 => {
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
        1040..=1163 => shot(
            19,
            mix(hunter(REAVER), add(root, [0., 28., 0.]), 0.42),
            [27., 10., -19.],
        ),
        // The first opening is unsafe. The Reaver leads the roll off
        // the line and the next overhead comes down towards the gunner.
        1164..=1296 => shot(22, mix(hunter(REAVER), plate(PLATE), 0.5), [5., 3., 10.]),
        1297..=1441 => shot(
            23,
            mix(
                hunter(REAVER),
                plate(GRIPPED),
                0.43 - 0.30 * arc(1375, 1404),
            ),
            [-1., 6., 16.],
        ),
        1442..=1503 => shot(
            24,
            mix(hunter(GUNNERS[1]), add(root, [0., 22., 0.]), 0.36),
            [20., 5., 9.],
        ),
        1504..=1632 => shot(
            5,
            mix(hunter(ELEMENTALIST), plate(GRIPPED), 0.5),
            [11., 8., -11.],
        ),
        1633..=1709 => shot(6, mix(hunter(REAVER), plate(PLATE), 0.62), [15., 11., -14.]),
        1710..=1809 => shot(7, mix(hunter(BLOOD), plate(PLATE), 0.67), [15., 8., -14.]),
        1810..=1956 => shot(8, mix(cart, plate(GRIPPED), 0.50), [12., 18., 0.]),
        // The lash holds through the first jolts. Establish the scale
        // of the tow before returning to the mast for the harder tug.
        1957..=2119 => deck(
            9,
            [-5.6, 3.3, 4.5],
            mix(recruit, add(cart, [0., 2., 0.]), 0.32),
        ),
        2120..=2319 => shot(10, mix(cart, root, 0.45), [64., 24., 10.]),
        2320..=2383 => deck(11, [-9., 4., -4.], mix(cart, root, 0.13)),
        2384..=2571 => {
            // Both takes use this exact shot. Pull back past the stern
            // to hold the landing even when the Recruit leaves the cart.
            let pull = arc(2440, 2568);
            let from = mix([-5.6, 3.3, 4.5], [-14., 10., 22.], pull);
            let aim = mix([-3.5, 2.5, 0.], [-14., 1.4, 1.], pull);
            let centre = deck(9, aim, cart).eye;
            deck(25, from, centre)
        }
        // One more apparently ordinary beat over the hunters' heads.
        // Cut on the shock, before the tow runs behind the near grove.
        2572..=2665 => deck(
            31,
            [-9., 4.7, 4.],
            mix(
                add(cart, [1., 4., -19.]),
                [-133., 201., 153.],
                arc(2603, 2655),
            ),
        ),
        // Cross the bank broadside from the first trees going over.
        // Let the moving ridge catch and overtake the camera.
        2666..=2909 => {
            let s = w.heave.head().sub(Fx::from_int(55)).max(Fx::ZERO);
            let front = point(heave::along(heave::BODY_LINE, s).0);
            let k = arc(2666, 2909);
            Shot {
                id: 12,
                eye: mix([-68., 198., -1.], [-106., 205., -6.], k),
                at: mix(
                    [-18., 201., -47.],
                    [front[0], 207., front[2]],
                    0.12 + 0.84 * k,
                ),
            }
        }
        2910..=3079 => {
            let k = arc(2910, 3079);
            shot(
                32,
                mix([-96., 194., 51.], [-143., 197., 38.], k),
                mix([190., 108., 85.], [212., 145., 93.], k),
            )
        }
        // Return to the crew. Then look over the bow as the lure
        // itself draws back against the sky.
        3080..=3172 => aboard(33, [-55, 43, -32], [8, 30, 0]),
        3173..=3219 => {
            let raised = mix(root, plate(quarry::PLATES - 1), 0.72);
            deck(26, [4., 3.9, -2.4], add(raised, [0., 2.5, 0.]))
        }
        // Keep the raised tip in silhouette through the instant of contact.
        // The first fracture should begin directly under the plate.
        3220..=3297 => {
            let k = arc(3240, 3288);
            Shot {
                id: 13,
                eye: mix([-42., 207., 92.], [-39., 216., 91.], k),
                at: mix([-75., 203., 62.], [-73., 188., 61.], k),
            }
        }
        // Look down the unbroken contour of the plates below the falling
        // shelves. Hold long enough for the opposite bank to give.
        3298..=3362 => {
            let k = arc(3298, 3362);
            shot(
                35,
                mix([-56., 190., 52.], [-55., 183., 46.], k),
                mix([77., 115., 29.], [86., 135., 36.], k),
            )
        }
        // Hold the lower angle. The mast hides the second swing from above.
        3363..=3461 => aboard(14, [5, 42, -60], [4, 33, 0]),
        // Follow the remaining iron into the breach.
        3462..=3579 => {
            let k = arc(3462, 3579);
            shot(
                15,
                mix([-75., 183., 87.], [-67., 177., 69.], k),
                mix([66., 91., 23.], [81., 113., 17.], k),
            )
        }
        3580..=3699 => shot(
            34,
            mix(cart, [-52., 155., 48.], 0.29),
            mix([18., 61., 26.], [32., 69., 9.], arc(3580, 3699)),
        ),
        // The surviving rope now points down. Give its angle a beat on
        // deck, then hold the pit edge and the runners in the same shot.
        3700..=3889 => deck(
            27,
            [4., 6.5, -6.5],
            mix(cart, point(w.cart.at(sim::cart_shape::NOSE)), 0.67),
        ),
        3890..=3999 => shot(16, mix(cart, [-48., 177., 40.], 0.16), [18., 14., 10.]),
        // Across the deck, keep the descending paw and loaded pivot together.
        _ => aboard(17, [26, 60, 95], [16, 33, 9]),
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

// Bushes and turning crowns still need a moving review. For the fixed
// trees, reject a tow shot whose centre crosses the bulk of a canopy.
// Use actual root heights. A clear trunk alone misses the elevated lens.
fn crossing_crown(eye: Point, aim: Point, include_groves: bool) -> Option<usize> {
    use sim::underfall::{bowl, root};
    struct Crown {
        base: Point,
        height: f32,
        radius: f32,
    }
    static WOOD: std::sync::OnceLock<Vec<Crown>> = std::sync::OnceLock::new();
    let trees = WOOD.get_or_init(|| {
        let land = sim::atlas::underfall();
        // The giant and its four leaders rise from the buried shoulder,
        // separate from the numbered grove trees. Height of the central
        // crown matches the tree planted in game/src/bowl_trees.rs.
        let (x, z) = root::AXIS;
        let stems = bowl::leaders()
            .map(|(x, z, r, _, h)| (x, z, r, h))
            .chain([(x, z, bowl::GIRTH, 25500)])
            .map(|(x, z, r, h)| Crown {
                base: [x as f32, bowl::SHOULDER as f32, z as f32].map(|v| v / 100.),
                height: h as f32 / 100.,
                radius: r as f32 / 100.,
            });
        bowl::TREES
            .iter()
            .map(|&(x, z, h, r)| {
                let mut p = V3::new(Fx::ratio(x, 100), Fx::from_int(500), Fx::ratio(z, 100));
                p.y = land.relief_at(p);
                Crown {
                    base: point(p),
                    height: h as f32 / 100.,
                    radius: r as f32 / 100.,
                }
            })
            .chain(stems)
            .collect()
    });
    let first = if include_groves { 0 } else { bowl::TREES.len() };
    let (dx, dz) = (aim[0] - eye[0], aim[2] - eye[2]);
    let length2 = (dx * dx + dz * dz).max(1e-6);
    trees[first..]
        .iter()
        .position(|tree| {
            let (x, z) = (tree.base[0] - eye[0], tree.base[2] - eye[2]);
            let t = ((x * dx + z * dz) / length2).clamp(0., 1.);
            let height = eye[1] + (aim[1] - eye[1]) * t - tree.base[1];
            if !(0.0..=tree.height * 1.1).contains(&height) {
                return false;
            }
            let radius = if height > tree.height * 0.36 {
                tree.height * 0.40
            } else {
                tree.radius * 1.25
            };
            (x - t * dx).hypot(z - t * dz) < radius
        })
        .map(|i| first + i)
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
    let approaching = tape.start.scene == Some(sim::replay::Scene::Approach);
    let direct = if approaching { march } else { shot };
    let mut shots = vec![direct(&start)];
    // Begin tracking the wide angle five ticks before the cut. This
    // preserves its approach velocity while the close shot runs out.
    let mut lead = Vec::new();
    let end = tape.play(&mut Unfed, |_, _, w| {
        if !approaching && (928..=932).contains(&w.frame) {
            lead.push(sweep(w));
        }
        shots.push(direct(w))
    })?;
    let arrived = if approaching {
        column::arrived(&end)
    } else {
        end.into_the_pit() && end.frame == 4088
    };
    if tape.matched(&end) != Some(true) || !arrived {
        return Err("the track requires a verified approach or recorded fall".into());
    }
    let mut track = String::new();
    let mut largest = 0f32;
    // Decelerate the lateral move after the loose rider lands.
    // Hold the eye short of the branches while the cart pulls away.
    let mut eyes: Vec<Point> = Vec::new();
    let mut prev = None;
    for (frame, framing) in shots.iter().enumerate() {
        // Ease tracking noise with a symmetric window, never across a cut.
        let (mut eye, mut at, mut n) = ([0.; 3], [0.; 3], 0.);
        let start = frame.saturating_sub(7);
        let window = &shots[start..(frame + 8).min(shots.len())];
        let pre = lead.iter().skip(start.saturating_sub(928));
        for q in pre.chain(window) {
            if q.id == framing.id {
                n += 1.;
                eye = mix(eye, q.eye, 1. / n);
                at = mix(at, q.at, 1. / n);
            }
        }
        eyes.push(eye);
        if !approaching && (2501..=2571).contains(&frame) {
            let dt = (frame - 2500).min(16) as f32;
            let t = 2500. + dt - dt * dt / 32.;
            let i = t as usize;
            eye = mix(eyes[i], eyes[i + 1], t - i as f32);
            at = add(
                at,
                mix([0.; 3], [0., -0.7, 1.7], ease((frame - 2500) as f32 / 71.)),
            );
        }
        if approaching
            && matches!(framing.id, 0 | 3)
            && let Some(tree) = crossing_grove(eye, at)
        {
            return Err(format!("camera crosses tree {tree} at tick {frame}"));
        }
        if let Some(tree) = crossing_crown(eye, at, !approaching && frame >= 2572) {
            return Err(format!(
                "camera crosses the crown or trunk of tree {tree} at tick {frame}"
            ));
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
