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

use bevy::prelude::*;
use bevy::render::mesh::MeshTag;
use look::climb as paint;
use sim::underfall::seam;
use sim::V3;
use sim::state::MAX_PLAYERS;

use crate::forms::Kit;
use crate::lightwell::{Light, Sheet};
use crate::shapes::hash01;

/// The great crystals' sizes, as `seam::lights` gives them, set the length
/// of each rest's longest shard: metres a unit of size.
const SHARD_PER_SIZE: f32 = 0.62;
/// The stones that have a burst after them.
const BURSTS: [usize; 3] = [1, 3, 5];

/// What a mesh here is, said by the sort of each vertex (`light.wgsl`).
const GLOW: f32 = 0.0;
const MOTE: f32 = 1.0;
const STREAM: f32 = 2.0;
const MARK: f32 = 3.0;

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
    let base = s.p.len() as u32;
    for uv in [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        s.lit(
            at,
            Vec3::new(size, least, 0.0),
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

/// A point on a square's outline of half side `h`, `t` of the way round.
fn round_square(h: f32, t: f32) -> (Vec3, Vec3) {
    let side = (t.fract() * 4.0).floor();
    let along = (t.fract() * 4.0 - side) * 2.0 - 1.0;
    let (p, out) = match side as u32 {
        0 => (Vec3::new(along * h, 0.0, -h), Vec3::NEG_Z),
        1 => (Vec3::new(h, 0.0, along * h), Vec3::X),
        2 => (Vec3::new(-along * h, 0.0, h), Vec3::Z),
        _ => (Vec3::new(-h, 0.0, -along * h), Vec3::NEG_X),
    };
    (p, out)
}

/// **A slab's crystal**, solid to the eye: a band set into the top's edge, a
/// lip down its sides, teeth standing at the corners and the middles of the
/// sides, and shards hanging under it. About the middle of its top.
fn slab_crystal(h: f32, seed: u32) -> Mesh {
    let mut kit = Kit::new();
    let up = Vec3::Y * 0.02;
    for k in 0..4u32 {
        let (a, out) = round_square(h, k as f32 / 4.0);
        let (b, _) = round_square(h, (k as f32 + 0.999) / 4.0);
        let b = b + (b - a) * 0.001;
        let inward = |p: Vec3, by: f32| p * ((h - by) / h);
        kit.poly(
            &[
                inward(a, 0.02) + up,
                inward(b, 0.02) + up,
                inward(b, 0.34) + up,
                inward(a, 0.34) + up,
            ],
            Vec3::Y,
            look::crystal::shard(0.1, 0.72, 0.8),
        );
        kit.poly(
            &[
                a + out * 0.015,
                b + out * 0.015,
                b + out * 0.015 - Vec3::Y * 0.16,
                a + out * 0.015 - Vec3::Y * 0.16,
            ],
            out,
            look::crystal::shard(0.1, 0.55, 0.7),
        );
    }
    for k in 0..8u32 {
        let (p, out) = round_square(h - 0.14, k as f32 / 8.0);
        let out = if k % 2 == 0 {
            (Vec3::new(p.x, 0.0, p.z)).normalize_or(out)
        } else {
            out
        };
        let len = if k % 2 == 0 { 0.55 } else { 0.32 } * (0.85 + 0.3 * hash01(seed, k, 1));
        crate::crystal::shard(
            &mut kit,
            p,
            (Vec3::Y + out * 0.55).normalize(),
            len,
            len * 0.2,
            0.15,
            seed ^ k,
        );
    }
    for k in 0..11u32 {
        let r = |n: u32| hash01(seed, k, n);
        let (p, _) = round_square(h * (0.35 + 0.55 * r(2)), k as f32 / 11.0 + 0.05 * r(3));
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

/// **A slab's light**: the glow along its top edge and sides, a thin ray up
/// from each corner, and the motes that rise from the rim. All of it waits
/// at its idle share and comes up whole under the feet.
fn slab_glow(h: f32, seed: u32) -> Mesh {
    let mut s = Sheet::default();
    let idle = paint::SLAB_IDLE;
    let a = paint::SLAB_RIM;
    for k in 0..4 {
        let (p, out) = round_square(h, k as f32 / 4.0);
        let (q, _) = round_square(h, (k as f32 + 0.999) / 4.0);
        let grow = |v: Vec3, by: f32| v * ((h + by) / h) + Vec3::Y * 0.04;
        // The top edge: from nothing in toward the middle to full at the rim
        // and nothing again a little outside it.
        for (from, to, a0, a1) in [(-1.1, -0.1, 0.0, a), (-0.1, 0.55, a, 0.0)] {
            quad(
                &mut s,
                [grow(p, from), grow(q, from), grow(q, to), grow(p, to)],
                [a0, a0, a1, a1],
                paint::GLOW,
                GLOW,
                idle,
            );
        }
        // And down its sides.
        let o = out * 0.03;
        quad(
            &mut s,
            [p + o, q + o, q + o - Vec3::Y * 0.6, p + o - Vec3::Y * 0.6],
            [a * 0.8, a * 0.8, 0.0, 0.0],
            paint::DEEP,
            GLOW,
            idle,
        );
        // The ray up from the corner: two blades crossed.
        let foot = p * ((h - 0.1) / h);
        let tall = Vec3::Y * paint::MOTE_RISE * 0.75;
        for side in [Vec3::X, Vec3::Z] {
            let w = side * 0.11;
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
        let (p, _) = round_square(h - 0.05 - 0.2 * r(1), (k as f32 + r(2)) / motes as f32);
        // Their beats spread evenly, so the column is never empty.
        let phase = (k as f32 * 0.618).fract().min(0.999);
        speck(
            &mut s,
            p + Vec3::Y * 0.1,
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
                [STREAM + (r(5)).min(0.999), long / 2.2],
            );
        }
        s.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        s.i.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    s.build()
}

/// The shards of a rest's crystal, about its foot on the rest's top: one tall
/// one round the solid rod and a knot leaning out of its root. Dark glass or
/// lit.
fn rest_crystal(size: u8, axis: Vec3, seed: u32, lit: bool) -> Mesh {
    let mut kit = Kit::new();
    let long = 1.0 + SHARD_PER_SIZE * size as f32;
    let side = axis.any_orthonormal_vector();
    let other = axis.cross(side);
    for k in 0..6u32 {
        let r = |n: u32| hash01(seed, k, n);
        let turn = k as f32 * std::f32::consts::TAU / 5.0 + r(1);
        let tilt = if k == 0 { 0.0 } else { 0.35 + 0.45 * r(2) };
        let way = (axis + (side * turn.cos() + other * turn.sin()) * tilt).normalize();
        let len = if k == 0 {
            long
        } else {
            long * (0.25 + 0.3 * r(3))
        };
        // The solid rod is 2.2 m tall and 22 cm thick: inside the first.
        let rad = if k == 0 { 0.42 } else { len * 0.13 };
        let root = if k == 0 {
            -way * 0.2
        } else {
            (side * turn.cos() + other * turn.sin()) * 0.3 - way * 0.15
        };
        if lit {
            crate::crystal::shard(&mut kit, root, way, len, rad, 0.2 * r(4), seed ^ k);
        } else {
            glass_shard(&mut kit, root, way, len, rad);
        }
    }
    kit.build()
}

/// A six-sided shard of dark glass, shaped as `crystal::shard`'s are.
fn glass_shard(kit: &mut Kit, root: Vec3, axis: Vec3, len: f32, rad: f32) {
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
            paint::glass(0.35, facet),
        );
        kit.poly(
            &[at(shoulder, rad, k), at(shoulder, rad, k + 1), root + axis * len],
            out + axis * (rad * 2.5),
            paint::glass(0.85, facet * 1.1),
        );
    }
}

/// **A rest's light**, about its crystal's foot, each part shown in its own
/// state (`light.wgsl`): unreached, an ember in the root; next, a beacon that
/// breathes; lit, a halo up the crystal and a pool of its light on the rock.
fn rest_light(size: u8, axis: Vec3) -> Mesh {
    let mut s = Sheet::default();
    let long = 1.0 + SHARD_PER_SIZE * size as f32;
    let (unreached, next, lit) = (0.0, 1.0, 2.0);
    let heart = axis * 0.5;
    // The ember: small, and never under a few pixels, so seven can be counted.
    speck(&mut s, heart + Vec3::Y * 0.1, 0.55, 3.0, paint::DEEP, paint::EMBER, MARK, unreached);
    speck(&mut s, heart + Vec3::Y * 0.1, 0.18, 1.6, paint::GLOW, paint::EMBER, MARK, unreached);
    // The beacon.
    speck(&mut s, axis * (long * 0.5), long * 0.75, 7.0, paint::DEEP, paint::BEACON, MARK, next);
    speck(&mut s, axis * (long * 0.55), 0.4, 2.5, paint::CORE, paint::BEACON, MARK, next);
    // Lit: light up the whole of it, a spark at the tip.
    for (t, r) in [(0.25, 0.55), (0.55, 0.45), (0.85, 0.3)] {
        speck(&mut s, axis * (long * t), long * r, 5.0, paint::DEEP, paint::HALO, MARK, lit);
    }
    speck(&mut s, axis * long, 0.45, 3.0, paint::CORE, paint::HALO * 2.0, MARK, lit);
    let floor = Vec3::Y * 0.05;
    ring(&mut s, floor, (0.0, paint::POOL), (1.3, paint::POOL * 0.7), paint::GLOW, MARK, lit);
    ring(&mut s, floor, (1.3, paint::POOL * 0.7), (4.2, 0.0), paint::DEEP, MARK, lit);
    s.build()
}

/// The small lights on the first stones and by each lifting rest
/// (`seam::lights`, after the seven): a little knot of shards and its glow,
/// always lit.
fn small_lights() -> (Mesh, Mesh, Vec3) {
    let small = || seam::lights().skip(seam::RESTS.len());
    let origin = small().next().map_or(Vec3::ZERO, |c| v3(c.at));
    let mut kit = Kit::new();
    let mut s = Sheet::default();
    for c in small() {
        let at = v3(c.at) - origin;
        for k in 0..3u32 {
            let r = |n: u32| hash01(c.seed, k, n);
            let way = Vec3::new(r(1) - 0.5, 1.0, r(2) - 0.5).normalize();
            let len = if k == 0 { 1.1 } else { 0.4 + 0.3 * r(3) };
            crate::crystal::shard(&mut kit, at - way * 0.1, way, len, len * 0.14, 0.2, c.seed ^ k);
        }
        speck(&mut s, at + Vec3::Y * 0.6, 0.9, 3.0, paint::DEEP, paint::HALO * 1.6, GLOW, 1.0);
    }
    (kit.build(), s.build(), origin)
}

/// **The burst after rest `k`**: a soft light lying on each stone's top, the
/// first the brightest, with a speck over its middle. About the first.
fn burst_light(k: usize) -> (Mesh, Vec3) {
    let mut s = Sheet::default();
    let at = |i: usize| {
        let st = &seam::STONES[i];
        Vec3::new(m(st.at.0), m(st.top), m(st.at.1))
    };
    let stones = seam::burst(k);
    let origin = at(stones.start);
    let mut strength = paint::STONE;
    for i in stones {
        let st = &seam::STONES[i];
        let r = m(if st.wide > 0 { st.wide } else { st.half });
        let c = at(i) - origin + Vec3::Y * 0.06;
        ring(&mut s, c, (0.0, 0.0), (r * 0.55, strength * 0.45), paint::DEEP, GLOW, 1.0);
        ring(&mut s, c, (r * 0.55, strength * 0.45), (r * 0.9, strength), paint::GLOW, GLOW, 1.0);
        ring(&mut s, c, (r * 0.9, strength), (r * 1.05, 0.0), paint::GLOW, GLOW, 1.0);
        speck(&mut s, c + Vec3::Y * 0.35, 0.14, 2.2, paint::CORE, strength, GLOW, 1.0);
        strength *= paint::STONE_FADE;
    }
    (s.build(), origin)
}

/// **The streak a caught fighter is**: a head, and three thin blades behind it
/// along `+Z`, one metre long, scaled to the speed.
fn streak() -> Mesh {
    let mut s = Sheet::default();
    for k in 0..3 {
        let turn = std::f32::consts::PI * k as f32 / 3.0;
        let w = Vec3::new(turn.cos(), turn.sin(), 0.0) * 0.45;
        for (width, rgb, a) in [
            (1.0, paint::DEEP, paint::STREAK * 0.6),
            (0.35, paint::CORE, paint::STREAK),
        ] {
            quad(
                &mut s,
                [-w * width, w * width, Vec3::Z + w * 0.05, Vec3::Z - w * 0.05],
                [a, a, 0.0, 0.0],
                rgb,
                GLOW,
                1.0,
            );
        }
    }
    speck(&mut s, Vec3::ZERO, 0.85, 6.0, paint::DEEP, paint::STREAK, GLOW, 1.0);
    speck(&mut s, Vec3::ZERO, 0.32, 3.0, paint::CORE, paint::STREAK, GLOW, 1.0);
    s.build()
}

/// **The light gathering into a body**: a column a fighter's height, motes
/// in it, about the middle of the body.
fn gather() -> Mesh {
    let mut s = Sheet::default();
    for (t, r) in [(-0.55, 0.45), (0.0, 0.55), (0.55, 0.42)] {
        speck(&mut s, Vec3::Y * t, r, 4.0, paint::DEEP, paint::STREAK * 0.6, GLOW, 1.0);
        speck(&mut s, Vec3::Y * t, r * 0.45, 2.0, paint::CORE, paint::STREAK * 0.7, GLOW, 1.0);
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
    dark: Entity,
    lit: Entity,
    light: Entity,
}

struct Built {
    root: Entity,
    slabs: Vec<Slab>,
    rests: Vec<Rest>,
    bursts: Vec<(usize, Entity)>,
    streaks: [(Entity, Entity); MAX_PLAYERS],
    lamp: Entity,
    all: Vec<Entity>,
}

#[derive(Resource, Default)]
struct Climb(Option<Built>);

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
        let e = commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(shard.clone()),
                Transform::from_translation(at),
                Visibility::default(),
                bevy::pbr::NotShadowCaster,
                ChildOf(parent),
            ))
            .id();
        e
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
        solid(commands, slab_crystal(m(s.half), k as u32 * 97 + 5), Vec3::ZERO, e);
        slab_roots.push((drift, at, e, m(s.half), k as u32 * 97 + 5));
    }
    let mut rest_solids = Vec::new();
    for (k, c) in seam::lights().take(seam::RESTS.len()).enumerate() {
        let at = v3(c.at);
        let axis = v3(c.dir).normalize();
        let dark = solid(commands, rest_crystal(c.size, axis, c.seed, false), at, root);
        let lit = solid(commands, rest_crystal(c.size, axis, c.seed, true), at, root);
        all.extend([dark, lit]);
        rest_solids.push((k, at, axis, c.size, dark, lit));
    }
    let (small_shards, small_glow, small_at) = small_lights();
    all.push(solid(commands, small_shards, small_at, root));

    let mut glow = |commands: &mut Commands, mesh: Mesh, at: Vec3, parent: Entity| {
        commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(light.clone()),
                Transform::from_translation(at),
                Visibility::default(),
                MeshTag(0),
                bevy::pbr::NotShadowCaster,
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
        .map(|(_, at, axis, size, dark, lit)| {
            let l = glow(commands, rest_light(size, axis), at, root);
            all.push(l);
            Rest { dark, lit, light: l }
        })
        .collect();
    let bursts = BURSTS
        .iter()
        .map(|&k| {
            let (mesh, at) = burst_light(k);
            let e = glow(commands, mesh, at, root);
            all.push(e);
            (k, e)
        })
        .collect();
    let streaks = std::array::from_fn(|_| {
        let a = glow(commands, streak(), Vec3::ZERO, root);
        let b = glow(commands, gather(), Vec3::ZERO, root);
        all.extend([a, b]);
        (a, b)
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
        streaks,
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
fn tell(tags: &mut Query<&mut MeshTag>, e: Entity, frame: u32, level: f32) {
    if let Ok(mut tag) = tags.get_mut(e) {
        let want = (frame & 0x00ff_ffff) | (((level.clamp(0.0, 1.0) * 255.0).round() as u32) << 24);
        if tag.0 != want {
            tag.0 = want;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut lights: ResMut<Assets<Light>>,
    sim: Res<crate::Sim>,
    stream: Res<crate::stream::Stream>,
    mut climb: ResMut<Climb>,
    mut seen: Query<&mut Visibility>,
    mut tags: Query<&mut MeshTag>,
    mut places: Query<&mut Transform>,
    mut lamps: Query<&mut PointLight>,
) {
    let on = seam::LAID && crate::cave::roofed(&sim);
    let root = stream.root().filter(|_| on);
    if climb.0.as_ref().map(|b| b.root) != root {
        // Out of the place, or a new root: drop what stood (some of it went
        // with its root already).
        if let Some(old) = climb.0.take() {
            for e in old.all {
                if let Some(mut c) = commands.get_entity(e).ok() {
                    c.despawn();
                }
            }
        }
        if let Some(r) = root {
            climb.0 = Some(build(
                &mut commands,
                &mut meshes,
                &mut standard,
                &mut lights,
                r,
            ));
        }
        return;
    }
    let Some(built) = &climb.0 else {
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
        show(&mut seen, rest.lit, k < lit);
        show(&mut seen, rest.dark, k >= lit);
        tell(&mut tags, rest.light, frame, state);
    }
    for &(k, e) in &built.bursts {
        let now = lit == k + 1;
        show(&mut seen, e, now);
        tell(&mut tags, e, frame, 1.0);
    }
    // The one lamp: at the last rest lit, for the bodies standing by it.
    let at = (lit > 0)
        .then(|| seam::lights().nth(lit.min(seam::RESTS.len()) - 1))
        .flatten();
    show(&mut seen, built.lamp, at.is_some());
    if let (Some(c), Ok(mut t), Ok(mut lamp)) = (
        at,
        places.get_mut(built.lamp),
        lamps.get_mut(built.lamp),
    ) {
        t.translation = v3(c.at) + v3(c.dir) * 3.0;
        lamp.intensity = look::crystal::pool_lumens(c.size) * 0.12;
    }
    let o = v3(w.map_origin());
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
        let long = (vel.length() * 0.22).clamp(1.5, 7.0) * if gathering { left } else { 1.0 };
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
            rest_crystal(5, Vec3::Y, 1, true),
            rest_crystal(5, Vec3::Y, 1, false),
            rest_light(5, Vec3::Y),
            streak(),
            gather(),
        ];
        all.extend(BURSTS.iter().map(|&k| burst_light(k).0));
        assert!(all.iter().all(|m| m.count_vertices() > 0));
        for k in BURSTS {
            assert!(!seam::burst(k).is_empty(), "{k}");
        }
        assert!(seam::solids().iter().all(is_rest_crystal));
        for solid in sim::underfall::course::lip_crystals() {
            assert!(!is_rest_crystal(&solid));
        }
    }
}
