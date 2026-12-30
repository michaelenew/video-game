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
use crate::paint::{Paint, Sway};
use crate::stream::{Pace, drawn_only};
use crate::window::{Ghost, Windows};

/// **Two forms of everything that is seen far off** (2026-12-09, measured
/// in docs/world/ground/cover-budget.md: the growth added 15-24 % to a frame,
/// all of it vertices, 400,000 of trees and 515,000 of bushes and reeds):
/// the near form (`forms::growth::draw`) and a far form
/// (`forms::growth::draw_far`) that is **the same plant with a fifth of the
/// clumps and no limbs**: a tree is its habit's crown as five lumps on a
/// thin trunk, a conifer five drooping tiers, a bush three lumps, a clump of
/// reeds three stalks. Trees are smooth, shared-vertex shapes
/// (`forms::growth::shapes`), so the far form is about 100 vertices and the
/// near one 400 to 800 -- both under what the flat-shaded forms cost.
///
/// **A plant is drawn once, in one form**: the chunks of the two forms overlap
/// by the fade's band ([`TREE_FADE`], [`LOW_FADE`]), and within it each
/// *plant's own* distance from the camera, read in the vertex stage
/// (`cover.wgsl`, `Sway::TreeNear` and the rest), switches forms at a
/// distance derived from the world centre. The near and far tiles can
/// have different origins. Each vertex carries its local centre in UV. A chunk is
/// loaded or dropped by its nearest and farthest points as the band asks.
/// A tree chunk's side, and how far from the camera trees are drawn.
const TREE_CHUNK: i32 = 32;
const TREE_REACH: f32 = 420.0;
/// Where a tree's near form is gone and its far form whole, metres from the
/// camera: `cover.wgsl`'s `TREE_FADE`, which a test holds the same.
pub const TREE_FADE: (f32, f32) = (90.0, 110.0);
/// A low chunk's side, and how far from the camera the low growth is drawn.
const LOW_CHUNK: i32 = 24;
const LOW_REACH: f32 = 130.0;
const FINE_REACH: f32 = 75.0;
pub const LOW_FADE: (f32, f32) = (28.0, 36.0);
/// How much further than the band a chunk is kept.
const SLACK: f32 = 20.0;
/// Chunks built a frame, after the opening.
const PER_FRAME: usize = 3;
/// The bowl's far trees are seen across it, a kilometre and more, and stand
/// thin on the ground: drawn that far, in bigger chunks.
const BOWL_REACH: f32 = 1500.0;
const BOWL_CHUNK: i32 = 96;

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
    /// Stones and sticks, far: little more than specks past 70 m, so they
    /// are drawn to 75 m only.
    FineFar,
}

impl Layer {
    fn side(self, bowl: bool) -> i32 {
        match self {
            Layer::TreesFar if bowl => BOWL_CHUNK,
            Layer::Trees | Layer::TreesFar => TREE_CHUNK,
            Layer::Low | Layer::LowFar | Layer::FineFar => LOW_CHUNK,
        }
    }

    /// From how far to how far from the camera this layer is drawn.
    fn band(self, bowl: bool) -> (f32, f32) {
        match self {
            Layer::TreesFar if bowl => (TREE_FADE.0, BOWL_REACH),
            Layer::Trees => (0.0, TREE_FADE.1),
            Layer::TreesFar => (TREE_FADE.0, TREE_REACH),
            Layer::Low => (0.0, LOW_FADE.1),
            Layer::LowFar => (LOW_FADE.0, LOW_REACH),
            Layer::FineFar => (LOW_FADE.0, FINE_REACH),
        }
    }

    /// Which of the four materials draws this layer.
    fn paint(self) -> usize {
        match self {
            Layer::Trees => 0,
            Layer::TreesFar => 1,
            Layer::Low => 2,
            Layer::LowFar | Layer::FineFar => 3,
        }
    }

    fn far(self) -> bool {
        matches!(self, Layer::TreesFar | Layer::LowFar | Layer::FineFar)
    }

    /// Whether a chunk this far (nearest, farthest point) is in the band, as
    /// loaded and as kept.
    fn wants(self, near: f32, far: f32, bowl: bool) -> bool {
        let (from, to) = self.band(bowl);
        near <= to && far >= from
    }

    fn keeps(self, near: f32, far: f32, bowl: bool) -> bool {
        let (from, to) = self.band(bowl);
        near <= to + SLACK && far >= from - SLACK
    }

    fn has(self, k: &growth::Plant) -> bool {
        match self {
            Layer::Trees | Layer::TreesFar => k.kind == Kind::Tree,
            // A log that collides is drawn from its solid.
            Layer::Low => !matches!(k.kind, Kind::Tree | Kind::Boulder) && !k.hard,
            // Everything low that is not a boulder or a trunk: the stones,
            // sticks and logs keep their old reach, in a far form that is
            // little or no different (`draw_far`).
            Layer::LowFar => {
                !matches!(
                    k.kind,
                    Kind::Tree | Kind::Boulder | Kind::Scree | Kind::Deadwood
                ) && !k.hard
            }
            Layer::FineFar => matches!(k.kind, Kind::Scree | Kind::Deadwood) && !k.hard,
        }
    }
}

impl Layers {
    /// Vertices resident, by layer (near trees, far trees, near low, far low).
    pub fn vertices(&self) -> [usize; 5] {
        let mut v = [0; 5];
        for (&(layer, ..), &(_, n)) in &self.drawn {
            v[layer as usize] += n;
        }
        v
    }
}

/// What is drawn of the table, and which entries each chunk holds.
#[derive(Default)]
pub struct Layers {
    /// The table's entries by chunk, made the first time it is asked.
    index: HashMap<(Layer, i32, i32), Vec<u32>>,
    made: bool,
    /// The chunks drawn, and the vertices in each.
    drawn: HashMap<(Layer, i32, i32), (Entity, usize)>,
    /// One material a layer, and its ghost: the vertex stage that hands the
    /// forms over, with a window cut in it (`crate::window`) and the see-through
    /// wood drawn over the window.
    paints: Option<[(Handle<Paint>, Handle<Paint>); 4]>,
    /// The bowl's own table (`crate::bowl_trees`), for the bowl's layers.
    own: Option<Vec<growth::Plant>>,
    /// Keep its crowns low in contrast: each colour drawn this far toward the
    /// turf's (the camp's, which stand behind the yard's targets).
    quiet: f32,
}

impl Layers {
    /// The layers of the bowl over the pit: its own table, under its day.
    pub fn bowl(table: Vec<growth::Plant>) -> Self {
        Layers {
            own: Some(table),
            ..Default::default()
        }
    }

    /// The camp's trees: the bowl's forms, quieter.
    pub fn camp(table: Vec<growth::Plant>) -> Self {
        Layers {
            quiet: 0.35,
            ..Layers::bowl(table)
        }
    }

    /// Let go of every chunk drawn.
    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, (e, _)) in self.drawn.drain() {
            commands.entity(e).despawn();
        }
    }

    /// Whether these are the bowl's.
    pub fn of_bowl(&self) -> bool {
        self.own.is_some()
    }
}

/// The chunk a map point (metres) is in.
fn chunk_of(layer: Layer, x: f32, z: f32, bowl: bool) -> (i32, i32) {
    let s = layer.side(bowl) as f32;
    ((x / s).floor() as i32, (z / s).floor() as i32)
}

/// The flat distances from `at` to the nearest and the farthest point of a
/// chunk, metres.
fn distances(layer: Layer, c: (i32, i32), at: Vec3, bowl: bool) -> (f32, f32) {
    let s = layer.side(bowl) as f32;
    let (x0, z0) = (c.0 as f32 * s, c.1 as f32 * s);
    let dx = (x0 - at.x).max(at.x - (x0 + s)).max(0.0);
    let dz = (z0 - at.z).max(at.z - (z0 + s)).max(0.0);
    let fx = (x0 - at.x).abs().max((x0 + s - at.x).abs());
    let fz = (z0 - at.z).abs().max((z0 + s - at.z).abs());
    ((dx * dx + dz * dz).sqrt(), (fx * fx + fz * fz).sqrt())
}

fn make_index(l: &mut Layers) {
    l.made = true;
    let bowl = l.of_bowl();
    let table = match &l.own {
        Some(own) => &own[..],
        None => growth::drawn(),
    };
    for (i, p) in table.iter().enumerate() {
        for layer in [
            Layer::Trees,
            Layer::TreesFar,
            Layer::Low,
            Layer::LowFar,
            Layer::FineFar,
        ] {
            if layer.has(p) {
                let c = chunk_of(layer, p.x as f32 / 100.0, p.z as f32 / 100.0, bowl);
                l.index.entry((layer, c.0, c.1)).or_default().push(i as u32);
            }
        }
    }
}

/// How far a plant's crown may reach past the edge of the chunk it stands
/// in, metres: the ghost's footprint is padded by it (`Ghost::over`).
const OVERHANG: f32 = 8.0;

/// **Load and drop the growth round the camera.** `at` is the camera on the
/// map, metres; true if more wait to be built. Only for the Underfall.
#[allow(clippy::too_many_arguments)]
pub fn update(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    l: &mut Layers,
    root: Entity,
    paints: &mut Assets<Paint>,
    windows: &mut Windows,
    at: Vec3,
    started: &bevy::platform::time::Instant,
    pace: Pace,
    budget_ms: f32,
) -> bool {
    if !l.made {
        make_index(l);
    }
    let bowl = l.of_bowl();
    // Drop what is out of reach.
    let gone: Vec<(Layer, i32, i32)> = l
        .drawn
        .keys()
        .copied()
        .filter(|&(layer, cx, cz)| {
            let (near, far) = distances(layer, (cx, cz), at, bowl);
            !layer.keeps(near, far, bowl)
        })
        .collect();
    for k in gone {
        if let Some((e, _)) = l.drawn.remove(&k) {
            commands.entity(e).despawn();
        }
    }
    // What is wanted and not drawn, nearest first.
    let mut wanted: Vec<(f32, (Layer, i32, i32))> = l
        .index
        .keys()
        .filter(|k| !l.drawn.contains_key(k))
        .filter_map(|&(layer, cx, cz)| {
            let (near, far) = distances(layer, (cx, cz), at, bowl);
            layer
                .wants(near, far, bowl)
                .then_some((near, (layer, cx, cz)))
        })
        .collect();
    wanted.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then((a.1.1, a.1.2).cmp(&(b.1.1, b.1.2)))
    });
    // Every plant is a window in the way of the camera (`crate::window`): what
    // stands between the eye and the fighter is cut out of the picture and
    // drawn see-through over the cut, as the boxes and the giants are.
    let handles = l
        .paints
        .get_or_insert_with(|| {
            [Sway::TreeNear, Sway::TreeFar, Sway::LowNear, Sway::LowFar].map(|sway| {
                windows.kept(
                    paints,
                    Paint {
                        sway,
                        ..Paint::white()
                    },
                )
            })
        })
        .clone();
    let palette = if bowl {
        look::palette::Palette::under(&look::skies::bowl().resolved())
    } else {
        look::palette::of(sim::arena::ArenaId::UNDERFALL)
    };
    let table = match &l.own {
        Some(own) => &own[..],
        None => growth::drawn(),
    };
    let mut behind = false;
    for (n, &(_, key)) in wanted.iter().enumerate() {
        let opening = pace.tiles == usize::MAX;
        let budget_ms = if opening { pace.ms } else { budget_ms };
        if (!opening && n >= PER_FRAME)
            || (n > 0 && started.elapsed().as_secs_f32() * 1000.0 > budget_ms)
        {
            behind = true;
            break;
        }
        let (layer, cx, cz) = key;
        let s = layer.side(bowl) as f32;
        let origin = Vec3::new(cx as f32 * s, 0.0, cz as f32 * s);
        let mut kit = Kit::new();
        // Where each plant's vertices end, and its centre: what the vertex
        // stage hands the forms over by.
        let mut plants: Vec<(usize, [f32; 2])> = Vec::new();
        for &i in &l.index[&key] {
            let pl = &table[i as usize];
            if bowl && pl.kind == Kind::Tree {
                crate::forms::growth::trees::bowl_tree(
                    &mut kit,
                    origin,
                    pl,
                    &palette,
                    !layer.far(),
                );
            } else if layer.far() {
                crate::forms::growth::draw_far(&mut kit, origin, pl, &palette);
            } else {
                crate::forms::growth::draw(&mut kit, origin, pl, &palette);
            }
            if l.quiet > 0.0 {
                let from = plants.last().map_or(0, |p: &(usize, [f32; 2])| p.0);
                let turf = look::tint::linear(look::bowl::MEADOW);
                let k = l.quiet;
                kit.repaint(from, |_, c| {
                    let mix = |i: usize| c[i] + (turf[i] - c[i]) * k;
                    [mix(0), mix(1), mix(2), c[3]]
                });
            }
            // The bowl's stones are its walls' grey.
            if bowl && pl.kind == Kind::Scree {
                let from = plants.last().map_or(0, |p: &(usize, [f32; 2])| p.0);
                kit.repaint(from, crate::bowl_ground::grey);
            }
            plants.push((
                kit.len(),
                [
                    pl.x as f32 / 100.0 - origin.x,
                    pl.z as f32 / 100.0 - origin.z,
                ],
            ));
        }
        let mut mesh = kit.build();
        let vertices = mesh.count_vertices();
        let aabb = bevy::render::mesh::MeshAabb::compute_aabb(&mesh).unwrap_or_default();
        let mut centre: Vec<[f32; 2]> = Vec::with_capacity(vertices);
        let mut k = 0;
        for v in 0..vertices {
            while v >= plants[k].0 {
                k += 1;
            }
            centre.push(plants[k].1);
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, centre);
        mesh = drawn_only(mesh);
        let mesh = meshes.add(mesh);
        let (solid, ghost) = handles[layer.paint()].clone();
        let mut e = commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(solid),
            aabb,
            Transform::from_translation(origin),
            Visibility::default(),
            ChildOf(root),
            Name::new(match layer {
                Layer::Trees => "growth: trees",
                Layer::TreesFar => "growth: far trees",
                Layer::Low => "growth: low",
                Layer::LowFar => "growth: far low",
                Layer::FineFar => "growth: far stones and sticks",
            }),
        ));
        // Only the near trees cast into the sun's maps: the still world's map
        // is 400 m across and the far ones are in the haze.
        if layer != Layer::Trees {
            e.insert(bevy::pbr::NotShadowCaster);
        }
        let windy = bowl && layer == Layer::Trees;
        if windy {
            e.insert((bevy::render::mesh::MeshTag(0), crate::cover::Swaying));
        }
        let id = e.id();
        // The same chunk again, see-through, over its window: shown only while
        // the line from the eye to the fighter comes near the chunk
        // (`Ghost`, `window::follow`). A child, so it goes with the chunk.
        let mut ghost = commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(ghost),
            Transform::default(),
            Visibility::Hidden,
            bevy::pbr::NotShadowCaster,
            // Padded by a crown's overhang: a crown leaning past the chunk's
            // edge is cut by the window too, and must not be cut without its
            // ghost.
            Ghost::over(
                origin - Vec3::new(OVERHANG, 0.0, OVERHANG),
                origin + Vec3::new(s + OVERHANG, 0.0, s + OVERHANG),
            ),
            ChildOf(id),
        ));
        if windy {
            ghost.insert((bevy::render::mesh::MeshTag(0), crate::cover::Swaying));
        }
        l.drawn.insert(key, (id, vertices));
    }
    behind
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The vertex stage's hand-over distances are this module's.
    #[test]
    fn the_shader_hands_over_where_the_layers_do() {
        let wgsl = include_str!("cover.wgsl");
        for (name, v) in [("TREE_FADE", TREE_FADE), ("LOW_FADE", LOW_FADE)] {
            let want = format!(
                "const {name}: vec2<f32> = vec2<f32>({:.1}, {:.1});",
                v.0, v.1
            );
            assert!(wgsl.contains(&want), "cover.wgsl's {name}: {want}");
        }
    }
}
