//! **What was left on the Underfall's dry bank, drawn** (`sim::underfall::signs`
//! and `sim::underfall::layout::carcass`): the sign a player who arrives after
//! the take reads before the herd is seen near.
//!
//! The simulation holds a table (a print, a feather, a patch, and where each
//! is) and a bleached carcass as boxes. It does not draw them and nothing in
//! it reads this file; **everything here is look, and a function of that
//! table and the land and nothing else** -- no clock, no snapshot, so a
//! rollback has nothing to restore.
//!
//! - **Trodden earth**: the line from the foot of the way down to the water
//!   is not a row of marks but a path walked: bare soil where the turf is
//!   scuffed through, in ragged blots that thin out toward each end. It is
//!   what reads at thirty metres.
//! - **A print** ([`print`]): a three-toed foot, a pad and three toes with a
//!   claw to each and a small one behind, pressed into the mud: a dark
//!   hollow inside a lighter heave of crumbled earth, with clods thrown
//!   behind. No two alike.
//! - **A drag** ([`drag`]): a furrow with a spoil bank each side, broken here
//!   and there where it rode over a root, wandering off the prints' own line
//!   -- what is left where something heavy was hauled up from the water.
//! - **Down** ([`down`]): pale feathers, each a curved quill with barbs of
//!   unequal length, curling up off the ground, in drifts where something
//!   was plucked and strays along the way.
//! - **The patch** ([`patch`]): turf lain flat and dried pale, ragged edged,
//!   with the blades that were pushed out of it lying away from the middle.
//! - **The carcass** ([`spine`], [`rib`], and the skull and shafts in
//!   [`bones`]): a wader's old kill, bleached. The simulation's boxes are its
//!   collision; the bones are drawn inside them.
//!
//! Nothing is a straight line, a disc or a box: every outline is a smooth
//! radius with its own harmonics, every drift and furrow is cut from the
//! table's numbers by the same hash, and **nothing is drawn where water
//! stands** -- a mark under the shallows is not a mark a player can read, and
//! a dark quad floating on the water's face (what this replaced) read as a
//! hole in the lake. Judged lit, from the fight camera and on foot, at 30, 15
//! and 5 metres (`docs/world/creatures/signs-reel/`).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use look::Palette;
use sim::underfall::signs::{FROM, Kind, SIGNS, TO};
use sim::valley::land::Land;

use super::Kit;
use crate::shapes::hash01;

/// How far over the ground the lowest mark lies: the drawn land is a coarser
/// surface than the simulation's, and a mark under it is no mark.
const LIFT: f32 = 0.10;

/// The ground the marks lie on: its height anywhere, whether water stands
/// there, and the offset the mesh is built about.
struct Bank<'a> {
    land: &'a Land,
    centre: Vec3,
}

impl Bank<'_> {
    /// Ground height at a point, and whether it is under water.
    fn at(&self, x: f32, z: f32) -> (f32, bool) {
        let m = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
        let s = self.land.sample(m(x), m(z));
        let ground = s.height.to_f32_for_render();
        let wet = s
            .water
            .is_some_and(|w| w.to_f32_for_render() > ground + 0.02);
        (ground, wet)
    }

    /// A point `lift` over the ground, in the mesh's own coordinates -- or
    /// nothing, if there is water on it.
    fn pt(&self, x: f32, z: f32, lift: f32) -> Option<Vec3> {
        let (g, wet) = self.at(x, z);
        (!wet).then(|| Vec3::new(x, g + lift, z) - self.centre)
    }

    /// The outline of a shape round `(x, z)`, `radius(angle)` out at each of
    /// `n` bearings; a bearing that comes to water is pulled in until it is
    /// dry, so a mark at the waterline has a shore and not a gap. Centre
    /// first (a fan). Nothing if the centre is wet.
    fn ring(
        &self,
        (x, z): (f32, f32),
        n: usize,
        radius: &dyn Fn(f32) -> f32,
        lift: f32,
    ) -> Option<Vec<Vec3>> {
        let mut pts = Vec::with_capacity(n + 2);
        pts.push(self.pt(x, z, lift + 0.01)?);
        for k in 0..=n {
            let a = TAU * (k % n) as f32 / n as f32;
            let r = radius(a);
            let mut at = None;
            for shrink in [1.0, 0.7, 0.45, 0.2] {
                if let Some(p) = self.pt(x + a.cos() * r * shrink, z + a.sin() * r * shrink, lift) {
                    at = Some(p);
                    break;
                }
            }
            pts.push(at?);
        }
        Some(pts)
    }
}

/// A polygon lit as ground: it faces up whatever the slope under it.
fn flat(kit: &mut Kit, pts: &[Vec3], rgb: [f32; 3]) {
    kit.poly_lit(pts, Vec3::Y, Vec3::Y, rgb);
}

/// A colour a little off its own, by `k` in 0..1 and `by`.
fn off(rgb: [f32; 3], k: f32, by: f32) -> [f32; 3] {
    let m = 1.0 + by * (k - 0.5) * 2.0;
    [
        (rgb[0] * m).min(1.0),
        (rgb[1] * m).min(1.0),
        (rgb[2] * m).min(1.0),
    ]
}

/// A colour for `Kit::nugget`, which lights its upper faces eight per cent
/// brighter than the one it is given: held down by as much, so a pale bone
/// still comes out at or below one.
fn for_nugget(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(|v| (v / 1.08).min(1.0))
}

/// A smooth irregular radius: `base` metres, a few harmonics of `amount`
/// each with a phase and weight from `seed`. Never below a quarter of base.
fn ragged(seed: u32, base: f32, amount: f32) -> impl Fn(f32) -> f32 {
    let phase = [1u32, 2, 3, 4].map(|k| hash01(seed, k, 9) * TAU);
    let weight = [5u32, 6, 7, 8].map(|k| 0.5 + hash01(seed, k, 9));
    move |t: f32| {
        let wave = 0.45 * weight[0] * (t + phase[0]).cos()
            + 0.30 * weight[1] * (2.0 * t + phase[1]).cos()
            + 0.20 * weight[2] * (3.0 * t + phase[2]).cos()
            + 0.12 * weight[3] * (5.0 * t + phase[3]).cos();
        base * (1.0 + amount * wave).max(0.25)
    }
}

/// One ragged blot of colour on the ground.
fn blot(
    kit: &mut Kit,
    bank: &Bank,
    at: (f32, f32),
    radius: f32,
    seed: u32,
    lift: f32,
    rgb: [f32; 3],
) {
    // One fan, shaded outward from the middle: lighter and drier where it
    // is worn through, darker and damp at the margin, each corner a little
    // off its neighbours so the earth is mottled, not tiled. A gradient and
    // not stacked polygons, which read as flagstones.
    let r = ragged(seed, radius, 0.5);
    if let Some(pts) = bank.ring(at, 12, &r, lift) {
        let shade: Vec<[f32; 3]> = pts
            .iter()
            .enumerate()
            .map(|(k, _)| {
                if k == 0 {
                    off(rgb, 0.85, 0.2)
                } else {
                    off(rgb, 0.1 + 0.35 * hash01(seed, k as u32, 17), 0.4)
                }
            })
            .collect();
        kit.smooth_poly(&pts, &vec![Vec3::Y; pts.len()], &shade);
    }
}

/// A ragged long blot: `a` along `yaw`, `b` across.
#[allow(clippy::too_many_arguments)]
fn streak(
    kit: &mut Kit,
    bank: &Bank,
    at: (f32, f32),
    yaw: f32,
    (a, b): (f32, f32),
    seed: u32,
    lift: f32,
    rgb: [f32; 3],
) {
    let jag = ragged(seed, 1.0, 0.22);
    let r = move |t: f32| {
        // The ellipse in polar form, about its own axes.
        let local = t - yaw;
        let e = (a * b) / ((b * local.cos()).powi(2) + (a * local.sin()).powi(2)).sqrt();
        e * jag(t)
    };
    if let Some(pts) = bank.ring(at, 12, &r, lift) {
        flat(kit, &pts, rgb);
    }
}

/// The direction of the walked line, and the unit across it.
fn line() -> ((f32, f32), (f32, f32), f32) {
    let (dx, dz) = ((TO.0 - FROM.0) as f32, (TO.1 - FROM.1) as f32);
    let len = (dx * dx + dz * dz).sqrt();
    ((dx / len, dz / len), (-dz / len, dx / len), len)
}

/// The point `t` of the way along the walked line, `side` metres off it.
fn along(t: f32, side: f32) -> (f32, f32) {
    let (d, n, len) = line();
    (
        FROM.0 as f32 + d.0 * len * t + n.0 * side,
        FROM.1 as f32 + d.1 * len * t + n.1 * side,
    )
}

/// **The worn ground**: one continuous ragged band along the walked line,
/// not a row of marks. Cross-sections every half metre, six lanes across,
/// every corner coloured from the bank's own turf at the margin to a little
/// bare soil in the middle, so it has no edge to see: it fades over a span.
/// Its width and its depth of wear vary along its length, its margin is torn
/// (corners pushed in and out),
/// and the ends thin to nothing. The prints and the drag carry the hard
/// marks; this only says the ground was crossed.
fn trodden(kit: &mut Kit, bank: &Bank, p: &Palette) {
    let (_, _, len) = line();
    let rows = (len / 0.5) as u32;
    const LANES: u32 = 7;
    // The line's own sway, the same as the drag's idea of wandering.
    let centre = |t: f32| along(t, 0.9 * (t * 9.3 + 1.1).sin() + 0.5 * (t * 23.0).sin());
    // One corner: where it lies, and how worn it is there (0 turf, 1 worn).
    let corner = |i: u32, j: u32| -> Option<(Vec3, [f32; 3])> {
        let t = (i as f32 / rows as f32).clamp(0.0, 1.0);
        let (cx, cz) = centre(t);
        let (nx, nz) = {
            let (ax, az) = centre((t - 0.01).max(0.0));
            let (bx, bz) = centre((t + 0.01).min(1.0));
            let (dx, dz) = (bx - ax, bz - az);
            let l = (dx * dx + dz * dz).sqrt().max(1e-4);
            (-dz / l, dx / l)
        };
        let ends = (t * (1.0 - t) * 4.0).clamp(0.0, 1.0).powf(0.8);
        // Wide and narrow reaches, and a ragged margin.
        let width =
            (0.7 + 1.0 * (0.5 + 0.5 * (t * 6.3 + 0.4).sin()) + 0.45 * (t * 17.0).sin().abs())
                * (0.25 + 0.75 * ends);
        let u = (j as f32 / (LANES - 1) as f32) * 2.0 - 1.0;
        let tear = 1.0 + 0.35 * (hash01(31, i, j) - 0.5) * u.abs() * 2.0;
        let sideways = u * width * tear + (hash01(31, i, 99) - 0.5) * 0.12;
        let at = (cx + nx * sideways, cz + nz * sideways);
        let v = bank.pt(at.0, at.1, LIFT - 0.06)?;
        // Wear: deepest down the middle, patchy along it, gentle overall.
        let patchy = 0.55 + 0.45 * (t * 31.0 + hash01(31, i / 3, 7) * 6.0).sin();
        let wear = (1.0 - u.abs()).powf(1.3) * ends * (0.45 + 0.55 * patchy);
        let c = p.bank_worn(0.5 * wear);
        Some((v, c))
    };
    for i in 0..rows {
        for j in 0..LANES - 1 {
            let q = [
                corner(i, j),
                corner(i, j + 1),
                corner(i + 1, j + 1),
                corner(i + 1, j),
            ];
            let (Some(a), Some(b), Some(c), Some(d)) = (q[0], q[1], q[2], q[3]) else {
                continue;
            };
            kit.smooth_poly(&[a.0, b.0, c.0, d.0], &[Vec3::Y; 4], &[a.1, b.1, c.1, d.1]);
        }
    }
}

/// **A three-toed print** at `(x, z)`, walking toward `yaw`, `long` metres
/// from heel to claw tips.
fn print(
    kit: &mut Kit,
    bank: &Bank,
    p: &Palette,
    (x, z): (f32, f32),
    yaw: f32,
    long: f32,
    seed: u32,
) {
    let (fz, fx) = yaw.sin_cos();
    let jitter = |k: u32| (hash01(seed, k, 21) - 0.5) * 0.2;
    // Three toes spread about forward, the middle one longest, and a small
    // one behind.
    let toes = [
        (-0.60 + jitter(1), 0.92 + 0.15 * hash01(seed, 4, 21)),
        (0.02 + jitter(2), 1.12 + 0.12 * hash01(seed, 5, 21)),
        (0.62 + jitter(3), 0.94 + 0.15 * hash01(seed, 6, 21)),
    ];
    let pad = 0.27 * long;
    let reach = |t: f32| {
        let mut r = pad;
        for (angle, size) in toes {
            let mut d = (t - angle).abs();
            d = d.min(TAU - d);
            // A toe is a lobe with a claw: broad at the pad, a point at the
            // end.
            r += 0.62
                * long
                * size
                * (-(d / 0.19).powi(2)).exp()
                * (1.0 - 0.25 * (d / 0.3).min(1.0));
        }
        let mut back = (t - PI).abs();
        back = back.min(TAU - back);
        r + 0.13 * long * (-(back / 0.3).powi(2)).exp()
    };
    // Measured from the pad's middle, a little behind the print's own mark.
    let centre = (x - fx * 0.12 * long, z - fz * 0.12 * long);
    let world = |scale: f32, wide: f32| {
        move |a: f32| {
            // `a` is a world bearing; the print's own is from `yaw`.
            let local = (a - yaw).rem_euclid(TAU);
            let local = if local > PI { local - TAU } else { local };
            reach(local) * scale + wide
        }
    };
    let hollow = p.bank_hollow();
    let heave = p.bank_heave();
    // The heave first: wider than the hollow, lighter, a ragged crumble.
    let outer = world(1.0, 0.10 * long);
    let ragged_outer = ragged(seed ^ 0x51, 1.0, 0.18);
    let outer = move |a: f32| outer(a) * ragged_outer(a);
    if let Some(pts) = bank.ring(centre, 40, &outer, LIFT + 0.015) {
        flat(kit, &pts, off(heave, hash01(seed, 7, 21), 0.12));
    }
    let inner = world(0.94, 0.0);
    if let Some(pts) = bank.ring(centre, 40, &inner, LIFT + 0.03) {
        flat(kit, &pts, off(hollow, hash01(seed, 8, 21), 0.18));
    }
    // Clods thrown back off the toes.
    for k in 0..4u32 {
        let back = 0.7 + 1.2 * hash01(seed, 30 + k, 21);
        let side = (hash01(seed, 40 + k, 21) - 0.5) * 1.5;
        let at = (
            centre.0 - fx * long * back - fz * long * side,
            centre.1 - fz * long * back + fx * long * side,
        );
        let c = if k % 2 == 0 { heave } else { hollow };
        blot(
            kit,
            bank,
            at,
            0.04 + 0.07 * hash01(seed, 50 + k, 21),
            seed + k,
            LIFT + 0.04,
            off(c, hash01(seed, 60 + k, 21), 0.2),
        );
    }
}

/// **One down feather** lying at `(x, z)` pointing along `yaw`, `long`
/// metres: a curved quill with barbs of unequal length either side, swept
/// toward the tip and curling up off the ground.
fn feather(
    kit: &mut Kit,
    bank: &Bank,
    p: &Palette,
    (x, z): (f32, f32),
    yaw: f32,
    long: f32,
    seed: u32,
) {
    let (sz, cx) = yaw.sin_cos();
    let along = (cx, sz);
    let across = (-sz, cx);
    let bend = (hash01(seed, 1, 31) - 0.5) * 0.6;
    let curl = 0.03 + 0.07 * hash01(seed, 2, 31);
    let white = p.down();
    // The quill's point at `t` and a barb's reach there.
    let quill = |t: f32| {
        let s = long * t;
        let sway = bend * long * (PI * t).sin() * 0.3;
        (
            x + along.0 * s + across.0 * sway,
            z + along.1 * s + across.1 * sway,
        )
    };
    let lifted = |(qx, qz): (f32, f32), t: f32, extra: f32| {
        bank.pt(qx, qz, LIFT + 0.05 + curl * (PI * t).sin() + extra)
    };
    let barbs = 11usize;
    for side in [-1.0f32, 1.0] {
        for i in 0..barbs {
            let t = 0.08 + 0.84 * (i as f32 + hash01(seed, 10 + i as u32, 31) * 0.4) / barbs as f32;
            // Longest at the middle, short at both ends; ragged.
            let reach = long
                * 0.22
                * (PI * t).sin().powf(0.7)
                * (0.65 + 0.7 * hash01(seed, 20 + i as u32 + (side > 0.0) as u32 * 9, 31));
            let base0 = quill((t - 0.09).max(0.0));
            let base1 = quill((t + 0.06).min(1.0));
            let mid = quill(t);
            let sweep = long * 0.16;
            let tip = (
                mid.0 + across.0 * side * reach + along.0 * sweep,
                mid.1 + across.1 * side * reach + along.1 * sweep,
            );
            let (Some(a), Some(b), Some(c)) = (
                lifted(base0, t, 0.0),
                lifted(base1, t, 0.0),
                lifted(tip, t, 0.025),
            ) else {
                continue;
            };
            let shade = off(white, hash01(seed, 30 + i as u32, 31), 0.07);
            kit.poly_lit(&[a, b, c], Vec3::Y, Vec3::Y, shade);
        }
    }
    // The quill itself, a little darker, with the tip a barbless point.
    let shaft = off(white, 0.25, 0.1);
    let w = long * 0.025;
    let mut prev: Option<(Vec3, Vec3)> = None;
    for i in 0..=6usize {
        let t = i as f32 / 6.0;
        let c = quill(t);
        let width = w * (1.0 - 0.7 * t);
        let (Some(l), Some(r)) = (
            lifted((c.0 - across.0 * width, c.1 - across.1 * width), t, 0.01),
            lifted((c.0 + across.0 * width, c.1 + across.1 * width), t, 0.01),
        ) else {
            prev = None;
            continue;
        };
        if let Some((pl, pr)) = prev {
            flat(kit, &[pl, pr, r, l], shaft);
        }
        prev = Some((l, r));
    }
}

/// **A drift of down** round `(x, z)`: the table's one feather and the rest
/// of what came off with it, scattered a few metres, no two pointed alike.
fn drift(
    kit: &mut Kit,
    bank: &Bank,
    p: &Palette,
    (x, z): (f32, f32),
    yaw: f32,
    long: f32,
    seed: u32,
) {
    feather(kit, bank, p, (x, z), yaw, long, seed);
    let more = 9 + (hash01(seed, 99, 31) * 5.0) as u32;
    for k in 0..more {
        // Further out the thinner: a plucked bird's down is thickest where
        // it was plucked.
        let r = 3.2 * hash01(seed, 100 + k, 31).powf(1.5) + 0.35;
        let a = TAU * hash01(seed, 120 + k, 31);
        feather(
            kit,
            bank,
            p,
            (x + a.cos() * r, z + a.sin() * r * 0.8),
            TAU * hash01(seed, 140 + k, 31),
            long * (0.7 + 0.5 * hash01(seed, 160 + k, 31)),
            seed.wrapping_mul(31).wrapping_add(k),
        );
    }
}

/// **The patch**: turf lain flat and dried pale, where a young one stood.
fn patch(kit: &mut Kit, bank: &Bank, p: &Palette, (x, z): (f32, f32), size: f32, seed: u32) {
    let pale = p.bank_flattened();
    // Overlapping, offset blots make an edge no circle has.
    for k in 0..4u32 {
        let a = TAU * hash01(seed, k, 41);
        let d = 0.35 * size * hash01(seed, 4 + k, 41);
        blot(
            kit,
            bank,
            (x + a.cos() * d, z + a.sin() * d),
            size * (0.38 + 0.2 * hash01(seed, 8 + k, 41)),
            seed + k,
            LIFT + 0.004 * k as f32,
            off(pale, hash01(seed, 12 + k, 41), 0.1),
        );
    }
    // The blades pushed out: tapered strokes lying away from the middle,
    // curved a little the way the grass fell.
    let blade = off(pale, 0.78, 0.1);
    for k in 0..26u32 {
        let a = TAU * (k as f32 + hash01(seed, 20 + k, 41)) / 26.0;
        let start = size * (0.12 + 0.3 * hash01(seed, 50 + k, 41));
        let long = size * (0.35 + 0.35 * hash01(seed, 80 + k, 41));
        let hook = (hash01(seed, 110 + k, 41) - 0.5) * 0.9;
        let width = 0.06 + 0.05 * hash01(seed, 140 + k, 41);
        let pt = |s: f32, w: f32| {
            let bearing = a + hook * s;
            let r = start + long * s;
            let (px, pz) = (x + bearing.cos() * r, z + bearing.sin() * r);
            let (nx, nz) = (-bearing.sin(), bearing.cos());
            bank.pt(px + nx * w, pz + nz * w, LIFT + 0.03 + 0.02 * s)
        };
        let (Some(a0), Some(a1), Some(m0), Some(m1), Some(tip)) = (
            pt(0.0, -width),
            pt(0.0, width),
            pt(0.55, -width * 0.6),
            pt(0.55, width * 0.6),
            pt(1.0, 0.0),
        ) else {
            continue;
        };
        flat(kit, &[a0, a1, m1, m0], blade);
        flat(kit, &[m0, m1, tip], blade);
    }
}

/// **The drag**: a furrow with spoil thrown up beside it, off the prints'
/// line by a few metres and wandering wide of it, in runs: where it rode
/// over a root or a stone the furrow is not there, and the runs are of
/// no two lengths.
fn drag(kit: &mut Kit, bank: &Bank, p: &Palette) {
    let furrow = p.bank_furrow();
    let spoil = p.bank_heave();
    let (_, _, len) = line();
    let steps = (len / 0.55) as u32;
    // Wide of the line toward the lake, swinging nearer and further by
    // three unrelated waves: nothing that is hauled goes straight.
    let path = |t: f32| {
        along(
            t,
            3.8 + 2.2 * (t * 4.3 + 0.4).sin()
                + 1.4 * (t * 11.0 + 1.7).sin()
                + 0.7 * (t * 29.0).sin(),
        )
    };
    for i in 0..steps {
        let t = 0.04 + 0.9 * i as f32 / steps as f32;
        // The runs: a long wave and a short one, so a run is two metres
        // or nine and the gaps between are not all one.
        let alive = (t * 21.0 + 0.6).sin() + 0.6 * (t * 53.0 + 2.0).sin();
        if alive < -0.15 || hash01(21, i, 1) < 0.08 {
            continue;
        }
        let (x, z) = path(t);
        let (x2, z2) = path(t + 0.012);
        let yaw = (z2 - z).atan2(x2 - x) + (hash01(21, i, 2) - 0.5) * 0.4;
        let wide = 0.13 + 0.12 * hash01(21, i, 3);
        let lift = LIFT + 0.002 * (i % 7) as f32;
        let side = (-yaw.sin(), yaw.cos());
        // Spoil on one side, now and then the other: thrown, not laid.
        for s in [-1.0f32, 1.0] {
            if hash01(21, i, 10 + (s > 0.0) as u32) < 0.45 {
                continue;
            }
            let off_by = wide + 0.12 + 0.14 * hash01(21, i, 12);
            streak(
                kit,
                bank,
                (x + side.0 * s * off_by, z + side.1 * s * off_by),
                yaw + (hash01(21, i, 13) - 0.5) * 0.5,
                (
                    0.3 + 0.35 * hash01(21, i, 4 + (s > 0.0) as u32),
                    0.1 + 0.1 * hash01(21, i, 6),
                ),
                300 + i * 3 + (s > 0.0) as u32,
                lift,
                off(spoil, hash01(21, i, 7), 0.15),
            );
        }
        streak(
            kit,
            bank,
            (x, z),
            yaw,
            (0.45 + 0.4 * hash01(21, i, 8), wide),
            900 + i,
            lift + 0.02,
            off(furrow, hash01(21, i, 9), 0.2),
        );
    }
}

/// **The old kill's small bones**, lying about the spine's west end where it
/// was dragged to and picked: a skull with its long bill, and two leg shafts.
fn bones(kit: &mut Kit, bank: &Bank, p: &Palette, (x, z): (f32, f32)) {
    let bone = p.bone();
    let stain = p.bone_stain();
    let (g, wet) = bank.at(x, z);
    if wet {
        return;
    }
    let at = |dx: f32, dz: f32, up: f32| Vec3::new(x + dx, g + up, z + dz) - bank.centre;
    // The skull: a cranium (a squashed nugget) and a bill of two long
    // wedges, upper over lower, a gap between.
    let cranium = at(0.0, 0.0, 0.14);
    kit.nugget(cranium, Vec3::new(0.34, 0.22, 0.26), 7, for_nugget(bone));
    let (c, s) = (0.5f32.cos(), 0.5f32.sin());
    let dir = Vec3::new(c, 0.0, s);
    let across = Vec3::new(-s, 0.0, c);
    let root = cranium + dir * 0.16;
    for (lift, thick, long) in [(0.04f32, 0.045f32, 0.78f32), (-0.045, 0.03, 0.66)] {
        let a = root + Vec3::Y * lift;
        let tip = a + dir * long - Vec3::Y * (lift + 0.07);
        let wide = 0.06;
        let pts = [
            a + across * wide + Vec3::Y * thick,
            a - across * wide + Vec3::Y * thick,
            a - across * wide - Vec3::Y * thick,
            a + across * wide - Vec3::Y * thick,
        ];
        for k in 0..4 {
            let (p0, p1) = (pts[k], pts[(k + 1) % 4]);
            let out = (p0 + p1) * 0.5 - a;
            kit.poly(&[p0, p1, tip], out, if k == 0 { bone } else { stain });
        }
    }
    // Two leg shafts, thin, knobbed at both ends, lying where they fell.
    for (k, (dx, dz, yaw, long)) in [(-1.6f32, 1.9f32, 2.3f32, 0.95f32), (1.4, -1.5, 0.4, 0.8)]
        .into_iter()
        .enumerate()
    {
        let a = at(dx, dz, 0.05);
        let d = Vec3::new(yaw.cos(), 0.04, yaw.sin()) * long;
        kit.tube(a, a + d, 0.032, 0.026, 6, bone, Some(bone));
        kit.nugget(
            a,
            Vec3::new(0.1, 0.09, 0.09),
            20 + k as u32,
            for_nugget(bone),
        );
        kit.nugget(
            a + d,
            Vec3::new(0.09, 0.08, 0.08),
            30 + k as u32,
            for_nugget(bone),
        );
    }
}

/// **What a Sand box of the old kill is drawn as.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bone {
    Spine,
    Rib,
}

/// Which bone a box of `layout::carcass` is, by its size in metres; nothing
/// for a box that is neither. The one place that says so, read by the
/// arena's drawing and by the test that every box of the carcass is a bone.
pub fn bone_of(size: Vec3) -> Option<Bone> {
    if size.x <= 0.4 && size.z <= 0.5 && (2.5..=3.5).contains(&size.y) {
        Some(Bone::Rib)
    } else if size.x >= 4.0 && size.y <= 2.5 && size.z <= 1.5 {
        Some(Bone::Spine)
    } else {
        None
    }
}

/// The Underfall's land, built once and shared: by the signs when the place
/// is set up and by a dead wader's float, so no frame of a take builds it.
pub fn land() -> &'static Land {
    static LAND: std::sync::OnceLock<Land> = std::sync::OnceLock::new();
    LAND.get_or_init(sim::underfall::layout::land)
}

/// The spine of the old kill, from the simulation's boxes: its near `x`, its
/// near `z` and its far `x`, in metres.
fn carcass_spine(land: &Land) -> Option<(f32, f32, f32)> {
    sim::underfall::layout::carcass(land).iter().find_map(|s| {
        let m = |v: sim::Fx| v.to_f32_for_render();
        let size = Vec3::new(
            m(s.max.x) - m(s.min.x),
            m(s.max.y) - m(s.min.y),
            m(s.max.z) - m(s.min.z),
        );
        (bone_of(size) == Some(Bone::Spine)).then(|| (m(s.min.x), m(s.min.z), m(s.max.x)))
    })
}

/// **Everything of the bank's sign as one mesh**, in coordinates about
/// `centre`.
pub fn signs(land: &Land, centre: Vec3, p: &Palette) -> Mesh {
    let bank = Bank { land, centre };
    let mut kit = Kit::new();
    trodden(&mut kit, &bank, p);
    drag(&mut kit, &bank, p);
    // The old kill: its bones lie about the spine's far end, and the turf is
    // dead under the whole of it. Both are read off the simulation's own
    // boxes (`layout::carcass`), never written down here, so a carcass moved
    // or reshaped there moves its bones with it.
    if let Some((x0, z0, x1)) = carcass_spine(land) {
        bones(&mut kit, &bank, p, (x0 - 1.4, z0 + 1.4));
        let middle = (x0 + x1) * 0.5;
        for k in 0..9u32 {
            let a = TAU * hash01(77, k, 1);
            let r = 0.5 + 3.4 * hash01(77, k, 2).sqrt();
            blot(
                &mut kit,
                &bank,
                (middle + a.cos() * r * 1.5, z0 + 1.3 + a.sin() * r * 0.8),
                0.7 + 0.9 * hash01(77, k, 3),
                400 + k,
                LIFT + 0.0005 * k as f32,
                off(p.bank_trodden(), hash01(77, k, 4), 0.12),
            );
        }
    }
    for (i, sign) in SIGNS.iter().enumerate() {
        let at = (sign.x as f32 / 100.0, sign.z as f32 / 100.0);
        let size = sign.size as f32 / 100.0;
        let yaw = sign.yaw as f32 / 65536.0 * TAU;
        let seed = 1000 + i as u32 * 7;
        match sign.kind {
            Kind::Print => print(&mut kit, &bank, p, at, yaw, size * 1.25, seed),
            // A feather is a hand's width at most, not three of them.
            Kind::Feather => drift(&mut kit, &bank, p, at, yaw, size * 0.5, seed),
            Kind::Patch => patch(&mut kit, &bank, p, at, size, seed),
        }
    }
    kit.build()
}

// ---------------------------------------------------------------------------
// The carcass's boxes
// ---------------------------------------------------------------------------

/// **A rib** standing in its box `size` (about its middle; its foot is the
/// box's, half a metre under the ground): bone that rises from the spine's
/// side and curves out over its far side, a rounded head at the root,
/// thinning to a tip, each broken short or weathered differently and stained
/// at the foot. Built inside the box the simulation holds.
pub fn rib(size: Vec3, seed: u32, p: &Palette) -> Mesh {
    let bone = p.bone();
    let (w, d, h) = (size.x * 0.5, size.z * 0.5, size.y);
    // A broken one stops short.
    let top = 0.7 + 0.3 * hash01(seed, 1, 51);
    let arch = 0.5 + 0.4 * hash01(seed, 2, 51);
    let rings = 9usize;
    let sides = 6usize;
    // The centre line and the two half-widths at `t` of the way up.
    let spine_at = |t: f32| {
        let t = t * top;
        let y = -h * 0.5 + 0.15 + (h - 0.15) * t;
        // The root on the far side of the box, then an arch back over the
        // spine's line: a rib's own curve, steeper toward the tip. The tip
        // is past the box's near face, over the spine and above anything
        // that walks there.
        let z = d * 0.6 - arch * t.powf(2.2);
        let flare = 1.0 + 0.55 * (-(t / 0.08)).exp();
        let a = w * 1.15 * (1.0 - 0.78 * t) * flare;
        let b = d * 0.8 * (1.0 - 0.65 * t) * flare;
        (Vec3::new(0.0, y, z), a, b)
    };
    let ring = |r: usize, k: usize| {
        let t = r as f32 / (rings - 1) as f32;
        let (c, a, b) = spine_at(t);
        let ang = TAU * k as f32 / sides as f32 + 0.5;
        // A little irregular: worn bone is not turned.
        let rough = 1.0 + 0.1 * (hash01(seed, (r * sides + k % sides) as u32, 54) - 0.5);
        c + Vec3::new(ang.cos() * a * rough, 0.0, ang.sin() * b * rough)
    };
    let mut kit = Kit::new();
    for r in 0..rings - 1 {
        let t = (r as f32 + 0.5) / (rings - 1) as f32;
        let shade = p.bone_between(t * 3.2);
        for k in 0..sides {
            let (a0, a1) = (ring(r, k), ring(r, k + 1));
            let (b0, b1) = (ring(r + 1, k), ring(r + 1, k + 1));
            let mid = (a0 + a1 + b0 + b1) * 0.25;
            let c = off(shade, hash01(seed, (r * sides + k) as u32, 52), 0.07);
            kit.poly(&[a0, a1, b1, b0], mid - spine_at(t).0, c);
        }
    }
    // The broken end: a jagged cap, not a flat one.
    let cap: Vec<Vec3> = (0..sides)
        .map(|k| ring(rings - 1, k) + Vec3::Y * (hash01(seed, k as u32, 53) - 0.5) * 0.14)
        .collect();
    kit.poly(&cap, Vec3::Y, bone);
    kit.build()
}

/// **The spine** in its box (about its middle; the ground is its middle
/// height): a chain of vertebrae along the box's length, each a worn
/// drum with a spur up off it and a stub of a process either side, rising
/// from the ground at the tail end to the shoulders and half buried at one
/// end.
pub fn spine(size: Vec3, seed: u32, p: &Palette) -> Mesh {
    let bone = p.bone();
    let stain = p.bone_stain();
    let n = (size.x * 2.0) as usize;
    let mut kit = Kit::new();
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = -size.x * 0.5 + size.x * t;
        let rise = 0.12 + 0.5 * (PI * (0.12 + 0.76 * t)).sin();
        let r = 0.2 + 0.06 * hash01(seed, i as u32, 61);
        let sway = (hash01(seed, 30 + i as u32, 61) - 0.5) * 0.16;
        let col = p.bone_between(0.5 + 0.45 * hash01(seed, 60 + i as u32, 61));
        // The drum: a short fat cylinder lying along the spine.
        let c = Vec3::new(x, rise, sway);
        let half = Vec3::new(0.2, 0.0, 0.0);
        kit.tube(c - half, c + half, r, r * 0.88, 7, col, Some(col));
        // The spur up and a process each side, slightly bent.
        let up = 0.2 + 0.28 * hash01(seed, 90 + i as u32, 61);
        kit.tube(
            c + Vec3::Y * r * 0.7,
            c + Vec3::new(0.04, r * 0.7 + up, 0.0),
            0.05,
            0.018,
            5,
            bone,
            Some(bone),
        );
        for side in [-1.0f32, 1.0] {
            let reach = 0.18 + 0.14 * hash01(seed, 120 + i as u32 + (side > 0.0) as u32 * 7, 61);
            kit.tube(
                c + Vec3::new(0.0, 0.0, side * r * 0.8),
                c + Vec3::new(0.02, -0.03, side * (r * 0.8 + reach)),
                0.045,
                0.02,
                5,
                col,
                Some(col),
            );
        }
        // The cord's groove, a darker band underneath, so the drum has a
        // lit top and a stained foot.
        kit.nugget(
            c - Vec3::Y * r * 0.45,
            Vec3::new(0.34, r * 0.7, r * 1.2),
            seed + 200 + i as u32,
            stain,
        );
    }
    kit.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    /// **Nothing is drawn where water stands** (the Underfall lead's rule: a
    /// mark under the shallows is not a mark a player reads, and one laid on
    /// the water's face read as a hole in the lake), and nothing is brighter
    /// than the palette's one.
    #[test]
    fn the_bank_s_sign_is_dry_and_held_below_one() {
        let land = sim::underfall::layout::land();
        let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let centre = Vec3::new(10.0, 0.0, 80.0);
        let mesh = signs(&land, centre, &palette);
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        assert!(positions.len() > 2000, "{} vertices", positions.len());
        let bank = Bank {
            land: &land,
            centre,
        };
        for v in positions {
            let (_, wet) = bank.at(v[0] + centre.x, v[2] + centre.z);
            assert!(
                !wet,
                "a mark under water at ({:.1}, {:.1})",
                v[0] + centre.x,
                v[2] + centre.z
            );
        }
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours");
        };
        assert!(
            colours
                .iter()
                .all(|c| c[..3].iter().all(|v| *v <= 1.0 + 1e-4))
        );
    }

    /// Two builds of it are the same mesh: it is a function of the table
    /// and the land, with no clock in it.
    #[test]
    fn the_bank_s_sign_is_the_same_every_time() {
        let land = sim::underfall::layout::land();
        let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let c = Vec3::new(10.0, 0.0, 80.0);
        let (a, b) = (signs(&land, c, &palette), signs(&land, c, &palette));
        let first = |m: &Mesh| -> Vec<[f32; 3]> {
            match m.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                _ => Vec::new(),
            }
        };
        assert_eq!(first(&a), first(&b));
    }

    /// The bones the arena draws in the boxes are held at or below one too.
    #[test]
    fn the_bones_are_held_below_one() {
        let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        for bone in [
            rib(Vec3::new(0.3, 3.0, 0.4), 3, &palette),
            spine(Vec3::new(6.0, 2.0, 1.0), 3, &palette),
        ] {
            let Some(VertexAttributeValues::Float32x4(colours)) =
                bone.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colours");
            };
            assert!(!colours.is_empty());
            assert!(
                colours
                    .iter()
                    .all(|c| c[..3].iter().all(|v| *v <= 1.0 + 1e-4))
            );
        }
    }

    /// **Every box of the old kill is drawn as a bone**: a carcass reshaped
    /// in the simulation fails here, and does not fall back to plain sand.
    #[test]
    fn every_box_of_the_old_kill_is_a_bone() {
        let land = sim::underfall::layout::land();
        let boxes = sim::underfall::layout::carcass(&land);
        assert!(boxes.len() >= 7, "{} boxes", boxes.len());
        let m = |v: sim::Fx| v.to_f32_for_render();
        for s in &boxes {
            let size = Vec3::new(
                m(s.max.x) - m(s.min.x),
                m(s.max.y) - m(s.min.y),
                m(s.max.z) - m(s.min.z),
            );
            assert!(bone_of(size).is_some(), "a box of {size:?} is no bone");
        }
        assert!(carcass_spine(&land).is_some());
    }
}
