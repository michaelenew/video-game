//! Wood above the lake. The outline is grown from the load-bearing
//! branches. A hand of fine growth belongs to the end of each finger,
//! so a clear band of sky can pass between adjacent shelves.
use super::*;
use crate::forms::bark;
use sim::underfall::bowl;

fn bearing(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

/// The sign of the bounce gain tags flexible foliage for the growth
/// vertex stage. Leave the top ring of hanging moss tied to the limb.
pub(super) fn wind(kit: &mut Kit, from: usize) {
    for c in &mut kit.c[from..] {
        c[3] = -c[3].abs();
    }
}

/// In the lee of a branch the moss hangs in irregular curtains. The
/// longest threads trail away to a few pale ends.
fn beard(kit: &mut Kit, t: &Tree, start: Vec3, along: Vec3, length: f32, seed: u32) {
    let moss = mix(t.pal.moss(), t.leaf, 0.35);
    for i in 0..7 {
        let y = length * (0.25 + 0.75 * t.hash(i, seed));
        let root = start + along * length * (i as f32 - 3.) * 0.055;
        let end = root - Vec3::Y * y + t.way * y * 0.1;
        let r = length * (0.025 + t.hash(seed, i) * 0.027);
        let first = kit.len();
        limb(
            kit,
            &[root, root.lerp(end, 0.55) + along * r, end],
            &[r, r * 0.82, r * 0.09],
            3,
            seed ^ i,
            true,
            &|p, _, k| scale(moss, 0.53 + 0.4 * (root.y - p.y) / y + k * 0.22),
        );
        wind(kit, first + 3);
    }
}

/// A low wind-shaped raft with a ragged rim. Let the outer clumps catch
/// the light, with the shared shadow under the shelf left intact.
fn spray(kit: &mut Kit, t: &Tree, c: Vec3, r: f32, seed: u32, high: f32, great: bool) {
    let first = kit.len();
    let leaf = mix(t.leaf, [0.54, 0.58, 0.19], high * 0.28);
    let depth = |p: Vec3| (1. - (p - c).length() / r).max(0.);
    let extent = Vec3::new(r, r * 0.44, r * 0.84);
    lump(
        kit,
        c,
        extent,
        seed,
        (3, 10),
        c,
        0.,
        0.72,
        &t.crown(leaf, depth),
    );
    let count = if great { 12 } else { 7 };
    for i in 0..count {
        let a = i as f32 * 2.4 + t.hash(seed, 72) * TAU;
        let d = bearing(a);
        let at = c
            + d * extent * (0.62 + 0.24 * t.hash(seed, i))
            + Vec3::Y * r * (t.hash(seed, i + 43) * 0.42 - 0.13);
        let size = r * (0.29 + 0.35 * t.hash(i, seed));
        let tone = scale(leaf, 0.77 + 0.39 * t.hash(i + 87, seed));
        let shape = Vec3::new(1., 0.56, 0.91) * size;
        lump(
            kit,
            at,
            shape,
            seed ^ i,
            (2, 7),
            c,
            0.3,
            0.75,
            &t.crown(tone, depth),
        );
        if great {
            for side in [-1., 1.] {
                let edge = at + bearing(a + side * 0.5) * shape * 0.83;
                lump(
                    kit,
                    edge,
                    shape * (0.34 + t.hash(seed, i + 5) * 0.21),
                    seed ^ (i + 87),
                    (1, 6),
                    at,
                    0.34,
                    1.,
                    &t.crown(tone, depth),
                );
            }
        }
    }
    wind(kit, first);
}

/// Sweep the ridges around the elbow, keeping a dark cut alongside each
/// plate. Carry the previous frame forward so the grain cannot flip on a
/// steep bend. The last cross section is buried in foliage.
fn elbow_wood(kit: &mut Kit, t: &Tree, path: &[Vec3], thick: f32, seed: u32) {
    const N: usize = 36;
    let radii = [1.14, 1.21, 0.82, 0.55, 0.29, 0.08];
    let mut along = Vec3::Y;
    let mut prev = [0; N];
    for (i, &p) in path.iter().enumerate() {
        let last = path[i.saturating_sub(1)];
        let axis = (path[(i + 1).min(path.len() - 1)] - last).normalize();
        let side = axis.cross(along).normalize_or(Vec3::Z);
        along = side.cross(axis).normalize();
        let mut ring = [0; N];
        let base = look::growth::bark_at((p.y - t.base.y - 7.).clamp(2., 87.));
        for (k, v) in ring.iter_mut().enumerate() {
            let rib = (k / 3) as u32;
            let tone = t.hash(rib, seed);
            let angle = (k as f32
                + 1.11 * i as f32
                + tone * 0.78
                + t.hash(rib + i as u32 * 73, seed) * 0.42)
                * TAU
                / N as f32;
            let d = side * angle.cos() + along * angle.sin();
            let dark = k % 3 == 0;
            // Sweep the underside back into a collar where the weight meets
            // the shaft. The raised lip tapers away by the next joint.
            let collar = if i > 0 && i < 3 {
                1. + (-d.y).max(0.) * (2.6 - i as f32) * 0.53
            } else {
                1.
            };
            let r = collar
                * thick
                * radii[i]
                * (0.84 + 0.19 * tone + 0.14 * t.hash(i as u32 * 31 + rib, seed))
                * if dark { 0.91 } else { 1. };
            let bark = look::growth::bark_plate(
                base,
                0.54 * tone + 0.46 * t.hash(rib + 893 * i as u32, seed),
                t.hash(rib + 84, seed),
            );
            let paint = if dark {
                mix(bark, look::growth::bark_furrow(base), 0.49)
            } else {
                mix(
                    bark,
                    t.pal.moss(),
                    d.y.max(0.) * t.hash(rib + 31, seed) * 0.53,
                )
            };
            *v = kit.vert(p + d * r, d, paint, 1.);
        }
        if i > 0 {
            let mid = (last + p) * 0.5;
            for k in 0..N {
                let n = (k + 1) % N;
                kit.tri_about(prev[k], prev[n], ring[n], mid);
                kit.tri_about(prev[k], ring[n], ring[k], mid);
            }
        }
        prev = ring;
    }
}

/// An old tear. The slanting heartwood is visible through the broken
/// bark rim from the ground. Moss has taken hold under the splinters.
fn scar(kit: &mut Kit, t: &Tree, angle: f32, height: f32, r: f32) {
    let d = bearing(angle);
    let side = bearing(angle + TAU * 0.25);
    let root = t.base + Vec3::Y * height + d * (t.r * 0.37);
    let end = root + d * t.r * 0.7 + Vec3::Y * r;
    let bark = look::growth::bark_at(height);
    let mut prev = [0; 3];
    let centre = kit.vert(end - d * r * 0.28, d, scale(bark, 0.49), 1.);
    for i in 0..=14 {
        let a = i as f32 / 14. * TAU;
        let ray = side * a.cos() + Vec3::Y * a.sin();
        let k = t.hash(i % 14, 353);
        let tip = end + d * r * (k * k * 0.58 + ray.y * 0.29);
        let row = [
            kit.vert(root + ray * r * 1.48, ray, scale(bark, 0.62), 1.),
            kit.vert(tip + ray * r, ray, scale(bark, 0.53 + k * 0.49), 1.),
            kit.vert(tip + ray * r * 0.76, d, look::growth::BARK_HEART, 1.),
        ];
        if i > 0 {
            for j in 0..2 {
                kit.tri_about(prev[j], row[j], row[j + 1], root);
                kit.tri_about(prev[j], row[j + 1], prev[j + 1], root);
            }
            kit.tri_about(prev[2], row[2], centre, root);
        }
        prev = row;
    }
    beard(
        kit,
        t,
        end - Vec3::Y * r * 0.8 - d * r * 0.43,
        side,
        r * 2.,
        92,
    );
}

// Bearing at departure, departure height as a share of the solid,
// distance from the axis and height of the tip as shares of the tree.
// The first four leave the flutes. The two low arms overhang the walk.
const ARMS: [(usize, f32, f32, f32); 7] = [
    (0, 0.71, 0.42, 0.56),
    (1, 0.88, 0.30, 0.78),
    (2, 0.75, 0.47, 0.66),
    (3, 0.91, 0.36, 0.81),
    (1, 0.39, 0.35, 0.31),
    (2, 0.51, 0.27, 0.37),
    (3, 1.0, 0.09, 0.94),
];

pub(super) fn old_growth(kit: &mut Kit, t: &Tree, variant: u8) {
    let great = variant == 4;
    let (fork, turn) = if great {
        ((bowl::FORK - bowl::SHOULDER) as f32 / 100., 0.)
    } else {
        (
            bowl::LEADERS[variant as usize - 5].3 as f32 / 100.,
            t.hash(4, 2) * TAU,
        )
    };
    let shaft = bark::shoulder(
        kit,
        t.base,
        t.r,
        fork,
        turn,
        0.94 * t.h,
        t.seed,
        t.pal.moss(),
    );
    let wood = |p: Vec3, up: f32, k: f32| {
        let base = look::growth::bark_at((p.y - t.base.y - 7.).clamp(2., 94.));
        look::cover::bark_at(t.pal, base, up, 0., k)
    };
    if great {
        scar(kit, t, -0.66, 30., 4.8);
        scar(kit, t, 2.19, 46., 6.7);
    } else {
        scar(kit, t, turn, 23., t.r * 0.23);
    }
    for (j, &(flute, f, span, top)) in ARMS.iter().enumerate() {
        let low = j == 4 || j == 5;
        if !great && (low || (j < 4 && t.hash(j as u32, 801) < 0.24)) {
            continue;
        }
        let i = j as u32;
        let f = f.max(23. / fork);
        let a = bark::elbow(flute, turn, f) + if low { 0.34 } else { 0. };
        let out = bearing(a);
        let side = bearing(a + TAU * 0.25);
        let start = shaft.axis(fork * f);
        let high =
            (top + if great || j == 6 {
                0.
            } else {
                0.22 * (t.hash(i, 39) - 0.51)
            }) * t.h
                - fork * f;
        let reach = span
            * t.h
            * if great {
                1.
            } else {
                0.54 + t.hash(i, 54) * 0.73
            };
        let thick = t.r
            * if low {
                0.19
            } else if j == 6 {
                0.46
            } else {
                0.31
            };
        let bow = (t.hash(i, 17) - 0.5) * reach * 0.93;
        let drift = if great {
            Vec3::ZERO
        } else {
            t.way * t.h * (0.22 * t.hash(5, 69) - 0.11)
        };
        let at = |x: f32, y: f32, b: f32| {
            start + drift * y + out * (reach * x) + Vec3::Y * (high * y) + side * (bow * b)
        };
        let arm = if j == 6 {
            [0., 0.17, 0.28, 0.49, 0.73, 1.].map(|u| shaft.axis(fork + u * high))
        } else {
            [
                start,
                at(0.25, 0.19, -0.21),
                at(0.51, 0.36 + 0.14 * t.hash(i, 730), 0.24),
                at(0.67, 0.49, 0.63),
                at(0.83, 0.8, 0.74),
                at(1., 1., 0.61),
            ]
        };
        if j != 6 {
            elbow_wood(kit, t, &arm, thick, i + 32);
        }
        let spread = t.h * if low { 0.056 } else { 0.116 };
        let fingers = if great && !low { 6 } else { 4 };
        for k in 0..fingers {
            let id = 100 * (i + 1) + k;
            let u = (k % 3) as usize + 2;
            let joint = arm[u].lerp(arm[u + 1], t.hash(id, 37) * 0.46);
            let dir = bearing(a + 2.4 * k as f32);
            let end = arm[5]
                + (dir * (0.72 + t.hash(id, 54)) + Vec3::Y * (t.hash(id, 4) - 0.51)) * spread;
            let heel = joint.lerp(end, 0.31) + dir * spread * (0.24 + 0.34 * t.hash(id, 49));
            let wrist = joint.lerp(end, 0.59) + side * spread * (t.hash(id, 731) - 0.54) * 0.45;
            let knuckle = joint.lerp(end, 0.84) - Vec3::Y * spread * 0.16;
            limb(
                kit,
                &[joint, heel, wrist, knuckle, end],
                &[0.33, 0.24, 0.17, 0.11, 0.035].map(|r| r * thick),
                6,
                t.seed ^ id,
                true,
                &wood,
            );
            if k % 2 == 0 {
                let tuft = wrist + dir * spread * 0.57 + Vec3::Y * spread * 0.12;
                limb(
                    kit,
                    &[wrist, tuft],
                    &[thick * 0.13, thick * 0.041],
                    5,
                    id,
                    false,
                    &wood,
                );
                spray(kit, t, tuft, spread * 0.39, id + 296, top * 0.64, false);
            }
            spray(
                kit,
                t,
                end,
                spread * (0.68 + 0.45 * t.hash(id, 32)),
                id,
                top,
                great,
            );
            if k == 0 || (great && k % 2 == 0) {
                beard(
                    kit,
                    t,
                    knuckle,
                    (end - joint).normalize(),
                    spread * 0.83,
                    id,
                );
            }
        }
        spray(kit, t, arm[5], spread, i, top, great);
    }
}

/// An exposed grove. Keep both the fork and all five fingertips in the
/// far mesh. At speed the eye follows their outline against the sky.
pub(super) fn grove(kit: &mut Kit, t: &Tree, old: bool) {
    let (h, r) = (t.h, t.r);
    let up = Vec3::Y;
    let a = t.way.z.atan2(t.way.x);
    let height = h * if old {
        0.35
    } else {
        0.34 + 0.14 * t.hash(1, 3)
    };
    let paint = |p: Vec3, sky: f32, k: f32| {
        let y = p.y - t.base.y;
        let base = mix(t.bark, look::growth::bark_at(y.max(2.)), 0.54);
        look::cover::bark_at(t.pal, base, sky, (1. - y / (3. * r)).clamp(0., 1.), k)
    };
    let foot = t.base - up * 0.55;
    let knee = t.base + up * (height * 0.39);
    let fork = t.base + up * height + t.way * 0.055;
    if t.near {
        limb(
            kit,
            &[foot, t.base + up * 0.28, knee, fork],
            &[r + 0.07, r + 0.05, r * 0.91, r * 0.83],
            8,
            t.seed,
            true,
            &paint,
        );
        for j in 0..4 {
            let d = bearing(a + j as f32 * 1.57 + t.hash(j, 8) * 0.6);
            let heel = t.base + d * (r + 0.03);
            limb(
                kit,
                &[knee + d * r * 0.57, heel + up * 0.31, heel - up * 0.29],
                &[0.26 * r, 0.11, 0.11],
                4,
                t.seed ^ j,
                false,
                &paint,
            );
        }
    } else {
        limb(
            kit,
            &[foot, knee, fork],
            &[r + 0.06, r, r * 0.85],
            4,
            t.seed,
            false,
            &paint,
        );
    }
    let lean = t.way
        * h
        * if old {
            0.19
        } else {
            0.025 + t.hash(2, 3) * 0.08
        };
    let wide = if old {
        0.37
    } else {
        0.21 + t.hash(3, 3) * 0.11
    };
    let heart = t.base + up * h * 0.68 + lean;
    for i in 0..5 {
        let d = bearing(a + i as f32 * 2.41 + t.hash(i, 7) * 0.95);
        let y = if old {
            0.46 + 0.069 * i as f32
        } else {
            0.49 + 0.097 * i as f32
        };
        let reach = if i == 4 {
            0.22
        } else {
            0.73 + 0.32 * t.hash(i, 17)
        };
        let tip = t.base + up * h * y + lean + d * h * wide * reach;
        let start = fork
            - up * (height - 2.18).max(0.) * (1. - i as f32 / 4.) * (0.4 + 0.41 * t.hash(i, 81));
        let crook = start.lerp(tip, 0.37 + t.hash(i, 62) * 0.27) + d * h * 0.043
            - up * h * (0.025 + 0.096 * t.hash(i, 16));
        let seed = t.seed ^ (i * 71);
        if t.near && i < 2 {
            let peel = start.lerp(crook, 0.64);
            let end = peel + (bearing(a + 1.93 * i as f32) + up * 0.62) * 2.7 * r;
            limb(
                kit,
                &[peel, peel.lerp(end, 0.54) - up * r * 0.23, end],
                &[r * 0.31, r * 0.22, r * 0.09],
                5,
                seed,
                true,
                &paint,
            );
        }
        limb(
            kit,
            &[start, crook, tip],
            &[r * 0.64, r * 0.4, r * 0.09],
            if t.near { 6 } else { 3 },
            seed,
            false,
            &paint,
        );
        let leaf = t.leaf_tone(i, [0.63, 0.51, 0.19], if old { 0.81 } else { 0.37 });
        let depth = |p: Vec3| (1. - (p - heart).length() / (0.43 * h)).max(0.);
        let size = h * (0.17 + t.hash(i, 15) * 0.06);
        let shape = Vec3::new(1., if old { 0.54 } else { 0.79 }, 0.92) * size;
        let first = kit.len();
        lump(
            kit,
            tip,
            shape * if t.near { 1. } else { 1.19 },
            seed,
            if t.near { (3, 8) } else { (2, 7) },
            heart,
            0.23,
            0.71,
            &t.crown(leaf, depth),
        );
        wind(kit, first);
        if t.near {
            for k in 0..4 {
                let id = i * 7 + k;
                let dir = bearing(a + k as f32 * 1.57 + t.hash(id, 25));
                let at = tip + shape * (dir * 0.84 + up * (t.hash(id, 82) * 1.4 - 0.65));
                let tone = scale(leaf, 0.86 + t.hash(id, 42) * 0.31);
                let first = kit.len();
                lump(
                    kit,
                    at,
                    shape * (0.44 + t.hash(id, 29) * 0.29),
                    seed ^ k,
                    (2, 7),
                    tip,
                    0.28,
                    0.68,
                    &t.crown(tone, depth),
                );
                wind(kit, first);
                if k < 2 {
                    limb(
                        kit,
                        &[crook, crook.lerp(at, 0.62) - up * 0.12, at],
                        &[r * 0.35, r * 0.16, r * 0.06],
                        4,
                        seed ^ k,
                        false,
                        &paint,
                    );
                }
            }
        }
    }
}
