//! **The dying hunter on the Underfall's wake ledge**, as the game draws them
//! (`crates/game/src/hunter.rs`): the pose is `view::hunter`'s, the colours
//! `look::hunter`'s, the place and what they point at the simulation's
//! (`sim::underfall::orders`). A box a bone, and the lantern beside them.

use sim::World;

use crate::raster::{Canvas, V, add, sub};
use crate::scene::{f, obox};

/// Where the lantern stands in the hunter's frame, metres, and where the
/// recruit's eyes are over the ground: the game's own (`game::hunter`).
const LANTERN: V = [0.56, 0.0, -0.22];
const EYES_UP: f32 = 1.6;

pub(crate) fn draw(cv: &mut Canvas, w: &World) {
    let v = |p: sim::V3| [f(p.x), f(p.y), f(p.z)];
    let map = |(x, y, z): (i32, i32, i32)| {
        let o = v(w.map_origin());
        sub([x as f32 / 100.0, y as f32 / 100.0, z as f32 / 100.0], o)
    };
    let at = v(sim::underfall::orders::hunter(w));
    let to = sub(map(sim::underfall::orders::POINTS_AT), at);
    // The hunter's frame: `+z` the flat way to what is pointed at.
    let turn = view::math::Quat::from_y(to[0].atan2(to[2]));
    let back = turn.conjugate();
    let spawn =
        sim::underfall::lip::SPAWN_X[0] as f32 - sim::underfall::orders::HUNTER.0 as f32 / 100.0;
    let lie = view::hunter::lie(
        w.frame as f32,
        back.rotate(to),
        back.rotate([spawn, EYES_UP, -2.0]),
    );
    let world = |p: V| add(turn.rotate(p), at);

    let bones = view::hunter::Lie::skeleton();
    let skin = lie.skin();
    for j in view::skeleton::JOINTS {
        let (mid, rot) = skin.box_of(&bones, j);
        let half = bones.bone(j).half;
        let axis = |k: usize| {
            let mut e = [0.0; 3];
            e[k] = half[k];
            turn.rotate(lie.turn.rotate(rot.rotate(e)))
        };
        let name = j.name().to_lowercase();
        let tone = if name.contains("head") || name.contains("hand") {
            [0.72, 0.58, 0.46]
        } else if ["foot", "thigh", "shin", "toe"]
            .iter()
            .any(|w| name.contains(w))
        {
            look::hunter::LEGS
        } else {
            look::class::colour(sim::scene::CLASSES[sim::scene::MAREN])
        };
        obox(cv, world(lie.place(mid)), axis(0), axis(1), axis(2), tone);
    }

    // The lantern: an iron foot and cap, the lit glass between.
    let mut part = |up: f32, half: V, tone: [f32; 3]| {
        let axis = |k: usize| {
            let mut e = [0.0; 3];
            e[k] = half[k];
            turn.rotate(e)
        };
        let mid = world(add(LANTERN, [0.0, up, 0.0]));
        obox(cv, mid, axis(0), axis(1), axis(2), tone);
    };
    let iron = look::hunter::LANTERN_IRON;
    part(0.018, [0.085, 0.018, 0.085], iron);
    part(
        0.11,
        [0.055, 0.075, 0.055],
        look::hunter::FLAME.map(|c| c * 3.0),
    );
    part(0.22, [0.08, 0.03, 0.08], iron);
}
