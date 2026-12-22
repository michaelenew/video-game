//! **The tools every lure is made with**: a hash, an outline and the rule
//! that fills it with rock. Integers in map centimetres throughout (the
//! simulation has no floats).

use crate::arena::{Material, Solid, cm};
use crate::drift::Drift;
use crate::fixed::Fx;
use crate::math::V3;

/// The lid's top, centimetres (`underfall::layout::SHELF_TOP`, 190 m).
pub const TOP: i32 = 19000;

/// How far a lump's foot is sunk into the lid, so no seam shows.
pub const SINK: i32 = 60;

/// A lump's top radius, as a share (per mille) of its foot's: a dome.
pub const DOME: i32 = 720;

/// One number from three: a hash, the whole of the shelf's chance.
pub fn mix(seed: u32, a: i32, b: i32) -> u32 {
    let mut h = seed ^ 0x9e37_79b9;
    for v in [a as u32, b as u32] {
        h = (h ^ v).wrapping_mul(0x85eb_ca6b);
        h ^= h >> 15;
        h = h.wrapping_mul(0xc2b2_ae35);
        h ^= h >> 13;
    }
    h
}

/// A number in `-span..=span`.
pub fn jit(seed: u32, a: i32, b: i32, span: i32) -> i32 {
    (mix(seed, a, b) % (2 * span as u32 + 1)) as i32 - span
}

/// A number in `0..1000`.
pub fn noise(seed: u32, a: i32, b: i32) -> i32 {
    (mix(seed, a, b) % 1000) as i32
}

/// Integer square root.
pub fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Distance between points, centimetres.
pub fn dist(a: (i32, i32), b: (i32, i32)) -> i32 {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    isqrt(dx * dx + dz * dz) as i32
}

/// A unit direction `(x, z)` in thousandths, from a turn in thousandths.
pub fn dir(turn_milli: i32) -> (i32, i32) {
    let d = V3::from_turns(Fx::ratio(turn_milli, 1000));
    ((d.x.raw() * 1000) >> 16, (d.z.raw() * 1000) >> 16)
}

/// A point `r` out from `at` along a bearing in thousandths of a turn.
pub fn polar(at: (i32, i32), turn_milli: i32, r: i32) -> (i32, i32) {
    let d = dir(turn_milli);
    (at.0 + d.0 * r / 1000, at.1 + d.1 * r / 1000)
}

/// An outline in whole metres, as centimetres.
pub fn metres(poly: &[(i32, i32)]) -> Vec<(i32, i32)> {
    poly.iter().map(|&(x, z)| (x * 100, z * 100)).collect()
}

/// Is a point inside a closed outline?
pub fn inside(poly: &[(i32, i32)], x: i32, z: i32) -> bool {
    let mut yes = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > z) != (b.1 > z) {
            let t = (z - a.1) as i64 * (b.0 - a.0) as i64 / (b.1 - a.1) as i64;
            if (x as i64) < a.0 as i64 + t {
                yes = !yes;
            }
        }
    }
    yes
}

/// How far a point is from the outline's edge, centimetres.
pub fn edge(poly: &[(i32, i32)], x: i32, z: i32) -> i32 {
    let n = poly.len();
    let mut best = i64::MAX;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let (ex, ez) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
        let (px, pz) = ((x - a.0) as i64, (z - a.1) as i64);
        let len2 = (ex * ex + ez * ez).max(1);
        let t = ((px * ex + pz * ez) * 1000 / len2).clamp(0, 1000);
        let (qx, qz) = (px - ex * t / 1000, pz - ez * t / 1000);
        best = best.min(qx * qx + qz * qz);
    }
    isqrt(best) as i32
}

/// The box round an outline: `(x0, z0, x1, z1)`.
pub fn bounds(poly: &[(i32, i32)]) -> (i32, i32, i32, i32) {
    let xs = poly.iter().map(|p| p.0);
    let zs = poly.iter().map(|p| p.1);
    (
        xs.clone().min().unwrap_or(0),
        zs.clone().min().unwrap_or(0),
        xs.max().unwrap_or(0),
        zs.max().unwrap_or(0),
    )
}

/// A round lump: middle, height over the lid (`top`), radius at its foot,
/// foot sunk into the lid.
pub fn lump(x: i32, z: i32, top: i32, r: i32, material: Material) -> Solid {
    lump_from(x, z, TOP - SINK, TOP + top, r, material)
}

/// A round lump between two absolute heights, its top a dome of its foot.
pub fn lump_from(x: i32, z: i32, y0: i32, y1: i32, r: i32, material: Material) -> Solid {
    Solid::round(
        cm(x),
        cm(z),
        cm(y0),
        cm(y1),
        cm(r),
        cm(r * DOME / 1000),
        material,
    )
}

/// A turned slab: middle, absolute foot and top, half its length along `turn`
/// (thousandths of a turn from +x), half its width across it.
#[allow(clippy::too_many_arguments)]
pub fn slab(
    x: i32,
    z: i32,
    y0: i32,
    y1: i32,
    half: i32,
    wide: i32,
    turn: i32,
    material: Material,
) -> Solid {
    Solid::turned(
        cm(x),
        cm(z),
        cm(y0),
        cm(y1),
        cm(half),
        cm(wide),
        Fx::ratio(turn, 1000),
        material,
    )
}

/// A drift: from the solid's place by `travel` and back, `go` frames each way
/// with `wait` and `stay` at the ends, `phase` frames in at frame zero.
#[allow(clippy::too_many_arguments)]
pub fn drift(
    solid: Solid,
    travel: (i32, i32, i32),
    wait: u16,
    go: u16,
    stay: u16,
    back: u16,
    phase: u16,
) -> Drift {
    Drift {
        solid,
        travel: V3::new(cm(travel.0), cm(travel.1), cm(travel.2)),
        wait,
        go,
        stay,
        back,
        phase,
    }
}

/// **The rule that fills an outline with rock**: lumps on a jittered grid,
/// each as wide as its distance from the edge allows (within a range) and as
/// tall as `height` says, or left out.
pub struct Fill<'a> {
    pub outline: &'a [(i32, i32)],
    pub seed: u32,
    /// Grid pitch and how far a lump strays from its grid point.
    pub spacing: i32,
    pub jitter: i32,
    /// Radius range, and the share (per mille) of the edge distance taken.
    pub r_min: i32,
    pub r_max: i32,
    pub share: i32,
    /// Least distance from the edge a lump's middle may be.
    pub clear: i32,
    /// Height over the lid from `(x, z, edge distance, noise 0..1000)`;
    /// nought or less leaves the spot bare.
    pub height: &'a dyn Fn(i32, i32, i32, i32) -> i32,
    /// Whether a spot is used at all: `(x, z, edge distance)`.
    pub keep: &'a dyn Fn(i32, i32, i32) -> bool,
    pub material: Material,
}

impl Fill<'_> {
    /// The places the rule keeps: `(x, z, edge distance, noise 0..1000)`.
    pub fn spots(&self) -> Vec<(i32, i32, i32, i32)> {
        let (x0, z0, x1, z1) = bounds(self.outline);
        let mut out = Vec::new();
        let mut gz = z0;
        while gz <= z1 {
            let mut gx = x0;
            while gx <= x1 {
                let x = gx + jit(self.seed, gx, gz, self.jitter);
                let z = gz + jit(self.seed ^ 0x55, gx, gz, self.jitter);
                if inside(self.outline, x, z) {
                    let e = edge(self.outline, x, z);
                    if e >= self.clear && (self.keep)(x, z, e) {
                        out.push((x, z, e, noise(self.seed ^ 0xaa, gx, gz)));
                    }
                }
                gx += self.spacing;
            }
            gz += self.spacing;
        }
        out
    }

    /// A lump on each place the rule keeps, as tall as `height` says.
    pub fn solids(&self) -> Vec<Solid> {
        self.spots()
            .into_iter()
            .filter_map(|(x, z, e, n)| {
                let h = (self.height)(x, z, e, n);
                let r = (e * self.share / 1000).clamp(self.r_min, self.r_max);
                (h > 0).then(|| lump(x, z, h, r, self.material))
            })
            .collect()
    }
}

/// The bearing of a step `(dx, dz)`, in thousandths of a turn from +x.
pub fn heading(dx: i32, dz: i32) -> i32 {
    let t = crate::math::atan2_turns(Fx::from_raw(dz), Fx::from_raw(dx));
    (t.raw() * 1000) >> 16
}

/// A point `s` centimetres along a line of points, and the bearing there.
pub fn along(line: &[(i32, i32)], s: i32) -> Option<((i32, i32), i32)> {
    let mut left = s;
    for w in line.windows(2) {
        let len = dist(w[0], w[1]);
        if left <= len {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let f = left as i64 * 1000 / len.max(1) as i64;
            let at = (
                w[0].0 + (dx as i64 * f / 1000) as i32,
                w[0].1 + (dz as i64 * f / 1000) as i32,
            );
            return Some((at, heading(dx, dz)));
        }
        left -= len;
    }
    None
}

/// The length of a line of points, centimetres.
pub fn length(line: &[(i32, i32)]) -> i32 {
    line.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// Smooth value noise along a line of knots `pitch` apart, `0..1000`.
pub fn wave(seed: u32, s: i32, pitch: i32) -> i32 {
    let k = s.div_euclid(pitch);
    let f = (s.rem_euclid(pitch) * 1000 / pitch) as i64;
    let f = f * f * (3000 - 2 * f) / 1_000_000;
    let (a, b) = (noise(seed, k, 0) as i64, noise(seed, k + 1, 0) as i64);
    (a + (b - a) * f / 1000) as i32
}
