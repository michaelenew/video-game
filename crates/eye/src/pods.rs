//! **The seed pods on the great trunk's limbs** (`sim::glide`), as the game
//! draws them (`game::pod_stopgap`): a golden pear on a bent stalk from the
//! limb's end, gone while it grows back.

use sim::glide::{self, PODS};
use sim::underfall::root::LIMBS;
use sim::{V3, World};

use crate::raster::{Canvas, V, add, cross, scale, sub, unit};
use crate::scene::{f, obox, prism};

/// Its profile, `(radius, height)` about where the hands take it, metres.
const PEAR: [(f32, f32); 7] = [
    (0.02, -0.55),
    (0.42, -0.42),
    (0.55, -0.08),
    (0.40, 0.25),
    (0.20, 0.50),
    (0.14, 0.72),
    (0.02, 0.82),
];
/// The limb whose tip each hangs by.
const HANGS_FROM: [usize; PODS.len()] = [2, 0, 2];
const FRUIT: [f32; 3] = [0.95, 0.72, 0.22];
const STALK: [f32; 3] = [0.36, 0.27, 0.17];

fn v3(p: V3) -> V {
    [f(p.x), f(p.y), f(p.z)]
}

pub(crate) fn draw(cv: &mut Canvas, world: &World, range: f32) {
    if !world.valley.on || !sim::underfall::is(world.arena) {
        return;
    }
    let o = v3(world.map_origin());
    cv.cur = crate::words::of_material(sim::arena::Material::Wood);
    for k in 0..PODS.len() {
        if world.pods[k] != 0 {
            continue;
        }
        let pod = v3(glide::at(k, world.map_origin()));
        let d = sub(pod, cv.eye);
        if crate::raster::dot(d, d).sqrt() > range {
            continue;
        }
        for w in PEAR.windows(2) {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            prism(cv, add(pod, [0.0, y0, 0.0]), y1 - y0, r0, r1, 0.0, 8, FRUIT);
        }
        // Up from the pear, out to one side of the way a body jumps, and
        // down to the limb's end.
        let limb = &LIMBS[HANGS_FROM[k]];
        let n = limb.nodes[limb.nodes.len() - 1];
        let tip = sub(
            [n.x as f32 * 0.01, n.top as f32 * 0.01, n.z as f32 * 0.01],
            o,
        );
        let top = add(pod, [0.0, PEAR[PEAR.len() - 1].1, 0.0]);
        let flat = unit([pod[0] - tip[0], 0.0, pod[2] - tip[2]]);
        let mid = scale(add(tip, pod), 0.5);
        let knee = add(mid, [-flat[2] * 3.0, 5.0, flat[0] * 3.0]);
        for (a, b) in [(top, knee), (knee, tip)] {
            let along = scale(sub(b, a), 0.5);
            let side = unit(cross(along, [1.0, 0.0, 0.3]));
            let over = unit(cross(along, side));
            obox(
                cv,
                add(a, along),
                scale(side, 0.07),
                along,
                scale(over, 0.07),
                STALK,
            );
        }
    }
}
