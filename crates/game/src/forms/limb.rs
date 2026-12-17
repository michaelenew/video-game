//! **The Underfall's trees as columns, drawn** (`sim::underfall::columns`):
//! the boards that spiral up a giant's trunk and the perch at the top. A board
//! is a shelf of bracket fungus growing out of the bark, and the perch a broad
//! one, not the grey hexagon a log makes.
//!
//! The shelf is a rounded fan in the box's own coordinates, its outline a
//! superellipse with a few lobes, its top at the box's top (less a few
//! centimetres at the rim, so a body stands on the middle). Its top is banded
//! like a bracket fungus's growth, dark in the middle and pale at the rim: the
//! pale margin is the mark that makes the spiral read as "climb" from the
//! ground in cave light. Its inner end is in the trunk and hidden.
//!
//! Which box is which is [`board_form`]: the column boards and their necks, and
//! the perches, read from the same `columns()` the simulation builds them from.

use bevy::prelude::*;
use look::Palette;
use sim::arena::Solid;
use sim::underfall::columns;

use super::Kit;
use super::growth::lift;
use crate::shapes::hash01;

/// **Which of the trees' boards is this solid**: [`super::Form::Limb`] for a
/// board or a neck, [`super::Form::Perch`] for a perch, `None` for any other.
pub fn board_form(s: &Solid) -> Option<super::Form> {
    static BOARDS: std::sync::OnceLock<Vec<(Solid, super::Form)>> = std::sync::OnceLock::new();
    BOARDS
        .get_or_init(|| {
            let mut out = Vec::new();
            for c in columns::columns() {
                for b in &c.boards {
                    let form = if b.perch {
                        super::Form::Perch
                    } else {
                        super::Form::Limb
                    };
                    out.push((columns::board_solid(c, b), form));
                    if b.perch {
                        // The neck a perch stands on: a board as the others are.
                        let r = columns::trunk_radius(&c.tree, b.top);
                        let neck = columns::Board {
                            perch: false,
                            out: r + columns::DEPTH,
                            ..*b
                        };
                        out.push((columns::board_solid(c, &neck), super::Form::Limb));
                    }
                }
            }
            out
        })
        .iter()
        .find(|(b, _)| b == s)
        .map(|&(_, f)| f)
}

/// **A shelf of fungus** (a board, or a perch if `perch`), in the box's own
/// coordinates: `size.x` its length (the trunk's end at `-x/2`), `size.z` its
/// width, `size.y` its thickness, its top at `+size.y/2`.
pub fn shelf(kit: &mut Kit, size: Vec3, seed: u32, perch: bool, p: &Palette, near: bool) {
    let from = kit.len();
    let half = size * 0.5;
    let (h, w) = (half.x, half.z);
    let sides = match (perch, near) {
        (true, true) => 24,
        (true, false) => 12,
        (false, true) => 16,
        (false, false) => 8,
    };
    let lobes = if perch { 5.0 } else { 3.0 };
    let amp = if perch { 0.10 } else { 0.07 };
    let phase = hash01(seed, 1, 301) * std::f32::consts::TAU;
    // The rim's outline, a share of its size: never past one (the box).
    let m = |a: f32| 1.0 - amp * (0.5 + 0.5 * (lobes * a + phase).sin());
    // A superellipse at a bearing, `a` round: its corners worn round.
    let plan = |a: f32, s: f32| -> Vec2 {
        let (c, sn) = (a.cos(), a.sin());
        // A squarer outline than a shelf's usual: the corners of the box stand
        // on fungus, not on air (|x|^P, P about 8).
        let f = |v: f32| v.signum() * v.abs().powf(0.25);
        Vec2::new(h * f(c), w * f(sn)) * (m(a) * s)
    };
    // Heights at a ring's share `s` (0 middle, 1 rim): the top sinks at the
    // rim by a little, the foot rises toward it.
    let droop: f32 = if perch { 0.08f32 } else { 0.04 };
    let droop = droop.min(half.y * 0.5);
    let top = |s: f32| half.y - droop * s;
    let lift_at = |s: f32| size.y * 0.55 * s * s;
    let bottom = |s: f32| -half.y + lift_at(s);
    let rings = [0.15f32, 0.4, 0.7, 1.0];
    let tau = std::f32::consts::TAU;
    let pt = |s: f32, y: f32, k: usize| {
        let a = k as f32 / sides as f32 * tau;
        let q = plan(a, s);
        Vec3::new(q.x, y, q.y)
    };
    let rim_normal = |k: usize, up: f32| {
        let a = k as f32 / sides as f32 * tau;
        Vec3::new(a.cos() * (1.0 - up), up, a.sin() * (1.0 - up)).normalize_or(Vec3::Y)
    };
    // The top: the middle fan, then bands out to the rim.
    let centre_top = Vec3::new(0.0, top(0.0), 0.0);
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        let p0 = centre_top;
        let p1 = pt(rings[0], top(rings[0]), k);
        let p2 = pt(rings[0], top(rings[0]), k1);
        let n = Vec3::Y;
        kit.smooth_poly(
            &[p0, p1, p2],
            &[n, n, n],
            &[
                look::fallen::shelf_top(p, 0.0),
                look::fallen::shelf_top(p, rings[0]),
                look::fallen::shelf_top(p, rings[0]),
            ],
        );
    }
    for j in 0..rings.len() - 1 {
        let (s0, s1) = (rings[j], rings[j + 1]);
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let q = [
                pt(s0, top(s0), k),
                pt(s0, top(s0), k1),
                pt(s1, top(s1), k1),
                pt(s1, top(s1), k),
            ];
            let up = |s: f32| (1.0 - 0.5 * s).clamp(0.0, 1.0);
            let nrm = [
                rim_normal(k, up(s0)),
                rim_normal(k1, up(s0)),
                rim_normal(k1, up(s1)),
                rim_normal(k, up(s1)),
            ];
            // The rim's last band is the pale margin.
            let col = |s: f32| {
                if s >= 1.0 {
                    look::fallen::shelf_margin(0.0)
                } else {
                    look::fallen::shelf_top(p, s)
                }
            };
            kit.smooth_poly(&q, &nrm, &[col(s0), col(s0), col(s1), col(s1)]);
        }
    }
    // The underside: a fan from its middle out to the rim, dark, and the
    // rim's edge up to the top at the outline.
    let under = look::fallen::shelf_under(p);
    let centre_bottom = Vec3::new(0.0, bottom(0.0), 0.0);
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        let p1 = pt(rings[0], bottom(rings[0]), k);
        let p2 = pt(rings[0], bottom(rings[0]), k1);
        kit.smooth_poly(
            &[centre_bottom, p2, p1],
            &[-Vec3::Y; 3],
            &[under, under, under],
        );
    }
    for j in 0..rings.len() - 1 {
        let (s0, s1) = (rings[j], rings[j + 1]);
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let q = [
                pt(s0, bottom(s0), k),
                pt(s0, bottom(s0), k1),
                pt(s1, bottom(s1), k1),
                pt(s1, bottom(s1), k),
            ];
            let nrm = [-Vec3::Y; 4];
            kit.smooth_poly(&q, &nrm, &[under; 4]);
        }
    }
    // The edge: the rim's top down to its underside, all the way round.
    for k in 0..sides {
        let k1 = (k + 1) % sides;
        let q = [
            pt(1.0, top(1.0), k),
            pt(1.0, top(1.0), k1),
            pt(1.0, bottom(1.0), k1),
            pt(1.0, bottom(1.0), k),
        ];
        let n0 = rim_normal(k, 0.0);
        let n1 = rim_normal(k1, 0.0);
        let margin = look::fallen::shelf_margin(0.0);
        kit.smooth_poly(&q, &[n0, n1, n1, n0], &[margin, margin, under, under]);
    }
    lift(kit, from, p);
    // A faint glow on the upward faces: the ambient gain rides in the vertex
    // alpha (`Palette::bounce`), lifted a little more where the sky is seen.
    kit.recolour(from, |_, n, c| {
        if n.y > 0.5 {
            [c[0], c[1], c[2], (c[3] * 1.35).min(1.5)]
        } else {
            c
        }
    });
}
