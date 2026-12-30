//! **The two holes of the bowl, seen from above**: a ragged edge torn in the
//! ground, broken brown earth round it, and the walls of the drop going down
//! out of the day. Their outlines are the pit's roof's
//! (`look::lightwell::holes`). What is seen through them is the pit itself
//! (`crate::stream`), and far under it a plane of the dark for where nothing
//! of the pit is drawn.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::atlas::Atlas;

use crate::land::patches;
use crate::paint::Materials;
use crate::river::Faces;
use crate::shapes::hash01;
use look::bowl::{CUT, ROOT};

/// The outlines of the two holes, metres: the openings in the pit's roof,
/// which are what a body falls through (the bowl's cover carries
/// the grass up to them).
fn outlines() -> [Vec<Vec2>; 2] {
    look::lightwell::holes().map(|h| h.outline.iter().map(|&[x, z]| Vec2::new(x, z)).collect())
}

/// How far outside an outline a point is, negative inside, metres.
fn outside(line: &[Vec2], p: Vec2) -> f32 {
    let mut best = f32::MAX;
    let mut within = false;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let along = b - a;
        let t = ((p - a).dot(along) / along.length_squared().max(1e-3)).clamp(0.0, 1.0);
        best = best.min(p.distance(a + along * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * along.x {
            within = !within;
        }
    }
    if within { -best } else { best }
}

/// How deep a bite out of the drawn edge may go into what holds, metres:
/// under the 30 cm a body may stand on and not see drawn.
const BITE: f32 = 0.27;

/// **Where nothing holds a body** round the holes, as the simulation has it:
/// the upper land's holes (`sim::underfall::bowl::holes`) less the boxes that
/// carry the grass back over them. The drawn ground is cut to exactly this.
struct Open {
    /// Where the cells below begin and end, sorted.
    xs: Vec<f32>,
    zs: Vec<f32>,
    /// The open ground, as rectangles `[x0, x1, z0, z1]`.
    rects: Vec<[f32; 4]>,
    /// The edge between what is open and what is not: all of it, for the
    /// test that holds the cells to it.
    #[cfg(test)]
    edges: Vec<[Vec2; 2]>,
    /// The two squares of map round the holes in cells ([`CELL`]), each with
    /// the few of the above that matter anywhere in it.
    cells: Vec<Near>,
}

/// The edges that can be the nearest to some point of a cell, and the open
/// rectangles that reach into it.
#[derive(Default)]
struct Near {
    edges: Vec<[Vec2; 2]>,
    rects: Vec<[f32; 4]>,
}

/// The side of a cell, metres.
const CELL: f32 = 4.0;
/// Where round the holes a distance is asked for: `x` from and to, and the
/// two stretches of `z`, one a hole. Whole cells.
const X: [f32; 2] = [-110.0, 70.0];
const Z: [[f32; 2]; 2] = [[-50.0, 110.0], [470.0, 610.0]];
const ACROSS: usize = ((X[1] - X[0]) / CELL) as usize;
const DOWN: [usize; 2] = [
    ((Z[0][1] - Z[0][0]) / CELL) as usize,
    ((Z[1][1] - Z[1][0]) / CELL) as usize,
];

/// Which cell a point is in; none, far from both holes.
fn cell_of(p: Vec2) -> Option<usize> {
    if !(X[0]..X[1]).contains(&p.x) {
        return None;
    }
    let hole = Z.iter().position(|z| (z[0]..z[1]).contains(&p.y))?;
    let i = ((p.x - X[0]) / CELL) as usize;
    let j = ((p.y - Z[hole][0]) / CELL) as usize;
    let before = if hole == 1 { DOWN[0] } else { 0 };
    Some((before + j) * ACROSS + i)
}

/// How far a point is from an edge, which runs along an axis.
fn to_edge(p: Vec2, &[a, b]: &[Vec2; 2]) -> f32 {
    p.distance(p.clamp(a.min(b), a.max(b)))
}

/// What is by, of a list of edges: the least distance.
fn nearest(edges: &[[Vec2; 2]], p: Vec2) -> f32 {
    edges.iter().map(|e| to_edge(p, e)).fold(f32::MAX, f32::min)
}

fn in_any(rects: &[[f32; 4]], p: Vec2) -> bool {
    rects
        .iter()
        .any(|r| p.x >= r[0] && p.x <= r[1] && p.y >= r[2] && p.y <= r[3])
}

/// The cells, from every edge and rectangle there is. An edge is left out of
/// a cell only if another is nearer to all of it.
fn cells(edges: &[[Vec2; 2]], rects: &[[f32; 4]]) -> Vec<Near> {
    // From a cell's middle to its corner, and a little for the rounding.
    let half = CELL * std::f32::consts::FRAC_1_SQRT_2 + 0.01;
    let mut all = Vec::with_capacity(ACROSS * (DOWN[0] + DOWN[1]));
    for (z, down) in Z.iter().zip(DOWN) {
        for j in 0..down {
            for i in 0..ACROSS {
                let lo = Vec2::new(X[0] + i as f32 * CELL, z[0] + j as f32 * CELL);
                let mid = lo + CELL * 0.5;
                let reach = nearest(edges, mid) + 2.0 * half;
                all.push(Near {
                    edges: edges
                        .iter()
                        .filter(|e| to_edge(mid, e) <= reach)
                        .copied()
                        .collect(),
                    rects: rects
                        .iter()
                        .filter(|r| {
                            r[0] <= lo.x + CELL + 0.01
                                && r[1] >= lo.x - 0.01
                                && r[2] <= lo.y + CELL + 0.01
                                && r[3] >= lo.y - 0.01
                        })
                        .copied()
                        .collect(),
                });
            }
        }
    }
    all
}

impl Open {
    fn new() -> Open {
        let atlas = sim::atlas::of(sim::arena::ArenaId::UNDERFALL);
        let f = |v: sim::Fx| v.to_f32_for_render();
        let holes: Vec<[f32; 4]> = sim::underfall::bowl::holes()
            .into_iter()
            .map(|(x0, z0, x1, z1)| [x0 as f32, x1 as f32, z0 as f32, z1 as f32])
            .collect();
        let grass = crate::storey::FLOOR;
        let cover: Vec<[f32; 4]> = atlas
            .solids
            .iter()
            .filter(|s| (f(s.max.y) - grass).abs() < 0.01 && crate::storey::upper_box(s))
            .map(|s| [f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)])
            .filter(|c| {
                holes
                    .iter()
                    .any(|h| c[0] < h[1] && c[1] > h[0] && c[2] < h[3] && c[3] > h[2])
            })
            .collect();
        let lines = |k: usize| {
            let mut v: Vec<f32> = holes
                .iter()
                .chain(&cover)
                .flat_map(|r| [r[k], r[k + 1]])
                .collect();
            v.sort_by(f32::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
            v
        };
        let (xs, zs) = (lines(0), lines(2));
        let (nx, nz) = (xs.len() - 1, zs.len() - 1);
        let has = |list: &[[f32; 4]], x: f32, z: f32| {
            list.iter()
                .any(|r| x > r[0] && x < r[1] && z > r[2] && z < r[3])
        };
        let mut open = vec![false; nx * nz];
        for j in 0..nz {
            for i in 0..nx {
                let (x, z) = ((xs[i] + xs[i + 1]) * 0.5, (zs[j] + zs[j + 1]) * 0.5);
                open[j * nx + i] = has(&holes, x, z) && !has(&cover, x, z);
            }
        }
        let at = |i: isize, j: isize| {
            i >= 0
                && j >= 0
                && (i as usize) < nx
                && (j as usize) < nz
                && open[j as usize * nx + i as usize]
        };
        let mut rects = Vec::new();
        let mut edges = Vec::new();
        for j in 0..nz {
            let mut i = 0;
            while i < nx {
                if !open[j * nx + i] {
                    i += 1;
                    continue;
                }
                let from = i;
                while i < nx && open[j * nx + i] {
                    i += 1;
                }
                rects.push([xs[from], xs[i], zs[j], zs[j + 1]]);
            }
        }
        for j in 0..=nz as isize {
            for i in 0..=nx as isize {
                let (x, z) = (i as usize, j as usize);
                if x < nx && at(i, j - 1) != at(i, j) {
                    edges.push([Vec2::new(xs[x], zs[z]), Vec2::new(xs[x + 1], zs[z])]);
                }
                if z < nz && at(i - 1, j) != at(i, j) {
                    edges.push([Vec2::new(xs[x], zs[z]), Vec2::new(xs[x], zs[z + 1])]);
                }
            }
        }
        // **Torn**: bites out of the edge, into what holds, never deeper
        // than a stride can tell (`BITE`).
        let open_at = |p: Vec2| {
            rects
                .iter()
                .any(|r: &[f32; 4]| p.x > r[0] && p.x < r[1] && p.y > r[2] && p.y < r[3])
        };
        let mut bites = Vec::new();
        for &[a, b] in &edges {
            let n = (a.distance(b) / 0.7).ceil().max(1.0) as u32;
            for k in 0..n {
                let (c, d) = (
                    a.lerp(b, k as f32 / n as f32),
                    a.lerp(b, (k + 1) as f32 / n as f32),
                );
                let h = hash01((c.x * 7.0) as i32 as u32, (c.y * 7.0) as i32 as u32, 241);
                let deep = BITE * h * h.sqrt();
                let mid = c.midpoint(d);
                let across = (d - c).perp().normalize_or_zero();
                let into = if open_at(mid + across * 0.05) {
                    -across
                } else {
                    across
                };
                let (lo, hi) = (c.min(d + into * deep), d.max(c + into * deep));
                let (lo, hi) = (
                    lo.min(d).min(c + into * deep),
                    hi.max(c).max(d + into * deep),
                );
                bites.push([lo.x, hi.x, lo.y, hi.y]);
            }
        }
        rects.extend(bites);
        Open {
            cells: cells(&edges, &rects),
            xs,
            zs,
            rects,
            #[cfg(test)]
            edges,
        }
    }

    fn get() -> &'static Open {
        static OPEN: std::sync::OnceLock<Open> = std::sync::OnceLock::new();
        OPEN.get_or_init(Open::new)
    }
}

/// **How far a map point is outside the nearer hole's edge**, metres,
/// negative over the drop. Anywhere far from both it is just a great number.
pub fn edge_off(x: f32, z: f32) -> f32 {
    let p = Vec2::new(x, z);
    let Some(cell) = cell_of(p) else {
        return 1000.0;
    };
    // Asked for at every corner of the ground and every step of the river:
    // through every edge there is, it was two thirds of the page's opening.
    let near = &Open::get().cells[cell];
    let d = nearest(&near.edges, p);
    let inside = in_any(&near.rects, p);
    if inside { -d } else { d }
}

/// The part of a polygon on the side of a line where `keep` is not negative.
fn half(poly: &[Vec2], keep: impl Fn(Vec2) -> f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let (da, db) = (keep(a), keep(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            out.push(a.lerp(b, da / (da - db)));
        }
    }
    out
}

/// **What of a triangle of the ground lies on something**, in map `x` and `z`:
/// nothing to say for one clear of the holes, else the triangles left when
/// what is open is taken out of it.
pub fn on_ground(tri: [Vec2; 3]) -> Option<Vec<[Vec2; 3]>> {
    let lo = tri[0].min(tri[1]).min(tri[2]);
    let hi = tri[0].max(tri[1]).max(tri[2]);
    let open = Open::get();
    let (first, last) = (open.xs.first()?, open.xs.last()?);
    if hi.x < *first || lo.x > *last || hi.y < open.zs[0] || lo.y > *open.zs.last()? {
        return None;
    }
    let cuts: Vec<&[f32; 4]> = open
        .rects
        .iter()
        .filter(|r| lo.x < r[1] && hi.x > r[0] && lo.y < r[3] && hi.y > r[2])
        .collect();
    if cuts.is_empty() {
        return None;
    }
    let mut left = vec![tri.to_vec()];
    for r in cuts {
        let mut next = Vec::new();
        for poly in left {
            // West of it, east of it, and between them south and north.
            next.push(half(&poly, |p| r[0] - p.x));
            next.push(half(&poly, |p| p.x - r[1]));
            let mid = half(&half(&poly, |p| p.x - r[0]), |p| r[1] - p.x);
            next.push(half(&mid, |p| r[2] - p.y));
            next.push(half(&mid, |p| p.y - r[3]));
        }
        next.retain(|p| p.len() > 2 && area(p) > 1e-4);
        left = next;
    }
    Some(
        left.iter()
            .flat_map(|p| (1..p.len() - 1).map(|i| [p[0], p[i], p[i + 1]]))
            .collect(),
    )
}

fn area(p: &[Vec2]) -> f32 {
    let twice: f32 = (1..p.len() - 1)
        .map(|i| (p[i] - p[0]).perp_dot(p[i + 1] - p[0]))
        .sum();
    (twice * 0.5).abs()
}

/// The rings of a hole's wall, from the turf down to the pit's ceiling: how
/// far down, and how far the face breaks at that height, metres -- back into
/// the rock above the roof's boxes, and out from them as ledges below.
const RINGS: [(f32, f32); 21] = [
    (0.0, 0.0),
    (0.45, 0.15),
    (1.3, 0.7),
    (2.3, 0.6),
    (4.0, 1.6),
    (6.0, 1.3),
    (8.5, 0.9),
    (10.5, 0.0),
    (13.0, 0.3),
    (16.0, 0.0),
    (16.8, 1.3),
    (20.0, 0.5),
    (24.0, 0.1),
    (24.8, 1.5),
    (29.0, 0.6),
    (34.0, 0.2),
    (34.8, 1.4),
    (40.0, 0.4),
    (46.0, 1.0),
    (52.0, 0.2),
    (57.0, 0.6),
];
/// The rings down to here stand on the torn edge; the roof's boxes begin just
/// under them.
const OVER_ROOF: usize = 7;

/// **How far into the drop the roof's rock reaches** past each point of the
/// edge, metres, eased along the edge: the wall under the roof's top stands
/// out this far, so that no box is seen.
fn jut(rim: &[(Vec2, Vec2)]) -> Vec<f32> {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let mut slabs = sim::underfall::roof::near();
    slabs.extend(sim::underfall::roof::infill());
    slabs.extend(sim::underfall::layout::lid());
    let boxes: Vec<[f32; 4]> = slabs
        .iter()
        .map(|s| [f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)])
        .collect();
    let raw: Vec<f32> = rim
        .iter()
        .map(|&(p, out)| {
            (0..=24)
                .rev()
                .map(|k| k as f32 * 0.25)
                .find(|t| {
                    let q = p - out * *t;
                    boxes
                        .iter()
                        .any(|b| q.x >= b[0] && q.x <= b[1] && q.y >= b[2] && q.y <= b[3])
                })
                .unwrap_or(0.0)
        })
        .collect();
    let n = raw.len();
    let near = |v: &[f32], i: usize, r: usize| -> Vec<f32> {
        (0..=2 * r).map(|k| v[(i + n + k - r) % n]).collect()
    };
    let most: Vec<f32> = (0..n)
        .map(|i| near(&raw, i, 4).into_iter().fold(0.0, f32::max))
        .collect();
    (0..n)
        .map(|i| near(&most, i, 3).iter().sum::<f32>() / 7.0 + 0.4)
        .collect()
}

/// The dark at the bottom of everything.
const ABYSS: [f32; 3] = [0.02, 0.045, 0.085];

#[derive(Default)]
struct Tris {
    at: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
}

impl Tris {
    fn tri(&mut self, p: [Vec3; 3], rgb: [[f32; 3]; 3]) {
        for (v, c) in p.into_iter().zip(rgb) {
            self.at.push(v.to_array());
            let c = look::tint::linear(c);
            self.colour.push([c[0], c[1], c[2], 1.0]);
        }
    }

    fn mesh(self) -> Mesh {
        let n = self.at.len() as u32;
        let up = vec![[0.0, 1.0, 0.0]; n as usize];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
        .with_inserted_indices(Indices::U32((0..n).collect()))
    }
}

fn shaded(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

/// The drop of one hole, in map coordinates.
/// `over` the roof's boxes, the wall under the roof's top stands out past
/// them; else it stands back behind the great fall's own wall.
fn drop_mesh(atlas: &Atlas, line: &[Vec2], seed: u32, over: bool) -> Mesh {
    let height = |p: Vec2| crate::storey::upper_height(atlas, p.x, p.y);
    let middle = line.iter().copied().sum::<Vec2>() / line.len() as f32;
    // The torn edge: walked round the outline, each step's point slid in or
    // out to where `edge_off` is nought.
    let mut rim: Vec<(Vec2, Vec2)> = Vec::new();
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let steps = (a.distance(b) / 1.2).ceil() as u32;
        for k in 0..steps {
            let q = a.lerp(b, k as f32 / steps as f32);
            let mut out = Vec2::new((b - a).y, -(b - a).x).normalize_or_zero();
            if outside(line, q + out) < 0.0 {
                out = -out;
            }
            let (mut lo, mut hi) = (-5.0f32, 5.0f32);
            for _ in 0..10 {
                let mid = (lo + hi) * 0.5;
                let p = q + out * mid;
                if edge_off(p.x, p.y) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let p = q + out * lo;
            rim.push((p, (p - middle).normalize_or(out)));
        }
    }
    let n = rim.len();
    let jut = jut(&rim);
    let point = |i: usize, r: usize| {
        let (p, out) = rim[i % n];
        let (down, back) = RINGS[r];
        // Broken back in lumps, some of it left standing out.
        let lump = patches(p.x + down, p.y - down, 4.0, seed) - 0.45;
        let fine = hash01((i % n) as u32, r as u32, seed + 1) - 0.5;
        let back = if r < OVER_ROOF {
            back * (1.6 * lump + 0.7 * fine)
        } else {
            // Broad buttresses and ledges, never back past the boxes.
            let broad = patches(p.x + down * 0.3, p.y - down * 0.3, 9.0, seed + 4);
            let rough = back + 1.8 * broad + 0.8 * (fine + 0.5);
            if over {
                -(jut[i % n] + rough)
            } else {
                2.6 + 0.5 * rough
            }
        };
        let at = p + out * back;
        // The ledges dip and rise along the wall.
        let dip = if r >= OVER_ROOF && r + 1 < RINGS.len() {
            (patches(p.x, p.y, 11.0, seed + 12) - 0.5) * 3.6
        } else {
            0.0
        };
        // **The foot is broken rock**, not a row of teeth: the last rings
        // hang in long tongues and short ones below the pit's ceiling and
        // inside the roof's stairs, where nobody stands.
        let foot = ((r + 4).saturating_sub(RINGS.len())) as f32 / 3.0;
        let tongue = (patches(p.x, p.y, 13.0, seed + 21) - 0.45) * 12.0
            + (patches(p.x, p.y, 4.5, seed + 23) - 0.5) * 7.0
            + (hash01((i % n) as u32, 11, seed + 25) - 0.5) * 2.2;
        let reach = patches(p.x, p.y, 7.0, seed + 27) * 3.2;
        let at = if over { at - out * reach * foot } else { at };
        // The soil's foot staggers: no straight line where the earth gives
        // way to the rock.
        let stagger = if (2..OVER_ROOF).contains(&r) {
            (patches(p.x, p.y, 8.0, seed + 31) - 0.5) * down.min(5.0)
                + (hash01((i % n) as u32, 13, seed + 33) - 0.5) * 1.4
        } else {
            0.0
        };
        let drop = down * (1.0 + 0.04 * fine) + dip + tongue * foot + stagger;
        Vec3::new(at.x, height(p) - drop - 0.02, at.y)
    };
    let mut tris = Tris::default();
    for i in 0..n {
        let (_, out) = rim[i];
        // How far the face here turns to the sun.
        let sunny = out.dot(Vec2::new(-0.57, -0.82)).max(0.0);
        // A crack now and then, running down.
        let cracked = hash01(i as u32, 5, seed) < 0.07;
        for r in 0..RINGS.len() - 1 {
            let (a, b) = (point(i, r), point(i + 1, r));
            let (c, d) = (point(i, r + 1), point(i + 1, r + 1));
            let (top_down, low_down) = (RINGS[r].0, RINGS[r + 1].0);
            for (k, half) in [[a, b, d], [a, d, c]].into_iter().enumerate() {
                let facet = hash01(i as u32, (r * 2 + k) as u32, seed + 2);
                let mid = (half[0] + half[1] + half[2]) / 3.0;
                let moss = (patches(mid.x + mid.y, mid.z - mid.y, 3.5, seed + 9) - 0.55) * 3.0;
                // A ledge's top takes what light comes down the drop, and
                // what hangs under one takes none.
                let face = (half[1] - half[0]).cross(half[2] - half[0]);
                let up =
                    face.normalize_or_zero().y * -face.dot(Vec3::new(out.x, 0.0, out.y)).signum();
                let tread = (1.0 + 1.1 * up).clamp(0.6, 1.9);
                let dark = if cracked && top_down > 3.0 && top_down < 34.0 {
                    0.5
                } else {
                    1.0
                };
                let at = |down: f32, ring: usize| {
                    let c = if ring < 4 {
                        // The layers of earth under the turf.
                        shaded(CUT[ring.max(1)], (0.8 + 0.4 * facet) * (1.0 + 0.6 * sunny))
                    } else {
                        look::bowl::wall(down, sunny, facet, moss)
                    };
                    shaded(c, dark * tread)
                };
                let top = at(top_down, if r < 4 { r + 1 } else { r });
                let low = at(low_down, r + 1);
                let colours = if k == 0 {
                    [top, top, low]
                } else {
                    [top, low, low]
                };
                tris.tri(half, colours);
            }
        }
        // Moss hanging from the ledges near the day.
        for r in [5usize, 7, 10] {
            let h = |salt| hash01(i as u32, r as u32 * 8 + salt, seed + 17);
            if h(0) > 0.3 {
                continue;
            }
            let (a, b) = (point(i, r), point(i + 1, r));
            let proud = -Vec3::new(out.x, 0.0, out.y) * 0.12;
            let hang = 0.5 + 2.0 * h(1) * h(1);
            let tip = a.lerp(b, h(2)) - Vec3::Y * hang + proud;
            let rgb = look::bowl::wall(RINGS[r].0, sunny, h(3), 1.0);
            tris.tri([a + proud, b + proud, tip], [rgb, rgb, shaded(rgb, 0.7)]);
        }
        // A lip of earth under the turf, so no gap shows at the edge.
        let (p, q) = (rim[i], rim[(i + 1) % n]);
        let out = |(at, o): (Vec2, Vec2)| {
            let w = at + o * 0.8;
            Vec3::new(w.x, height(w) - 0.12, w.y)
        };
        let soil = shaded(CUT[1], 0.85 + 0.3 * hash01(i as u32, 9, seed));
        let (a, b) = (point(i, 0), point(i + 1, 0));
        tris.tri([a, out(p), out(q)], [soil; 3]);
        tris.tri([a, out(q), b], [soil; 3]);
        // Turf torn off and hanging from the edge, steeply, so that it is
        // never taken for footing: the edge under it is the solid's own,
        // which runs straight for long stretches.
        for k in 0..2u32 {
            let h = |salt| hash01(i as u32, k * 8 + salt, seed + 19);
            let inward = -Vec3::new(p.1.x, 0.0, p.1.y);
            let (from, to) = (k as f32 * 0.5, k as f32 * 0.5 + 0.5);
            let (c, d) = (a.lerp(b, from), a.lerp(b, to));
            let out = 0.15 + 0.85 * h(0) * h(0);
            let tip = c.lerp(d, h(1)) + inward * out - Vec3::Y * (0.25 + out * (0.7 + h(2)));
            let soil = shaded(CUT[1], 0.9 + 0.7 * h(3));
            tris.tri([c, d, tip], [soil, soil, shaded(soil, 0.55)]);
        }
        // Clods and slabs hanging at the lip.
        if hash01(i as u32, 3, seed) < 0.3 {
            let h = |salt| hash01(i as u32, salt, seed + 3);
            let c = point(i, 1) - Vec3::new(p.1.x, 0.0, p.1.y) * (0.2 + 0.6 * h(1));
            let s = 0.25 + 0.7 * h(2);
            let along = Vec3::new(-p.1.y, 0.0, p.1.x) * s;
            let tip = c - Vec3::Y * s * (0.6 + h(3));
            let inward = Vec3::new(p.1.x, 0.0, p.1.y) * -s * 0.6;
            let top = shaded(CUT[1], 1.1);
            let low = shaded(CUT[2], 0.9);
            tris.tri([c - along, c + along, c + inward], [top; 3]);
            tris.tri([c - along, tip, c + inward], [low; 3]);
            tris.tri([c + inward, tip, c + along], [top, low, top]);
        }
        // Roots hanging from the turf's lip.
        for k in 0..3u32 {
            let h = |salt| hash01(i as u32, k * 8 + salt, seed + 13);
            if h(0) > 0.33 {
                continue;
            }
            let (a, b) = (point(i, 0), point(i + 1, 0));
            let away = rim[i].1;
            let inward = -Vec3::new(away.x, 0.0, away.y);
            let along = (b - a).normalize_or_zero();
            let mut at = a.lerp(b, h(1)) + inward * 0.08 - Vec3::Y * 0.1;
            let long = 0.5 + 5.0 * h(2) * h(2) * h(2);
            let mut wide = 0.06 + 0.06 * h(3);
            let tone = shaded(ROOT, 0.6 + 0.6 * h(4));
            for part in 0..3 {
                let kink = along * (h(5 + part) - 0.5) * 0.45 * long;
                let next = at - Vec3::Y * long / 3.0 + inward * 0.1 + kink;
                let thin = wide * 0.55;
                tris.tri(
                    [at - along * wide, at + along * wide, next + along * thin],
                    [tone; 3],
                );
                tris.tri(
                    [at - along * wide, next + along * thin, next - along * thin],
                    [tone; 3],
                );
                (at, wide) = (next, thin);
            }
        }
    }
    tris.mesh()
}

/// **The clods on the torn ground**: lumps 0.1 to 0.8 m across, none on any
/// grid, thick at the lip and thinning away from it, the damp ones nearest.
/// In map coordinates, lit as the ground they lie on.
fn clods(atlas: &Atlas, line: &[Vec2], seed: u32, moving: bool) -> Vec<(Vec2, Mesh)> {
    let height = |p: Vec2| crate::storey::upper_height(atlas, p.x, p.y);
    let mut banks = std::collections::BTreeMap::new();
    let mut number = 0u32;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let along = (b - a).normalize_or_zero();
        let mut away = Vec2::new(along.y, -along.x);
        if outside(line, a.midpoint(b) + away) < 0.0 {
            away = -away;
        }
        for _ in 0..(a.distance(b) * 6.0) as u32 {
            number += 1;
            let h = |salt| hash01(number, salt, seed);
            let q = a.lerp(b, h(1));
            // From the torn edge, not the table's: walk in or out to it.
            let (mut lo, mut hi) = (-5.0f32, 5.0f32);
            for _ in 0..9 {
                let mid = (lo + hi) * 0.5;
                let p = q + away * mid;
                if edge_off(p.x, p.y) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let back = 0.1 + 4.5 * h(2) * h(2);
            let p = q + away * (hi + back) + along * (h(3) - 0.5) * 0.8;
            let big = h(4) * h(4) * h(4);
            let r = 0.05 + 0.35 * big * (1.0 - back / 7.0);
            if edge_off(p.x, p.y) < r {
                continue;
            }
            // Group nearby debris by the lip it came from. A stone
            // thrown back from the edge breaks free with that edge.
            let lip = q + away * hi;
            let key = if moving {
                (lip / 6.).floor().as_ivec2().to_array()
            } else {
                [0; 2]
            };
            let (_, (at, normal, colour)) =
                banks.entry(key).or_insert_with(|| (lip, Faces::default()));
            let rgb = look::bowl::clod(back, h(5));
            let c = Vec3::new(p.x, height(p) - 0.2 * r, p.y);
            // A lump: a ragged foot, a shoulder turned from it, a crown off
            // the middle.
            const SIDES: usize = 6;
            let turn = h(6) * std::f32::consts::TAU;
            let ring = |k: usize, level: u32| {
                let k = k % SIDES;
                let h = |salt| hash01(number * 16 + k as u32, salt + level, seed + 1);
                let a = turn
                    + (k as f32 + 0.45 * level as f32 + 0.5 * h(11)) / SIDES as f32
                        * std::f32::consts::TAU;
                let wide = r * (0.6 + 0.8 * h(13)) * (1.0 - 0.3 * level as f32);
                let up = r * level as f32 * (0.45 + 0.6 * h(15));
                c + Vec3::new(a.cos() * wide, up, a.sin() * wide)
            };
            let crown = c + Vec3::new((h(7) - 0.5) * r, r * (0.8 + 0.7 * h(8)), (h(9) - 0.5) * r);
            let mut face = |p: [Vec3; 3]| {
                let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
                let mid = (p[0] + p[1] + p[2]) / 3.0;
                if n.dot(mid - c) < 0.0 {
                    n = -n;
                }
                // Wound to face out, so the far side is not drawn.
                let p = if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0 {
                    [p[0], p[2], p[1]]
                } else {
                    p
                };
                let lin = look::tint::linear(rgb);
                for v in p {
                    at.push(v.to_array());
                    normal.push(n.to_array());
                    colour.push([lin[0], lin[1], lin[2], 1.0]);
                }
            };
            for k in 0..SIDES {
                face([ring(k, 0), ring(k + 1, 0), ring(k, 1)]);
                face([ring(k + 1, 0), ring(k + 1, 1), ring(k, 1)]);
                face([ring(k, 1), ring(k + 1, 1), crown]);
            }
        }
    }
    banks
        .into_values()
        .map(|(lip, (at, normal, colour))| {
            let n = at.len() as u32;
            (
                lip,
                Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::RENDER_WORLD,
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
                .with_inserted_indices(Indices::U32((0..n).collect())),
            )
        })
        .collect()
}

/// **Draw both drops**, `origin` the map's origin as the world sees it.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    atlas: &Atlas,
    origin: Vec3,
    scenery: impl Bundle + Clone,
) {
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    // The dark itself takes none of the day's haze.
    let dark = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    // Under everything the pit is, the dark: a hole shows no sky where the
    // pit is not drawn out to what it can see.
    let mut floor = Tris::default();
    let (w, e, s, n) = (-1200.0, 1200.0, -900.0, 1500.0);
    let at = |x: f32, z: f32| Vec3::new(x, -12.0, z);
    floor.tri([at(w, s), at(e, s), at(e, n)], [ABYSS; 3]);
    floor.tri([at(w, s), at(e, n), at(w, n)], [ABYSS; 3]);
    commands.spawn((
        Mesh3d(meshes.add(floor.mesh())),
        MeshMaterial3d(dark),
        Transform::from_translation(-origin),
        bevy::pbr::NotShadowCaster,
        scenery.clone(),
    ));
    breakage::spawn(commands, meshes, materials, origin, scenery.clone());
    for (k, line) in outlines().iter().enumerate() {
        let soil = materials.paint.add(crate::paint::Paint::white());
        for (lip, mesh) in clods(atlas, line, 241 + k as u32 * 16, k == 0) {
            let mut rim = commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(soil.clone()),
                Transform::from_translation(-origin),
                scenery.clone(),
            ));
            if k == 0 {
                rim.insert(breakage::FreshRim::Edge(lip));
            }
        }
        let mut wall = commands.spawn((
            Mesh3d(meshes.add(drop_mesh(atlas, line, 221 + k as u32 * 16, k == 0))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(-origin),
            bevy::pbr::NotShadowCaster,
            scenery.clone(),
        ));
        if k == 0 {
            wall.insert(breakage::FreshRim::Wall);
        }
    }
}

/// The original film's rings, fitted to the real upper plates. No film
/// clock, root path or animated pose is used here. Each ring samples the
/// lift under its own cross section, including on a replay or rewind.
#[derive(Component)]
pub(crate) struct Back {
    line: u8,
    along: sim::Fx,
    radius: f32,
    spacing: f32,
}

/// Small overlapping disturbances in the shallows, ahead of either pass.
#[derive(Component)]
pub(crate) struct BankRipple {
    centre: Vec3,
    phase: f32,
}

pub(crate) fn grow_back(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    scenery: impl Bundle + Clone,
    line: u8,
) {
    if line == sim::heave::PIT_LINE {
        let ring = meshes.add(Torus::new(0.985, 1.));
        let water = materials.standard.add(StandardMaterial {
            base_color: Color::srgba(0.67, 0.88, 0.92, 0.34),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        for (i, (x, z)) in [(17., 227.), (25., 248.), (18., 270.), (86., 258.)]
            .into_iter()
            .enumerate()
        {
            for k in 0..3 {
                commands.spawn((
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(water.clone()),
                    BankRipple {
                        centre: Vec3::new(x, 0.025, z),
                        phase: i as f32 * 0.21 + k as f32 / 3.,
                    },
                    Transform::default(),
                    Visibility::Hidden,
                    bevy::pbr::NotShadowCaster,
                    scenery.clone(),
                ));
            }
        }
    }
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let rings: [Handle<Mesh>; 4] =
        std::array::from_fn(|n| meshes.add(crate::introland::segment(n % 2 == 1, n >= 2).mesh()));
    let length = sim::heave::length(line).to_f32_for_render();
    let mut s = 0.0;
    let mut n = 0;
    while s < length {
        let radius = crate::introland::girth(s, length);
        let spacing = radius * 0.78;
        commands.spawn((
            Mesh3d(rings[n % 4].clone()),
            MeshMaterial3d(material.clone()),
            Back {
                line,
                along: sim::Fx::from_raw((s * 65536.) as i32),
                radius,
                spacing,
            },
            Transform::default(),
            Visibility::Hidden,
            scenery.clone(),
        ));
        s += spacing;
        n += 1;
    }
}

pub(crate) fn lift_back(
    sim: Res<crate::Sim>,
    mut back: Query<(&Back, &mut Transform, &mut Visibility)>,
    mut ripples: Query<(&BankRipple, &mut Transform, &mut Visibility), Without<Back>>,
) {
    let w = &sim.cur;
    let strength = w.heave.pit_rumble().to_f32_for_render();
    for (ring, mut tf, mut vis) in &mut ripples {
        if strength <= 0. {
            *vis = Visibility::Hidden;
            continue;
        }
        let phase = ((w.frame % 110) as f32 / 110. + ring.phase).fract();
        let r = phase * strength * 6.;
        tf.translation = ring.centre - crate::fx3(w.map_origin());
        tf.scale = Vec3::new(r, 1., r);
        *vis = if r > 0.08 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (ring, mut tf, mut vis) in &mut back {
        if w.heave.line != ring.line || w.heave.head() < ring.along {
            *vis = Visibility::Hidden;
            continue;
        }
        // Join the descending root to the upper plates. Orient each
        // ring along the chord, keeping neighbours lapped on steep bends.
        let radius = ring.radius;
        let sample = |s: sim::Fx| {
            let p = sim::heave::along(w.heave.line, s).0;
            let lift = w.heave.lift(w.frame, p.x, p.z).to_f32_for_render();
            if ring.line == sim::heave::PIT_LINE {
                // This section passes under the lower storey. Sample the
                // dry bank, then expose only the back through the split.
                let bank = sim::V3::new(p.x, sim::Fx::from_int(50), p.z);
                let y = sim::atlas::underfall().relief_at(bank).to_f32_for_render();
                let above = w.heave.pit_back(s).to_f32_for_render();
                return Vec3::new(
                    p.x.to_f32_for_render(),
                    y + lift - radius * (1.5 - 0.95 * above),
                    p.z.to_f32_for_render(),
                ) - crate::fx3(w.map_origin());
            }
            let at = sim::V3::new(p.x, sim::Fx::from_int(500), p.z);
            let floor = sim::atlas::underfall()
                .relief_at(at)
                .to_f32_for_render()
                .max(sim::underfall::bowl::DATUM as f32 / 100.);
            // The first stretch is under an occupied roof. Keep the neck
            // buried up to the far bank until the tip has actually struck.
            // After the hit the exposed end follows the descending root.
            let metres = s.to_f32_for_render();
            let radius =
                crate::introland::girth(metres, sim::heave::length(ring.line).to_f32_for_render());
            let front = w.heave.head().to_f32_for_render();
            let smooth = |v: f32| {
                let u = v.clamp(0., 1.);
                u * u * (3. - 2. * u)
            };
            let bank = smooth((metres - 45.) / 50.);
            let rise = smooth((front - metres) / (30. + 1.8 * radius));
            let phase = 0.62 * (metres + 30.).sqrt() - front * 0.029;
            // Drive a lateral and a vertical wave along the lifted strip.
            // Average over several steps so a bend in the line doesn't
            // dislocate the neighbouring plates.
            let axis = |offset| {
                crate::fx3(sim::heave::along(ring.line, s.add(sim::Fx::from_int(offset))).0)
            };
            let tangent = (axis(12) - axis(-12)).normalize_or(Vec3::Z);
            let side = Vec3::Y.cross(tangent) * phase.sin() * bank * rise * 6.;
            let roll = (phase * 2.3 + 1.).sin();
            let base = floor + lift * bank + radius * (-2.0 + bank * rise * (2.05 + 0.40 * roll));
            let arch = Vec3::new(p.x.to_f32_for_render(), base, p.z.to_f32_for_render()) + side;
            // The simulated tail's buried end is four metres below its
            // root. Run beneath the roof from that point even before it
            // breaks, so uncovering the neck never snaps it into place.
            let neck = crate::fx3(w.bred.live[0].pos().add(w.map_origin())) - Vec3::Y * 4.;
            let join = (metres / 75.).clamp(0., 1.);
            let mut centre = neck.lerp(arch, join);
            centre.y -= 8. * join * (1. - join);
            centre - crate::fx3(w.map_origin())
        };
        // As the bank opens each section slides forwards through it.
        // Use the head's travel for both ends so adjoining rings stay joined.
        let carry = |at: sim::Fx| {
            if ring.line == sim::heave::PIT_LINE {
                return at.add(w.heave.head().mul(sim::Fx::ratio(1, 6)));
            }
            let past = w.heave.head().sub(at).to_f32_for_render().max(0.);
            let drift = (past * 0.11).min(19.) * (at.to_f32_for_render() / 110.).clamp(0., 1.);
            at.add(sim::Fx::from_raw((drift * 65536.) as i32))
        };
        let start = carry(ring.along);
        let end = carry(
            ring.along
                .add(sim::Fx::from_raw((ring.spacing * 65536.) as i32)),
        );
        if ring.line == sim::heave::PIT_LINE
            && w.heave.pit_back(start) == sim::Fx::ZERO
            && w.heave.pit_back(end) == sim::Fx::ZERO
        {
            *vis = Visibility::Hidden;
            continue;
        }
        let a = sample(start);
        let b = sample(end);
        let d = (b - a).normalize_or(Vec3::Z);
        let up = (Vec3::Y - d * d.y).normalize_or(Vec3::X);
        tf.translation = (a + b) * 0.5;
        tf.rotation = Quat::from_mat3(&Mat3::from_cols(up.cross(d), up, d));
        tf.scale = Vec3::new(radius, radius, a.distance(b).max(0.1));
        *vis = Visibility::Inherited;
    }
}

mod breakage;
pub(crate) use breakage::{Furrow, show_roof, spawn_wake};

/// The old waterfall may show torn earth. The fresh lip has its own clods
/// and walls, uncovered only when the quarry actually hits.
pub(crate) fn old_edge(x: f32, z: f32) -> f32 {
    if (Z[0][0]..Z[0][1]).contains(&z) {
        1000.0
    } else {
        edge_off(x, z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn inside(p: Vec2, t: &[Vec2; 3]) -> bool {
        let side = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
        s.iter().all(|v| *v >= -1e-3) || s.iter().all(|v| *v <= 1e-3)
    }

    /// The cells leave out nothing that matters: bit for bit the distance
    /// that every edge and every rectangle gives, all over both stretches.
    #[test]
    fn a_cell_answers_as_every_edge_would() {
        let open = Open::get();
        let mut most = 0;
        for n in &open.cells {
            most = most.max(n.edges.len());
        }
        println!("{} edges, at most {most} in a cell", open.edges.len());
        let (mut asked, mut over) = (0, 0);
        for z in Z {
            let mut y = z[0];
            while y < z[1] {
                let mut x = X[0];
                while x < X[1] {
                    let p = Vec2::new(x, y);
                    let d = nearest(&open.edges, p);
                    let want = if in_any(&open.rects, p) { -d } else { d };
                    assert_eq!(edge_off(x, y).to_bits(), want.to_bits(), "at {p}");
                    asked += 1;
                    over += usize::from(want < 0.0);
                    x += 0.93;
                }
                y += 0.87;
            }
        }
        assert!(
            asked > 50_000 && over > 1_000,
            "{asked} asked, {over} over a drop"
        );
        // On a cell's own corners, and past the ends.
        for (x, z) in [(X[0], Z[0][0]), (X[0] + CELL, Z[1][0] + CELL)] {
            let p = Vec2::new(x, z);
            assert_eq!(edge_off(x, z).abs(), nearest(&open.edges, p));
        }
        for (x, z) in [(X[1], 0.0), (0.0, Z[0][1]), (0.0, 300.0), (0.0, Z[1][1])] {
            assert_eq!(edge_off(x, z), 1000.0);
        }
    }

    /// **The drawn edge is the solid edge**: round both holes, no drawn
    /// ground is over air, and no solid ground more than 30 cm in from an
    /// edge is left undrawn -- the bowl's ground as meshed near, against the
    /// upper land's holes and the boxes the simulation stands on in them.
    #[test]
    fn the_drawn_ground_ends_where_the_solid_does() {
        let atlas = sim::atlas::of(sim::arena::ArenaId::UNDERFALL);
        let upper = atlas.upper.as_ref().expect("the bowl");
        let f = |v: sim::Fx| v.to_f32_for_render();
        let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
        let boxes: Vec<[f32; 4]> = atlas
            .solids
            .iter()
            .filter(|s| (f(s.max.y) - crate::storey::FLOOR).abs() < 0.01)
            .filter(|s| crate::storey::upper_box(s))
            .map(|s| [f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z)])
            .collect();
        let solid = |x: f32, z: f32| {
            !upper.holes.holds(fx(x), fx(z))
                || boxes
                    .iter()
                    .any(|b| x >= b[0] && x <= b[1] && z >= b[2] && z <= b[3])
        };
        let size = sim::atlas::TILE_M as f32;
        let mut air = 0;
        let mut ground_seen = 0;
        // The great fall's hole, and the new one.
        for (xs, zs) in [
            ([-60.0f32, 50.0f32], [480.0f32, 600.0f32]),
            ([-95.0, 25.0], [-30.0, 95.0]),
        ] {
            let mut drawn = Vec::new();
            let tile = |v: f32| (v / size).floor() as i32;
            let mut cache = HashMap::new();
            for tx in tile(xs[0])..=tile(xs[1]) {
                for tz in tile(zs[0])..=tile(zs[1]) {
                    let (mesh, _) =
                        crate::land::tile_mesh(atlas, tx, tz, size as usize, &mut cache, true);
                    let Some(at) = mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .and_then(|a| a.as_float3())
                    else {
                        continue;
                    };
                    let corner = Vec2::new(tx as f32, tz as f32) * size;
                    for t in at.chunks_exact(3) {
                        let t = [0, 1, 2].map(|k| Vec2::new(t[k][0], t[k][2]) + corner);
                        // What stands on end is a skirt, not ground; and a
                        // sliver a few centimetres across is nobody's footing.
                        if (t[1] - t[0]).perp_dot(t[2] - t[0]).abs() > 2e-2 {
                            drawn.push(t);
                        }
                    }
                }
            }
            let mut z = zs[0] + 0.13;
            while z < zs[1] {
                let mut x = xs[0] + 0.17;
                while x < xs[1] {
                    let is = drawn.iter().any(|t| inside(Vec2::new(x, z), t));
                    if is {
                        ground_seen += 1;
                        assert!(solid(x, z), "drawn over air at ({x}, {z})");
                    } else if solid(x, z) {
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
}
