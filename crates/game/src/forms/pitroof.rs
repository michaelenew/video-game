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
const PLAIN_X: f32 = 600.0;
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
    kit: &mut Kit,
    seen: &mut Shaded,
    p: &Palette,
    origin: Vec3,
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
        strata(kit, seen, p, origin, face, poly, plate);
        return;
    }
    // `across >= line` is `gx x + gz z >= from`.
    let from = line * BEDDING - c + gx * mid.x + gz * mid.y;
    let (mut part, mut rest) = (Vec::new(), Vec::new());
    clip(poly, (-gx, -gz, -from), &mut part);
    strata(kit, seen, p, origin, face, &part, plate);
    clip(poly, (gx, gz, from), &mut rest);
    let mut line_part = Vec::new();
    for (lo, hi, tone) in [(0.0, PARTING, 0.56), (PARTING, PARTING + 1.2, 1.22)] {
        clip(&rest, (gx, gz, from + lo), &mut part);
        clip(&part, (-gx, -gz, -(from + hi)), &mut line_part);
        let mut shaded = plate;
        shaded.tone *= tone;
        strata(kit, seen, p, origin, face, &line_part, shaded);
    }
    clip(&rest, (gx, gz, from + PARTING + 1.2), &mut part);
    strata(kit, seen, p, origin, face, &part, plate);
}

/// **A part of a face, cut into its plates**, each joint a shadowed break or
/// a pale edge.
#[allow(clippy::too_many_arguments)]
fn jointed(
    kit: &mut Kit,
    seen: &mut Shaded,
    p: &Palette,
    origin: Vec3,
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
        strata(kit, seen, p, origin, face, poly, PLAIN);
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
            strata(kit, seen, p, origin, face, &strip, edge);
            clip(&piece, (n.x, n.y, c + wide), &mut next);
            std::mem::swap(&mut piece, &mut next);
            clip(&piece, (-n.x, -n.y, -(c + wide + 1.4)), &mut strip);
            let mut edge = own;
            edge.tone *= 1.3;
            strata(kit, seen, p, origin, face, &strip, edge);
            clip(&piece, (n.x, n.y, c + wide + 1.4), &mut next);
            std::mem::swap(&mut piece, &mut next);
        }
        bedded(kit, seen, p, origin, face, &piece, own);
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

/// **Lay the surface over a part of the plan**, `x0..x1` by `z0..z1`, cut to
/// `keep`, into a mesh whose own origin stands at `origin` on the map.
pub(super) fn lay(
    kit: &mut Kit,
    p: &Palette,
    origin: Vec3,
    (x0, x1): (f32, f32),
    (z0, z1): (f32, f32),
    keep: &[Keep],
) {
    let (mut poly, mut next, mut near) = (Vec::new(), Vec::new(), Vec::new());
    let mut seen = Shaded::default();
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
            emit(kit, &mut seen, p, origin, v, 0, PLAIN);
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
                            emit(kit, &mut seen, p, origin, v, 0, PLAIN);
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
                        jointed(kit, &mut seen, p, origin, &face, &poly, &mut near);
                    } else {
                        strata(kit, &mut seen, p, origin, &face, &poly, PLAIN);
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
    kit: &mut Kit,
    seen: &mut Shaded,
    p: &Palette,
    origin: Vec3,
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
            emit(kit, seen, p, origin, [v(0), v(n), v(n + 1)], bed, plate);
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
struct Shaded(std::collections::HashMap<[u32; 5], ([f32; 4], [f32; 3])>);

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

/// One triangle of the surface into the mesh, wound to face down.
fn emit(
    kit: &mut Kit,
    seen: &mut Shaded,
    p: &Palette,
    origin: Vec3,
    v: [Vec3; 3],
    bed: i32,
    plate: Plate,
) {
    let raw = (v[1] - v[0]).cross(v[2] - v[0]);
    if raw.length_squared() < 1e-9 {
        return;
    }
    let base = kit.p.len() as u32;
    for v in v {
        let (c, lit) = seen.of(p, v, bed, plate);
        kit.p
            .push((Vec3::new(v.x, FLAT + v.y, v.z) - origin).to_array());
        kit.n.push(lit);
        kit.c.push(c);
    }
    if raw.y > 0.0 {
        kit.i.extend_from_slice(&[base, base + 2, base + 1]);
    } else {
        kit.i.extend_from_slice(&[base, base + 1, base + 2]);
    }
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
        count(&body, "the lid");
        count(&growth.expect("what grows"), "the lid's growth");
        assert!(above.expect("the lid's top").count_vertices() > 0);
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
