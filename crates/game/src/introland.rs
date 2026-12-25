//! **The intro film's place**: the bowl the cart is dragged across, its
//! river and the hole the river goes down, the ground the tail tears, and the
//! one long body that snakes out from the tail's root.
//!
//! Country coordinates, in metres, +x the way the cart is dragged. The ground,
//! the trees and the river are made once; the film slides them past the cart
//! by `gone` (how far the country has gone by). Everything else is a function
//! of the time handed in, so any picture can be drawn on its own.
//!
//! The film calls [`setup`] once and queues [`show`] every picture:
//!
//! ```ignore
//! introland::setup(&mut commands, &mut meshes, &mut materials, run(LENGTH));
//! commands.queue(introland::show(introland::Show { t, gone, .. }));
//! ```

use bevy::pbr::{DistanceFog, FogFalloff, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::render::render_asset::RenderAssetUsages;

/// The middle of the waterfall's hole, and how far across half of it is.
pub const HOLE: Vec2 = Vec2::new(330.0, 40.0);
pub const HOLE_RADIUS: f32 = 22.5;

/// The bowl's middle and its two half widths, out to the rim's crest.
const BOWL: Vec2 = Vec2::new(175.0, 220.0);
const HALF: Vec2 = Vec2::new(525.0, 550.0);

/// The river's line, from the notch in the rim to the hole.
const RIVER: [(f32, f32); 14] = [
    (-470.0, 150.0),
    (-380.0, 118.0),
    (-300.0, 84.0),
    (-210.0, 98.0),
    (-130.0, 70.0),
    (-70.0, 57.0),
    (-10.0, 68.0),
    (55.0, 57.0),
    (120.0, 69.0),
    (185.0, 58.0),
    (240.0, 66.0),
    (282.0, 57.0),
    (306.0, 48.0),
    (320.0, 43.0),
];

/// One blow of the tail into the ground: when, where its middle is (country),
/// the way it lies (radians from +x toward +z) and how long.
#[derive(Clone, Copy)]
pub struct Slam {
    pub at: f32,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub long: f32,
}

/// The reveal: the tail's root now, the root when the wave set off (the line
/// the body lies on is laid from there and stays), and how far it has run.
#[derive(Clone, Copy)]
pub struct Reveal {
    pub from: Vec3,
    pub anchor: Vec3,
    pub u: f32,
}

/// One picture of the place.
#[derive(Clone, Copy)]
pub struct Show {
    /// The film's time in seconds.
    pub t: f32,
    /// How far the country has gone past the cart.
    pub gone: f32,
    /// Where the film's picture frame stands in the world.
    pub origin: Vec3,
    /// When the tail breaks out, and where (country x, z).
    pub burst: (f32, Vec2),
    pub slams: &'static [Slam],
    /// The country x the cart's furrow starts at, if it is being dragged.
    pub furrow_from: Option<f32>,
    /// Seconds since the ground went under the cart; negative before.
    pub cave: f32,
    pub body: Option<Reveal>,
}

/// `INTRO_BODY=<u>` draws the reveal that far along, for a still.
pub fn body_asked(from: Vec3) -> Option<Reveal> {
    let u = crate::platform::env_parsed::<f32>("INTRO_BODY")?;
    let from = from.with_y(0.0);
    Some(Reveal {
        from,
        anchor: from,
        u,
    })
}

// ---------------------------------------------------------------------------
// Arithmetic
// ---------------------------------------------------------------------------

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn hash(a: u32, b: u32) -> f32 {
    crate::shapes::hash01(a, b, 41)
}

/// Value noise, 0 to 1, a cell a metre.
fn noise(p: Vec2, seed: u32) -> f32 {
    let c = p.floor();
    let f = p - c;
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let h = |dx: i32, dz: i32| {
        crate::shapes::hash01((c.x as i32 + dx) as u32, (c.y as i32 + dz) as u32, seed)
    };
    let a = h(0, 0) + (h(1, 0) - h(0, 0)) * f.x;
    let b = h(0, 1) + (h(1, 1) - h(0, 1)) * f.x;
    a + (b - a) * f.y
}

fn to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let k = ((p - a).dot(d) / d.length_squared().max(0.001)).clamp(0.0, 1.0);
    p.distance(a + d * k)
}

fn to_river(p: Vec2) -> f32 {
    RIVER
        .windows(2)
        .map(|w| to_segment(p, w[0].into(), w[1].into()))
        .fold(f32::MAX, f32::min)
}

/// How high the ground stands. Exactly 0 where people run: within 45 m of the
/// line z = 0 from x = -80 to 420, and under the river.
pub fn ground(x: f32, z: f32) -> f32 {
    let p = Vec2::new(x, z);
    let off_line = to_segment(p, Vec2::new(-80.0, 0.0), Vec2::new(420.0, 0.0));
    let open = smooth(45.0, 130.0, off_line);
    let dry = smooth(12.0, 45.0, to_river(p));
    let rolling =
        ((noise(p / 70.0, 3) - 0.35) * 14.0 + (noise(p / 27.0, 5) - 0.5) * 4.0) * open * dry;

    let q = (p - BOWL) / HALF;
    let rho = q.length() + (noise(p / 95.0, 9) - 0.5) * 0.09;
    let high = 62.0 + 80.0 * noise(Vec2::new(q.y.atan2(q.x) * 3.2, 7.0), 11);
    // A long slope of fallen stuff, then two walls with a ledge between.
    let rise = 0.20 * smooth(0.68, 0.86, rho)
        + 0.42 * smooth(0.86, 0.90, rho)
        + 0.38 * smooth(0.93, 0.975, rho);
    let rough = (noise(p / 22.0, 13) - 0.5) * 16.0 * smooth(0.78, 0.9, rho);
    // Behind the crest it falls away, so the top is a ridge and not a shelf.
    let behind = 1.0 - 0.45 * smooth(1.03, 1.2, rho);
    // The river's notch.
    let notch = if x < 0.0 {
        smooth(14.0, 75.0, to_river(p))
    } else {
        1.0
    };
    rolling + (high * rise * behind + rough) * notch * open
}

/// Is this a place the ground's mesh is cut away from, at the end of the run.
fn cave_box(end: f32) -> (Vec2, Vec2) {
    (
        Vec2::new(end - 24.0, -24.0),
        Vec2::new((end + 56.0).min(HOLE.x - 14.0), 24.0),
    )
}

// ---------------------------------------------------------------------------
// Meshes
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Tris {
    points: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
}

fn linear(c: [f32; 3]) -> [f32; 4] {
    let l = Color::srgb(c[0], c[1], c[2]).to_linear();
    [l.red, l.green, l.blue, 1.0]
}

const GRASS: [f32; 3] = [0.34, 0.43, 0.21];
const GRASS2: [f32; 3] = [0.40, 0.46, 0.22];
const TURF: [f32; 3] = [0.28, 0.38, 0.17];
const DIRT: [f32; 3] = [0.42, 0.31, 0.20];
const EARTH: [f32; 3] = [0.24, 0.17, 0.12];
const ROCK: [f32; 3] = [0.44, 0.42, 0.40];
const ROCK2: [f32; 3] = [0.34, 0.33, 0.34];
const PLATE: [f32; 3] = [0.36, 0.27, 0.40];
const PLATE2: [f32; 3] = [0.47, 0.35, 0.47];
const BELLY: [f32; 3] = [0.66, 0.48, 0.40];
const BARK: [f32; 3] = [0.30, 0.20, 0.13];

impl Tris {
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, colour: [f32; 3]) {
        self.points
            .extend([a.to_array(), b.to_array(), c.to_array()]);
        self.colours.extend([linear(colour); 3]);
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, colour: [f32; 3]) {
        self.tri(a, b, c, colour);
        self.tri(a, c, d, colour);
    }

    /// A tapered prism from `a` to `b`.
    fn prism(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, colour: [f32; 3]) {
        let d = (b - a).normalize_or(Vec3::Y);
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let ring = |c: Vec3, r: f32, i: usize| {
            let w = std::f32::consts::TAU * i as f32 / sides as f32;
            c + (u * w.cos() + v * w.sin()) * r
        };
        for i in 0..sides {
            let (p, q) = (ring(a, ra, i), ring(a, ra, i + 1));
            let (r, s) = (ring(b, rb, i + 1), ring(b, rb, i));
            if rb > 0.0 {
                self.quad(p, q, r, s, colour);
                self.tri(b, s, r, colour);
            } else {
                self.tri(p, q, b, colour);
            }
        }
    }

    /// A fir of `h` metres, or a round crown.
    fn tree(&mut self, foot: Vec3, h: f32, round: bool, shade: f32) {
        let leaf = [
            0.16 + 0.07 * shade,
            0.30 + 0.09 * shade,
            0.16 + 0.03 * shade,
        ];
        self.prism(
            foot - Vec3::Y * 0.4,
            foot + Vec3::Y * h * 0.45,
            h * 0.05,
            h * 0.04,
            3,
            BARK,
        );
        if round {
            let mid = foot + Vec3::Y * h * 0.66;
            self.prism(mid - Vec3::Y * h * 0.3, mid, h * 0.12, h * 0.3, 5, leaf);
            self.prism(mid, mid + Vec3::Y * h * 0.34, h * 0.3, 0.0, 5, leaf);
        } else {
            self.prism(
                foot + Vec3::Y * h * 0.22,
                foot + Vec3::Y * h * 0.72,
                h * 0.24,
                0.0,
                6,
                leaf,
            );
            self.prism(
                foot + Vec3::Y * h * 0.52,
                foot + Vec3::Y * h,
                h * 0.18,
                0.0,
                6,
                leaf,
            );
        }
    }

    /// A torn slab of ground in a unit box: the top an uneven patchwork like
    /// the ground it came from, a broken brown rim showing round it, and a
    /// thick underside of crumbling earth.
    fn slab_of_ground(&mut self, seed: u32) {
        let (nx, nz) = (3usize, 3usize);
        // A jittered grid: its edge is the break.
        let at = |i: usize, j: usize| {
            let k = seed * 100 + (i * 7 + j) as u32;
            let edge = i == 0 || i == nx || j == 0 || j == nz;
            let jit = if edge { 0.17 } else { 0.20 };
            Vec2::new(
                i as f32 / nx as f32 - 0.5 + (hash(k, 170) - 0.5) * jit,
                j as f32 / nz as f32 - 0.5 + (hash(k, 171) - 0.5) * jit,
            ) * 0.90
        };
        let top = |i: usize, j: usize| {
            let p = at(i, j);
            Vec3::new(
                p.x,
                0.32 + 0.36 * hash(seed * 100 + (i * 7 + j) as u32, 172),
                p.y,
            )
        };
        let under = |i: usize, j: usize| {
            let p = at(i, j) * 0.72;
            let edge = i == 0 || i == nx || j == 0 || j == nz;
            let deep = if edge { 0.25 } else { 0.55 };
            Vec3::new(
                p.x,
                -deep - 0.5 * hash(seed * 100 + (i * 7 + j) as u32, 173),
                p.y,
            )
        };
        for i in 0..nx {
            for j in 0..nz {
                let k = seed * 31 + (i * 5 + j) as u32;
                let green =
                    |n: u32| [GRASS, GRASS2, TURF, GRASS][(hash(k * 2 + n, 174) * 3.99) as usize];
                let (a, b, c, d) = (top(i, j), top(i + 1, j), top(i + 1, j + 1), top(i, j + 1));
                if (i + j) % 2 == 0 {
                    self.tri(a, c, b, green(0));
                    self.tri(a, d, c, green(1));
                } else {
                    self.tri(a, d, b, green(0));
                    self.tri(b, d, c, green(1));
                }
                let earth = if k % 2 == 0 {
                    [0.34, 0.24, 0.16]
                } else {
                    [0.40, 0.29, 0.19]
                };
                self.quad(
                    under(i, j),
                    under(i + 1, j),
                    under(i + 1, j + 1),
                    under(i, j + 1),
                    earth,
                );
            }
        }
        // Round the outside: the brown lip, then the crumbling face.
        let mut round: Vec<(usize, usize)> = (0..nx).map(|i| (i, 0)).collect();
        round.extend((0..nz).map(|j| (nx, j)));
        round.extend((0..nx).map(|i| (nx - i, nz)));
        round.extend((0..nz).map(|j| (0, nz - j)));
        let lip = |n: usize| {
            let (i, j) = round[n % round.len()];
            let p = at(i, j) * (1.10 + 0.14 * hash(seed + n as u32 % round.len() as u32, 175));
            Vec3::new(p.x, top(i, j).y - 0.14, p.y)
        };
        for n in 0..round.len() {
            let ((i, j), (k, l)) = (round[n], round[(n + 1) % round.len()]);
            self.quad(top(i, j), top(k, l), lip(n + 1), lip(n), DIRT);
            let mid = (lip(n).lerp(under(i, j), 0.5) + lip(n + 1).lerp(under(k, l), 0.5)) * 0.5
                + Vec3::new(0.0, (hash(seed * 9 + n as u32, 176) - 0.7) * 0.3, 0.0);
            let dark = if n % 2 == 0 { [0.33, 0.23, 0.15] } else { DIRT };
            self.tri(lip(n), lip(n + 1), mid, dark);
            self.tri(lip(n + 1), under(k, l), mid, [0.37, 0.26, 0.17]);
            self.tri(under(k, l), under(i, j), mid, [0.30, 0.21, 0.14]);
            self.tri(under(i, j), lip(n), mid, dark);
        }
    }

    fn mesh(self) -> Mesh {
        let uvs = vec![[0.0f32, 0.0]; self.points.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_computed_flat_normals()
    }
}

/// Grid lines: `fine` apart between `a` and `b`, opening out beyond.
fn lines(lo: f32, a: f32, b: f32, hi: f32, fine: f32, extra: &[f32]) -> Vec<f32> {
    let mut out = vec![];
    let mut x = a;
    while x < b {
        out.push(x);
        x += fine;
    }
    out.push(b);
    let (mut x, mut step) = (a, fine);
    while x > lo {
        step = (step * 1.15).min(24.0);
        x -= step;
        out.push(x);
    }
    let (mut x, mut step) = (b, fine);
    while x < hi {
        step = (step * 1.15).min(24.0);
        x += step;
        out.push(x);
    }
    out.retain(|v| extra.iter().all(|e| (v - e).abs() > fine * 0.45));
    out.extend_from_slice(extra);
    out.sort_by(f32::total_cmp);
    out
}

/// The colour of the ground at a triangle: by how steep and how high.
fn ground_colour(a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    let mid = (a + b + c) / 3.0;
    let up = (b - a).cross(c - a).normalize_or(Vec3::Y).y.abs();
    let p = Vec2::new(mid.x, mid.z);
    let patch = noise(p / 34.0, 21);
    if up < 0.72 {
        if noise(Vec2::new(mid.y / 7.0, (p.x + p.y) / 60.0), 23) > 0.5 {
            ROCK
        } else {
            ROCK2
        }
    } else if up < 0.86 {
        if patch > 0.5 { DIRT } else { TURF }
    } else if mid.y > 40.0 {
        TURF
    } else if to_river(p) < 13.0 {
        DIRT
    } else {
        let base = if patch > 0.60 {
            GRASS2
        } else if patch < 0.30 {
            TURF
        } else if noise(p / 11.0, 22) > 0.73 {
            // Trodden and bare.
            [0.42, 0.40, 0.22]
        } else {
            GRASS
        };
        let k = 0.93 + 0.12 * hash((mid.x * 3.0) as i32 as u32, (mid.z * 3.0) as i32 as u32);
        base.map(|c| c * k)
    }
}

fn ground_mesh(end: f32) -> (Tris, Vec<(Vec3, Tris)>) {
    let (lo, hi) = cave_box(end);
    let xs = lines(
        BOWL.x - 640.0,
        -100.0,
        440.0,
        BOWL.x + 640.0,
        7.0,
        &[lo.x, hi.x],
    );
    let zs = lines(
        BOWL.y - 660.0,
        -90.0,
        100.0,
        BOWL.y + 660.0,
        7.0,
        &[lo.y, hi.y],
    );
    let (nx, nz) = (xs.len(), zs.len());
    // Every corner, jittered off the grid where it is rough, and drawn in to
    // the hole's lip where it would have been over it.
    let mut at = vec![Vec3::ZERO; nx * nz];
    let mut inside = vec![false; nx * nz];
    for i in 0..nx {
        for j in 0..nz {
            let (mut x, mut z) = (xs[i], zs[j]);
            let off_line = to_segment(
                Vec2::new(x, z),
                Vec2::new(-80.0, 0.0),
                Vec2::new(420.0, 0.0),
            );
            if off_line > 55.0 {
                let k = smooth(55.0, 90.0, off_line) * 5.0;
                x += (hash(i as u32, j as u32) - 0.5) * k;
                z += (hash(j as u32 + 999, i as u32) - 0.5) * k;
            }
            let d = Vec2::new(x, z) - HOLE;
            let lip = HOLE_RADIUS * (0.9 + 0.22 * noise(Vec2::new(d.y.atan2(d.x) * 4.0, 0.5), 31));
            if d.length() < lip + 3.5 {
                inside[i * nz + j] = d.length() < lip;
                let p = HOLE + d.normalize_or(Vec2::X) * lip;
                x = p.x;
                z = p.y;
            }
            at[i * nz + j] = Vec3::new(x, ground(x, z), z);
        }
    }
    let mut land = Tris::default();
    // The patch that falls in at the end, in pieces of its own.
    let (pw, ph) = ((hi.x - lo.x) / 4.0, (hi.y - lo.y) / 2.0);
    let mut patch: Vec<(Vec3, Tris)> = (0..8)
        .map(|n| {
            let c = Vec3::new(
                lo.x + pw * ((n / 2) as f32 + 0.5),
                0.0,
                lo.y + ph * ((n % 2) as f32 + 0.5),
            );
            (c, Tris::default())
        })
        .collect();
    for i in 0..nx - 1 {
        for j in 0..nz - 1 {
            let ids = [
                i * nz + j,
                i * nz + j + 1,
                (i + 1) * nz + j + 1,
                (i + 1) * nz + j,
            ];
            if ids.iter().all(|&k| inside[k]) {
                continue;
            }
            let [a, b, c, d] = ids.map(|k| at[k]);
            let mid = Vec2::new(xs[i] + xs[i + 1], zs[j] + zs[j + 1]) * 0.5;
            let falls = mid.x > lo.x && mid.x < hi.x && mid.y > lo.y && mid.y < hi.y;
            for [a, b, c] in [[a, b, c], [a, c, d]] {
                let colour = ground_colour(a, b, c);
                if falls {
                    let n = (((mid.x - lo.x) / pw) as usize).min(3) * 2 + usize::from(mid.y > 0.0);
                    let (o, t) = (patch[n].0, &mut patch[n].1);
                    t.tri(a - o, b - o, c - o, colour);
                } else {
                    land.tri(a, b, c, colour);
                }
            }
        }
    }
    for (_, t) in &mut patch {
        let (w, h) = (pw * 0.5, ph * 0.5);
        let corners = [
            Vec3::new(-w, 0.0, -h),
            Vec3::new(w, 0.0, -h),
            Vec3::new(w, 0.0, h),
            Vec3::new(-w, 0.0, h),
        ];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            t.quad(a, b, b - Vec3::Y * 3.0, a - Vec3::Y * 3.0, EARTH);
        }
    }
    // The hole's throat, going down into the dark.
    let sides = 40;
    let ring = |i: usize, depth: f32, k: f32| {
        let w = std::f32::consts::TAU * (i % sides) as f32 / sides as f32;
        let lip = HOLE_RADIUS
            * (0.9 + 0.22 * noise(Vec2::new(Vec2::from_angle(w).to_angle() * 4.0, 0.5), 31));
        let p = HOLE + Vec2::from_angle(w) * lip * k;
        Vec3::new(p.x, -depth, p.y)
    };
    for i in 0..sides {
        let rows = [
            (0.0, 1.0, DIRT),
            (4.0, 0.97, EARTH),
            (14.0, 0.9, ROCK2),
            (34.0, 0.85, [0.16, 0.15, 0.18]),
            (80.0, 0.8, [0.03, 0.03, 0.05]),
        ];
        for w in rows.windows(2) {
            let ((d0, k0, c), (d1, k1, _)) = (w[0], w[1]);
            land.quad(
                ring(i, d0, k0),
                ring(i + 1, d0, k0),
                ring(i + 1, d1, k1),
                ring(i, d1, k1),
                c,
            );
        }
        land.tri(
            Vec3::new(HOLE.x, -80.0, HOLE.y),
            ring(i + 1, 80.0, 0.8),
            ring(i, 80.0, 0.8),
            [0.02, 0.02, 0.04],
        );
    }
    (land, patch)
}

/// Stands of trees, and boulders at the walls' feet.
fn growth_mesh(end: f32) -> Tris {
    let mut out = Tris::default();
    let (lo, hi) = cave_box(end);
    // A stand: its middle and how wide. Some placed by hand near the way,
    // the rest thrown over the bowl.
    let mut stands: Vec<(Vec2, f32, u32)> = vec![
        (Vec2::new(-55.0, -52.0), 16.0, 22),
        (Vec2::new(25.0, -62.0), 22.0, 34),
        (Vec2::new(75.0, -45.0), 10.0, 10),
        (Vec2::new(150.0, -55.0), 18.0, 24),
        (Vec2::new(235.0, -70.0), 26.0, 40),
        (Vec2::new(345.0, -48.0), 15.0, 18),
        (Vec2::new(-35.0, 90.0), 18.0, 26),
        (Vec2::new(62.0, 40.0), 8.0, 7),
        (Vec2::new(105.0, 92.0), 24.0, 34),
        (Vec2::new(215.0, 88.0), 14.0, 16),
        (Vec2::new(-95.0, 36.0), 14.0, 18),
        (Vec2::new(392.0, 75.0), 20.0, 26),
    ];
    for n in 0..70u32 {
        let a = hash(n, 1) * std::f32::consts::TAU;
        let r = hash(n, 2).sqrt() * 0.86;
        let p = BOWL + Vec2::from_angle(a) * r * HALF;
        if to_segment(p, Vec2::new(-90.0, 0.0), Vec2::new(430.0, 0.0)) < 90.0 {
            continue;
        }
        stands.push((p, 12.0 + 30.0 * hash(n, 3), 6 + (hash(n, 4) * 22.0) as u32));
    }
    for (s, &(mid, wide, count)) in stands.iter().enumerate() {
        for k in 0..count {
            let seed = s as u32 * 101 + k;
            let p = mid
                + Vec2::from_angle(hash(seed, 5) * std::f32::consts::TAU)
                    * wide
                    * hash(seed, 6).powf(0.7);
            let clear = to_segment(p, Vec2::new(-90.0, 0.0), Vec2::new(430.0, 0.0)) > 24.0
                && to_river(p) > 11.0
                && p.distance(HOLE) > HOLE_RADIUS + 6.0
                && !(p.x > lo.x - 4.0 && p.x < hi.x + 4.0 && p.y > lo.y - 4.0 && p.y < hi.y + 4.0);
            if !clear {
                continue;
            }
            let foot = Vec3::new(p.x, ground(p.x, p.y), p.y);
            out.tree(
                foot,
                5.0 + 5.0 * hash(seed, 7),
                hash(s as u32, 8) > 0.68,
                hash(seed, 9),
            );
        }
    }
    // Trees along the crest: they give the walls their size.
    for n in 0..300u32 {
        let a = hash(n / 6, 40) * std::f32::consts::TAU + (hash(n, 41) - 0.5) * 0.16;
        let r = 0.99 + 0.07 * hash(n, 42);
        let p = BOWL + Vec2::from_angle(a) * r * HALF;
        if to_river(p) < 30.0 {
            continue;
        }
        out.tree(
            Vec3::new(p.x, ground(p.x, p.y), p.y),
            8.0 + 5.0 * hash(n, 43),
            false,
            hash(n, 44),
        );
    }
    // The track the column walks: trodden bare, two old wheel ruts in it.
    let mut strip = |from: Vec2, to: Vec2, wide: f32, y: f32, colour: [f32; 3], seed: u32| {
        let n = (from.distance(to) / 3.0).ceil().max(1.0) as u32;
        let side = (to - from).normalize().perp();
        let edge = |k: u32, s: f32| {
            let along = from.lerp(to, k as f32 / n as f32)
                + side * (noise(Vec2::new(k as f32 / 4.0, 0.3), seed) - 0.5) * 1.6;
            let ragged = 0.65 + 0.7 * hash(k * 2 + u32::from(s > 0.0), seed);
            let p = along + side * s * wide * 0.5 * ragged;
            Vec3::new(p.x, ground(p.x, p.y) + y, p.y)
        };
        for k in 0..n {
            out.quad(
                edge(k, -1.0),
                edge(k, 1.0),
                edge(k + 1, 1.0),
                edge(k + 1, -1.0),
                colour,
            );
        }
    };
    strip(
        Vec2::new(-90.0, 7.0),
        Vec2::new(46.0, 5.0),
        6.5,
        0.015,
        [0.41, 0.38, 0.21],
        120,
    );
    for (z, seed) in [(5.2, 121), (8.4, 122)] {
        strip(
            Vec2::new(-90.0, z),
            Vec2::new(42.0, z - 1.0),
            0.55,
            0.03,
            [0.35, 0.28, 0.17],
            seed,
        );
    }
    // The creature's trail from an earlier passing: a torn band healing
    // over, its lips thrown up and grown green again.
    let old = [
        Vec2::new(-90.0, 34.0),
        Vec2::new(-35.0, 21.0),
        Vec2::new(5.0, 17.0),
        Vec2::new(45.0, 22.0),
        Vec2::new(90.0, 36.0),
    ];
    for (k, w) in old.windows(2).enumerate() {
        strip(w[0], w[1], 4.6, 0.022, [0.37, 0.30, 0.18], 123 + k as u32);
        strip(w[0], w[1], 1.8, 0.035, [0.27, 0.20, 0.13], 130 + k as u32);
    }
    for n in 0..90u32 {
        let k = ((hash(n, 140) * 4.0) as usize).min(3);
        let (a, b) = (old[k], old[k + 1]);
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let p = a.lerp(b, hash(n, 141)) + (b - a).normalize().perp() * side * (2.4 + hash(n, 142));
        let foot = Vec3::new(p.x, ground(p.x, p.y), p.y);
        // A clod or a tipped old sod.
        let h = 0.25 + 0.5 * hash(n, 143);
        out.prism(
            foot - Vec3::Y * 0.1,
            foot + Vec3::new((hash(n, 144) - 0.5) * 0.8, h, side * 0.4),
            0.55 + 0.5 * hash(n, 145),
            0.2,
            5,
            if n % 3 == 0 { DIRT } else { TURF },
        );
    }
    // Tussocks by the track: clumps of blades.
    for n in 0..110u32 {
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let p = Vec2::new(
            -50.0 + 110.0 * hash(n, 150),
            6.5 + side * (3.6 + 5.0 * hash(n, 151)),
        );
        let foot = Vec3::new(p.x, ground(p.x, p.y), p.y);
        for k in 0..4u32 {
            let lean = Vec3::new(hash(n * 4 + k, 152) - 0.5, 0.0, hash(n * 4 + k, 153) - 0.5);
            let h = 0.3 + 0.3 * hash(n * 4 + k, 154);
            out.prism(
                foot + lean * 0.3,
                foot + lean * 0.8 + Vec3::Y * h,
                0.09,
                0.0,
                3,
                if n % 3 == 0 { [0.55, 0.52, 0.27] } else { TURF },
            );
        }
    }
    // Tufts and small stones near the way: what goes by closest.
    for n in 0..700u32 {
        let p = Vec2::new(-90.0 + 510.0 * hash(n, 45), (hash(n, 46) - 0.5) * 110.0);
        if to_river(p) < 9.0
            || p.distance(HOLE) < HOLE_RADIUS + 2.0
            || (p.x > lo.x - 1.0 && p.x < hi.x + 1.0 && p.y.abs() < hi.y + 1.0)
        {
            continue;
        }
        let foot = Vec3::new(p.x, ground(p.x, p.y), p.y);
        let h = 0.18 + 0.3 * hash(n, 47);
        out.prism(
            foot,
            foot + Vec3::new(hash(n, 48) - 0.5, 1.0, 0.0) * h,
            0.22,
            0.0,
            3,
            if n % 5 == 0 {
                ROCK
            } else if n % 2 == 0 {
                TURF
            } else {
                GRASS2
            },
        );
    }
    // Fallen rock under the walls, and stones by the river.
    for n in 0..260u32 {
        let p = if n < 170 {
            let a = hash(n / 4, 50) * std::f32::consts::TAU + (hash(n, 51) - 0.5) * 0.12;
            BOWL + Vec2::from_angle(a) * (0.76 + 0.12 * hash(n, 52)) * HALF
        } else {
            let k = 3 + (hash(n, 53) * 10.0) as usize;
            let (a, b): (Vec2, Vec2) = (RIVER[k].into(), RIVER[k + 1].into());
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            a.lerp(b, hash(n, 54)) + (b - a).normalize().perp() * side * (9.0 + 4.0 * hash(n, 55))
        };
        if p.distance(HOLE) < HOLE_RADIUS + 2.0 {
            continue;
        }
        let r = if n < 170 {
            2.0 + 7.0 * hash(n, 56).powi(2)
        } else {
            0.6 + 1.3 * hash(n, 56)
        };
        let foot = Vec3::new(p.x, ground(p.x, p.y), p.y);
        let lean = Vec3::new(hash(n, 57) - 0.5, 1.0, hash(n, 58) - 0.5) * r;
        out.prism(
            foot - Vec3::Y * r * 0.3,
            foot + lean * 0.8,
            r,
            r * 0.45,
            5,
            if n % 3 == 0 { ROCK2 } else { ROCK },
        );
    }
    out
}

/// The river: a dark bed, the bright water over it, and lighter streaks. With
/// `bright`, only the water.
fn river_mesh() -> (Tris, Tris) {
    // The line smoothed, a point every few metres.
    let pts: Vec<Vec2> = RIVER.iter().map(|&p| p.into()).collect();
    let mut fine = spline(&pts, 8);
    fine.push(*pts.last().unwrap());
    // The last of it runs over the lip.
    let dir = (HOLE - fine[fine.len() - 1]).normalize();
    for k in 1..=5 {
        let p = fine[fine.len() - 1] + dir * 1.6 * k as f32;
        if p.distance(HOLE) > HOLE_RADIUS * 0.86 {
            fine.push(p);
        }
    }
    let (mut bed, mut water) = (Tris::default(), Tris::default());
    let band = |t: &mut Tris, i: usize, half: [f32; 2], off: [f32; 2], y: f32, c: [f32; 3]| {
        let side = |k: usize| {
            (fine[(k + 1).min(fine.len() - 1)] - fine[k.saturating_sub(1)])
                .normalize()
                .perp()
        };
        let at = |k: usize, s: f32, e: usize| {
            let p = fine[k] + side(k) * (off[e] + s * half[e]);
            Vec3::new(p.x, ground(p.x, p.y) + y, p.y)
        };
        t.quad(
            at(i, -1.0, 0),
            at(i, 1.0, 0),
            at(i + 1, 1.0, 1),
            at(i + 1, -1.0, 1),
            c,
        );
    };
    for i in 0..fine.len() - 1 {
        let w = |k: usize| 7.0 + 1.6 * (noise(Vec2::new(k as f32 / 5.0, 0.0), 61) - 0.5);
        band(
            &mut bed,
            i,
            [w(i) + 2.2, w(i + 1) + 2.2],
            [0.0; 2],
            0.04,
            [0.12, 0.17, 0.18],
        );
        band(
            &mut water,
            i,
            [w(i), w(i + 1)],
            [0.0; 2],
            0.10,
            if i % 7 < 3 {
                [0.30, 0.60, 0.80]
            } else {
                [0.36, 0.66, 0.85]
            },
        );
        if i % 3 == 0 {
            let off = (hash(i as u32, 62) - 0.5) * 9.0;
            band(
                &mut water,
                i,
                [0.15, 0.6],
                [off, off + 0.8],
                0.14,
                [0.86, 0.94, 1.0],
            );
        }
    }
    // Falling into the hole.
    let end = fine[fine.len() - 1];
    let across = dir.perp() * 6.5;
    for k in 0..6 {
        let at = |k: usize, s: f32| {
            let drop = (k as f32).powi(2) * 2.0;
            let p = end + dir * 2.2 * k as f32 + across * s * (1.0 - 0.08 * k as f32);
            Vec3::new(p.x, 0.1 - drop, p.y)
        };
        water.quad(
            at(k, -1.0),
            at(k, 1.0),
            at(k + 1, 1.0),
            at(k + 1, -1.0),
            if k % 2 == 0 {
                [0.55, 0.78, 0.92]
            } else {
                [0.8, 0.9, 1.0]
            },
        );
    }
    (bed, water)
}

/// A smooth line through the points, `per` pieces a span.
fn spline(p: &[Vec2], per: usize) -> Vec<Vec2> {
    let n = p.len();
    let mut out = Vec::new();
    for i in 0..n - 1 {
        let (a, b, c, d) = (
            p[i.saturating_sub(1)],
            p[i],
            p[i + 1],
            p[(i + 2).min(n - 1)],
        );
        for k in 0..per {
            let s = k as f32 / per as f32;
            out.push(
                0.5 * (2.0 * b
                    + (c - a) * s
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * s * s
                    + (3.0 * b - a - 3.0 * c + d) * s * s * s),
            );
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The body
// ---------------------------------------------------------------------------

/// One ring of the body, one across and one long (along +z), its back to +y:
/// the belly, three plates lapping the next, and with `spine` a spike.
fn segment(spine: bool, alt: bool) -> Tris {
    let mut t = Tris::default();
    let plate = if alt { PLATE2 } else { PLATE };
    let ring = |z: f32, r: f32, i: usize| {
        let w = std::f32::consts::TAU * i as f32 / 10.0;
        Vec3::new(w.sin() * r, w.cos() * r, z)
    };
    for i in 0..10 {
        // Belly, running into its neighbours so that no gap can open.
        t.quad(
            ring(-0.8, 0.9, i),
            ring(0.8, 0.9, i),
            ring(0.8, 0.9, i + 1),
            ring(-0.8, 0.9, i + 1),
            BELLY,
        );
    }
    // Roof tiles: a row along the back and one down each flank, each plate a
    // third longer than the spacing and tipped a little up at its tail edge.
    for (from, to, shift, out) in [
        (-1.25f32, 1.25f32, 0.0f32, 0.02f32),
        (1.05, 2.5, 0.42, 0.0),
        (-2.5, -1.05, 0.42, 0.0),
    ] {
        let n = 3;
        for i in 0..n {
            let a = from + (to - from) * i as f32 / n as f32;
            let b = from + (to - from) * (i + 1) as f32 / n as f32;
            let p = |w: f32, z: f32, r: f32| Vec3::new(w.sin() * r, w.cos() * r, z + shift);
            let (lo, hi) = (-0.74, 0.74);
            let (rl, rh) = (1.13 + out, 0.95 + out);
            t.quad(
                p(a, lo, rl),
                p(a, hi, rh),
                p(b, hi, rh),
                p(b, lo, rl),
                plate,
            );
            t.quad(
                p(a, lo, 0.9),
                p(a, lo, rl),
                p(b, lo, rl),
                p(b, lo, 0.9),
                [0.27, 0.19, 0.32],
            );
        }
    }
    // The ridge of spines.
    let tall = if spine { 1.75 } else { 1.5 };
    t.prism(
        Vec3::new(0.0, 0.95, 0.25),
        Vec3::new(0.0, tall, -0.6),
        0.28,
        0.0,
        4,
        ROCK,
    );
    t
}

/// The line the body lies along, a point about every 4 m, with how far along.
fn body_line(r: &Reveal) -> Vec<(Vec2, f32)> {
    let a = Vec2::new(r.anchor.x, r.anchor.z);
    let from = Vec2::new(r.from.x, r.from.z);
    // Out to the left, round behind the cart, and on along the far side to
    // over the rim.
    let mut pts = vec![from];
    for (dx, dz) in [
        (8.0, -34.0),
        (-42.0, -82.0),
        (-118.0, -74.0),
        (-170.0, -6.0),
        (-138.0, 88.0),
        (-30.0, 132.0),
        (100.0, 170.0),
        (185.0, 280.0),
        (170.0, 430.0),
        (30.0, 560.0),
        (-20.0, 700.0),
        (-10.0, 850.0),
    ] {
        pts.push(a + Vec2::new(dx, dz));
    }
    let fine = spline(&pts, 24);
    let mut out: Vec<(Vec2, f32)> = vec![(fine[0], 0.0)];
    for p in fine {
        let (last, s) = out[out.len() - 1];
        let d = p.distance(last);
        if d > 3.0 {
            out.push((p, s + d));
        }
    }
    out
}

fn along(line: &[(Vec2, f32)], s: f32) -> (Vec2, Vec2) {
    let i = line.partition_point(|p| p.1 < s).clamp(1, line.len() - 1);
    let (a, b) = (line[i - 1], line[i]);
    let k = ((s - a.1) / (b.1 - a.1).max(0.001)).clamp(0.0, 1.5);
    (a.0.lerp(b.0, k), (b.0 - a.0).normalize_or(Vec2::X))
}

/// Half the body's thickness at `s` metres from the tail's root, of `all`.
fn girth(s: f32, all: f32) -> f32 {
    2.6 + 31.0 * (s / all).clamp(0.0, 1.0).powf(0.7)
}

/// Where the middle of the body is at `s`, and which way it runs, when the
/// wave's front is at `front`.
fn spine_at(line: &[(Vec2, f32)], s: f32, front: f32, t: f32) -> (Vec3, f32, f32) {
    let all = line[line.len() - 1].1;
    let r = girth(s, all);
    // Risen: nothing at the front, wholly up a way behind it.
    let k = smooth(0.0, 1.0, (front - s) / (25.0 + r * 3.0));
    let (p, dir) = along(line, s);
    // It works as it goes: coils from side to side, and heaves up and down
    // over longer humps, never right under.
    let loose = smooth(10.0, 110.0, s);
    let phase = (s + 30.0).sqrt() * 0.62 - t * 1.5;
    let p = p + dir.perp() * phase.sin() * (6.0 + r * 0.7) * loose;
    let hump = (phase * 2.3 + 1.0).sin();
    let up = r * (-1.25 + 1.55 * k) + r * 0.55 * hump * k * loose;
    let base = ground(p.x, p.y);
    // The first metres come up out of the root itself.
    let y = base + up * loose + (1.0 - loose) * 1.0;
    (Vec3::new(p.x, y, p.y), r, k)
}

// ---------------------------------------------------------------------------
// What is kept
// ---------------------------------------------------------------------------

#[derive(Resource)]
struct Land {
    /// Slides past the cart: everything of the country hangs off it.
    root: Entity,
    paint: Handle<StandardMaterial>,
    /// The pieces that fall in at the end, and where each started.
    patch: Vec<(Entity, Vec3)>,
    under: Entity,
    segments: [Handle<Mesh>; 4],
    sheets: Vec<Handle<Mesh>>,
    trees: Handle<Mesh>,
    hump: Handle<Mesh>,
    block: Handle<Mesh>,
    crack: Handle<Mesh>,
    /// From the middle out one metre, one across: a piece of a hole's dark.
    wedge: Handle<Mesh>,
    /// Pieces put out again each picture.
    pool: Vec<Entity>,
}

pub fn setup(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    end: f32,
) {
    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.96,
        reflectance: 0.12,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let shine = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(0.04, 0.10, 0.17),
        perceptual_roughness: 0.25,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let root = commands
        .spawn((Transform::IDENTITY, Visibility::Visible))
        .id();
    let mut hang =
        |commands: &mut Commands, mesh: Tris, paint: &Handle<StandardMaterial>, at: Vec3| {
            let e = commands
                .spawn((
                    Mesh3d(meshes.add(mesh.mesh())),
                    MeshMaterial3d(paint.clone()),
                    Transform::from_translation(at),
                    Visibility::Inherited,
                ))
                .id();
            commands.entity(root).add_child(e);
            e
        };
    let (land, patch) = ground_mesh(end);
    let growth = growth_mesh(end);
    let (bed, water) = river_mesh();
    let count =
        (land.points.len() + growth.points.len() + bed.points.len() + water.points.len()) / 3;
    eprintln!("introland: {count} triangles made once");
    let e = hang(commands, land, &paint, Vec3::ZERO);
    commands.entity(e).insert(NotShadowCaster);
    // The walls shade themselves badly from so far; the trees do cast.
    hang(commands, growth, &paint, Vec3::ZERO);
    let e = hang(commands, bed, &paint, Vec3::ZERO);
    commands.entity(e).insert(NotShadowCaster);
    let e = hang(commands, water, &shine, Vec3::ZERO);
    commands.entity(e).insert(NotShadowCaster);
    let patch: Vec<(Entity, Vec3)> = patch
        .into_iter()
        .map(|(at, mesh)| (hang(commands, mesh, &paint, at), at))
        .collect();
    // What is under the patch once it has gone.
    let (lo, hi) = cave_box(end);
    let mut pit = Tris::default();
    let c = [
        Vec3::new(lo.x, 0.0, lo.y),
        Vec3::new(hi.x, 0.0, lo.y),
        Vec3::new(hi.x, 0.0, hi.y),
        Vec3::new(lo.x, 0.0, hi.y),
    ];
    for k in 0..4 {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let d = Vec3::Y;
        pit.quad(a - d * 0.05, b - d * 0.05, b - d * 12.0, a - d * 12.0, DIRT);
        pit.quad(
            a - d * 12.0,
            b - d * 12.0,
            b - d * 45.0,
            a - d * 45.0,
            EARTH,
        );
    }
    pit.quad(
        c[0] - Vec3::Y * 45.0,
        c[1] - Vec3::Y * 45.0,
        c[2] - Vec3::Y * 45.0,
        c[3] - Vec3::Y * 45.0,
        [0.02, 0.02, 0.04],
    );
    let under = hang(commands, pit, &paint, Vec3::ZERO);

    let mut add = |t: Tris| meshes.add(t.mesh());
    let segments = [
        add(segment(false, false)),
        add(segment(true, false)),
        add(segment(false, true)),
        add(segment(true, true)),
    ];
    let sheets = (0..4)
        .map(|n| {
            let mut t = Tris::default();
            t.slab_of_ground(300 + n);
            add(t)
        })
        .collect();
    let mut tree = Tris::default();
    tree.tree(Vec3::ZERO, 8.0, false, 0.5);
    let trees = add(tree);
    // A low heaved dome of turf, ragged, one across and one high.
    let mut dome = Tris::default();
    let ring = |j: usize, i: usize| {
        let w = std::f32::consts::TAU * (i % 9) as f32 / 9.0;
        let (r, y) = [(1.0, -0.1), (0.72, 0.55), (0.38, 0.9)][j];
        let k = 0.85 + 0.3 * hash((j * 9 + i % 9) as u32, 70);
        Vec3::new(w.cos() * r * k, y * k, w.sin() * r * k)
    };
    for i in 0..9 {
        for j in 0..2 {
            let colour = if (i + j) % 4 == 0 {
                EARTH
            } else if j == 0 {
                DIRT
            } else {
                TURF
            };
            dome.quad(
                ring(j, i),
                ring(j, i + 1),
                ring(j + 1, i + 1),
                ring(j + 1, i),
                colour,
            );
        }
        dome.tri(Vec3::Y, ring(2, i), ring(2, i + 1), GRASS);
    }
    let hump = add(dome);
    let mut flat = Tris::default();
    flat.quad(
        Vec3::new(-0.5, 0.0, -0.5),
        Vec3::new(0.5, 0.0, -0.5),
        Vec3::new(0.5, 0.0, 0.5),
        Vec3::new(-0.5, 0.0, 0.5),
        [0.07, 0.04, 0.04],
    );
    let crack = add(flat);
    let mut wedge = Tris::default();
    wedge.tri(
        Vec3::ZERO,
        Vec3::new(1.05, 0.0, 0.5),
        Vec3::new(1.05, 0.0, -0.5),
        [0.05, 0.03, 0.03],
    );
    let wedge = add(wedge);
    let mut bank = Tris::default();
    bank.prism(
        Vec3::new(0.0, 0.0, -0.5),
        Vec3::new(0.0, 0.0, 0.5),
        0.5,
        0.42,
        5,
        [0.32, 0.23, 0.15],
    );
    let block = add(bank);
    commands.insert_resource(Land {
        root,
        paint,
        patch,
        under,
        segments,
        sheets,
        trees,
        hump,
        block,
        crack,
        wedge,
        pool: Vec::new(),
    });
}

/// The pieces of one picture, in country coordinates.
#[derive(Default)]
struct Out(Vec<(Handle<Mesh>, Transform)>);

impl Land {
    fn flat(&self, out: &mut Out, a: Vec2, b: Vec2, wide: f32, y: f32) {
        let d = b - a;
        let at = (a + b) * 0.5;
        out.0.push((
            self.crack.clone(),
            Transform {
                translation: Vec3::new(at.x, y, at.y),
                rotation: Quat::from_rotation_y(-d.y.atan2(d.x)),
                scale: Vec3::new(d.length(), 1.0, wide),
            },
        ));
    }

    /// A torn sheet of turf standing up from its near edge at `foot`, leaning
    /// away along `out_dir`, `up` radians from flat.
    fn slab(&self, out: &mut Out, seed: u32, foot: Vec3, out_dir: Vec2, size: Vec3, up: f32) {
        // Nothing stands in a running line.
        let reach = |p: Vec2| super::introfilm::RUN_LINES.iter().any(|&(x, z)| p.distance(Vec2::new(x, z)) < 2.0);
        let mid = Vec2::new(foot.x, foot.z);
        if [0.0, 0.5, 1.0].iter().any(|&k| reach(mid + out_dir * size.x * 0.85 * k)) {
            return;
        }
        let d = Vec3::new(out_dir.x, 0.0, out_dir.y);
        let turn = Quat::from_rotation_arc(Vec3::X, d) * Quat::from_rotation_z(up);
        let at = foot + turn * Vec3::X * size.x * 0.42;
        out.0.push((
            self.sheets[seed as usize % 4].clone(),
            Transform {
                translation: at,
                rotation: turn,
                scale: size,
            },
        ));
    }

    /// A raised bank of thrown earth from `a` to `b`.
    fn bank(&self, out: &mut Out, a: Vec2, b: Vec2, wide: f32, high: f32) {
        let trodden = super::introfilm::RUN_LINES.iter().any(|&(x, z)| {
            let p = Vec2::new(x, z);
            let d = b - a;
            let k = ((p - a).dot(d) / d.length_squared().max(0.01)).clamp(0.0, 1.0);
            p.distance(a + d * k) < 2.0 + wide * 0.5
        });
        let high = if trodden { high.min(0.08) } else { high };
        let d = b - a;
        let at = (a + b) * 0.5;
        out.0.push((
            self.block.clone(),
            Transform {
                translation: Vec3::new(at.x, 0.0, at.y),
                rotation: Quat::from_rotation_y(d.x.atan2(d.y)),
                scale: Vec3::new(wide, high * 2.0, d.length() * 1.15),
            },
        ));
    }

    /// The ground torn by the tail up to `s.t`, and the cart's furrow.
    fn scars(&self, s: &Show, out: &mut Out) {
        let t = s.t;
        let (when, at) = s.burst;
        // Before it breaks out: a crack running toward us, and the ground
        // swelling along it.
        let from = at + Vec2::new(48.0, -9.0);
        let run = smooth(when - 1.3, when - 0.1, t);
        let mut last = from;
        for n in 1..=12u32 {
            let k = n as f32 / 12.0;
            if k > run + 0.01 {
                break;
            }
            let jag = if n == 12 {
                0.0
            } else {
                (hash(n, 80) - 0.5) * 4.0
            };
            let next = from.lerp(at, k) + Vec2::new(0.0, jag);
            self.flat(out, last, next, 0.35 + 1.3 * k, 0.05);
            if n % 3 == 0 {
                for side in [-1.0f32, 1.0] {
                    let to = next
                        + Vec2::new(-2.0 - 3.0 * hash(n, 81), side * (2.0 + 3.0 * hash(n, 82)));
                    self.flat(out, next, to, 0.3, 0.052);
                    self.slab(
                        out,
                        n,
                        Vec3::new(next.x, -0.1, next.y),
                        Vec2::new(0.2, side).normalize(),
                        Vec3::new(2.6, 0.5, 3.6),
                        0.28 * smooth(k, k + 0.3, run),
                    );
                }
            }
            last = next;
        }
        if t < when && run > 0.0 {
            let p = from.lerp(at, run);
            let high = 0.3 + 1.6 * smooth(when - 0.5, when, t);
            out.0.push((
                self.hump.clone(),
                Transform::from_xyz(p.x, 0.0, p.y).with_scale(Vec3::new(
                    3.0 + 2.5 * run,
                    high,
                    3.0 + 2.5 * run,
                )),
            ));
        }
        // The hole: dark, a raised lip of earth, slabs tipped up and left.
        let open = smooth(when, when + 0.45, t);
        if open > 0.0 {
            let sides = 9u32;
            // Broken, not round; held short of the cart's rut on the near side.
            let ring = |i: u32| {
                let w = std::f32::consts::TAU * (i % sides) as f32 / sides as f32
                    + 0.5 * (hash(i % sides, 82) - 0.5);
                let d = Vec2::from_angle(w);
                let k = (0.6 + 0.7 * hash(i % sides, 83)) * (0.35 + 0.65 * open);
                at + Vec2::new(d.x * 6.5, d.y * if d.y > 0.0 { 3.6 } else { 6.5 }) * k
            };
            for i in 0..sides {
                let (a, b) = (ring(i), ring(i + 1));
                let d = (a + b) * 0.5 - at;
                out.0.push((
                    self.wedge.clone(),
                    Transform {
                        translation: Vec3::new(at.x, 0.09, at.y),
                        rotation: Quat::from_rotation_y(-d.y.atan2(d.x)),
                        scale: Vec3::new(d.length(), 1.0, a.distance(b) * 1.15),
                    },
                ));
                // Low rubble, and an open gap on the far end.
                let w = d.to_angle();
                if w.abs() > 0.8 && hash(i, 79) > 0.2 {
                    let (from, to) = (
                        a.lerp(b, 0.3 * hash(i, 78)),
                        a.lerp(b, 0.55 + 0.45 * hash(i, 77)),
                    );
                    self.bank(
                        out,
                        from,
                        to,
                        1.0 + 1.8 * hash(i, 76),
                        open * (0.3 + 0.8 * hash(i, 84)),
                    );
                }
            }
            // Three sheets heaved up where the tail leans over, no two alike:
            // way round (degrees from +x toward +z), long, thick, wide, how
            // high it was flung and where it settled.
            let thrown = smooth(when, when + 0.3, t);
            let fall = smooth(when + 0.3, when + 1.0, t);
            let heaved: [(f32, f32, f32, f32, f32, f32); 3] = [
                (183.0, 9.5, 1.9, 9.0, 1.35, 1.08),
                (232.0, 12.0, 1.5, 8.0, 0.95, 0.62),
                (284.0, 8.0, 1.2, 10.5, 0.75, 0.38),
            ];
            for (n, &(deg, long, thick, wide, high, rest)) in heaved.iter().enumerate() {
                let dir = Vec2::from_angle(deg.to_radians());
                let foot = at + dir * if n == 0 { 4.6 } else { 5.2 };
                let up = thrown * (high - (high - rest) * fall);
                let size = Vec3::new(long * open, thick, wide * open);
                self.slab(out, n as u32, Vec3::new(foot.x, 0.4, foot.y), dir, size, up);
                // One still has its tree.
                if n == 1 {
                    let (_, sheet) = out.0[out.0.len() - 1];
                    let at = sheet.translation
                        + sheet.rotation * Vec3::new(long * 0.12, thick * 0.4, -1.0);
                    out.0.push((
                        self.trees.clone(),
                        Transform {
                            translation: at,
                            rotation: sheet.rotation,
                            scale: Vec3::splat(0.9 * open),
                        },
                    ));
                }
            }
            // Broken pieces that came down about it.
            for (n, &(deg, far, long, wide, lean)) in [
                (205.0f32, 15.0f32, 5.5, 3.5, 0.3),
                (255.0, 12.0, 3.0, 4.5, 0.12),
                (322.0, 9.5, 4.0, 2.6, 0.45),
            ]
            .iter()
            .enumerate()
            {
                let n = n as u32;
                let end = at + Vec2::from_angle(deg.to_radians()) * far;
                let k = ((t - when - 0.05) / (0.75 + 0.3 * hash(n, 89))).clamp(0.0, 1.0);
                let p = at.lerp(end, k);
                let y = 4.0 * k * (1.0 - k) * (6.0 + 4.0 * hash(n, 90)) + 0.4;
                let turn = Quat::from_rotation_y(hash(n, 91) * 6.0)
                    * Quat::from_rotation_x((1.0 - k) * 4.0 + lean);
                out.0.push((
                    self.sheets[(n as usize + 1) % 4].clone(),
                    Transform {
                        translation: Vec3::new(p.x, y, p.y),
                        rotation: turn,
                        scale: Vec3::new(long, 1.1, wide),
                    },
                ));
            }
        }
        // Cracks racing out toward the column, the turf buckling along them.
        let spread = {
            let k = ((t - when + 0.3) / 1.3).clamp(0.0, 1.0);
            1.0 - (1.0 - k) * (1.0 - k)
        };
        if spread > 0.0 {
            for (c, &(x, z)) in [(25.0f32, 9.0f32), (28.0, 17.5), (41.0, 21.0)]
                .iter()
                .enumerate()
            {
                let c = c as u32;
                let (from, end) = (at + Vec2::new(-3.0, 1.5), Vec2::new(x, z));
                let side = (end - from).normalize().perp();
                let pieces = 9u32;
                let point = |n: u32| {
                    let jag = if n == 0 {
                        0.0
                    } else {
                        (hash(c * 31 + n, 160) - 0.5) * 3.6
                    };
                    from.lerp(end, n as f32 / pieces as f32) + side * jag
                };
                for n in 0..pieces {
                    let k = ((spread * pieces as f32) - n as f32).clamp(0.0, 1.0);
                    if k <= 0.0 {
                        break;
                    }
                    let (a, b) = (point(n), point(n).lerp(point(n + 1), k));
                    let thin = 1.0 - n as f32 / pieces as f32;
                    let y = 0.11 + 0.002 * c as f32;
                    self.flat(out, a, b, 0.7 + 2.0 * thin, y);
                    let seed = c * 37 + n;
                    let way = if n % 2 == 0 { 1.0 } else { -1.0 };
                    let along = b - a;
                    let out_dir = along.normalize_or(Vec2::X).perp() * way;
                    let mid = (a + b) * 0.5;
                    // Up sharply as the crack gets there, then slumping some.
                    let passed = ((spread * pieces as f32 - n as f32) / 3.0).clamp(0.0, 1.0);
                    let lift = smooth(0.0, 0.4, passed) * (1.0 - 0.3 * smooth(0.5, 1.0, passed));
                    let wide = 3.2 + 2.0 * hash(seed, 161);
                    let up = lift * (0.48 + 0.4 * hash(seed, 162)) * (0.65 + 0.35 * thin);
                    let size =
                        Vec3::new(wide, 0.7, along.length() * (0.95 + 0.4 * hash(seed, 163)));
                    // The torn edge stands up along the crack, its earth showing.
                    let edge = |way: Vec2, far: f32| {
                        let f = mid + way * far;
                        Vec3::new(f.x, 0.0, f.y)
                    };
                    self.slab(out, seed, edge(out_dir, wide * 0.95), -out_dir, size, up);
                    if hash(seed, 164) > 0.5 {
                        self.slab(
                            out,
                            seed + 1,
                            edge(-out_dir, wide * 0.7),
                            out_dir,
                            size * Vec3::new(0.7, 1.0, 0.8),
                            up * 0.7,
                        );
                    }
                    self.bank(
                        out,
                        a,
                        b,
                        0.7 + 1.0 * thin,
                        lift * (0.2 + 0.35 * hash(seed, 165)),
                    );
                }
            }
        }
        for (n, m) in s.slams.iter().enumerate() {
            if t < m.at {
                continue;
            }
            let n = n as u32;
            let mid = Vec2::new(m.x, m.z);
            let dir = Vec2::from_angle(m.yaw);
            let (a, b) = (mid - dir * m.long * 0.5, mid + dir * m.long * 0.5);
            self.flat(out, a, b, 2.4, 0.07);
            self.flat(out, a - dir * 2.0, b + dir * 2.0, 1.2, 0.065);
            let k = smooth(m.at, m.at + 0.25, t);
            let fall = smooth(m.at + 0.25, m.at + 0.8, t);
            let pieces = (m.long / 3.5).ceil() as u32;
            for i in 0..pieces {
                let p = a.lerp(b, (i as f32 + 0.5) / pieces as f32);
                for side in [-1.0f32, 1.0] {
                    let seed = n * 61 + i * 2 + u32::from(side > 0.0);
                    let off = dir.perp() * side;
                    let e = p + off * (1.5 + 0.6 * hash(seed, 91));
                    self.bank(
                        out,
                        e - dir * 1.8,
                        e + dir * (0.6 + 1.2 * hash(seed, 89)),
                        1.1,
                        0.35 * k + 0.2 * hash(seed, 92),
                    );
                    if hash(seed, 88) > 0.3 {
                        let up = k * (0.85 - 0.35 * fall + 0.4 * hash(seed, 93));
                        let size =
                            Vec3::new(1.4 + 1.2 * hash(seed, 94), 0.7, 3.4 + 2.0 * hash(seed, 95));
                        self.slab(out, seed, Vec3::new(e.x, 0.12, e.y), off, size, up);
                    }
                }
            }
        }
        // The furrow the dragged cart leaves: a rut under each fluke and the
        // turf turned over either side of it.
        if let Some(start) = s.furrow_from {
            let to = s.gone - 9.0;
            let long = 5.0;
            let mut x = start;
            let mut n = 0u32;
            while x < to {
                let b = (x + long).min(to);
                for side in [-1.0f32, 1.0] {
                    let seed = n * 2 + u32::from(side > 0.0);
                    let wander = |k: u32| (hash(k * 2 + u32::from(side > 0.0), 96) - 0.5) * 0.9;
                    let (za, zb) = (side * 5.6 + wander(n), side * 5.6 + wander(n + 1));
                    let (a, b2) = (Vec2::new(x, za), Vec2::new(b, zb));
                    self.flat(out, a, b2, 2.4, 0.08 + 0.001 * (n % 3) as f32);
                    for edge in [-1.0f32, 1.0] {
                        let k = seed * 2 + u32::from(edge > 0.0);
                        let off = Vec2::new(0.0, edge * (1.3 + 0.7 * hash(k, 97)));
                        self.bank(
                            out,
                            a + off,
                            b2 + off * (0.9 + 0.25 * hash(k, 101)),
                            1.0 + 0.8 * hash(k, 102),
                            0.25 + 0.25 * hash(k, 103),
                        );
                    }
                    if hash(seed, 98) > 0.45 {
                        let size =
                            Vec3::new(1.5 + 1.4 * hash(seed, 99), 0.8, 5.0 + 3.0 * hash(seed, 104));
                        let foot = Vec3::new(x + 2.0, 0.15, za + side * 1.9);
                        self.slab(
                            out,
                            seed,
                            foot,
                            Vec2::new(-0.25, side).normalize(),
                            size,
                            0.42 + 0.5 * hash(seed, 100),
                        );
                    }
                }
                x += long;
                n += 1;
            }
        }
    }

    /// The one body, from the tail's root to over the rim.
    fn body(&self, t: f32, r: &Reveal, out: &mut Out) {
        if r.u <= 0.0 {
            return;
        }
        let line = body_line(r);
        let all = line[line.len() - 1].1;
        // The wave starts slowly and gathers; past the end so that the far
        // part finishes rising.
        // Slow at first: the length by the root comes up before the eye.
        let front = r.u.powf(1.7) * (all + 170.0);
        let mut s = 0.0;
        let mut n = 0u32;
        while s < all {
            let step = girth(s, all) * 0.78;
            let (at, rad, risen) = spine_at(&line, s, front, t);
            if s < front {
                let (ahead, ..) = spine_at(&line, s + step, front, t);
                let (behind, ..) = spine_at(&line, (s - step).max(0.0), front, t);
                let d = (ahead - behind).normalize_or(Vec3::X);
                let up = (Vec3::Y - d * d.y).normalize_or(Vec3::Z);
                let turn = Quat::from_mat3(&Mat3::from_cols(up.cross(d), up, d));
                let mesh = self.segments[(n % 4) as usize].clone();
                out.0.push((
                    mesh,
                    Transform {
                        translation: at,
                        rotation: turn,
                        scale: Vec3::new(rad, rad, step),
                    },
                ));
                // The ground it has torn: turf heaved up along both flanks.
                let side = Vec2::new(-d.z, d.x).normalize_or(Vec2::Y);
                let dir = if n % 2 == 0 { 1.0 } else { -1.0 };
                let foot = Vec2::new(at.x, at.z) + side * dir * rad * 1.05;
                let size = Vec3::new(3.0 + rad * 0.55, 0.8 + rad * 0.07, 3.0 + rad * 0.6);
                if s > 8.0 {
                    let y = ground(foot.x, foot.y);
                    let lift = risen.min(1.0) * (0.45 + 0.4 * hash(n, 101));
                    self.slab(out, n, Vec3::new(foot.x, y, foot.y), side * dir, size, lift);
                }
            }
            s += step;
            n += 1;
        }
        // Whole pieces of the land come up on its back: they lie on the ground
        // until it lifts them, then tilt and slide off its side.
        for (k, &(where_, long, wide, side)) in [
            (0.035f32, 20.0f32, 14.0f32, 1.0f32),
            (0.12, 27.0, 20.0, -1.0),
            (0.24, 30.0, 24.0, 1.0),
            (0.40, 30.0, 26.0, -1.0),
            (0.60, 30.0, 26.0, 1.0),
        ]
        .iter()
        .enumerate()
        {
            let s = where_ * all;
            let (at, rad, _) = spine_at(&line, s, front.max(s), t);
            let (p, dir) = along(&line, s);
            let d = Vec3::new(dir.x, 0.0, dir.y);
            // How long since the wave went under it.
            let since = ((front - s) / (110.0 + rad * 5.0)).clamp(0.0, 1.0);
            let lifted = smooth(0.0, 0.3, since);
            let lean = side * (0.12 + 1.0 * smooth(0.1, 1.0, since)) * lifted;
            let tip = Quat::from_axis_angle(d, -lean);
            let low = Vec3::new(p.x, ground(p.x, p.y) + 0.6, p.y);
            let on = at + tip * Vec3::Y * (rad * 1.18 + 1.5);
            let on = Vec3::new(on.x, on.y.max(ground(on.x, on.z) + 2.0), on.z);
            let place = low.lerp(on, lifted);
            let turn = tip * Quat::from_rotation_y(-dir.y.atan2(dir.x));
            let thick = 1.5 + 3.0 * lifted;
            out.0.push((
                self.sheets[k % 4].clone(),
                Transform {
                    translation: place,
                    rotation: turn,
                    scale: Vec3::new(long, thick, wide),
                },
            ));
            for n in 0..14u32 {
                let seed = k as u32 * 31 + n;
                let spot = Vec3::new(
                    (hash(seed, 180) - 0.5) * long * 0.7,
                    thick * 0.35,
                    (hash(seed, 181) - 0.5) * wide * 0.7,
                );
                out.0.push((
                    self.trees.clone(),
                    Transform {
                        translation: place + turn * spot,
                        rotation: turn,
                        scale: Vec3::splat(0.9 + 0.7 * hash(seed, 182)),
                    },
                ));
            }
        }
        // The ground humping in front of the wave.
        if front < all {
            for (ahead, k) in [(3.0, 1.0), (16.0, 0.5)] {
                let s = front + ahead;
                let (p, dir) = along(&line, s.min(all));
                let rad = girth(s, all);
                let y = ground(p.x, p.y);
                let turn = Quat::from_rotation_y(-dir.y.atan2(dir.x));
                let high = rad * 0.75 * k * smooth(0.0, 25.0, front);
                out.0.push((
                    self.hump.clone(),
                    Transform {
                        translation: Vec3::new(p.x, y, p.y),
                        rotation: turn,
                        scale: Vec3::new(rad * 2.2, high + 0.2, rad * 1.5),
                    },
                ));
            }
        }
    }
}

/// One picture of the place: queued by the film each time it draws.
pub fn show(s: Show) -> impl Command {
    move |world: &mut World| {
        let Some(mut land) = world.remove_resource::<Land>() else {
            return;
        };
        let slide = s.origin - Vec3::X * s.gone;
        if let Some(mut tr) = world.get_mut::<Transform>(land.root) {
            tr.translation = slide;
        }
        for (n, &(e, at)) in land.patch.iter().enumerate() {
            let n = n as u32;
            let d = (s.cave - 0.35 * hash(n, 110) - 0.12 * (n / 2) as f32).max(0.0);
            // Each tips in toward the middle from its outer edge, then drops.
            let side = if n % 2 == 0 { -1.0f32 } else { 1.0 };
            let turn = Quat::from_rotation_x(side * (0.5 * d * d).min(1.3))
                * Quat::from_rotation_z((hash(n, 111) - 0.5) * 0.3 * d.min(2.0));
            let edge = at + Vec3::Z * side * 12.0;
            if let Some(mut tr) = world.get_mut::<Transform>(e) {
                tr.translation =
                    edge + turn * (at - edge) - Vec3::Y * 2.2 * (d - 0.5).max(0.0).powi(2);
                tr.rotation = turn;
            }
        }
        if let Some(mut v) = world.get_mut::<Visibility>(land.under) {
            *v = if s.cave > 0.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        let mut out = Out::default();
        land.scars(&s, &mut out);
        if let Some(r) = &s.body {
            land.body(s.t, r, &mut out);
        }
        for (i, (mesh, mut at)) in out.0.iter().cloned().enumerate() {
            at.translation += slide;
            match land.pool.get(i) {
                Some(&e) => {
                    let mut e = world.entity_mut(e);
                    e.insert((Mesh3d(mesh), at, Visibility::Visible));
                }
                None => {
                    let e = world
                        .spawn((
                            Mesh3d(mesh),
                            MeshMaterial3d(land.paint.clone()),
                            at,
                            Visibility::Visible,
                        ))
                        .id();
                    land.pool.push(e);
                }
            }
        }
        for &e in land.pool.iter().skip(out.0.len()) {
            if let Some(mut v) = world.get_mut::<Visibility>(e) {
                *v = Visibility::Hidden;
            }
        }
        // Air enough to see across a kilometre, going blue with distance.
        let mut lens =
            world.query_filtered::<(&mut DistanceFog, &mut Projection), With<crate::MainCamera>>();
        for (mut fog, mut projection) in lens.iter_mut(world) {
            fog.color = Color::srgb(0.60, 0.72, 0.87);
            fog.falloff = FogFalloff::Linear {
                start: 120.0,
                end: 1900.0,
            };
            if let Projection::Perspective(p) = &mut *projection {
                p.far = 3000.0;
            }
        }
        // The bowl is wider than the sky's dome: the air is the clear colour.
        let mut domes = world.query_filtered::<&mut Visibility, With<crate::sky::Dome>>();
        for mut seen in domes.iter_mut(world) {
            *seen = Visibility::Hidden;
        }
        world.insert_resource(ClearColor(Color::srgb(0.66, 0.78, 0.92)));
        world.insert_resource(land);
    }
}
