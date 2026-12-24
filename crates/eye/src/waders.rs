//! **The wading herd, whole**: legs, body, neck, head and bill, posed by the
//! game's own function of the snapshot (`view::waders::pose`) on its own two
//! skeletons, in its own plumage colours. The game grows a skin over these
//! bones; here each bone's box is drawn. As one box a body (the hit box) an
//! adult was a 3.6 m pillar to tester after tester.

use sim::critter::Critter;
use sim::species::Species;
use sim::species::lakestilts::Mood;
use sim::{Fx, V3};

use crate::raster::{Canvas, V, add, dot, scale, sub};
use crate::scene::{f, obox};

fn v3(p: V3) -> V {
    [f(p.x), f(p.y), f(p.z)]
}

/// One of the herd. Answers how tall it stands, metres.
pub(crate) fn draw(cv: &mut Canvas, c: &Critter, sp: &Species, mood: Mood, slot: usize) -> f32 {
    let cue = view::waders::cue(c, sp, mood, 0.0, slot);
    let pose = view::waders::pose(&cue);
    let (bones, _) = view::waders::of(cue.young);
    let rig = sim::beast::Rig::build(bones, V3::ZERO, Fx::ZERO, &pose);
    let size = view::waders::scale(c, sp, slot);
    let (sn, cs) = (c.yaw as f32 / 65536.0 * std::f32::consts::TAU).sin_cos();
    let foot = v3(c.pos);
    let turn = |p: V| {
        [
            (p[0] * cs - p[2] * sn) * size,
            p[1] * size,
            (p[0] * sn + p[2] * cs) * size,
        ]
    };
    let mut top = 0.0f32;
    for part in 0..bones.part_count() {
        let sh = bones.shape(part);
        if sh.hollow {
            continue;
        }
        let half = Fx::ratio(1, 2);
        let mid = sh.min.add(sh.max).scale(half);
        let h = sh.max.sub(sh.min).scale(half);
        let w = |l: V3| turn(v3(rig.part_to_world(part, l)));
        let c0 = w(mid);
        let at = add(foot, c0);
        let d = sub(at, cv.eye);
        // Never thinner than a pixel: the game's screen has three times as
        // many, and shows a leg where this would show a body hung in the air.
        let least = 0.55 * dot(d, d).sqrt() / cv.focal;
        let axis = |p: V3| {
            let a = sub(w(p), c0);
            let long = dot(a, a).sqrt();
            if long > 1e-4 && long < least {
                scale(a, least / long)
            } else {
                a
            }
        };
        let hx = axis(V3::new(mid.x.add(h.x), mid.y, mid.z));
        let hy = axis(V3::new(mid.x, mid.y.add(h.y), mid.z));
        let hz = axis(V3::new(mid.x, mid.y, mid.z.add(h.z)));
        obox(cv, at, hx, hy, hz, look::waders::part_rgb(part, cue.young));
        top = top.max(c0[1] + hx[1].abs() + hy[1].abs() + hz[1].abs());
    }
    top
}
