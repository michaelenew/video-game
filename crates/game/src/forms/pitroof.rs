//! **The underside of the Underfall's roof, one surface** (the owner,
//! 2026-12-23: the roof "still seems unfinished"; a saw-toothed line crossed
//! the middle of it where two drawings of it met).
//!
//! The roof is many boxes (`sim::underfall::roof`, and the lid's,
//! `layout::lid`), and each draws the part of this surface over its own
//! footprint: [`lay`]. The surface is a function of the map point alone --
//! the folds and hollows of `sim::underfall::geology`, and a little of the
//! cave's noise as grain -- and it is **flat triangles on a grid fixed to the
//! map** ([`height`]), so that two boxes drawing the same ground draw the
//! very same triangles: no step, no gap and no tooth at any edge, however the
//! boxes are cut, and nothing that changes with the camera's distance.

use super::*;
use sim::underfall::layout::SHELF_UNDER;

/// The flat the surface is measured from: the underside of the roof's slabs,
/// thirty centimetres under the lid's.
pub(super) const FLAT: f32 = SHELF_UNDER as f32 - 0.3;
/// The most the rock goes up into its boxes, metres.
pub(super) const UP: f32 = 7.0;
/// The most it hangs below them, metres (the table's folds, and no more).
pub(super) const DOWN: f32 = 14.5;
/// The grid is laid in squares this wide, metres, each cut its own way: as
/// coarse as holds the rock's shape ([`cell`]).
const BIG: f32 = 32.0;
/// How far the drawn rock may stand off the shape it is drawn from, metres:
/// over the pit's middle, and toward the mountains.
const TRUE_NEAR: f32 = 1.0;
const TRUE_FAR: f32 = 2.0;
/// The roof over the pit that somebody can see: beyond the end wall
/// (`sim::underfall::roof::WALL_Z` and its depth) and past where its ends run
/// into the mountains, it is one flat sheet.
const SEEN_Z: f32 = 992.0;
const SEEN_X: f32 = 800.0;
/// Past this either side the rock is seen edge on from a long way off: it has
/// its folds' strata and no jointing.
const PLAIN_X: f32 = 450.0;
/// How much of the cave's noise is left on the rock as grain.
const GRAIN: f32 = 0.3;

/// How far apart the strata of a fold are, metres of hang.
const STRATUM: f32 = 2.7;

/// How steep the beds are at a point, metres a metre, over `d` either way.
fn slope(x: f32, z: f32, d: f32) -> f32 {
    let dx = beds(x + d, z) - beds(x - d, z);
    let dz = beds(x, z + d) - beds(x, z - d);
    dx.hypot(dz) / (2.0 * d)
}

/// Which way the diagonal of the cell at `(x, z)` runs: it turns from cell to
/// cell, so that no line runs on.
fn turned(x: f32, z: f32) -> bool {
    hash01(0x700f, (x / 8.0) as i32 as u32, (z / 8.0) as i32 as u32) < 0.5
}

/// How far the rock of the big square `(i, k)`, drawn in cells `w` wide,
/// stands off its shape at the most, metres.
fn off_by(i: i32, k: i32, w: f32) -> f32 {
    let (x0, z0) = (i as f32 * BIG, k as f32 * BIG);
    let many = (BIG / KEPT) as i32;
    let mut worst = 0.0f32;
    for n in 0..(many + 1) * (many + 1) {
        let (x, z) = (
            x0 + (n % (many + 1)) as f32 * KEPT,
            z0 + (n / (many + 1)) as f32 * KEPT,
        );
        let cx = ((x - x0) / w).floor().min(BIG / w - 1.0) * w + x0;
        let cz = ((z - z0) / w).floor().min(BIG / w - 1.0) * w + z0;
        let (s, t) = ((x - cx) / w, (z - cz) / w);
        let (a, b) = (raw(cx, cz), raw(cx + w, cz));
        let (c, d) = (raw(cx + w, cz + w), raw(cx, cz + w));
        let drawn = if turned(cx, cz) {
            if s + t <= 1.0 {
                a + (b - a) * s + (d - a) * t
            } else {
                c + (d - c) * (1.0 - s) + (b - c) * (1.0 - t)
            }
        } else if s >= t {
            a + (b - a) * s + (c - b) * t
        } else {
            a + (c - d) * s + (d - a) * t
        };
        worst = worst.max((raw(x, z) - drawn).abs());
    }
    worst
}

/// The big squares the grid is chosen over: from `(FIRST.0, FIRST.1)`, this
/// many.
const SQUARES: (i32, i32) = (96, 82);
const FIRST: (i32, i32) = (-48, -8);

/// **How wide the cells of a big square are**: a flat stone needs its outline
/// only, so the widest that holds the rock's shape, and fine where a fold
/// tears it. Chosen once a square.
fn cell(i: i32, k: i32) -> f32 {
    static CELLS: Table = Table::new();
    let (a, b) = (i - FIRST.0, k - FIRST.1);
    if !(0..SQUARES.0).contains(&a) || !(0..SQUARES.1).contains(&b) {
        return BIG;
    }
    let of = || {
        let (x, z) = ((i as f32 + 0.5) * BIG, (k as f32 + 0.5) * BIG);
        let pit = (-224.0..SEEN_Z).contains(&z);
        let (finest, within) = if pit && (-288.0..448.0).contains(&x) {
            (8.0, TRUE_NEAR)
        } else if pit && x.abs() < 640.0 {
            (16.0, TRUE_FAR)
        } else {
            return BIG;
        };
        let mut w = BIG;
        while w > finest && off_by(i, k, w) > within {
            w *= 0.5;
        }
        w
    };
    let all = CELLS.get_or_init(|| {
        (0..SQUARES.0 * SQUARES.1)
            .map(|_| std::sync::atomic::AtomicU32::new(u32::MAX))
            .collect()
    });
    let slot = &all[(b * SQUARES.0 + a) as usize];
    let bits = slot.load(std::sync::atomic::Ordering::Relaxed);
    if bits != u32::MAX {
        return f32::from_bits(bits);
    }
    let w = of();
    slot.store(w.to_bits(), std::sync::atomic::Ordering::Relaxed);
    w
}

/// The lattice the surface's slow parts are kept on, metres, and its
/// corners: from `(FROM_X, FROM_Z)`, this many.
const KEPT: f32 = 4.0;
const FROM_X: i32 = -386;
const FROM_Z: i32 = -64;
const SIDE: (i32, i32) = (772, 648);

/// A value at the lattice's corner nearest `(x, z)`, worked out the first
/// time it is asked for and read from then on: asked for only as the roof's
/// meshes are made.
fn kept(table: &'static Table, x: f32, z: f32, f: fn(f32, f32) -> f32) -> f32 {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    let all = table.get_or_init(|| {
        (0..SIDE.0 * SIDE.1)
            .map(|_| AtomicU32::new(u32::MAX))
            .collect()
    });
    let (i, k) = (
        (x / KEPT).round() as i32 - FROM_X,
        (z / KEPT).round() as i32 - FROM_Z,
    );
    if !(0..SIDE.0).contains(&i) || !(0..SIDE.1).contains(&k) {
        return f(x, z);
    }
    let slot = &all[(k * SIDE.0 + i) as usize];
    let bits = slot.load(Relaxed);
    if bits != u32::MAX {
        return f32::from_bits(bits);
    }
    let v = f((i + FROM_X) as f32 * KEPT, (k + FROM_Z) as f32 * KEPT);
    slot.store(v.to_bits(), Relaxed);
    v
}

type Table = std::sync::OnceLock<Vec<std::sync::atomic::AtomicU32>>;

/// **How far a fold hangs (under nothing) or a hollow is worn (over it)** at
/// a map point, metres: the table's (`sim::underfall::geology::lift`), kept
/// every [`KEPT`] metres and straight between.
pub(super) fn beds(x: f32, z: f32) -> f32 {
    static BEDS: Table = Table::new();
    let exact = |x: f32, z: f32| {
        sim::underfall::geology::lift((x * 100.0).round() as i32, (z * 100.0).round() as i32) as f32
            / 100.0
    };
    let (a, b) = ((x / KEPT).floor() * KEPT, (z / KEPT).floor() * KEPT);
    let (s, t) = ((x - a) / KEPT, (z - b) / KEPT);
    let at = |x: f32, z: f32| kept(&BEDS, x, z, exact);
    let near = at(a, b) + (at(a + KEPT, b) - at(a, b)) * s;
    let far = at(a, b + KEPT) + (at(a + KEPT, b + KEPT) - at(a, b + KEPT)) * s;
    near + (far - near) * t
}

/// The rock's height over [`FLAT`] at a corner of the grid.
fn raw(x: f32, z: f32) -> f32 {
    static RAW: Table = Table::new();
    kept(&RAW, x, z, worked)
}

/// [`raw`], worked out.
fn worked(x: f32, z: f32) -> f32 {
    let beds = beds(x, z);
    // **A bed that slipped broke as it went**: blocks of it stand out and
    // are missing, so that a fold's edge is torn rock and not a swell.
    let torn = smooth((-beds - 0.5) / 3.0);
    let block = vnoise(0x70a1, x / 19.0, z / 19.0, 1) - 0.5;
    let stone = vnoise(0x70a1, x / 13.0, z / 13.0, 2) - 0.5;
    // Most on the face; the long side is broken only a little.
    let face = 0.25 + 0.75 * smooth((slope(x, z, 4.0) - 0.15) / 0.3);
    let broken = torn * face * (5.0 * block + 3.0 * stone);
    (beds + broken + GRAIN * super::cavern::lift(x, z)).clamp(-DOWN, UP)
}

/// A corner of the grid in the big square `(i, k)`: on a side shared with a
/// coarser square, on that square's straight edge, so the two meet.
fn corner(i: i32, k: i32, x: f32, z: f32) -> f32 {
    let own = cell(i, k);
    let (x0, z0) = (i as f32 * BIG, k as f32 * BIG);
    let along = |wide: f32, at: f32, f: &dyn Fn(f32) -> f32| {
        let a = (at / wide).floor() * wide;
        let t = (at - a) / wide;
        if t > 0.0 {
            f(a) + (f(a + wide) - f(a)) * t
        } else {
            f(a)
        }
    };
    for (on, beside) in [(x == x0, (i - 1, k)), (x == x0 + BIG, (i + 1, k))] {
        let wide = cell(beside.0, beside.1);
        if on && wide > own {
            return along(wide, z, &|z| raw(x, z));
        }
    }
    for (on, beside) in [(z == z0, (i, k - 1)), (z == z0 + BIG, (i, k + 1))] {
        let wide = cell(beside.0, beside.1);
        if on && wide > own {
            return along(wide, x, &|x| raw(x, z));
        }
    }
    raw(x, z)
}

/// **One triangle of the surface**: its corners on the map, `y` the height
/// over [`FLAT`].
#[derive(Clone, Copy)]
pub(super) struct Face(pub [Vec3; 3]);

impl Face {
    /// The height of its plane at a map point.
    fn at(&self, x: f32, z: f32) -> f32 {
        let [a, b, c] = self.0;
        let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
        let u = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
        let v = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
        u * a.y + v * b.y + (1.0 - u - v) * c.y
    }
}

/// The two triangles of a cell of the grid in the big square `(i, k)`, its
/// near corner at `(x, z)`.
fn faces(i: i32, k: i32, x: f32, z: f32) -> [Face; 2] {
    let w = cell(i, k);
    let v = |x: f32, z: f32| Vec3::new(x, corner(i, k, x, z), z);
    let q = [v(x, z), v(x + w, z), v(x + w, z + w), v(x, z + w)];
    if turned(x, z) {
        [Face([q[0], q[1], q[3]]), Face([q[1], q[2], q[3]])]
    } else {
        [Face([q[0], q[1], q[2]]), Face([q[0], q[2], q[3]])]
    }
}

/// Does a crack gape here: is it wide enough for crystals to stand in?
pub fn gapes(x: f32, z: f32) -> bool {
    super::pitcrack::open_at(Vec2::new(x, z)) > 1.6
}

/// **The rock's height over [`FLAT`] at a map point**, metres, as it is
/// drawn: what hangs from the roof stands here.
pub fn height(x: f32, z: f32) -> f32 {
    let (i, k) = ((x / BIG).floor() as i32, (z / BIG).floor() as i32);
    let w = cell(i, k);
    let (cx, cz) = ((x / w).floor() * w, (z / w).floor() * w);
    let [a, b] = faces(i, k, cx, cz);
    let inside = |f: &Face| {
        let [p, q, r] = f.0;
        let side = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
        let (s, t, u) = (side(p, q), side(q, r), side(r, p));
        (s >= -1e-3 && t >= -1e-3 && u >= -1e-3) || (s <= 1e-3 && t <= 1e-3 && u <= 1e-3)
    };
    if inside(&a) { a.at(x, z) } else { b.at(x, z) }
}

/// **A plane of broken rock**: the roof is jointed, and each block of it
/// came away at its own angle. A plate is the ground nearest one point of an
/// irregular lattice; it takes the light its own way and has its own tone,
/// and a joint between two is a hard line. The surface's shape is not moved,
/// so there is no gap anywhere. Small and much broken near the folds and the
/// cracks, wide and quiet between.
#[derive(Clone, Copy)]
pub(super) struct Plate {
    at: Vec2,
    tone: f32,
    tilt: Vec2,
    /// Which stands below which at a joint.
    level: f32,
}

const PLAIN: Plate = Plate {
    at: Vec2::ZERO,
    tone: 1.0,
    tilt: Vec2::ZERO,
    level: 0.5,
};

/// The lattice the plates' points are on, metres, and its squares: from
/// `(-48, -26)`, this many. Distances are measured with `x` shortened by
/// [`LONG`], so that the blocks lie long across the pit, as beds break.
const JOINT: f32 = 10.0;
const LONG: f32 = 0.45;
const JOINTS: (i32, i32) = (96, 130);
const FROM: (i32, i32) = (-48, -26);

/// How broken the rock is at a point, 0..1: by a fold that hangs, or by a
/// crack.
fn broken(v: Vec2) -> f32 {
    let hangs = smooth((-beds(v.x, v.y) - 0.3) / 3.0);
    let mut near = f32::MAX;
    for c in &sim::underfall::geology::CRACKS {
        for w in c.points.windows(2) {
            let a = Vec2::new(w[0].0 as f32, w[0].1 as f32);
            let ab = Vec2::new(w[1].0 as f32, w[1].1 as f32) - a;
            let t = ((v - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
            near = near.min(v.distance(a + ab * t));
        }
    }
    hangs.max(1.0 - smooth((near - 12.0) / 34.0))
}

/// The plates' points, by their squares: made once, as the roof is.
fn plates() -> &'static [Option<Plate>] {
    static PLATES: std::sync::OnceLock<Vec<Option<Plate>>> = std::sync::OnceLock::new();
    PLATES.get_or_init(|| {
        (0..JOINTS.0 * JOINTS.1)
            .map(|n| {
                let (i, j) = (n % JOINTS.0 + FROM.0, n / JOINTS.0 + FROM.1);
                let h = |salt: u32| hash01(0x9a7e ^ salt, i as u32, j as u32);
                let at = Vec2::new(
                    (i as f32 + 0.1 + 0.8 * h(1)) * JOINT,
                    (j as f32 + 0.1 + 0.8 * h(2)) * JOINT,
                );
                let b = broken(Vec2::new(at.x / LONG, at.y));
                // One in sixteen always, so that none is too wide.
                let always = i.rem_euclid(4) == 1 && j.rem_euclid(4) == 1;
                (always || h(3) < 0.02 + 0.5 * b * b).then(|| Plate {
                    at,
                    tone: 1.0 + (h(4) - 0.5) * (0.20 + 0.40 * b),
                    tilt: Vec2::new(h(5) - 0.5, h(6) - 0.5) * (0.4 + 0.9 * b),
                    level: h(7),
                })
            })
            .collect()
    })
}

/// The plates' points that may own some of the ground within `reach` of a
/// point, into `out`.
fn near_plates(at: Vec2, reach: f32, out: &mut Vec<Plate>) {
    out.clear();
    let all = plates();
    let at = Vec2::new(at.x * LONG, at.y);
    let (ci, cj) = ((at.x / JOINT).floor() as i32, (at.y / JOINT).floor() as i32);
    let mut least = f32::MAX;
    for j in cj - 4..=cj + 4 {
        for i in ci - 4..=ci + 4 {
            let (a, b) = (i - FROM.0, j - FROM.1);
            if !(0..JOINTS.0).contains(&a) || !(0..JOINTS.1).contains(&b) {
                continue;
            }
            if let Some(plate) = all[(b * JOINTS.0 + a) as usize] {
                least = least.min(plate.at.distance(at));
                out.push(plate);
            }
        }
    }
    out.retain(|p| p.at.distance(at) <= least + 2.0 * reach + 0.01);
}

/// The plate a point is in.
pub(super) fn plate_at(x: f32, z: f32) -> Plate {
    let at = Vec2::new(x, z);
    let mut near = Vec::new();
    near_plates(at, 0.0, &mut near);
    near.first().copied().unwrap_or(PLAIN)
}

/// How far apart the bedding lines run, metres, and how wide one is.
const BEDDING: f32 = 27.0;
const PARTING: f32 = 1.7;

/// Across the bedding: a line of rock parts where this is a multiple of
/// [`BEDDING`].
fn across_beds(x: f32, z: f32) -> f32 {
    z + 0.22 * x + 7.0 * (vnoise(0xbed5, x / 47.0, z / 61.0, 1) - 0.5)
}

/// Lay one plate's piece of a face, its bedding line cut into it.
fn bedded(
    out: &mut Vec<Tri>,
    seen: &mut Shaded,
    p: &Palette,
    face: &Face,
    poly: &[[f32; 2]],
    plate: Plate,
) {
    if poly.len() < 3 {
        return;
    }
    let n = poly.len() as f32;
    let mid = poly.iter().fold(Vec2::ZERO, |m, q| m + Vec2::from(*q)) / n;
    // The warp is gentle: across one piece the line is straight.
    let c = across_beds(mid.x, mid.y);
    let gx = (across_beds(mid.x + 4.0, mid.y) - c) / 4.0;
    let gz = (across_beds(mid.x, mid.y + 4.0) - c) / 4.0;
    let line = (c / BEDDING).round();
    // Not every bed has parted, nor all the way along.
    let parted = vnoise(0xbed6, mid.x / 52.0, line * 3.7, 2) > 0.55;
    if !parted {
        strata(out, seen, p, face, poly, plate);
        return;
    }
    // `across >= line` is `gx x + gz z >= from`.
    let from = line * BEDDING - c + gx * mid.x + gz * mid.y;
    let (mut part, mut rest) = (Vec::new(), Vec::new());
    clip(poly, (-gx, -gz, -from), &mut part);
    strata(out, seen, p, face, &part, plate);
    clip(poly, (gx, gz, from), &mut rest);
    let mut line_part = Vec::new();
    // One dark line, and no pale one beside it: every side cut costs corners
    // on the pieces next to it.
    for (lo, hi, tone) in [(0.0, PARTING, 0.56)] {
        clip(&rest, (gx, gz, from + lo), &mut part);
        clip(&part, (-gx, -gz, -(from + hi)), &mut line_part);
        let mut shaded = plate;
        shaded.tone *= tone;
        strata(out, seen, p, face, &line_part, shaded);
    }
    clip(&rest, (gx, gz, from + PARTING), &mut part);
    strata(out, seen, p, face, &part, plate);
}

/// **A part of a face, cut into its plates**, each joint a shadowed break or
/// a pale edge.
#[allow(clippy::too_many_arguments)]
fn jointed(
    out: &mut Vec<Tri>,
    seen: &mut Shaded,
    p: &Palette,
    face: &Face,
    poly: &[[f32; 2]],
    near: &mut Vec<Plate>,
) {
    if poly.len() < 3 {
        return;
    }
    let n = poly.len() as f32;
    let mid = poly.iter().fold(Vec2::ZERO, |m, q| m + Vec2::from(*q)) / n;
    let reach = poly
        .iter()
        .map(|q| mid.distance(Vec2::from(*q)))
        .fold(0.0, f32::max);
    near_plates(mid, reach, near);
    if near.is_empty() {
        strata(out, seen, p, face, poly, PLAIN);
        return;
    }
    let (mut piece, mut next, mut strip) = (Vec::new(), Vec::new(), Vec::new());
    for a in 0..near.len() {
        let own = near[a];
        piece.clear();
        piece.extend_from_slice(poly);
        for (b, other) in near.iter().enumerate() {
            if a == b || piece.is_empty() {
                continue;
            }
            let d = own.at - other.at;
            let c = (own.at.length_squared() - other.at.length_squared()) * 0.5;
            // In the shortened space; back on the map `x` is scaled.
            clip(&piece, (d.x * LONG, d.y, c), &mut next);
            std::mem::swap(&mut piece, &mut next);
        }
        // **A ledge** where one bed stands well below the next: a shadowed
        // step along a joint that runs across the pit, pale under it. Only
        // some joints, or it is paving.
        for (b, other) in near.iter().enumerate() {
            if a == b || piece.len() < 3 || own.level - other.level < 0.55 {
                continue;
            }
            let d = own.at - other.at;
            let across = Vec2::new(d.x * LONG, d.y);
            let len = across.length();
            if len < 0.01 || across.y.abs() < 0.7 * len {
                continue;
            }
            let n = across / len;
            let c = d.dot((own.at + other.at) * 0.5) / len;
            let wide = 1.6 + 2.0 * (own.level - other.level - 0.55);
            clip(&piece, (-n.x, -n.y, -(c + wide)), &mut strip);
            if strip.len() < 3 {
                continue;
            }
            let mut edge = own;
            edge.tone *= 0.45;
            strata(out, seen, p, face, &strip, edge);
            clip(&piece, (n.x, n.y, c + wide), &mut next);
            std::mem::swap(&mut piece, &mut next);
            clip(&piece, (-n.x, -n.y, -(c + wide + 1.4)), &mut strip);
            let mut edge = own;
            edge.tone *= 1.3;
            strata(out, seen, p, face, &strip, edge);
            clip(&piece, (n.x, n.y, c + wide + 1.4), &mut next);
            std::mem::swap(&mut piece, &mut next);
        }
        bedded(out, seen, p, face, &piece, own);
    }
}

/// A part of the plan to keep: `a x + b z >= c`.
pub(super) type Keep = (f32, f32, f32);

/// A convex polygon on the plan cut to one side of a line.
fn clip(poly: &[[f32; 2]], (a, b, c): Keep, out: &mut Vec<[f32; 2]>) {
    out.clear();
    for n in 0..poly.len() {
        let (p, q) = (poly[n], poly[(n + 1) % poly.len()]);
        let (dp, dq) = (a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c);
        if dp >= 0.0 {
            out.push(p);
        }
        if (dp < 0.0) != (dq < 0.0) {
            let t = dp / (dp - dq);
            out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
}

/// **The rock at a corner**: its colour, its gain and the way it takes the
/// light, of the map point and of which stratum the triangle is in (`bed`),
/// so that the surface is shaded as smoothly as it runs, no cell of the grid
/// shows, and a fold's strata are sharp.
pub(super) fn shade(p: &Palette, v: Vec3, bed: i32, plate: Plate) -> (([f32; 3], f32), Vec3) {
    // Stains and damp in broad patches.
    let broad = vnoise(0x700f, v.x / 41.0, v.z / 41.0, 2);
    let near = vnoise(0x700f, v.x / 17.0, v.z / 17.0, 3);
    let tone = 0.36 + 0.3 * broad + 0.12 * near;
    let stain = vnoise(0x700f, v.x / 57.0, v.z / 57.0, 4);
    let damp = vnoise(0x700f, v.x / 29.0, v.z / 29.0, 5) * (v.y / UP).clamp(0.0, 1.0);
    let rock = look::cave::rock(tone, stain, damp).map(|c| (c * plate.tone).min(1.0));
    // What a fold that hangs here makes of it.
    let hang = -beds(v.x, v.z);
    let into = smooth((hang - 0.2) / 2.5);
    let steep = smooth((slope(v.x, v.z, 3.0) - 0.22) / 0.35);
    // The lip: deep, and the face falls away from it on one side.
    let beside = slope(v.x + 3.0, v.z, 3.0)
        .max(slope(v.x - 3.0, v.z, 3.0))
        .max(slope(v.x, v.z + 3.0, 3.0))
        .max(slope(v.x, v.z - 3.0, 3.0));
    let lip = smooth((hang - 6.0) / 3.0) * (1.0 - steep) * smooth((beside - 0.35) / 0.3);
    let (rock, catch) = look::cave::fold(rock, into, steep, bed, lip);
    // The slope over a few metres either way.
    const D: f32 = 2.0;
    let dx = (height(v.x + D, v.z) - height(v.x - D, v.z)) / (2.0 * D);
    let dz = (height(v.x, v.z + D) - height(v.x, v.z - D)) / (2.0 * D);
    let down = Vec3::new(dx, -1.0, dz).normalize();
    // A face in shadow is turned less to the light than it stands, so that
    // its beds still show.
    let turn = 0.9 - 0.55 * steep * into;
    let lit = Vec3::new(
        down.x * turn + plate.tilt.x,
        0.5,
        down.z * turn + plate.tilt.y,
    );
    let (rgb, gain) = super::cavern::under_colour(p, rock, v.x, v.z);
    ((rgb, gain * catch), lit)
}

/// **Lay the surface over a part of the plan**: into `out` what is seen, cut
/// as it is jointed and bedded, and into `hidden` what is not.
fn lay(out: &mut Vec<Tri>, hidden: &mut Vec<Tri>, seen: &mut Shaded, p: &Palette, over: &Over) {
    let ((x0, x1), (z0, z1), keep) = (over.x, over.z, &over.keep[..]);
    let (mut poly, mut next, mut near) = (Vec::new(), Vec::new(), Vec::new());
    // **What nobody can see is one flat sheet**: behind the end wall, and in
    // the mountains its ends run into.
    let mut flat = |(ax, bx): (f32, f32), (az, bz): (f32, f32)| {
        if bx - ax < 1e-3 || bz - az < 1e-3 {
            return;
        }
        let mut sheet = vec![[ax, az], [bx, az], [bx, bz], [ax, bz]];
        let mut cut = Vec::new();
        for &side in keep {
            clip(&sheet, side, &mut cut);
            std::mem::swap(&mut sheet, &mut cut);
        }
        for n in 1..sheet.len().saturating_sub(1) {
            let v = [sheet[0], sheet[n], sheet[n + 1]].map(|[x, z]| Vec3::new(x, 0.0, z));
            emit(hidden, seen, p, v, 0, PLAIN);
        }
    };
    flat((x0, x1), (z0.max(SEEN_Z), z1));
    flat((x0, x1.min(-SEEN_X)), (z0, z1.min(SEEN_Z)));
    flat((x0.max(SEEN_X), x1), (z0, z1.min(SEEN_Z)));
    let (x0, x1) = (x0.max(-SEEN_X), x1.min(SEEN_X));
    let z1 = z1.min(SEEN_Z);
    if x1 - x0 < 1e-3 || z1 - z0 < 1e-3 {
        return;
    }
    let bounds = [
        (1.0, 0.0, x0),
        (-1.0, 0.0, -x1),
        (0.0, 1.0, z0),
        (0.0, -1.0, -z1),
    ];
    let big = |v: f32| (v / BIG).floor() as i32;
    for k in big(z0)..=big(z1) {
        for i in big(x0)..=big(x1) {
            let w = cell(i, k);
            let many = (BIG / w) as usize;
            for c in 0..many * many {
                let (cx, cz) = (
                    i as f32 * BIG + (c % many) as f32 * w,
                    k as f32 * BIG + (c / many) as f32 * w,
                );
                let (ax, bx) = (cx.max(x0), (cx + w).min(x1));
                let (az, bz) = (cz.max(z0), (cz + w).min(z1));
                if bx - ax < 1e-3 || bz - az < 1e-3 {
                    continue;
                }
                let both = faces(i, k, cx, cz);
                // By the great fall's hole the cell is cut back from it, in
                // small parts, flat under the collar.
                let q = [[ax, az], [bx, az], [bx, bz], [ax, bz]];
                if let Some(parts) = super::fallwall::cut_back(q) {
                    for part in parts {
                        let pts = part.map(|[s, t]| super::fallwall::between(q, s, t));
                        for t in [[0, 1, 2], [0, 2, 3]] {
                            let v = t.map(|n| Vec3::new(pts[n][0], 0.0, pts[n][1]));
                            let v = v.map(|v| Vec3::new(v.x, height(v.x, v.z), v.z));
                            emit(out, seen, p, v, 0, PLAIN);
                        }
                    }
                    continue;
                }
                for face in both {
                    poly.clear();
                    poly.extend(face.0.map(|v| [v.x, v.z]));
                    for &side in bounds.iter().chain(keep) {
                        clip(&poly, side, &mut next);
                        std::mem::swap(&mut poly, &mut next);
                    }
                    if cx.abs() < PLAIN_X {
                        jointed(out, seen, p, &face, &poly, &mut near);
                    } else {
                        strata(out, seen, p, &face, &poly, PLAIN);
                    }
                }
            }
        }
    }
}

/// **A part of a face, cut where a fold's strata cross it**: each band is
/// its own colour, and the lines between run along the beds, sharp however
/// coarse the grid.
fn strata(
    out: &mut Vec<Tri>,
    seen: &mut Shaded,
    p: &Palette,
    face: &Face,
    poly: &[[f32; 2]],
    plate: Plate,
) {
    if poly.len() < 3 {
        return;
    }
    // The face's plane: `y = a x + b z + c`.
    let c = face.at(0.0, 0.0);
    let (a, b) = (face.at(1.0, 0.0) - c, face.at(0.0, 1.0) - c);
    let ys = poly.iter().map(|q| face.at(q[0], q[1]));
    let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
    let band = |y: f32| (-y / STRATUM).floor() as i32;
    let mut emit_part = |part: &[[f32; 2]], bed: i32| {
        let v = |n: usize| {
            let [x, z] = part[n];
            Vec3::new(x, face.at(x, z), z)
        };
        for n in 1..part.len().saturating_sub(1) {
            emit(out, seen, p, [v(0), v(n), v(n + 1)], bed, plate);
        }
    };
    // Only rock that hangs has strata to show.
    if lo > -0.4 || band(lo) == band(hi.min(-0.01)) && hi < 0.0 {
        emit_part(poly, band(lo.min(0.0)));
        return;
    }
    let mut part = Vec::new();
    let mut rest = Vec::new();
    for bed in band(hi.min(0.0))..=band(lo) {
        // Between this bed's two levels of hang.
        let top = if bed <= 0 {
            f32::MAX
        } else {
            -(bed as f32) * STRATUM
        };
        let foot = -(bed as f32 + 1.0) * STRATUM;
        clip(poly, (a, b, foot - c), &mut rest);
        if top < f32::MAX {
            clip(&rest, (-a, -b, c - top), &mut part);
            emit_part(&part, bed);
        } else {
            emit_part(&rest, bed);
        }
    }
}

/// **The corners already shaded**: the rock's noise is worked out once a
/// corner, not once a triangle. By the place, the stratum and the plate.
#[derive(Default)]
struct Shaded(Fast<[u32; 5], ([f32; 4], [f32; 3])>);

impl Shaded {
    fn of(&mut self, p: &Palette, v: Vec3, bed: i32, plate: Plate) -> ([f32; 4], [f32; 3]) {
        let key = [
            (v.x * 64.0).round() as i32 as u32,
            (v.z * 64.0).round() as i32 as u32,
            bed as u32,
            plate.tone.to_bits(),
            plate.at.x.to_bits(),
        ];
        *self.0.entry(key).or_insert_with(|| {
            let ((rgb, gain), lit) = shade(p, v, bed, plate);
            let l = look::tint::linear(rgb);
            (
                [l[0], l[1], l[2], gain.max(1.0)],
                lit.normalize_or(Vec3::Y).to_array(),
            )
        })
    }
}

/// **A quick hash for keys of a few small numbers**: the roof's tables are
/// asked millions of times, at load, with keys nobody outside chooses.
#[derive(Default, Clone, Copy)]
pub(super) struct Quick(u64);

impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_u32(&mut self, v: u32) {
        self.write_u64(u64::from(v));
    }
    fn write_i32(&mut self, v: i32) {
        self.write_u64(v as u32 as u64);
    }
    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }
}

pub(super) type Fast<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;

/// How many steps of the map's lattice a metre is: every corner of the rock
/// is on it, so that two pieces' corners are one or are not.
const FINE: f32 = 64.0;
/// How near a corner may stand to another and be the same one, or to a side
/// and be on it, in steps of the lattice.
const SAME: f64 = 3.0;

/// A corner of a piece of the rock: where on the lattice, and how it is lit.
#[derive(Clone, Copy)]
struct Corner {
    at: [i32; 2],
    colour: [f32; 4],
    normal: [f32; 3],
}

/// A triangle of the rock sheet.
type Tri = [Corner; 3];

/// One triangle of the surface, its corners put on the lattice.
fn emit(out: &mut Vec<Tri>, seen: &mut Shaded, p: &Palette, v: [Vec3; 3], bed: i32, plate: Plate) {
    out.push(v.map(|v| {
        let (colour, normal) = seen.of(p, v, bed, plate);
        Corner {
            at: [(v.x * FINE).round() as i32, (v.z * FINE).round() as i32],
            colour,
            normal,
        }
    }));
}

/// Twice a triangle's area on the lattice, signed.
fn area(t: &Tri) -> i64 {
    let [a, b, c] = t.map(|q| q.at.map(i64::from));
    (b[1] - a[1]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[1] - a[1])
}

fn whole(t: &Tri) -> bool {
    t[0].at != t[1].at && t[1].at != t[2].at && t[2].at != t[0].at
}

/// The corners of the lattice by squares a metre and a half across.
struct Corners {
    squares: Fast<(i32, i32), Vec<[i32; 2]>>,
    /// Every corner kept, by its place on the lattice: asked by looking up
    /// each place near, not by comparing with each corner near.
    all: std::collections::HashSet<[i32; 2], std::hash::BuildHasherDefault<Quick>>,
}

/// The places of the lattice within [`SAME`] of one, the nearest first.
const NEARBY: [[i32; 2]; 29] = [
    [0, 0],
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
    [1, 1],
    [1, -1],
    [-1, 1],
    [-1, -1],
    [2, 0],
    [-2, 0],
    [0, 2],
    [0, -2],
    [2, 1],
    [2, -1],
    [-2, 1],
    [-2, -1],
    [1, 2],
    [-1, 2],
    [1, -2],
    [-1, -2],
    [2, 2],
    [2, -2],
    [-2, 2],
    [-2, -2],
    [3, 0],
    [-3, 0],
    [0, 3],
    [0, -3],
];

/// The sides already searched, and the corner found on each.
type Found = Fast<([i32; 2], [i32; 2]), Option<[i32; 2]>>;

/// A square's side, in steps.
const BY: i32 = 96;

impl Corners {
    /// The corner kept that is the same as `at`, the nearest.
    fn kept(&self, at: [i32; 2]) -> Option<[i32; 2]> {
        NEARBY
            .iter()
            .map(|d| [at[0] + d[0], at[1] + d[1]])
            .find(|q| self.all.contains(q))
    }

    fn keep(&mut self, at: [i32; 2]) {
        self.all.insert(at);
        self.squares
            .entry((at[0].div_euclid(BY), at[1].div_euclid(BY)))
            .or_default()
            .push(at);
    }

    /// The corner that lies on the side from `a` to `b`, the nearest to it
    /// if several do, and shorter of both halves than the whole.
    fn on(&self, a: [i32; 2], b: [i32; 2]) -> Option<[i32; 2]> {
        let (ax, az) = (f64::from(a[0]), f64::from(a[1]));
        let (dx, dz) = (f64::from(b[0]) - ax, f64::from(b[1]) - az);
        let long = dx * dx + dz * dz;
        if long <= 4.0 * SAME * SAME {
            return None;
        }
        let square = |v: i32| v.div_euclid(BY);
        let (x0, x1) = (a[0].min(b[0]) - 2, a[0].max(b[0]) + 2);
        let (z0, z1) = (a[1].min(b[1]) - 2, a[1].max(b[1]) + 2);
        let mut best: Option<(f64, [i32; 2])> = None;
        for i in square(x0)..=square(x1) {
            // Only the squares the side runs through, column by column.
            let (lo, hi) = if dx.abs() > 0.5 {
                let at = |x: i32| az + dz * ((f64::from(x) - ax) / dx).clamp(0.0, 1.0);
                let (p, q) = (at(i * BY - 2), at((i + 1) * BY + 2));
                (p.min(q) as i32 - 3, p.max(q) as i32 + 3)
            } else {
                (z0, z1)
            };
            for k in square(lo.max(z0))..=square(hi.min(z1)) {
                for &q in self.squares.get(&(i, k)).map_or(&[][..], |l| l) {
                    let (px, pz) = (f64::from(q[0]) - ax, f64::from(q[1]) - az);
                    let along = px * dx + pz * dz;
                    let off = (px * dz - pz * dx).abs() / long.sqrt();
                    let shorter = px * px + pz * pz < long
                        && (px - dx) * (px - dx) + (pz - dz) * (pz - dz) < long;
                    if off <= SAME
                        && along > 0.0
                        && along < long
                        && shorter
                        && q != a
                        && q != b
                        && best.is_none_or(|(o, p)| (off, q) < (o, p))
                    {
                        best = Some((off, q));
                    }
                }
            }
        }
        best.map(|(_, q)| q)
    }

    /// **The corners along a side**, between its ends, from `a` to `b`: the
    /// side is halved at a corner on it, and each half again. Which corner is
    /// asked the same way round whoever asks, so both pieces of a side are cut
    /// at the same places.
    fn along(&self, a: [i32; 2], b: [i32; 2], found: &mut Found, out: &mut Vec<[i32; 2]>) {
        let side = (a.min(b), a.max(b));
        let on = *found.entry(side).or_insert_with(|| self.on(side.0, side.1));
        if let Some(q) = on {
            self.along(a, q, found, out);
            out.push(q);
            self.along(q, b, found, out);
        }
    }
}

/// **The pieces made one sheet**: corners a hair apart made one, and every
/// corner on a neighbour's side made a corner of that side too, lit as the
/// side was there, so that it looks as it did and no side stands open.
fn closed(boxes: &mut [Vec<Tri>]) {
    let mut corners = Corners {
        squares: Default::default(),
        all: Default::default(),
    };
    for t in boxes.iter_mut().flatten() {
        for q in t {
            match corners.kept(q.at) {
                Some(at) => q.at = at,
                None => corners.keep(q.at),
            }
        }
    }
    let (mut between, mut ring) = (Vec::new(), Vec::new());
    let mut found = Found::default();
    for tris in boxes {
        for t in std::mem::take(tris) {
            if !whole(&t) {
                continue;
            }
            ring.clear();
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                ring.push(a);
                between.clear();
                corners.along(a.at, b.at, &mut found, &mut between);
                let d = [b.at[0] - a.at[0], b.at[1] - a.at[1]].map(|v| v as f32);
                for &at in &between {
                    let p = [at[0] - a.at[0], at[1] - a.at[1]].map(|v| v as f32);
                    let s =
                        ((p[0] * d[0] + p[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
                    let mix = |x: f32, y: f32| x + (y - x) * s;
                    ring.push(Corner {
                        at,
                        colour: std::array::from_fn(|i| mix(a.colour[i], b.colour[i])),
                        normal: std::array::from_fn(|i| mix(a.normal[i], b.normal[i])),
                    });
                }
            }
            ears(&mut ring, area(&t).signum(), tris);
        }
    }
}

/// A ring of corners into triangles, the fattest ear first; `turn` the way it
/// runs.
fn ears(ring: &mut Vec<Corner>, turn: i64, out: &mut Vec<Tri>) {
    while ring.len() >= 3 {
        let n = ring.len();
        let ear = |k: usize| [ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]];
        let fat = |k: usize| {
            let t = ear(k);
            let side = |a: usize, b: usize| {
                let d = [0, 1].map(|i| f64::from(t[a].at[i] - t[b].at[i]));
                d[0] * d[0] + d[1] * d[1]
            };
            (area(&t) * turn) as f64 / side(0, 1).max(side(1, 2)).max(side(2, 0)).max(1.0)
        };
        // Its new side may pass no other corner of the ring, which would be
        // left out of the side: the two pieces of that side would not meet.
        let past = |k: usize| {
            let [a, _, b] = ear(k).map(|q| q.at.map(f64::from));
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let long = dx * dx + dz * dz;
            (0..n).any(|m| {
                let p = ring[m].at.map(f64::from);
                let along = (p[0] - a[0]) * dx + (p[1] - a[1]) * dz;
                let off = ((p[0] - a[0]) * dz - (p[1] - a[1]) * dx).abs() / long.sqrt();
                n > 3 && m != k && off < 0.75 && along > 0.0 && along < long
            })
        };
        let Some((best, how)) = (0..n)
            .map(|k| (k, if past(k) { f64::MIN } else { fat(k) }))
            .max_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return;
        };
        if how <= 0.0 {
            // Every ear would pass a corner by: fan from the middle instead,
            // which leaves every side of the ring a side. (A ring along one
            // line has no triangle in it.)
            let mut middle = ring[0];
            for i in 0..2 {
                let sum: i64 = ring.iter().map(|q| i64::from(q.at[i])).sum();
                middle.at[i] = (sum as f64 / n as f64).round() as i32;
            }
            for k in 0..n {
                let t = [ring[k], ring[(k + 1) % n], middle];
                if area(&t) != 0 {
                    out.push(t);
                }
            }
            return;
        }
        out.push(ear(best));
        ring.remove(best);
    }
}

/// A part of the plan the surface lies over: a box's, cut to `keep`.
pub(super) struct Over {
    pub x: (f32, f32),
    pub z: (f32, f32),
    pub keep: Vec<Keep>,
}

/// The whole roof's rock: each slab's, and the lid's boxes' as one after
/// them, and what nobody can see.
struct Sheet {
    /// The slabs, by their corners.
    slabs: Vec<[u32; 4]>,
    seen: Vec<Vec<Tri>>,
    flat: Vec<Vec<Tri>>,
}

fn key((x0, x1): (f32, f32), (z0, z1): (f32, f32)) -> [u32; 4] {
    [x0, x1, z0, z1].map(f32::to_bits)
}

/// **The boxes' sides made to meet**: two slabs lap by a few centimetres
/// (`sim::underfall::roof`), where their rock is one.
fn without_laps(over: &mut [Over]) {
    for axis in 0..2 {
        let mut all: Vec<f32> = over
            .iter()
            .flat_map(|o| {
                let (a, b) = if axis == 0 { o.x } else { o.z };
                [a, b]
            })
            .collect();
        all.sort_by(f32::total_cmp);
        let mut firsts: Vec<f32> = Vec::new();
        for v in all {
            if firsts.last().is_none_or(|&f| v - f > 0.06) {
                firsts.push(v);
            }
        }
        let first = |v: f32| firsts[firsts.partition_point(|&f| f <= v).saturating_sub(1)];
        for o in over.iter_mut() {
            let side = if axis == 0 { &mut o.x } else { &mut o.z };
            *side = (first(side.0), first(side.1));
        }
    }
}

/// The sheet, made the first time any box of the roof is drawn.
fn sheet(p: &Palette) -> &'static Sheet {
    static SHEET: std::sync::OnceLock<Sheet> = std::sync::OnceLock::new();
    SHEET.get_or_init(|| {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let mut boxes = sim::underfall::roof::near();
        boxes.extend(sim::underfall::roof::infill());
        boxes.retain(super::cavern::is_roof);
        let mut over: Vec<Over> = boxes
            .iter()
            .map(|s| Over {
                x: (f(s.min.x), f(s.max.x)),
                z: (f(s.min.z), f(s.max.z)),
                keep: Vec::new(),
            })
            .collect();
        let slabs: Vec<[u32; 4]> = over.iter().map(|o| key(o.x, o.z)).collect();
        over.extend(super::lid::under());
        without_laps(&mut over);
        // **One rock along the near rim**: where a slab runs up to the lid's
        // column, the column begins where the slab ends, and not at the rim's
        // shaken line under it.
        let (near, lid) = over.split_at_mut(slabs.len());
        for column in lid.iter_mut().filter(|c| !c.keep.is_empty()) {
            let end = near
                .iter()
                .filter(|s| s.x == column.x && s.z.1 > column.z.0 - 4.0)
                .map(|s| s.z.1)
                .fold(f32::MIN, f32::max);
            if end > f32::MIN {
                column.z.0 = end;
                column.keep.clear();
            }
        }
        let mut seen: Vec<Vec<Tri>> = (0..=slabs.len()).map(|_| Vec::new()).collect();
        let mut flat: Vec<Vec<Tri>> = (0..=slabs.len()).map(|_| Vec::new()).collect();
        let mut shaded = Shaded::default();
        for (n, o) in over.iter().enumerate() {
            let part = n.min(slabs.len());
            lay(&mut seen[part], &mut flat[part], &mut shaded, p, o);
        }
        closed(&mut seen);
        Sheet { slabs, seen, flat }
    })
}

/// Triangles of the sheet into a mesh whose own origin stands at `origin` on
/// the map, wound to face down; `up` how high each corner stands over
/// [`FLAT`].
fn put(kit: &mut Kit, origin: Vec3, tris: &[Tri], up: fn(f32, f32) -> f32) {
    // A corner's height is worked out once, however many triangles meet there.
    let mut heights = Fast::<[i32; 2], f32>::default();
    for t in tris {
        if area(t) == 0 {
            continue;
        }
        let base = kit.p.len() as u32;
        for q in t {
            let (x, z) = (q.at[0] as f32 / FINE, q.at[1] as f32 / FINE);
            let y = *heights.entry(q.at).or_insert_with(|| up(x, z));
            kit.p.push((Vec3::new(x, FLAT + y, z) - origin).to_array());
            kit.n
                .push(Vec3::from(q.normal).normalize_or(Vec3::Y).to_array());
            kit.c.push(q.colour);
        }
        let order = if area(t) > 0 { [0, 2, 1] } else { [0, 1, 2] };
        kit.i.extend(order.map(|k| base + k));
    }
}

fn put_part(kit: &mut Kit, origin: Vec3, sheet: &Sheet, part: usize) {
    put(kit, origin, &sheet.seen[part], height);
    put(kit, origin, &sheet.flat[part], |_, _| 0.0);
}

/// **The dark back of the lid's rock**, over the highest the sheet goes: a
/// side that should still stand open shows rock in shadow and not the day.
/// The slabs have theirs (`cavern::roof`).
fn put_back(kit: &mut Kit, origin: Vec3) {
    let dark = look::cave::rock(0.0, 0.0, 0.0).map(|v| v * 0.6);
    let y = FLAT + UP + 0.5;
    for o in super::lid::under() {
        let ((x0, x1), (z0, z1)) = (o.x, o.z);
        // Nobody sees past the end wall.
        let z1 = z1.min(SEEN_Z);
        let (x0, x1) = (x0.max(-SEEN_X), x1.min(SEEN_X));
        if x1 - x0 < 0.1 || z1 - z0 < 0.1 {
            continue;
        }
        let q = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        let all = vec![[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]];
        for part in super::fallwall::cut_back(q).unwrap_or(all) {
            let k = part.map(|[s, t]| {
                let [x, z] = super::fallwall::between(q, s, t);
                Vec3::new(x, y, z) - origin
            });
            for t in [[0, 1, 2], [0, 2, 3]] {
                kit.glow_tri(t.map(|i| k[i]), Vec3::NEG_Y, Vec3::Y, [(dark, 1.0); 3]);
            }
        }
    }
}

/// The sheet over the slab of the roof whose corners these are.
pub(super) fn lay_slab(kit: &mut Kit, p: &Palette, origin: Vec3, x: (f32, f32), z: (f32, f32)) {
    let sheet = sheet(p);
    if let Some(n) = sheet.slabs.iter().position(|&s| s == key(x, z)) {
        put_part(kit, origin, sheet, n);
    }
}

/// The sheet over the lid's boxes.
pub(super) fn lay_lid(kit: &mut Kit, p: &Palette, origin: Vec3) {
    let sheet = sheet(p);
    put_part(kit, origin, sheet, sheet.slabs.len());
    put_back(kit, origin);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **No roof mesh is empty, and the roof is inside its budget.** A mesh
    /// with no vertices stops the browser. Every slab of the roof, the lid's
    /// meshes, and its cracks and lips; the lid's top apart, the whole is at
    /// most 160 000 triangles and 450 000 vertices.
    #[test]
    fn no_roof_mesh_is_empty_and_the_roof_is_in_its_budget() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let f = |v: sim::Fx| v.to_f32_for_render();
        let at = |v: sim::V3| Vec3::new(f(v.x), f(v.y), f(v.z));
        let (mut tris, mut verts) = (0, 0);
        let mut count = |m: &Mesh, what: &str| {
            let (v, t) = (m.count_vertices(), m.indices().map_or(0, |i| i.len() / 3));
            assert!(v > 0 && t > 0, "{what} is empty");
            verts += v;
            tris += t;
        };
        let begun = std::time::Instant::now();
        let mut slabs = sim::underfall::roof::near();
        slabs.extend(sim::underfall::roof::infill());
        for s in &slabs {
            let mesh = super::super::cavern::roof(at(s.min), at(s.max), &p, true);
            count(&mesh, "a slab of the roof");
        }
        let carrier = sim::underfall::layout::lid()
            .into_iter()
            .find(|s| form_of(ArenaId::UNDERFALL, s, true) == Form::Lid)
            .expect("the box the lid is built in");
        let size = at(carrier.max) - at(carrier.min);
        let (body, growth, above) =
            build_all(Form::Lid, size, 7, Material::Rock, &p, true).expect("the lid");
        println!("the roof made in {:?}", begun.elapsed());
        count(&body, "the lid");
        count(&growth.expect("what grows"), "the lid's growth");
        assert!(above.expect("the lid's top").count_vertices() > 0);
        println!("{tris} triangles, {verts} vertices");
        assert!(
            tris <= 160_000 && verts <= 450_000,
            "{tris} triangles, {verts} vertices"
        );
        let o = super::super::lid::origin(size);
        for strip in [super::super::pitcrack::cracks, super::super::pitcrack::lips] {
            let mut kit = Kit::new();
            strip(&mut kit, &p, o);
            assert!(
                !kit.build().indices().is_none_or(|i| i.is_empty()),
                "no crack"
            );
        }
    }

    /// The rock sheet's triangles as the meshes draw them, every slab's and
    /// the lid's, on the lattice of the map they are made on: what is under
    /// somebody looking up, without the throats, the caps and the faces.
    fn as_drawn() -> Vec<[[i64; 2]; 3]> {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let f = |v: sim::Fx| v.to_f32_for_render();
        let at = |v: sim::V3| Vec3::new(f(v.x), f(v.y), f(v.z));
        let mut meshes = Vec::new();
        let mut slabs = sim::underfall::roof::near();
        slabs.extend(sim::underfall::roof::infill());
        for s in &slabs {
            let (lo, hi) = (at(s.min), at(s.max));
            meshes.push((
                (lo + hi) * 0.5,
                super::super::cavern::roof(lo, hi, &p, true),
            ));
        }
        let carrier = sim::underfall::layout::lid()
            .into_iter()
            .find(|s| form_of(ArenaId::UNDERFALL, s, true) == Form::Lid)
            .expect("the box the lid is built in");
        let size = at(carrier.max) - at(carrier.min);
        let (body, _, _) =
            build_all(Form::Lid, size, 7, Material::Rock, &p, true).expect("the lid");
        meshes.push((super::super::lid::origin(size), body));
        let mut out = Vec::new();
        for (origin, mesh) in &meshes {
            let ps = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("positions");
            let ids: Vec<usize> = mesh.indices().expect("indices").iter().collect();
            for t in ids.chunks(3) {
                let v = [0, 1, 2].map(|k| Vec3::from(ps[t[k]]) + *origin);
                let on = |q: &Vec3| (q.y - FLAT - height(q.x, q.z)).abs() < 0.05;
                // Wound to face down, into the pit.
                if (v[1] - v[0]).cross(v[2] - v[0]).y >= 0.0 || !v.iter().all(on) {
                    continue;
                }
                out.push(v.map(|q| [(q.x * 64.0).round() as i64, (q.z * 64.0).round() as i64]));
            }
        }
        out
    }

    /// **No edge of the roof stands open** but where the rock ends: its rim,
    /// the holes' rims, and where it goes behind the end wall and into the
    /// mountains. A corner of one piece on the middle of a neighbour's side,
    /// or two corners that should be one, show the sky through as a white
    /// point. Every side drawn once has no rock just beyond it.
    #[test]
    fn no_edge_of_the_roof_stands_open() {
        let tris = as_drawn();
        let mut sides = std::collections::HashMap::<([i64; 2], [i64; 2]), (u32, [i64; 2])>::new();
        for t in &tris {
            for k in 0..3 {
                let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                let e = sides.entry((a.min(b), a.max(b))).or_insert((0, c));
                e.0 += 1;
            }
        }
        // The triangles by the squares of four metres they stand over.
        let square = |v: f64| (v / 256.0).floor() as i64;
        let mut squares = std::collections::HashMap::<(i64, i64), Vec<usize>>::new();
        for (n, t) in tris.iter().enumerate() {
            let lo = |k: usize| t.iter().map(|q| q[k]).min().unwrap() as f64;
            let hi = |k: usize| t.iter().map(|q| q[k]).max().unwrap() as f64;
            for i in square(lo(0))..=square(hi(0)) {
                for j in square(lo(1))..=square(hi(1)) {
                    squares.entry((i, j)).or_default().push(n);
                }
            }
        }
        let rock = |x: f64, z: f64| {
            squares.get(&(square(x), square(z))).is_some_and(|l| {
                l.iter().any(|&n| {
                    let [a, b, c] = tris[n].map(|q| [q[0] as f64, q[1] as f64]);
                    let side = |p: [f64; 2], q: [f64; 2]| {
                        (q[0] - p[0]) * (z - p[1]) - (q[1] - p[1]) * (x - p[0])
                    };
                    let (s, t, u) = (side(a, b), side(b, c), side(c, a));
                    (s > 0.0 && t > 0.0 && u > 0.0) || (s < 0.0 && t < 0.0 && u < 0.0)
                })
            })
        };
        let (mut open, mut long, mut first) = (0, 0.0, Vec::new());
        for (&(a, b), &(times, c)) in &sides {
            if times != 1 {
                continue;
            }
            let [a, b, c] = [a, b, c].map(|q| Vec2::new(q[0] as f32, q[1] as f32));
            let along = (b - a).normalize_or(Vec2::X);
            let mut out = Vec2::new(-along.y, along.x);
            if out.dot(c - a) > 0.0 {
                out = -out;
            }
            // Just beyond its middle and a little further, in lattice steps.
            let mid = (a + b) * 0.5;
            let beyond = [2.0, 16.0].iter().any(|&far| {
                let q = mid + out * far;
                let inside = q.x.abs() < (SEEN_X - 1.0) * 64.0 && q.y < (SEEN_Z - 1.0) * 64.0;
                inside && rock(q.x as f64 + 0.013, q.y as f64 + 0.007)
            });
            if beyond {
                open += 1;
                long += a.distance(b) / 64.0;
                if first.len() < 6 {
                    first.push((mid / 64.0, a.distance(b) / 64.0));
                }
            }
        }
        println!("{open} sides open of {} triangles", tris.len());
        // **The ceiling is 400, and it may only go down.** It is not nought
        // because where many cuts crowd into a few centimetres a corner can
        // still stand just off a side it should be on (280 sides when this
        // was written, against 51 613 before the pieces were made one
        // sheet). Behind every one is the dark back of the rock (`put_back`,
        // and the slabs' caps), so what shows there is shadow and never the
        // sky. A change that opens more is a fault to mend, not a number to
        // raise.
        assert!(
            open <= 400,
            "{open} sides stand open with rock beyond, {long:.0} m of them, of {} triangles: {first:?}",
            tris.len()
        );
    }

    /// **No step and no gap**: the surface is one height at every point, so
    /// two points a hand apart are a hand apart in height at the most, over
    /// every square's side, fine or coarse.
    #[test]
    fn the_rock_has_no_step_between_one_square_and_the_next() {
        for k in -8..32 {
            for i in -22..22 {
                for n in 0..16 {
                    let t = n as f32 * 2.0 + 0.7;
                    let (x, z) = (i as f32 * BIG, k as f32 * BIG + t);
                    for (a, b) in [
                        (height(x - 0.02, z), height(x + 0.02, z)),
                        (
                            height(k as f32 * BIG + t, i as f32 * BIG - 0.02),
                            height(k as f32 * BIG + t, i as f32 * BIG + 0.02),
                        ),
                    ] {
                        assert!((a - b).abs() < 0.1, "a step of {} m at {x}, {z}", a - b);
                        assert!((-DOWN..=UP).contains(&a), "{a} m at {x}, {z}");
                    }
                }
            }
        }
    }
}
