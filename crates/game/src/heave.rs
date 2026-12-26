//! **Broken ground, drawn** (`sim::heave`,
//! `docs/design/exploration/0046_ground_that_breaks.md`): the plates a
//! burrower pushes up, their tops and the earth down their sides.
//!
//! The shapes and every height are `view::heave`'s; the colours are the
//! land's and `look::Palette::cut_earth`. This is the Bevy half.
//!
//! - **The land is cut once a tile.** A tile any moving plate reaches is
//!   built by the stream from [`Broken::ground_mesh`] instead: only the
//!   cells that never move. The plates cover the rest from the start, flat,
//!   in the land's own colour, so nothing changes until one lifts.
//! - **A mesh a stretch of line**, made when the line is first seen and
//!   written over in place only while something in it moves.
//! - **The plates cast and take shadows as anything that moves does**: they
//!   hang off a root of their own, not the map's, so `crate::still` does not
//!   bake them into the still world's map.
//!
//! Ground cover is not drawn on broken ground: the High Plane, where the one
//! line is, has none. A line through cover would have to hide it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::primitives::Aabb;
use bevy::render::render_asset::RenderAssetUsages;
use look::palette::Cut;
use sim::Fx;
use sim::arena::ArenaId;
use sim::atlas::{Atlas, TILE_M};
use view::heave::{Lifts, Part, Plan, Sheet};

use crate::land::{ground_at, ground_colour, ground_stroke, lay_strokes, palette_at};
use crate::paint::Paint;
use crate::stream::Stream;

/// The furthest under and over the still ground a plate is drawn, in metres:
/// the bounds a mesh is culled by.
const DEEPEST: f32 = 12.0;
const HIGHEST: f32 = 30.0;

fn fx(v: f32) -> Fx {
    Fx::from_raw((v as f64 * 65536.0) as i32)
}

/// The still ground's height at a map point.
fn still(atlas: &Atlas, x: f32, z: f32) -> f32 {
    atlas
        .relief_at(sim::atlas::lower_land(fx(x), fx(z)))
        .to_f32_for_render()
}

/// The colour of the ground where it lay, as the land's own mesh has it.
fn grass(
    atlas: &Atlas,
    palettes: &mut HashMap<ArenaId, look::Palette>,
    x: f32,
    z: f32,
) -> [f32; 3] {
    let steepest = sim::tuning::terrain_steepest().to_f32_for_render();
    let (m, rise, path) = ground_at(atlas, x, z, 0.0, steepest);
    let palette = palette_at(atlas, x, z, palettes);
    ground_colour(&palette, m, 0.0, steepest, rise, path, x, z)
}

/// The brush's strokes on a painted look, on grass as the land lays them.
fn strokes(atlas: &Atlas, mesh: &mut Mesh, x0: f32, z0: f32) {
    let steepest = sim::tuning::terrain_steepest().to_f32_for_render();
    let height = |x: f32, z: f32| still(atlas, x, z);
    lay_strokes(mesh, x0, z0, &height, &|x, z, slope| {
        let m = ground_at(atlas, x, z, slope, steepest).0;
        ([0.0, 0.0], ground_stroke(m, slope > steepest))
    });
}

/// **What the world's line will move**: kept by the stream, which builds the
/// cut ground by it.
pub struct Broken {
    pub plan: Plan,
    /// The tiles of land any moving plate reaches.
    pub tiles: HashSet<(i32, i32)>,
}

impl Broken {
    pub fn new(line: u8) -> Arc<Broken> {
        let plan = Plan::new(line);
        let tiles = plan.tiles(TILE_M as f64);
        Arc::new(Broken { plan, tiles })
    }

    /// **A tile's still ground**, relative to its corner: what the land's
    /// mesh of it is, less every cell that moves.
    pub fn ground_mesh(
        &self,
        atlas: &Atlas,
        t: (i32, i32),
        palettes: &mut HashMap<ArenaId, look::Palette>,
    ) -> Mesh {
        let size = TILE_M as f32;
        let (x0, z0) = (t.0 as f32 * size, t.1 as f32 * size);
        let (flat, indices) = self.plan.still_ground(t, TILE_M as f64);
        let positions: Vec<[f32; 3]> = flat
            .iter()
            .map(|&[x, z]| [x - x0, still(atlas, x, z), z - z0])
            .collect();
        let colours: Vec<[f32; 4]> = flat
            .iter()
            .map(|&[x, z]| {
                let c = look::tint::linear(grass(atlas, palettes, x, z));
                [c[0], c[1], c[2], 1.0]
            })
            .collect();
        let normals: Vec<[f32; 3]> = flat
            .iter()
            .map(|&[x, z]| crate::land::ground_normal(atlas, x, z).0)
            .collect();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices));
        strokes(atlas, &mut mesh, x0, z0);
        mesh
    }
}

/// One stretch as it is drawn.
struct Drawn {
    sheet: Sheet,
    mesh: Handle<Mesh>,
    corner: [f32; 3],
    /// The still ground under each vertex.
    ground: Vec<f32>,
    /// How many of its plates had begun when it was last written, and
    /// whether any was still moving.
    last: Option<(usize, bool)>,
    /// What a hole does at each corner, as last written, and how bare its
    /// colours have it.
    dug: Vec<sim::heave::Dug>,
    bared: Vec<f32>,
    /// The box of the map it covers.
    span: ([f32; 2], [f32; 2]),
}

#[derive(Resource, Default)]
struct Plates {
    /// What the sheets were made from.
    of: Option<Arc<Broken>>,
    root: Option<Entity>,
    sheets: Vec<Drawn>,
    lifts: Lifts,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    /// The record as it was when nothing was moving any more: until it changes
    /// there is nothing to ask and nothing to draw again.
    quiet: Option<sim::heave::Heave>,
    /// For `--profile`: rebuilds, their time and the longest.
    cost: (u32, f64, f64),
}

pub struct HeavePlugin;

impl Plugin for HeavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Plates>()
            .add_systems(Update, draw.after(crate::stream::stream));
    }
}

/// The colour of one vertex: the grass it was on top -- or the earth, by how
/// `bare` a hole has left it -- and down a side the earth by its depth, a
/// little different from one point to the next.
fn colour(
    atlas: &Atlas,
    palettes: &mut HashMap<ArenaId, look::Palette>,
    part: Part,
    [x, z]: [f32; 2],
    bare: f32,
) -> [f32; 4] {
    let rgb = match part {
        Part::Top { .. } if bare > 0.0 => {
            let g = grass(atlas, palettes, x, z);
            let e = palette_at(atlas, x, z, palettes).cut_earth(Cut::Earth);
            std::array::from_fn(|k| g[k] + (e[k] - g[k]) * bare)
        }
        Part::Top { .. } => grass(atlas, palettes, x, z),
        Part::Side { row, .. } => {
            let down = match row {
                0 | 1 => Cut::Topsoil,
                2 | 3 => Cut::Earth,
                _ => Cut::Stone,
            };
            let c = palette_at(atlas, x, z, palettes).cut_earth(down);
            // Over a metre and more, so it mottles rather than stripes.
            let seed = (x / 1.7).round() as i32 as u32;
            let at = (z / 1.7).round() as i32 as u32;
            let k = 0.92 + 0.16 * crate::shapes::hash01(seed, at, row as u32);
            [c[0] * k, c[1] * k, c[2] * k]
        }
    };
    let c = look::tint::linear(rgb);
    [c[0], c[1], c[2], 1.0]
}

fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paint: &Handle<Paint>,
    atlas: &Atlas,
    root: Entity,
    plan: &Plan,
) -> Vec<Drawn> {
    let mut palettes = HashMap::new();
    plan.stretches
        .iter()
        .map(|cells| {
            let sheet = Sheet::new(plan, cells);
            let ground: Vec<f32> = sheet
                .flat
                .iter()
                .map(|&[x, z]| still(atlas, x, z))
                .collect();
            let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
            for &p in &sheet.flat {
                lo = lo.min(Vec2::from(p));
                hi = hi.max(Vec2::from(p));
            }
            let base = ground.first().copied().unwrap_or(0.0);
            let corner = [lo.x, base, lo.y];
            let colours: Vec<[f32; 4]> = sheet
                .flat
                .iter()
                .zip(&sheet.parts)
                .map(|(&at, &part)| colour(atlas, &mut palettes, part, at, 0.0))
                .collect();
            let positions: Vec<[f32; 3]> = sheet
                .flat
                .iter()
                .zip(&ground)
                .map(|(&[x, z], &y)| [x - lo.x, y - base, z - lo.y])
                .collect();
            let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
            .with_inserted_indices(Indices::U32(sheet.indices.clone()));
            strokes(atlas, &mut mesh, corner[0], corner[2]);
            let mesh = meshes.add(mesh);
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Transform::from_translation(Vec3::from(corner)),
                // Given, because a mesh's own bounds are read once and this
                // one's vertices move.
                Aabb::from_min_max(
                    Vec3::new(0.0, -DEEPEST, 0.0),
                    Vec3::new(hi.x - lo.x, HIGHEST, hi.y - lo.y),
                ),
                ChildOf(root),
            ));
            Drawn {
                sheet,
                mesh,
                corner,
                ground,
                last: None,
                dug: Vec::new(),
                bared: Vec::new(),
                span: (lo.into(), hi.into()),
            }
        })
        .collect()
}

/// **Draw the plates where they are** between the last two simulated frames.
/// Nothing at all while the world has no line.
fn draw(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    stream: Res<Stream>,
    mut st: ResMut<Plates>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let now = stream.broken();
    let same = match (&st.of, now) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    };
    if !same {
        if let Some(root) = st.root.take() {
            commands.entity(root).despawn();
        }
        st.sheets.clear();
        st.of = None;
        st.quiet = None;
    }
    let (Some(broken), Some(origin)) = (now.cloned(), stream.origin()) else {
        return;
    };
    let w = &sim.cur;
    let atlas = sim::atlas::of(w.arena);
    let root = match st.root {
        Some(root) => root,
        None => {
            let root = commands
                .spawn((
                    Transform::from_translation(-origin),
                    Visibility::default(),
                    Name::new("broken ground"),
                ))
                .id();
            // As the land under it: seen from either side.
            let paint = paints.add(Paint {
                two_sided: true,
                ..Paint::white()
            });
            st.sheets = build(
                &mut commands,
                &mut meshes,
                &paint,
                atlas,
                root,
                &broken.plan,
            );
            st.root = Some(root);
            st.of = Some(broken.clone());
            return;
        }
    };
    commands
        .entity(root)
        .insert(Transform::from_translation(-origin));
    let st = &mut *st;
    if st.quiet == Some(w.heave) {
        return;
    }
    st.lifts.ask(
        &broken.plan,
        (sim.prev.heave, sim.prev.frame),
        (w.heave, w.frame),
        sim.clock.alpha(),
    );
    for d in &mut st.sheets {
        let lifts = &st.lifts;
        let begun = d.sheet.plates.iter().filter(|&&k| lifts.begun(k)).count();
        let moving =
            lifts.opening(d.span.0, d.span.1) || d.sheet.plates.iter().any(|&k| lifts.moving(k));
        let was_moving = d.last.is_some_and(|(_, m)| m);
        if !moving && !was_moving && d.last.is_some_and(|(n, _)| n == begun) {
            continue;
        }
        let Some(mesh) = meshes.get_mut(&d.mesh) else {
            continue;
        };
        let started = Instant::now();
        st.positions.resize(d.sheet.flat.len(), [0.0; 3]);
        st.normals.resize(d.sheet.flat.len(), [0.0; 3]);
        d.sheet.raise(
            lifts,
            d.corner,
            &d.ground,
            &mut d.dug,
            &mut st.positions,
            &mut st.normals,
        );
        for (attribute, from) in [
            (Mesh::ATTRIBUTE_POSITION, &st.positions),
            (Mesh::ATTRIBUTE_NORMAL, &st.normals),
        ] {
            if let Some(VertexAttributeValues::Float32x3(to)) = mesh.attribute_mut(attribute) {
                to.copy_from_slice(from);
            }
        }
        // A hole is earth where it was grass from the frame it opens, and a
        // slot from the frame it is dug.
        if lifts.opening(d.span.0, d.span.1)
            && let Some(VertexAttributeValues::Float32x4(to)) =
                mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            let mut palettes = HashMap::new();
            d.bared.resize(d.sheet.flat.len(), 0.0);
            let corners = d.sheet.flat.iter().zip(&d.sheet.parts);
            for (((c, was), dug), (&at, &part)) in
                to.iter_mut().zip(&mut d.bared).zip(&d.dug).zip(corners)
            {
                let bare = 1.0 - dug.keeps.to_f32_for_render();
                if (bare - *was).abs() > 0.02 {
                    *was = bare;
                    *c = colour(atlas, &mut palettes, part, at, bare);
                }
            }
        }
        d.last = Some((begun, moving));
        let us = started.elapsed().as_secs_f64() * 1e6;
        st.cost = (st.cost.0 + 1, st.cost.1 + us, st.cost.2.max(us));
        if st.cost.0 >= 500 {
            if crate::platform::flag("--profile") {
                crate::platform::log(&format!(
                    "heave: {} stretches rewritten, {:.0} us each, worst {:.0}",
                    st.cost.0,
                    st.cost.1 / st.cost.0 as f64,
                    st.cost.2
                ));
            }
            st.cost = (0, 0.0, 0.0);
        }
    }
    // The head stands still and all it raised has come to rest.
    let stands = sim.prev.heave == w.heave;
    let rests = st.sheets.iter().all(|d| d.last.is_some_and(|(_, m)| !m));
    st.quiet = (stands && rests).then_some(w.heave);
}
