//! **The bowl's land, asked what it is** at each point of its meshes: the
//! trail and the river from `sim::underfall::bowl`'s own tables, the steepness
//! and the walls' feet from the land. `look::bowl` says what colour that is.

use bevy::prelude::*;
use sim::atlas::Atlas;

use crate::country::Country;
use sim::underfall::bowl;

/// The nearest a point comes to a line of `(x, z, half)` points, centimetres
/// on the map: how far outside its edge (negative inside), metres.
pub(crate) fn outside(at: Vec2, line: impl Iterator<Item = (i32, i32, i32)>) -> f32 {
    let mut best = f32::MAX;
    let mut last: Option<(Vec2, f32)> = None;
    for (x, z, half) in line {
        let p = (Vec2::new(x as f32, z as f32) / 100.0, half as f32 / 100.0);
        if let Some((a, ha)) = last {
            let along = p.0 - a;
            let t = ((at - a).dot(along) / along.length_squared().max(1e-3)).clamp(0.0, 1.0);
            let half = ha + (p.1 - ha) * t;
            best = best.min(at.distance(a + along * t) - half);
        }
        last = Some(p);
    }
    best
}

/// How far a map point is outside the river's edge, metres.
fn bank(at: Vec2) -> f32 {
    crate::river::tables()
        .0
        .into_iter()
        .map(|(w, _)| outside(at, w.iter().map(|&(x, z, _, half)| (x, z, half))))
        .fold(f32::MAX, f32::min)
}

/// The tables say where the river runs; the land says where its water
/// stops, which on a low bank is further out. Near the river, ask it.
pub(crate) fn shore(land: Option<&sim::valley::land::Land>, at: Vec2, table: f32) -> f32 {
    let Some(land) = land.filter(|_| table < 25.0) else {
        return table;
    };
    let wet = |r: f32| {
        [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .into_iter()
            .any(|(dx, dz)| {
                let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
                land.sample(fx(at.x + dx), fx(at.y + dz)).water.is_some()
            })
    };
    if wet(1.5) {
        table.min(0.4)
    } else if wet(3.5) {
        table.min(2.2)
    } else {
        table
    }
}

/// Smooth value noise, about 0..1, cells `scale` metres across, keyed to the
/// map so tiles agree.
pub(crate) fn noise(x: f32, z: f32, scale: f32, salt: u32) -> f32 {
    crate::land::patches(x, z, scale, salt)
}

/// **The patch a map point lies in**, a shade to a patch: the nearest of a
/// jittered grid of sites, and that site's own number. The grid is one metre
/// and a half in some places and four in others, so the patches are not of a
/// size.
pub(crate) fn patch(x: f32, z: f32) -> (Vec2, f32) {
    let wide = if noise(x, z, 19.0, 87) > 0.5 {
        3.6
    } else {
        1.6
    };
    let (i, j) = ((x / wide).floor() as i32, (z / wide).floor() as i32);
    let mut best = (f32::MAX, Vec2::ZERO, 0.0);
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (a, b) = ((i + dx) as u32, (j + dz) as u32);
            let h = |salt| crate::shapes::hash01(a, b, salt);
            let site = Vec2::new((i + dx) as f32 + h(81), (j + dz) as f32 + h(82)) * wide;
            let d = site.distance_squared(Vec2::new(x, z));
            if d < best.0 {
                best = (d, site, h(83));
            }
        }
    }
    (best.1, best.2)
}

/// The stones worn into the trail: one to a cell of a metre and more, where
/// there is one at all. How far into it a point is.
pub(crate) fn stone(x: f32, z: f32) -> f32 {
    const CELL: f32 = 1.3;
    let (i, j) = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
    let h = |salt| crate::shapes::hash01(i as u32, j as u32, salt);
    if h(91) > 0.3 {
        return 0.0;
    }
    let size = 0.16 + 0.2 * h(92);
    let mid = Vec2::new(i as f32 + 0.3 + 0.4 * h(93), j as f32 + 0.3 + 0.4 * h(94)) * CELL;
    (1.0 - Vec2::new(x, z).distance(mid) / size).max(0.0)
}

/// What is slow to ask of the land, asked at a few points and read between
/// them.
#[derive(Clone, Copy, Default)]
pub(crate) struct Lie {
    pub(crate) bank: f32,
    pub(crate) ford: f32,
    pub(crate) under: f32,
    pub(crate) wet: f32,
}

fn fx(v: f32) -> sim::Fx {
    sim::Fx::from_raw((v * 65536.0) as i32)
}

impl Lie {
    /// Metres outside the river's edge.
    pub(crate) fn bank(&self) -> f32 {
        self.bank
    }

    /// Is it under water?
    pub(crate) fn wet(&self) -> bool {
        self.wet > 0.5
    }

    /// Between four corners, `u` along x and `v` along z.
    pub(crate) fn between(a: Lie, b: Lie, c: Lie, d: Lie, u: f32, v: f32) -> Lie {
        let m = |f: fn(&Lie) -> f32| {
            let top = f(&a) + (f(&b) - f(&a)) * u;
            let bottom = f(&c) + (f(&d) - f(&c)) * u;
            top + (bottom - top) * v
        };
        Lie {
            bank: m(|l| l.bank),
            ford: m(|l| l.ford),
            under: m(|l| l.under),
            wet: m(|l| l.wet),
        }
    }
}

/// A wall's foot: how far the ground stands over a point a few strides off.
pub(crate) fn foot(height: &dyn Fn(f32, f32) -> f32, x: f32, z: f32) -> f32 {
    const OFF: f32 = 10.0;
    let up = height(x, z);
    [(OFF, 0.0), (-OFF, 0.0), (0.0, OFF), (0.0, -OFF)]
        .into_iter()
        .map(|(dx, dz)| height(x + dx, z + dz) - up)
        .fold(0.0, f32::max)
}

pub(crate) fn lie(atlas: &Atlas, x: f32, z: f32) -> Lie {
    let at = Vec2::new(x, z);
    let height = |x: f32, z: f32| crate::storey::upper_height(atlas, x, z);
    let wet = atlas
        .upper
        .as_ref()
        .is_some_and(|u| u.land.sample(fx(x), fx(z)).water.is_some());
    let under = foot(&height, x, z);
    let ford = crate::river::tables()
        .1
        .into_iter()
        .map(|(w, _)| outside(at, w.iter().map(|&(x, z, ..)| (x, z, 0))))
        .fold(f32::MAX, f32::min);
    Lie {
        bank: shore(atlas.upper.as_ref().map(|u| &u.land), at, bank(at)),
        ford,
        under,
        wet: wet as i32 as f32,
    }
}

/// 0 to 1: how far inside a stretch of the map, fading over `EASE` metres.
fn within(x: f32, z: f32, xs: [f32; 2], zs: [f32; 2]) -> f32 {
    const EASE: f32 = 50.0;
    let side = |v: f32, r: [f32; 2]| ((v - r[0]).min(r[1] - v) / EASE + 0.5).clamp(0.0, 1.0);
    side(x, xs) * side(z, zs)
}

/// **The plain's barest stretches**, 0 to 1: the north from the new hole and
/// the flat west half, given more colour, taller grass and more flowers than
/// the rest.
pub(crate) fn bare(x: f32, z: f32) -> f32 {
    within(x, z, [-130.0, 80.0], [110.0, 330.0]).max(within(x, z, [-330.0, -60.0], [100.0, 480.0]))
}

/// **The walls cut further**, 0 to 1: ravines and spurs round the whole ring,
/// and most on the west, which was the evenest of it.
fn ravine(x: f32, z: f32) -> f32 {
    let most = 0.55 + 0.45 * within(x, z, [-600.0, -190.0], [60.0, 560.0]);
    ((noise(x, z, 27.0, 143) - 0.56) * 6.0).clamp(0.0, 1.0) * most
}

/// The kind of ground at a map point, `slope` of the face there.
pub(crate) fn kind(x: f32, z: f32, slope: f32, lie: Lie) -> look::bowl::Kind {
    let two = |salt: u32| {
        [
            (noise(x, z, 2.1, salt) - 0.5) * 2.2,
            (noise(x, z, 0.6, salt + 1) - 0.5) * 0.9,
        ]
    };
    let (wobble, other) = (two(101), two(103));
    // Where the broad patches are asked from, a few metres off and ragged.
    let (wx, wz) = (
        x + 2.0 * wobble[0] + wobble[1],
        z + 2.0 * other[0] + other[1],
    );
    let trail = outside(Vec2::new(x, z), bowl::TRAIL.iter().map(|&(x, z)| (x, z, 0)));
    let kind = look::bowl::kind(&look::bowl::Point {
        slope,
        hole: crate::bowl_holes::edge_off(x, z),
        trail,
        bank: lie.bank,
        wet: lie.wet > 0.5,
        ford: lie.ford,
        under: lie.under,
        wobble,
        broad: noise(wx, wz, 37.0, 61),
        mid: noise(wx, wz, 9.0, 67),
        fine: noise(wx, wz, 5.0, 69),
        tuft: noise(x, z, 0.7, 107),
        stone: if trail < 4.0 { stone(x, z) } else { 0.0 },
    });
    // Drifts of other greens and of straw through the bare stretches.
    if kind != look::bowl::Kind::Meadow || bare(x, z) < 0.3 + 0.4 * noise(x, z, 6.0, 137) {
        return kind;
    }
    if noise(wx, wz, 17.0, 131) > 0.60 {
        look::bowl::Kind::Clover
    } else if noise(wx, wz, 26.0, 133) > 0.63 {
        look::bowl::Kind::Straw
    } else if noise(wx, wz, 12.0, 135) > 0.66 {
        look::bowl::Kind::Lush
    } else {
        kind
    }
}

/// How deep in a gully of the walls a map point is.
fn gully(x: f32, z: f32) -> f32 {
    look::bowl::gully(noise(x, z, 75.0, 111))
}

/// Is a mesh this fine near enough the eye for the walls' facets and
/// cracks?
fn close(grain: f32) -> bool {
    grain <= 2.0
}

/// **Noise in flat facets**: a random height at each corner of a lattice of
/// tetrahedra and straight between them, so what it makes is planes meeting
/// in creases. `-0.5..0.5`, and the number of the corner nearest in weight.
fn facets(at: Vec3, salt: u32) -> (f32, f32) {
    let cell = at.floor();
    let f = at - cell;
    let value = |c: Vec3| {
        crate::shapes::hash01(
            (c.x as i32 as u32).wrapping_add((c.y as i32 as u32).wrapping_mul(7919)),
            c.z as i32 as u32,
            salt,
        )
    };
    // The tetrahedron the point is in: step along the axes from the largest
    // part to the smallest.
    let mut axes = [(f.x, Vec3::X), (f.y, Vec3::Y), (f.z, Vec3::Z)];
    axes.sort_by(|a, b| b.0.total_cmp(&a.0));
    let corners = [
        cell,
        cell + axes[0].1,
        cell + axes[0].1 + axes[1].1,
        cell + Vec3::ONE,
    ];
    let weights = [
        1.0 - axes[0].0,
        axes[0].0 - axes[1].0,
        axes[1].0 - axes[2].0,
        axes[2].0,
    ];
    let mut height = 0.0;
    let mut most = 0;
    for i in 0..4 {
        height += weights[i] * value(corners[i]);
        if weights[i] > weights[most] {
            most = i;
        }
    }
    (height - 0.5, value(corners[most] + Vec3::splat(31.0)))
}

/// The broken rock of a wall at a point: its facets, 6 to 20 m across and of
/// no even spacing, and the facet's number.
fn crag(x: f32, up: f32, z: f32) -> (f32, f32) {
    // Bent out of the lattice's lines by slow noise.
    let bend = Vec3::new(
        noise(x, z, 29.0, 191) - 0.5,
        noise(x + up, z - up, 23.0, 193) - 0.5,
        noise(x, z, 31.0, 195) - 0.5,
    ) * 16.0;
    let p = Vec3::new(x, up * 1.2, z) + bend;
    let (big, id) = facets(p / 19.0, 197);
    let (small, fine) = facets(Vec3::new(p.z, p.x, p.y) / 9.5, 199);
    (0.75 * big + 0.2 * small, 0.75 * id + 0.25 * fine)
}

/// Is one of the deep cracks here? Few, and running up the wall.
fn crack(x: f32, z: f32) -> bool {
    (noise(x, z, 26.0, 201) - 0.5).abs() < 0.018 && noise(x, z, 61.0, 203) > 0.45
}

/// The buttresses' noise at a point: they lean, so it is asked a way off
/// that grows with the height.
fn buttress(x: f32, up: f32, z: f32) -> f32 {
    noise(x + 0.4 * up, z - 0.25 * up, 43.0, 113)
}

/// How far, and which way on the map, the wall at a point is stood out from
/// the land, `up` metres over the datum, the land's normal there `n`.
pub fn stand(x: f32, up: f32, z: f32, n: Vec3, grain: f32) -> Vec2 {
    let out = Vec2::new(n.x, n.z);
    let slope = out.length() / n.y.abs().max(1e-3);
    // **In full only on what is near a cliff**: stood metres out from a
    // slope of fifty degrees, the beds were thin sheets in the air with black
    // under them.
    let wall = ((slope - look::bowl::ROCK_AT) / (CLIFF - look::bowl::ROCK_AT)).clamp(0.0, 1.0);
    let wall = wall * wall.sqrt();
    if wall <= 0.0 {
        return Vec2::ZERO;
    }
    let level = look::bowl::level(up, x, z);
    let near = close(grain);
    let far = wall
        * look::bowl::proud(
            up,
            look::bowl::great(level).0,
            buttress(x, up, z) + (noise(x, z, 46.0, 141) - 0.5) * 1.2,
            gully(x, z).max(ravine(x, z)),
            if near { crag(x, up, z).0 } else { 0.0 },
            near && crack(x, z),
        );
    out.normalize_or_zero() * far
}

/// The slope (rise over run) from which a wall's beds stand out in full.
const CLIFF: f32 = 2.4;

/// The slope (rise over run) from which a skirt is the wall's own rock and
/// never turf.
const HELD: f32 = 0.25;

/// How far apart [`seam`]'s own points are: the coarsest a tile is drawn.
const SEAM: f32 = 8.0;

/// **How far a vertex on the line between two meshes is stood out**: a
/// straight run between points [`SEAM`] apart, asked of the land itself and
/// not of either mesh.
fn seam(country: Country, atlas: &Atlas, x: f32, z: f32) -> Vec2 {
    let h = |x: f32, z: f32| country.height(atlas, x, z);
    let at = |x: f32, z: f32| {
        let d = SEAM * 0.5;
        let n = Vec3::new(
            h(x - d, z) - h(x + d, z),
            2.0 * d,
            h(x, z - d) - h(x, z + d),
        )
        .normalize_or(Vec3::Y);
        stand(x, h(x, z) - country.floor(), z, n, SEAM) * country.relief()
    };
    // The line is one of the tiles', so the other way is the one along it.
    let tile = sim::atlas::TILE_M as f32;
    let off = |v: f32| (v - (v / tile).round() * tile).abs();
    let along_z = off(x) < off(z);
    let t = if along_z { z } else { x } / SEAM;
    let (a, part) = (t.floor() * SEAM, t - t.floor());
    if along_z {
        at(x, a).lerp(at(x, a + SEAM), part)
    } else {
        at(a, z).lerp(at(a + SEAM, z), part)
    }
}

/// **Facet a tile of a country's ground**: every face its own vertices, one
/// colour and a flat normal. A face with an edge of the ground's kinds across
/// it, or on the trail, is cut into small ones first, lying in it. `x0`, `z0`
/// are the mesh's corner on the map, `grain` the metres between its vertices.
pub fn facet(
    country: Country,
    atlas: &Atlas,
    mesh: &mut Mesh,
    x0: f32,
    z0: f32,
    grain: f32,
    cells: usize,
) {
    // The land as it lies, before the walls are stood out from it: what kind
    // of ground a face is, is asked of this.
    let (Some(lies_at), Some(leans)) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .map(<[_]>::to_vec),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3())
            .map(<[_]>::to_vec),
    ) else {
        return;
    };
    // **The walls' beds, stood out** (`look::bowl::proud`): a function of
    // where a vertex is. A tile drawn coarser beside this one has other
    // vertices on the line between them, so **an edge is stood out by
    // [`seam`]**, which every fineness reads the same: with its own crags
    // each side stood its edge metres apart, and the crack showed as a black
    // hole with a flap of skirt beside it. A skirt's vertex goes where the
    // one it hangs from does.
    let top = (cells + 1) * (cells + 1);
    let stood: Vec<[f32; 3]> = lies_at
        .iter()
        .zip(&leans)
        .enumerate()
        .map(|(i, (p, n))| {
            let up = if i < top {
                p[1]
            } else {
                p[1] + crate::land::SKIRT
            } - country.floor();
            let (x, z) = (x0 + p[0], z0 + p[2]);
            let size = grain * cells as f32;
            let on = |v: f32| v < 0.01 || v > size - 0.01;
            if on(p[0]) || on(p[2]) {
                let out = seam(country, atlas, x, z);
                return [p[0] + out.x, p[1], p[2] + out.y];
            }
            let out = stand(x, up, z, Vec3::from(*n), grain) * country.relief();
            // And slid along the wall by its own amount, so the mesh's
            // rows do not show as rows.
            let along = Vec2::new(-n[2], n[0]).normalize_or_zero();
            let own = crate::shapes::hash01(
                (x * 4.0).round() as i32 as u32,
                (z * 4.0).round() as i32 as u32,
                205,
            );
            let wall = out != Vec2::ZERO;
            let slid = along
                * if wall {
                    (own - 0.5) * 0.35 * grain.min(3.0)
                } else {
                    0.0
                };
            [p[0] + out.x + slid.x, p[1], p[2] + out.y + slid.y]
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, stood);
    let of: Vec<usize> = match mesh.indices() {
        Some(i) => i.iter().collect(),
        None => return,
    };
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    let (Some(positions), Some(normals)) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3()),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3()),
    ) else {
        return;
    };
    let cut = if grain <= 1.0 {
        4
    } else if grain <= 2.0 {
        5
    } else {
        1
    };
    let sun = country.sun().normalize();
    let mut lies: std::collections::HashMap<(u32, u32), Lie> = Default::default();
    let mut out_p: Vec<[f32; 3]> = Vec::with_capacity(positions.len());
    let mut out_n: Vec<[f32; 3]> = Vec::with_capacity(positions.len());
    let mut out_c: Vec<[f32; 4]> = Vec::with_capacity(positions.len());
    for (k, (p, n)) in positions
        .chunks_exact(3)
        .zip(normals.chunks_exact(3))
        .enumerate()
    {
        let corners = [Vec3::from(p[0]), Vec3::from(p[1]), Vec3::from(p[2])];
        // How the land leans under this face, not how it is stood out.
        let lean: Vec3 = of[3 * k..3 * k + 3]
            .iter()
            .map(|&i| Vec3::from(leans[i]))
            .sum::<Vec3>()
            .normalize_or(Vec3::Y);
        let flat = lean.y.abs();
        // A skirt's faces stand on end: they are what hangs under them.
        let skirt = of[3 * k..3 * k + 3].iter().any(|&i| i >= top);
        let steep = (1.0 - flat * flat).max(0.0).sqrt() / flat;
        let slope = if skirt { 0.0 } else { steep };
        let at = corners.map(|c| {
            *lies
                .entry((c.x.to_bits(), c.z.to_bits()))
                .or_insert_with(|| country.lie(atlas, x0 + c.x, z0 + c.z))
        });
        // A point of the face by its weights on the corners.
        let point = |w: Vec3| corners[0] * w.x + corners[1] * w.y + corners[2] * w.z;
        let lie_at = |w: Vec3| {
            let m = |f: fn(&Lie) -> f32| f(&at[0]) * w.x + f(&at[1]) * w.y + f(&at[2]) * w.z;
            Lie {
                bank: m(|l| l.bank),
                ford: m(|l| l.ford),
                under: m(|l| l.under),
                wet: m(|l| l.wet),
            }
        };
        let kind_at = |w: Vec3| {
            let c = point(w);
            country.kind(atlas, x0 + c.x, z0 + c.z, slope, lie_at(w))
        };
        // The walls' beds are level: a face with one of their lines across
        // it is cut, so the line is straight whatever the mesh does.
        let banded = corners.map(|c| {
            let level = look::bowl::level(c.y - country.floor(), x0 + c.x, z0 + c.z);
            (look::bowl::great(level).1, look::bowl::line(level))
        });
        let n_cut = if skirt {
            1
        } else if slope > look::bowl::ROCK_AT + 0.15 {
            if banded[0] == banded[1] && banded[1] == banded[2] {
                1
            } else {
                4
            }
        } else if cut == 1 {
            1
        } else {
            let mid = point(Vec3::splat(1.0 / 3.0));
            let trail = country.trail_off(x0 + mid.x, z0 + mid.z);
            let h = 0.5;
            let ask = [
                Vec3::X,
                Vec3::Y,
                Vec3::Z,
                Vec3::new(h, h, 0.0),
                Vec3::new(0.0, h, h),
                Vec3::new(h, 0.0, h),
                Vec3::splat(1.0 / 3.0),
            ];
            let first = kind_at(ask[0]);
            let lip = country.edge_off(x0 + mid.x, z0 + mid.z).abs() < grain * 1.5;
            if trail < 4.5 || lip || ask[1..].iter().any(|&w| kind_at(w) != first) {
                cut
            } else {
                1
            }
        };
        let step = 1.0 / n_cut as f32;
        let weight = |i: usize, j: usize| {
            let (a, b) = (i as f32 * step, j as f32 * step);
            Vec3::new(1.0 - a - b, a, b)
        };
        let mut sub = 0u32;
        let mut face = |w: [Vec3; 3]| {
            sub += 1;
            let q = w.map(point);
            let centre = (w[0] + w[1] + w[2]) / 3.0;
            let mid = point(centre);
            let (x, z) = (x0 + mid.x, z0 + mid.z);
            // No tile's skirt by a hole, which would hang green down the drop.
            if skirt && country.edge_off(x, z) < 3.0 {
                return;
            }
            let own =
                crate::shapes::hash01(k as u32 + sub * 7919, x0 as i32 as u32, z0 as i32 as u32);
            let (site, mine) = patch(x, z);
            let what = if skirt && steep > HELD {
                look::bowl::Kind::Rock
            } else if skirt {
                look::bowl::Kind::Meadow
            } else {
                kind_at(centre)
            };
            let rgb = if what == look::bowl::Kind::Rock {
                let up = mid.y - country.floor();
                let level = look::bowl::level(up, x, z);
                look::bowl::rock(&look::bowl::Face {
                    lies: n[0][1],
                    away: (0.45 - Vec3::from(n[0]).dot(sun)).clamp(0.0, 1.0),
                    level,
                    gully: gully(x, z).max(ravine(x, z)),
                    buttress: buttress(x, up, z),
                    cracked: close(grain) && crack(x, z),
                    facet: close(grain).then(|| crag(x, up, z).1),
                    mid: noise(site.x, site.y, 13.0, 67),
                    own: mine,
                    face: own,
                })
            } else if what == look::bowl::Kind::Torn {
                // One trodden-up earth: its clods are real ones
                // (`bowl_holes`), not the mesh's triangles.
                look::bowl::torn(country.edge_off(x, z))
            } else {
                look::bowl::ground(what, mine, own)
            };
            let soak = country.soak(x, z);
            let rock = what == look::bowl::Kind::Rock;
            let rgb = look::bowl::soaked(rgb, if rock { 0.55 * soak } else { soak });
            let mut c = look::tint::linear(rgb);
            // **What hangs over is painted paler**, the further the more: no
            // sun reaches under it, and in the wall's own paint the under
            // side of a ledge was a black hole.
            if rock {
                let under = ((0.5 - n[0][1]) / 0.7).clamp(0.0, 1.0);
                c = c.map(|v| (v * (1.0 + 1.4 * under)).min(1.0));
            }
            for v in q {
                out_p.push(v.to_array());
                out_n.push(n[0]);
                out_c.push([c[0], c[1], c[2], 1.0]);
            }
        };
        // Over a hole there is no ground: a face by one is cut to the edge of
        // what holds a body (`bowl_holes::on_ground`).
        let mut ground = |w: [Vec3; 3]| {
            let at = |v: Vec3| {
                let p = point(v);
                Vec2::new(x0 + p.x, z0 + p.z)
            };
            let flat = w.map(at);
            let across = (flat[1] - flat[0]).perp_dot(flat[2] - flat[0]);
            match country
                .on_ground(flat)
                .filter(|_| !skirt && across.abs() > 1e-6)
            {
                None => face(w),
                Some(left) => {
                    for t in left {
                        face(t.map(|p| {
                            let u = (p - flat[0]).perp_dot(flat[2] - flat[0]) / across;
                            let v = (flat[1] - flat[0]).perp_dot(p - flat[0]) / across;
                            w[0] * (1.0 - u - v) + w[1] * u + w[2] * v
                        }));
                    }
                }
            }
        };
        for i in 0..n_cut {
            for j in 0..n_cut - i {
                ground([weight(i, j), weight(i + 1, j), weight(i, j + 1)]);
                if j + 1 < n_cut - i {
                    ground([weight(i + 1, j), weight(i + 1, j + 1), weight(i, j + 1)]);
                }
            }
        }
    }
    let n = out_p.len() as u32;
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, out_p);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, out_n);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, out_c);
    // The strokes' own channels are per vertex too, and not the bowl's.
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_1);
    mesh.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
    mesh.insert_indices(bevy::render::mesh::Indices::U32((0..n).collect()));
}

/// A vertex's colour as the walls' grey: `up` its normal's height.
fn stoned(c: [f32; 4], up: f32, moss: f32) -> [f32; 4] {
    // Linear light in, about a third of the way up to read as half.
    let light = (0.3 * c[0] + 0.6 * c[1] + 0.1 * c[2]).max(0.0).sqrt();
    let rgb = look::tint::linear(look::bowl::stone(light, up, moss));
    [rgb[0], rgb[1], rgb[2], c[3]]
}

/// [`stoned`] for a small stone, with no moss on it.
pub(crate) fn grey(n: Vec3, c: [f32; 4]) -> [f32; 4] {
    stoned(c, n.y, 0.0)
}

/// **Paint a standing rock of the bowl over** in the walls' grey, mossed on
/// top, keeping the light and dark its own form gave it.
pub fn greyed(mesh: &mut Mesh) {
    use bevy::render::mesh::VertexAttributeValues;
    let (Some(positions), Some(normals)) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3()),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3()),
    ) else {
        return;
    };
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        return;
    };
    let new: Vec<[f32; 4]> = colours
        .iter()
        .zip(positions.iter().zip(normals))
        .map(|(c, (p, n))| {
            let moss = noise(p[0] + p[1], p[2], 1.9, 121);
            stoned(*c, n[1], moss)
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, new);
}

/// How far a map point is from the middle of the trail, metres.
pub(crate) fn trail_off(x: f32, z: f32) -> f32 {
    outside(Vec2::new(x, z), bowl::TRAIL.iter().map(|&(x, z)| (x, z, 0)))
}
