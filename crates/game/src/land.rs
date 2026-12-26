//! **The land, drawn** (`sim::valley::land`, `docs/design/atlas.md`): the
//! valley's ground as meshes, one per tile of the map, and its trees.
//!
//! Nothing here decides a height or a colour. Every height is the
//! simulation's own floor (`Atlas::relief_at`), so what is drawn is what feet
//! stand on; every colour is `look::Palette::land` for what the ground is made
//! of there, how steep it is and how high up a mountain. What this decides is
//! how finely to draw it: a tile near the camera a metre a vertex, one far off
//! eight, with a skirt hanging from its edges so two tiles drawn at different
//! fineness never show a crack between them.

use std::collections::HashMap;

use crate::country::Country;
use crate::paint::{Materials, Paint};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::Fx;
use sim::arena::{ArenaId, Material};
use sim::atlas::{Atlas, TILE_M};

/// How far a skirt hangs below a tile's edge, in metres.
pub(crate) const SKIRT: f32 = 3.0;

/// How finely a tile at this distance from the camera is drawn: vertices a
/// side, less one. Sixteen is a metre apart.
pub fn cells_at(distance: f32) -> usize {
    if distance < 90.0 {
        16
    } else if distance < 200.0 {
        8
    } else if distance < 380.0 {
        4
    } else {
        2
    }
}

/// How far off a wall of the bowl is still drawn with vertices two metres
/// apart: its ledges are bands finer than the far land's cells.
pub const WALL_FINE: f32 = 900.0;

/// Is there a wall on this tile: does its ground stand or fall nine metres
/// across it?
pub fn walled(country: Country, atlas: &Atlas, t: (i32, i32)) -> bool {
    let size = TILE_M as f32;
    let (x0, z0) = (t.0 as f32 * size, t.1 as f32 * size);
    let h = |i: f32, j: f32| country.height(atlas, x0 + i * size, z0 + j * size);
    let at = [
        h(0.0, 0.0),
        h(1.0, 0.0),
        h(0.0, 1.0),
        h(1.0, 1.0),
        h(0.5, 0.5),
    ];
    let lo = at.iter().copied().fold(f32::MAX, f32::min);
    let hi = at.iter().copied().fold(f32::MIN, f32::max);
    hi - lo > 9.0
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// The palette of the place a map point is in, or of the reach whose stretch
/// of the valley it is level with: the mountains beyond a reach's bounds are
/// that reach's mountains.
pub(crate) fn palette_at(
    atlas: &Atlas,
    x: f32,
    z: f32,
    cache: &mut HashMap<ArenaId, look::Palette>,
) -> look::Palette {
    let id = atlas
        .place_at(fx(x), fx(z))
        .map(|p| p.arena)
        .or_else(|| {
            atlas
                .places
                .iter()
                .filter(|p| !p.pad)
                .find(|p| x >= f(p.lo.0) && x <= f(p.hi.0))
                .map(|p| p.arena)
        })
        .unwrap_or(ArenaId::HEARTH);
    *cache.entry(id).or_insert_with(|| look::palette::of(id))
}

/// What the ground is made of at a map point, from its sample and how steep
/// the drawn surface is there: the simulation's own reading
/// (`Atlas::floor_at`), but with the slope this mesh already measured rather
/// than four more samples of the land.
pub(crate) fn ground_at(
    atlas: &Atlas,
    x: f32,
    z: f32,
    slope: f32,
    steepest: f32,
) -> (Material, f32, f32) {
    let land = atlas.land.as_ref().expect("a map with land");
    if let Some(p) = atlas.pad_at(sim::atlas::lower_land(fx(x), fx(z))) {
        let m = p.get().floor_at(fx(x).sub(p.at.x), fx(z).sub(p.at.z));
        return (m, 0.0, f32::MAX);
    }
    let s = land.sample(fx(x), fx(z));
    let rise = f(s.rise);
    if s.water.is_some() {
        return (Material::Water, rise, f32::MAX);
    }
    if slope > steepest {
        return (Material::Rock, rise, f32::MAX);
    }
    // The trodden path is blended in by distance, not switched: a road has
    // a worn edge, not a line.
    let m = atlas.place_at(fx(x), fx(z)).map_or(Material::Grass, |p| {
        p.get().floor_at(fx(x).sub(p.at.x), fx(z).sub(p.at.z))
    });
    (m, rise, f(s.path))
}

/// Smooth value noise for colour, render side: about 0..1, cells `scale`
/// metres across, keyed to the map so tiles agree.
pub(crate) fn patches(x: f32, z: f32, scale: f32, salt: u32) -> f32 {
    let (u, v) = (x / scale, z / scale);
    let (i, j) = (u.floor(), v.floor());
    let (fu, fv) = (u - i, v - j);
    let (su, sv) = (fu * fu * (3.0 - 2.0 * fu), fv * fv * (3.0 - 2.0 * fv));
    let at = |a: f32, b: f32| crate::shapes::hash01(a as i32 as u32, b as i32 as u32, salt);
    let top = at(i, j) + (at(i + 1.0, j) - at(i, j)) * su;
    let bottom = at(i, j + 1.0) + (at(i + 1.0, j + 1.0) - at(i, j + 1.0)) * su;
    top + (bottom - top) * sv
}

/// **The walls of the Underfall's pit as cave rock** (`look::cave::wall`):
/// ground too steep to stand on, or high above the floor, is beds of stone,
/// cool and damp at the foot, where `rgb` is the ground's own colour for
/// everything else. A soft blend, so the foot of a wall has no line.
#[allow(clippy::too_many_arguments)]
fn cave_wall(
    atlas: &Atlas,
    rgb: [f32; 3],
    m: Material,
    slope: f32,
    steepest: f32,
    rise: f32,
    x: f32,
    z: f32,
) -> [f32; 3] {
    if m == Material::Water {
        return rgb;
    }
    let smooth = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let steep = smooth((slope - steepest * 0.5) / (steepest * 0.5));
    let high = smooth((rise - 30.0) / 20.0);
    let y = f(atlas.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
    // Only what is under the roof: the land above the lid, seen through a
    // hole, is the day's, and is not rock of the cave.
    let under = 1.0 - smooth((y - (sim::underfall::layout::SHELF_UNDER as f32 - 12.0)) / 10.0);
    let w = steep.max(high) * under;
    if w <= 0.0 {
        return rgb;
    }
    let rock = look::cave::wall(y, patches(x, z, 19.0, 41), patches(x, z, 5.0, 43));
    look::tint::mix(rgb, rock, w)
}

/// **The water over a tile whose surface is not level** (a river running
/// down a slope, the foot of a fall): a grid two metres to a cell, each vertex
/// at the surface the simulation says is there (`Sample::water`, the answer
/// `sim::water` reads for how deep a body is wading), so the line the water
/// draws on a wading body is the one it is held at and not the tile's highest
/// point. Where the ground is dry at a vertex the surface is a hand under the
/// ground, out of sight, so no water lies on a bank lower than the river's
/// upper reach. Local to the tile's corner. `None` for a tile whose water is
/// level (every lake): that is one shared plane.
pub fn sloped_water(atlas: &Atlas, t: (i32, i32), upper: bool) -> Option<Mesh> {
    const CELLS: usize = 8;
    /// How much of a spread, in metres, is a slope.
    const SLOPE: f32 = 0.05;
    // The bowl's water stands as high as its land is put up.
    let (land, raised) = match &atlas.upper {
        Some(u) if upper => (&u.land, f(u.at)),
        _ => (atlas.land.as_ref()?, 0.0),
    };
    let size = TILE_M as f32;
    let step = size / CELLS as f32;
    let (x0, z0) = (t.0 as f32 * size, t.1 as f32 * size);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    let mut at = Vec::with_capacity((CELLS + 1) * (CELLS + 1));
    for r in 0..=CELLS {
        for c in 0..=CELLS {
            let (x, z) = (x0 + c as f32 * step, z0 + r as f32 * step);
            let s = land.sample(fx(x), fx(z));
            // A pad (the town, a room) holds no depth of water: dry, as the
            // simulation says, and the ground there is the atlas's relief.
            let wet = s
                .water
                .filter(|_| atlas.pad_at(sim::atlas::lower_land(fx(x), fx(z))).is_none());
            let y = match wet {
                Some(w) => {
                    lo = lo.min(f(w) + raised);
                    hi = hi.max(f(w) + raised);
                    f(w) + raised
                }
                None if upper => crate::storey::upper_height(atlas, x, z) - 0.15,
                None => f(atlas.relief_at(sim::atlas::lower_land(fx(x), fx(z)))) - 0.15,
            };
            at.push([c as f32 * step, y, r as f32 * step]);
        }
    }
    if hi - lo < SLOPE {
        return None;
    }
    let w = CELLS as u32 + 1;
    let mut indices = Vec::with_capacity(CELLS * CELLS * 6);
    for r in 0..CELLS as u32 {
        for c in 0..CELLS as u32 {
            let a = r * w + c;
            indices.extend_from_slice(&[a, a + w, a + 1, a + 1, a + w, a + w + 1]);
        }
    }
    let n = at.len();
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n])
        .with_inserted_indices(Indices::U32(indices)),
    )
}

/// **One tile of land**, `cells` to a side, its vertices relative to the
/// tile's corner at (`tx`, `tz`) tiles: the mesh, and the water's surface over
/// it if any of it is under water.
pub fn tile_mesh(
    atlas: &Atlas,
    tx: i32,
    tz: i32,
    cells: usize,
    cache: &mut HashMap<ArenaId, look::Palette>,
    upper: bool,
) -> (Mesh, Option<f32>) {
    let (mesh, water) = area_mesh(atlas, (tx, tz), 1, cells, cache, upper);
    (mesh, water.get(&(tx, tz)).copied())
}

/// **A square of tiles as one mesh**: `span` tiles a side from the tile at
/// `corner`, `cells` to the whole side, its vertices relative to that tile's
/// corner -- what the land far off is drawn as, one mesh for many tiles at
/// the fineness their distance asks (`crate::stream`). The water's surface
/// over each tile any of it is under, by tile; a point on the line between
/// two tiles is under both, as it is for a tile drawn alone.
pub fn area_mesh(
    atlas: &Atlas,
    corner: (i32, i32),
    span: i32,
    cells: usize,
    cache: &mut HashMap<ArenaId, look::Palette>,
    upper: bool,
) -> (Mesh, HashMap<(i32, i32), f32>) {
    let size = TILE_M as f32;
    let (x0, z0) = (corner.0 as f32 * size, corner.1 as f32 * size);
    let steepest = f(sim::tuning::terrain_steepest());
    let land = atlas.land.as_ref().expect("a map with land");
    // The Underfall's ground carries what grows on it, in its colour, so the
    // distance has the drifts and the worn ground without a blade of cover
    // (`crate::cover`).
    // The bowl's land is under its own day, and none of the pit's; it and
    // the camp's are drawn the same way, a face at a time (`Country`).
    let country = Country::of(atlas, upper);
    let height = |x: f32, z: f32| match country {
        Some(c) => c.height(atlas, x, z),
        None => f(atlas.relief_at(sim::atlas::lower_land(fx(x), fx(z)))),
    };
    let underfall = country.is_none() && crate::cover::is_underfall(atlas);
    let mut water: HashMap<(i32, i32), f32> = HashMap::new();
    let last = (corner.0 + span - 1, corner.1 + span - 1);
    let mesh = grid_mesh(
        x0,
        z0,
        size * span as f32,
        cells,
        &height,
        &mut |x, z, slope| {
            // A country's ground is coloured a face at a time, below; here it
            // is only asked where its water lies.
            let (m, rise, path) = match country {
                Some(c) => match c.water(atlas, x, z) {
                    Some(_) => (Material::Water, 0.0, f32::MAX),
                    None => (Material::Grass, 0.0, f32::MAX),
                },
                None => ground_at(atlas, x, z, slope, steepest),
            };
            let palette = palette_at(atlas, x, z, cache);
            if m == Material::Water {
                let surface = match country {
                    Some(c) => c.water(atlas, x, z),
                    None => land.sample(fx(x), fx(z)).water,
                };
                // The camp's water is drawn whole, as the bowl's river is
                // (`river::spawn_camp`), not a plane to a tile.
                if let Some(surface) = surface.filter(|_| country != Some(Country::Camp)) {
                    // The tile it is in; on the far edge, the last one.
                    let t = (
                        ((x / size).floor() as i32).min(last.0),
                        ((z / size).floor() as i32).min(last.1),
                    );
                    // A point on the line between tiles is under both.
                    let on_x = x == t.0 as f32 * size && t.0 > corner.0;
                    let on_z = z == t.1 as f32 * size && t.1 > corner.1;
                    let mut under = vec![t];
                    if on_x {
                        under.push((t.0 - 1, t.1));
                    }
                    if on_z {
                        under.push((t.0, t.1 - 1));
                    }
                    if on_x && on_z {
                        under.push((t.0 - 1, t.1 - 1));
                    }
                    for t in under {
                        let s = water.entry(t).or_insert(f(surface));
                        *s = s.max(f(surface));
                    }
                }
            }
            // A country's ground is coloured a face at a time, below.
            if country.is_some() {
                return [1.0; 3];
            }
            // **Under the roof there is no snow** (the sides of the pit read as
            // mountainsides): the land is coloured without it, and what is
            // steep, or high enough to be a wall of the pit, is cave rock.
            let rgb = ground_colour(
                &palette,
                m,
                slope,
                steepest,
                if underfall { 0.0 } else { rise },
                path,
                x,
                z,
            );
            if underfall {
                // The cover's tint first, then the rock over it: the cover is
                // what grows on ground, and a wall has none.
                let ground = crate::cover::far_ground(atlas, &palette, rgb, m, x, z);
                cave_wall(atlas, ground, m, slope, steepest, rise, x, z)
            } else {
                rgb
            }
        },
    );
    let mut mesh = mesh;
    if country.is_none() {
        lay_strokes(&mut mesh, x0, z0, &height, &|x, z, slope| {
            stroke_kind_at(atlas, x, z, slope)
        });
    }
    if let Some(c) = country {
        let grain = size * span as f32 / cells as f32;
        crate::bowl_ground::facet(c, atlas, &mut mesh, x0, z0, grain, cells);
    }
    (mesh, water)
}

/// **How the brush lays strokes at a map point**: the direction to lay them
/// along (`[0, 0]` for none), and the rigidity and size -- what a tile's
/// vertices carry (`lay_strokes`) and what a near tile's bake asks per
/// texel (`crate::near`). `slope` is rise over run there.
pub fn stroke_kind_at(atlas: &Atlas, x: f32, z: f32, slope: f32) -> ([f32; 2], [f32; 2]) {
    let steepest = f(sim::tuning::terrain_steepest());
    let land = atlas.land.as_ref().expect("a map with land");
    let half = f(sim::valley::land::PATH_HALF);
    let (m, _, path) = ground_at(atlas, x, z, slope, steepest);
    if path > half + 1.5 {
        return ([0.0, 0.0], ground_stroke(m, slope > steepest));
    }
    // **Along the road.** The distance from the road's middle changes
    // fastest straight across it, so the way along is square to that.
    let e = 0.75;
    let d = |x: f32, z: f32| f(land.sample(fx(x), fx(z)).path);
    let g = Vec2::new(d(x + e, z) - d(x - e, z), d(x, z + e) - d(x, z - e));
    let along = Vec2::new(-g.y, g.x).normalize_or_zero();
    (along.to_array(), PATH_STROKE)
}

/// The ground's normal at a map point, off the relief half a metre either
/// way, and its slope (rise over run).
pub fn ground_normal(atlas: &Atlas, x: f32, z: f32) -> ([f32; 3], f32) {
    let h = |x: f32, z: f32| f(atlas.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
    let e = 0.5;
    let dx = (h(x + e, z) - h(x - e, z)) / (2.0 * e);
    let dz = (h(x, z + e) - h(x, z - e)) / (2.0 * e);
    let n = Vec3::new(-dx, 1.0, -dz).normalize();
    let up = n.y.clamp(1e-3, 1.0);
    (n.to_array(), (1.0 - up * up).max(0.0).sqrt() / up)
}

/// How the brush lays strokes on a path: along it, fairly regular.
const PATH_STROKE: [f32; 2] = [0.45, 1.0];

/// **How the brush lays strokes on ground of this kind**: its rigidity (0 a
/// meadow -- strokes of every size, angle and colour -- to 1 coursed stone,
/// parallel and even) and its strokes' size against the rest. Grass the
/// loosest and broadest of all; bare rock loose but smaller; dressed stone
/// nearly ruled. Read by `paint.wgsl`'s `strokes`.
pub fn ground_stroke(m: Material, steep: bool) -> [f32; 2] {
    if steep {
        return [0.2, 1.3];
    }
    match m {
        Material::Grass | Material::Peat => [0.0, 2.4],
        Material::Ground | Material::Sand | Material::Snow | Material::Ash => [0.2, 1.6],
        Material::Rock => [0.25, 1.3],
        Material::Water => [0.5, 1.8],
        Material::Stone => [0.9, 0.6],
        Material::Wood => [0.8, 0.7],
        Material::Crystal => [1.0, 0.4],
    }
}

/// Write how the brush lays its strokes into a land mesh's vertices: a
/// direction on the ground to lay them along (`[0, 0]` for none: the shader
/// then lays them uphill, or wandering on the flat) in the first texture
/// coordinates, and the rigidity and size in the second. `at` is asked at
/// each vertex's map point and slope.
///
/// It also writes **how the land bends** there, for the colour that follows
/// its contours (`paint.wgsl`): the curvature of `height` at two scales, a
/// few metres and a few tens, -1 on a crest to 1 in a hollow, in the last
/// component of the tangent -- the one channel a vertex has spare, and one
/// the standard vertex shader hands through untouched.
pub fn lay_strokes(
    mesh: &mut Mesh,
    x0: f32,
    z0: f32,
    height: &dyn Fn(f32, f32) -> f32,
    at: &dyn Fn(f32, f32, f32) -> ([f32; 2], [f32; 2]),
) {
    // Nothing to read it on a plain picture, and the bend is not free.
    if !crate::wash::painted() {
        return;
    }
    let (Some(positions), Some(normals)) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3()),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3()),
    ) else {
        return;
    };
    let (along, kind): (Vec<[f32; 2]>, Vec<[f32; 2]>) = positions
        .iter()
        .zip(normals)
        .map(|(p, n)| {
            let up = n[1].clamp(1e-3, 1.0);
            let slope = (1.0 - up * up).max(0.0).sqrt() / up;
            at(x0 + p[0], z0 + p[2], slope)
        })
        .unzip();
    // The bend is broad (eight metres and up), so it is measured on a coarse
    // lattice over the mesh and read between: nine height samples a lattice
    // point rather than nine a vertex, which kept the land from streaming in.
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for p in positions {
        lo = lo.min(Vec2::new(p[0], p[2]));
        hi = hi.max(Vec2::new(p[0], p[2]));
    }
    const STEP: f32 = 4.0;
    let n = ((hi - lo) / STEP).ceil().as_uvec2() + UVec2::ONE;
    let lattice: Vec<f32> = (0..=n.y)
        .flat_map(|j| (0..=n.x).map(move |i| (i, j)))
        .map(|(i, j)| {
            bend(
                height,
                x0 + lo.x + i as f32 * STEP,
                z0 + lo.y + j as f32 * STEP,
            )
        })
        .collect();
    let read = |x: f32, z: f32| {
        let u = ((x - lo.x) / STEP).clamp(0.0, n.x as f32 - 1e-3);
        let v = ((z - lo.y) / STEP).clamp(0.0, n.y as f32 - 1e-3);
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f32, v - j as f32);
        let w = n.x as usize + 1;
        let at = |i: usize, j: usize| lattice[j * w + i];
        let top = at(i, j) + (at(i + 1, j) - at(i, j)) * fu;
        let bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * fu;
        top + (bottom - top) * fv
    };
    let bends: Vec<[f32; 4]> = positions
        .iter()
        .map(|p| [1.0, 0.0, 0.0, read(p[0], p[2])])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, along);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, kind);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, bends);
}

/// **How the land bends at a point**, -1 on a crest to 1 in a hollow: the
/// height's Laplacian -- how far the ground round about stands above or below
/// this point -- at eight metres and at twenty-four, the narrow one weighted
/// more, each squashed so a gully and a gentle swale both register.
pub fn bend(height: &dyn Fn(f32, f32) -> f32, x: f32, z: f32) -> f32 {
    let h = height(x, z);
    let at = |s: f32| {
        let round =
            height(x + s, z) + height(x - s, z) + height(x, z + s) + height(x, z - s) - 4.0 * h;
        round / (s * s)
    };
    // Scaled so the sharpest one in fifty across the valley's places reaches
    // most of the way (measured: 0.2 to 0.35 at eight metres, 0.07 to 0.1 at
    // twenty-four), and the middle of the land is near nothing.
    let near = (at(8.0) * 3.5).tanh();
    let far = (at(24.0) * 11.0).tanh();
    // The narrow scale leads: at the broad one a whole arena's floor, in its
    // bowl of rim, reads as one hollow and goes blue all over.
    (0.7 * near + 0.3 * far).clamp(-1.0, 1.0)
}

/// **The colour of open ground**: `Palette::land` for what it is made of,
/// how steep and how high, with the trodden path worn in by its distance
/// `path` from the middle of the way, and patches across it -- greener here,
/// drier there -- keyed to where it is so tiles agree at their edges.
#[allow(clippy::too_many_arguments)]
pub fn ground_colour(
    palette: &look::Palette,
    m: Material,
    slope: f32,
    steepest: f32,
    rise: f32,
    path: f32,
    x: f32,
    z: f32,
) -> [f32; 3] {
    let mut rgb = palette.land(m, slope, steepest, rise);
    // The road, worn in: full dirt down its middle, fading out over a metre
    // past its edge, never quite bare.
    let half = f(sim::valley::land::PATH_HALF);
    let worn = (1.0 - ((path - half + 0.8) / 1.4).clamp(0.0, 1.0)) * 0.75;
    if worn > 0.0 {
        let dirt = palette.trodden();
        rgb = look::tint::mix(rgb, dirt, worn * worn * (3.0 - 2.0 * worn));
    }
    let broad = patches(x, z, 23.0, 7) - 0.5;
    let fine = crate::shapes::hash01(x.round() as i32 as u32, z.round() as i32 as u32, 11) - 0.5;
    let k = 1.0 + 0.16 * broad + 0.07 * fine;
    let dry = (patches(x, z, 41.0, 9) - 0.55).max(0.0) * 0.5;
    let rgb = if matches!(m, Material::Grass | Material::Ground | Material::Peat) {
        look::tint::mix(rgb, palette.of(Material::Sand), dry * (1.0 - worn))
    } else {
        rgb
    };
    [rgb[0] * k, rgb[1] * k, rgb[2] * k]
}

/// **A square of ground as a mesh**: `cells` to a side, `size` metres, its
/// corner at (`x0`, `z0`), each vertex at `height` and coloured by `colour`
/// (of where it is and how steep the drawn surface is there, sRGB), with a
/// skirt hanging from its edges. Vertices are relative to the corner.
pub fn grid_mesh(
    x0: f32,
    z0: f32,
    size: f32,
    cells: usize,
    height: &dyn Fn(f32, f32) -> f32,
    colour: &mut dyn FnMut(f32, f32, f32) -> [f32; 3],
) -> Mesh {
    let d = size / cells as f32;
    let n = cells + 1;
    // Heights with a ring one cell wider, for the normals at the edges.
    let w = n + 2;
    let mut h = vec![0.0f32; w * w];
    for j in 0..w {
        for i in 0..w {
            let (x, z) = (x0 + (i as f32 - 1.0) * d, z0 + (j as f32 - 1.0) * d);
            h[j * w + i] = height(x, z);
        }
    }
    let at = |i: usize, j: usize| h[(j + 1) * w + (i + 1)];
    let mut positions = Vec::with_capacity(n * n + 4 * n);
    let mut normals = Vec::with_capacity(n * n + 4 * n);
    let mut colours = Vec::with_capacity(n * n + 4 * n);
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (x0 + i as f32 * d, z0 + j as f32 * d);
            let y = at(i, j);
            // Central differences, a cell either way.
            let l = h[(j + 1) * w + i];
            let r = h[(j + 1) * w + i + 2];
            let b = h[j * w + i + 1];
            let t = h[(j + 2) * w + i + 1];
            let normal = Vec3::new(l - r, 2.0 * d, b - t).normalize_or(Vec3::Y);
            let slope = ((r - l).abs().max((t - b).abs())) / (2.0 * d);
            let rgb = colour(x, z, slope);
            let c = look::tint::linear(rgb);
            positions.push([i as f32 * d, y, j as f32 * d]);
            normals.push(normal.to_array());
            colours.push([c[0], c[1], c[2], 1.0]);
        }
    }
    let row = n as u32;
    let mut indices: Vec<u32> = Vec::with_capacity(cells * cells * 6 + 4 * cells * 6);
    for j in 0..cells as u32 {
        for i in 0..cells as u32 {
            let a = j * row + i;
            let b = a + row;
            // Up-facing, as `shapes::ground_grid` winds its floor.
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    // The skirt: each edge's vertices again, hung below, and a strip between,
    // wound to face out of the tile.
    let edges: [Vec<u32>; 4] = [
        (0..n as u32).collect(),                                   // z = 0
        (0..n as u32).map(|i| (n as u32 - 1) * row + i).collect(), // z = max
        (0..n as u32).map(|j| j * row).collect(),                  // x = 0
        (0..n as u32).map(|j| j * row + n as u32 - 1).collect(),   // x = max
    ];
    for (e, edge) in edges.iter().enumerate() {
        let start = positions.len() as u32;
        for &v in edge {
            let p = positions[v as usize];
            positions.push([p[0], p[1] - SKIRT, p[2]]);
            normals.push(normals[v as usize]);
            colours.push(colours[v as usize]);
        }
        for k in 0..edge.len() as u32 - 1 {
            let (a, b) = (edge[k as usize], edge[k as usize + 1]);
            let (c, dd) = (start + k, start + k + 1);
            // Outward on the -z and +x sides one way round, the others the
            // other; either way it is only ever seen from outside the tile.
            if e == 0 || e == 3 {
                indices.extend_from_slice(&[a, c, b, b, c, dd]);
            } else {
                indices.extend_from_slice(&[a, b, c, b, dd, c]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

/// **The trees' shared shapes**: one trunk, one pine's crown, one
/// broadleaf's, each a unit to be scaled, and a material per place and part
/// -- so a wood of a thousand trees is three meshes and a few colours.
#[derive(Default)]
pub struct Trees {
    trunk: Option<Handle<Mesh>>,
    cone: Option<Handle<Mesh>>,
    crown: Option<Handle<Mesh>>,
    materials: HashMap<(ArenaId, u8), Handle<Paint>>,
    /// A place's bark with a window in it, and its ghost (`crate::window`).
    barks: HashMap<ArenaId, (Handle<Paint>, Handle<Paint>)>,
}

/// Is a box of the map a tree's trunk: timber, thin and tall?
pub fn is_tree(s: &sim::arena::Solid) -> bool {
    let size = s.max.sub(s.min);
    s.shape == sim::arena::Shape::Box
        && s.material == Material::Wood
        && f(size.x) < 1.0
        && f(size.z) < 1.0
        && f(size.y) > 4.0
}

/// Is a reach's wood pines?
pub fn pines(id: ArenaId) -> bool {
    matches!(
        id,
        ArenaId::SHELVES | ArenaId::PINEWOOD | ArenaId::SADDLE | ArenaId::VEILSTALKER
    )
}

impl Trees {
    fn material(
        &mut self,
        materials: &mut Materials,
        id: ArenaId,
        part: u8,
        rgb: [f32; 3],
    ) -> Handle<Paint> {
        self.materials
            .entry((id, part))
            .or_insert_with(|| materials.paint.add(Paint::srgb(rgb)))
            .clone()
    }

    /// **A tree round a trunk box**: the trunk, and a crown -- three cones up
    /// a pine, three balls on a broadleaf -- under `parent`, in map
    /// coordinates. Returns the tree's own entity.
    ///
    /// Given `windows`, the trunk is one the camera passes through
    /// (`sim::arena::Solid::holds_the_camera`): it is drawn see-through round
    /// the line to the fighter, with its ghost (`crate::window`).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Materials,
        s: &sim::arena::Solid,
        id: ArenaId,
        palette: &look::Palette,
        parent: Entity,
        windows: Option<&mut crate::window::Windows>,
    ) -> Entity {
        let trunk = self
            .trunk
            .get_or_insert_with(|| meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(8)))
            .clone();
        let cone = self
            .cone
            .get_or_insert_with(|| meshes.add(Cone::new(0.5, 1.0).mesh().resolution(10)))
            .clone();
        let crown = self
            .crown
            .get_or_insert_with(|| meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()))
            .clone();
        let pine = pines(id);
        let rgb = palette.bark();
        let see = windows.map(|w| {
            self.barks
                .entry(id)
                .or_insert_with(|| w.of(materials.paint, Paint::srgb(rgb)))
                .clone()
        });
        let bark = match &see {
            Some((window, _)) => window.clone(),
            None => self.material(materials, id, 0, rgb),
        };
        let leaves = self.material(
            materials,
            id,
            if pine { 1 } else { 2 },
            palette.foliage(pine),
        );
        let foot = Vec3::new(
            (f(s.min.x) + f(s.max.x)) * 0.5,
            f(s.min.y) + 0.5,
            (f(s.min.z) + f(s.max.z)) * 0.5,
        );
        let tall = f(s.max.y) - foot.y;
        // A little turn and lean of its own, keyed to where it stands.
        let seed = (foot.x * 13.0 + foot.z * 7.0) as i32 as u32;
        let turn = crate::shapes::hash01(seed, 1, 2) * std::f32::consts::TAU;
        let tree = commands
            .spawn((
                Transform::from_translation(foot).with_rotation(Quat::from_rotation_y(turn)),
                Visibility::default(),
                ChildOf(parent),
            ))
            .id();
        // A trunk as thick as the tree is tall would have it, and a broadleaf
        // that branches low: a crown of clumps, the biggest in the middle,
        // the smaller ones lower and further out, so it is a canopy and not
        // a ball on a stick.
        let girth = if pine {
            0.3 + tall * 0.025
        } else {
            0.35 + tall * 0.045
        };
        let bole = if pine { tall * 0.32 } else { tall * 0.42 };
        let stem = commands
            .spawn((
                Mesh3d(trunk.clone()),
                MeshMaterial3d(bark),
                Transform::from_xyz(0.0, bole * 0.5, 0.0).with_scale(Vec3::new(girth, bole, girth)),
                ChildOf(tree),
            ))
            .id();
        if let Some((_, ghost)) = see {
            let (lo, hi) = (
                Vec3::new(f(s.min.x), f(s.min.y), f(s.min.z)),
                Vec3::new(f(s.max.x), f(s.max.y), f(s.max.z)),
            );
            commands.spawn((
                Mesh3d(trunk),
                MeshMaterial3d(ghost),
                Transform::default(),
                Visibility::Hidden,
                bevy::pbr::NotShadowCaster,
                crate::window::Ghost::over(lo, hi),
                ChildOf(stem),
            ));
        }
        if pine {
            // Four tiers, each narrower and overlapping the last.
            let body = tall - bole * 0.6;
            for k in 0..4 {
                let t = k as f32 / 4.0;
                let width = (tall * 0.42 - tall * 0.3 * t)
                    * (0.85 + 0.3 * crate::shapes::hash01(seed, k, 3));
                let height = body * 0.4;
                commands.spawn((
                    Mesh3d(cone.clone()),
                    MeshMaterial3d(leaves.clone()),
                    Transform::from_xyz(0.0, bole * 0.6 + body * (0.2 + 0.26 * t), 0.0)
                        .with_scale(Vec3::new(width, height, width)),
                    ChildOf(tree),
                ));
            }
        } else {
            let spread = tall * 0.62;
            // The heart of the crown.
            commands.spawn((
                Mesh3d(crown.clone()),
                MeshMaterial3d(leaves.clone()),
                Transform::from_translation(Vec3::Y * (bole + spread * 0.42))
                    .with_scale(Vec3::new(spread, spread * 0.78, spread)),
                ChildOf(tree),
            ));
            for k in 0..4u32 {
                let a = k as f32 * 1.57 + crate::shapes::hash01(seed, k, 4);
                let off = Vec3::new(a.cos(), 0.0, a.sin()) * spread * 0.36;
                let r = spread * (0.5 + 0.18 * crate::shapes::hash01(seed, k, 5));
                let up = bole + spread * (0.22 + 0.3 * crate::shapes::hash01(seed, k, 6));
                commands.spawn((
                    Mesh3d(crown.clone()),
                    MeshMaterial3d(leaves.clone()),
                    Transform::from_translation(off + Vec3::Y * up).with_scale(Vec3::new(
                        r,
                        r * 0.8,
                        r,
                    )),
                    ChildOf(tree),
                ));
            }
        }
        tree
    }
}

/// **A fight's ground, alone** (`sim::arena::rim`): its floor and the rim
/// round it drawn as land, a tile at a time like the valley's -- the floor
/// exactly the simulation's, the bank too steep to climb, the hills and
/// mountains past it -- and what grows on the rim: trees past the crest,
/// bushes and boulders on the bank. A rim that is a drop (the Cliffs) is
/// drawn falling away past its crest to a floor far below.
///
/// Only for an arena with a rim, fought on its own; on the valley's map the
/// land is drawn by `crate::stream`.
pub fn draw_arena(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    arena: &'static sim::arena::Arena,
    palette: &look::Palette,
    white: &Handle<Paint>,
) {
    let Some(rim) = arena.rim else {
        return;
    };
    let steepest = f(sim::tuning::terrain_steepest());
    let run = f(rim.run());
    let ((lo_x, lo_z), (hi_x, hi_z)) = rim.rect();
    let (lo_x, lo_z, hi_x, hi_z) = (f(lo_x), f(lo_z), f(hi_x), f(hi_z));
    let margin = run + 150.0;
    let size = TILE_M as f32;
    let (tx0, tz0) = (
        ((lo_x - margin) / size).floor() as i32,
        ((lo_z - margin) / size).floor() as i32,
    );
    let (tx1, tz1) = (
        ((hi_x + margin) / size).ceil() as i32,
        ((hi_z + margin) / size).ceil() as i32,
    );
    // How far a point is outside the rectangle, flat.
    let out = |x: f32, z: f32| {
        let dx = (lo_x - x).max(x - hi_x).max(0.0);
        let dz = (lo_z - z).max(z - hi_z).max(0.0);
        (dx * dx + dz * dz).sqrt()
    };
    // The drawn height: the simulation's everywhere it can be stood on; a
    // drop's fall past its crest.
    let height = |x: f32, z: f32| -> f32 {
        let (px, pz) = (fx(x), fx(z));
        match rim.out_of(px, pz) {
            Some((d, foot)) if rim.drop && f(d) > run => {
                let crest = f(foot.add(rim.rise(rim.run(), px, pz)));
                let fall = crest - (f(d) - run) * 2.6;
                let lumps = (patches(x, z, 19.0, 3) - 0.5) * 6.0;
                fall.max(-70.0 + lumps)
            }
            _ => f(arena.relief_at(px, pz)),
        }
    };
    let root = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            super::arenas::Scenery,
        ))
        .id();
    for tz in tz0..tz1 {
        for tx in tx0..tx1 {
            let (x0, z0) = (tx as f32 * size, tz as f32 * size);
            let d = out(x0 + size * 0.5, z0 + size * 0.5);
            let cells = if d < 24.0 {
                16
            } else if d < 70.0 {
                8
            } else if d < 130.0 {
                4
            } else {
                2
            };
            let mut colour = |x: f32, z: f32, slope: f32| {
                let (px, pz) = (fx(x), fx(z));
                match rim.out_of(px, pz) {
                    None => {
                        let m = arena.floor_at(px, pz);
                        ground_colour(palette, m, slope, steepest, 0.0, f32::MAX, x, z)
                    }
                    Some((_, foot)) => {
                        let y = height(x, z);
                        let rise = y - f(foot);
                        let m = match arena.floor {
                            Material::Stone | Material::Ash => Material::Ground,
                            m => m,
                        };
                        let c = ground_colour(palette, m, slope, steepest, rise, f32::MAX, x, z);
                        // A face too steep to stand on shows its strata:
                        // bands of lighter and darker rock, wandering.
                        if slope > steepest {
                            let k = 0.9 + 0.12 * (y * 1.7 + patches(x, z, 9.0, 31) * 4.0).sin();
                            [c[0] * k, c[1] * k, c[2] * k]
                        } else {
                            c
                        }
                    }
                }
            };
            let mut mesh = grid_mesh(x0, z0, size, cells, &height, &mut colour);
            lay_strokes(&mut mesh, x0, z0, &height, &|_, _, slope| {
                ([0.0, 0.0], ground_stroke(arena.floor, slope > steepest))
            });
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(white.clone()),
                Transform::from_xyz(x0, 0.0, z0),
                bevy::pbr::NotShadowCaster,
                ChildOf(root),
            ));
        }
    }

    // What grows on it: a jittered grid over the rim, thinner further out.
    let mut trees = Trees::default();
    let rock = palette.of(Material::Rock);
    let bush = palette.foliage(false);
    let crown = meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap());
    let leaves = materials.paint.add(Paint::srgb(bush));
    let pine = pines(arena.id);
    let step = 4.0f32;
    let (gx0, gz0) = (lo_x - margin * 0.8, lo_z - margin * 0.8);
    let (nx, nz) = (
        ((hi_x - lo_x + margin * 1.6) / step) as i32,
        ((hi_z - lo_z + margin * 1.6) / step) as i32,
    );
    let seed = arena.id.0 as u32 * 977 + 13;
    for j in 0..nz {
        for i in 0..nx {
            let r = |salt: u32| crate::shapes::hash01(seed + i as u32, j as u32, salt);
            let x = gx0 + (i as f32 + r(1)) * step;
            let z = gz0 + (j as f32 + r(2)) * step;
            let d = out(x, z);
            if d < 0.8 {
                continue;
            }
            // Fewer the further out, past what the eye resolves.
            let keep = if d < run + 40.0 { 1.0 } else { 0.35 };
            if r(3) > keep {
                continue;
            }
            let y = height(x, z);
            if rim.drop && d > run + 1.0 && y < -40.0 {
                // The floor far below the Cliffs: a wood seen from above.
                if r(4) < 0.25 {
                    let tall = 9.0 + 7.0 * r(5);
                    tree(
                        &mut trees, commands, meshes, materials, arena.id, palette, root, x, y, z,
                        tall,
                    );
                }
                continue;
            }
            if rim.drop && d > run * 0.6 {
                continue;
            }
            // Steepness here, roughly: trees do not stand on cliffs.
            let e = 1.0;
            let slope = ((height(x + e, z) - height(x - e, z))
                .abs()
                .max((height(x, z + e) - height(x, z - e)).abs()))
                / (2.0 * e);
            let pick = r(6);
            if d > run + 2.0 && slope < 1.1 && pick < 0.32 {
                let tall = if pine {
                    9.0 + 9.0 * r(7)
                } else {
                    7.0 + 7.0 * r(7)
                };
                tree(
                    &mut trees, commands, meshes, materials, arena.id, palette, root, x, y, z, tall,
                );
            } else if pick < 0.5 {
                // A bush, sat into the slope.
                let s = 1.0 + 1.6 * r(8);
                commands.spawn((
                    Mesh3d(crown.clone()),
                    MeshMaterial3d(leaves.clone()),
                    Transform::from_xyz(x, y + s * 0.08, z).with_scale(Vec3::new(
                        s * 1.3,
                        s * 0.85,
                        s * 1.1,
                    )),
                    ChildOf(root),
                ));
            } else if pick < 0.62 {
                // A boulder, half buried.
                let s = 0.8 + 2.4 * r(9) * r(9);
                let tone = 0.85 + 0.25 * r(10);
                let mesh = crate::shapes::rock(
                    Vec3::new(s * 1.3, s, s * (0.8 + 0.5 * r(11))),
                    seed ^ (i as u32 * 31 + j as u32),
                    None,
                );
                let mut kit = crate::forms::Kit::new();
                kit.mesh(
                    &mesh,
                    Transform::IDENTITY,
                    [rock[0] * tone, rock[1] * tone, rock[2] * tone],
                );
                commands.spawn((
                    Mesh3d(meshes.add(kit.build())),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(x, y, z)
                        .with_rotation(Quat::from_rotation_y(r(12) * std::f32::consts::TAU)),
                    ChildOf(root),
                ));
            }
        }
    }
}

/// One tree standing at (x, y, z), `tall` metres, under `root`.
#[allow(clippy::too_many_arguments)]
fn tree(
    trees: &mut Trees,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    id: ArenaId,
    palette: &look::Palette,
    root: Entity,
    x: f32,
    y: f32,
    z: f32,
    tall: f32,
) {
    let trunk = sim::arena::Solid {
        min: sim::V3::new(fx(x - 0.3), fx(y - 0.5), fx(z - 0.3)),
        max: sim::V3::new(fx(x + 0.3), fx(y + tall), fx(z + 0.3)),
        material: Material::Wood,
        shape: sim::arena::Shape::Box,
    };
    trees.spawn(commands, meshes, materials, &trunk, id, palette, root, None);
}

/// **The land far below a jump course**: hills and woods sixty metres and
/// more under the islands, hazed by the air between, so a gap reads as a
/// long fall onto somewhere rather than into a dark floor. Nothing stands on
/// it -- a fall is caught by the course's pit long before -- so its heights
/// are drawn, not the simulation's; they come down to the floor near the
/// course, where its first spire stands on it.
pub fn draw_below(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    arena: &'static sim::arena::Arena,
    palette: &look::Palette,
    white: &Handle<Paint>,
) {
    let b = arena.bounds;
    let (lo_x, hi_x, lo_z, hi_z) = (f(b.lo_x), f(b.hi_x), f(b.lo_z), f(b.hi_z));
    let (mx, mz) = ((lo_x + hi_x) * 0.5, (lo_z + hi_z) * 0.5);
    let margin = 700.0;
    let size = 48.0f32;
    let steepest = f(sim::tuning::terrain_steepest());
    // Rolling hills and a few big ones, flattening to the floor round the
    // course's own footprint.
    let height = |x: f32, z: f32| -> f32 {
        let dx = (lo_x - x).max(x - hi_x).max(0.0);
        let dz = (lo_z - z).max(z - hi_z).max(0.0);
        let away = ((dx * dx + dz * dz).sqrt() / 60.0).clamp(0.0, 1.0);
        let away = away * away * (3.0 - 2.0 * away);
        let hills = 16.0 * (patches(x, z, 97.0, 21) - 0.5) + 7.0 * (patches(x, z, 33.0, 22) - 0.5);
        let peaks = (patches(x, z, 260.0, 23) - 0.55).max(0.0) * 220.0;
        (hills + peaks) * away + 2.0 * (patches(x, z, 11.0, 24) - 0.5)
    };
    let root = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            super::arenas::Scenery,
        ))
        .id();
    let n = ((hi_x - lo_x + 2.0 * margin) / size).ceil() as i32;
    let m = ((hi_z - lo_z + 2.0 * margin) / size).ceil() as i32;
    for j in 0..m {
        for i in 0..n {
            let (x0, z0) = (
                lo_x - margin + i as f32 * size,
                lo_z - margin + j as f32 * size,
            );
            let d = ((x0 + size * 0.5 - mx).abs()).max((z0 + size * 0.5 - mz).abs());
            let cells = if d < 250.0 {
                12
            } else if d < 500.0 {
                6
            } else {
                3
            };
            let mut colour = |x: f32, z: f32, slope: f32| {
                let h = height(x, z);
                ground_colour(
                    palette,
                    Material::Grass,
                    slope,
                    steepest,
                    h + 20.0,
                    f32::MAX,
                    x,
                    z,
                )
            };
            let mut mesh = grid_mesh(x0, z0, size, cells, &height, &mut colour);
            lay_strokes(&mut mesh, x0, z0, &height, &|_, _, slope| {
                ([0.0, 0.0], ground_stroke(Material::Grass, slope > steepest))
            });
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(white.clone()),
                Transform::from_xyz(x0, 0.0, z0),
                bevy::pbr::NotShadowCaster,
                bevy::pbr::NotShadowReceiver,
                ChildOf(root),
            ));
        }
    }
    // Woods, seen from above: a tree every so often on the gentler ground.
    let mut trees = Trees::default();
    let step = 14.0f32;
    let (nx, nz) = (
        ((hi_x - lo_x + 2.0 * 400.0) / step) as i32,
        ((hi_z - lo_z + 2.0 * 400.0) / step) as i32,
    );
    for j in 0..nz {
        for i in 0..nx {
            let r = |salt: u32| crate::shapes::hash01(i as u32 + 7, j as u32, salt);
            if r(1) > 0.3 {
                continue;
            }
            let x = lo_x - 400.0 + (i as f32 + r(2)) * step;
            let z = lo_z - 400.0 + (j as f32 + r(3)) * step;
            // Not right under the course, where the spires stand.
            if x > lo_x - 10.0 && x < hi_x + 10.0 && z > lo_z - 10.0 && z < hi_z + 10.0 {
                continue;
            }
            let y = height(x, z);
            if y > 40.0 {
                continue;
            }
            let tall = 10.0 + 8.0 * r(4);
            tree(
                &mut trees, commands, meshes, materials, arena.id, palette, root, x, y, z, tall,
            );
        }
    }
}

#[cfg(test)]
mod bend_tests {
    use super::*;

    /// The colour that follows the land's contours is only worth having if
    /// the bend it reads *varies*: the first scaling was ten times too strong
    /// and sat at one or minus one nearly everywhere, which tints all the land
    /// alike. Across every place in the valley, most ground must be gently
    /// bent and only the sharpest crests and hollows near the ends.
    #[test]
    fn the_land_bends_by_degrees() {
        let atlas = sim::atlas::valley();
        let h = |x: f32, z: f32| f(atlas.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
        let mut bends = vec![];
        // The pit and the table mountain are sheer on purpose, and a range is
        // the land of the reach it stands in, sampled already.
        let sheer = |id: sim::arena::ArenaId| {
            id == sim::arena::ArenaId::DEEP
                || id == sim::arena::ArenaId::HIGH_PLANE
                || sim::valley::ranges::of(id).is_some()
        };
        for p in atlas.places.iter().filter(|p| !sheer(p.arena)) {
            let (cx, cz) = (
                f(p.lo.0) * 0.5 + f(p.hi.0) * 0.5,
                f(p.lo.1) * 0.5 + f(p.hi.1) * 0.5,
            );
            for i in -12..12 {
                for j in -12..12 {
                    let (x, z) = (cx + i as f32 * 13.0, cz + j as f32 * 13.0);
                    // Nor round their edges, from a neighbour's samples.
                    let edge = atlas
                        .places
                        .iter()
                        .filter(|q| {
                            q.arena == sim::arena::ArenaId::DEEP
                                || q.arena == sim::arena::ArenaId::HIGH_PLANE
                        })
                        .any(|q| q.holds_within(fx(x), fx(z), fx(60.0)));
                    // Nor the Sleeper's hollow, whose flanks are a beast's,
                    // sheer on purpose too (`sim::valley::dragon`).
                    let slept = sim::valley::dragon::here(fx(x), fx(z), sim::Fx::from_int(1000))
                        .carve
                        .raw()
                        > 0;
                    if !edge && !slept {
                        bends.push(bend(&h, x, z));
                    }
                }
            }
        }
        bends.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        let q = |t: f32| bends[((bends.len() - 1) as f32 * t) as usize].abs();
        assert!(q(0.5) < 0.35, "the middle of the land bends {}", q(0.5));
        assert!(q(0.95) > 0.3, "the sharpest bends only reach {}", q(0.95));
        assert!(q(0.99) < 0.99, "the bend is pinned at its end: {}", q(0.99));
    }
}
