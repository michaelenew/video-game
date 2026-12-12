//! **What grows and lies on the Underfall's ground, drawn**
//! (`sim::underfall::growth`): trees, bushes, reed clumps and sedge tussocks,
//! stones, branches and fallen trunks, each built from its table entry -- its
//! place, its footprint, its height, its yaw and its variant -- so the drawing
//! is the table, and what collides (a trunk, a boulder, a big log) is where it
//! is drawn.
//!
//! **Plain low-poly forms**, flat-shaded in the Underfall's own palette, each
//! a handful of facets: a lumpy mass for a crown or a bush, a cone's tiers
//! for a conifer, a few stalks for a reed clump. They are the *big things*;
//! the blades, the grass and the leaves among them are the Look lead's
//! (`sim::underfall::growth`'s fields). Built a chunk at a time into one
//! mesh (`crate::growth`), so a thousand of them is a few draws.

use bevy::prelude::*;
use look::Palette;
use sim::underfall::growth::{Kind, Plant};

use super::Kit;
use crate::shapes::hash01;

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    look::tint::mix(a, b, t.clamp(0.0, 1.0))
}

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// A lumpy mass: three rings of `sides` round a squashed sphere of radii `r`,
/// each vertex out or in by a fifth or so, the faces lighter as they face up.
fn blob(kit: &mut Kit, c: Vec3, r: Vec3, seed: u32, sides: usize, col: [f32; 3], lit: [f32; 3]) {
    let tau = std::f32::consts::TAU;
    let ts = [-0.62f32, 0.05, 0.64];
    let ring = |b: usize, k: usize| -> Vec3 {
        let t = ts[b];
        let a = (k % sides) as f32 / sides as f32 * tau + 0.37 * b as f32;
        let lump = 0.74 + 0.5 * hash01(seed, (k % sides) as u32 * 3 + b as u32, 1);
        let s = (1.0 - t * t).sqrt() * lump;
        c + Vec3::new(
            a.cos() * r.x * s,
            t * r.y * (0.8 + 0.3 * lump),
            a.sin() * r.z * s,
        )
    };
    let apex = c + Vec3::Y * r.y * (0.88 + 0.3 * hash01(seed, 90, 2));
    let foot = c - Vec3::Y * r.y * 0.78;
    let shade = |k: u32, h: f32| {
        let m = 0.86 + 0.28 * hash01(seed, k, 3);
        scale(mix(col, lit, h), m)
    };
    for b in 0..2 {
        for k in 0..sides {
            let (a0, a1, b0, b1) = (
                ring(b, k),
                ring(b, k + 1),
                ring(b + 1, k),
                ring(b + 1, k + 1),
            );
            let mid = (a0 + a1 + b0 + b1) * 0.25;
            kit.poly(
                &[a0, a1, b1, b0],
                mid - c,
                shade((k * 2 + b) as u32, 0.25 + 0.5 * b as f32),
            );
        }
    }
    for k in 0..sides {
        let (a0, a1) = (ring(2, k), ring(2, k + 1));
        kit.poly(
            &[a0, a1, apex],
            (a0 + a1 + apex) / 3.0 - c,
            shade(40 + k as u32, 1.0),
        );
        let (d0, d1) = (ring(0, k), ring(0, k + 1));
        kit.poly(&[d1, d0, foot], Vec3::NEG_Y, scale(col, 0.55));
    }
}

/// A cone: `sides` facets from `apex` to a lumpy ring round `at`.
fn cone(kit: &mut Kit, apex: Vec3, at: Vec3, radius: f32, seed: u32, sides: usize, col: [f32; 3]) {
    let tau = std::f32::consts::TAU;
    let ring = |k: usize| {
        let a = (k % sides) as f32 / sides as f32 * tau;
        let l = 0.8 + 0.4 * hash01(seed, (k % sides) as u32, 5);
        at + Vec3::new(a.cos(), 0.0, a.sin()) * radius * l
    };
    for k in 0..sides {
        let (a, b) = (ring(k), ring(k + 1));
        let m = 0.84 + 0.3 * hash01(seed, k as u32, 6);
        kit.poly(&[a, b, apex], (a + b) * 0.5 - at, scale(col, m));
        kit.poly(&[b, a, at], Vec3::NEG_Y, scale(col, 0.5));
    }
}

fn plant_at(p: &Plant, o: Vec3) -> Vec3 {
    Vec3::new(p.x as f32 / 100.0, p.y as f32 / 100.0, p.z as f32 / 100.0) - o
}

fn seed_of(p: &Plant) -> u32 {
    (p.x.wrapping_mul(73856093) ^ p.z.wrapping_mul(19349663)) as u32
}

/// **A tree** at its entry's place: a trunk that flares at the foot and leans
/// a little, and a crown by its habit -- `variant` 0 broadleaf, 1 conifer,
/// 2 old and gnarled, 3 willow.
pub fn tree(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let base = plant_at(p, o);
    let (h, r) = (p.h as f32 / 100.0, p.r as f32 / 100.0);
    let seed = seed_of(p);
    let t = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let way = Vec3::new(t.cos(), 0.0, t.sin());
    let lean = way * h * (0.02 + 0.06 * hash01(seed, 1, 1));
    let pine = p.variant == 1;
    let bark = scale(pal.bark(), 0.8 + 0.4 * hash01(seed, 2, 1));
    // Each tree its own green: darker or yellower, a little, by its place.
    let leaf = scale(
        mix(
            pal.foliage(pine),
            [0.34, 0.42, 0.16],
            0.45 * hash01(seed, 5, 1),
        ),
        0.72 + 0.26 * hash01(seed, 6, 1),
    );
    let moss = pal.moss();
    let bole = match p.variant {
        1 => h * 0.9,
        2 => h * 0.42,
        3 => h * 0.4,
        _ => h * 0.46,
    };
    // The trunk, in three lengths, the lean growing as it rises: a flare at
    // the foot, a bend a third of the way up.
    let at = |f: f32| base + Vec3::Y * bole * f + lean * f * f + way * h * 0.03 * (f * 3.1).sin();
    let radii = [
        r * 1.45,
        r * 1.0,
        r * 0.78,
        if pine { r * 0.12 } else { r * 0.55 },
    ];
    for k in 0..3 {
        let (f0, f1) = (k as f32 / 3.0, (k + 1) as f32 / 3.0);
        let a = if k == 0 {
            at(0.0) - Vec3::Y * 0.3
        } else {
            at(f0)
        };
        kit.tube(
            a,
            at(f1),
            radii[k],
            radii[k + 1],
            6,
            bark,
            (k == 2).then_some(bark),
        );
    }
    let top = at(1.0);
    match p.variant {
        1 => {
            // Tiers of a conifer: the lowest the widest, each skirt drooping.
            let tiers = 5 + (h as usize / 9).min(3);
            for k in 0..tiers {
                let f = k as f32 / tiers as f32;
                let y0 = base.y + h * (0.17 + 0.72 * f);
                let rad = h * (0.2 - 0.17 * f) * (0.85 + 0.3 * hash01(seed, k as u32, 7));
                let c = Vec3::new(top.x * 0.0 + at(f).x, y0, at(f).z);
                let apex = c + Vec3::Y * h * 0.26 * (1.0 - 0.3 * f);
                let col = mix(leaf, moss, 0.12 * hash01(seed, k as u32, 8));
                cone(
                    kit,
                    apex,
                    c,
                    rad,
                    seed ^ k as u32,
                    7,
                    scale(col, 0.9 + 0.2 * f),
                );
            }
        }
        2 => {
            // Old and gnarled: a crown low and flat, leaning over its trunk.
            let c = top + way * h * 0.12 + Vec3::Y * h * 0.1;
            for k in 0..4u32 {
                let a = k as f32 * 1.7 + hash01(seed, k, 9) * 2.0;
                let off = Vec3::new(a.cos(), 0.0, a.sin()) * h * (0.16 + 0.1 * hash01(seed, k, 10));
                let rr = h * (0.2 + 0.08 * hash01(seed, k, 11));
                let col = mix(leaf, [0.55, 0.5, 0.2], 0.2 + 0.25 * hash01(seed, k, 12));
                blob(
                    kit,
                    c + off,
                    Vec3::new(rr, rr * 0.5, rr),
                    seed + k,
                    7,
                    col,
                    mix(col, [1.0, 0.95, 0.6], 0.3),
                );
            }
        }
        3 => {
            // A willow: a dome that hangs, its fringe near the ground.
            let c = top + Vec3::Y * h * 0.1;
            for k in 0..5u32 {
                let a = k as f32 * 1.26 + hash01(seed, k, 9);
                let off = Vec3::new(a.cos(), 0.0, a.sin()) * h * 0.2;
                let col = mix(leaf, [0.62, 0.7, 0.35], 0.35 + 0.3 * hash01(seed, k, 12));
                let rr = h * (0.2 + 0.06 * hash01(seed, k, 11));
                blob(
                    kit,
                    c + off - Vec3::Y * h * 0.14,
                    Vec3::new(rr, rr * 1.25, rr),
                    seed + k,
                    7,
                    col,
                    mix(col, [1.0, 1.0, 0.7], 0.25),
                );
            }
            blob(
                kit,
                c + Vec3::Y * h * 0.08,
                Vec3::new(h * 0.24, h * 0.14, h * 0.24),
                seed,
                8,
                leaf,
                mix(leaf, [1.0, 1.0, 0.7], 0.25),
            );
        }
        _ => {
            // A broadleaf: a heart and clumps round it, the lower ones out.
            let rr = h * (0.27 + 0.05 * hash01(seed, 3, 1));
            let c = top + Vec3::Y * rr * 0.55;
            let fresh = mix(leaf, [0.5, 0.75, 0.25], 0.18);
            blob(
                kit,
                c,
                Vec3::new(rr, rr * 0.8, rr),
                seed,
                8,
                mix(leaf, fresh, 0.5),
                mix(fresh, [1.0, 1.0, 0.7], 0.2),
            );
            let n = 4 + (seed % 3);
            for k in 0..n {
                let a = k as f32 / n as f32 * std::f32::consts::TAU + hash01(seed, k, 9);
                let off =
                    Vec3::new(a.cos(), 0.0, a.sin()) * rr * (0.55 + 0.25 * hash01(seed, k, 10));
                let r2 = rr * (0.5 + 0.2 * hash01(seed, k, 11));
                let col = mix(leaf, mix(leaf, moss, 0.5), hash01(seed, k, 13));
                blob(
                    kit,
                    c + off - Vec3::Y * rr * (0.15 + 0.35 * hash01(seed, k, 14)),
                    Vec3::new(r2, r2 * 0.8, r2),
                    seed ^ ((k + 1) * 97),
                    7,
                    col,
                    mix(col, [1.0, 1.0, 0.7], 0.2),
                );
            }
        }
    }
}

/// **A bush**: three to five lumpy masses, the middle the tallest.
pub fn bush(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let leaf = pal.foliage(false);
    let n = 3 + (seed % 3);
    for k in 0..n {
        let a = k as f32 * 2.3 + hash01(seed, k, 1) * 2.0;
        let d = if k == 0 {
            0.0
        } else {
            r * (0.35 + 0.3 * hash01(seed, k, 2))
        };
        let rr = r
            * (if k == 0 {
                0.62
            } else {
                0.4 + 0.18 * hash01(seed, k, 3)
            });
        let col = mix(leaf, pal.moss(), 0.25 + 0.45 * hash01(seed, k, 4));
        let col = mix(col, [0.45, 0.4, 0.15], 0.12 * hash01(seed, k, 5));
        let up = if k == 0 { 0.6 } else { 0.38 } * h;
        blob(
            kit,
            c + Vec3::new(a.cos() * d, up, a.sin() * d) - Vec3::Y * 0.05,
            Vec3::new(rr, h * (if k == 0 { 0.62 } else { 0.45 }), rr),
            seed + k * 13,
            6,
            col,
            mix(col, [1.0, 1.0, 0.65], 0.22),
        );
    }
}

/// A stalk: a thin three-sided spike from `a` bending to `b`.
fn stalk(kit: &mut Kit, a: Vec3, b: Vec3, w: f32, col: [f32; 3], tip: [f32; 3]) {
    let up = (b - a).normalize_or(Vec3::Y);
    let side = up.cross(Vec3::X).normalize_or(Vec3::Z) * w;
    let fore = up.cross(side).normalize_or(Vec3::X) * w;
    let ring = [
        a + side,
        a - side * 0.5 + fore * 0.87,
        a - side * 0.5 - fore * 0.87,
    ];
    for k in 0..3 {
        let (p, q) = (ring[k], ring[(k + 1) % 3]);
        kit.poly(
            &[p, q, b],
            (p + q) * 0.5 - a,
            if k == 0 { tip } else { col },
        );
    }
}

/// **A reed clump**: stalks leaning out of a ragged oval, long blades among
/// them, no two the same height. (The Look lead draws the blades proper.)
pub fn reeds(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let moss = pal.moss();
    let straw = mix(moss, [0.62, 0.55, 0.32], 0.5);
    let n = (7.0 + r * 6.0).min(18.0) as u32;
    for k in 0..n {
        let a = hash01(seed, k, 1) * std::f32::consts::TAU;
        let d = r * 0.85 * hash01(seed, k, 2).sqrt();
        let base = c + Vec3::new(a.cos() * d, -0.12, a.sin() * d);
        let hh = h * (0.55 + 0.45 * hash01(seed, k, 3));
        let lean = Vec3::new(a.cos(), 0.0, a.sin()) * hh * (0.05 + 0.2 * hash01(seed, k, 4));
        let col = mix(moss, straw, 0.15 + 0.55 * hash01(seed, k, 5));
        stalk(
            kit,
            base,
            base + Vec3::Y * hh + lean,
            0.06 + 0.04 * hash01(seed, k, 6),
            col,
            scale(col, 1.2),
        );
    }
}

/// **A sedge tussock**: a low fountain of blades.
pub fn sedge(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let moss = pal.moss();
    let n = 7 + seed % 4;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU + hash01(seed, k, 1);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let hh = h * (0.6 + 0.4 * hash01(seed, k, 2));
        let col = mix(moss, [0.7, 0.68, 0.3], 0.2 + 0.5 * hash01(seed, k, 3));
        let base = c + out * r * 0.25 * hash01(seed, k, 4);
        stalk(
            kit,
            base,
            base + out * hh * (0.45 + 0.4 * hash01(seed, k, 5)) + Vec3::Y * hh,
            0.05,
            col,
            scale(col, 1.25),
        );
    }
}

/// **A few loose stones**: one small lump.
pub fn scree(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    // Dull: the lip's pale rock, half crag, never brighter than 0.7 (lit
    // it was a white diamond on the bank, the brightest thing at a
    // fighter's feet).
    let stone = scale(
        mix(pal.lip_rock(), pal.crag(), 0.5 + 0.4 * hash01(seed, 1, 1)),
        0.55 + 0.25 * hash01(seed, 2, 1),
    );
    kit.nugget(
        c + Vec3::Y * h * 0.15,
        Vec3::new(r * 2.0, h * 1.6, r * (1.3 + 0.7 * hash01(seed, 3, 1))),
        seed,
        stone,
    );
}

/// **Branches on the ground**: a main limb and two or three sticks across it.
pub fn deadwood(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let wood = scale(
        mix(pal.bark(), [0.62, 0.58, 0.5], 0.35),
        0.85 + 0.3 * hash01(seed, 1, 1),
    );
    let t = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let n = 3 + seed % 2;
    for k in 0..n {
        let a = t + (k as f32 - 1.0) * 0.7 + hash01(seed, k, 2) * 0.5;
        let len = r
            * (if k == 0 {
                1.0
            } else {
                0.55 + 0.35 * hash01(seed, k, 3)
            });
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let off = Vec3::new(-d.z, 0.0, d.x) * (k as f32 - 1.0) * 0.22;
        let w = 0.03 + 0.02 * hash01(seed, k, 4) + h * 0.0;
        let a0 = c + off - d * len * 0.5 + Vec3::Y * (w + 0.04 * k as f32);
        let b0 = c + off + d * len * 0.5 + Vec3::Y * (w + 0.1 * hash01(seed, k, 5));
        kit.tube(a0, b0, w, w * 0.6, 4, wood, Some(scale(wood, 1.2)));
    }
}

/// **A fallen trunk** lying along `yaw` over `centre` (its middle, on the
/// ground): `len` long and `girth` across, grey and barkless, knots where limbs
/// were. Built in `kit` at `centre`.
pub fn log_at(
    kit: &mut Kit,
    centre: Vec3,
    yaw: f32,
    len: f32,
    girth: f32,
    seed: u32,
    pal: &Palette,
) {
    let d = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let side = Vec3::new(-d.z, 0.0, d.x);
    let wood = scale(
        mix(pal.bark(), [0.64, 0.6, 0.54], 0.45),
        0.85 + 0.3 * hash01(seed, 1, 1),
    );
    let r0 = girth * 0.5;
    let up = Vec3::Y * r0 * 0.78;
    // Three lengths with a slight bend and taper, thick at the root end.
    let pts = [
        centre - d * len * 0.5,
        centre - d * len * 0.17 + side * len * 0.015,
        centre + d * len * 0.17 - side * len * 0.02,
        centre + d * len * 0.5,
    ];
    let radii = [r0 * 1.1, r0 * 1.0, r0 * 0.88, r0 * 0.7];
    for k in 0..3 {
        kit.tube(
            pts[k] + up,
            pts[k + 1] + up,
            radii[k],
            radii[k + 1],
            8,
            wood,
            (k == 0 || k == 2).then_some(scale(wood, 0.78)),
        );
    }
    // The stubs of limbs.
    for k in 0..2u32 {
        let along = (hash01(seed, k, 2) - 0.5) * len * 0.7;
        let s = if k == 0 { 1.0 } else { -1.0 };
        let from = centre + d * along + up;
        let to = from
            + (side * s * 0.8 + Vec3::Y * 0.6).normalize() * r0 * (1.0 + 1.4 * hash01(seed, k, 3));
        kit.tube(
            from,
            to,
            r0 * 0.22,
            r0 * 0.14,
            4,
            scale(wood, 0.92),
            Some(scale(wood, 0.7)),
        );
    }
}

/// **A log as a mesh of its own**, in the box `size` (`len`, `girth` of the
/// box, `girth`): for the collision's solid (`Shape::Turned` wood), laid along
/// `+x` about its middle, to be turned.
pub fn log(size: Vec3, seed: u32, pal: &Palette) -> Mesh {
    let mut kit = Kit::new();
    let girth = size.z;
    // The box reaches a quarter of the girth under the ground.
    let ground = -size.y * 0.5 + girth * 0.25;
    log_at(
        &mut kit,
        Vec3::new(0.0, ground, 0.0),
        0.0,
        size.x,
        girth,
        seed,
        pal,
    );
    kit.build()
}

/// What each layer of a chunk is made of.
pub fn draw(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    match p.kind {
        Kind::Tree => tree(kit, o, p, pal),
        Kind::Bush => bush(kit, o, p, pal),
        Kind::Reed => reeds(kit, o, p, pal),
        Kind::Sedge => sedge(kit, o, p, pal),
        Kind::Scree => scree(kit, o, p, pal),
        Kind::Deadwood => deadwood(kit, o, p, pal),
        Kind::Log => {
            let t = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
            let c = plant_at(p, o);
            log_at(
                kit,
                c - Vec3::Y * (p.h as f32 / 200.0 * 0.78),
                t,
                p.r as f32 / 50.0,
                p.h as f32 / 100.0,
                seed_of(p),
                pal,
            );
        }
        Kind::Boulder => {}
    }
}

// -- far forms ---------------------------------------------------------------

/// **What is drawn of an entry when it is far off** (`crate::growth`): the
/// same plant in a fifth of the vertices. A tree is a thin trunk and two
/// lumps (or two cones, for a conifer), by its variant and its own seed, so
/// no two are the same shape and the crowns are ragged; a bush one lump; a
/// reed or sedge clump three stalks; a stick one stalk lying; a stone or a
/// log as it is (they are small). Colours are `look::cover`'s, never above 1.
pub fn draw_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    match p.kind {
        Kind::Tree => tree_far(kit, o, p, pal),
        Kind::Bush => bush_far(kit, o, p, pal),
        Kind::Reed => reeds_far(kit, o, p, pal),
        Kind::Sedge => sedge_far(kit, o, p, pal),
        Kind::Deadwood => deadwood_far(kit, o, p, pal),
        Kind::Scree | Kind::Log => draw(kit, o, p, pal),
        Kind::Boulder => {}
    }
}

fn tree_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let base = plant_at(p, o);
    let (h, r) = (p.h as f32 / 100.0, p.r as f32 / 100.0);
    let seed = seed_of(p);
    let pine = p.variant == 1;
    let bark = scale(pal.bark(), 0.8 + 0.4 * hash01(seed, 2, 1));
    let leaf = look::cover::tree_leaf(pal, pine, hash01(seed, 5, 1), hash01(seed, 6, 1));
    let bole = match p.variant {
        1 => h * 0.5,
        2 => h * 0.42,
        3 => h * 0.4,
        _ => h * 0.46,
    };
    let t = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let way = Vec3::new(t.cos(), 0.0, t.sin());
    let top = base + Vec3::Y * bole + way * h * 0.04 * hash01(seed, 1, 1);
    kit.tube(
        base - Vec3::Y * 0.3,
        top,
        r * 1.2,
        r * 0.6,
        4,
        bark,
        Some(bark),
    );
    let lit = look::cover::sunlit_leaf(leaf);
    match p.variant {
        1 => {
            // Two cones, the lower wide and the upper narrow, a little off.
            let skew = way * h * 0.03;
            let w0 = h * (0.2 * (0.85 + 0.3 * hash01(seed, 7, 1)));
            let c0 = base + Vec3::Y * h * 0.18;
            cone(
                kit,
                c0 + Vec3::Y * h * 0.5 + skew,
                c0,
                w0,
                seed,
                6,
                scale(leaf, 0.92),
            );
            let c1 = base + Vec3::Y * h * 0.5;
            cone(
                kit,
                c1 + Vec3::Y * h * 0.5 - skew,
                c1,
                w0 * 0.62,
                seed ^ 5,
                6,
                look::cover::lighter(leaf, 1.05),
            );
        }
        2 => {
            let c = top + way * h * 0.12 + Vec3::Y * h * 0.1;
            let rr = h * (0.26 + 0.06 * hash01(seed, 3, 1));
            blob(kit, c, Vec3::new(rr, rr * 0.5, rr), seed, 5, leaf, lit);
            let a = hash01(seed, 4, 1) * std::f32::consts::TAU;
            blob(
                kit,
                c + Vec3::new(a.cos(), 0.1, a.sin()) * rr * 0.9,
                Vec3::new(rr * 0.6, rr * 0.35, rr * 0.6),
                seed + 1,
                5,
                look::cover::gnarled_leaf(leaf),
                lit,
            );
        }
        3 => {
            let rr = h * (0.22 + 0.05 * hash01(seed, 3, 1));
            let c = top + Vec3::Y * h * 0.02;
            blob(
                kit,
                c,
                Vec3::new(rr, rr * 1.2, rr),
                seed,
                5,
                look::cover::willow_leaf(leaf),
                lit,
            );
        }
        _ => {
            let rr = h * (0.27 + 0.05 * hash01(seed, 3, 1));
            let c = top + Vec3::Y * rr * 0.55;
            blob(kit, c, Vec3::new(rr, rr * 0.8, rr), seed, 5, leaf, lit);
            let a = hash01(seed, 4, 1) * std::f32::consts::TAU;
            let r2 = rr * (0.55 + 0.2 * hash01(seed, 5, 1));
            blob(
                kit,
                c + Vec3::new(a.cos(), -0.25, a.sin()) * rr * 0.75,
                Vec3::new(r2, r2 * 0.8, r2),
                seed ^ 97,
                5,
                mix(leaf, pal.moss(), 0.4),
                lit,
            );
        }
    }
}

fn bush_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    let col = look::cover::bush_leaf(pal, hash01(seed, 0, 4), hash01(seed, 0, 5));
    blob(
        kit,
        c + Vec3::Y * h * 0.5,
        Vec3::new(r * 0.75, h * 0.55, r * 0.75),
        seed,
        5,
        col,
        look::cover::sunlit_leaf(col),
    );
}

fn reeds_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    for k in 0..3u32 {
        let a = hash01(seed, k, 1) * std::f32::consts::TAU;
        let d = r * 0.6 * hash01(seed, k, 2).sqrt();
        let base = c + Vec3::new(a.cos() * d, -0.12, a.sin() * d);
        let hh = h * (0.6 + 0.4 * hash01(seed, k, 3));
        let lean = Vec3::new(a.cos(), 0.0, a.sin()) * hh * 0.15;
        let col = look::cover::reed_stalk(pal, hash01(seed, k, 5));
        stalk(
            kit,
            base,
            base + Vec3::Y * hh + lean,
            0.16,
            col,
            look::cover::lighter(col, 1.2),
        );
    }
}

fn sedge_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let seed = seed_of(p);
    for k in 0..3u32 {
        let a = k as f32 / 3.0 * std::f32::consts::TAU + hash01(seed, k, 1);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let hh = h * (0.7 + 0.3 * hash01(seed, k, 2));
        let col = look::cover::sedge_blade(pal, hash01(seed, k, 3));
        let base = c + out * r * 0.2;
        stalk(
            kit,
            base,
            base + out * hh * 0.6 + Vec3::Y * hh,
            0.14,
            col,
            look::cover::lighter(col, 1.25),
        );
    }
}

/// A pile of sticks, far off: one stick, lying.
fn deadwood_far(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette) {
    let c = plant_at(p, o);
    let seed = seed_of(p);
    let a = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let len = (p.r as f32 / 100.0).max(0.4);
    let bark = scale(pal.bark(), 0.8 + 0.4 * hash01(seed, 2, 1));
    stalk(
        kit,
        c,
        c + Vec3::new(a.cos(), 0.12, a.sin()) * len,
        0.12,
        bark,
        bark,
    );
}
