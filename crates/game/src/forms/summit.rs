//! **The top of the climb, drawn** (`sim::underfall::summit`, on the lid):
//! the ground of the lid's top, the pines by the rim, the spur, the boulders
//! and the mountain. Colours are `look::summit`; nothing here decides one.
//!
//! **The drawn ground is the solid ground.** The lid's top is not land but a
//! tiling of boxes (`layout::lid`, `roof::near`, `roof::infill`), so it is
//! drawn from those same boxes ([`Top`]): it ends where the solid ends, at
//! the great fall's hole and the new one, and covers the rent wherever the
//! roof fills it. Its edge is stepped as the boxes are.

use super::*;
use look::summit::Ground;
use sim::shelf::peak::{Course, NOTCH, PEAK, TALL};
use sim::underfall::layout::SHELF_TOP;
use sim::underfall::summit::{BROKEN, Boulder, SPUR, WAY, boulder_solid, slab_solid};

// **The only two places the mountain's rows and the rising ground are
// named** (they are other leads' data): repoint these.

/// The mountain's courses, [`HORNS`] horn by horn.
fn horn_rows() -> &'static [Course] {
    &PEAK
}

/// A course as a solid, as the Shelf raises it.
fn course_solid(k: &Course) -> Solid {
    let c = sim::arena::cm;
    Solid::round(
        c(k.x),
        c(k.z),
        c(k.foot),
        c(k.top),
        c(k.low),
        c(k.high),
        Material::Rock,
    )
}

/// The rising ground's boulders.
fn rising() -> &'static [Boulder] {
    &sim::underfall::summit::RISE
}

/// Every boulder by the rim.
fn boulders() -> impl Iterator<Item = &'static Boulder> {
    BROKEN.iter().chain(rising())
}

/// The first course of each horn: its foot.
fn feet() -> impl Iterator<Item = &'static Course> {
    HORNS.iter().map(|h| &horn_rows()[h.start])
}

/// The lid's top, metres.
const TOP: f32 = SHELF_TOP as f32;
/// Where the climb comes out and the walk goes, the middle of the near
/// ground.
const SUMMIT: [f32; 2] = [-28.0, 558.0];
/// The two places the near trees must leave the mountain seen from: beside
/// the exit and at the spur's tip.
const VIEWS: [[f32; 2]; 2] = [[-33.5, 572.0], [-11.2, 536.2]];
/// The mountain's south and north shoulders, the ends of what is framed.
const FRAME: [[f32; 2]; 2] = [[-380.0, 462.0], [-376.0, 650.0]];
/// Past this from [`SUMMIT`] a rim tree is a speck.
const NEAR_TREES: f32 = 230.0;

/// Is a rim tree here one a body stands next to: by the walk, or by the new
/// hole over the Lip?
pub(super) fn by_a_walk(x: f32, z: f32) -> bool {
    (x - SUMMIT[0]).hypot(z - SUMMIT[1]) < NEAR_TREES || (x + 20.0).hypot(z - 110.0) < 110.0
}

/// A point of `look::lightwell`'s two holes' outlines, how far, metres.
fn to_a_hole(x: f32, z: f32) -> f32 {
    super::throat::from_a_hole(x, z)
}

/// **Where the lid's top is solid**: strips across `z`, each the merged `x`
/// intervals of the boxes over it.
pub(super) struct Top {
    z: Vec<f32>,
    spans: Vec<Vec<[f32; 2]>>,
}

impl Top {
    pub(super) fn new() -> Top {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let mut boxes: Vec<[f32; 4]> = sim::underfall::layout::lid()
            .iter()
            .chain(&sim::underfall::roof::near())
            .chain(&sim::underfall::roof::infill())
            .filter(|s| f(s.max.y) == TOP)
            .map(|s| [f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)])
            .collect();
        boxes.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut z: Vec<f32> = boxes.iter().flat_map(|b| [b[2], b[3]]).collect();
        z.sort_by(f32::total_cmp);
        z.dedup();
        let spans = z
            .windows(2)
            .map(|w| {
                let mid = (w[0] + w[1]) * 0.5;
                let mut out: Vec<[f32; 2]> = Vec::new();
                for b in boxes.iter().filter(|b| b[2] < mid && b[3] > mid) {
                    match out.last_mut() {
                        Some(l) if b[0] <= l[1] => l[1] = l[1].max(b[1]),
                        _ => out.push([b[0], b[1]]),
                    }
                }
                out
            })
            .collect();
        Top { z, spans }
    }

    /// Is the lid's top solid under this point?
    pub(super) fn solid(&self, x: f32, z: f32) -> bool {
        let k = self.z.partition_point(|&v| v <= z);
        k > 0 && k < self.z.len() && self.spans[k - 1].iter().any(|s| x >= s[0] && x <= s[1])
    }

    /// Is it solid here and `r` metres every way?
    fn solid_round(&self, x: f32, z: f32, r: f32) -> bool {
        self.solid(x, z)
            && self.solid(x - r, z)
            && self.solid(x + r, z)
            && self.solid(x, z - r)
            && self.solid(x, z + r)
    }

    /// The rectangles of the ground within `x` and `z`, cut at every `step`.
    fn rects(&self, x: [f32; 2], z: [f32; 2], step: f32, mut f: impl FnMut([f32; 2], [f32; 2])) {
        let cuts = |lo: f32, hi: f32| {
            let mut a = lo;
            std::iter::from_fn(move || {
                if a >= hi - 1e-3 {
                    return None;
                }
                let b = (((a / step).floor() + 1.0) * step).min(hi);
                let piece = [a, b];
                a = b;
                Some(piece)
            })
        };
        let first = self.z.partition_point(|&v| v <= z[0]).saturating_sub(1);
        for k in first..self.spans.len() {
            if self.z[k] >= z[1] {
                break;
            }
            let (z0, z1) = (self.z[k].max(z[0]), self.z[k + 1].min(z[1]));
            if z1 <= z0 {
                continue;
            }
            for s in &self.spans[k] {
                let (x0, x1) = (s[0].max(x[0]), s[1].min(x[1]));
                if x1 <= x0 {
                    continue;
                }
                for zs in cuts(z0, z1) {
                    for xs in cuts(x0, x1) {
                        f(xs, zs);
                    }
                }
            }
        }
    }

    /// **The open edges** near the two holes: each a segment on the ground and
    /// the way out of the solid.
    pub(super) fn edges(&self) -> Vec<([f32; 2], [f32; 2], [f32; 2])> {
        let mut out = Vec::new();
        let near = |x: f32, z: f32| x.abs() < 200.0 && z > -100.0 && z < 700.0;
        let mut push = |a: [f32; 2], b: [f32; 2], n: [f32; 2]| {
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            let k = (len / 2.0).ceil().max(1.0) as usize;
            for t in 0..k {
                let p = |f: f32| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
                let (u, v) = (p(t as f32 / k as f32), p((t + 1) as f32 / k as f32));
                if near(u[0], u[1]) {
                    out.push((u, v, n));
                }
            }
        };
        for k in 0..self.spans.len() {
            for s in &self.spans[k] {
                let (z0, z1) = (self.z[k], self.z[k + 1]);
                push([s[0], z0], [s[0], z1], [-1.0, 0.0]);
                push([s[1], z0], [s[1], z1], [1.0, 0.0]);
            }
        }
        // Across: what one strip has and its neighbour has not.
        let minus = |a: &[[f32; 2]], b: &[[f32; 2]]| {
            let mut left: Vec<[f32; 2]> = Vec::new();
            for s in a {
                let mut from = s[0];
                for t in b.iter().filter(|t| t[1] > s[0] && t[0] < s[1]) {
                    if t[0] > from {
                        left.push([from, t[0]]);
                    }
                    from = from.max(t[1]);
                }
                if from < s[1] {
                    left.push([from, s[1]]);
                }
            }
            left
        };
        for k in 1..self.spans.len() {
            let z = self.z[k];
            for s in minus(&self.spans[k - 1], &self.spans[k]) {
                push([s[0], z], [s[1], z], [0.0, 1.0]);
            }
            for s in minus(&self.spans[k], &self.spans[k - 1]) {
                push([s[0], z], [s[1], z], [0.0, -1.0]);
            }
        }
        out
    }
}

/// How worn to rock the ground is at a point, 0..1: by a hole's rim, at the
/// mountain's foot and round the boulders.
fn bare(x: f32, z: f32) -> f32 {
    let wob = 7.0 * (vnoise(7, x / 7.0, z / 7.0, 201) - 0.5);
    let mut b = 1.0 - smooth((to_a_hole(x, z) + wob - 2.0) / 12.0);
    for p in feet() {
        let d = (x - p.x as f32 / 100.0).hypot(z - p.z as f32 / 100.0) - p.low as f32 / 100.0;
        b = b.max(1.0 - smooth((d + 3.0 * wob - 8.0) / 60.0));
    }
    for r in boulders() {
        let d = (x - r.x as f32 / 100.0).hypot(z - r.z as f32 / 100.0) - r.low as f32 / 100.0;
        b = b.max(0.75 * (1.0 - smooth((d + 0.4 * wob) / 3.5)));
    }
    // The trodden line from the exit to the spur.
    let mut way = f32::MAX;
    for w in WAY.windows(2) {
        way = way.min(to_segment([x, z], cm(w[0]), cm(w[1])));
    }
    b.max(0.42 * (1.0 - smooth((way + 0.5 * wob - 0.8) / 2.2)))
}

fn cm(p: (i32, i32)) -> [f32; 2] {
    [p.0 as f32 / 100.0, p.1 as f32 / 100.0]
}

fn to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0.0, 1.0);
    (q[0] - d[0] * t).hypot(q[1] - d[1] * t)
}

/// The ground's numbers at a point: noise at three sizes, each read through a
/// warp so no lattice shows.
pub(super) fn ground_at(x: f32, z: f32) -> Ground {
    let wx = x + 9.0 * (vnoise(3, x / 23.0, z / 23.0, 202) - 0.5);
    let wz = z + 9.0 * (vnoise(4, x / 23.0, z / 23.0, 203) - 0.5);
    let (u, v) = (0.8 * wx + 0.6 * wz, 0.8 * wz - 0.6 * wx);
    // Small features fade with distance from the walk: cells there are too
    // wide to carry them, and they would read as stripes.
    let d = (x - SUMMIT[0]).hypot(z - SUMMIT[1]);
    let fade = |v: f32, from: f32| 0.5 + (v - 0.5) * (1.0 - 0.85 * smooth((d - from) / from));
    let patch =
        0.65 * vnoise(5, v / 11.0, u / 11.0, 205) + 0.35 * vnoise(5, wx / 27.0, wz / 27.0, 208);
    Ground {
        broad: fade(vnoise(5, u / 41.0, v / 41.0, 204), 280.0),
        patch: fade(patch, 130.0),
        fine: fade(vnoise(5, u / 4.3, v / 4.3, 206), 70.0),
        bare: bare(x, z),
    }
}

/// How fine a tile of the ground is cut, by how near it is to where a body
/// sees it from.
pub(super) fn step_for(x: f32, z: f32) -> f32 {
    let d = (x - SUMMIT[0])
        .hypot(z - SUMMIT[1])
        .min((x + 34.0).hypot(z - 75.0));
    match d {
        d if d < 110.0 => 2.0,
        d if d < 220.0 => 4.0,
        d if d < 500.0 => 16.0,
        _ => 64.0,
    }
}

/// A side of a tile of the ground.
const TILE: f32 = 64.0;

/// **The colour the ground is drawn in at a point**: not the colour worked out
/// there, but what its mesh shows between the corners of the cell the point is
/// in, which far off are metres apart. What lies on the ground and is to fade
/// into it asks this.
pub(super) fn drawn_ground(p: &Palette, x: f32, z: f32) -> [f32; 3] {
    let mid = |v: f32| (v / TILE).floor() * TILE + TILE * 0.5;
    let step = step_for(mid(x), mid(z));
    let lo = |v: f32| (v / step).floor() * step;
    let (x0, z0) = (lo(x), lo(z));
    let (u, v) = ((x - x0) / step, (z - z0) / step);
    let at = |dx: f32, dz: f32| look::summit::ground(p, ground_at(x0 + dx * step, z0 + dz * step));
    // The mesh's own two triangles: (0,0) (1,0) (1,1) and (0,0) (1,1) (0,1).
    let (a, c) = (at(0.0, 0.0), at(1.0, 1.0));
    let (b, s, t) = if u >= v {
        (at(1.0, 0.0), u, v)
    } else {
        (at(0.0, 1.0), v, u)
    };
    std::array::from_fn(|i| a[i] * (1.0 - s) + b[i] * (s - t) + c[i] * t)
}

/// **The ground of the lid's top**, and its broken lip round the holes, into
/// `kit`, `o` the mesh's own origin.
pub(super) fn ground(kit: &mut Kit, lip: &mut Kit, top: &Top, o: Vec3, p: &Palette) {
    let half = sim::underfall::layout::SHELF_HALF as f32;
    // No box tops out where the grass used to be drawn: nothing to cover.
    if top.z.len() < 2 {
        return;
    }
    let (z_lo, z_hi) = (top.z[0], top.z[top.z.len() - 1]);
    let y = TOP - o.y;
    let col = |x: f32, z: f32| look::summit::ground(p, ground_at(x, z));
    let mut tz = (z_lo / TILE).floor() * TILE;
    while tz < z_hi {
        let mut tx = (-half / TILE).floor() * TILE;
        while tx < half {
            let step = step_for(tx + TILE * 0.5, tz + TILE * 0.5);
            // A corner is one vertex for all the rectangles that meet at it:
            // a quarter of the vertices, and of the colour worked out.
            let mut seen = std::collections::HashMap::<(u32, u32), u32>::new();
            top.rects([tx, tx + TILE], [tz, tz + TILE], step, |x, z| {
                let at = [(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])];
                let ids = at.map(|(x, z)| {
                    *seen.entry((x.to_bits(), z.to_bits())).or_insert_with(|| {
                        kit.vert(Vec3::new(x - o.x, y, z - o.z), Vec3::Y, col(x, z), 1.0)
                    })
                });
                kit.tri(ids[0], ids[1], ids[2]);
                kit.tri(ids[0], ids[2], ids[3]);
            });
            tx += TILE;
        }
        tz += TILE;
    }
    super::climb::way(kit, o, p);
    // ---- The lip: rock going down from the very edge, cut back ------------
    // Into `lip`, which is drawn from below too: it closes the top of the
    // throat.
    for (a, b, n) in top.edges() {
        // The great fall's hole has its own lip, down to its wall.
        if super::fallwall::lip(lip, p, a, b, n, o) {
            continue;
        }
        let row = |q: [f32; 2], j: usize| {
            let h = |salt: u32| vnoise(11, q[0] / 2.3 + q[1] / 3.1, j as f32 * 7.3, salt);
            let (drop, back) = match j {
                0 => (0.0, 0.0),
                1 => (0.3 + 1.3 * h(210), 0.25 * h(213)),
                _ => (2.5 + 3.5 * h(211), 0.3 + 1.6 * h(212)),
            };
            Vec3::new(q[0] - n[0] * back - o.x, y - drop, q[1] - n[1] * back - o.z)
        };
        let out = Vec3::new(n[0], 0.15, n[1]);
        let k = hash01(13, (a[0] * 7.0) as i32 as u32, (a[1] * 7.0) as i32 as u32);
        for j in 0..2 {
            let rgb = if j == 0 {
                look::summit::rock(p, 0.3 + 0.45 * k)
            } else {
                look::summit::rock(p, 0.05 + 0.35 * k)
            };
            lip.poly(
                &[row(a, j), row(b, j), row(b, j + 1), row(a, j + 1)],
                out,
                rgb,
            );
        }
    }
}

/// **The ground's underside by the holes**, dark, into the lid's own body:
/// the throat's slabs have slits between them, and with the ground not drawn
/// from below the sky showed through.
pub(super) fn backing(kit: &mut Kit, top: &Top, o: Vec3, p: &Palette) {
    // Just under the ground, so its edge does not stand out of the lip.
    let y = TOP - o.y - 0.02;
    let dark = look::summit::rock(p, 0.0).map(|v| v * 0.45);
    for (x, z) in [
        ([-90.0f32, 80.0f32], [470.0f32, 620.0f32]),
        ([-120.0, 50.0], [40.0, 130.0]),
    ] {
        top.rects(x, z, 16.0, |x, z| {
            let q = [(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])]
                .map(|(x, z)| Vec3::new(x - o.x, y, z - o.z));
            kit.poly(&q, -Vec3::Y, dark);
        });
    }
}

/// **Tufts and loose stones** by the walk: low enough to be walked through.
pub(super) fn scatter(kit: &mut Kit, top: &Top, o: Vec3, p: &Palette) {
    let y = TOP - o.y;
    const STEP: f32 = 1.8;
    let (x0, z0) = (-140.0f32, 440.0f32);
    for j in 0..110u32 {
        for i in 0..100u32 {
            let h = |salt: u32| hash01(17, i * 1009 + j, salt);
            let x = x0 + (i as f32 + h(1)) * STEP;
            let z = z0 + (j as f32 + h(2)) * STEP;
            if !top.solid_round(x, z, 0.5) {
                continue;
            }
            // Thinner away from the walk.
            let far = (x - SUMMIT[0]).hypot(z - SUMMIT[1]);
            if h(3) < smooth((far - 45.0) / 50.0) {
                continue;
            }
            let g = ground_at(x, z);
            let turf = look::summit::turfness(g);
            let base = Vec3::new(x - o.x, y, z - o.z);
            if turf > 0.55 && h(4) < 0.5 {
                let tall = 0.12 + 0.28 * h(5) * h(5);
                let dry = (g.broad - 0.45) * 2.5 + 0.4 * (h(6) - 0.5);
                for k in 0..4u32 {
                    let a = std::f32::consts::TAU * (k as f32 + h(7)) / 4.0;
                    let out = Vec3::new(a.cos(), 0.0, a.sin());
                    let side = Vec3::new(-out.z, 0.0, out.x) * 0.045;
                    let foot = base + out * 0.07;
                    let tip = base + out * (0.12 + 0.2 * h(8 + k)) + Vec3::Y * tall;
                    for face in [out, -out] {
                        kit.poly_lit(
                            &[foot - side, foot + side, tip],
                            face,
                            Vec3::Y,
                            look::summit::blade(p, dry, k % 2 == 0),
                        );
                    }
                }
            } else if turf < 0.5 && h(9) < 0.3 {
                let r = 0.1 + 0.4 * h(10) * h(10);
                let tall = r * (0.35 + 0.35 * h(11));
                let ring: [Vec3; 5] = std::array::from_fn(|k| {
                    let a = std::f32::consts::TAU * (k as f32 + 0.7 * h(12 + k as u32)) / 5.0;
                    base + Vec3::new(a.cos(), 0.0, a.sin()) * r * (0.7 + 0.6 * h(20 + k as u32))
                });
                let apex = base + Vec3::new(r * (h(30) - 0.5), tall, r * (h(31) - 0.5));
                for k in 0..5 {
                    let (a, b) = (ring[k], ring[(k + 1) % 5]);
                    let out = (a + b) * 0.5 - base + Vec3::Y * r;
                    kit.poly(&[a, b, apex], out, look::summit::pebble(p, h(32)));
                }
            }
        }
    }
}

/// Is a point in the way of the mountain, seen from the exit or the spur?
pub(super) fn in_the_view(x: f32, z: f32) -> bool {
    VIEWS.iter().any(|v| {
        let bearing = |q: [f32; 2]| (q[1] - v[1]).atan2(v[0] - q[0]);
        let (lo, hi) = (bearing(FRAME[0]), bearing(FRAME[1]));
        let a = bearing([x, z]);
        a > lo.min(hi) && a < lo.max(hi)
    })
}

/// **Does anything of the Shelf's stand within `r` metres** of a point of
/// the lid: a tumble rock, a hummock, a slab, the peg? No tree is drawn
/// through one. (Its mountain is the boxes too, and takes no tree either.)
pub(super) fn shelf_stands(x: f32, z: f32, r: f32) -> bool {
    static FEET: std::sync::OnceLock<Vec<[f32; 4]>> = std::sync::OnceLock::new();
    let feet = FEET.get_or_init(|| {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let mut out = Vec::new();
        for (_, part) in sim::shelf::parts() {
            let moving = part.drifts.iter().map(|d| d.solid);
            for s in part.solids.iter().copied().chain(moving) {
                out.push([f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)]);
            }
        }
        out
    });
    feet.iter()
        .any(|b| x > b[0] - r && x < b[1] + r && z > b[2] - r && z < b[3] + r)
}

/// **What a near rim tree is to be** at a point: its height, or nothing where
/// no tree may stand (over a hole, on the walk, in a rock, or hiding the
/// mountain). `k` is the tree's own number, 0..1.
pub(super) fn near_tree(top: &Top, x: f32, z: f32, k: f32) -> Option<f32> {
    if !top.solid_round(x, z, 2.5) || to_a_hole(x, z) < 4.0 || shelf_stands(x, z, 3.0) {
        return None;
    }
    if WAY
        .windows(2)
        .any(|w| to_segment([x, z], cm(w[0]), cm(w[1])) < 9.0)
    {
        return None;
    }
    if boulders().any(|r| {
        (x - r.x as f32 / 100.0).hypot(z - r.z as f32 / 100.0) < r.low as f32 / 100.0 + 2.0
    }) {
        return None;
    }
    if in_the_view(x, z) {
        // Only scrub, and little of it.
        return (k < 0.18).then_some(0.7 + 4.0 * k);
    }
    (k < 0.7).then_some(3.5 + 8.0 * k * k)
}

/// **A mountain pine**: a bent trunk and ragged skirts of needles, each skirt
/// a ring of boughs of its own length, dark under and paler on top. Made to be
/// stood next to.
pub(super) fn pine(kit: &mut Kit, base: Vec3, h: f32, lean: Vec3, seed: u32, p: &Palette) {
    let k = |a: u32, b: u32| hash01(seed, a, 220 + b);
    let tone = k(0, 0);
    let top = |f: f32| base + lean * f * f + Vec3::Y * h * f;
    let r0 = 0.05 + h * 0.028;
    let mid = top(0.45) + Vec3::new(k(0, 1) - 0.5, 0.0, k(0, 2) - 0.5) * h * 0.05;
    let bark = look::summit::bark(p, k(0, 3));
    kit.tube(
        base - Vec3::Y * 0.2,
        mid,
        r0 * 1.25,
        r0 * 0.7,
        7,
        bark,
        None,
    );
    kit.tube(mid, top(0.9), r0 * 0.7, r0 * 0.2, 5, bark, None);
    let skirts = (3.0 + h * 0.55) as u32;
    let wide = h * (0.2 + 0.1 * k(0, 4));
    for s in 0..skirts {
        let f = s as f32 / skirts as f32;
        let at = 0.2 + 0.76 * f;
        let reach = wide * (1.0 - 0.82 * f) * (0.8 + 0.4 * k(s, 5));
        let crown = top(at + 0.62 / skirts as f32 + 0.04);
        let mid = top(at);
        let boughs = 7 + (3.0 * (1.0 - f)) as u32;
        let turn = k(s, 6) * std::f32::consts::TAU;
        let bough = |b: u32, long: f32| {
            let a = turn + std::f32::consts::TAU * b as f32 / (boughs * 2) as f32;
            let droop = 0.1 + 0.22 * k(s * 31 + b, 7);
            mid + Vec3::new(a.cos(), -droop, a.sin()) * reach * long
        };
        for b in 0..boughs * 2 {
            // Points and notches by turns, none the same length.
            let long = |b: u32| {
                let b = b % (boughs * 2);
                let j = k(s * 31 + b, 8);
                if b % 2 == 0 {
                    0.85 + 0.4 * j
                } else {
                    0.45 + 0.25 * j
                }
            };
            let (a, c) = (bough(b, long(b)), bough(b + 1, long(b + 1)));
            let out = (a + c) * 0.5 - mid;
            let shade = k(s * 31 + b, 9);
            kit.poly(
                &[crown, a, c],
                out + Vec3::Y * reach,
                look::summit::needle(p, 0.45 + 0.55 * shade, tone),
            );
            kit.poly(
                &[mid - Vec3::Y * reach * 0.05, a, c],
                -Vec3::Y,
                look::summit::needle(p, 0.05 + 0.15 * shade, tone),
            );
        }
    }
    let tip = top(1.0) + Vec3::Y * h * 0.04;
    for b in 0..4u32 {
        let ring = |b: u32| {
            let a = std::f32::consts::TAU * b as f32 / 4.0;
            top(0.9) + Vec3::new(a.cos(), 0.0, a.sin()) * wide * 0.14
        };
        let (a, c) = (ring(b), ring(b + 1));
        kit.poly(
            &[tip, a, c],
            (a + c) * 0.5 - top(0.9) + Vec3::Y * 0.3,
            look::summit::needle(p, 0.7, tone),
        );
    }
}

// ---------------------------------------------------------------------------
// Seen only from above

/// **The mesh of all that is seen only from over the lid's underside**: the
/// ground, the pines by the walks, the tufts and stones. The lid's own meshes
/// are never culled from the cave, so this is one of its own, drawn when the
/// camera is over the underside and not before.
/// The number is how far over the lid's underside the entity's own middle is.
#[derive(Component)]
pub struct OnTheLid(pub f32);

/// **The lid drawn**: its underside and face, what hangs and grows, and the
/// third mesh, hidden until the camera is over the underside. `middle` is the
/// box's, about the map's origin.
#[allow(clippy::too_many_arguments)]
pub fn draw_lid(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    solid: &Solid,
    offset: Vec3,
    under: crate::arenas::Under,
    paint: &Handle<crate::paint::Paint>,
    p: &Palette,
) -> Entity {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let min = Vec3::new(f(solid.min.x), f(solid.min.y), f(solid.min.z)) - offset;
    let max = Vec3::new(f(solid.max.x), f(solid.max.y), f(solid.max.z)) - offset;
    let (size, at) = (max - min, (min + max) * 0.5);
    let seed = super::seed_of(at, size);
    let (body, relief, above) =
        super::build_all(super::Form::Lid, size, seed, solid.material, p, true)
            .expect("the lid is a form");
    let lid = crate::arenas::put(
        commands,
        under,
        (
            Mesh3d(meshes.add(crate::stream::drawn_only(body))),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(at + offset),
        ),
    );
    let mut child = |mesh: Mesh| {
        commands
            .spawn((
                Mesh3d(meshes.add(crate::stream::drawn_only(mesh))),
                MeshMaterial3d(paint.clone()),
                Transform::default(),
                bevy::pbr::NotShadowCaster,
                ChildOf(lid),
            ))
            .id()
    };
    if let Some(relief) = relief {
        child(relief);
    }
    // What was drawn of the lid's top is the bowl's ground now
    // (`sim::underfall::bowl`): the roof ends under it and is not dressed.
    drop(above);
    lid
}

/// Show [`OnTheLid`] by the camera's height against the lid's underside.
pub fn show_the_top(
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut tops: Query<(&GlobalTransform, &mut Visibility, &OnTheLid)>,
) {
    let Ok(eye) = camera.single() else {
        return;
    };
    for (at, mut shown, on) in &mut tops {
        let want = if eye.translation().y > at.translation().y - on.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        shown.set_if_neq(want);
    }
}

// ---------------------------------------------------------------------------
// The rocks

/// Which of the summit's own rocks a solid is.
pub enum Rock {
    /// A slab of the spur.
    Spur,
    /// A boulder by the rim.
    Boulder,
    /// The first course of a horn of the mountain, which draws the whole horn
    /// (0 the tall one, 1 the short).
    Horn(usize),
    /// Another course of the mountain, drawn with its horn.
    Course,
}

/// The courses of each horn in [`horn_rows`].
const HORNS: [std::ops::Range<usize>; 2] = [0..TALL, TALL..PEAK.len()];

/// **Is this solid one of the summit's rocks?**
pub fn rock_of(s: &Solid) -> Option<Rock> {
    if s.material != Material::Rock {
        return None;
    }
    let same = |a: Solid| a.min == s.min && a.max == s.max;
    if SPUR.iter().any(|b| same(slab_solid(b))) {
        return Some(Rock::Spur);
    }
    if boulders().any(|b| same(boulder_solid(b))) {
        return Some(Rock::Boulder);
    }
    // The boulders filling the notches between the horns' feet are the
    // mountain's own rock, drawn with the tall horn ([`notches`]).
    if NOTCH.iter().any(|k| same(course_solid(k))) {
        return Some(Rock::Course);
    }
    let i = horn_rows().iter().position(|b| same(course_solid(b)))?;
    Some(match HORNS.iter().position(|h| h.start == i) {
        Some(h) => Rock::Horn(h),
        None => Rock::Course,
    })
}

/// **One of the summit's rocks, drawn**, about its middle `at` (less
/// `offset`, the map's origin); `None` for a course drawn with its horn.
pub fn draw(
    rock: Rock,
    solid: &Solid,
    height: f32,
    at: Vec3,
    offset: Vec3,
    p: &Palette,
) -> Option<Mesh> {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let seed = super::seed_of(Vec3::new(at.x.round(), 0.0, at.z.round()), Vec3::ZERO);
    match (rock, solid.shape) {
        (Rock::Horn(h), _) => Some(horn(h, at + offset, p)),
        (Rock::Boulder, sim::arena::Shape::Round { bottom, top, .. }) => {
            if solid.min == boulder_solid(&BROKEN[0]).min {
                Some(offer_rock((f(bottom), f(top)), height, seed, p))
            } else {
                Some(boulder((f(bottom), f(top)), height, seed, p))
            }
        }
        (
            Rock::Spur,
            sim::arena::Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            },
        ) => {
            let own = Vec3::new(f(half) * 2.0, height, f(half_wide) * 2.0);
            let mut mesh = spur(own, seed, p);
            super::turn(&mut mesh, f(cos), f(sin));
            Some(mesh)
        }
        _ => None,
    }
}

/// One faceted triangle of the summit's rock.
fn facet(kit: &mut Kit, q: [Vec3; 3], out: Vec3, rgb: [f32; 3]) {
    kit.poly(&q, out, rgb);
}

/// **A boulder by the rim**, about its own middle: broken faces of the one
/// rock, its top flat at the solid's top with turf in its hollows, never wider
/// than the solid by more than a few centimetres.
pub fn boulder(radii: (f32, f32), height: f32, seed: u32, p: &Palette) -> Mesh {
    let (bottom, top) = radii;
    let sides = ((bottom.max(top) * 4.0) as usize).clamp(9, 22);
    const ROWS: usize = 4;
    let k = |a: usize, b: usize, c: u32| hash01(seed, (a * 37 + b) as u32, 230 + c);
    let point = |j: usize, i: usize| -> Vec3 {
        let i = i % sides;
        let t = j as f32 / ROWS as f32;
        let turn = if j == 0 || j == ROWS {
            0.0
        } else {
            0.6 * (k(j, i, 0) - 0.5)
        };
        let a = std::f32::consts::TAU * (i as f32 + turn) / sides as f32;
        let r = (bottom + (top - bottom) * t) * (0.91 + 0.12 * k(j, i, 1));
        let r = if j == ROWS { r.min(top) } else { r };
        let dy = if j == 0 || j == ROWS {
            0.0
        } else {
            0.5 * (k(j, i, 2) - 0.5)
        };
        let y = -height * 0.5 + height * (t + dy / ROWS as f32);
        Vec3::new(a.cos() * r, y, a.sin() * r)
    };
    let mut kit = Kit::new();
    for j in 0..ROWS {
        for i in 0..sides {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let out = Vec3::new(q[0].x + q[1].x, 0.0, q[0].z + q[1].z);
            // Faces two and three facets wide, not a tile each.
            let broad = k(j / 2, i / 2, 3);
            let tris = if k(j, i, 4) < 0.5 {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 1, 3], [1, 2, 3]]
            };
            for (n, t) in tris.iter().enumerate() {
                let tone = 0.28 + 0.45 * broad + 0.16 * k(j, i, 5 + n as u32);
                facet(&mut kit, t.map(|v| q[v]), out, look::summit::rock(p, tone));
            }
        }
    }
    let crown = Vec3::new(0.0, height * 0.5, 0.0);
    let turfed = k(9, 99, 7) < 0.35;
    let inner = |i: usize| {
        let i = i % sides;
        let q = point(ROWS, i);
        let s = 0.25 + 0.55 * k(9, i, 8);
        Vec3::new(q.x * s, q.y, q.z * s)
    };
    for i in 0..sides {
        let (a, b) = (point(ROWS, i), point(ROWS, i + 1));
        let (ia, ib) = (inner(i), inner(i + 1));
        let stone = look::summit::rock(p, 0.55 + 0.25 * k(9, i / 2, 9));
        facet(&mut kit, [a, b, ib], Vec3::Y, stone);
        facet(&mut kit, [a, ib, ia], Vec3::Y, stone);
        let middle = if turfed {
            look::summit::ground(
                p,
                Ground {
                    broad: 0.4,
                    patch: 0.35 + 0.2 * k(9, i, 10),
                    fine: 0.5,
                    bare: 0.05,
                },
            )
        } else {
            stone
        };
        facet(&mut kit, [ia, ib, crown], Vec3::Y, middle);
    }
    kit.build()
}

/// Which way [`offer_rock`]'s worn face looks: from the rock toward where the
/// climb comes out ([`VIEWS`]), radians from `+x` toward `+z`.
fn offer_faces() -> f32 {
    let r = BROKEN[0];
    (VIEWS[0][1] - r.z as f32 / 100.0).atan2(VIEWS[0][0] - r.x as f32 / 100.0)
}

/// **The rock that offers a first class** (`sim::underfall::step_up`): the
/// first broken rock, unlike the other two. Split from the crown down and worn
/// smooth on the face toward the way out, with five old marks in it, one in
/// each mover's colour, in the order they are offered. Inside its solid but
/// for the few centimetres a mark stands proud.
fn offer_rock(radii: (f32, f32), height: f32, seed: u32, p: &Palette) -> Mesh {
    use std::f32::consts::{PI, TAU};
    let (bottom, top) = radii;
    let face = offer_faces();
    const ROWS: usize = 5;
    // Where the split runs, round from the middle of the worn face.
    let split = 7f32.to_radians();
    let k = |a: usize, b: usize, c: u32| hash01(seed, (a * 61 + b) as u32, 250 + c);
    // Angles from the face's middle, going round: the split's two lips and
    // its root among them.
    let mut turns: Vec<f32> = (0..30)
        .map(|i| -PI + TAU * i as f32 / 30.0)
        .filter(|a| (a - split).abs() > 9f32.to_radians())
        .collect();
    turns.extend([-6f32, 0.0, 6.0].map(|d| split + d.to_radians()));
    turns.sort_by(f32::total_cmp);
    let n = turns.len();
    let root = turns
        .iter()
        .position(|a| (a - split).abs() < 1e-4)
        .expect("put there");
    let worn = |a: f32| a.abs() < 66f32.to_radians();
    // The cone's own radius, `t` of the way up.
    let cone = |t: f32| bottom + (top - bottom) * t;
    let point = |j: usize, i: usize| -> Vec3 {
        let i = i % n;
        let t = j as f32 / ROWS as f32;
        let mut a = turns[i];
        let mut r = cone(t);
        if !worn(a) && j != ROWS {
            r *= 0.9 + 0.12 * k(j, i, 1);
        }
        // The split: its root far in, widening and wandering as it climbs.
        if i == root {
            r *= 0.9 - 0.34 * t;
        }
        if i.abs_diff(root) <= 1 {
            a += 0.07 * (k(j, 0, 2) - 0.5);
        }
        let y = -height * 0.5 + height * t;
        let y = if i == root && j == ROWS { y - 0.3 } else { y };
        let at = face + a;
        Vec3::new(at.cos() * r, y, at.sin() * r)
    };
    let mut kit = Kit::new();
    for j in 0..ROWS {
        for (i, &turn) in turns.iter().enumerate() {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let out = Vec3::new(q[0].x + q[1].x, 0.0, q[0].z + q[1].z);
            let inside = i == root || (i + 1) % n == root;
            let tone = if inside {
                0.02
            } else if worn(turn) {
                // Paler, and in broad sweeps: a face that hands have been on.
                0.62 + 0.16 * k(j / 2, i / 3, 3)
            } else {
                0.28 + 0.45 * k(j / 2, i / 2, 3) + 0.16 * k(j, i, 5)
            };
            let rgb = look::summit::rock(p, tone);
            facet(&mut kit, [q[0], q[1], q[2]], out, rgb);
            facet(&mut kit, [q[0], q[2], q[3]], out, rgb);
        }
    }
    let crown = Vec3::new(0.0, height * 0.5, 0.0);
    for i in 0..n {
        let (a, b) = (point(ROWS, i), point(ROWS, i + 1));
        let inside = i == root || (i + 1) % n == root;
        let tone = if inside {
            0.02
        } else {
            0.5 + 0.25 * k(9, i / 2, 9)
        };
        facet(
            &mut kit,
            [a, b, crown],
            Vec3::Y,
            look::summit::rock(p, tone),
        );
    }

    // **The five marks**: a long worn patch each, in a dark bed so the colour
    // is read from across the top. A point on the face, `a` round and `y` up.
    let on_face = |a: f32, y: f32, proud: f32| -> Vec3 {
        let t = (y / height + 0.5).clamp(0.0, 1.0);
        let at = face + a;
        let r = cone(t) + proud;
        Vec3::new(at.cos() * r, y, at.sin() * r)
    };
    // The lid's top is above the solid's foot: the part that shows.
    let ground = TOP - (BROKEN[0].foot as f32 / 100.0 + height * 0.5);
    let shows = height * 0.5 - ground;
    for (m, (&class, round)) in sim::class::MOVERS
        .iter()
        // Left to right as they are seen, in the order of the keys.
        .zip([46f32, 25.0, -12.0, -32.0, -52.0])
        .enumerate()
    {
        let mid = round.to_radians();
        let lean = 0.05 * (k(m, 1, 11) - 0.5);
        let (low, high) = (
            ground + shows * (0.16 + 0.1 * k(m, 2, 11)),
            ground + shows * (0.82 + 0.1 * k(m, 3, 11)),
        );
        // Half-widths up the mark, metres: rounded, and no two alike.
        const WIDE: [f32; 6] = [0.04, 0.11, 0.14, 0.12, 0.09, 0.03];
        // Old paint in stone, and the top is bright: deeper than the class
        // colour, or it washes out to the rock's own tan.
        let rgb = look::class::colour(class).map(|v| v.powf(1.5) * 0.72);
        let stone = look::summit::rock(p, 0.6);
        for (bed, proud, colour) in [
            (0.07, 0.015, look::summit::rock(p, 0.05)),
            (0.0, 0.035, rgb),
        ] {
            let edge = |j: usize, side: f32| {
                let t = j as f32 / 5.0;
                let y = low + (high - low) * t + bed * (t * 2.0 - 1.0);
                let half = WIDE[j] * (0.8 + 0.4 * k(m, j, 12)) + bed * 0.7;
                let a = mid + lean * (t - 0.5) + side * half / cone(0.7);
                on_face(a, y, proud)
            };
            let paint = bed == 0.0;
            for j in 0..5 {
                let q = [
                    edge(j, -1.0),
                    edge(j, 1.0),
                    edge(j + 1, 1.0),
                    edge(j + 1, -1.0),
                ];
                let out = on_face(mid, 0.0, 1.0);
                let out = Vec3::new(out.x, 0.0, out.z);
                // Worn: the stone shows through, more in some facets
                // than in others, and most where hands reach the top of it.
                for (t, tri) in [[0, 1, 2], [0, 2, 3]].iter().enumerate() {
                    let gone = if paint {
                        0.45 * k(m, j * 2 + t, 13) + if j == 4 { 0.2 } else { 0.0 }
                    } else {
                        0.0
                    };
                    let shown = look::tint::mix(colour, stone, gone);
                    facet(&mut kit, tri.map(|v| q[v]), out, shown);
                }
            }
        }
    }
    kit.build()
}

/// **A slab of the spur**, square to its own axes (the caller turns it): a
/// flat walking top over its whole box but for a few centimetres at the edge,
/// and broken rock drawn in underneath.
pub fn spur(size: Vec3, seed: u32, p: &Palette) -> Mesh {
    spur_in(size, seed, |tone| look::summit::rock(p, tone))
}

/// [`spur`] in another stone: `rock` is its colour by tone, 0 to 1.
pub(super) fn spur_in(size: Vec3, seed: u32, rock: impl Fn(f32) -> [f32; 3]) -> Mesh {
    let (hx, hz, hy) = (size.x * 0.5, size.z * 0.5, size.y * 0.5);
    let k = |a: usize, b: u32| hash01(seed, a as u32, 240 + b);
    // The plan: the box's rim, walked round in short steps, corners just
    // taken off.
    let mut rim: Vec<Vec3> = Vec::new();
    let c = 0.2f32;
    let corners = [
        [-hx + c, -hz],
        [hx - c, -hz],
        [hx, -hz + c],
        [hx, hz - c],
        [hx - c, hz],
        [-hx + c, hz],
        [-hx, hz - c],
        [-hx, -hz + c],
    ];
    for i in 0..corners.len() {
        let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = (len / 0.8).ceil().max(1.0) as usize;
        for t in 0..n {
            let f = t as f32 / n as f32;
            rim.push(Vec3::new(
                a[0] + (b[0] - a[0]) * f,
                0.0,
                a[1] + (b[1] - a[1]) * f,
            ));
        }
    }
    let n = rim.len();
    let drop = (size.y * 0.4).min(1.0);
    let row = |j: usize, i: usize| -> Vec3 {
        let i = i % n;
        let q = rim[i];
        match j {
            0 => {
                let s = 1.0 - 0.06 * k(i, 1) / q.length().max(1.0);
                Vec3::new(q.x * s, hy, q.z * s)
            }
            1 => {
                let s = 0.95 + 0.07 * k(i, 2);
                Vec3::new(q.x * s, hy - drop * (0.6 + 0.8 * k(i, 3)), q.z * s)
            }
            _ => {
                let s = 0.45 + 0.35 * k(i / 2, 4);
                Vec3::new(q.x * s, -hy * (0.7 + 0.3 * k(i, 5)), q.z * s)
            }
        }
    };
    let mut kit = Kit::new();
    let middle = Vec3::new(0.0, hy, 0.0);
    let foot = Vec3::new(0.0, -hy, 0.0);
    for i in 0..n {
        let out = (rim[i] + rim[(i + 1) % n]) * 0.5;
        let broad = k(i / 3, 6);
        for j in 0..2 {
            let q = [row(j, i), row(j, i + 1), row(j + 1, i + 1), row(j + 1, i)];
            let tone = |m: u32| 0.3 + 0.35 * broad + 0.2 * k(i * 2 + j, m) - 0.12 * j as f32;
            facet(&mut kit, [q[0], q[1], q[2]], out, rock(tone(7)));
            facet(&mut kit, [q[0], q[2], q[3]], out, rock(tone(8)));
        }
        facet(
            &mut kit,
            [row(2, i), row(2, i + 1), foot],
            out - Vec3::Y,
            rock(0.1),
        );
        // The top: an inner ring, so the middle is not one fan of long thin
        // faces.
        let inner = |i: usize| {
            let q = row(0, i);
            Vec3::new(q.x * 0.55, hy, q.z * 0.55)
        };
        let (a, b) = (row(0, i), row(0, i + 1));
        let (ia, ib) = (inner(i), inner(i + 1));
        let tone = |m: u32| rock(0.55 + 0.3 * k(i / 2, m));
        facet(&mut kit, [a, b, ib], Vec3::Y, tone(9));
        facet(&mut kit, [a, ib, ia], Vec3::Y, tone(9));
        facet(&mut kit, [ia, ib, middle], Vec3::Y, tone(10));
    }
    kit.build()
}

/// A horn's line: at each height `[y, x, z, r]`, map metres.
fn profile(horn: usize) -> Vec<[f32; 4]> {
    let m = |v: i32| v as f32 / 100.0;
    let c = &horn_rows()[HORNS[horn].clone()];
    let first = c[0];
    let mut out = vec![[m(first.foot), m(first.x), m(first.z), m(first.low)]];
    // At the ground it is as wide as what stops a body there.
    out.push([TOP + 7.0, m(first.x), m(first.z), m(first.low) * 0.96]);
    for b in c {
        let y = (m(b.foot) + m(b.top)) * 0.5 + 2.0;
        out.push([y, m(b.x), m(b.z), (m(b.low) + m(b.high)) * 0.46]);
    }
    let last = c[c.len() - 1];
    out.push([m(last.top), m(last.x), m(last.z), 1.0]);
    out
}

fn along(line: &[[f32; 4]], y: f32) -> [f32; 4] {
    let k = line.partition_point(|q| q[0] <= y).clamp(1, line.len() - 1);
    let (a, b) = (line[k - 1], line[k]);
    let f = ((y - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f)
}

/// Noise round a horn: `turns` features to a circuit, `a` the bearing, `y`
/// the height, `stretch` metres to a feature going up.
fn round_noise(seed: u32, a: f32, y: f32, turns: f32, stretch: f32, salt: u32) -> f32 {
    let f = turns / std::f32::consts::TAU;
    vnoise(
        seed,
        a.cos() * f * 2.0 + y / stretch + 20.0,
        a.sin() * f * 2.0 + y / (stretch * 1.7) + 20.0,
        salt,
    )
}

/// The rows of a horn's mesh are this far apart or a little less, metres.
const RISE_STEP: f32 = 3.0;

/// A horn's own noise.
fn horn_seed(horn: usize) -> u32 {
    41 + horn as u32 * 97
}

/// How far out the rock stands at a bearing, 0 a gully to 1 a ridge.
fn ridge(seed: u32, a: f32, y: f32) -> f32 {
    let warp = a + 0.9 * (round_noise(seed, a, y, 3.0, 46.0, 250) - 0.5);
    let fold = |n: f32| 1.0 - (2.0 * n - 1.0).abs();
    let big = fold(round_noise(seed, warp, y * 0.25, 5.0, 40.0, 251));
    let small = fold(round_noise(seed, warp, y * 0.5, 13.0, 30.0, 252));
    0.7 * big * big + 0.3 * small
}

/// The mountain's colour on a face: `a` the bearing it looks, `y` its height,
/// `g` its ridge, `foot` the horn's foot, `jit` 0..1 its own.
fn face_colour(p: &Palette, seed: u32, a: f32, y: f32, g: f32, foot: f32, jit: f32) -> [f32; 3] {
    let horizon = look::skies::of(ArenaId::UNDERFALL).resolved().horizon;
    let air = 0.22 - 0.14 * smooth((y - foot) / 70.0);
    // Streaks down the fall of the slope.
    let streak = round_noise(seed, a, y * 0.12, 17.0, 9.0, 257);
    let tone = -0.05 + 0.65 * g + 0.5 * (streak - 0.5) + 0.12 * jit;
    look::summit::far_rock(p, tone, horizon, air)
}

/// Sides round a notch's boulder: facets about as broad as the horns' near
/// their feet.
const NOTCH_SIDES: usize = 20;
/// How far inside its solid a notch's face is broken, metres, at most.
const NOTCH_BITE: f32 = 0.35;
/// How far under its solid's top a notch's broken head may dip, metres: it is
/// 11 m up, where nobody stands, and a level rim read as a wall.
const NOTCH_DIP: f32 = 1.5;

/// **The boulders in the notches between the two horns' feet**
/// (`sim::shelf::peak::NOTCH`), as the mountain's own rock: the horns' rows,
/// facets and colours, so that each face takes the colour of the horn it
/// meets. Never outside its solid; `centre` as for [`horn`].
fn notches(kit: &mut Kit, centre: Vec3, p: &Palette) {
    let lines = [profile(0), profile(1)];
    let (y0, y1) = (lines[0][0][0], lines[0][lines[0].len() - 1][0]);
    let step = (y1 - y0) / ((y1 - y0) / RISE_STEP).ceil();
    for (n, k) in NOTCH.iter().enumerate() {
        let m = |v: i32| v as f32 / 100.0;
        let (mid_x, mid_z) = (m(k.x), m(k.z));
        let (foot, top, low, high) = (m(k.foot), m(k.top), m(k.low), m(k.high));
        let seed = 331 + n as u32 * 59;
        let h = |j: usize, i: usize, s: u32| hash01(seed, (j * 61 + i) as u32, 270 + s);
        // The levels under the head, then the head.
        let rows = ((top - NOTCH_DIP - foot) / step).floor() as usize + 1;
        let point = |j: usize, i: usize| -> Vec3 {
            let i = i % NOTCH_SIDES;
            let head = j == rows;
            let loose = if j == 0 { 0.0 } else { 1.0 };
            let y = if head {
                top - NOTCH_DIP * h(j, i, 0)
            } else {
                foot + j as f32 * step + loose * 0.5 * (h(j, i, 1) - 0.5)
            };
            let a = std::f32::consts::TAU * (i as f32 + loose * 0.4 * (h(j, i, 2) - 0.5))
                / NOTCH_SIDES as f32;
            let r = low + (high - low) * ((y - foot) / (top - foot)).clamp(0.0, 1.0);
            let r = r - loose * NOTCH_BITE * h(j, i, 3);
            Vec3::new(mid_x + r * a.cos(), y, mid_z + r * a.sin())
        };
        let mut face = |q: [Vec3; 3], out: Vec3, jit: f32| {
            let at = (q[0] + q[1] + q[2]) / 3.0;
            // The horn whose face is nearest: its ridges run on over this.
            let off = |h: usize| {
                let l = along(&lines[h], at.y);
                (at.x - l[1]).hypot(at.z - l[2]) - l[3]
            };
            let near = usize::from(off(1) < off(0));
            let l = along(&lines[near], at.y);
            let g = ridge(horn_seed(near), (at.z - l[2]).atan2(at.x - l[1]), at.y);
            let rgb = face_colour(
                p,
                horn_seed(near),
                out.z.atan2(out.x),
                at.y,
                g,
                lines[near][0][0],
                jit,
            );
            facet(kit, q.map(|v| v - centre), out, rgb);
        };
        for j in 0..rows {
            for i in 0..NOTCH_SIDES {
                let q = [
                    point(j, i),
                    point(j, i + 1),
                    point(j + 1, i + 1),
                    point(j + 1, i),
                ];
                let mid = (q[0] + q[2]) * 0.5;
                let out = Vec3::new(mid.x - mid_x, 0.0, mid.z - mid_z).normalize() + Vec3::Y * 0.1;
                let tris = if h(j, i, 4) < 0.5 {
                    [[0, 1, 2], [0, 2, 3]]
                } else {
                    [[0, 1, 3], [1, 2, 3]]
                };
                for (t, tri) in tris.iter().enumerate() {
                    face(tri.map(|v| q[v]), out, h(j, i, 5 + t as u32));
                }
            }
        }
        // The head: broken in to a low crown, never over the solid's top.
        let crown = Vec3::new(mid_x, top - 0.4, mid_z);
        let inner = |i: usize| {
            let i = i % NOTCH_SIDES;
            let q = point(rows, i).lerp(crown, 0.35 + 0.3 * h(9, i, 7));
            Vec3::new(q.x, top - 1.2 * h(9, i, 8), q.z)
        };
        for i in 0..NOTCH_SIDES {
            let (a, b) = (point(rows, i), point(rows, i + 1));
            let (ia, ib) = (inner(i), inner(i + 1));
            face([a, b, ib], Vec3::Y, h(9, i, 9));
            face([a, ib, ia], Vec3::Y, h(9, i, 10));
            face([ia, ib, crown], Vec3::Y, h(9, i, 11));
        }
    }
}

/// **A horn of the mountain**, about the middle of its first course: ridges
/// and gullies running down it, shoulders breaking out of it, nothing level,
/// with the air's colour over it, most at its foot.
pub fn horn(horn: usize, centre: Vec3, p: &Palette) -> Mesh {
    const ROUND: usize = 44;
    let line = profile(horn);
    let (y0, y1) = (line[0][0], line[line.len() - 1][0]);
    let rows = ((y1 - y0) / RISE_STEP).ceil() as usize;
    let seed = horn_seed(horn);
    let point = |j: usize, i: usize| -> (Vec3, f32) {
        let i = i % ROUND;
        let h = |s: u32| hash01(seed, (j * 131 + i) as u32, s);
        let y = (y0 + j as f32 * (y1 - y0) / rows as f32).min(y1);
        // Off the foot and the summit, no vertex keeps its level.
        let free = smooth((y - TOP - 1.0) / 18.0);
        let loose = if j == 0 || j == rows { 0.0 } else { 1.0 };
        let y = y + loose * free * RISE_STEP * 0.9 * (h(253) - 0.5);
        let a = std::f32::consts::TAU * (i as f32 + 0.5 * free * (h(254) - 0.5)) / ROUND as f32;
        let q = along(&line, y);
        let g = ridge(seed, a, y);
        let mut shape = 0.62 + 0.62 * g + 0.14 * (h(255) - 0.5);
        // The Hanging Stair hangs off the tall horn's east face, placed by
        // the courses' own radius: there the rock stays just inside it.
        if horn == 0 {
            let east = smooth((a.cos() - 0.3) / 0.25);
            shape += (shape.clamp(0.86, 0.97) - shape) * east;
        }
        let r = q[3] * (1.0 + free * (shape - 1.0)) * (1.0 + 0.04 * (h(256) - 0.5));
        (
            Vec3::new(q[1] + r * a.cos(), y, q[2] + r * a.sin()) - centre,
            g,
        )
    };
    let mut kit = Kit::new();
    let face = |kit: &mut Kit, q: [Vec3; 3], out: Vec3, g: f32, s: u32| {
        let mid = (q[0] + q[1] + q[2]) / 3.0 + centre;
        let jit = hash01(seed, s, 258);
        let rgb = face_colour(p, seed, out.z.atan2(out.x), mid.y, g, y0, jit);
        facet(kit, q, out, rgb);
    };
    for j in 0..rows {
        for i in 0..ROUND {
            let c = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let q = c.map(|v| v.0);
            let g = (c[0].1 + c[1].1 + c[2].1 + c[3].1) * 0.25;
            let mid = along(&line, (q[0].y + q[2].y) * 0.5 + centre.y);
            let axis = Vec3::new(mid[1] - centre.x, 0.0, mid[2] - centre.z);
            let out = ((q[0] + q[2]) * 0.5 - axis) * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * 4.0;
            let s = (j * ROUND + i) as u32;
            let tris = if hash01(seed, s, 259) < 0.5 {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 1, 3], [1, 2, 3]]
            };
            for t in tris {
                face(&mut kit, t.map(|v| q[v]), out, g, s);
            }
        }
    }
    // ---- Shoulders: lesser points breaking out of its flanks --------------
    for n in 0..5u32 {
        let h = |s: u32| hash01(seed, n, 260 + s);
        let a = std::f32::consts::TAU * (n as f32 + 0.7 * h(0)) / 5.0;
        let y = y0 + (y1 - y0) * (0.18 + 0.45 * h(1));
        let q = along(&line, y);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        // None through the stair.
        if horn == 0 && a.cos() > 0.0 {
            continue;
        }
        let at = Vec3::new(q[1], y, q[2]) - centre + out * q[3] * 0.7;
        let r = q[3] * (0.3 + 0.2 * h(2));
        let apex = at + out * r * 0.4 + Vec3::Y * r * (1.3 + 0.9 * h(3));
        const SIDES: usize = 9;
        let ring: [Vec3; SIDES] = std::array::from_fn(|k| {
            let b = std::f32::consts::TAU * k as f32 / SIDES as f32;
            let w = hash01(seed, n * 16 + k as u32, 266);
            at + Vec3::new(b.cos(), 0.0, b.sin()) * r * (0.6 + 0.7 * w) - Vec3::Y * r * (0.8 + w)
        });
        for k in 0..SIDES {
            let (u, v) = (ring[k], ring[(k + 1) % SIDES]);
            let way = (u + v) * 0.5 - at + Vec3::Y * r * 0.5;
            let g = 0.25 + 0.6 * hash01(seed, n * 16 + k as u32, 267);
            face(&mut kit, [u, v, apex], way, g, n * 16 + k as u32);
        }
    }
    if horn == 0 {
        notches(&mut kit, centre, p);
    }
    kit.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn positions(m: &Mesh) -> Vec<Vec3> {
        m.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .iter()
            .map(|&v| Vec3::from(v))
            .collect()
    }

    /// Every solid under the lid's top, from the plan the simulation plays.
    fn plan() -> Vec<[f32; 4]> {
        let f = |v: sim::Fx| v.to_f32_for_render();
        sim::underfall::layout::extras(&sim::underfall::layout::land())
            .iter()
            .chain(&sim::underfall::roof::solids())
            .filter(|s| s.material == Material::Rock && matches!(s.shape, sim::arena::Shape::Box))
            .filter(|s| f(s.max.y) == TOP)
            .map(|s| [f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)])
            .collect()
    }

    /// The ground's triangles, seen from above, within a window.
    fn drawn(mesh: &Mesh, o: Vec3, x: [f32; 2], z: [f32; 2]) -> Vec<[[f32; 2]; 3]> {
        let ps = positions(mesh);
        let ns = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3())
            .expect("normals");
        let idx: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        idx.chunks(3)
            .filter(|t| {
                t.iter()
                    .all(|&i| (ps[i].y + o.y - TOP).abs() < 1e-3 && ns[i][1] > 0.99)
            })
            .map(|t| [0, 1, 2].map(|k| [ps[t[k]].x + o.x, ps[t[k]].z + o.z]))
            .filter(|t| {
                let span = |a: usize, w: [f32; 2]| {
                    t.iter().any(|p| p[a] >= w[0]) && t.iter().any(|p| p[a] <= w[1])
                };
                span(0, x) && span(1, z)
            })
            .collect()
    }

    /// A course's middle and radius at a height.
    fn radius_of(k: &Course, y: f32) -> Option<(f32, f32, f32)> {
        let m = |v: i32| v as f32 / 100.0;
        (y >= m(k.foot) && y <= m(k.top)).then(|| {
            let t = (y - m(k.foot)) / (m(k.top) - m(k.foot));
            (m(k.x), m(k.z), m(k.low) + (m(k.high) - m(k.low)) * t)
        })
    }

    fn inside(p: [f32; 2], t: &[[f32; 2]; 3]) -> bool {
        let side = |a: [f32; 2], b: [f32; 2]| {
            (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
        };
        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
        s.iter().all(|v| *v >= -1e-3) || s.iter().all(|v| *v <= 1e-3)
    }

    /// **The drawn edge is the solid edge**: round both holes, no drawn ground
    /// is over air, and no solid ground more than 30 cm in from an edge is
    /// left undrawn.
    #[test]
    fn the_drawn_ground_ends_where_the_solid_does() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let top = Top::new();
        let mut kit = Kit::new();
        let o = Vec3::new(0.0, 162.5, 1500.0);
        ground(&mut kit, &mut Kit::new(), &top, o, &p);
        let mesh = kit.build();
        let boxes = plan();
        let solid = |x: f32, z: f32| {
            boxes
                .iter()
                .any(|b| x >= b[0] && x <= b[1] && z >= b[2] && z <= b[3])
        };
        let mut air = 0;
        let mut ground_seen = 0;
        // The great fall's hole and the rent round it, and the new hole.
        for (xs, zs) in [
            ([-60.0f32, 50.0f32], [480.0f32, 600.0f32]),
            ([-95.0, 25.0], [55.0, 125.0]),
        ] {
            let tris = drawn(&mesh, o, xs, zs);
            let mut z = zs[0] + 0.13;
            while z < zs[1] {
                let mut x = xs[0] + 0.17;
                while x < xs[1] {
                    let is = tris.iter().any(|t| inside([x, z], t));
                    let here = solid(x, z);
                    if is {
                        ground_seen += 1;
                        assert!(here, "drawn over air at ({x}, {z})");
                    } else if here {
                        let r = 0.3;
                        assert!(
                            !(solid(x - r, z)
                                && solid(x + r, z)
                                && solid(x, z - r)
                                && solid(x, z + r)),
                            "solid and not drawn at ({x}, {z})"
                        );
                    } else {
                        air += 1;
                    }
                    x += 0.71;
                }
                z += 0.67;
            }
        }
        assert!(
            air > 1000 && ground_seen > 10_000,
            "{air} air, {ground_seen} ground"
        );
    }

    /// What is hidden from under the lid is only what stands on it, and it
    /// shows as soon as the camera is over the underside.
    #[test]
    fn the_top_is_hidden_from_below_and_holds_only_what_is_on_it() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let size = Vec3::new(3000.0, 55.0, 1716.0);
        let (_, _, above) =
            super::super::build_all(super::super::Form::Lid, size, 7, Material::Rock, &p, true)
                .expect("the lid");
        for v in positions(&above.expect("a top")) {
            // A pine's lowest boughs droop a little under its foot.
            assert!(v.y > size.y * 0.5 - 1.5, "{v} is under the top");
        }
        let mut app = App::new();
        app.add_systems(Update, show_the_top);
        let at = GlobalTransform::from_xyz(0.0, 162.5, 0.0);
        let top = app
            .world_mut()
            .spawn((at, Visibility::Hidden, OnTheLid(27.5)))
            .id();
        let eye = app.world_mut().spawn(crate::MainCamera).id();
        for (y, want) in [
            (46.0, Visibility::Hidden),
            (134.0, Visibility::Hidden),
            (136.0, Visibility::Inherited),
            (193.0, Visibility::Inherited),
        ] {
            app.world_mut()
                .entity_mut(eye)
                .insert(GlobalTransform::from_xyz(0.0, y, 0.0));
            app.update();
            assert_eq!(app.world().get::<Visibility>(top), Some(&want), "at {y}");
        }
    }

    /// The spur is walked out over the hole: nothing drawn of it is beyond its
    /// solid, and its walking top reaches its solid's edge.
    #[test]
    fn the_spur_is_drawn_no_wider_than_it_is_solid() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        for (i, s) in SPUR.iter().enumerate() {
            let (hx, hz) = (s.half as f32 / 100.0, s.wide as f32 / 100.0);
            let h = (s.top - s.foot) as f32 / 100.0;
            let m = spur(Vec3::new(hx * 2.0, h, hz * 2.0), 3 + i as u32, &p);
            let ps = positions(&m);
            for v in &ps {
                assert!(v.x.abs() <= hx + 0.2 && v.z.abs() <= hz + 0.2, "{i}: {v}");
                assert!(v.y <= h * 0.5 + 1e-3, "{i}: {v}");
            }
            for (a, b) in [(hx - 0.3, 0.0), (0.0, hz - 0.3)] {
                assert!(
                    ps.iter()
                        .any(|v| v.y > h * 0.5 - 1e-3 && v.x >= a && v.z >= b),
                    "{i}: the top stops short of ({a}, {b})"
                );
            }
        }
    }

    /// The Shelf's stair hangs clear of the drawn mountain.
    #[test]
    fn the_stair_is_not_swallowed_by_the_drawn_horn() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let line = profile(0);
        let centre = Vec3::new(line[0][1], 195.0, line[0][2]);
        let ps = positions(&horn(0, centre, &p));
        let wide = sim::shelf::peak::WIDE as f32 / 100.0;
        for ((x, z), top) in sim::shelf::peak::slab_places() {
            let (x, z, y) = (x as f32 / 100.0, z as f32 / 100.0, top as f32 / 100.0);
            let q = along(&line, y);
            let (bearing, out) = ((z - q[2]).atan2(x - q[1]), (x - q[1]).hypot(z - q[2]));
            for v in ps.iter().map(|&v| v + centre) {
                let at = (v.z - q[2]).atan2(v.x - q[1]);
                if (v.y - y).abs() < 1.5 && (at - bearing).abs() < 0.08 {
                    let r = (v.x - q[1]).hypot(v.z - q[2]);
                    assert!(
                        r < out + wide,
                        "rock at {v} covers the slab at {x}, {y}, {z}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_rock_of_the_top_is_known() {
        let spur = SPUR.iter().map(slab_solid);
        let all = spur
            .chain(boulders().map(boulder_solid))
            .chain(horn_rows().iter().map(course_solid));
        let mut horns = 0;
        for s in &all.collect::<Vec<_>>() {
            if let Rock::Horn(_) = rock_of(s).expect("a rock of the summit") {
                horns += 1;
            }
        }
        assert_eq!(horns, HORNS.len());
    }

    /// **What was added to fill a trap is drawn as what it sits in**: every
    /// solid of the Shelf's mountain is the mountain's, the notches too, and
    /// the plugs of the Tumble and the mat are drawn by the same path as the
    /// lumps beside them.
    #[test]
    fn every_filler_of_the_shelf_is_drawn_as_what_it_sits_in() {
        for s in sim::shelf::peak::mountain().solids {
            assert!(rock_of(&s).is_some(), "not the mountain's: {:?}", s.min);
        }
        assert!(
            NOTCH
                .iter()
                .all(|k| matches!(rock_of(&course_solid(k)), Some(Rock::Course)))
        );
        let fillers = [
            (
                sim::shelf::tumble::part(),
                &sim::shelf::tumble::PLUGS[..],
                Material::Rock,
            ),
            (
                sim::shelf::mat::part(),
                &sim::shelf::mat::PLUGS[..],
                Material::Grass,
            ),
        ];
        for (part, plugs, material) in fillers {
            for &(x, z, r, h) in plugs {
                let lump = sim::shelf::kit::lump(x, z, h, r, material);
                assert!(part.solids.contains(&lump), "({x}, {z}) is not a lump");
                assert!(rock_of(&lump).is_none());
                assert!(crate::forms::stone::kind_of(&lump).is_none());
                // Under the height at which a round rock is drawn as a stem.
                assert!(lump.max.y.sub(lump.min.y).to_f32_for_render() < 12.0);
            }
        }
    }

    /// How far along a ray from `o` toward `d` a triangle is.
    fn hit(o: Vec3, d: Vec3, t: [Vec3; 3]) -> Option<f32> {
        let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-7 {
            return None;
        }
        let s = o - t[0];
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        let at = e2.dot(q) / det;
        (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4 && at > 0.0).then_some(at)
    }

    /// **The notches are drawn where they are solid**: wherever one shows out
    /// of the horns, the drawn rock is at most 60 cm inside it, and its own
    /// faces are never outside it.
    #[test]
    fn the_notches_are_drawn_where_they_are_solid() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let mut kit = Kit::new();
        notches(&mut kit, Vec3::ZERO, &p);
        let own = positions(&kit.build());
        let mut all: Vec<[Vec3; 3]> = Vec::new();
        for h in 0..2 {
            let line = profile(h);
            let c = Vec3::new(line[0][1], 195.0, line[0][2]);
            let mesh = horn(h, c, &p);
            let ps = positions(&mesh);
            let idx: Vec<usize> = mesh.indices().expect("indices").iter().collect();
            all.extend(idx.chunks(3).map(|t| [0, 1, 2].map(|k| ps[t[k]] + c)));
        }
        let radius = |k: &Course, y: f32| {
            let m = |v: i32| v as f32 / 100.0;
            (y >= m(k.foot) && y <= m(k.top)).then(|| {
                m(k.low) + (m(k.high) - m(k.low)) * (y - m(k.foot)) / (m(k.top) - m(k.foot))
            })
        };
        let (mut over, mut short, mut shown) = (0.0f32, 0.0f32, 0);
        for k in &NOTCH {
            let (x, z) = (k.x as f32 / 100.0, k.z as f32 / 100.0);
            for v in &own {
                let off = (v.x - x).hypot(v.z - z);
                if off < 16.0 {
                    let r = radius(k, v.y.min(k.top as f32 / 100.0)).expect("in height");
                    over = over.max(off - r).max(v.y - k.top as f32 / 100.0);
                }
            }
            let near: Vec<&[Vec3; 3]> = all
                .iter()
                .filter(|t| t.iter().any(|v| (v.x - x).hypot(v.z - z) < 30.0))
                .collect();
            let mut y = TOP + 0.2;
            while y < k.top as f32 / 100.0 - NOTCH_DIP - 0.3 {
                let r = radius(k, y).expect("in height");
                for i in 0..180 {
                    let a = std::f32::consts::TAU * i as f32 / 180.0;
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let at = Vec3::new(x, y, z) + d * r;
                    let buried = PEAK.iter().any(|c| {
                        radius_of(c, y).is_some_and(|cr| (at.x - cr.0).hypot(at.z - cr.1) < cr.2)
                    });
                    if buried {
                        continue;
                    }
                    shown += 1;
                    let far = near
                        .iter()
                        .filter_map(|&&t| hit(Vec3::new(x, y, z), d, t))
                        .filter(|&t| t < r + 8.0)
                        .fold(0.0f32, f32::max);
                    short = short.max(r - far);
                }
                y += 0.7;
            }
        }
        println!("notches: {shown} places shown, {over:.2} m over, {short:.2} m short");
        assert!(shown > 300, "{shown}");
        assert!(over < 0.05, "{over} m outside the solid");
        assert!(short < 0.6, "{short} m inside the solid");
    }

    /// No tree stands over air, on the walk, or tall between the exit and the
    /// mountain.
    #[test]
    fn the_near_trees_leave_the_mountain_seen() {
        let top = Top::new();
        assert!(in_the_view(-100.0, 560.0));
        assert!(!in_the_view(-40.0, 500.0));
        for i in 0..200 {
            for j in 0..200 {
                let (x, z) = (-150.0 + i as f32 * 0.9, 460.0 + j as f32 * 0.9);
                let k = hash01(9, i, j);
                if let Some(h) = near_tree(&top, x, z, k) {
                    assert!(top.solid(x, z));
                    assert!(h < 2.0 || !in_the_view(x, z), "{h} m at ({x}, {z})");
                }
            }
        }
    }
}
