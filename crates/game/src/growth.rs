//! **What grows on the Underfall's ground, drawn by distance**
//! (`sim::underfall::growth`): the table's trees, bushes, reeds, sedge, stones
//! and wood, built a chunk at a time into one mesh each and loaded while the
//! camera is within reach of them, as the stream loads boxes and land.
//!
//! Two layers, because they are seen from different distances and cost
//! differently:
//!
//! - **the trees**, in chunks of [`TREE_CHUNK`] metres, reached to [`TREE_REACH`]
//!   (they are landmarks, and cast shadows);
//! - **the low growth** -- bushes, reeds, sedge, stones, branches, fallen wood --
//!   in chunks of [`LOW_CHUNK`], reached to [`LOW_REACH`], casting no shadow.
//!
//! The boulders and the big logs a body collides with are not here: they are
//! drawn from their solids (`arenas::solid_mesh`), as the cover's are, and a
//! trunk is drawn here and not from its solid.
//!
//! Which entry is in which chunk is worked out once, from the table. A pass
//! builds the nearest wanted chunks first, at most [`PER_FRAME`] a frame and
//! within the stream's time budget; the opening builds the lot.

use std::collections::HashMap;

use bevy::prelude::*;
use sim::underfall::growth::{self, Kind};

use crate::forms::Kit;
use crate::paint::Paint;
use crate::stream::{Pace, drawn_only};

/// **Two forms of everything that is seen far off** (2026-12-09, measured
/// in docs/world/ground/cover-budget.md: the growth added 15-24 % to a frame,
/// all of it vertices, 400,000 of trees and 515,000 of bushes and reeds):
/// the near form (`forms::growth::draw`) within [`TREE_NEAR`] / [`LOW_NEAR`],
/// a far form of a fifth of the vertices (`forms::growth::draw_far`: a crown
/// of two lumps on a thin trunk, two cones; one lump for a bush; three
/// stalks for a clump) beyond. The two overlap by a band, so nothing is
/// missing at the hand-over: the far form is drawn from [`TREE_FAR_FROM`], the
/// near form until [`TREE_NEAR`], and a tree is in both between.
/// A tree chunk's side, and how far from the camera trees are drawn.
const TREE_CHUNK: i32 = 48;
const TREE_REACH: f32 = 420.0;
const TREE_NEAR: f32 = 175.0;
const TREE_FAR_FROM: f32 = 150.0;
/// A low chunk's side, and how far from the camera the low growth is drawn.
const LOW_CHUNK: i32 = 24;
const LOW_REACH: f32 = 130.0;
const LOW_NEAR: f32 = 50.0;
const LOW_FAR_FROM: f32 = 40.0;
/// How much further than the band a chunk is kept.
const SLACK: f32 = 20.0;
/// Chunks built a frame, after the opening.
const PER_FRAME: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Layer {
    /// Trees as they are, near.
    Trees,
    /// Trees as a crown and a trunk, far.
    TreesFar,
    /// Bushes, reeds, sedge, stones and wood as they are, near.
    Low,
    /// Bushes, reeds and sedge as one lump or a few stalks, far.
    LowFar,
}

impl Layer {
    fn side(self) -> i32 {
        match self {
            Layer::Trees | Layer::TreesFar => TREE_CHUNK,
            Layer::Low | Layer::LowFar => LOW_CHUNK,
        }
    }

    /// From how far to how far from the camera this layer is drawn.
    fn band(self) -> (f32, f32) {
        match self {
            Layer::Trees => (0.0, TREE_NEAR),
            Layer::TreesFar => (TREE_FAR_FROM, TREE_REACH),
            Layer::Low => (0.0, LOW_NEAR),
            Layer::LowFar => (LOW_FAR_FROM, LOW_REACH),
        }
    }

    fn far(self) -> bool {
        matches!(self, Layer::TreesFar | Layer::LowFar)
    }

    /// Whether a chunk this far (nearest, farthest point) is in the band, as
    /// loaded and as kept.
    fn wants(self, near: f32, far: f32) -> bool {
        let (from, to) = self.band();
        near <= to && far >= from
    }

    fn keeps(self, near: f32, far: f32) -> bool {
        let (from, to) = self.band();
        near <= to + SLACK && far >= from - SLACK
    }

    fn has(self, k: &growth::Plant) -> bool {
        match self {
            Layer::Trees | Layer::TreesFar => k.kind == Kind::Tree,
            // A log that collides is drawn from its solid.
            Layer::Low => !matches!(k.kind, Kind::Tree | Kind::Boulder) && !k.hard,
            // Only what is big enough to be seen from 40 m.
            Layer::LowFar => matches!(k.kind, Kind::Bush | Kind::Reed | Kind::Sedge),
        }
    }
}

/// What is drawn of the table, and which entries each chunk holds.
#[derive(Default)]
pub struct Layers {
    /// The table's entries by chunk, made the first time it is asked.
    index: HashMap<(Layer, i32, i32), Vec<u32>>,
    made: bool,
    /// The chunks drawn.
    drawn: HashMap<(Layer, i32, i32), Entity>,
    /// Vertices built so far, by layer (trees, low): for the log.
    pub verts: [usize; 4],
}

/// The chunk a map point (metres) is in.
fn chunk_of(layer: Layer, x: f32, z: f32) -> (i32, i32) {
    let s = layer.side() as f32;
    ((x / s).floor() as i32, (z / s).floor() as i32)
}

/// The flat distances from `at` to the nearest and the farthest point of a
/// chunk, metres.
fn distances(layer: Layer, c: (i32, i32), at: Vec3) -> (f32, f32) {
    let s = layer.side() as f32;
    let (x0, z0) = (c.0 as f32 * s, c.1 as f32 * s);
    let dx = (x0 - at.x).max(at.x - (x0 + s)).max(0.0);
    let dz = (z0 - at.z).max(at.z - (z0 + s)).max(0.0);
    let fx = (x0 - at.x).abs().max((x0 + s - at.x).abs());
    let fz = (z0 - at.z).abs().max((z0 + s - at.z).abs());
    ((dx * dx + dz * dz).sqrt(), (fx * fx + fz * fz).sqrt())
}

fn make_index(l: &mut Layers) {
    l.made = true;
    for (i, p) in growth::table().iter().enumerate() {
        for layer in [Layer::Trees, Layer::TreesFar, Layer::Low, Layer::LowFar] {
            if layer.has(p) {
                let c = chunk_of(layer, p.x as f32 / 100.0, p.z as f32 / 100.0);
                l.index.entry((layer, c.0, c.1)).or_default().push(i as u32);
            }
        }
    }
}

/// **Load and drop the growth round the camera.** `at` is the camera on the
/// map, metres; true if more wait to be built. Only for the Underfall.
#[allow(clippy::too_many_arguments)]
pub fn update(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    l: &mut Layers,
    root: Entity,
    white: &Handle<Paint>,
    at: Vec3,
    started: &bevy::platform::time::Instant,
    pace: Pace,
    budget_ms: f32,
) -> bool {
    if !l.made {
        make_index(l);
    }
    // Drop what is out of reach.
    let gone: Vec<(Layer, i32, i32)> = l
        .drawn
        .keys()
        .copied()
        .filter(|&(layer, cx, cz)| {
            let (near, far) = distances(layer, (cx, cz), at);
            !layer.keeps(near, far)
        })
        .collect();
    for k in gone {
        if let Some(e) = l.drawn.remove(&k) {
            commands.entity(e).despawn();
        }
    }
    // What is wanted and not drawn, nearest first.
    let mut wanted: Vec<(f32, (Layer, i32, i32))> = l
        .index
        .keys()
        .filter(|k| !l.drawn.contains_key(k))
        .filter_map(|&(layer, cx, cz)| {
            let (near, far) = distances(layer, (cx, cz), at);
            layer.wants(near, far).then_some((near, (layer, cx, cz)))
        })
        .collect();
    wanted.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then((a.1.1, a.1.2).cmp(&(b.1.1, b.1.2)))
    });
    let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
    let table = growth::table();
    let mut behind = false;
    for (n, &(_, key)) in wanted.iter().enumerate() {
        let opening = pace.tiles == usize::MAX;
        if !opening
            && (n >= PER_FRAME || (n > 0 && started.elapsed().as_secs_f32() * 1000.0 > budget_ms))
        {
            behind = true;
            break;
        }
        let (layer, cx, cz) = key;
        let s = layer.side() as f32;
        let origin = Vec3::new(cx as f32 * s, 0.0, cz as f32 * s);
        let mut kit = Kit::new();
        for &i in &l.index[&key] {
            if layer.far() {
                crate::forms::growth::draw_far(&mut kit, origin, &table[i as usize], &palette);
            } else {
                crate::forms::growth::draw(&mut kit, origin, &table[i as usize], &palette);
            }
        }
        let mut mesh = kit.build();
        l.verts[layer as usize] += mesh.count_vertices();
        let aabb = bevy::render::mesh::MeshAabb::compute_aabb(&mesh).unwrap_or_default();
        mesh = drawn_only(mesh);
        let mut e = commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(white.clone()),
            aabb,
            Transform::from_translation(origin),
            Visibility::default(),
            ChildOf(root),
            Name::new(match layer {
                Layer::Trees => "growth: trees",
                Layer::TreesFar => "growth: far trees",
                Layer::Low => "growth: low",
                Layer::LowFar => "growth: far low",
            }),
        ));
        // Only the near trees cast into the sun's maps: the still world's map
        // is 400 m across and the far ones are in the haze.
        if layer != Layer::Trees {
            e.insert(bevy::pbr::NotShadowCaster);
        }
        l.drawn.insert(key, e.id());
    }
    behind
}
