//! **A quick eye**: a picture of a map from a given eye position, drawn on the
//! CPU in about a second, so a blockout's sightlines can be judged before the
//! game can load it.
//!
//! ```text
//! cargo run --release -p look --example eyeview -- valley out.png "ex,ey,ez,tx,ty,tz"
//! ```
//!
//! **This is a sketch and never stands in for a screenshot** (level-design
//! L10): boxes are drawn as boxes (a round one as its inscribed ellipse, a
//! turned one as its bounding box), no tree is grown, nothing is painted, and
//! the light is one sun by the normal. What it is for is *can she see that
//! from there, and how far*: it looks as far as the fog reach says (1500 m by
//! default, not today's renderer's limit).
//!
//! Every question about the ground goes through the atlas (`relief_at`, the
//! land's water, the tiles), never a table walked by hand. The land is
//! sampled once into a heightfield, and the rays march it with a step that
//! grows with the height above it; the boxes are found by walking the atlas's
//! tiles along the ray.

use crate::{Palette, palette, skies};
use sim::Fx;
use sim::arena::{Material, Shape};
use sim::atlas::{Atlas, TILE_M};

/// What to draw and from where. Metres, `+y` up.
#[derive(Clone, Debug)]
pub struct Params {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    /// Vertical field of view, degrees.
    pub fov: f32,
    pub w: usize,
    pub h: usize,
    /// Past this everything is the horizon's colour.
    pub reach: f32,
    /// A fighter-sized (1.8 m) pole drawn at this foot point, so scale reads.
    pub fighter: Option<[f32; 3]>,
    /// **Stand-ins** (a creature the map does not hold): an upright pole at
    /// a foot point, `[x, y, z, height, radius]`, drawn flat in one colour
    /// and never mistaken for geometry.
    pub poles: Vec<[f32; 5]>,
}

impl Params {
    pub fn new(eye: [f32; 3], target: [f32; 3]) -> Params {
        Params {
            eye,
            target,
            fov: 58.0,
            w: 960,
            h: 540,
            reach: 1500.0,
            fighter: None,
            poles: Vec::new(),
        }
    }
}

const CELL: f32 = 2.0;
const SUN: [f32; 3] = [-0.45, 0.78, -0.43];

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The land sampled on a grid: the floor's height, and the water's surface
/// where there is any (`NEG_INFINITY` where there is none).
struct Field {
    x0: f32,
    z0: f32,
    w: usize,
    h: usize,
    ground: Vec<f32>,
    water: Vec<f32>,
}

impl Field {
    fn build(a: &Atlas) -> Field {
        let (x0, x1) = (f(a.lo.0), f(a.hi.0));
        let (z0, z1) = (f(a.lo.1), f(a.hi.1));
        let w = ((x1 - x0) / CELL) as usize + 2;
        let h = ((z1 - z0) / CELL) as usize + 2;
        let mut ground = vec![0.0f32; w * h];
        let mut water = vec![f32::NEG_INFINITY; w * h];
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let rows = h.div_ceil(threads);
        std::thread::scope(|s| {
            for (k, (g, wt)) in ground
                .chunks_mut(rows * w)
                .zip(water.chunks_mut(rows * w))
                .enumerate()
            {
                s.spawn(move || {
                    for (n, (g, wt)) in g.iter_mut().zip(wt.iter_mut()).enumerate() {
                        let (i, j) = (n % w, k * rows + n / w);
                        let (x, z) = (fx(x0 + i as f32 * CELL), fx(z0 + j as f32 * CELL));
                        *g = f(a.relief_at(sim::atlas::lower_land(x, z)));
                        if let Some(land) = &a.land {
                            if a.pad_at(sim::atlas::lower_land(x, z)).is_none() {
                                if let Some(y) = land.sample(x, z).water {
                                    *wt = f(y);
                                }
                            }
                        }
                    }
                });
            }
        });
        Field {
            x0,
            z0,
            w,
            h,
            ground,
            water,
        }
    }

    fn at(&self, v: &[f32], x: f32, z: f32) -> Option<f32> {
        let (u, t) = ((x - self.x0) / CELL, (z - self.z0) / CELL);
        if u < 0.0 || t < 0.0 || u >= (self.w - 1) as f32 || t >= (self.h - 1) as f32 {
            return None;
        }
        let (i, j) = (u as usize, t as usize);
        let (fu, ft) = (u - i as f32, t - j as f32);
        let p = |i: usize, j: usize| v[j * self.w + i];
        let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1));
        // Water is -inf off its surface: do not interpolate through it.
        if !(a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite()) {
            return Some(p(i + (fu > 0.5) as usize, j + (ft > 0.5) as usize));
        }
        Some((a + (b - a) * fu) * (1.0 - ft) + (c + (d - c) * fu) * ft)
    }

    /// The floor, or the water over it, whichever is higher; and whether it is water.
    fn top(&self, x: f32, z: f32, void: f32) -> (f32, bool) {
        let g = self.at(&self.ground, x, z).unwrap_or(void);
        match self.at(&self.water, x, z) {
            Some(w) if w.is_finite() && w > g => (w, true),
            _ => (g, false),
        }
    }

    fn normal(&self, x: f32, z: f32, void: f32) -> [f32; 3] {
        let e = CELL;
        let (l, r) = (self.top(x - e, z, void).0, self.top(x + e, z, void).0);
        let (d, u) = (self.top(x, z - e, void).0, self.top(x, z + e, void).0);
        norm([l - r, 2.0 * e, d - u])
    }
}

/// A ray against a box; the near distance and the face's normal.
fn box_hit(
    o: [f32; 3],
    d: [f32; 3],
    lo: [f32; 3],
    hi: [f32; 3],
    tmax: f32,
) -> Option<(f32, [f32; 3])> {
    let (mut t0, mut t1) = (0.0f32, tmax);
    let mut n = [0.0; 3];
    for k in 0..3 {
        if d[k].abs() < 1e-9 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return None;
            }
            continue;
        }
        let (mut a, mut b) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
        let mut s = -1.0;
        if a > b {
            std::mem::swap(&mut a, &mut b);
            s = 1.0;
        }
        if a > t0 {
            t0 = a;
            n = [0.0; 3];
            n[k] = s;
        }
        t1 = t1.min(b);
        if t0 > t1 {
            return None;
        }
    }
    (t0 > 0.0).then_some((t0, n))
}

struct Scene<'a> {
    atlas: &'a Atlas,
    field: Field,
    palettes: Vec<Palette>,
    sky: crate::Sky,
    void: f32,
    p: &'a Params,
}

impl Scene<'_> {
    fn palette_at(&self, x: f32, z: f32) -> &Palette {
        let k = self
            .atlas
            .place_at(fx(x), fx(z))
            .and_then(|p| self.atlas.index_of(p.arena))
            .unwrap_or(0);
        &self.palettes[k]
    }

    /// The nearest box along a ray, inside `tmax`: walk the atlas's tiles.
    fn boxes(&self, o: [f32; 3], d: [f32; 3], tmax: f32) -> Option<(f32, [f32; 3], Material)> {
        let tile = TILE_M as f32;
        let a = self.atlas;
        let (mut tx, mut tz) = ((o[0] / tile).floor() as i32, (o[2] / tile).floor() as i32);
        let step = |v: f32| if v > 0.0 { 1 } else { -1 };
        let (sx, sz) = (step(d[0]), step(d[2]));
        let next = |p: f32, t: i32, s: i32| {
            (if s > 0 {
                (t + 1) as f32 * tile
            } else {
                t as f32 * tile
            }) - p
        };
        let inv = |v: f32| {
            if v.abs() < 1e-9 {
                f32::INFINITY
            } else {
                1.0 / v.abs()
            }
        };
        let (dx, dz) = (inv(d[0]) * tile, inv(d[2]) * tile);
        let mut tnx = if d[0].abs() < 1e-9 {
            f32::INFINITY
        } else {
            next(o[0], tx, sx) / d[0]
        };
        let mut tnz = if d[2].abs() < 1e-9 {
            f32::INFINITY
        } else {
            next(o[2], tz, sz) / d[2]
        };
        let mut best: Option<(f32, [f32; 3], Material)> = None;
        let mut t = 0.0f32;
        let mut guard = 0;
        while t <= tmax && guard < 4000 {
            guard += 1;
            for &i in a.tile(tx, tz) {
                let s = &a.solids[i as usize];
                let lo = [f(s.min.x), f(s.min.y), f(s.min.z)];
                let hi = [f(s.max.x), f(s.max.y), f(s.max.z)];
                let lim = best.map_or(tmax, |b| b.0);
                if let Some((th, n)) = box_hit(o, d, lo, hi, lim) {
                    if matches!(s.shape, Shape::Round { .. }) {
                        let q = [o[0] + d[0] * th, o[2] + d[2] * th];
                        let (cx, cz) = ((lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5);
                        let (rx, rz) = ((hi[0] - lo[0]) * 0.5, (hi[2] - lo[2]) * 0.5);
                        let e = ((q[0] - cx) / rx).powi(2) + ((q[1] - cz) / rz).powi(2);
                        if e > 1.02 {
                            continue;
                        }
                    }
                    best = Some((th, n, s.material));
                }
            }
            // The next tile, unless a hit is nearer than where it starts.
            let tn = tnx.min(tnz);
            if best.is_some_and(|b| b.0 < tn) {
                break;
            }
            if tnx < tnz {
                t = tnx;
                tnx += dx;
                tx += sx;
            } else {
                t = tnz;
                tnz += dz;
                tz += sz;
            }
        }
        best
    }

    fn trace(&self, o: [f32; 3], d: [f32; 3]) -> [f32; 3] {
        let reach = self.p.reach;
        let horizon = self.sky.resolved().horizon;
        // Terrain: march with a step that grows with the height above it,
        // then bisect the crossing.
        let mut t = 0.5f32;
        let mut hit: Option<(f32, bool)> = None;
        let mut prev = 0.0f32;
        while t < reach {
            let (x, y, z) = (o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t);
            let (g, water) = self.field.top(x, z, self.void);
            let above = y - g;
            if above < 0.0 {
                let (mut lo, mut hi) = (prev, t);
                for _ in 0..8 {
                    let m = 0.5 * (lo + hi);
                    let (gx, _) = self.field.top(o[0] + d[0] * m, o[2] + d[2] * m, self.void);
                    if o[1] + d[1] * m < gx {
                        hi = m;
                    } else {
                        lo = m;
                    }
                }
                hit = Some((hi, water));
                break;
            }
            prev = t;
            t += (above * 0.25).clamp(0.4, 24.0) + t * 0.0015;
        }
        let tmax = hit.map_or(reach, |h| h.0);
        let boxed = self.boxes(o, d, tmax);
        let (dist, colour) = match (boxed, hit) {
            (Some((tb, n, m)), _) => {
                let p = [o[0] + d[0] * tb, o[1] + d[1] * tb, o[2] + d[2] * tb];
                let base = palette::lit(self.palette_at(p[0], p[2]).of(m));
                (tb, shade(base, n))
            }
            (None, Some((tg, water))) => {
                let p = [o[0] + d[0] * tg, o[1] + d[1] * tg, o[2] + d[2] * tg];
                let n = self.field.normal(p[0], p[2], self.void);
                if water {
                    let w = palette::lit(self.palette_at(p[0], p[2]).of(Material::Water));
                    let under = self
                        .field
                        .at(&self.field.ground, p[0], p[2])
                        .unwrap_or(p[1]);
                    let deep = ((p[1] - under) / 4.0).clamp(0.0, 1.0);
                    let c = mix(w, [w[0] * 0.5, w[1] * 0.6, w[2] * 0.8], deep);
                    (tg, shade(c, [0.0, 1.0, 0.0]))
                } else {
                    let m = self
                        .atlas
                        .floor_at(sim::atlas::lower_land(fx(p[0]), fx(p[2])));
                    // Too steep to stand on reads as rock whatever the floor says.
                    let m = if n[1] < 0.6 { Material::Rock } else { m };
                    let base = palette::lit(self.palette_at(p[0], p[2]).of(m));
                    (tg, shade(base, n))
                }
            }
            (None, None) => return self.sky.looking(d, norm(SUN)),
        };
        let (near, far) = (reach * 0.22, reach);
        let k = ((dist - near) / (far - near)).clamp(0.0, 1.0);
        mix(colour, horizon, k * k * (3.0 - 2.0 * k))
    }
}

fn shade(c: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    let l = dot(n, norm(SUN)).max(0.0);
    let k = 0.42 + 0.72 * l;
    [c[0] * k, c[1] * k, c[2] * k]
}

/// A ray against the fighter's pole: an upright cylinder 1.8 m tall, fattened
/// with distance so it is still a few pixels where it is far.
fn pole_hit(o: [f32; 3], d: [f32; 3], foot: [f32; 3]) -> Option<f32> {
    pole_hit_of(o, d, foot, 1.8, 0.3)
}

/// [`pole_hit`] for a pole of any height and radius (a stand-in).
fn pole_hit_of(o: [f32; 3], d: [f32; 3], foot: [f32; 3], h: f32, radius: f32) -> Option<f32> {
    let dist = dot(sub(foot, o), d).max(1.0);
    let r = radius.max(dist * 0.0035);
    let (ox, oz) = (o[0] - foot[0], o[2] - foot[2]);
    let a = d[0] * d[0] + d[2] * d[2];
    if a < 1e-9 {
        return None;
    }
    let b = ox * d[0] + oz * d[2];
    let c = ox * ox + oz * oz - r * r;
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / a;
    let y = o[1] + d[1] * t;
    (t > 0.0 && y >= foot[1] && y <= foot[1] + h + r).then_some(t)
}

/// Draw the map from the eye. Rows are split across the machine's cores.
pub fn render(atlas: &Atlas, p: &Params) -> Vec<[u8; 3]> {
    let void = f(atlas.void);
    let sky = atlas
        .places
        .first()
        .map_or(crate::Sky::over([0.8, 0.88, 0.95]), |pl| {
            skies::of(pl.arena)
        });
    // A map of no places takes the sky's own palette.
    let mut palettes: Vec<Palette> = atlas
        .places
        .iter()
        .map(|pl| Palette::under(&skies::of(pl.arena).resolved()))
        .collect();
    if palettes.is_empty() {
        palettes.push(Palette::under(&sky.resolved()));
    }
    let scene = Scene {
        atlas,
        field: Field::build(atlas),
        palettes,
        sky,
        void,
        p,
    };
    let fwd = norm(sub(p.target, p.eye));
    let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
    let up = cross(right, fwd);
    let tan = (p.fov.to_radians() * 0.5).tan();
    let aspect = p.w as f32 / p.h as f32;
    let mut px = vec![[0u8; 3]; p.w * p.h];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let rows = p.h.div_ceil(threads * 4).max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let chunks: Vec<std::sync::Mutex<&mut [[u8; 3]]>> = px
        .chunks_mut(rows * p.w)
        .map(std::sync::Mutex::new)
        .collect();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(chunk) = chunks.get(k) else { break };
                    let mut chunk = chunk.lock().unwrap();
                    for (n, out) in chunk.iter_mut().enumerate() {
                        let (i, j) = (n % p.w, k * rows + n / p.w);
                        let sx = ((i as f32 + 0.5) / p.w as f32 * 2.0 - 1.0) * tan * aspect;
                        let sy = (1.0 - (j as f32 + 0.5) / p.h as f32 * 2.0) * tan;
                        let d = norm([
                            fwd[0] + right[0] * sx + up[0] * sy,
                            fwd[1] + right[1] * sx + up[1] * sy,
                            fwd[2] + right[2] * sx + up[2] * sy,
                        ]);
                        let mut c = scene.trace(p.eye, d);
                        if let Some(foot) = p.fighter {
                            if let Some(t) = pole_hit(p.eye, d, foot) {
                                let q = [
                                    p.eye[0] + d[0] * t,
                                    p.eye[1] + d[1] * t,
                                    p.eye[2] + d[2] * t,
                                ];
                                let blocked = scene.boxes(p.eye, d, t).is_some()
                                    || scene.field.top(q[0], q[2], void).0 > q[1] + 0.01;
                                if !blocked {
                                    c = [1.0, 0.1, 0.55];
                                }
                            }
                        }
                        for pole in &p.poles {
                            let foot = [pole[0], pole[1], pole[2]];
                            if let Some(t) = pole_hit_of(p.eye, d, foot, pole[3], pole[4]) {
                                let q = [
                                    p.eye[0] + d[0] * t,
                                    p.eye[1] + d[1] * t,
                                    p.eye[2] + d[2] * t,
                                ];
                                let blocked = scene.boxes(p.eye, d, t).is_some()
                                    || scene.field.top(q[0], q[2], void).0 > q[1] + 0.01;
                                if !blocked {
                                    c = [0.95, 0.55, 0.1];
                                }
                            }
                        }
                        *out = crate::sheet::byte(c);
                    }
                }
            });
        }
    });
    drop(chunks);
    px
}
