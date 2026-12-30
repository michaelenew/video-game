//! **The lights of the Underfall's climb, as the game shows them**
//! (`game::climblight`, its shader `light.wgsl`): the crystal in a slab's
//! rim with its glow, rays, motes and the light streaming under it while it
//! rises; the great crystals dark, next and lit; the small lights; the glow on
//! the stones between two of them; and the light a caught fighter is.
//!
//! Colours and strengths are `look::climb` and `look::crystal`, the state is
//! the world's (`World::lifts`, `Player::lit`, `drawn`), and the shapes are
//! the game's, plainer: a slab's outline is a square here, as its rock is.
//! What is added light in the game is added here (`Canvas::glow_tri`), behind
//! whatever stands nearer, and never fogged.

use look::climb as paint;
use sim::arena::{Material, Solid};
use sim::underfall::seam;
use sim::{Fx, V3, World};

use crate::raster::{Canvas, V, add, cross, dot, scale, sub, unit};
use crate::spells::Bright;

/// The height of the game's own pictures, and its focal length in them
/// (58 degrees): what its least pixel sizes are counted in.
const GAME_H: f32 = 760.0;
const GAME_FOCAL: f32 = 685.0;
/// The share of added light the game's tonemapper lets through, about.
const GAIN: f32 = 0.8;
/// Metres a unit of a great crystal's size adds to its longest shard.
const SHARD_PER_SIZE: f32 = 0.62;
const UP: V = [0.0, 1.0, 0.0];

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn v3(p: V3) -> V {
    [f(p.x), f(p.y), f(p.z)]
}

fn m(cm: i32) -> f32 {
    cm as f32 * 0.01
}

/// A number from 0 to 1 that is always the same for the same three.
fn hash(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h & 0xFFFF) as f32 / 65536.0
}

fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn there(world: &World) -> bool {
    seam::LAID && sim::underfall::is(world.arena)
}

/// **Is this box the solid rod inside a great crystal?** The game draws the
/// shards round it and not the box.
pub(crate) fn hidden(s: &Solid, arena: sim::arena::ArenaId, rods: &[Solid]) -> bool {
    s.material == Material::Crystal
        && seam::LAID
        && sim::underfall::is(arena)
        && rods.iter().any(|c| {
            c.max.y.sub(c.min.y) == s.max.y.sub(s.min.y)
                && c.max.x.sub(c.min.x) == s.max.x.sub(s.min.x)
        })
}

// ---- where things are ------------------------------------------------------

struct Slab {
    /// The middle of its top now, and half its width.
    top: V,
    h: f32,
    seed: u32,
    /// How awake it is, and how strongly light streams under it: 0 to 1.
    awake: f32,
    falling: f32,
}

fn slabs(world: &World) -> impl Iterator<Item = Slab> + '_ {
    let o = world.map_origin();
    seam::slabs()
        .into_iter()
        .enumerate()
        .map(move |(k, drift)| {
            let s = &seam::SLABS[k];
            let offset = v3(world.drift_offset(&drift));
            let top = add(
                [m(s.at.0) - f(o.x), m(s.top) - f(o.y), m(s.at.1) - f(o.z)],
                offset,
            );
            let slot = match drift.kind {
                sim::drift::Kind::Ridden { slot, .. } => slot as usize,
                _ => 0,
            };
            let up = world.lifts[slot % world.lifts.len()] as f32;
            let whole = drift.ride_frames() as f32;
            let awake = (up / paint::WAKE_FRAMES).clamp(0.0, 1.0);
            Slab {
                top,
                h: m(s.half),
                seed: k as u32 * 97 + 5,
                awake,
                falling: awake * ((whole - up) / paint::WAKE_FRAMES).clamp(0.0, 1.0),
            }
        })
}

/// A great crystal's shard: root, way, length, thickness.
type Shard = (V, V, f32, f32);

fn frame_of(axis: V) -> (V, V) {
    let u = unit(cross(
        axis,
        if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        },
    ));
    (u, cross(axis, u))
}

fn shards(at: V, size: u8, axis: V, seed: u32) -> [Shard; 6] {
    let long = 1.0 + SHARD_PER_SIZE * size as f32;
    let (side, other) = frame_of(axis);
    std::array::from_fn(|k| {
        let k = k as u32;
        let r = |n: u32| hash(seed, k, n);
        let turn = k as f32 * std::f32::consts::TAU / 5.0 + r(1);
        let tilt = if k == 0 { 0.0 } else { 0.35 + 0.45 * r(2) };
        let out = add(scale(side, turn.cos()), scale(other, turn.sin()));
        let way = unit(add(axis, scale(out, tilt)));
        if k == 0 {
            (sub(at, scale(way, 0.2)), way, long, 0.42)
        } else {
            let len = long * (0.25 + 0.3 * r(3));
            let root = add(at, sub(scale(out, 0.3), scale(way, 0.15)));
            (root, way, len, len * 0.13)
        }
    })
}

/// A six-sided shard with a point, unlit: `colour(how far up, facet)`.
fn shard(
    cv: &mut Canvas,
    (root, way, len, rad): Shard,
    light: V,
    colour: impl Fn(f32, f32) -> [f32; 3],
) {
    let (u, v) = frame_of(way);
    let at = |h: f32, r: f32, k: usize| {
        let t = std::f32::consts::TAU * k as f32 / 6.0;
        add(
            add(root, scale(way, h)),
            scale(add(scale(u, t.cos()), scale(v, t.sin())), r),
        )
    };
    let tip = add(root, scale(way, len));
    let light = unit(light);
    let shoulder = len * 0.72;
    for k in 0..6 {
        let out = unit(sub(
            scale(add(at(0.0, 1.0, k), at(0.0, 1.0, k + 1)), 0.5),
            root,
        ));
        let facet = dot(out, light) * 0.5 + 0.5;
        if dot(out, sub(at(0.0, rad, k), cv.eye)) >= 0.0 {
            continue;
        }
        let (a, b) = (at(0.0, rad * 0.8, k), at(0.0, rad * 0.8, k + 1));
        let (c, d) = (at(shoulder, rad, k + 1), at(shoulder, rad, k));
        let low = colour(0.3, facet);
        cv.flat_tri(a, b, c, low);
        cv.flat_tri(a, c, d, low);
        cv.flat_tri(d, c, tip, colour(0.85, facet * 1.1));
    }
}

/// The way the roof's crystals are shaded from, which the game's lit shards use.
const LIT_FROM: V = [-0.35, 0.55, -0.45];

fn lit_shard(cv: &mut Canvas, s: Shard, pick: f32) {
    shard(cv, s, LIT_FROM, |t, facet| {
        look::crystal::shard(pick, t, facet)
    });
}

/// 0 unreached, 1 the next one, 2 lit.
fn state(lit: usize, k: usize) -> u8 {
    if k < lit { 2 } else { (k == lit) as u8 }
}

fn great(world: &World) -> impl Iterator<Item = (usize, V, u8, V, u32)> {
    let o = v3(world.map_origin());
    seam::lights()
        .take(seam::RESTS.len())
        .enumerate()
        .map(move |(k, c)| (k, sub(v3(c.at), o), c.size, unit(v3(c.dir)), c.seed))
}

fn little(world: &World) -> impl Iterator<Item = (V, u32)> {
    let o = v3(world.map_origin());
    seam::lights()
        .skip(seam::RESTS.len())
        .map(move |c| (sub(v3(c.at), o), c.seed))
}

fn stone_top(world: &World, i: usize) -> (V, f32) {
    let o = v3(world.map_origin());
    let s = &seam::STONES[i];
    let r = m(if s.wide > 0 { s.wide } else { s.half });
    (sub([m(s.at.0), m(s.top), m(s.at.1)], o), r)
}

// ---- the crystals, solid ---------------------------------------------------

/// A slab's outline: `t` of the way round its square, and the way out there.
fn rim(slab: &Slab, t: f32, inward: f32) -> (V, V) {
    let side = (t.rem_euclid(1.0) * 4.0).floor();
    let along = (t.rem_euclid(1.0) * 4.0 - side) * 2.0 - 1.0;
    let h = slab.h;
    let (p, out) = match side as u32 {
        0 => ([along * h, 0.0, -h], [0.0, 0.0, -1.0]),
        1 => ([h, 0.0, along * h], [1.0, 0.0, 0.0]),
        2 => ([-along * h, 0.0, h], [0.0, 0.0, 1.0]),
        _ => ([-h, 0.0, -along * h], [-1.0, 0.0, 0.0]),
    };
    let flat = dot(p, p).sqrt().max(0.5);
    (add(slab.top, scale(p, 1.0 - inward / flat)), out)
}

/// The points round a slab's rim.
const ROUND: usize = 48;
const SEAM_WIDE: f32 = 0.46;

/// Where its seam is thickest, and how wide it stands at each point.
fn seam_of(seed: u32) -> ([usize; 3], [f32; ROUND]) {
    let knots: [usize; 3] = std::array::from_fn(|k| {
        let r = hash(seed, k as u32, 41);
        ((k as f32 + 0.15 + 0.7 * r) / 3.0 * ROUND as f32) as usize % ROUND
    });
    let wide = std::array::from_fn(|i| {
        let knot = knots
            .iter()
            .enumerate()
            .map(|(k, &c)| {
                let d = i.abs_diff(c).min(ROUND - i.abs_diff(c)) as f32 / ROUND as f32;
                (1.0 - 0.22 * k as f32) * (-(d / 0.075).powi(2)).exp()
            })
            .fold(0.0, f32::max);
        let thin = hash(seed, i as u32 / 5, 9);
        let bed = if thin > 0.34 { 0.05 + 0.08 * thin } else { 0.0 };
        (SEAM_WIDE * knot).max(bed)
    });
    (knots, wide)
}

fn slab_crystal(cv: &mut Canvas, s: &Slab) {
    let (knots, wide) = seam_of(s.seed);
    let t = |i: usize| i as f32 / ROUND as f32;
    let lift = [0.0, 0.015, 0.0];
    for i in 0..ROUND {
        let (a, b) = (wide[i], wide[(i + 1) % ROUND]);
        if a + b <= 0.0 {
            continue;
        }
        let tone = 0.42 + 0.2 * hash(s.seed, i as u32, 61);
        let (p, out) = rim(s, t(i), 0.02);
        let (q, _) = rim(s, t(i + 1), 0.02);
        let (pi, qi) = (rim(s, t(i), 0.02 + a).0, rim(s, t(i + 1), 0.02 + b).0);
        let top = look::crystal::shard(0.1, tone, 0.8);
        cv.flat_tri(add(p, lift), add(q, lift), add(qi, lift), top);
        cv.flat_tri(add(p, lift), add(qi, lift), add(pi, lift), top);
        if dot(out, sub(p, cv.eye)) < 0.0 {
            let drop = |w: f32| [0.0, 0.05 + 0.4 * w, 0.0];
            let (p, q) = (rim(s, t(i), -0.01).0, rim(s, t(i + 1), -0.01).0);
            let side = look::crystal::shard(0.1, tone - 0.1, 0.6);
            cv.flat_tri(add(p, lift), add(q, lift), sub(q, drop(b)), side);
            cv.flat_tri(add(p, lift), sub(q, drop(b)), sub(p, drop(a)), side);
        }
    }
    for (k, &c) in knots.iter().enumerate() {
        for j in 0..3u32 {
            let r = |n: u32| hash(s.seed, k as u32 * 3 + j, n);
            let (root, out) = rim(s, t((c + ROUND + j as usize * 2 - 2) % ROUND), 0.16);
            let len = [0.85, 0.5, 0.32][(j as usize + k) % 3] * (0.75 + 0.4 * r(1));
            let way = unit(add(
                scale(UP, 0.6 + 0.6 * r(2)),
                scale(out, 0.5 + 0.4 * r(3)),
            ));
            lit_shard(cv, (root, way, len, len * 0.17), 0.15);
        }
    }
    for k in 0..11u32 {
        let r = |n: u32| hash(s.seed, k, n + 20);
        let (p, _) = rim(s, (k as f32 + 0.5 * r(3)) / 11.0, 0.0);
        let p = add(s.top, scale(sub(p, s.top), 0.35 + 0.45 * r(2)));
        let len = 0.6 + 1.1 * r(4) * r(4);
        let way = unit([r(5) - 0.5, -1.6, r(6) - 0.5]);
        lit_shard(
            cv,
            (sub(p, [0.0, 0.55, 0.0]), way, len, len * 0.14),
            0.3 * r(7),
        );
    }
}

/// What is solid of the climb's lights: the crystals in the slabs' rims, the
/// great ones dark or lit, and the small ones.
pub(crate) fn crystals(cv: &mut Canvas, world: &World, seat: usize, range: f32) {
    if !there(world) {
        return;
    }
    let lit = world.players[seat].lit as usize;
    cv.cur = crate::words::of_material(Material::Rock);
    for s in slabs(world) {
        if seen_at(cv, s.top, 12.0, range) {
            slab_crystal(cv, &s);
        }
    }
    cv.cur = crate::words::of_material(Material::Crystal);
    for (k, at, size, axis, seed) in great(world) {
        if !seen_at(cv, at, 8.0, range) {
            continue;
        }
        let glow = [0.0, paint::NEXT, 1.0][state(lit, k) as usize];
        for (j, s) in shards(at, size, axis, seed).into_iter().enumerate() {
            if glow >= 1.0 {
                lit_shard(cv, s, 0.2 * hash(seed, j as u32, 4));
            } else {
                shard(cv, s, [0.35, 0.55, 0.45], |t, facet| {
                    look::tint::mix(
                        paint::glass(t, facet),
                        look::crystal::shard(0.15, t, facet),
                        glow,
                    )
                });
            }
        }
    }
    for (i, (at, seed)) in little(world).enumerate() {
        if !seen_at(cv, at, 3.0, range) {
            continue;
        }
        if i == 0 {
            for (tip, radius) in paint::SHORE_FAN {
                let way = unit(tip);
                lit_shard(
                    cv,
                    (
                        sub(at, scale(way, 0.1)),
                        way,
                        dot(tip, tip).sqrt() + 0.1,
                        radius,
                    ),
                    0.2,
                );
            }
            continue;
        }
        for k in 0..3u32 {
            let r = |n: u32| hash(seed, k, n);
            let way = unit([r(1) - 0.5, 1.0, r(2) - 0.5]);
            let len = if k == 0 { 1.1 } else { 0.4 + 0.3 * r(3) };
            lit_shard(cv, (sub(at, scale(way, 0.1)), way, len, len * 0.14), 0.2);
        }
    }
}

/// Could a thing `wide` metres about `at` be on the picture?
fn seen_at(cv: &Canvas, at: V, wide: f32, range: f32) -> bool {
    let to = sub(at, cv.eye);
    dot(to, cv.fwd) > -wide && dot(to, to).sqrt() < range + wide
}

// ---- the light -------------------------------------------------------------

/// A surface gives way to an eye near it.
fn near(cv: &Canvas, p: V) -> f32 {
    let d = sub(p, cv.eye);
    smooth(1.0, 3.2, dot(d, d).sqrt())
}

fn quad(cv: &mut Canvas, p: [V; 4], a: [f32; 4], rgb: [f32; 3]) {
    let a = std::array::from_fn::<f32, 4, _>(|k| a[k] * near(cv, p[k]) * GAIN);
    cv.glow_tri([p[0], p[1], p[2]], [a[0], a[1], a[2]], rgb);
    cv.glow_tri([p[0], p[2], p[3]], [a[0], a[2], a[3]], rgb);
}

/// A soft round speck square to the eye: `size` metres to its rim, never
/// under `least` of the game's pixels, drawn `pull` metres toward the eye.
fn speck(cv: &mut Canvas, at: V, size: f32, least: f32, rgb: [f32; 3], strength: f32, pull: f32) {
    let to = sub(cv.eye, at);
    let far = dot(to, to).sqrt();
    let a = strength * GAIN * near(cv, at) * smooth(size, size + 3.0, far);
    let at = if pull > 0.0 {
        add(at, scale(unit(to), pull.max(far * 0.035 - 2.0)))
    } else {
        at
    };
    let Some((x, y, z)) = cv.project(at) else {
        return;
    };
    let px = (size * cv.focal / z)
        .max(least * cv.h as f32 / GAME_H)
        .min(0.17 * cv.h as f32);
    cv.glow_disc((x, y, z), px, a, rgb);
}

/// A flat ring of light about `centre`, from `r0` to `r1`.
fn ring(cv: &mut Canvas, centre: V, (r0, a0): (f32, f32), (r1, a1): (f32, f32), rgb: [f32; 3]) {
    const N: usize = 20;
    let at = |k: usize, r: f32| {
        let t = std::f32::consts::TAU * k as f32 / N as f32;
        add(centre, [t.cos() * r, 0.0, t.sin() * r])
    };
    for k in 0..N {
        quad(
            cv,
            [at(k, r0), at(k + 1, r0), at(k + 1, r1), at(k, r1)],
            [a0, a0, a1, a1],
            rgb,
        );
    }
}

fn slab_light(cv: &mut Canvas, s: &Slab, t: f32) {
    let (knots, wide) = seam_of(s.seed);
    let phase = |a: f32| 0.75 + 0.35 * (t * 1.4 + a * std::f32::consts::TAU).sin();
    let idle = paint::SLAB_IDLE * phase(0.0);
    let glow = idle + (1.0 - idle) * s.awake;
    let up = [0.0, 0.04, 0.0];
    let turn = |i: usize| i as f32 / ROUND as f32;
    let share = |i: usize| glow * paint::SLAB_RIM * (0.45 + 0.55 * wide[i % ROUND] / SEAM_WIDE);
    for i in 0..ROUND {
        let j = i + 1;
        let (a, b) = (share(i), share(j));
        for (from, to, inner, outer) in [(1.0, 0.1, 0.0, 1.0), (0.1, -0.5, 1.0, 0.0)] {
            let p = [
                add(rim(s, turn(i), from).0, up),
                add(rim(s, turn(j), from).0, up),
                add(rim(s, turn(j), to).0, up),
                add(rim(s, turn(i), to).0, up),
            ];
            quad(
                cv,
                p,
                [a * inner, b * inner, b * outer, a * outer],
                paint::GLOW,
            );
        }
        let (p, out) = rim(s, turn(i), -0.04);
        if dot(out, sub(p, cv.eye)) < 0.0 {
            let q = rim(s, turn(j), -0.04).0;
            let down = [0.0, 0.6, 0.0];
            quad(
                cv,
                [p, q, sub(q, down), sub(p, down)],
                [a * 0.8, b * 0.8, 0.0, 0.0],
                paint::DEEP,
            );
        }
    }
    // The rays, from the knots and from across.
    let across = (knots[0] + ROUND / 2) % ROUND;
    for (k, &i) in knots.iter().chain([&across]).enumerate() {
        let foot = rim(s, turn(i), 0.15).0;
        let tall = scale(UP, paint::MOTE_RISE * [0.95, 0.75, 0.6, 0.8][k]);
        let r = paint::SLAB_RAY * glow;
        for w in [[0.11, 0.0, 0.0], [0.0, 0.0, 0.11]] {
            let p = [
                sub(foot, w),
                add(foot, w),
                add(add(foot, tall), w),
                sub(add(foot, tall), w),
            ];
            quad(cv, p, [r, r, 0.0, 0.0], paint::GLOW);
        }
    }
    // The motes that rise from the edge.
    let motes = (s.h * 18.0) as u32;
    let d = sub(s.top, cv.eye);
    let far = 1.0 - smooth(45.0, 110.0, dot(d, d).sqrt());
    for k in 0..motes {
        if far <= 0.0 {
            break;
        }
        let r = |n: u32| hash(s.seed ^ 0x51, k, n);
        let own = (k as f32 * 0.618).fract().min(0.98);
        let life = (own + t * (0.20 + 0.10 * (own * 13.7).fract())).fract();
        let at = rim(s, (k as f32 + r(2)) / motes as f32, 0.05 + 0.25 * r(1)).0;
        let rise = 0.1 + life * paint::MOTE_RISE * (0.65 + 0.35 * r(5));
        let a = paint::SLAB_MOTE
            * far
            * (life * std::f32::consts::PI).sin().max(0.0).powf(0.6)
            * (0.75 + 0.25 * s.awake);
        let rgb = if r(4) > 0.7 { paint::CORE } else { paint::GLOW };
        speck(
            cv,
            add(at, [0.0, rise, 0.0]),
            0.08 + 0.05 * r(3),
            2.8,
            rgb,
            a,
            0.0,
        );
    }
    // And the light that streams down while it rises.
    if s.falling <= 0.0 {
        return;
    }
    const N: u32 = 14;
    const ROWS: usize = 8;
    for k in 0..N {
        let r = |n: u32| hash(s.seed ^ 0x93, k, n);
        let inset = 0.1 + 0.6 * r(1) * r(1);
        let square = Slab {
            top: s.top,
            h: s.h - inset,
            ..*s
        };
        let (p, out) = rim(&square, (k as f32 + r(2)) / N as f32, 0.0);
        let w = scale(cross(out, UP), 0.10 + 0.10 * r(3));
        let long = paint::STREAM_FALL * (0.55 + 0.45 * r(4));
        let top = sub(p, [0.0, 0.6, 0.0]);
        let at = |v: f32, side: f32| {
            add(
                sub(top, [0.0, long * v, 0.0]),
                scale(w, side * (1.0 - 0.7 * v)),
            )
        };
        let a = |v: f32| {
            let run = 0.5 + 0.5 * (std::f32::consts::TAU * (v * long / 2.2 - t * 1.9 + r(5))).sin();
            paint::SLAB_STREAM * s.falling * (0.2 + 0.8 * run * run * run) * (1.0 - v)
        };
        for row in 0..ROWS {
            let (v0, v1) = (row as f32 / ROWS as f32, (row + 1) as f32 / ROWS as f32);
            for side in [-1.0, 1.0] {
                quad(
                    cv,
                    [at(v0, 0.0), at(v0, side), at(v1, side), at(v1, 0.0)],
                    [a(v0), 0.0, 0.0, a(v1)],
                    paint::GLOW,
                );
            }
        }
    }
}

/// The shaft of light standing over the next great crystal, wider on the
/// ground the further off it is seen.
fn shaft(cv: &mut Canvas, foot: V, t: f32) {
    let eye = sub(cv.eye, foot);
    let far = dot(eye, eye).sqrt();
    let half = (2.6 * far / GAME_FOCAL).max(0.3);
    let tall = (far * 0.16).clamp(12.0, 80.0);
    let side = scale(unit(cross(UP, eye)), half);
    let breath = 0.85 + 0.15 * (t * 2.3).sin();
    let distant = smooth(100.0, 450.0, far);
    let white = 0.3 - 0.15 * distant;
    let rgb = look::tint::mix(paint::DEEP, [1.0, 1.0, 1.0], white * 0.5);
    let full = paint::BEACON * (0.4 + 0.6 * smooth(10.0, 150.0, far)) * breath;
    let edge = full * 0.5 * smooth(100.0, 400.0, far);
    let rows = [(0.0, 1.0), (0.55, 1.0), (0.78, 0.5), (1.0, 0.0)];
    for w in rows.windows(2) {
        let ((v0, a0), (v1, a1)) = (w[0], w[1]);
        let mid = |v: f32| add(foot, scale(UP, tall * v));
        for s in [-1.0f32, 1.0] {
            quad(
                cv,
                [
                    mid(v0),
                    add(mid(v0), scale(side, s)),
                    add(mid(v1), scale(side, s)),
                    mid(v1),
                ],
                [full * a0, edge * a0, edge * a1, full * a1],
                rgb,
            );
        }
    }
}

/// A skin of light over each shard of a lit crystal, strongest at the root.
fn within(cv: &mut Canvas, at: V, size: u8, axis: V, seed: u32) {
    for (root, way, len, rad) in shards(at, size, axis, seed) {
        let (u, v) = frame_of(way);
        let at = |h: f32, r: f32, k: usize| {
            let t = std::f32::consts::TAU * k as f32 / 6.0;
            add(
                add(root, scale(way, h)),
                scale(add(scale(u, t.cos()), scale(v, t.sin())), r),
            )
        };
        let w = paint::WITHIN;
        let rows = [
            (0.0, 0.92, w),
            (0.35, 1.04, w * 0.6),
            (0.72, 1.08, w * 0.3),
            (1.0, 0.0, w * 0.15),
        ];
        for k in 0..6 {
            // The near side of the skin only: the far side is inside it.
            let out = sub(at(0.0, 1.0, k), root);
            if dot(out, sub(root, cv.eye)) >= 0.0 {
                continue;
            }
            for pair in rows.windows(2) {
                let ((h0, r0, a0), (h1, r1, a1)) = (pair[0], pair[1]);
                quad(
                    cv,
                    [
                        at(h0 * len, r0 * rad, k),
                        at(h0 * len, r0 * rad, k + 1),
                        at(h1 * len, r1 * rad, k + 1),
                        at(h1 * len, r1 * rad, k),
                    ],
                    [a0, a0, a1, a1],
                    if h0 < 0.3 { paint::CORE } else { paint::GLOW },
                );
            }
        }
    }
}

fn great_light(cv: &mut Canvas, at: V, size: u8, axis: V, seed: u32, state: u8, t: f32) {
    let long = 1.0 + SHARD_PER_SIZE * size as f32;
    let along = |k: f32| add(at, scale(axis, k));
    match state {
        0 => {
            let heart = add(along(0.5), [0.0, 0.1, 0.0]);
            speck(cv, heart, 0.55, 5.0, paint::DEEP, paint::EMBER, 1.2);
            speck(cv, heart, 0.18, 2.4, paint::CORE, paint::EMBER, 1.2);
        }
        1 => {
            let breathe = 0.62 + 0.38 * (t * 2.3).sin();
            let a = paint::BEACON * breathe;
            speck(
                cv,
                along(long * 0.5),
                long * 0.75,
                14.0,
                paint::DEEP,
                a,
                1.2,
            );
            speck(cv, along(long * 0.55), 0.55, 6.5, paint::CORE, a, 1.2);
            shaft(cv, at, t);
            let floor = add(at, [0.0, 0.06, 0.0]);
            ring(cv, floor, (0.9, 0.0), (1.6, a), paint::GLOW);
            ring(cv, floor, (1.6, a), (2.3, 0.0), paint::DEEP);
        }
        _ => {
            within(cv, at, size, axis, seed);
            for (h, r, k) in [(0.3, 0.8, 1.0), (0.6, 0.6, 0.7)] {
                speck(
                    cv,
                    along(long * h),
                    long * r,
                    5.0,
                    paint::DEEP,
                    paint::HALO * k,
                    1.2,
                );
            }
            let floor = add(at, [0.0, 0.05, 0.0]);
            let p = paint::POOL;
            ring(cv, floor, (0.0, p), (1.3, p * 0.7), paint::GLOW);
            ring(cv, floor, (1.3, p * 0.7), (4.2, 0.0), paint::DEEP);
        }
    }
}

/// **The added light**, over everything solid; answers what of it is on the
/// picture, for the words.
pub(crate) fn lights(cv: &mut Canvas, world: &World, seat: usize, range: f32) -> Vec<Bright> {
    let mut seen = Vec::new();
    if !there(world) {
        return seen;
    }
    let t = world.frame as f32 / 60.0;
    let lit = world.players[seat].lit as usize;
    let mut note = |cv: &mut Canvas, what: &'static str, anchor: V, wide: f32| {
        if let Some((x, y)) = cv.glow_taken() {
            let d = sub(anchor, cv.eye);
            seen.push(Bright {
                what,
                x,
                y,
                metres: dot(d, d).sqrt(),
                wide,
            });
        }
    };
    for s in slabs(world) {
        if !seen_at(cv, s.top, 12.0, range) {
            continue;
        }
        slab_light(cv, &s, t);
        let what = if s.falling > 0.0 {
            "a bright blue glow along the edge of a slab, light streaming down under it"
        } else if s.awake > 0.5 {
            "a bright blue glow along the edge of a slab"
        } else {
            "a pale blue glow along the edge of a slab"
        };
        note(cv, what, s.top, s.h * 2.0);
    }
    for (k, at, size, axis, seed) in great(world) {
        if !seen_at(cv, at, 90.0, range) {
            continue;
        }
        let state = state(lit, k);
        great_light(cv, at, size, axis, seed, state, t);
        let what = [
            "a small blue glow at the foot of a dark crystal",
            "a blue glow with a thin shaft of light standing over it",
            "a brightly glowing blue crystal",
        ][state as usize];
        note(cv, what, at, 1.0 + SHARD_PER_SIZE * size as f32);
    }
    for (i, (at, _)) in little(world).enumerate() {
        if !seen_at(cv, at, 3.0, range) {
            continue;
        }
        // Always lit, breathing.
        let (height, radius, strength) = if i == 0 {
            paint::SHORE_CORE
        } else {
            (0.6, 0.9, paint::HALO * 1.6)
        };
        let a = strength * (0.75 + 0.35 * (t * 1.4).sin());
        speck(
            cv,
            add(at, [0.0, height, 0.0]),
            radius,
            3.0,
            paint::DEEP,
            a,
            0.0,
        );
        note(cv, "a small blue light", at, 1.0);
    }
    // The stones after a lit one, the first the brightest.
    for k in [1, 3, 5] {
        if lit != k + 1 {
            continue;
        }
        let mut a = paint::STONE;
        for i in seam::burst(k) {
            let (top, r) = stone_top(world, i);
            let c = add(top, [0.0, 0.06, 0.0]);
            ring(cv, c, (0.0, 0.0), (r * 0.55, a * 0.45), paint::DEEP);
            ring(cv, c, (r * 0.55, a * 0.45), (r * 0.9, a), paint::GLOW);
            ring(cv, c, (r * 0.9, a), (r * 1.05, 0.0), paint::GLOW);
            speck(cv, add(c, [0.0, 0.35, 0.0]), 0.14, 2.2, paint::CORE, a, 0.0);
            note(cv, STONE_GLOW, top, r * 2.0);
            a *= paint::STONE_FADE;
        }
    }
    // A fighter the light has caught is light and not a body.
    for (i, p) in world.players.iter().enumerate() {
        if !world.is_present(i) || p.drawn == 0 {
            continue;
        }
        let middle = add(v3(p.pos), [0.0, 0.9, 0.0]);
        let vel = v3(p.vel);
        let speed = dot(vel, vel).sqrt();
        let back = scale(unit(vel), -1.0);
        let long = (speed * 0.16).clamp(1.2, 4.0);
        let (u, v) = frame_of(back);
        for w in [u, v] {
            let w = scale(w, 0.22);
            let end = add(middle, scale(back, long));
            let a = paint::STREAK;
            quad(
                cv,
                [sub(middle, w), add(middle, w), end, end],
                [a, a, 0.0, 0.0],
                paint::DEEP,
            );
        }
        speck(cv, middle, 0.6, 6.0, paint::DEEP, paint::STREAK, 0.0);
        speck(cv, middle, 0.24, 3.0, paint::CORE, paint::STREAK, 0.0);
        note(cv, "a streak of blue light", middle, long);
    }
    seen
}

const STONE_GLOW: &str = "a blue glow on top of a stone";

/// Place the light the eye actually saw. A sliver at the bottom of the
/// picture can share the crosshair's column without being near the target.
fn location(x: f32, y: f32) -> &'static str {
    let band = |v| {
        if v < 0.35 {
            0
        } else if v > 0.65 {
            2
        } else {
            1
        }
    };
    [
        ["upper left", "above the crosshair", "upper right"],
        [
            "left of the crosshair",
            "near the crosshair",
            "right of the crosshair",
        ],
        ["lower left", "below the crosshair", "lower right"],
    ][band(y)][band(x)]
}

/// Name each visible stepping stone. For repeated lights of other kinds
/// keep the nearest and the count. The distances are from the camera.
pub(crate) fn describe(seen: &[Bright], w: usize, h: usize) -> Vec<String> {
    let mut lines: Vec<(&Bright, usize)> = Vec::new();
    for s in seen {
        if s.what == STONE_GLOW {
            lines.push((s, 1));
            continue;
        }
        match lines.iter_mut().find(|(b, _)| b.what == s.what) {
            Some((b, n)) => {
                *n += 1;
                if s.metres < b.metres {
                    *b = s;
                }
            }
            None => lines.push((s, 1)),
        }
    }
    lines.sort_by(|a, b| a.0.metres.total_cmp(&b.0.metres));
    lines
        .iter()
        .take(5)
        .map(|(s, n)| {
            let side = location(s.x / w as f32, s.y / h as f32);
            let more = if *n > 1 {
                format!(" (the nearest of {n})")
            } else {
                String::new()
            };
            format!(
                "{}, {side}, {:.0} m from the camera{more}",
                s.what, s.metres
            )
        })
        .collect()
}
