//! A z-buffer triangle rasteriser, flat shaded, and nothing else.
//!
//! The canvas holds a colour and an inverse depth per pixel. Depth fog, the
//! sky behind everything and the dark line at a depth edge are applied once, at
//! the end ([`Canvas::finish`]), from the depth buffer alone.

use look::Sky;

/// The near plane, in metres.
const NEAR: f32 = 0.15;

pub type V = [f32; 3];

pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V, k: f32) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn unit(a: V) -> V {
    let l = dot(a, a).sqrt();
    if l < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        scale(a, 1.0 / l)
    }
}

/// The picture being drawn, and the camera it is drawn from.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// Pixels from the centre to the top edge, per unit of `y / z`.
    pub focal: f32,
    pub eye: V,
    pub right: V,
    pub up: V,
    pub fwd: V,
    /// 1 / z for each pixel; zero where nothing has been drawn.
    pub inv: Vec<f32>,
    pub col: Vec<[u8; 3]>,
    /// The direction of the sun (pointing at it).
    pub sun: V,
    /// Bodies to mark: a world point and a colour. Drawn over the fog, once,
    /// as a few solid pixels, for whatever stands too far off to be more than
    /// a fraction of a pixel (see [`Canvas::finish`]).
    pub marks: Vec<(V, [u8; 3])>,
    /// What each pixel's nearest surface is (`tag::*`), for describing the
    /// picture in words; zero where nothing was drawn.
    pub tag: Vec<u8>,
    /// The tag the next triangles are drawn with.
    pub cur: u8,
    /// Rows with any of these bits set are not filled: 1 leaves the odd rows
    /// blank. Each row is worked out on its own, so the others are unchanged.
    pub skip_rows: usize,
    /// What is seen through -- fire, wind, a shot, a swing -- nearest first:
    /// its colour and 1 / metres ahead, empty until something is drawn there.
    /// Kept apart from the solid picture so the depth and tags still say what
    /// is behind it.
    veil: Vec<([u8; 3], f32)>,
    /// The triangles being drawn go on the veil.
    veiling: bool,
    /// Light added to the finished picture (linear), where it is nearer than
    /// what stands there; empty until something is.
    glow: Vec<[f32; 3]>,
    /// The first and last rows any of it is on.
    lit_rows: (usize, usize),
    /// The pixels the light since [`Canvas::glow_taken`] showed on: how
    /// many, and the sums of where.
    shone: (u32, f32, f32),
    /// And over whatever solid stands nearer: a marker on the floor.
    pub over: bool,
}

impl Canvas {
    pub fn new(w: usize, h: usize, vfov: f32, eye: V, look_at: V) -> Canvas {
        let fwd = unit(sub(look_at, eye));
        let right = unit(cross(fwd, [0.0, 1.0, 0.0]));
        // Straight up or down: any right will do.
        let right = if dot(right, right) < 0.5 {
            [0.0, 0.0, 1.0]
        } else {
            right
        };
        let up = cross(right, fwd);
        Canvas {
            w,
            h,
            focal: (h as f32 * 0.5) / (vfov * 0.5).tan(),
            eye,
            right,
            up,
            fwd,
            inv: vec![0.0; w * h],
            col: vec![[0; 3]; w * h],
            sun: unit([-0.45, 0.8, -0.4]),
            marks: Vec::new(),
            tag: vec![0; w * h],
            cur: 0,
            skip_rows: 0,
            veil: Vec::new(),
            veiling: false,
            over: false,
            glow: Vec::new(),
            shone: (0, 0.0, 0.0),
            lit_rows: (usize::MAX, 0),
        }
    }

    /// A world point in camera space: x right, y up, z ahead.
    pub fn to_cam(&self, p: V) -> V {
        let d = sub(p, self.eye);
        [dot(d, self.right), dot(d, self.up), dot(d, self.fwd)]
    }

    /// Where a world point falls on the picture, and how far ahead it is.
    pub fn project(&self, p: V) -> Option<(f32, f32, f32)> {
        let c = self.to_cam(p);
        if c[2] < NEAR {
            return None;
        }
        Some((
            self.w as f32 * 0.5 + c[0] / c[2] * self.focal,
            self.h as f32 * 0.5 - c[1] / c[2] * self.focal,
            c[2],
        ))
    }

    /// One flat-shaded triangle. `n` is its outward normal; a triangle that
    /// faces away from the eye is not drawn.
    pub fn tri(&mut self, a: V, b: V, c: V, n: V, albedo: [f32; 3]) {
        if dot(n, sub(a, self.eye)) >= 0.0 {
            return;
        }
        self.emit(a, b, c, n, albedo);
    }

    /// A triangle drawn from either side, shaded by `n` as given.
    pub fn tri_open(&mut self, a: V, b: V, c: V, n: V, albedo: [f32; 3]) {
        self.emit(a, b, c, n, albedo);
    }

    /// A triangle of something bright and seen through: its own light, from
    /// either side.
    pub fn veil_tri(&mut self, a: V, b: V, c: V, rgb: [f32; 3]) {
        if self.veil.is_empty() {
            self.veil = vec![([0; 3], 0.0); self.w * self.h];
        }
        self.veiling = true;
        self.cut(a, b, c, look::sheet::byte(rgb));
        self.veiling = false;
    }

    /// One triangle in its own colour, unshaded, from either side.
    pub fn flat_tri(&mut self, a: V, b: V, c: V, rgb: [f32; 3]) {
        self.cut(a, b, c, look::sheet::byte(rgb));
    }

    /// **A triangle of added light** (sRGB colour, a strength at each
    /// corner), behind whatever stands nearer and never fogged.
    pub fn glow_tri(&mut self, p: [V; 3], a: [f32; 3], rgb: [f32; 3]) {
        if a.iter().all(|a| *a <= 0.0) {
            return;
        }
        let cam = p.map(|p| self.to_cam(p));
        let mut poly: [(V, f32); 4] = [([0.0; 3], 0.0); 4];
        let mut n = 0;
        for i in 0..3 {
            let (p, q) = (cam[i], cam[(i + 1) % 3]);
            let (pin, qin) = (p[2] >= NEAR, q[2] >= NEAR);
            if pin {
                poly[n] = (p, a[i]);
                n += 1;
            }
            if pin != qin {
                let t = (NEAR - p[2]) / (q[2] - p[2]);
                let at = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, NEAR];
                poly[n] = (at, a[i] + (a[(i + 1) % 3] - a[i]) * t);
                n += 1;
            }
        }
        let (cx, cy) = (self.w as f32 * 0.5, self.h as f32 * 0.5);
        let f = self.focal;
        let scr = |(p, a): (V, f32)| [cx + p[0] / p[2] * f, cy - p[1] / p[2] * f, 1.0 / p[2], a];
        let lin = linear(rgb);
        for i in 1..n.saturating_sub(1) {
            self.shine(scr(poly[0]), scr(poly[i]), scr(poly[i + 1]), lin);
        }
    }

    fn shine(&mut self, a: [f32; 4], b: [f32; 4], c: [f32; 4], rgb: [f32; 3]) {
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-6 {
            return;
        }
        let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as i32;
        let max_x = a[0].max(b[0]).max(c[0]).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as i32;
        let max_y = a[1].max(b[1]).max(c[1]).ceil().min(self.h as f32 - 1.0) as i32;
        let inv_area = 1.0 / area;
        let dx0 = -(c[1] - b[1]) * inv_area;
        let dx1 = -(a[1] - c[1]) * inv_area;
        let edge = |p: [f32; 4], q: [f32; 4], x: f32, y: f32| {
            (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])
        };
        for y in min_y..=max_y {
            let (px, py) = (min_x as f32 + 0.5, y as f32 + 0.5);
            let mut w0 = edge(b, c, px, py) * inv_area;
            let mut w1 = edge(c, a, px, py) * inv_area;
            for x in min_x..=max_x {
                if w0 >= 0.0 && w1 >= 0.0 && w0 + w1 <= 1.0 {
                    let w2 = 1.0 - w0 - w1;
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let k = w0 * a[3] + w1 * b[3] + w2 * c[3];
                    self.add_light(x as usize, y as usize, z, k, rgb);
                }
                w0 += dx0;
                w1 += dx1;
            }
        }
    }

    /// A soft round spot of added light on the screen: `radius` pixels to its
    /// rim, at `z` metres ahead.
    pub fn glow_disc(&mut self, (x, y, z): (f32, f32, f32), radius: f32, a: f32, rgb: [f32; 3]) {
        if a <= 0.0 {
            return;
        }
        let lin = linear(rgb);
        // Under a pixel across, it is one pixel, fainter.
        if radius < 0.8 {
            if x >= 0.0 && y >= 0.0 && x < self.w as f32 && y < self.h as f32 {
                let k = a * (radius / 0.8).powi(2);
                self.add_light(x as usize, y as usize, 1.0 / z, k, lin);
            }
            return;
        }
        let span = |c: f32, most: usize| {
            ((c - radius).floor().max(0.0) as i32)
                ..=((c + radius).ceil().min(most as f32 - 1.0) as i32)
        };
        for py in span(y, self.h) {
            for px in span(x, self.w) {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let r2 = (dx * dx + dy * dy) / (radius * radius);
                if r2 < 1.0 {
                    let k = a * (1.0 - r2) * (1.0 - r2).sqrt();
                    self.add_light(px as usize, py as usize, 1.0 / z, k, lin);
                }
            }
        }
    }

    fn add_light(&mut self, x: usize, y: usize, z: f32, a: f32, rgb: [f32; 3]) {
        let i = y * self.w + x;
        // A hair of room: a glow lies on the surface it lights.
        if a <= 0.004 || z < self.inv[i] * 0.999 {
            return;
        }
        if self.glow.is_empty() {
            self.glow = vec![[0.0; 3]; self.w * self.h];
        }
        self.lit_rows = (self.lit_rows.0.min(y), self.lit_rows.1.max(y));
        for k in 0..3 {
            self.glow[i][k] += rgb[k] * a.min(1.0);
        }
        if a > 0.05 {
            self.shone.0 += 1;
            self.shone.1 += x as f32;
            self.shone.2 += y as f32;
        }
    }

    /// Where the light added since the last asking showed, if on enough of
    /// the picture to be seen: its middle, in pixels.
    pub fn glow_taken(&mut self) -> Option<(f32, f32)> {
        let (n, x, y) = std::mem::take(&mut self.shone);
        (n >= 4).then_some((x / n as f32, y / n as f32))
    }

    fn emit(&mut self, a: V, b: V, c: V, n: V, albedo: [f32; 3]) {
        let k = 0.46 + 0.62 * dot(n, self.sun).max(0.0);
        let rgb = [
            (albedo[0] * k).clamp(0.0, 1.0),
            (albedo[1] * k).clamp(0.0, 1.0),
            (albedo[2] * k).clamp(0.0, 1.0),
        ];
        self.cut(a, b, c, look::sheet::byte(rgb));
    }

    /// Clip against the near plane, and fill.
    fn cut(&mut self, a: V, b: V, c: V, colour: [u8; 3]) {
        let cam = [self.to_cam(a), self.to_cam(b), self.to_cam(c)];
        if cam.iter().all(|p| p[2] < NEAR) {
            return;
        }
        let mut poly: [V; 4] = [[0.0; 3]; 4];
        let mut n_out = 0;
        for i in 0..3 {
            let (p, q) = (cam[i], cam[(i + 1) % 3]);
            let (pin, qin) = (p[2] >= NEAR, q[2] >= NEAR);
            if pin {
                poly[n_out] = p;
                n_out += 1;
            }
            if pin != qin {
                let t = (NEAR - p[2]) / (q[2] - p[2]);
                poly[n_out] = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, NEAR];
                n_out += 1;
            }
        }
        let (cx, cy) = (self.w as f32 * 0.5, self.h as f32 * 0.5);
        let scr = |p: V, f: f32| [cx + p[0] / p[2] * f, cy - p[1] / p[2] * f, 1.0 / p[2]];
        let f = self.focal;
        for i in 1..n_out.saturating_sub(1) {
            self.fill(
                scr(poly[0], f),
                scr(poly[i], f),
                scr(poly[i + 1], f),
                colour,
            );
        }
    }

    /// A quad, given in order round its edge, as two triangles.
    pub fn quad(&mut self, p: [V; 4], n: V, albedo: [f32; 3]) {
        self.tri(p[0], p[1], p[2], n, albedo);
        self.tri(p[0], p[2], p[3], n, albedo);
    }

    fn fill(&mut self, a: V, b: V, c: V, colour: [u8; 3]) {
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-6 {
            return;
        }
        let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as i32;
        let max_x = a[0].max(b[0]).max(c[0]).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as i32;
        let max_y = a[1].max(b[1]).max(c[1]).ceil().min(self.h as f32 - 1.0) as i32;
        if min_x > max_x || min_y > max_y {
            return;
        }
        let inv_area = 1.0 / area;
        // Barycentric steps.
        let dx0 = -(c[1] - b[1]) * inv_area;
        let dx1 = -(a[1] - c[1]) * inv_area;
        let edge =
            |p: V, q: V, x: f32, y: f32| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]);
        for y in min_y..=max_y {
            if y as usize & self.skip_rows != 0 {
                continue;
            }
            let (px, py) = (min_x as f32 + 0.5, y as f32 + 0.5);
            let mut w0 = edge(b, c, px, py) * inv_area;
            let mut w1 = edge(c, a, px, py) * inv_area;
            let row = y as usize * self.w;
            for x in min_x..=max_x {
                if w0 >= 0.0 && w1 >= 0.0 && w0 + w1 <= 1.0 {
                    let w2 = 1.0 - w0 - w1;
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let i = row + x as usize;
                    if self.veiling {
                        if (self.over || z > self.inv[i]) && z > self.veil[i].1 {
                            self.veil[i] = (colour, z);
                        }
                    } else if z > self.inv[i] {
                        self.inv[i] = z;
                        self.col[i] = colour;
                        self.tag[i] = self.cur;
                    }
                }
                w0 += dx0;
                w1 += dx1;
            }
        }
    }

    /// Sky behind everything, fog over what is far, and a dark line where the
    /// depth jumps. Returns the picture.
    pub fn finish(mut self, sky: &Sky, fog_reach: f32) -> Vec<[u8; 3]> {
        let (w, h) = (self.w, self.h);
        let horizon = sky.horizon;
        let byte = look::sheet::byte;
        let fog_rgb = [horizon[0] * 255.0, horizon[1] * 255.0, horizon[2] * 255.0];
        let inv_depth = self.inv.clone();
        // Edge lines first, from depth, before fog flattens anything.
        let mut dark = vec![false; w * h];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let here = inv_depth[i];
                for j in [i + 1, i + w] {
                    if (j == i + 1 && x + 1 >= w) || j >= w * h {
                        continue;
                    }
                    let there = inv_depth[j];
                    // Relative jump in distance between neighbours.
                    let (near, far) = if here > there {
                        (here, there)
                    } else {
                        (there, here)
                    };
                    let jump = if far <= 0.0 {
                        f32::INFINITY
                    } else {
                        near / far - 1.0
                    };
                    if jump > 0.10 {
                        dark[if here > there { i } else { j }] = true;
                    }
                }
            }
        }
        for y in 0..h {
            // The sky for this row's pixels is computed per pixel: it depends
            // on the direction of the ray.
            for x in 0..w {
                let i = y * w + x;
                let z = inv_depth[i];
                if z <= 0.0 {
                    let sx = (x as f32 + 0.5 - w as f32 * 0.5) / self.focal;
                    let sy = -(y as f32 + 0.5 - h as f32 * 0.5) / self.focal;
                    let dir = unit(add(
                        self.fwd,
                        add(scale(self.right, sx), scale(self.up, sy)),
                    ));
                    self.col[i] = byte(sky_at(sky, dir[1]));
                    continue;
                }
                let dist = 1.0 / z;
                let t = (dist / fog_reach).clamp(0.0, 1.0);
                let fog = (t * t * 1.15).min(1.0) * 0.96;
                let c = self.col[i];
                let mut out = [0u8; 3];
                for k in 0..3 {
                    let mut v = c[k] as f32 * (1.0 - fog) + fog_rgb[k] * fog;
                    if dark[i] {
                        v *= 0.55 + 0.45 * fog;
                    }
                    out[k] = v.clamp(0.0, 255.0) as u8;
                }
                self.col[i] = out;
            }
        }
        self.lay_glow();
        self.mark_bodies(&inv_depth);
        self.lay_veil();
        self.col
    }

    /// The added light, on to the finished picture. By tables: a great
    /// crystal's pool is half the screen.
    fn lay_glow(&mut self) {
        if self.glow.is_empty() {
            return;
        }
        let (to_linear, to_srgb) = TABLES.get_or_init(|| {
            (
                std::array::from_fn(|v| linear_one(v as f32 / 255.0)),
                (0..=FINE)
                    .map(|v| (srgb_one(v as f32 / FINE as f32) * 255.0 + 0.5) as u8)
                    .collect(),
            )
        });
        let lit = self.lit_rows.0 * self.w..(self.lit_rows.1 + 1) * self.w;
        for (px, add) in self.col[lit.clone()].iter_mut().zip(&self.glow[lit]) {
            if *add == [0.0; 3] {
                continue;
            }
            for k in 0..3 {
                let v = to_linear[px[k] as usize] + add[k];
                px[k] = to_srgb[(v.min(1.0) * FINE as f32) as usize];
            }
        }
    }

    /// The veil over the finished picture: a tint, with a solid rim.
    fn lay_veil(&mut self) {
        if self.veil.is_empty() {
            return;
        }
        let (w, h) = (self.w, self.h);
        let there = |x: usize, y: usize| self.veil[y * w + x].1 > 0.0;
        for y in 0..h {
            for x in 0..w {
                if !there(x, y) {
                    continue;
                }
                let rim = (x > 0 && !there(x - 1, y))
                    || (x + 1 < w && !there(x + 1, y))
                    || (y > 0 && !there(x, y - 1))
                    || (y + 1 < h && !there(x, y + 1));
                let much = if rim { 0.95 } else { 0.6 };
                let i = y * w + x;
                for k in 0..3 {
                    let (under, over) = (self.col[i][k] as f32, self.veil[i].0[k] as f32);
                    self.col[i][k] = (under + (over - under) * much) as u8;
                }
            }
        }
    }

    /// **A marker for each body too small to see**: a 3x3 blot with a dark
    /// ring, at the body's head, drawn over the fog. At 320x180 a creature
    /// of a metre and a half is under a pixel from forty metres on, and the
    /// fog has taken most of its colour. The marker is not a bigger body: it
    /// is where one is, and it is skipped when something nearer stands over
    /// it in the picture (the nearest depth in the 3x3 round it is the
    /// body's own, or nothing else is in front), so it never shows what the
    /// player could not see.
    fn mark_bodies(&mut self, inv: &[f32]) {
        let marks = std::mem::take(&mut self.marks);
        for (p, rgb) in marks {
            let Some((x, y, z)) = self.project(p) else {
                continue;
            };
            let (cx, cy) = (x.floor() as i32, y.floor() as i32);
            if cx < 1 || cy < 1 || cx >= self.w as i32 - 1 || cy >= self.h as i32 - 1 {
                continue;
            }
            // Not hidden: nothing in the 3x3 is much nearer than the body.
            let mut nearest = 0.0f32;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let i = (cy + dy) as usize * self.w + (cx + dx) as usize;
                    nearest = nearest.max(inv[i]);
                }
            }
            if nearest > 1.06 / z {
                continue;
            }
            for dy in -2..=2i32 {
                for dx in -2..=2i32 {
                    let (px, py) = (cx + dx, cy + dy);
                    if px < 0 || py < 0 || px >= self.w as i32 || py >= self.h as i32 {
                        continue;
                    }
                    let ring = dx.abs() == 2 || dy.abs() == 2;
                    if ring && dx.abs() == dy.abs() {
                        continue;
                    }
                    let i = py as usize * self.w + px as usize;
                    self.col[i] = if ring { [24, 20, 28] } else { rgb };
                }
            }
        }
    }
}

fn linear_one(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb_one(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn linear(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(linear_one)
}

/// The steps of the table from linear light back to a byte.
const FINE: usize = 4095;
/// A byte to linear light, and linear light back.
static TABLES: std::sync::OnceLock<([f32; 256], Vec<u8>)> = std::sync::OnceLock::new();

/// The sky's colour for a ray at this height (the sine of its elevation).
pub fn sky_at(sky: &Sky, up: f32) -> [f32; 3] {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    if up >= 0.0 {
        mix(
            sky.horizon,
            sky.zenith,
            (up / 0.85).clamp(0.0, 1.0).powf(0.6),
        )
    } else {
        mix(sky.horizon, sky.ground, (-up * 5.0).clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Added light shows where nothing nearer stands, and not behind a wall.
    #[test]
    fn light_behind_a_wall_is_not_on_the_picture() {
        let at = |x: f32, y: f32, z: f32| [x, y, z];
        let glow = |wall: bool| {
            let mut cv = Canvas::new(64, 36, 1.0, at(0.0, 0.0, 0.0), at(0.0, 0.0, 1.0));
            if wall {
                let c = [at(-9.0, -9.0, 5.0), at(9.0, -9.0, 5.0), at(0.0, 9.0, 5.0)];
                cv.flat_tri(c[0], c[1], c[2], [0.5; 3]);
            }
            let p = [at(-2.0, -2.0, 9.0), at(2.0, -2.0, 9.0), at(0.0, 2.0, 9.0)];
            cv.glow_tri(p, [1.0; 3], [0.5, 0.8, 1.0]);
            cv.glow_taken().is_some()
        };
        assert!(glow(false));
        assert!(!glow(true));
    }
}
