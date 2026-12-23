//! **The Underfall's lid, drawn from the rent's outline**
//! (`sim::underfall::rent`, the owner 2026-12-08: "natural terrain needs to
//! have a natural shape to it").
//!
//! The lid is land, 55 m thick, hanging over the lake with a torn rent in it,
//! and it is **one mesh**, drawn from the same outline the lid's collision is
//! tiled from -- not from the collision's boxes, which are only the right
//! size to within a few metres. The mesh is a grid over the whole lid (fine
//! round the rent, coarse far off, cut at the lid's ragged near rim,
//! `rent::FRONT`), and where the grid is over the rent:
//!
//! - a cell wholly inside it is left out, and a corner of any other cell that
//!   is inside is **moved onto the nearest point of the outline** (which is
//!   sampled every few metres and shaken a little), so the lid's underside,
//!   its top and the torn face between them all meet along one line and have
//!   no crack;
//! - that line -- every side of a drawn cell that has no drawn cell beyond --
//!   is **the edge**: a face of turf over soil over strata, leaning out at
//!   the top, with the same bands all the way round, and with the lid's
//!   canopy, roots, vines and hanging turf along it;
//! - the same goes for the lid's near rim over the Lip.
//!
//! The top is not the grid's: it is drawn from the solid boxes themselves
//! (`super::summit::Top`), so that what looks like ground holds a body.
//!
//! It is built in the frame of the box it hangs from (the lid beyond the
//! rent, the last of `layout::lid`'s boxes), and stays inside the whole lid's
//! volume but for the turf's lip and what grows.

use super::summit;
use super::*;
use look::lightwell::depth_in;
use sim::underfall::layout::{SHELF_EDGE_Z, SHELF_END_Z, SHELF_HALF, SHELF_TOP, SHELF_UNDER};
use sim::underfall::rent;

/// How far the face leans out over the underside's edge at the top, and the
/// turf's lip past that.
const LEAN: f32 = 5.0;
const LIP: f32 = 2.2;
/// How far the outline is shaken, along its normal, in metres, and how far
/// apart it is sampled.
const SHAKE: f32 = 1.2;
const SAMPLE: f32 = 5.0;
/// The grid's cell near the rent.
const CELL: f32 = 8.0;

/// A point on the ground, `x` and `z` in map metres.
type P2 = [f32; 2];

/// The carrier's frame: the middle of the box the lid is built in, in map
/// metres, from its size (the lid beyond the rent runs to the lid's end).
pub(super) fn origin(size: Vec3) -> Vec3 {
    Vec3::new(
        0.0,
        (SHELF_UNDER + SHELF_TOP) as f32 * 0.5,
        SHELF_END_Z as f32 - size.z * 0.5,
    )
}

/// Where the lid's near rim is at `x`: the data's, a little shaken.
fn front(s: u32, x: f32) -> f32 {
    let xi = x.round() as i32;
    rent::front_z(xi) as f32 + 2.0 * (vnoise(s, x / 9.0, 0.5, 41) - 0.5)
}

/// The outline, sampled every few metres and shaken: where the lid ends over
/// the rent.
fn samples(s: u32, outline: &[P2]) -> Vec<P2> {
    let n = outline.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dz);
        let k = (len / SAMPLE).ceil().max(1.0) as usize;
        let (nx, nz) = (-dz / len, dx / len);
        for t in 0..k {
            let f = t as f32 / k as f32;
            let (x, z) = (a[0] + dx * f, a[1] + dz * f);
            let shake = SHAKE * 2.0 * (vnoise(s, x / 11.0, z / 11.0, 42) - 0.5);
            out.push([x + nx * shake, z + nz * shake]);
        }
    }
    out
}

/// The grid's lines along one axis: `fine` metres apart across `dense`, a
/// third as often again a step wider as it goes out, to the ends, and at
/// every `extra` the data asks for.
fn lines(lo: f32, hi: f32, dense: [f32; 2], extra: &[f32]) -> Vec<f32> {
    let mut v = vec![lo, hi];
    let mut u = dense[0];
    while u < dense[1] {
        v.push(u);
        u += CELL;
    }
    for dir in [-1.0f32, 1.0] {
        let mut at = if dir < 0.0 { dense[0] } else { dense[1] };
        let mut step = CELL * 1.4;
        loop {
            at += dir * step;
            if at <= lo + 1.0 || at >= hi - 1.0 {
                break;
            }
            v.push(at);
            step *= 1.4;
        }
    }
    v.extend(extra.iter().copied().filter(|e| *e > lo && *e < hi));
    v.sort_by(|a, b| a.total_cmp(b));
    v.dedup_by(|a, b| (*a - *b).abs() < 1.5);
    v
}

/// A grid vertex.
#[derive(Clone, Copy)]
struct Vert {
    at: P2,
    /// Was over the rent, and moved onto its outline.
    cut: bool,
    /// How far from the rent's edge or the near rim, in metres.
    edge: f32,
}

/// A face of the edge: two vertices of the grid, and the way out of the lid
/// (into the rent, or over the Lip).
struct Side {
    a: usize,
    b: usize,
    out: P2,
    /// Is it the rent's edge (and not the near rim)?
    rent: bool,
}

fn unit(v: P2) -> P2 {
    let l = v[0].hypot(v[1]).max(1e-6);
    [v[0] / l, v[1] / l]
}

pub(super) fn lid(
    kit: &mut Kit,
    growth: &mut Kit,
    above: &mut Kit,
    size: Vec3,
    seed: u32,
    p: &Palette,
) {
    let s = seed % 977;
    let o = origin(size);
    let h = (SHELF_TOP - SHELF_UNDER) as f32 * 0.5;
    let local = |x: f32, y: f32, z: f32| Vec3::new(x - o.x, y, z - o.z);
    let outline: Vec<P2> = rent::OUTLINE
        .iter()
        .map(|&(x, z)| [x as f32, z as f32])
        .collect();
    let shaken = samples(s, &outline);
    let (rx, rz) = look::lightwell::bounds(&outline);

    // ---- The grid ---------------------------------------------------------
    let half_w = SHELF_HALF as f32;
    let front_xs: Vec<f32> = rent::FRONT.iter().map(|f| f.0 as f32).collect();
    let xs = lines(-half_w, half_w, [rx[0] - 20.0, rx[1] + 20.0], &front_xs);
    let zs = lines(
        SHELF_EDGE_Z as f32,
        SHELF_END_Z as f32,
        [SHELF_EDGE_Z as f32, rz[1] + 25.0],
        &[],
    );
    let (nx, nz) = (xs.len(), zs.len());
    let mut grid: Vec<Vert> = Vec::with_capacity(nx * nz);
    for &zj in &zs {
        for &x in &xs {
            let mut at = [x, zj.max(front(s, x))];
            let mut cut = false;
            let (in_box, mut depth) = if at[0] > rx[0] - 1.0
                && at[0] < rx[1] + 1.0
                && at[1] > rz[0] - 1.0
                && at[1] < rz[1] + 1.0
            {
                let d = depth_in(&outline, at[0], at[1]);
                (d > 0.0, d)
            } else {
                (false, f32::MIN)
            };
            if in_box {
                // Onto the nearest point of the outline.
                let mut best = (f32::MAX, at);
                for q in &shaken {
                    let d = (q[0] - at[0]).hypot(q[1] - at[1]);
                    if d < best.0 {
                        best = (d, *q);
                    }
                }
                at = best.1;
                cut = true;
                depth = 0.0;
            }
            // How far it is from the rent's edge (the outline's, on the
            // ground) and from the lid's near rim.
            let to_rent = if depth == f32::MIN {
                // Far from the box of the rent: the box's own distance is
                // a good enough underestimate there.
                let dx = (rx[0] - at[0]).max(at[0] - rx[1]).max(0.0);
                let dz = (rz[0] - at[1]).max(at[1] - rz[1]).max(0.0);
                dx.hypot(dz)
            } else if cut {
                0.0
            } else {
                -depth
            };
            let to_front = (at[1] - front(s, at[0])).max(0.0);
            grid.push(Vert {
                at,
                cut,
                edge: to_rent.min(to_front),
            });
        }
    }
    let vert = |i: usize, j: usize| grid[j * nx + i];
    // A cell is drawn unless it is wholly over the rent or has no area (the
    // grid's rows below the near rim are all pressed onto it).
    let drawn = |i: usize, j: usize| -> bool {
        let q = [
            vert(i, j),
            vert(i + 1, j),
            vert(i + 1, j + 1),
            vert(i, j + 1),
        ];
        if q.iter().all(|v| v.cut) {
            return false;
        }
        let mut area = 0.0;
        for k in 0..4 {
            let (a, b) = (q[k].at, q[(k + 1) % 4].at);
            area += a[0] * b[1] - b[0] * a[1];
        }
        area.abs() > 0.02
    };
    let mut is_drawn = vec![false; (nx - 1) * (nz - 1)];
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            is_drawn[j * (nx - 1) + i] = drawn(i, j);
        }
    }
    let cell = |i: isize, j: isize| -> Option<bool> {
        if i < 0 || j < 0 || i >= nx as isize - 1 || j >= nz as isize - 1 {
            None
        } else {
            Some(is_drawn[j as usize * (nx - 1) + i as usize])
        }
    };

    // ---- The edge: every side of a drawn cell with none beyond ------------
    let mut sides: Vec<Side> = Vec::new();
    let mut vnormal: Vec<P2> = vec![[0.0, 0.0]; nx * nz];
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            if !is_drawn[j * (nx - 1) + i] {
                continue;
            }
            let (ii, jj) = (i as isize, j as isize);
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let mid = q.iter().fold([0.0, 0.0], |m, &(a, b)| {
                let at = vert(a, b).at;
                [m[0] + at[0] * 0.25, m[1] + at[1] * 0.25]
            });
            // (neighbour, the side's two corners). Beyond the grid's ends is
            // the lid's own far edge, which is not drawn; beyond its first
            // row is the near rim.
            let nbrs = [
                (cell(ii, jj - 1).unwrap_or(false), q[0], q[1]),
                (cell(ii + 1, jj).unwrap_or(true), q[1], q[2]),
                (cell(ii, jj + 1).unwrap_or(true), q[2], q[3]),
                (cell(ii - 1, jj).unwrap_or(true), q[3], q[0]),
            ];
            for (beyond, a, b) in nbrs {
                if beyond {
                    continue;
                }
                let (va, vb) = (vert(a.0, a.1), vert(b.0, b.1));
                let d = [vb.at[0] - va.at[0], vb.at[1] - va.at[1]];
                if d[0].hypot(d[1]) < 0.05 {
                    continue;
                }
                let mut n = unit([-d[1], d[0]]);
                let m = [(va.at[0] + vb.at[0]) * 0.5, (va.at[1] + vb.at[1]) * 0.5];
                if n[0] * (m[0] - mid[0]) + n[1] * (m[1] - mid[1]) < 0.0 {
                    n = [-n[0], -n[1]];
                }
                for (vi, vj) in [a, b] {
                    let k = vj * nx + vi;
                    vnormal[k] = [vnormal[k][0] + n[0], vnormal[k][1] + n[1]];
                }
                sides.push(Side {
                    a: a.1 * nx + a.0,
                    b: b.1 * nx + b.0,
                    out: n,
                    rent: va.cut && vb.cut,
                });
            }
        }
    }
    for n in &mut vnormal {
        *n = unit(*n);
    }

    // ---- Heights ------------------------------------------------------------
    // Where the top is solid: the ground is drawn there and nowhere else.
    let ground = summit::Top::new();
    // The underside's relief: flat along the edge, up to nine metres of rock
    // standing proud of the ceiling further in.
    let lift = |x: f32, z: f32, edge: f32| {
        let n = 0.6 * vnoise(s, x / 70.0, z / 70.0, 11) + 0.4 * vnoise(s, x / 22.0, z / 22.0, 12);
        smooth(edge / 16.0) * 9.0 * ((n - 0.3).max(0.0) / 0.7)
    };
    let under = |k: usize| {
        let v = grid[k];
        -h + lift(v.at[0], v.at[1], v.edge)
    };
    let top_y = |x: f32, z: f32| h - 3.0 * vnoise(s, x / 9.0, z / 9.0, 31);
    let turf_lip = p.rent_turf();
    let horizon = look::skies::of(ArenaId::UNDERFALL).resolved().horizon;
    let eye = Vec3::from(look::lightwell::EYE);

    // ---- The underside ------------------------------------------------------
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            if !is_drawn[j * (nx - 1) + i] {
                continue;
            }
            let ks = [
                j * nx + i,
                j * nx + i + 1,
                (j + 1) * nx + i + 1,
                (j + 1) * nx + i,
            ];
            let quad = ks.map(|k| {
                let a = grid[k].at;
                local(a[0], under(k), a[1])
            });
            let mid = (quad[0] + quad[2]) * 0.5;
            let edge = ks.iter().map(|&k| grid[k].edge).sum::<f32>() * 0.25;
            let col = vary(
                p.rent_bounce(1.0 - (edge / 220.0).clamp(0.0, 1.0)),
                // Stains in patches tens of metres across, a little broken
                // up by cell: not a chessboard.
                0.7 * vnoise(s, (o.x + mid.x) / 38.0, (o.z + mid.z) / 38.0, 16)
                    + 0.3 * hash01(s, (i * 131 + j) as u32, 13),
                0.22,
            );
            // Far parts of it take the horizon's colour, dimmed: what is lit
            // from below is not lit by the sky.
            let far = look::lightwell::haze((o + mid - eye).length());
            let col = p.hazed(col, horizon.map(|v| v * look::growth::UNDERSIDE_HAZE), far);
            // Lit from below by the meadow: it takes the light a top does.
            // Cut back from the great fall's hole, as the roof's slabs are.
            let at = ks.map(|k| grid[k].at);
            let up = Vec3::new(0.0, 1.0, 0.0);
            let Some(cells) = super::fallwall::cut_back(at) else {
                kit.poly_lit(&quad, -Vec3::Y, up, ceil1(col));
                continue;
            };
            for cell in cells {
                let part = cell.map(|[u, v]| {
                    let [x, z] = super::fallwall::between(at, u, v);
                    let y = quad[0].y + (quad[1].y - quad[0].y) * u;
                    let far = quad[3].y + (quad[2].y - quad[3].y) * u;
                    local(x, y + (far - y) * v, z)
                });
                kit.poly_lit(&part, -Vec3::Y, up, ceil1(col));
            }
        }
    }
    let under_end = kit.len();
    // ---- The torn face ------------------------------------------------------
    let fr = face_bands(s, (SHELF_TOP - SHELF_UNDER) as f32);
    let last = fr.len() - 1;
    // Some beds stand out from the face and some are cut back: hard and soft
    // rock, which is what makes a face of layers read as layers.
    let hard: Vec<f32> = (0..=last).map(|j| hash01(s, j as u32, 96) - 0.5).collect();
    let ring = |k: usize| -> Vec<Vec3> {
        let v = grid[k];
        let n = vnormal[k];
        let (x, z) = (v.at[0], v.at[1]);
        // A hair under the ground, which is drawn flat over it.
        let top = top_y(x, z).min(h - 0.06);
        let bottom = under(k);
        let drop = top - bottom;
        let across = x + 0.57 * z;
        (0..=last)
            .map(|j| {
                let wob = if j > 0 && j < last {
                    0.6 * (vnoise(s, across / 21.0, j as f32 * 1.9, 33) - 0.5)
                } else {
                    0.0
                };
                let y = top - (fr[j] * drop + wob).clamp(0.0, drop);
                // Out from the underside's edge: the whole lean at the top,
                // none at the bottom, beds standing out or cut back between.
                let rough = if j > 0 && j < last {
                    0.6 * (vnoise(s, across / 7.0, y / 9.0, 32) - 0.5)
                        + 0.12 * hard[j] * (0.6 + 0.8 * vnoise(s, across / 40.0, j as f32, 97))
                } else {
                    0.0
                };
                let lip = if j == 0 { LIP } else { 0.0 };
                let mut r = LEAN * (1.0 - fr[j] * fr[j].sqrt()) + rough + lip;
                // **Nothing near the top stands out over air**: by a hole it
                // is drawn back under the solid ground, and leans out again
                // only further down.
                let free = smooth((h - y - 2.0) / 10.0);
                if free < 1.0 {
                    let mut held = r;
                    while held > -8.0 && !ground.solid(x + n[0] * held, z + n[1] * held) {
                        held -= 0.25;
                    }
                    r = held + (r - held) * free;
                }
                local(x + n[0] * r, y, z + n[1] * r)
            })
            .collect()
    };
    for (e, side) in sides.iter().enumerate() {
        // By the great fall's hole the face is that hole's own wall.
        let by_the_fall = |k: usize| {
            let at = grid[k].at;
            at[1] > 490.0 && super::fallwall::nearest(at[0], at[1]).1 < super::fallwall::REACH
        };
        if side.rent && by_the_fall(side.a) && by_the_fall(side.b) {
            continue;
        }
        let (a, b) = (ring(side.a), ring(side.b));
        let out = Vec3::new(side.out[0], -0.35, side.out[1]);
        let um = grid[side.a].at[0] + 0.57 * grid[side.a].at[1];
        for j in 0..last {
            let quad = [a[j], b[j], b[j + 1], a[j + 1]];
            let k = hash01(s, (e * 13 + j) as u32, 8);
            // Strata run along the cliff: one tone for a long way, and bands
            // that differ from each other, rather than a tile each.
            let band = vnoise(s, um / 26.0, j as f32 * 3.7, 90);
            let col = match j {
                0 => vary(turf_lip, k, look::growth::SPREAD_TURF),
                1 => vary(p.rent_strata(0.0), band, look::growth::SPREAD_SOIL),
                _ => {
                    let depth = (fr[j] + fr[j + 1]) * 0.5;
                    let tone = 0.75 * hash01(s, j as u32, 98) + 0.25 * band;
                    let rock = look::growth::stratum(p.rent_strata(depth), tone);
                    vary(rock, k, look::growth::SPREAD_STRATA)
                }
            };
            kit.poly(&quad, out, ceil1(col));
        }
    }

    // ---- What grows -----------------------------------------------------------
    // **A canopy, not a row of trees**: hundreds of small trees, 10 to 20 m,
    // along the rim and back over the top, so that from the Lip -- a hundred
    // metres under them -- each is a speck and the lid is the size it is.
    // The roots are hair, many of them, and a few long vines and ropes of
    // water fall well below the ceiling. All of it along the rent's edge;
    // the torn line decides where it stands.
    let bark = p.rent_bark();
    let green = p.rim_leaf(false);
    // A far stand of the same pines, with the air over it.
    let far_leaf = |up: f32, k: f32| {
        p.hazed(
            look::summit::needle(p, up, k),
            look::skies::of(ArenaId::UNDERFALL).resolved().horizon,
            0.3,
        )
    };
    let root = look::growth::root(p.soil());
    let vine = p.vine();
    let drip = p.drip();
    // Land, and not the rent (a point in the rent is air).
    let on_lid = |x: f32, z: f32| depth_in(&outline, x, z) < -1.0;
    // Where the water leaves, nothing grows.
    let in_notch = |x: f32, z: f32| {
        rent::FALLS.iter().any(|f| {
            x > f.x[0] as f32 - 10.0 && x < f.x[1] as f32 + 10.0 && z > f.tip as f32 - 26.0
        })
    };
    let mut d = 0u32;
    for side in sides.iter().filter(|s| s.rent) {
        let (pa, pb) = (grid[side.a].at, grid[side.b].at);
        let len = (pb[0] - pa[0]).hypot(pb[1] - pa[1]);
        let out = side.out;
        let mut u = 0.0;
        while u < len {
            let f = u / len;
            let (x, z) = (pa[0] + (pb[0] - pa[0]) * f, pa[1] + (pb[1] - pa[1]) * f);
            let k = |salt: u32| hash01(s, d, 100 + salt);
            let gap = 1.8 + 2.4 * k(0);
            let toward = Vec3::new(out[0], 0.0, out[1]);
            // The top's lip, and `w` metres back into the land from it.
            let rim = LEAN + LIP;
            let back = |w: f32| (x - out[0] * (w - rim), z - out[1] * (w - rim));
            let at = |w: f32, y: f32| {
                let (bx, bz) = back(w);
                local(bx, y, bz)
            };
            if !in_notch(x, z) {
                // Clumps: the canopy is taller in places, and has gaps.
                let clump = 0.7 + 0.6 * vnoise(s, x / 28.0, z / 28.0, 120);
                let sapling =
                    |kit: &mut Kit, above: &mut Kit, w: f32, du: f32, salt: u32, lean_k: f32| {
                        let j = |n: u32| hash01(s ^ salt, d, 130 + n);
                        let (bx, bz) = back(w);
                        let (tx, tz) = (bx + du, bz);
                        // By the walk the rim's trees are stood next to: smaller,
                        // fewer, made to be looked at, and clear of the view.
                        if summit::by_a_walk(tx, tz) {
                            if let Some(tall) = summit::near_tree(&ground, tx, tz, j(0)) {
                                summit::pine(
                                    above,
                                    local(tx, h, tz),
                                    tall,
                                    toward * tall * lean_k * j(5),
                                    s ^ salt ^ d.wrapping_mul(97),
                                    p,
                                );
                            }
                            return;
                        }
                        if j(0) < 0.14
                            || !on_lid(tx, tz)
                            || !ground.solid(tx, tz)
                            || summit::shelf_stands(tx, tz, 5.0)
                        {
                            return;
                        }
                        let height = (10.0 + 10.0 * j(1)) * clump;
                        sapling_tree(
                            kit,
                            local(bx + du, h - 1.0, bz),
                            height,
                            true,
                            toward * height * lean_k * j(5),
                            s ^ salt ^ d.wrapping_mul(97),
                            bark,
                            far_leaf(j(3), j(4)),
                        );
                    };
                // The rim itself, leaning out over the rent.
                sapling(growth, above, 0.5 + 4.0 * k(1), 0.0, 1, 0.3);
                // And the ranks behind, thinner as they go back.
                for r in 0..3u32 {
                    if k(2 + r) < 0.75 - 0.15 * r as f32 {
                        sapling(
                            growth,
                            above,
                            5.0 + (6.0 + 9.0 * k(8 + r)) * (r as f32 + 1.0),
                            3.0 * (k(5 + r) - 0.5),
                            2 + r,
                            0.05,
                        );
                    }
                }
                // Scrub on the lip, and leaves over it, away from the walk.
                let rad = 0.8 + 1.2 * k(9);
                let (bx, bz) = back(0.6);
                if !summit::by_a_walk(bx, bz)
                    && ground.solid(bx, bz)
                    && !summit::shelf_stands(bx, bz, 3.0)
                {
                    crown_lo(
                        growth,
                        at(0.6, h + rad * 0.3),
                        Vec3::new(rad * 1.5, rad, rad * 1.5),
                        s ^ d,
                        far_leaf(0.7, k(10)),
                    );
                }
                // A long vine over the lip, hanging past the face and the ceiling.
                if k(14 + 20) < 0.035 {
                    let l = 55.0 + 60.0 * k(35);
                    hair(
                        growth,
                        at(-2.4, h - 3.0),
                        l,
                        0.3,
                        vary(vine, k(36), 0.2),
                        s ^ d ^ 13,
                    );
                }
            }
            // Roots out of the ceiling by the edge: hair, a few to a slot,
            // and now and then a branching one -- only where there is a
            // ceiling.
            let ceiling = |w: f32| {
                let (cx, cz) = (x - out[0] * w, z - out[1] * w);
                on_lid(cx, cz).then(|| {
                    let e = (-depth_in(&outline, cx, cz)).max(0.0);
                    (cx, cz, -h + lift(cx, cz, e) + 0.5)
                })
            };
            let strands = (4.0 * k(17)) as u32;
            for r in 0..strands {
                let kr = |salt: u32| hash01(s ^ r.wrapping_mul(0x9E37), d, 150 + salt);
                if let Some((cx, cz, y)) = ceiling(0.5 + 30.0 * kr(0) * kr(0)) {
                    let l = 5.0 + 30.0 * kr(1) * kr(1);
                    hair(
                        growth,
                        local(cx + 2.0 * kr(2), y, cz),
                        l,
                        0.1 + 0.2 * kr(3),
                        look::growth::rootlet(root, kr(4)),
                        s ^ d ^ r.wrapping_mul(17),
                    );
                }
            }
            if k(18) < 0.12 {
                if let Some((cx, cz, y)) = ceiling(1.0 + 16.0 * k(19) * k(19)) {
                    root_mass(
                        growth,
                        local(cx, y, cz),
                        14.0 + 30.0 * k(20),
                        0.35 + 0.5 * k(21),
                        vary(root, k(22), look::growth::SPREAD_BARK),
                        s ^ d.wrapping_mul(131),
                    );
                }
            }
            // A rope of water let down out of the ceiling, falling a long way
            // clear of everything: the thing that says how far down it is.
            if k(23) < 0.007 && x.abs() > 40.0 {
                if let Some((cx, cz, y)) = ceiling(3.0 + 30.0 * k(24)) {
                    let l = 70.0 + 70.0 * k(25);
                    hair(
                        growth,
                        local(cx, y, cz),
                        l,
                        0.35 + 0.25 * k(26),
                        vary(drip, k(27), 0.1),
                        s ^ d ^ 29,
                    );
                }
            }
            // A lump of turf let down by the edge, grass at its root.
            if k(28) < 0.08 {
                if let Some((cx, cz, y)) = ceiling(2.0 + 14.0 * k(29)) {
                    turf_lump(
                        growth,
                        local(cx, y + 1.5, cz),
                        1.5 + 2.0 * k(30),
                        5.0 + 9.0 * k(31),
                        (root, green),
                        s ^ d.wrapping_mul(71),
                    );
                }
            }
            u += gap;
            d += 1;
        }
    }

    // The air between the first look and what it sees of the lid: its face
    // and what hangs under it. What stands on top is seen from the top, and
    // takes only the scene's own fog.
    let horizon = look::tint::linear(horizon);
    growth.lift_normals(0, 0.4);
    above.lift_normals(0, 0.4);
    for (k, from, take) in [
        (&mut *kit, under_end, 1.0),
        (&mut *growth, 0, look::growth::GROWTH_HAZE),
    ] {
        k.recolour(from, |at, _, c| {
            if at.y > h - 2.0 {
                return c;
            }
            let d = (o + at - eye).length();
            let a = look::lightwell::haze(d) * take;
            let mix = |v: f32, h: f32| v + (h - v) * a;
            [
                mix(c[0], horizon[0]),
                mix(c[1], horizon[1]),
                mix(c[2], horizon[2]),
                c[3],
            ]
        });
    }
    summit::ground(above, kit, &ground, o, p);
    summit::scatter(above, &ground, o, p);
    summit::backing(kit, &ground, o, p);
    super::fallwall::wall(kit, p, o);
}
