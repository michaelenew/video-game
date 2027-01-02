//! **The lights of the Underfall's one-minute climb**, drawn
//! (`sim::underfall::seam`, `sim::catch`; `docs/world/look21/climb`):
//!
//! - **A slab** says it rises before it is stood on: crystal set in its rim,
//!   a glow on its top edge, thin rays and motes going up from it. Under the
//!   feet it wakes, and light streams down from it while it rises.
//! - **A rest's crystal** is dark glass with an ember in its root until it is
//!   reached, the next one to reach breathes, and a lit one burns with a pool
//!   of its light on the rock.
//! - **A fighter the light has caught** is not drawn as a body: a streak of
//!   light goes where the simulation carries them, and gathers into the body
//!   at the end.
//! - **The stones between two rests** glow faintly once the first is lit.
//!
//! All of it is read off the snapshot (`World::lifts`, `Player::lit`,
//! `drawn`), so a rollback cannot make it flicker; what loops, loops by the
//! simulation's frame (the mesh's tag, `light.wgsl`). The colours and
//! strengths are `look::climb`. Built once when the place is first drawn,
//! and nothing is allocated after.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::MeshTag;
use look::climb as paint;
use sim::V3;
use sim::state::MAX_PLAYERS;
use sim::underfall::seam;

use crate::forms::{Kit, vnoise};
use crate::lightwell::{Light, Sheet};
use crate::shapes::hash01;

/// The great crystals' sizes, as `seam::lights` gives them, set the length
/// of each rest's longest shard: metres a unit of size.
const SHARD_PER_SIZE: f32 = 0.62;
/// The stones that have a burst after them.
const BURSTS: [usize; 3] = [1, 3, 5];
/// How much of a lit crystal's inner light the next one has.
const NEXT_WITHIN: f32 = 0.45;
/// The rests whose rim shows the way on.
const WAYS: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];
/// What a stone of the burst shows of its light far off, breathing, and the
/// metres from which and to which it comes up whole.
const STONE_IDLE: f32 = 0.35;
const STONE_NEAR: (f32, f32) = (9.0, 26.0);

/// What a mesh here is, said by the sort of each vertex (`light.wgsl`).
const GLOW: f32 = 0.0;
const MOTE: f32 = 1.0;
const STREAM: f32 = 2.0;
const MARK: f32 = 3.0;
/// The caught fighter's streak: a glow that gives way close to the eye.
const STREAK: f32 = 4.0;
/// A thread along the way a caught fighter has come.
const LINE: f32 = 6.0;
/// A light that runs along a row: each brightens in its turn (`light.wgsl`).
const RUN: f32 = 7.0;
/// The way come is kept this many frames, a length of it every `STEP`, and a
/// length fades out over them: two thirds of a second.
const KEPT: usize = 40;
const STEP: usize = 2;
const LENGTHS: usize = KEPT / STEP;

fn f(v: sim::Fx) -> f32 {
    v.to_f32_for_render()
}

fn v3(v: V3) -> Vec3 {
    Vec3::new(f(v.x), f(v.y), f(v.z))
}

fn m(cm: i32) -> f32 {
    cm as f32 * 0.01
}

/// **Is this box a rest's great crystal?** It is solid as it is, and drawn
/// here, inside the dark or lit shards, not by its material.
pub fn is_rest_crystal(solid: &sim::arena::Solid) -> bool {
    solid.material == sim::arena::Material::Crystal
        && seam::LAID
        && seam::solids().iter().any(|c| {
            c.max.y.sub(c.min.y) == solid.max.y.sub(solid.min.y)
                && c.max.x.sub(c.min.x) == solid.max.x.sub(solid.min.x)
        })
}

// ---------------------------------------------------------------------------
// The meshes.
// ---------------------------------------------------------------------------

/// A quad of glow: corners in order, each its strength.
fn quad(s: &mut Sheet, p: [Vec3; 4], a: [f32; 4], rgb: [f32; 3], sort: f32, param: f32) {
    let base = s.p.len() as u32;
    for (at, a) in p.into_iter().zip(a) {
        s.lit(at, Vec3::ZERO, rgb, a, [0.0, 0.0], [sort, param]);
    }
    // Both ways round: the material culls the backs.
    s.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    s.i.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
}

/// A speck: a soft disc square to the eye, `size` metres to its rim and never
/// under `least` pixels.
#[allow(clippy::too_many_arguments)]
fn speck(
    s: &mut Sheet,
    at: Vec3,
    size: f32,
    least: f32,
    rgb: [f32; 3],
    strength: f32,
    sort: f32,
    param: f32,
) {
    // A rest's mark stands in its crystal: drawn that far toward the eye.
    // And a run's light stands a little before the crystal it brightens.
    let pull = match sort.floor() {
        x if x == MARK => 1.2,
        x if x == RUN => 0.3,
        _ => 0.0,
    };
    let base = s.p.len() as u32;
    for uv in [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        s.lit(
            at,
            Vec3::new(size, least, pull),
            rgb,
            strength,
            uv,
            [sort, param],
        );
    }
    s.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A flat ring of glow about `centre`: from `r0` to `r1`, strengths at each.
#[allow(clippy::too_many_arguments)]
fn ring(
    s: &mut Sheet,
    centre: Vec3,
    (r0, a0): (f32, f32),
    (r1, a1): (f32, f32),
    rgb: [f32; 3],
    sort: f32,
    param: f32,
) {
    const N: usize = 24;
    let at = |k: usize, r: f32| {
        let t = std::f32::consts::TAU * k as f32 / N as f32;
        centre + Vec3::new(t.cos() * r, 0.0, t.sin() * r)
    };
    for k in 0..N {
        quad(
            s,
            [at(k, r0), at(k + 1, r0), at(k + 1, r1), at(k, r1)],
            [a0, a0, a1, a1],
            rgb,
            sort,
            param,
        );
    }
}

/// Which slab of the climb this box is, if it is one.
pub fn slab_of(solid: &sim::arena::Solid) -> Option<usize> {
    (seam::LAID && solid.material == sim::arena::Material::Rock)
        .then(|| {
            seam::slabs()
                .iter()
                .position(|d| d.solid.min == solid.min && d.solid.max == solid.max)
        })
        .flatten()
}

/// Slab `k`'s own number: its rock's outline and its seam come of it.
pub fn slab_seed(k: usize) -> u32 {
    k as u32 * 97 + 5
}

/// The thickest the seam of crystal in a slab's edge is, metres.
const SEAM_WIDE: f32 = 0.46;

/// **A slab's ragged edge and the seam in it**: the rock's own outline
/// (`forms::stone::slab`'s), and at each point of it how wide the crystal
/// stands there -- thick in three places, thin between, gone in some.
struct Edge {
    at: Vec<Vec3>,
    wide: Vec<f32>,
    /// The points where it is thickest: the crystals lean out there, and the
    /// veins run in from there.
    knots: [usize; 3],
}

impl Edge {
    fn of(h: f32, seed: u32) -> Edge {
        let rim = crate::forms::stone::broken_square(h, h, seed, true);
        // Finer than the rock's own corners, so that the seam can end.
        let mut at = Vec::new();
        for i in 0..rim.len() {
            let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
            let n = ((a.distance(b) / 0.3) as usize).max(1);
            for j in 0..n {
                let p = a.lerp(b, j as f32 / n as f32);
                at.push(Vec3::new(p.x, 0.0, p.y));
            }
        }
        let n = at.len();
        let knots: [usize; 3] = std::array::from_fn(|k| {
            let r = hash01(seed, k as u32, 41);
            ((k as f32 + 0.15 + 0.7 * r) / 3.0 * n as f32) as usize % n
        });
        let wide = (0..n)
            .map(|i| {
                let knot = knots
                    .iter()
                    .enumerate()
                    .map(|(k, &c)| {
                        let d = i.abs_diff(c).min(n - i.abs_diff(c)) as f32 / n as f32;
                        (1.0 - 0.22 * k as f32) * (-(d / 0.075).powi(2)).exp()
                    })
                    .fold(0.0, f32::max);
                let thin = vnoise(seed, i as f32 / 5.0, 0.0, 9);
                let bed = if thin > 0.34 { 0.05 + 0.08 * thin } else { 0.0 };
                (SEAM_WIDE * knot).max(bed)
            })
            .collect();
        Edge { at, wide, knots }
    }

    fn len(&self) -> usize {
        self.at.len()
    }

    /// Point `i` drawn in toward the middle by `by` metres.
    fn inward(&self, i: usize, by: f32) -> Vec3 {
        let p = self.at[i % self.len()];
        p * (1.0 - by / p.length().max(0.5))
    }

    fn out(&self, i: usize) -> Vec3 {
        self.at[i % self.len()].normalize_or(Vec3::X)
    }

    /// A vein from knot `k` in across the top: its points and widths.
    fn vein(&self, k: usize, seed: u32) -> [(Vec3, f32); 4] {
        let from = self.inward(self.knots[k], 0.2);
        let long = from.length() * (0.45 + 0.3 * hash01(seed, k as u32, 51));
        let way = -from.normalize_or(Vec3::X);
        let side = way.cross(Vec3::Y);
        std::array::from_fn(|j| {
            let t = j as f32 / 3.0;
            let kink = if j == 0 || j == 3 {
                0.0
            } else {
                0.5 * (hash01(seed, (k * 4 + j) as u32, 53) - 0.5)
            };
            (
                from + way * long * t + side * kink,
                0.13 * (1.0 - t) + 0.015,
            )
        })
    }
}

/// **A slab's crystal**: the seam in its rock's edge, a few unequal points
/// leaning out where it is thick, a vein or two running in, and shards
/// hanging under it. About the middle of its top.
fn slab_crystal(h: f32, seed: u32) -> Mesh {
    let edge = Edge::of(h, seed);
    let mut kit = Kit::new();
    let up = Vec3::Y * 0.015;
    for i in 0..edge.len() {
        let (a, b) = (edge.wide[i], edge.wide[(i + 1) % edge.len()]);
        if a + b <= 0.0 {
            continue;
        }
        let tone = 0.42 + 0.2 * hash01(seed, i as u32, 61);
        kit.poly(
            &[
                edge.inward(i, 0.02) + up,
                edge.inward(i + 1, 0.02) + up,
                edge.inward(i + 1, 0.02 + b) + up,
                edge.inward(i, 0.02 + a) + up,
            ],
            Vec3::Y,
            look::crystal::shard(0.1, tone, 0.8),
        );
        let drop = |w: f32| Vec3::Y * (0.05 + 0.4 * w);
        let (p, q) = (edge.inward(i, -0.01), edge.inward(i + 1, -0.01));
        kit.poly(
            &[p + up, q + up, q - drop(b), p - drop(a)],
            edge.out(i),
            look::crystal::shard(0.1, tone - 0.1, 0.6),
        );
    }
    for (k, &c) in edge.knots.iter().enumerate() {
        for j in 0..3u32 {
            let r = |n: u32| hash01(seed, k as u32 * 3 + j, n);
            let i = (c + edge.len() + j as usize * 2 - 2) % edge.len();
            let len = [0.85, 0.5, 0.32][(j as usize + k) % 3] * (0.75 + 0.4 * r(1));
            crate::crystal::shard(
                &mut kit,
                edge.inward(i, 0.16),
                (Vec3::Y * (0.6 + 0.6 * r(2)) + edge.out(i) * (0.5 + 0.4 * r(3))).normalize(),
                len,
                len * 0.17,
                0.15,
                seed ^ (k as u32 * 7 + j),
            );
        }
    }
    for k in 0..2 {
        let vein = edge.vein(k, seed);
        for w in vein.windows(2) {
            let ((a, wa), (b, wb)) = (w[0], w[1]);
            let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
            kit.poly(
                &[
                    a - side * wa + up,
                    b - side * wb + up,
                    b + side * wb + up,
                    a + side * wa + up,
                ],
                Vec3::Y,
                look::crystal::shard(0.1, 0.45, 0.8),
            );
        }
    }
    for k in 0..11u32 {
        let r = |n: u32| hash01(seed, k, n);
        let i = ((k as f32 + 0.5 * r(3)) / 11.0 * edge.len() as f32) as usize;
        let p = edge.at[i % edge.len()] * (0.35 + 0.45 * r(2));
        let len = 0.6 + 1.1 * r(4) * r(4);
        crate::crystal::shard(
            &mut kit,
            p - Vec3::Y * 0.55,
            Vec3::new(r(5) - 0.5, -1.6, r(6) - 0.5).normalize(),
            len,
            len * 0.14,
            0.3 * r(7),
            seed ^ (k + 31),
        );
    }
    kit.build()
}

/// **A slab's light**: the glow along its seam and veins, a thin ray up from
/// each knot of it, and the motes that rise from the edge. It waits dim and
/// breathing, and comes up whole under the feet.
fn slab_glow(h: f32, seed: u32) -> Mesh {
    let edge = Edge::of(h, seed);
    let mut s = Sheet::default();
    let idle = paint::SLAB_IDLE;
    let up = Vec3::Y * 0.04;
    // Never gone all round: the edge is read from far by this.
    let share = |i: usize| paint::SLAB_RIM * (0.45 + 0.55 * edge.wide[i % edge.len()] / SEAM_WIDE);
    for i in 0..edge.len() {
        let j = i + 1;
        let (a, b) = (share(i), share(j));
        for (from, to, inner, outer) in [(1.0, 0.1, 0.0, 1.0), (0.1, -0.5, 1.0, 0.0)] {
            quad(
                &mut s,
                [
                    edge.inward(i, from) + up,
                    edge.inward(j, from) + up,
                    edge.inward(j, to) + up,
                    edge.inward(i, to) + up,
                ],
                [a * inner, b * inner, b * outer, a * outer],
                paint::GLOW,
                GLOW,
                idle,
            );
        }
        let (p, q) = (edge.inward(i, -0.04), edge.inward(j, -0.04));
        quad(
            &mut s,
            [p, q, q - Vec3::Y * 0.6, p - Vec3::Y * 0.6],
            [a * 0.8, b * 0.8, 0.0, 0.0],
            paint::DEEP,
            GLOW,
            idle,
        );
    }
    for k in 0..2 {
        for w in edge.vein(k, seed).windows(2) {
            let ((a, wa), (b, wb)) = (w[0], w[1]);
            let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
            quad(
                &mut s,
                [
                    a - side * wa * 1.8 + up,
                    b - side * wb * 1.8 + up,
                    b + side * wb * 1.8 + up,
                    a + side * wa * 1.8 + up,
                ],
                [0.6; 4],
                paint::GLOW,
                GLOW,
                idle,
            );
        }
    }
    // The rays: from the three knots, and from across the widest gap.
    let across = (edge.knots[0] + edge.len() / 2) % edge.len();
    for (k, &i) in edge.knots.iter().chain([&across]).enumerate() {
        let foot = edge.inward(i, 0.15);
        let tall = Vec3::Y * paint::MOTE_RISE * [0.3, 0.24, 0.19, 0.26][k];
        for side in [Vec3::X, Vec3::Z] {
            let w = side * 0.3;
            let r = paint::SLAB_RAY;
            quad(
                &mut s,
                [foot - w, foot + w, foot + tall + w, foot + tall - w],
                [r, r, 0.0, 0.0],
                paint::GLOW,
                GLOW,
                idle,
            );
        }
    }
    let motes = (h * 18.0) as u32;
    for k in 0..motes {
        let r = |n: u32| hash01(seed ^ 0x51, k, n);
        let i = ((k as f32 + r(2)) / motes as f32 * edge.len() as f32) as usize;
        // Their beats spread evenly, so the column is never empty.
        let phase = (k as f32 * 0.618).fract().min(0.98);
        speck(
            &mut s,
            edge.inward(i, 0.05 + 0.25 * r(1)) + Vec3::Y * 0.1,
            0.08 + 0.05 * r(3),
            2.8,
            if r(4) > 0.7 { paint::CORE } else { paint::GLOW },
            paint::SLAB_MOTE,
            MOTE + phase,
            paint::MOTE_RISE * (0.65 + 0.35 * r(5)),
        );
    }
    s.build()
}

/// A point on a square's outline of half side `h`, `t` of the way round.
fn round_square(h: f32, t: f32) -> (Vec3, Vec3) {
    let side = (t.fract() * 4.0).floor();
    let along = (t.fract() * 4.0 - side) * 2.0 - 1.0;
    match side as u32 {
        0 => (Vec3::new(along * h, 0.0, -h), Vec3::NEG_Z),
        1 => (Vec3::new(h, 0.0, along * h), Vec3::X),
        2 => (Vec3::new(-along * h, 0.0, h), Vec3::Z),
        _ => (Vec3::new(-h, 0.0, -along * h), Vec3::NEG_X),
    }
}

/// **The light that streams down from a slab while it rises**: thin ribbons
/// hung round under its rim, dashes running down them.
fn slab_stream(h: f32, seed: u32) -> Mesh {
    let mut s = Sheet::default();
    const N: u32 = 14;
    for k in 0..N {
        let r = |n: u32| hash01(seed ^ 0x93, k, n);
        let (p, out) = round_square(h - 0.1 - 0.6 * r(1) * r(1), (k as f32 + r(2)) / N as f32);
        let w = out.cross(Vec3::Y) * (0.10 + 0.10 * r(3));
        let long = paint::STREAM_FALL * (0.55 + 0.45 * r(4));
        let top = p - Vec3::Y * 0.6;
        let end = top - Vec3::Y * long;
        let base = s.p.len() as u32;
        let corners = [
            (top - w, [-1.0, 0.0]),
            (top + w, [1.0, 0.0]),
            (end + w * 0.3, [1.0, 1.0]),
            (end - w * 0.3, [-1.0, 1.0]),
        ];
        for (at, uv) in corners {
            s.lit(
                at,
                Vec3::ZERO,
                paint::GLOW,
                paint::SLAB_STREAM,
                uv,
                [STREAM + r(5).min(0.98), long / 2.2],
            );
        }
        s.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        s.i.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    s.build()
}

/// One shard of a rest's crystal: where it is rooted, the way it grew, how
/// long and how thick.
type Shard = (Vec3, Vec3, f32, f32);

/// The shards of a rest's crystal, about its foot on the rest's top: one tall
/// one round the solid rod and a knot leaning out of its root.
fn shards(size: u8, axis: Vec3, seed: u32) -> [Shard; 6] {
    let long = 1.0 + SHARD_PER_SIZE * size as f32;
    let side = axis.any_orthonormal_vector();
    let other = axis.cross(side);
    std::array::from_fn(|k| {
        let k = k as u32;
        let r = |n: u32| hash01(seed, k, n);
        let turn = k as f32 * std::f32::consts::TAU / 5.0 + r(1);
        let tilt = if k == 0 { 0.0 } else { 0.35 + 0.45 * r(2) };
        let out = side * turn.cos() + other * turn.sin();
        let way = (axis + out * tilt).normalize();
        if k == 0 {
            // The solid rod is 2.2 m tall and 22 cm thick: inside this.
            (-way * 0.2, way, long, 0.42)
        } else {
            let len = long * (0.25 + 0.3 * r(3));
            (out * 0.3 - way * 0.15, way, len, len * 0.13)
        }
    })
}

/// A rest's crystal, `lit` of the way from dark glass to lit.
fn rest_crystal(size: u8, axis: Vec3, seed: u32, lit: f32) -> Mesh {
    let mut kit = Kit::new();
    for (k, (root, way, len, rad)) in shards(size, axis, seed).into_iter().enumerate() {
        let k = k as u32;
        if lit >= 1.0 {
            let pick = 0.2 * hash01(seed, k, 4);
            crate::crystal::shard(&mut kit, root, way, len, rad, pick, seed ^ k);
        } else {
            glass_shard(&mut kit, root, way, len, rad, lit);
        }
    }
    kit.build()
}

/// **The light in a lit crystal**: a skin of light just over each shard,
/// whitest and strongest at the root and thinning up the blade.
fn light_in(s: &mut Sheet, size: u8, axis: Vec3, seed: u32, state: f32, gain: f32) {
    for (root, way, len, rad) in shards(size, axis, seed) {
        let u = way.any_orthonormal_vector();
        let v = way.cross(u);
        let at = |h: f32, r: f32, k: usize| {
            let t = std::f32::consts::TAU * k as f32 / 6.0;
            root + way * h + (u * t.cos() + v * t.sin()) * r
        };
        // Along the blade: how far up, how thick, how bright.
        let rows = [
            (0.0, 0.92, paint::WITHIN),
            (0.35, 1.04, paint::WITHIN * 0.6),
            (0.72, 1.08, paint::WITHIN * 0.3),
            (1.0, 0.0, paint::WITHIN * 0.15),
        ];
        for k in 0..6 {
            for w in rows.windows(2) {
                let ((h0, r0, a0), (h1, r1, a1)) = (w[0], w[1]);
                quad(
                    s,
                    [
                        at(h0 * len, r0 * rad, k),
                        at(h0 * len, r0 * rad, k + 1),
                        at(h1 * len, r1 * rad, k + 1),
                        at(h1 * len, r1 * rad, k),
                    ],
                    [a0 * gain, a0 * gain, a1 * gain, a1 * gain],
                    if h0 < 0.3 { paint::CORE } else { paint::GLOW },
                    MARK,
                    state,
                );
            }
        }
    }
}

/// A six-sided shard of dark glass, shaped as `crystal::shard`'s are, `lit`
/// of the way to one of those.
fn glass_shard(kit: &mut Kit, root: Vec3, axis: Vec3, len: f32, rad: f32, lit: f32) {
    let colour = |t: f32, facet: f32| {
        look::tint::mix(
            paint::glass(t, facet),
            look::crystal::shard(0.15, t, facet),
            lit,
        )
    };
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let light = Vec3::new(0.35, 0.55, 0.45).normalize();
    let at = |h: f32, r: f32, k: usize| {
        let t = std::f32::consts::TAU * k as f32 / 6.0;
        root + axis * h + (u * t.cos() + v * t.sin()) * r
    };
    let shoulder = len * 0.72;
    for k in 0..6 {
        let out = (at(0.0, 1.0, k) + at(0.0, 1.0, k + 1)) * 0.5 - root;
        let facet = out.normalize().dot(light) * 0.5 + 0.5;
        kit.poly(
            &[
                at(0.0, rad * 0.8, k),
                at(0.0, rad * 0.8, k + 1),
                at(shoulder, rad, k + 1),
                at(shoulder, rad, k),
            ],
            out,
            colour(0.35, facet),
        );
        kit.poly(
            &[
                at(shoulder, rad, k),
                at(shoulder, rad, k + 1),
                root + axis * len,
            ],
            out + axis * (rad * 2.5),
            colour(0.85, facet * 1.1),
        );
    }
}

/// **A rest's light**, about its crystal's foot, each part shown in its own
/// state (`light.wgsl`): unreached, an ember in the root; next, a beacon that
/// breathes; lit, a halo up the crystal and a pool of its light on the rock.
fn rest_light(size: u8, axis: Vec3, seed: u32) -> Mesh {
    let mut s = Sheet::default();
    let long = 1.0 + SHARD_PER_SIZE * size as f32;
    let (unreached, next, lit) = (0.0, 1.0, 2.0);
    let heart = axis * 0.5;
    // The ember: small, and never under a few pixels, so seven can be counted
    // from the ground.
    speck(
        &mut s,
        heart + Vec3::Y * 0.1,
        0.55,
        5.0,
        paint::DEEP,
        paint::EMBER,
        MARK,
        unreached,
    );
    speck(
        &mut s,
        heart + Vec3::Y * 0.1,
        0.18,
        2.4,
        paint::CORE,
        paint::EMBER,
        MARK,
        unreached,
    );
    // The beacon: a wide low glow round the crystal's foot, nothing that
    // stands up like a pole (the motes are `next_motes`).
    speck(
        &mut s,
        axis * (long * 0.4),
        long * 0.9,
        13.0,
        paint::DEEP,
        paint::BEACON * 0.75,
        MARK,
        next,
    );
    for k in 0..4 {
        let a = std::f32::consts::TAU * (k as f32 + 0.3) / 4.0;
        speck(
            &mut s,
            Vec3::new(a.cos() * 1.4, 0.45, a.sin() * 1.4),
            1.1,
            7.0,
            paint::DEEP,
            paint::BEACON * 0.55,
            MARK,
            next,
        );
    }
    speck(
        &mut s,
        axis * (long * 0.55),
        0.55,
        6.5,
        paint::CORE,
        paint::BEACON,
        MARK,
        next,
    );
    ring(
        &mut s,
        Vec3::Y * 0.06,
        (0.9, 0.0),
        (1.6, paint::BEACON),
        paint::GLOW,
        MARK,
        next,
    );
    ring(
        &mut s,
        Vec3::Y * 0.06,
        (1.6, paint::BEACON),
        (2.3, 0.0),
        paint::DEEP,
        MARK,
        next,
    );
    // Lit: the light is in the crystal, with one soft halo round all of it.
    light_in(&mut s, size, axis, seed, lit, 1.0);
    // The next one is awake and not lit: a little of that light inside it,
    // breathing slowly with the rest of its mark.
    light_in(&mut s, size, axis, seed, next, NEXT_WITHIN);
    for (t, r, k) in [(0.3, 0.8, 1.0), (0.6, 0.6, 0.7)] {
        speck(
            &mut s,
            axis * (long * t),
            long * r,
            5.0,
            paint::DEEP,
            paint::HALO * k,
            MARK,
            lit,
        );
    }
    let floor = Vec3::Y * 0.05;
    ring(
        &mut s,
        floor,
        (0.0, paint::POOL),
        (1.3, paint::POOL * 0.7),
        paint::GLOW,
        MARK,
        lit,
    );
    ring(
        &mut s,
        floor,
        (1.3, paint::POOL * 0.7),
        (4.2, 0.0),
        paint::DEEP,
        MARK,
        lit,
    );
    s.build()
}

/// The motes rising round the next rest.
fn next_motes(seed: u32) -> Mesh {
    let mut s = Sheet::default();
    const MOTES: u32 = 36;
    for k in 0..MOTES {
        let r = |n: u32| hash01(seed ^ 0x6d, k, n);
        let a = std::f32::consts::TAU * r(1);
        let out = 0.4 + 1.6 * r(2);
        speck(
            &mut s,
            Vec3::new(a.cos() * out, 0.15, a.sin() * out),
            0.07 + 0.06 * r(3),
            3.0,
            if r(4) > 0.6 { paint::CORE } else { paint::GLOW },
            paint::BEACON,
            MOTE + (k as f32 * 0.618).fract().min(0.98),
            2.0 + 1.4 * r(5),
        );
    }
    s.build()
}

/// Is a point of the map (centimetres) on top of this stone?
fn on(st: &seam::Stone, x: f32, z: f32) -> bool {
    let (dx, dz) = (x - st.at.0 as f32, z - st.at.1 as f32);
    if st.wide == 0 {
        return dx * dx + dz * dz <= (st.half as f32).powi(2);
    }
    // A slab's yaw, thousandths of a turn, nought toward `+x`.
    let (sin, cos) = (std::f32::consts::TAU * st.yaw as f32 / 1000.0).sin_cos();
    (dx * cos + dz * sin).abs() <= st.half as f32 && (dz * cos - dx * sin).abs() <= st.wide as f32
}

/// **The way on, along the rim of rest `k`**: from the side one comes on to
/// it round to where one goes on (`seam::leaving`), map metres, a point every
/// `apart` metres or near it, `inside` metres in from the edge. All of it read
/// off the tables, so a stone moved or grown moves it.
fn way_on(k: usize, apart: f32, inside: f32) -> Vec<Vec3> {
    let r = &seam::RESTS[k];
    let angle = |x: i32, z: i32| ((z - r.at.1) as f32).atan2((x - r.at.0) as f32);
    // What one came by: the slab, or the stone before this one.
    let from = if k % 2 == 1 {
        let slab = &seam::SLABS[k / 2];
        angle(slab.at.0, slab.at.1)
    } else {
        seam::STONES
            .iter()
            .position(|s| s.at == r.at && s.top == r.top)
            .and_then(|i| i.checked_sub(1))
            .map_or(0.0, |i| angle(seam::STONES[i].at.0, seam::STONES[i].at.1))
    };
    let (leave, _) = seam::leaving(k);
    let to = angle(leave.0, leave.2);
    let turn =
        (to - from + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    // How far out the rest's stone goes at an angle.
    let reach = |a: f32| {
        let (sin, cos) = a.sin_cos();
        (0..300)
            .map(|i| i as f32 * 5.0)
            .filter(|far| {
                let (x, z) = (r.at.0 as f32 + cos * far, r.at.1 as f32 + sin * far);
                seam::STONES.iter().any(|s| s.top == r.top && on(s, x, z))
            })
            .fold(0.0, f32::max)
    };
    let long = turn.abs() * reach(from + turn * 0.5) / 100.0;
    let n = (long / apart).round().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = from + turn * i as f32 / n as f32;
            let far = (reach(a) / 100.0 - inside).max(0.0);
            Vec3::new(
                r.at.0 as f32 / 100.0 + a.cos() * far,
                m(r.top),
                r.at.1 as f32 / 100.0 + a.sin() * far,
            )
        })
        .collect()
}

/// How much of the way round is left out at the start: what lies behind and
/// beside the one coming over the edge there.
const WAY_FROM: f32 = 0.27;

/// **A row of small low crystals round a rest's rim**, in twos and threes,
/// each clump taller and more lit than the last toward where one goes on, and
/// a light that brightens them one after another that way, a whole run every
/// second and a half. The crystals, the light, and where both are.
fn way_line(k: usize) -> (Mesh, Mesh, Vec3) {
    // Fine points, to stand the clumps between.
    let points = way_on(k, 0.2, 0.35);
    let origin = points[0];
    let mut kit = Kit::new();
    let mut s = Sheet::default();
    let last = (points.len() - 1) as f32;
    let seed = 0x3a7u32 ^ k as u32;
    let mut at = (last * WAY_FROM) as usize;
    let mut clump = 0u32;
    while at < points.len() {
        let pick = |n: u32| hash01(seed, clump, n);
        let many = if pick(1) < 0.5 { 2 } else { 3 };
        for one in 0..many {
            let own = |n: u32| hash01(seed, clump * 4 + one, n + 8);
            let i = (at + one as usize * 2).min(points.len() - 1);
            let f = ((i as f32 / last - WAY_FROM) / (1.0 - WAY_FROM)).clamp(0.0, 1.0);
            let along = points[(i + 1).min(points.len() - 1)] - points[i.saturating_sub(1)];
            let along = along.normalize_or_zero();
            let side = along.cross(Vec3::Y);
            // Little and dark at the start, tall and lit at the end, no two
            // of a clump alike or leaning alike.
            let rise = f * f.sqrt();
            let tall = if one == 1 { 1.0 } else { 0.45 + 0.3 * own(1) };
            let len = (0.2 + 0.7 * rise) * tall * (0.85 + 0.3 * own(2));
            let way = (Vec3::Y * 1.5 + along * (0.3 + 0.7 * own(3)) + side * (own(4) - 0.5) * 0.9)
                .normalize();
            let p = points[i] - origin + side * (own(5) - 0.5) * 0.3;
            glass_shard(
                &mut kit,
                p - way * 0.05,
                way,
                len,
                len * (0.17 + 0.07 * own(6)),
                0.05 + 0.95 * rise,
            );
            speck(
                &mut s,
                p + way * (len * 0.6),
                len * 0.55,
                1.5 + 4.0 * rise,
                if rise > 0.5 { paint::CORE } else { paint::GLOW },
                0.3 + 0.7 * rise,
                RUN + 0.9 * f,
                1.0,
            );
        }
        // Uneven gaps: from half a metre to a metre and a half.
        at += many as usize * 2 + 2 + (pick(2) * 5.0) as usize;
        clump += 1;
    }
    (kit.build(), s.build(), origin)
}

/// The small lights on the first stones and by each lifting rest
/// (`seam::lights`, after the seven): a little knot of shards and its glow,
/// always lit.
fn small_lights() -> (Mesh, Mesh, Vec3) {
    let small = || seam::lights().skip(seam::RESTS.len());
    let origin = small().next().map_or(Vec3::ZERO, |c| v3(c.at));
    let mut kit = Kit::new();
    let mut s = Sheet::default();
    for (i, c) in small().enumerate() {
        let at = v3(c.at) - origin;
        if i == 0 {
            for (k, (offset, radius)) in paint::SHORE_FAN.into_iter().enumerate() {
                let tip = Vec3::from_array(offset);
                let way = tip.normalize();
                crate::crystal::shard(
                    &mut kit,
                    at - way * 0.1,
                    way,
                    tip.length() + 0.1,
                    radius,
                    0.2,
                    c.seed ^ k as u32,
                );
            }
            let (height, radius, strength) = paint::SHORE_CORE;
            speck(
                &mut s,
                at + Vec3::Y * height,
                radius,
                3.,
                paint::DEEP,
                strength,
                GLOW,
                1.,
            );
            continue;
        }
        for k in 0..3u32 {
            let r = |n: u32| hash01(c.seed, k, n);
            let way = Vec3::new(r(1) - 0.5, 1.0, r(2) - 0.5).normalize();
            let len = if k == 0 { 1.1 } else { 0.4 + 0.3 * r(3) };
            crate::crystal::shard(
                &mut kit,
                at - way * 0.1,
                way,
                len,
                len * 0.14,
                0.2,
                c.seed ^ k,
            );
        }
        speck(
            &mut s,
            at + Vec3::Y * 0.6,
            0.9,
            3.0,
            paint::DEEP,
            paint::HALO * 1.6,
            GLOW,
            1.0,
        );
    }
    (kit.build(), s.build(), origin)
}

/// A stone's outline, about its middle, at the height of its top: how far out
/// it goes, metres.
fn outline(st: &seam::Stone) -> Vec<Vec3> {
    if st.wide == 0 {
        return (0..40)
            .map(|k| {
                let (sin, cos) = (std::f32::consts::TAU * k as f32 / 40.0).sin_cos();
                Vec3::new(cos, 0.0, sin) * m(st.half)
            })
            .collect();
    }
    let (sin, cos) = (std::f32::consts::TAU * st.yaw as f32 / 1000.0).sin_cos();
    let along = Vec3::new(cos, 0.0, sin) * m(st.half);
    let across = Vec3::new(-sin, 0.0, cos) * m(st.wide);
    let corners = [
        along + across,
        across - along,
        -along - across,
        along - across,
    ];
    (0..4)
        .flat_map(|c| {
            let (a, b) = (corners[c], corners[(c + 1) % 4]);
            (0..6).map(move |k| a.lerp(b, k as f32 / 6.0))
        })
        .collect()
}

/// **The seams of a stone of the burst**, about the middle of its top: light
/// in the cracks and corners of its rim and a little way down its side, thin or
/// gone between, so that it is light in rock and no outline drawn round it.
/// Nothing stands above its top.
fn stone_seams(i: usize) -> (Mesh, Vec3) {
    let st = &seam::STONES[i];
    let at = Vec3::new(m(st.at.0), m(st.top), m(st.at.1));
    let mut s = Sheet::default();
    let rim = outline(st);
    let n = rim.len();
    let up = Vec3::Y * 0.05;
    // How strong the seam is at a corner of the outline: nought over much of
    // it, and a slab's own corners always lit.
    let strong = |k: usize| {
        let k = k % n;
        let crack =
            ((vnoise(0x5ea ^ i as u32, k as f32 * 0.55, 0.5, 90) - 0.44) * 4.0).clamp(0.0, 1.0);
        let corner = if st.wide > 0 && k % (n / 4) == 0 {
            0.8
        } else {
            0.0
        };
        paint::STONE * 2.3 * crack.max(corner)
    };
    for k in 0..n {
        let (a, b) = (rim[k], rim[(k + 1) % n]);
        let (sa, sb) = (strong(k), strong(k + 1));
        if sa <= 0.0 && sb <= 0.0 {
            continue;
        }
        // Wider where it is stronger, so a seam thins to its end.
        let inward = |p: Vec3, how: f32| p - p.normalize_or_zero() * (0.12 + 0.6 * how);
        let share = 1.0 / (paint::STONE * 2.3);
        quad(
            &mut s,
            [
                inward(a, sa * share) + up,
                inward(b, sb * share) + up,
                b + up,
                a + up,
            ],
            [0.0, 0.0, sb, sa],
            paint::GLOW,
            GLOW,
            0.0,
        );
        quad(
            &mut s,
            [
                a * 1.02,
                b * 1.02,
                b * 0.93 - Vec3::Y * (0.15 + 0.9 * sb),
                a * 0.93 - Vec3::Y * (0.15 + 0.9 * sa),
            ],
            [sa, sb, 0.0, 0.0],
            paint::DEEP,
            GLOW,
            0.0,
        );
    }
    (s.build(), at)
}

/// **The glow under a stone of the burst**: dim and breathing far off, whole
/// near.
fn stone_under(i: usize) -> Mesh {
    let st = &seam::STONES[i];
    let mut s = Sheet::default();
    let r = m(if st.wide > 0 { st.wide } else { st.half });
    speck(
        &mut s,
        Vec3::Y * -(m(st.deep) + 0.5),
        r * 0.7,
        6.0,
        paint::DEEP,
        paint::STONE,
        GLOW,
        STONE_IDLE,
    );
    s.build()
}

/// **The streak a caught fighter is**: a head, and three thin blades behind it
/// along `+Z`, one metre long, scaled to the speed.
fn streak() -> Mesh {
    let mut s = Sheet::default();
    for k in 0..3 {
        let turn = std::f32::consts::PI * k as f32 / 3.0;
        let w = Vec3::new(turn.cos(), turn.sin(), 0.0) * 0.22;
        for (width, rgb, a) in [
            (1.0, paint::DEEP, paint::STREAK * 0.6),
            (0.35, paint::CORE, paint::STREAK),
        ] {
            quad(
                &mut s,
                [
                    -w * width,
                    w * width,
                    Vec3::Z + w * 0.05,
                    Vec3::Z - w * 0.05,
                ],
                [a, a, 0.0, 0.0],
                rgb,
                STREAK,
                1.0,
            );
        }
    }
    speck(
        &mut s,
        Vec3::ZERO,
        0.6,
        6.0,
        paint::DEEP,
        paint::STREAK,
        STREAK,
        1.0,
    );
    speck(
        &mut s,
        Vec3::ZERO,
        0.24,
        3.0,
        paint::CORE,
        paint::STREAK,
        STREAK,
        1.0,
    );
    s.build()
}

/// **One length of the way come**: a thread a metre long along `+Z`, scaled
/// and turned to lie between two places the fighter was.
fn thread() -> Mesh {
    let mut s = Sheet::default();
    for (x, z) in [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
        s.lit(
            Vec3::Z * z,
            Vec3::ZERO,
            paint::GLOW,
            paint::TRAIL,
            [x, z],
            [LINE, 0.0],
        );
    }
    s.i.extend_from_slice(&[0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]);
    s.build()
}

/// **The light gathering into a body**: a column a fighter's height, motes
/// in it, about the middle of the body.
fn gather() -> Mesh {
    let mut s = Sheet::default();
    for (t, r) in [(-0.55, 0.45), (0.0, 0.55), (0.55, 0.42)] {
        speck(
            &mut s,
            Vec3::Y * t,
            r,
            4.0,
            paint::DEEP,
            paint::STREAK * 0.6,
            GLOW,
            1.0,
        );
        speck(
            &mut s,
            Vec3::Y * t,
            r * 0.45,
            2.0,
            paint::CORE,
            paint::STREAK * 0.7,
            GLOW,
            1.0,
        );
    }
    for k in 0..24u32 {
        let r = |n: u32| hash01(77, k, n);
        let turn = r(1) * std::f32::consts::TAU;
        let at = Vec3::new(turn.cos() * 0.6, 1.8 * r(2) - 0.9, turn.sin() * 0.6);
        speck(&mut s, at, 0.07, 1.8, paint::GLOW, paint::STREAK, GLOW, 1.0);
    }
    s.build()
}

// ---------------------------------------------------------------------------
// What stands.
// ---------------------------------------------------------------------------

struct Slab {
    drift: sim::drift::Drift,
    /// The middle of its top at the bottom of its travel, map metres.
    at: Vec3,
    root: Entity,
    glow: Entity,
    stream: Entity,
}

struct Rest {
    /// Unreached, next, lit.
    crystals: [Entity; 3],
    light: Entity,
    motes: Entity,
}

struct Built {
    root: Entity,
    slabs: Vec<Slab>,
    rests: Vec<Rest>,
    /// The stones of each burst, in order: the rest, how many along, the
    /// stone's top, how far out it goes, its seams and the glow under it.
    bursts: Vec<(usize, usize, Vec3, f32, Entity, Entity)>,
    /// The way on round a rest's rim: the rest, its crystals, its light.
    ways: Vec<(usize, Entity, Entity)>,
    streaks: [(Entity, Entity); MAX_PLAYERS],
    trails: [[Entity; LENGTHS]; MAX_PLAYERS],
    lamp: Entity,
    all: Vec<Entity>,
}

/// Where a seat was at a frame, map metres. By the frame's number, so that a
/// frame run again writes over itself.
#[derive(Clone, Copy, Default)]
struct Was {
    frame: u32,
    at: Vec3,
}

#[derive(Resource)]
struct Climb {
    built: Option<Built>,
    way: [[Was; KEPT + 1]; MAX_PLAYERS],
    /// The last frame each seat was light.
    light: [Option<u32>; MAX_PLAYERS],
}

impl Default for Climb {
    fn default() -> Self {
        Climb {
            built: None,
            way: [[Was::default(); KEPT + 1]; MAX_PLAYERS],
            light: [None; MAX_PLAYERS],
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    standard: &mut Assets<StandardMaterial>,
    lights: &mut Assets<Light>,
    root: Entity,
) -> Built {
    // The crystals' own two kinds of thing: a shard unlit, and light added.
    let shard = standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let light = lights.add(Light::climb());
    let mut all = Vec::new();
    let mut solid = |commands: &mut Commands, mesh: Mesh, at: Vec3, parent: Entity| {
        commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(shard.clone()),
                Transform::from_translation(at),
                Visibility::default(),
                NotShadowCaster,
                ChildOf(parent),
            ))
            .id()
    };
    // Slab roots first, then what hangs on them.
    let mut slab_roots = Vec::new();
    for (k, drift) in seam::slabs().into_iter().enumerate() {
        let s = &seam::SLABS[k];
        let at = Vec3::new(m(s.at.0), m(s.top), m(s.at.1));
        let e = commands
            .spawn((
                Transform::from_translation(at),
                Visibility::default(),
                ChildOf(root),
                Name::new("a slab's light"),
            ))
            .id();
        solid(
            commands,
            slab_crystal(m(s.half), slab_seed(k)),
            Vec3::ZERO,
            e,
        );
        slab_roots.push((drift, at, e, m(s.half), slab_seed(k)));
    }
    let mut rest_solids = Vec::new();
    for (k, c) in seam::lights().take(seam::RESTS.len()).enumerate() {
        let at = v3(c.at);
        let axis = v3(c.dir).normalize();
        let crystals = [0.0, paint::NEXT, 1.0]
            .map(|b| solid(commands, rest_crystal(c.size, axis, c.seed, b), at, root));
        all.extend(crystals);
        rest_solids.push((k, at, axis, c.size, c.seed, crystals));
    }
    let (small_shards, small_glow, small_at) = small_lights();
    all.push(solid(commands, small_shards, small_at, root));
    let way_lines: Vec<(usize, Entity, Mesh, Vec3)> = WAYS
        .iter()
        .map(|&k| {
            let (crystals, light, at) = way_line(k);
            let e = solid(commands, crystals, at, root);
            all.push(e);
            (k, e, light, at)
        })
        .collect();

    let mut glow = |commands: &mut Commands, mesh: Mesh, at: Vec3, parent: Entity| {
        commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(light.clone()),
                Transform::from_translation(at),
                Visibility::default(),
                MeshTag(0),
                NotShadowCaster,
                ChildOf(parent),
            ))
            .id()
    };
    all.push(glow(commands, small_glow, small_at, root));
    let slabs = slab_roots
        .into_iter()
        .map(|(drift, at, e, h, seed)| {
            all.push(e);
            Slab {
                drift,
                at,
                root: e,
                glow: glow(commands, slab_glow(h, seed), Vec3::ZERO, e),
                stream: glow(commands, slab_stream(h, seed), Vec3::ZERO, e),
            }
        })
        .collect();
    let rests = rest_solids
        .into_iter()
        .map(|(_, at, axis, size, seed, crystals)| {
            let l = glow(commands, rest_light(size, axis, seed), at, root);
            all.push(l);
            let motes = glow(commands, next_motes(seed), at, root);
            all.push(motes);
            Rest {
                crystals,
                light: l,
                motes,
            }
        })
        .collect();
    let ways = way_lines
        .into_iter()
        .map(|(k, crystals, light, at)| {
            let e = glow(commands, light, at, root);
            all.push(e);
            (k, crystals, e)
        })
        .collect();
    let bursts = BURSTS
        .iter()
        .flat_map(|&k| seam::burst(k).enumerate().map(move |(n, i)| (k, n, i)))
        .map(|(k, n, i)| {
            let (mesh, at) = stone_seams(i);
            let seams = glow(commands, mesh, at, root);
            let under = glow(commands, stone_under(i), at, root);
            all.extend([seams, under]);
            // How far out the stone goes: a body over it is that near its
            // middle.
            let reach = outline(&seam::STONES[i])
                .iter()
                .fold(0.0f32, |far, p| far.max(p.length()));
            (k, n, at, reach, seams, under)
        })
        .collect();
    let streaks = std::array::from_fn(|_| {
        let a = glow(commands, streak(), Vec3::ZERO, root);
        let b = glow(commands, gather(), Vec3::ZERO, root);
        all.extend([a, b]);
        (a, b)
    });
    let length = meshes.add(thread());
    let trails = std::array::from_fn(|_| {
        std::array::from_fn(|_| {
            let e = commands
                .spawn((
                    Mesh3d(length.clone()),
                    MeshMaterial3d(light.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    MeshTag(0),
                    NotShadowCaster,
                    bevy::render::view::NoFrustumCulling,
                    ChildOf(root),
                ))
                .id();
            all.push(e);
            e
        })
    });
    let c = look::crystal::LIGHT;
    let lamp = commands
        .spawn((
            PointLight {
                color: Color::srgb(c[0], c[1], c[2]),
                intensity: 0.0,
                range: 60.0,
                radius: 0.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::default(),
            Visibility::Hidden,
            ChildOf(root),
        ))
        .id();
    all.push(lamp);
    Built {
        root,
        slabs,
        rests,
        bursts,
        ways,
        streaks,
        trails,
        lamp,
        all,
    }
}

fn show(seen: &mut Query<&mut Visibility>, e: Entity, on: bool) {
    if let Ok(mut v) = seen.get_mut(e) {
        v.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The mesh's tag: the simulation's frame, with a level in the top byte.
type Tags<'w, 's> = Query<'w, 's, (&'static mut MeshTag, &'static mut NotShadowCaster)>;

fn tell(tags: &mut Tags, e: Entity, frame: u32, level: f32) {
    if let Ok((mut tag, mut mark)) = tags.get_mut(e) {
        let want = (frame & 0x00ff_ffff) | (((level.clamp(0.0, 1.0) * 255.0).round() as u32) << 24);
        crate::lightwell::send(&mut tag, &mut mark, want);
    }
}

/// The camera crosses into daylight on the jumps after lift three. Keep the
/// climb on the shared map root while a climber with a lit checkpoint is
/// still over the route, even when the separate pit scenery is hidden.
fn climb_visible(arena: sim::arena::ArenaId, bowl: bool, lit: u8, feet: V3) -> bool {
    seam::LAID && look::cave::roofed(arena) && (!bowl || (lit > 0 && seam::over(feet)))
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut lights: ResMut<Assets<Light>>,
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    stream: Res<crate::stream::Stream>,
    mut climb: ResMut<Climb>,
    mut seen: Query<&mut Visibility>,
    mut tags: Tags,
    mut places: Query<&mut Transform>,
    mut lamps: Query<&mut PointLight>,
) {
    let rider = &sim.cur.players[sim.local_player()];
    let on = climb_visible(
        sim.cur.arena,
        storey.bowl(),
        rider.lit,
        rider.pos.add(sim.cur.map_origin()),
    );
    let root = stream.root().filter(|_| on);
    if climb.built.as_ref().map(|b| b.root) != root {
        // Out of the place, or a new root: drop what stood (some of it went
        // with its root already).
        if let Some(old) = climb.built.take() {
            for e in old.all {
                if let Ok(mut c) = commands.get_entity(e) {
                    c.despawn();
                }
            }
        }
        if let Some(r) = root {
            climb.built = Some(build(
                &mut commands,
                &mut meshes,
                &mut standard,
                &mut lights,
                r,
            ));
        }
        return;
    }
    let Climb { built, way, light } = &mut *climb;
    let Some(built) = built else {
        return;
    };
    let w = &sim.cur;
    let frame = w.frame;
    let alpha = sim.clock.alpha();
    for s in &built.slabs {
        let (a, b) = (
            v3(sim.prev.drift_offset(&s.drift)),
            v3(w.drift_offset(&s.drift)),
        );
        if let Ok(mut t) = places.get_mut(s.root) {
            t.translation = s.at + a.lerp(b, alpha);
        }
        let slot = match s.drift.kind {
            sim::drift::Kind::Ridden { slot, .. } => slot as usize,
            _ => 0,
        };
        let up = w.lifts[slot % w.lifts.len()] as f32;
        let whole = s.drift.ride_frames() as f32;
        // Awake by how far up it is, so it goes out only as it gets home.
        let awake = (up / paint::WAKE_FRAMES).clamp(0.0, 1.0);
        let falling = awake * ((whole - up) / paint::WAKE_FRAMES).clamp(0.0, 1.0);
        tell(&mut tags, s.glow, frame, awake);
        tell(&mut tags, s.stream, frame, falling);
        show(&mut seen, s.stream, falling > 0.0);
    }
    let me = &w.players[sim.local_player()];
    let lit = me.lit as usize;
    for (k, rest) in built.rests.iter().enumerate() {
        let state = if k < lit {
            1.0
        } else if k == lit {
            0.5
        } else {
            0.0
        };
        let which = if k < lit {
            2
        } else if k == lit {
            1
        } else {
            0
        };
        for (i, &e) in rest.crystals.iter().enumerate() {
            show(&mut seen, e, i == which);
        }
        tell(&mut tags, rest.light, frame, state);
        show(&mut seen, rest.motes, which == 1);
        tell(&mut tags, rest.motes, frame, 1.0);
    }
    // The next stones: none on the one stood on, the next whole, each further
    // one half of the one before.
    let here = v3(me.pos) + v3(w.map_origin());
    // How far along the burst the body is: the stone of it that it is over,
    // or nought if it is over none yet.
    let mut along = 0;
    for &(k, n, at, reach, _, _) in &built.bursts {
        let off = Vec2::new(here.x - at.x, here.z - at.z).length();
        if lit == k + 1 && off < reach && here.y > at.y - 0.8 && here.y < at.y + 4.0 {
            along = n + 1;
        }
    }
    for &(k, n, at, _, seams, under) in &built.bursts {
        let now = lit == k + 1;
        show(&mut seen, seams, now);
        show(&mut seen, under, now);
        let level = if n < along {
            0.0
        } else {
            0.5f32.powi((n - along) as i32)
        };
        tell(&mut tags, seams, frame, level);
        let (near, far) = STONE_NEAR;
        let close = ((far - here.distance(at)) / (far - near)).clamp(0.0, 1.0);
        tell(&mut tags, under, frame, close);
    }

    // The way on, at the rest last lit.
    for &(k, crystals, light) in &built.ways {
        let now = lit == k + 1;
        show(&mut seen, crystals, now);
        show(&mut seen, light, now);
        tell(&mut tags, light, frame, 1.0);
    }
    // The one lamp: at the last rest lit, for the bodies standing by it.
    let at = (lit > 0)
        .then(|| seam::lights().nth(lit.min(seam::RESTS.len()) - 1))
        .flatten();
    show(&mut seen, built.lamp, at.is_some());
    if let (Some(c), Ok(mut t), Ok(mut lamp)) =
        (at, places.get_mut(built.lamp), lamps.get_mut(built.lamp))
    {
        t.translation = v3(c.at) + v3(c.dir) * 3.0;
        lamp.intensity = look::crystal::pool_lumens(c.size) * 0.12;
    }
    let o = v3(w.map_origin());
    for (i, lengths) in built.trails.iter().enumerate() {
        let p = &w.players[i];
        let here = v3(p.pos) + o + Vec3::Y * 0.9;
        way[i][frame as usize % (KEPT + 1)] = Was { frame, at: here };
        if p.drawn > 0 {
            light[i] = Some(frame);
        }
        // Up while it is light and for as long after as a length takes to go.
        let on = i < w.present() && light[i].is_some_and(|f| f <= frame && frame - f < KEPT as u32);
        let kept = |age: usize| {
            let f = frame.checked_sub(age as u32)?;
            let was = way[i][f as usize % (KEPT + 1)];
            (was.frame == f).then_some(was.at)
        };
        for (k, &e) in lengths.iter().enumerate() {
            let ends = on
                .then(|| kept(k * STEP).zip(kept((k + 1) * STEP)))
                .flatten();
            let Some((a, b)) = ends.filter(|(a, b)| a.distance_squared(*b) > 0.01) else {
                show(&mut seen, e, false);
                continue;
            };
            show(&mut seen, e, true);
            if let Ok(mut t) = places.get_mut(e) {
                let along = b - a;
                t.translation = a;
                t.rotation = Quat::from_rotation_arc(Vec3::Z, along.normalize());
                t.scale = Vec3::new(1.0, 1.0, along.length());
            }
            tell(&mut tags, e, frame, 1.0 - k as f32 / LENGTHS as f32);
        }
    }
    for (i, &(tail, body)) in built.streaks.iter().enumerate() {
        let (p, was) = (&w.players[i], &sim.prev.players[i]);
        let drawn = i < w.present() && p.drawn > 0;
        show(&mut seen, tail, drawn);
        // The last fifth of the way: the light gathers into a body.
        let last = (p.drawn_of as f32 / 5.0).max(1.0);
        let left = (p.drawn as f32 / last).clamp(0.0, 1.0);
        let gathering = drawn && (p.drawn as f32) <= last;
        show(&mut seen, body, gathering);
        if !drawn {
            continue;
        }
        let here = v3(p.pos) + o;
        let from = if was.drawn > 0 {
            v3(was.pos) + v3(sim.prev.map_origin())
        } else {
            here
        };
        let middle = from.lerp(here, alpha) + Vec3::Y * 0.9;
        let vel = v3(p.vel);
        let back = -vel.normalize_or(Vec3::Y);
        let long = (vel.length() * 0.16).clamp(1.2, 4.0) * if gathering { left } else { 1.0 };
        if let Ok(mut t) = places.get_mut(tail) {
            t.translation = middle;
            t.rotation = Quat::from_rotation_arc(Vec3::Z, back);
            t.scale = Vec3::new(1.0, 1.0, long.max(0.01));
        }
        if let Ok(mut t) = places.get_mut(body) {
            t.translation = middle;
            // Wide and loose, drawing in to the body's own width.
            t.scale = Vec3::new(1.0 + 1.6 * left, 1.0, 1.0 + 1.6 * left);
        }
        tell(&mut tags, tail, frame, 1.0);
        tell(&mut tags, body, frame, 1.0);
    }
}

/// **A caught fighter is not drawn**: the body and what it holds, after
/// everything that places them has said its own.
#[allow(clippy::type_complexity)] // Queries, one per thing a fighter is drawn as.
fn hide_the_drawn(
    sim: Res<crate::Sim>,
    mut bodies: Query<(&crate::Fighter, &mut Visibility)>,
    mut shields: Query<(&crate::ShieldMesh, &mut Visibility), Without<crate::Fighter>>,
    mut scythes: Query<
        (&crate::ScytheMesh, &mut Visibility),
        (Without<crate::Fighter>, Without<crate::ShieldMesh>),
    >,
    mut arms: Query<
        (&crate::ArmsMesh, &mut Visibility),
        (
            Without<crate::Fighter>,
            Without<crate::ShieldMesh>,
            Without<crate::ScytheMesh>,
        ),
    >,
) {
    let drawn: [bool; MAX_PLAYERS] = std::array::from_fn(|i| sim.cur.players[i].drawn > 0);
    if !drawn.contains(&true) {
        return;
    }
    for (f, mut v) in &mut bodies {
        if drawn[f.0] {
            v.set_if_neq(Visibility::Hidden);
        }
    }
    for (s, mut v) in &mut shields {
        if drawn[s.0] {
            v.set_if_neq(Visibility::Hidden);
        }
    }
    for (s, mut v) in &mut scythes {
        if drawn[s.owner] {
            v.set_if_neq(Visibility::Hidden);
        }
    }
    for (a, mut v) in &mut arms {
        if drawn[a.owner] {
            v.set_if_neq(Visibility::Hidden);
        }
    }
}

pub struct ClimbPlugin;

impl Plugin for ClimbPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Climb>().add_systems(
            Update,
            (
                draw.after(crate::stream::stream),
                hide_the_drawn.after(crate::palette::draw),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fourth_lift_keeps_its_light_when_the_camera_crosses_the_roof() {
        use sim::arena::{ArenaId, cm};
        let under = ArenaId::UNDERFALL;
        let last = seam::SLABS.last().unwrap();
        let at = |height| V3::new(cm(last.at.0), cm(height), cm(last.at.1));
        let rest = seam::RESTS.len() as u8;
        for (feet, lit) in [
            (seam::RESTS[5].middle(), rest - 1),
            (seam::RESTS[6].middle(), rest),
            (at(last.top), rest),
            (at(last.top + last.rise / 2), rest),
            (at(last.top + last.rise), rest),
        ] {
            assert!(climb_visible(under, false, lit, feet));
            assert!(climb_visible(under, true, lit, feet));
        }
        // A first look in the pit, a cart overhead, and leaving the climb.
        let rim = at(last.top + last.rise);
        assert!(climb_visible(under, false, 0, rim));
        assert!(!climb_visible(under, true, 0, rim));
        assert!(!climb_visible(under, true, rest, V3::ZERO));
        assert!(!climb_visible(ArenaId::PROVING_GROUND, false, rest, rim));
    }

    /// No mesh here is empty (a browser stops at one), and the rests' crystals
    /// are told from every other box.
    #[test]
    fn every_mesh_of_the_climb_has_something_in_it() {
        let (a, b, _) = small_lights();
        let mut all = vec![
            a,
            b,
            slab_crystal(2.2, 1),
            slab_glow(2.2, 1),
            slab_stream(2.2, 1),
            rest_crystal(5, Vec3::Y, 1, 1.0),
            rest_crystal(5, Vec3::Y, 1, 0.0),
            rest_light(5, Vec3::Y, 1),
            next_motes(1),
            streak(),
            thread(),
            gather(),
        ];
        all.extend(
            BURSTS
                .iter()
                .flat_map(|&k| seam::burst(k))
                .flat_map(|i| [stone_seams(i).0, stone_under(i)]),
        );
        for k in 0..seam::RESTS.len() {
            let (a, b, _) = way_line(k);
            all.extend([a, b]);
            // From the side one comes on to where one goes on.
            let (leave, _) = seam::leaving(k);
            let end = *way_on(k, 0.2, 0.0).last().unwrap();
            let off = Vec2::new(end.x - m(leave.0), end.z - m(leave.2)).length();
            assert!(off < 1.0, "rest {k}: the line ends {off} m from the way on");
        }
        assert!(all.iter().all(|m| m.count_vertices() > 0));
        // What each costs, for the report (`--nocapture`).
        let tris = |m: &Mesh| m.indices().map_or(m.count_vertices(), |i| i.len()) / 3;
        eprintln!("triangles: {:?}", all.iter().map(tris).collect::<Vec<_>>());
        for k in BURSTS {
            assert!(!seam::burst(k).is_empty(), "{k}");
        }
        // (`seam::solids` is the crystals and the land shelf's wall: rock.)
        assert!(
            seam::solids()
                .iter()
                .filter(|s| s.material == sim::arena::Material::Crystal)
                .all(is_rest_crystal)
        );
    }
}
