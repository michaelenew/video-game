//! **The bowl's land, asked what it is** at each point of its meshes: the
//! trail and the river from `sim::underfall::bowl`'s own tables, the steepness
//! and the walls' feet from the land. `look::bowl` says what colour that is.

use bevy::prelude::*;
use sim::atlas::Atlas;
use sim::underfall::bowl;

/// The nearest a point comes to a line of `(x, z, half)` points, centimetres
/// on the map: how far outside its edge (negative inside), metres.
fn outside(at: Vec2, line: impl Iterator<Item = (i32, i32, i32)>) -> f32 {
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
    [
        &bowl::RIVER_ABOVE[..],
        &bowl::RIVER_GORGE[..],
        &bowl::RIVER_MIDDLE[..],
        &bowl::RIVER_LOWER[..],
        &bowl::FORD_UPPER[..],
        &bowl::FORD_LOWER[..],
    ]
    .into_iter()
    .map(|w| outside(at, w.iter().map(|&(x, z, _, half)| (x, z, half))))
    .fold(f32::MAX, f32::min)
}

/// The tables say where the river runs; the land says where its water
/// stops, which on a low bank is further out. Near the river, ask it.
fn shore(atlas: &Atlas, at: Vec2, table: f32) -> f32 {
    let Some(land) = atlas.land.as_ref().filter(|_| table < 25.0) else {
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
fn noise(x: f32, z: f32, scale: f32, salt: u32) -> f32 {
    crate::land::patches(x, z, scale, salt)
}

/// How wide a patch of one shade is, metres.
const PATCH: f32 = 3.5;

/// The patch a map point lies in: the nearest of a jittered grid of sites,
/// and that site's own number.
fn patch(x: f32, z: f32) -> (Vec2, f32) {
    let (i, j) = ((x / PATCH).floor() as i32, (z / PATCH).floor() as i32);
    let mut best = (f32::MAX, Vec2::ZERO, 0.0);
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (a, b) = ((i + dx) as u32, (j + dz) as u32);
            let h = |salt| crate::shapes::hash01(a, b, salt);
            let site = Vec2::new((i + dx) as f32 + h(81), (j + dz) as f32 + h(82)) * PATCH;
            let d = site.distance_squared(Vec2::new(x, z));
            if d < best.0 {
                best = (d, site, h(83));
            }
        }
    }
    (best.1, best.2)
}

/// The colour of one face of the bowl's ground, its middle at map point
/// (`x`, `z`), `up` over the datum: `slope` of the face, `grain` the metres
/// between the mesh's vertices, `own` the face's own number.
#[allow(clippy::too_many_arguments)]
pub fn colour(
    atlas: &Atlas,
    x: f32,
    up: f32,
    z: f32,
    slope: f32,
    grain: f32,
    own: f32,
) -> [f32; 3] {
    let at = Vec2::new(x, z);
    let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
    let height = |x: f32, z: f32| atlas.relief_at(fx(x), fx(z)).to_f32_for_render();
    let wet = atlas
        .land
        .as_ref()
        .is_some_and(|l| l.sample(fx(x), fx(z)).water.is_some());
    // A wall's foot: what stands over this a few strides off.
    const OFF: f32 = 10.0;
    let under = if slope < look::bowl::ROCK_AT {
        [(OFF, 0.0), (-OFF, 0.0), (0.0, OFF), (0.0, -OFF)]
            .into_iter()
            .map(|(dx, dz)| height(x + dx, z + dz) - up)
            .fold(0.0, f32::max)
    } else {
        0.0
    };
    let ford = [&bowl::FORD_UPPER[..], &bowl::FORD_LOWER[..]]
        .into_iter()
        .map(|w| outside(at, w.iter().map(|&(x, z, ..)| (x, z, 0))))
        .fold(f32::MAX, f32::min);
    let (site, mine) = patch(x, z);
    look::bowl::ground(&look::bowl::Point {
        slope,
        up,
        trail: outside(at, bowl::TRAIL.iter().map(|&(x, z)| (x, z, 0))),
        bank: shore(atlas, at, bank(at)),
        wet,
        ford,
        under,
        grain,
        patch: [
            noise(site.x, site.y, 37.0, 61),
            noise(site.x, site.y, 13.0, 67),
            mine,
        ],
        face: [noise(x, z, 4.0, 71), own],
    })
}

/// **Facet a tile of the bowl's ground**: every face its own vertices, one
/// colour and a flat normal. `x0`, `z0` are the mesh's corner on the map.
pub fn facet(atlas: &Atlas, mesh: &mut Mesh, x0: f32, z0: f32, grain: f32) {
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
    let colours: Vec<[f32; 4]> = positions
        .chunks_exact(3)
        .zip(normals.chunks_exact(3))
        .enumerate()
        .flat_map(|(k, (p, n))| {
            // The two faces of a cell share a height, so a bed of the walls
            // steps along the cells and does not saw through them.
            let pair = (k ^ 1) * 3;
            let level = positions
                .get(pair..pair + 3)
                .map(|q| p.iter().chain(q).map(|v| v[1]).sum::<f32>() / 6.0);
            let mid = (Vec3::from(p[0]) + Vec3::from(p[1]) + Vec3::from(p[2])) / 3.0;
            let flat = n[0][1].abs();
            // A skirt's faces stand on end: they are what hangs under them.
            let slope = if flat < 0.02 {
                0.0
            } else {
                (1.0 - flat * flat).max(0.0).sqrt() / flat
            };
            let own = crate::shapes::hash01(k as u32, x0 as i32 as u32, z0 as i32 as u32);
            let up = level.unwrap_or(mid.y);
            let rgb = colour(atlas, x0 + mid.x, up, z0 + mid.z, slope, grain, own);
            let c = look::tint::linear(rgb);
            [[c[0], c[1], c[2], 1.0]; 3]
        })
        .collect();
    let n = colours.len() as u32;
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.insert_indices(bevy::render::mesh::Indices::U32((0..n).collect()));
}
