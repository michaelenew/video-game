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

/// **A step of a flight**: a broad tread of dark stone, `(foot, top)` high,
/// bedded on a heap of broken rock that reaches the ground: a middle lump and
/// a smaller one slumped to one side of it. A tread that starts at the ground
/// has no heap.
pub fn step(
    solids: &mut Vec<Solid>,
    seed: u32,
    at: (i32, i32),
    height: (i32, i32),
    size: (i32, i32),
    turn: i32,
) {
    let ((x, z), (y0, y1), (half, wide)) = (at, height, size);
    if y0 > TOP + 40 {
        let under = y0 + 15;
        solids.push(lump_from(
            x,
            z,
            TOP - SINK,
            under,
            wide * 9 / 10 + (under - TOP) / 12,
            Material::Rock,
        ));
        // The slumped one, toward one end of the tread.
        let off = if mix(seed, x, z) % 2 == 0 {
            half / 2
        } else {
            -half / 2
        };
        let (sx, sz) = polar((x, z), turn + jit(seed, z, x, 40), off);
        solids.push(lump_from(
            sx,
            sz,
            TOP - SINK,
            TOP + (under - TOP) * 3 / 5,
            wide + jit(seed, x, z, 30),
            Material::Rock,
        ));
    }
    solids.push(slab(
        x,
        z,
        y0.max(TOP - SINK),
        y1,
        half,
        wide,
        turn,
        Material::Stone,
    ));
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

/// **Fill the pits**: a hollow at lid level that the lumps close in on every
/// side is a place a body walks into and cannot leave (nothing traps). Find
/// every pocket of open lid round which the rock stands, on a grid of `CELL`,
/// that is shut off from the open ground outside the region, and cover each
/// with a lump as tall as the lowest of the rock beside it.
pub fn fill_pits(solids: &mut Vec<Solid>, region: (i32, i32, i32, i32), lane: i32) {
    use crate::arena::Shape;
    // (x, z, radius at the lid, top over the lid), centimetres.
    let lumps: Vec<(i32, i32, i32, i32)> = solids
        .iter()
        .filter_map(|s| {
            let Shape::Round { bottom, top, .. } = s.shape else {
                return None;
            };
            let cm_of = |v: Fx| (v.raw() as i64 * 100 >> 16) as i32;
            let (x0, x1) = (cm_of(s.min.x), cm_of(s.max.x));
            let (z0, z1) = (cm_of(s.min.z), cm_of(s.max.z));
            let (y0, y1) = (cm_of(s.min.y), cm_of(s.max.y));
            let span = (y1 - y0).max(1);
            let (rb, rt) = (cm_of(bottom), cm_of(top));
            let r = rb + (rt - rb) * (TOP + 10 - y0).clamp(0, span) / span;
            Some(((x0 + x1) / 2, (z0 + z1) / 2, r, y1 - TOP))
        })
        .collect();
    let (x0, z0, x1, z1) = (
        region.0 - lane * 3,
        region.1 - lane * 3,
        region.2 + lane * 3,
        region.3 + lane * 3,
    );
    let (w, h) = (
        ((x1 - x0) / CELL + 1) as usize,
        ((z1 - z0) / CELL + 1) as usize,
    );
    let centre = |i: usize, j: usize| (x0 + i as i32 * CELL, z0 + j as i32 * CELL);
    // Where a whole body fits, and where any of one could be at all.
    let fits = |x: i32, z: i32, pad: i32| {
        lumps.iter().all(|&(lx, lz, r, _)| {
            let (dx, dz) = ((x - lx) as i64, (z - lz) as i64);
            let reach = (r + pad) as i64;
            dx * dx + dz * dz > reach * reach
        })
    };
    let mut body = vec![false; w * h];
    for j in 0..h {
        for i in 0..w {
            let (x, z) = centre(i, j);
            body[j * w + i] = fits(x, z, lane);
        }
    }
    // Open ground: where a body fits and that reaches the grid's border.
    let mut open = vec![false; w * h];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for j in 0..h {
        for i in 0..w {
            if (i == 0 || j == 0 || i == w - 1 || j == h - 1) && body[j * w + i] {
                open[j * w + i] = true;
                stack.push((i, j));
            }
        }
    }
    while let Some((i, j)) = stack.pop() {
        for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (ni, nj) = (i as i32 + di, j as i32 + dj);
            if ni < 0 || nj < 0 || ni >= w as i32 || nj >= h as i32 {
                continue;
            }
            let k = nj as usize * w + ni as usize;
            if body[k] && !open[k] {
                open[k] = true;
                stack.push((ni as usize, nj as usize));
            }
        }
    }
    // What is left of the body-sized ground is shut in: a pit.
    let free = body.clone();
    if std::env::var("SHELF_PITS").is_ok() {
        eprintln!(
            "pits: {} lumps, grid {}x{}, free {}, body {}, open {}",
            lumps.len(),
            w,
            h,
            free.iter().filter(|&&b| b).count(),
            body.iter().filter(|&&b| b).count(),
            open.iter().filter(|&&b| b).count()
        );
    }
    // Each pocket still left.
    let mut seen = vec![false; w * h];
    for j in 0..h {
        for i in 0..w {
            let k = j * w + i;
            if !free[k] || open[k] || seen[k] {
                continue;
            }
            let mut cells = vec![(i, j)];
            seen[k] = true;
            let mut n = 0;
            while n < cells.len() {
                let (ci, cj) = cells[n];
                n += 1;
                for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (ni, nj) = (ci as i32 + di, cj as i32 + dj);
                    if ni < 0 || nj < 0 || ni >= w as i32 || nj >= h as i32 {
                        continue;
                    }
                    let nk = nj as usize * w + ni as usize;
                    if free[nk] && !seen[nk] {
                        seen[nk] = true;
                        cells.push((ni as usize, nj as usize));
                    }
                }
            }
            // Cover the pocket with lumps no wider than `PLUG`: one lump
            // for a whole long lane would bury the ground beside it.
            let mut covered = vec![false; cells.len()];
            for first in 0..cells.len() {
                if covered[first] {
                    continue;
                }
                let at = centre(cells[first].0, cells[first].1);
                for (n, &(ci, cj)) in cells.iter().enumerate() {
                    if dist(at, centre(ci, cj)) <= PLUG {
                        covered[n] = true;
                    }
                }
                let mut near: Vec<(i32, i32)> = lumps
                    .iter()
                    .map(|&(lx, lz, _, top)| (dist(at, (lx, lz)), top))
                    .collect();
                near.sort();
                let top = near.iter().take(3).map(|n| n.1).min().unwrap_or(150) - 20;
                solids.push(lump(at.0, at.1, top.max(60), PLUG + 55, Material::Rock));
            }
        }
    }
}

/// The grid the pits are looked for on.
pub const CELL: i32 = 25;
/// Half a body's width: ground a body does not fit on is not ground.
pub const LANE: i32 = 30;
/// How far a plug of rock reaches over a pit it fills.
pub const PLUG: i32 = 150;
