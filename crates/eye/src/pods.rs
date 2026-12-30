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

/// Folded on the bough, spread in the wind once caught. The eight lobes
/// read from below as well as above, like the two-sided mesh in game.
pub(crate) fn bloom(cv: &mut Canvas, pod: V, age: u16) {
    for w in BODY.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        prism(cv, add(pod, [0.0, y0, 0.0]), y1 - y0, r0, r1, 0.0, 8, LIT);
    }
    let [sx, sy, sz] = if age > 0 {
        look::pod::sail(age)
    } else {
        [1.; 3]
    };
    for k in 0..look::pod::PETALS {
        let yaw = k as f32 * std::f32::consts::TAU / look::pod::PETALS as f32 - age as f32 * 0.011;
        let point = |t, side| {
            let [x, y, z] = look::pod::petal_point(yaw, t, side);
            add(pod, [x * sx, y * sy, z * sz])
        };
        for j in 0..5 {
            let t = j as f32 / 5.;
            let a = point(t, -1.);
            let b = point(t, 1.);
            let c = point(t + 0.2, 1.);
            let d = point(t + 0.2, -1.);
            let n = unit(cross(sub(b, a), sub(d, a)));
            let tone = look::pod::petal_tone(t, 0.7);
            cv.tri_open(a, b, c, n, tone);
            cv.tri_open(a, c, d, n, tone);
        }
    }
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
        bloom(cv, pod, 0);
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
