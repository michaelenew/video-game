//! **Ground cover, drawn** (`look::cover` decides where and what; this builds
//! it and keeps it): grass, sedge, reeds and flowers on the Underfall's
//! natural ground, as a layer of the picture and no part of the simulation.
//!
//! The budget this is held to is `docs/world/ground/cover-budget.md`. In
//! short:
//!
//! - **Bands by distance.** *Near* (to about 32 m, shrinking into the ground
//!   from 20): real blades, three triangles each, in tufts. *Mid* (13 to
//!   118 m, a tuft three wide cards) is **not drawn** ([`MID_BAND`]): inked by
//!   the outline pass it read as a field of pyramids. *Far*: no geometry at
//!   all -- the ground's own vertex colours carry the value and hue of the
//!   cover ([`far_ground`], read by `land::area_mesh`).
//! - **One mesh a tile a band, one draw each**, placed once when the tile
//!   streams in (`look::cover::place`) and dropped with it, like the land's
//!   own tiles and the brush's strokes. Nothing is built, moved or allocated
//!   in a frame. Bevy culls a tile's mesh by its own bounds, so what is
//!   behind the camera is not drawn.
//! - **Bands never pop.** The vertex stage (`cover.wgsl`) shrinks a blade
//!   into the ground over a stretch of distance and grows the next band's
//!   out of it; a blade shrunk to nothing is culled by the rasteriser.
//! - **The wind is the simulation's frame**: every cover mesh carries a
//!   `MeshTag` the frame number is written to ([`sway`]); the vertex stage
//!   reads it. No wall clock, so a rollback rewinds the wind with the rest.
//!
//! One material a band (`Paint` with a `Sway`): the fragment stage is the
//! ground's, so grass is lit, shadowed and fogged exactly as what it stands
//! on, and a new pipeline is two vertex variants, warmed (`crate::warm`).

use bevy::platform::time::Instant;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use bevy::prelude::*;
use bevy::render::mesh::{MeshTag, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::cover::{self, Band, Field, Ground, Kind, Tuft};
use sim::arena::Material;
use sim::atlas::Atlas;

use crate::paint::{Materials, Paint, Sway};

/// **The mid band is not drawn.** Past the near blades the meadow is the
/// ground's own tint and the brush's strokes: ground-coloured cards, inked
/// by the outline pass (which reads depth and cannot skip a mesh), read as a
/// field of identical green pyramids (terrace_after.png, 2026-12-09). The band's
/// placement, mesh and shader variant stay, off, in case a form that reads as
/// a sward is found.
const MID_BAND: bool = false;

/// A cover mesh, whose `MeshTag` is the wind's clock.
#[derive(Component)]
pub struct Swaying;

/// **The field**, worked out once and shared: the tiles' cover and the far
/// ground's tint ask the same one, so they agree where they meet. A mutex only
/// because a `static` must be `Sync`; everything that asks is on the main
/// thread.
fn field() -> &'static Mutex<Field> {
    static FIELD: OnceLock<Mutex<Field>> = OnceLock::new();
    FIELD.get_or_init(|| Mutex::new(Field::new()))
}

/// Is this the Underfall's map? Cover is the Underfall's, for now: its field
/// is the Underfall's own (`look::cover`).
///
/// Asked of the map in hand, whose first place it is: to compare it with the
/// Underfall's own would build that map, growth and all, for a player who only
/// opened a course (a fifth of its opening, 2026-12-26).
pub fn is_underfall(atlas: &Atlas) -> bool {
    atlas
        .places
        .first()
        .is_some_and(|p| sim::underfall::is(p.arena))
}

/// The land as the placement asks it: heights as drawn, and how deep the
/// water is.
struct Land<'a> {
    atlas: &'a Atlas,
}

fn fx(v: f32) -> sim::Fx {
    sim::Fx::from_raw((v * 65536.0) as i32)
}

impl Ground for Land<'_> {
    fn height(&self, x: f32, z: f32) -> f32 {
        // The surface a plant stands on: the land, or a terrace's top
        // (`growth::height`, centimetres).
        sim::underfall::growth::height((x * 100.0).round() as i32, (z * 100.0).round() as i32)
            as f32
            / 100.0
    }

    fn depth(&self, x: f32, z: f32) -> f32 {
        let Some(land) = self.atlas.land.as_ref() else {
            return 0.0;
        };
        let s = land.sample(fx(x), fx(z));
        s.channel
            .map_or(0.0, |w| w.sub(s.height).to_f32_for_render().max(0.0))
    }
}

/// **The far band**: the ground's own colour at a map point, turned by the
/// field so the distance carries the drifts, the worn ground and the damp
/// without a blade of geometry. For `land::area_mesh`, per vertex, on ground
/// that can grow cover; everything else comes back as it was.
pub fn far_ground(
    atlas: &Atlas,
    palette: &look::Palette,
    rgb: [f32; 3],
    m: Material,
    x: f32,
    z: f32,
) -> [f32; 3] {
    if !matches!(m, Material::Grass | Material::Ground | Material::Peat) || z < 20.0 {
        return rgb;
    }
    let ground = Land { atlas };
    let Ok(f) = field().lock() else {
        return rgb;
    };
    let soil = cover::soil(&f, &ground, x, z);
    let rgb = cover::ground(palette, rgb, &soil, x, z);
    match f.worn(x, z) {
        0.0 => rgb,
        t => look::tint::mix(rgb, cover::worn_earth(palette), 0.9 * t),
    }
}

/// One band of a tile: not yet built, built and bare, or built and drawn.
#[derive(Clone, Copy, Default)]
enum Slot {
    #[default]
    Unbuilt,
    Bare,
    Drawn(Entity, usize),
}

impl Slot {
    fn built(self) -> bool {
        !matches!(self, Slot::Unbuilt)
    }

    /// Let go of it, returning the entity and its triangles if there was one.
    fn take(&mut self) -> Option<(Entity, usize)> {
        match std::mem::take(self) {
            Slot::Drawn(e, tris) => Some((e, tris)),
            _ => None,
        }
    }
}

/// One tile's cover: a slot a band.
#[derive(Default)]
struct Tile {
    near: Slot,
    mid: Slot,
    /// Which size class the mid band was built at (`class_of`).
    class: u8,
    /// Whether the near band was built dense (`dense_for`).
    dense: bool,
}

/// **Dense or not**: a tile whose nearest point is within 14 m of the camera
/// is built dense (mats, litter, moss, pebbles, clover), kept so to 20 m so a
/// step back and forth does not rebuild it.
const DENSE_FROM: f32 = 14.0;
const DENSE_KEEP: f32 = 20.0;

fn dense_for(d: f32, was: Option<bool>) -> bool {
    if was == Some(true) {
        d <= DENSE_KEEP
    } else {
        d <= DENSE_FROM
    }
}

/// **How big the far cards are made**, by how far the tile is: a card seen at
/// 100 m is a few pixels, so the far ones are drawn larger, as a brush is
/// the same size on the screen. Three classes, with a margin so a step back
/// and forth does not rebuild a tile.
const CLASS_EDGES: [f32; 2] = [42.0, 78.0];
const CLASS_SCALE: [f32; 3] = [1.0, 1.55, 2.2];

fn class_of(d: f32, was: Option<u8>) -> u8 {
    let nominal = CLASS_EDGES.iter().filter(|&&e| d > e).count() as u8;
    let Some(w) = was else { return nominal };
    let lo = if w == 0 {
        f32::MIN
    } else {
        CLASS_EDGES[w as usize - 1] - 8.0
    };
    let hi = CLASS_EDGES.get(w as usize).map_or(f32::MAX, |e| e + 8.0);
    if d >= lo && d <= hi { w } else { nominal }
}

/// **What the cover has drawn**, kept in the stream: the tiles, the two
/// materials, and the counts the profile reports.
#[derive(Default)]
pub struct Cover {
    tiles: HashMap<(i32, i32), Tile>,
    paints: Option<(Handle<Paint>, Option<Handle<Paint>>)>,
    palette: Option<look::Palette>,
    /// Meshes alive and the triangles in them, by band (near, mid):
    /// **resident**, taken off when a mesh is despawned.
    pub triangles: [usize; 2],
    pub meshes: [usize; 2],
    /// Tufts placed and bytes of vertex data built, **since the start**
    /// (never decremented: the work done, not what is resident).
    pub built: (usize, usize),
    /// Milliseconds spent placing and meshing, since the start.
    pub spent: f32,
}

impl Cover {
    /// Nothing drawn: the entities are the map root's children, which go
    /// with it, so only the bookkeeping is let go.
    pub fn clear(&mut self) {
        self.tiles.clear();
        self.triangles = [0; 2];
        self.meshes = [0; 2];
    }

    /// A line for the log: what is resident.
    pub fn report(&self) -> String {
        format!(
            "cover: near {} meshes {} tris, mid {} meshes {} tris; built {} tufts, {:.1} MB, {:.0} ms",
            self.meshes[0],
            self.triangles[0],
            self.meshes[1],
            self.triangles[1],
            self.built.0,
            self.built.1 as f32 / 1.0e6,
            self.spent
        )
    }
}

/// **Load, level and drop the cover of the tiles round the camera.** True if
/// there is more to build than one frame's worth.
#[allow(clippy::too_many_arguments)]
pub fn tiles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    cover: &mut Cover,
    atlas: &Atlas,
    root: Entity,
    at: Vec3,
    started: &Instant,
    max_tiles: usize,
    max_ms: f32,
    slain: u64,
) -> bool {
    let paints = cover
        .paints
        .get_or_insert_with(|| {
            (
                materials.paint.add(Paint {
                    sway: Sway::Near,
                    ..Paint::white()
                }),
                // The mid band's material only if it is drawn at all.
                MID_BAND.then(|| {
                    materials.paint.add(Paint {
                        sway: Sway::Mid,
                        ..Paint::white()
                    })
                }),
            )
        })
        .clone();
    let palette = *cover
        .palette
        .get_or_insert_with(|| look::palette::of(sim::arena::ArenaId::UNDERFALL));
    let ground = Land { atlas };

    // A den gone cold (its kind killed): the grass is placed again round it.
    let mut regrown: Vec<(f32, f32, f32)> = Vec::new();
    if let Ok(mut f) = field().lock() {
        // `Vec::new` does not allocate, and nothing is pushed on a frame
        // where no mark changed.
        if f.cool(slain) {
            regrown.extend(f.patches().iter().map(|w| (w.x, w.z, w.far())));
        }
    }

    // How far a tile's nearest and farthest points are from the camera, flat.
    let tile = cover::TILE;
    let near_of = |t: (i32, i32)| {
        let (x0, z0) = (t.0 as f32 * tile, t.1 as f32 * tile);
        let dx = (x0 - at.x).max(at.x - x0 - tile).max(0.0);
        let dz = (z0 - at.z).max(at.z - z0 - tile).max(0.0);
        dx.hypot(dz)
    };
    let far_of = |t: (i32, i32)| {
        let (x0, z0) = (t.0 as f32 * tile, t.1 as f32 * tile);
        let dx = (x0 - at.x).abs().max((x0 + tile - at.x).abs());
        let dz = (z0 - at.z).abs().max((z0 + tile - at.z).abs());
        dx.hypot(dz)
    };

    // What is let go this pass, by band: (meshes, triangles), taken off the
    // resident counts below.
    let mut let_go = [(0usize, 0usize); 2];
    // Drop what is past its keep: a tile whole, or one band of it.
    let gone: Vec<(i32, i32)> = cover
        .tiles
        .keys()
        .copied()
        .filter(|&t| near_of(t) > cover::MID_TILE + cover::KEEP)
        .collect();
    for t in gone {
        if let Some(mut old) = cover.tiles.remove(&t) {
            for (b, taken) in [old.near.take(), old.mid.take()].into_iter().enumerate() {
                if let Some((e, tris)) = taken {
                    commands.entity(e).despawn();
                    let_go[b].0 += 1;
                    let_go[b].1 += tris;
                }
            }
        }
    }
    for (&t, state) in cover.tiles.iter_mut() {
        let stale = regrown.iter().any(|&(x, z, far)| {
            let (x0, z0) = (t.0 as f32 * tile, t.1 as f32 * tile);
            x + far > x0 && x - far < x0 + tile && z + far > z0 && z - far < z0 + tile
        });
        if stale && state.near.built() {
            if let Some((e, tris)) = state.near.take() {
                commands.entity(e).despawn();
                let_go[0].0 += 1;
                let_go[0].1 += tris;
            }
            state.near = Slot::Unbuilt;
        }
        if state.near.built() && dense_for(near_of(t), Some(state.dense)) != state.dense {
            // Built at the wrong density for where the camera is now.
            if let Some((e, tris)) = state.near.take() {
                commands.entity(e).despawn();
                let_go[0].0 += 1;
                let_go[0].1 += tris;
            }
            state.near = Slot::Unbuilt;
        }
        if state.near.built() && near_of(t) > cover::NEAR_TILE + cover::KEEP {
            if let Some((e, tris)) = state.near.take() {
                commands.entity(e).despawn();
                let_go[0].0 += 1;
                let_go[0].1 += tris;
            }
            state.near = Slot::Unbuilt;
        }
        // A tile wholly inside the mid band's growing-in has none of it to
        // show (every card is still in the ground).
        if state.mid.built() && class_of(near_of(t), Some(state.class)) != state.class {
            // Drawn at the wrong size for where it is now: built again.
            if let Some((e, tris)) = state.mid.take() {
                commands.entity(e).despawn();
                let_go[1].0 += 1;
                let_go[1].1 += tris;
            }
            state.mid = Slot::Unbuilt;
        }
        if state.mid.built() && far_of(t) < cover::MID_IN.0 - 3.0 {
            if let Some((e, tris)) = state.mid.take() {
                commands.entity(e).despawn();
                let_go[1].0 += 1;
                let_go[1].1 += tris;
            }
            state.mid = Slot::Unbuilt;
        }
    }

    for (b, (meshes_gone, tris_gone)) in let_go.into_iter().enumerate() {
        cover.meshes[b] = cover.meshes[b].saturating_sub(meshes_gone);
        cover.triangles[b] = cover.triangles[b].saturating_sub(tris_gone);
    }

    // What is wanted: every tile within the mid band's reach, its bands as
    // its distance asks, nearest first.
    let reach = cover::MID_TILE;
    let (tx0, tz0) = (
        ((at.x - reach) / tile).floor() as i32,
        ((at.z - reach) / tile).floor() as i32,
    );
    let (tx1, tz1) = (
        ((at.x + reach) / tile).floor() as i32,
        ((at.z + reach) / tile).floor() as i32,
    );
    let mut work: Vec<(f32, (i32, i32), Band)> = Vec::new();
    for tz in tz0..=tz1 {
        for tx in tx0..=tx1 {
            let t = (tx, tz);
            // The Lip's block and everything behind it: no cover of the
            // plain there (`look::cover::place`).
            if (tz as f32 + 1.0) * tile < 28.0 {
                continue;
            }
            let d = near_of(t);
            if d > reach {
                continue;
            }
            let state = cover.tiles.get(&t);
            if d <= cover::NEAR_TILE && state.is_none_or(|s| !s.near.built()) {
                work.push((d, t, Band::Near));
            }
            if MID_BAND && far_of(t) >= cover::MID_IN.0 && state.is_none_or(|s| !s.mid.built()) {
                work.push((d, t, Band::Mid));
            }
        }
    }
    work.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut behind = work.len() > max_tiles;
    let Ok(mut f) = field().lock() else {
        return false;
    };
    let began = Instant::now();
    for (n, (_, t, band)) in work.into_iter().take(max_tiles).enumerate() {
        if n > 0 && started.elapsed().as_secs_f32() * 1000.0 > max_ms {
            behind = true;
            break;
        }
        let dense = band == Band::Near && dense_for(near_of(t), None);
        let band = if dense { Band::Dense } else { band };
        let tufts = cover::place(&mut f, &ground, t, band);
        let corner = Vec3::new(t.0 as f32 * tile, 0.0, t.1 as f32 * tile);
        let entry = cover.tiles.entry(t).or_default();
        if band != Band::Mid {
            entry.dense = dense;
        }
        let (handle, slot) = match band {
            Band::Near | Band::Dense => (Some(&paints.0), &mut entry.near),
            Band::Mid => (paints.1.as_ref(), &mut entry.mid),
        };
        let Some(handle) = handle else {
            *slot = Slot::Bare;
            continue;
        };
        if tufts.is_empty() {
            // Nothing grows here: marked built, so it is not placed again.
            *slot = Slot::Bare;
            continue;
        }
        let class = class_of(near_of(t), None);
        let scale = if band == Band::Mid {
            CLASS_SCALE[class as usize]
        } else {
            1.0
        };
        if band == Band::Mid {
            entry.class = class;
        }
        let mesh = build(&tufts, band, &ground, &palette, corner, scale, &|_| None);
        let k = usize::from(band == Band::Mid);
        let vertices = mesh.count_vertices();
        cover.triangles[k] += vertices / 3;
        cover.meshes[k] += 1;
        let tris = vertices / 3;
        cover.built.0 += tufts.len();
        cover.built.1 += vertices * 48;
        let e = commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(handle.clone()),
                Transform::from_translation(corner),
                MeshTag(0),
                Swaying,
                // Grass casts nothing into the sun's maps: it is drawn, and
                // the ground it stands on carries the shade.
                bevy::pbr::NotShadowCaster,
                ChildOf(root),
                Name::new("ground cover"),
            ))
            .id();
        *slot = Slot::Drawn(e, tris);
    }
    cover.spent += began.elapsed().as_secs_f32() * 1000.0;
    behind
}

type SwayingShadowCasters = (With<Swaying>, Without<bevy::pbr::NotShadowCaster>);

/// **The wind's clock**: the simulation's frame, written to every cover
/// mesh's tag when it changes, and sent ([`crate::lightwell::send`]). A paused
/// world holds still; a rollback that rewinds the frame rewinds the wind.
pub fn sway(
    sim: Res<crate::Sim>,
    mut tags: Query<(&mut MeshTag, &mut bevy::pbr::NotShadowCaster), With<Swaying>>,
    mut trees: Query<(&mut MeshTag, &mut GlobalTransform), SwayingShadowCasters>,
) {
    let frame = sim.cur.frame;
    for (mut tag, mut mark) in &mut tags {
        crate::lightwell::send(&mut tag, &mut mark, frame);
    }
    // Near trees cast shadows. Mark a different component observed by
    // Bevy 0.16's mesh extraction (see lightwell::send).
    for (mut tag, mut transform) in &mut trees {
        if tag.0 != frame {
            tag.0 = frame;
            transform.set_changed();
        }
    }
}

// -- meshes -------------------------------------------------------------

/// Buffers a mesh is built in, a vertex at a time.
struct Buffers {
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
    /// The tuft being built: its centre, in decimetres from the tile's
    /// corner, and its number, 0 to 1 -- what the vertex stage thins the
    /// band by (`cover.wgsl`), so that a tuft is drawn whole or not at all.
    tuft: ([u32; 2], f32),
}

impl Buffers {
    fn new(vertices: usize) -> Buffers {
        Buffers {
            at: Vec::with_capacity(vertices),
            normal: Vec::with_capacity(vertices),
            colour: Vec::with_capacity(vertices),
            uv: Vec::with_capacity(vertices),
            tuft: ([0, 0], 0.0),
        }
    }

    /// Start a tuft: every vertex until the next call is its.
    fn start(&mut self, x: f32, z: f32, luck: f32) {
        let dm = |v: f32| (v * 10.0).round().clamp(0.0, 4000.0) as u32;
        self.tuft = ([dm(x), dm(z)], luck);
    }

    /// **A vertex carries its tuft's centre and number**: in the uv, packed
    /// (`w + 2 kx`, `h + 8 kz`, the centre's decimetres from the tile's
    /// corner, which the vertex stage takes apart again) and in the colour's
    /// alpha (which it makes one again).
    fn vertex(&mut self, p: Vec3, n: Vec3, rgb: [f32; 3], w: f32, h: f32) {
        self.at.push(p.to_array());
        self.normal.push(n.to_array());
        let c = look::tint::linear(rgb);
        self.colour.push([c[0], c[1], c[2], self.tuft.1]);
        let ([kx, kz], _) = self.tuft;
        self.uv.push([
            w.clamp(0.0, 1.0) + 2.0 * kx as f32,
            h.clamp(0.0, 7.9) + 8.0 * kz as f32,
        ]);
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
    }
}

/// **A place's own flower**: five or six petals round a darker middle, each
/// head tilted its own way, and a few still closed.
fn own_flower(b: &mut Buffers, t: &Tuft, top: Vec3, head: [f32; 3]) {
    let h = |salt: i32| cover::hash(t.seed as i32, salt, 79);
    let lean = h(1) * std::f32::consts::TAU;
    let tip = 0.65 * h(2);
    let axis = Vec3::new(lean.cos() * tip, 1.0, lean.sin() * tip).normalize();
    let u = axis.cross(Vec3::Z).normalize_or(Vec3::X);
    let v = axis.cross(u);
    let closed = h(3) < 0.16;
    let r = (0.07 + 0.035 * t.size) * (0.8 + 0.4 * h(4)) * if closed { 0.55 } else { 1.0 };
    let lift = if closed { 1.9 } else { 0.18 + 0.3 * h(5) };
    let petals = 5 + usize::from(h(6) > 0.5);
    let step = std::f32::consts::TAU / petals as f32;
    let n = Vec3::Y;
    let at =
        |a: f32, out: f32, up: f32| top + (u * a.cos() + v * a.sin()) * out * r + axis * up * r;
    for p in 0..petals {
        let a = t.yaw + p as f32 * step;
        let root = at(a, 0.0, 0.0);
        let (left, right) = (
            at(a - 0.42 * step, 0.72, lift * 0.6),
            at(a + 0.42 * step, 0.72, lift * 0.6),
        );
        let end = at(a, 1.0, lift);
        for point in [root, left, right, left, end, right] {
            b.vertex(point, n, head, 1.0, 0.0);
        }
    }
    if !closed {
        let heart = cover::heart(head);
        for p in 0..5 {
            let a = p as f32 * std::f32::consts::TAU / 5.0;
            for point in [
                at(0.0, 0.0, 0.2),
                at(a, 0.3, 0.14),
                at(a + std::f32::consts::TAU / 5.0, 0.3, 0.14),
            ] {
                b.vertex(point, n, heart, 1.0, 0.0);
            }
        }
    }
}

/// How a tuft's blades are drawn: how many, how wide at the root, and how far
/// the tuft spreads, by kind and band.
struct Make {
    blades: usize,
    width: f32,
    spread: f32,
}

fn make(t: &Tuft, band: Band) -> Make {
    let s = t.size;
    match (band, t.kind) {
        (Band::Near, Kind::Grass) => Make {
            blades: 5 + (s * 4.0) as usize,
            width: 0.05 + 0.02 * s,
            spread: 0.08 + 0.1 * s,
        },
        (Band::Near, Kind::Sedge) => Make {
            blades: 8 + (s * 4.0) as usize,
            width: 0.06,
            spread: 0.12 + 0.12 * s,
        },
        (Band::Near, Kind::Reed) => Make {
            blades: 4 + (s * 3.0) as usize,
            width: 0.05,
            spread: 0.08 + 0.1 * s,
        },
        // **Dense**: bigger clumps of single-triangle blades, so the ground
        // reads as covered for a third of the triangles a three-triangle
        // blade would cost.
        (Band::Dense, Kind::Grass) => Make {
            blades: 8 + (s * 6.0) as usize,
            width: 0.05 + 0.025 * s,
            spread: 0.1 + 0.14 * s,
        },
        (Band::Near | Band::Dense, Kind::Flower) => Make {
            blades: 3,
            width: 0.022,
            spread: 0.05,
        },
        (Band::Mid, Kind::Reed) => Make {
            blades: 3,
            width: 0.22,
            spread: 0.22,
        },
        (Band::Mid, _) => Make {
            blades: 4,
            width: 0.7 + 0.4 * s,
            spread: 0.3,
        },
        // The ground-hugging kinds are drawn by `ground_kind`, not as blades.
        _ => Make {
            blades: 0,
            width: 0.0,
            spread: 0.0,
        },
    }
}

/// A blade of three triangles: a lower quad and a tip, bent along its
/// length. `dir` is the way it leans, in the ground's plane.
struct Blade {
    root: Vec3,
    dir: Vec3,
    lean: f32,
    droop: f32,
    height: f32,
    width: f32,
    colours: ([f32; 3], [f32; 3]),
    shade: f32,
}

fn blade(b: &mut Buffers, k: &Blade) {
    let side = Vec3::new(-k.dir.z, 0.0, k.dir.x);
    let sin = k.lean.sin();
    let at = |t: f32| -> Vec3 {
        k.root
            + k.dir * (k.height * (sin * t + k.droop * t * t))
            + Vec3::Y * (k.height * t * (1.0 - 0.3 * t * sin))
    };
    let (p1, p2) = (at(0.5), at(1.0));
    let n = (Vec3::Y * 0.9 + k.dir * 0.25).normalize();
    let tone = |t: f32| -> [f32; 3] {
        let c = look::tint::mix(k.colours.0, k.colours.1, t);
        [c[0] * k.shade, c[1] * k.shade, c[2] * k.shade].map(|v| v.min(1.0))
    };
    let half = k.width * 0.5;
    let (l0, r0) = (k.root - side * half, k.root + side * half);
    let (l1, r1) = (p1 - side * half * 0.72, p1 + side * half * 0.72);
    for (p, w) in [
        (l0, 0.0),
        (r0, 0.0),
        (r1, 0.5),
        (l0, 0.0),
        (r1, 0.5),
        (l1, 0.5),
        (l1, 0.5),
        (r1, 0.5),
        (p2, 1.0),
    ] {
        b.vertex(p, n, tone(w), w, k.height);
    }
}

/// **A blade of one triangle**, for the dense band: its root two points, its
/// tip bent the way it leans.
fn blade1(b: &mut Buffers, k: &Blade) {
    let side = Vec3::new(-k.dir.z, 0.0, k.dir.x);
    let sin = k.lean.sin();
    let tip =
        k.root + k.dir * (k.height * (sin + k.droop)) + Vec3::Y * (k.height * (1.0 - 0.3 * sin));
    let n = (Vec3::Y * 0.9 + k.dir * 0.25).normalize();
    let tone = |t: f32| -> [f32; 3] {
        let c = look::tint::mix(k.colours.0, k.colours.1, t);
        [c[0] * k.shade, c[1] * k.shade, c[2] * k.shade].map(|v| v.min(1.0))
    };
    let half = k.width * 0.5;
    b.vertex(k.root - side * half, n, tone(0.0), 0.0, k.height);
    b.vertex(k.root + side * half, n, tone(0.0), 0.0, k.height);
    b.vertex(tip, n, tone(1.0), 1.0, k.height);
}

/// **The low kinds that are not blades**: clover rosettes, seed heads, fallen
/// leaves, moss cushions and pebbles, each a few flat triangles near the
/// ground (no sway: their `w` is 0). True if `t` was one of them.
fn ground_kind(b: &mut Buffers, t: &Tuft, palette: &look::Palette, foot: Vec3) -> bool {
    let tau = std::f32::consts::TAU;
    let hs = |salt: i32| cover::hash(t.seed as i32, salt, 91);
    let n = Vec3::Y;
    match t.kind {
        Kind::Clover => {
            let col = cover::clover_leaf(palette, t.tone);
            for k in 0..6 {
                let a = t.yaw + k as f32 * tau / 6.0 + (hs(k) - 0.5) * 0.5;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-dir.z, 0.0, dir.x);
                let r = 0.07 + 0.07 * t.size * (0.6 + 0.8 * hs(k + 10));
                let w = 0.03 + 0.025 * hs(k + 20);
                let up = Vec3::Y * 0.02;
                let tip = foot + dir * r + up * (1.0 + 1.5 * hs(k + 30));
                let dark = col.map(|c| c * 0.7);
                b.vertex(foot + up - side * w, n, dark, 0.0, 0.1);
                b.vertex(foot + up + side * w, n, dark, 0.0, 0.1);
                b.vertex(
                    tip,
                    n,
                    col.map(|c| (c * (0.9 + 0.3 * hs(k + 40))).min(1.0)),
                    0.0,
                    0.1,
                );
            }
            true
        }
        Kind::SeedHead => {
            let stalk = cover::seed_straw(palette, t.tone);
            let h = cover::height(t);
            let a = t.yaw;
            let dir = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            let top = foot + dir * (h * 0.25 * t.lean) + Vec3::Y * h;
            b.vertex(foot - side * 0.012, n, stalk.map(|c| c * 0.7), 0.0, h);
            b.vertex(foot + side * 0.012, n, stalk.map(|c| c * 0.7), 0.0, h);
            b.vertex(top, n, stalk, 0.0, h);
            let head = stalk.map(|c| c * 0.75);
            let (l, w) = (0.07, 0.022);
            b.vertex(top - side * w, n, head, 0.0, h);
            b.vertex(top + side * w, n, head, 0.0, h);
            b.vertex(
                top + Vec3::Y * l + dir * 0.01,
                n,
                head.map(|c| (c * 1.2).min(1.0)),
                0.0,
                h,
            );
            true
        }
        Kind::Litter => {
            let count = 4 + (t.size * 3.0) as i32;
            for k in 0..count {
                let c = foot + Vec3::new((hs(k) - 0.5) * 0.3, 0.035, (hs(k + 7) - 0.5) * 0.3);
                let a = hs(k + 14) * tau;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-dir.z, 0.0, dir.x);
                let l = 0.04 + 0.04 * hs(k + 21);
                let col = cover::litter_leaf(palette, hs(k + 28));
                let (tip, back) = (c + dir * l, c - dir * l * 0.6);
                let (left, right) = (c + side * l * 0.5, c - side * l * 0.5);
                for p in [tip, left, right, back, left, right] {
                    b.vertex(p, n, col, 0.0, 0.05);
                }
            }
            true
        }
        Kind::Moss => {
            let r = 0.12 + 0.2 * t.size;
            let col = cover::moss_cushion(palette, t.damp, t.tone);
            let top = foot + Vec3::Y * (0.045 + 0.05 * t.size);
            let ring = |k: i32| {
                let a = t.yaw + (k % 7) as f32 * tau / 7.0;
                let rr = r * (0.7 + 0.6 * hs(k % 7));
                foot + Vec3::new(a.cos() * rr, 0.02, a.sin() * rr)
            };
            for k in 0..7 {
                let shade = 0.82 + 0.3 * hs(k + 50);
                b.vertex(top, n, col.map(|c| (c * 1.1).min(1.0)), 0.0, 0.05);
                b.vertex(ring(k), n, col.map(|c| (c * shade).min(1.0)), 0.0, 0.05);
                b.vertex(ring(k + 1), n, col.map(|c| (c * shade).min(1.0)), 0.0, 0.05);
            }
            true
        }
        Kind::Pebble => {
            let s = 0.025 + 0.04 * t.size;
            let col = cover::pebble_stone(palette, t.tone);
            let base = |k: i32| {
                let a = t.yaw + k as f32 * tau / 3.0;
                foot + Vec3::new(a.cos() * s, 0.02, a.sin() * s)
            };
            let apex = foot + Vec3::new(0.0, 0.02 + s * (0.7 + 0.4 * hs(1)), 0.0);
            for k in 0..3 {
                let shade = 0.8 + 0.3 * hs(k + 3);
                b.vertex(base(k), n, col.map(|c| (c * shade).min(1.0)), 0.0, 0.05);
                b.vertex(base(k + 1), n, col.map(|c| (c * shade).min(1.0)), 0.0, 0.05);
                b.vertex(apex, n, col.map(|c| (c * shade * 1.15).min(1.0)), 0.0, 0.05);
            }
            true
        }
        _ => false,
    }
}

/// A card for the mid band: wide, pointed, leaning outward.
fn card(b: &mut Buffers, k: &Blade, yaw: f32) {
    let dir = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let side = Vec3::new(-dir.z, 0.0, dir.x);
    let tip = k.root + dir * (k.height * k.lean.sin()) + Vec3::Y * k.height * k.lean.cos();
    let n = (Vec3::Y * 0.9 + dir * 0.25).normalize();
    let tone = |t: f32| -> [f32; 3] {
        let c = look::tint::mix(k.colours.0, k.colours.1, t);
        [c[0] * k.shade, c[1] * k.shade, c[2] * k.shade].map(|v| v.min(1.0))
    };
    let half = k.width * 0.5;
    b.vertex(k.root - side * half, n, tone(0.0), 0.0, k.height);
    b.vertex(k.root + side * half, n, tone(0.0), 0.0, k.height);
    b.vertex(tip, n, tone(1.0), 1.0, k.height);
}

/// **A tile's tufts as one mesh**: every blade or card, its vertices relative
/// to the tile's corner.
/// A tuft's own colours, root, tip and flower's head, for a place that does
/// not take the pit's field's (`crate::bowl_grass`).
pub(crate) type Own<'a> = &'a dyn Fn(&Tuft) -> Option<[[f32; 3]; 3]>;

pub(crate) fn build(
    tufts: &[Tuft],
    band: Band,
    ground: &dyn Ground,
    palette: &look::Palette,
    corner: Vec3,
    scale: f32,
    own: Own,
) -> Mesh {
    let guess: usize = tufts
        .iter()
        .map(|t| make(t, band).blades * if band == Band::Near { 9 } else { 3 } + 12)
        .sum();
    let mut b = Buffers::new(guess + tufts.len() * 12);
    for t in tufts {
        let m = make(t, band);
        let y = ground.height(t.x, t.z);
        let foot = Vec3::new(t.x - corner.x, y - 0.015, t.z - corner.z);
        b.start(foot.x, foot.z, cover::hash(t.seed as i32, 11, 33));
        let mine = own(t);
        // A place's own flowers stand taller and are drawn whole (`Own`).
        let owned = t.kind == Kind::Flower && mine.is_some();
        let h = cover::height(t) * if owned { 1.5 } else { 1.0 };
        if ground_kind(&mut b, t, palette, foot) {
            continue;
        }
        let (root_c, tip_c) = match mine {
            Some([root, tip, _]) => (root, tip),
            None => cover::blade(palette, t.kind, t.damp, t.tone),
        };
        // Far cards: the tip not far from the root, a tuft among tufts and
        // not a lit pyramid.
        let (root_c, tip_c) = if band == Band::Mid {
            // Far cards take the ground's own colour, darker at the root and
            // a little lighter at the tip: a tuft of the meadow, not a
            // new colour laid on it.
            let soil = cover::Soil {
                damp: t.damp,
                ..cover::Soil::default()
            };
            let g = cover::ground(palette, palette.of(Material::Grass), &soil, t.x, t.z);
            let k = |v: f32| g.map(|c| (c * v).min(1.0));
            (k(0.6 + 0.1 * t.tone), k(1.0 + 0.2 * t.tone))
        } else {
            (root_c, tip_c)
        };
        // Fewer, the further they are: the ground's colour carries the rest.
        if band == Band::Mid
            && scale > 1.0
            && cover::hash(t.seed as i32, 5, 5) < 0.22 * (scale - 1.0) / 0.55
        {
            continue;
        }
        let hs = |salt: i32| cover::hash(t.seed as i32, salt, 77);
        for i in 0..m.blades {
            let k = i as i32;
            // Round the tuft's middle by the golden angle, each a little off.
            let a = t.yaw + k as f32 * 2.399 + (hs(k * 3) - 0.5) * 0.8;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let r = m.spread * (0.15 + 0.85 * hs(k * 3 + 1)).sqrt();
            let lean = (t.lean * (0.45 + 1.1 * hs(k + 40))).min(1.2);
            let one = Blade {
                root: foot + out * r,
                dir: out,
                lean,
                droop: 0.04 + 0.4 * hs(k + 50) * lean,
                height: h * (0.6 + 0.55 * hs(k * 3 + 2)),
                width: m.width * (0.8 + 0.5 * hs(k + 70)),
                colours: (root_c, tip_c),
                shade: 0.86 + 0.28 * hs(k + 60),
            };
            match band {
                Band::Near => blade(&mut b, &one),
                Band::Dense => blade1(&mut b, &one),
                Band::Mid => card(
                    &mut b,
                    &Blade {
                        root: foot + out * (m.spread * scale * 0.5),
                        lean: lean * 0.8 + 0.1,
                        height: one.height * 1.5 * scale * (0.6 + 0.8 * hs(k + 90)),
                        width: one.width * scale * (0.6 + 0.8 * hs(k + 95)),
                        ..one
                    },
                    a,
                ),
            }
        }
        // A flower's head: a few petals on the stem's tip, in a colour of
        // the palette's bloom.
        if owned && matches!(band, Band::Near | Band::Dense) {
            own_flower(
                &mut b,
                t,
                foot + Vec3::new(0.0, h, 0.0),
                mine.map_or([1.0; 3], |c| c[2]),
            );
        } else if t.kind == Kind::Flower && matches!(band, Band::Near | Band::Dense) {
            let head = mine.map_or_else(|| cover::bloom(palette, t.seed, t.tone), |c| c[2]);
            let top = foot + Vec3::new(0.0, h, 0.0);
            let petals = 5;
            for p in 0..petals {
                let a = t.yaw + p as f32 * std::f32::consts::TAU / petals as f32;
                let (c, s) = (a.cos(), a.sin());
                let r = 0.05 + 0.025 * t.size;
                let n = Vec3::Y;
                let side = Vec3::new(-s, 0.0, c);
                b.vertex(top + Vec3::Y * 0.01, n, head, 1.0, 0.0);
                b.vertex(
                    top + Vec3::new(c, 0.35, s) * r + side * r * 0.4,
                    n,
                    head,
                    1.0,
                    0.0,
                );
                b.vertex(
                    top + Vec3::new(c, 0.35, s) * r - side * r * 0.4,
                    n,
                    head,
                    1.0,
                    0.0,
                );
            }
        }
        // A reed's seed head, dark, near the top of its tallest blade.
        if t.kind == Kind::Reed && matches!(band, Band::Near | Band::Dense) && t.size > 0.4 {
            let dark = cover::seed_head(root_c);
            let top = foot + Vec3::new(0.0, h * 0.8, 0.0);
            let n = Vec3::Y;
            let side = Vec3::new(t.yaw.cos(), 0.0, t.yaw.sin());
            b.vertex(top - side * 0.018, n, dark, 0.0, 0.0);
            b.vertex(top + side * 0.018, n, dark, 0.0, 0.0);
            b.vertex(
                top + Vec3::Y * 0.2 * (0.6 + t.size * 0.5),
                n,
                dark,
                0.0,
                0.0,
            );
        }
    }
    b.mesh()
}

#[cfg(test)]
mod tests {
    /// Of the maps there are, only the Underfall's own is taken for it.
    #[test]
    fn the_underfalls_map_is_known_by_its_place() {
        use sim::arena::ArenaId;
        for (id, is) in [
            (ArenaId::UNDERFALL, true),
            (ArenaId::HEARTH, false),
            (ArenaId::YARD, false),
        ] {
            assert_eq!(super::is_underfall(sim::atlas::of(id)), is, "{id:?}");
        }
    }

    use super::*;

    /// The vertex stage's constants are `look::cover`'s.
    #[test]
    fn the_shader_knows_the_bands_and_the_wind() {
        let wgsl = include_str!("cover.wgsl");
        let v2 = |name: &str, v: (f32, f32)| {
            let want = format!(
                "const {name}: vec2<f32> = vec2<f32>({:.1}, {:.1});",
                v.0, v.1
            );
            assert!(
                wgsl.contains(&want),
                "cover.wgsl's {name} is not look::cover's: {want}"
            );
        };
        v2("NEAR_FADE", cover::NEAR_FADE);
        v2("MID_IN", cover::MID_IN);
        v2("MID_OUT", cover::MID_OUT);
        assert!(
            wgsl.contains(&format!("const SHRINK: bool = {};", cover::SHRINK)),
            "cover.wgsl's SHRINK is not look::cover's"
        );
        let w = format!(
            "const WIND_DIR: vec2<f32> = vec2<f32>({}, {});",
            cover::WIND_DIR[0],
            cover::WIND_DIR[1]
        );
        assert!(wgsl.contains(&w), "{w}");
        assert!(wgsl.contains(&format!("const WIND_SWAY: f32 = {};", cover::WIND_SWAY)));
        assert!(wgsl.contains(&format!("const WIND_RATE: f32 = {};", cover::WIND_RATE)));
    }
}
