//! **The seed pods on the great trunk's limbs** (`sim::glide`), as the game
//! draws them (`game::pod_stopgap`): a coral seed on a bent stalk from the
//! limb's end, gone while it grows back.

use look::pod::{BODY, LIT};
use sim::glide::{self, PODS};
use sim::{V3, World};

use crate::raster::{Canvas, V, add, cross, scale, sub, unit};
use crate::scene::{f, obox, prism};

const STALK: [f32; 3] = [0.36, 0.27, 0.17];

fn v3(p: V3) -> V {
    [f(p.x), f(p.y), f(p.z)]
}

pub(crate) fn draw(cv: &mut Canvas, world: &World, range: f32) {
    if !world.valley.on || !sim::underfall::is(world.arena) {
        return;
    }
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
        for w in BODY.windows(2) {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            prism(cv, add(pod, [0.0, y0, 0.0]), y1 - y0, r0, r1, 0.0, 8, LIT);
        }
        // The low fruit floats freely. Don't draw a straight, fifty-metre
        // tether to a branch that the player cannot reach from here.
        let Some(offset) = look::pod::bough(k) else {
            continue;
        };
        let tip = add(pod, offset);
        let top = add(pod, [0.0, BODY[BODY.len() - 1].1, 0.0]);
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
