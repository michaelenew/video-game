//! **The Underfall's crystals, drawn and lighting the pit**
//! (`sim::underfall::crystals`, `look::crystal`, `docs/world/roof/light-plan.md`
//! step 2). Three things, on a budget:
//!
//! - **Drawn**: every cluster as glassy shards hanging from the roof,
//!   emissive (unlit vertex colour, so they show with no light on them), one
//!   mesh a chunk, in a near form (faceted hexagonal shards) and a far form
//!   (two spikes a cluster), as the growth is. 1265 clusters are about 110 000
//!   triangles in the near form, so only the chunks near the camera are drawn
//!   that way.
//! - **Their light on the world, baked**: `look::crystal::bake` sums every
//!   cluster's falloff once into a 256 x 256 texture ([`glow_image`]) that
//!   `paint.wgsl` reads where a place has crystals, adding the light to the
//!   ground, rock, growth and roof by the surface's own colour. It costs a
//!   texture read a pixel, in the Underfall only, and covers all 1265.
//! - **Their light on what moves**: a fixed pool of [`POOL`] shadowless point
//!   lights, handed each frame to the clusters nearest the camera and faded
//!   as they change hands ([`lights`]). The fighters' and creatures' skins
//!   are standard materials and take them; the still world is paint, which
//!   reads the baked field instead. Fixed arrays, no allocation.
//!
//! Nothing here runs for a place that is not roofed.

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use sim::underfall::crystals::{self, Cluster};

use crate::forms::Kit;
use crate::paint::Paint;
use crate::shapes::hash01;
use crate::stream::{Pace, drawn_only};

/// A near chunk's side, metres, and how far from the camera the near form is
/// drawn.
const NEAR_CHUNK: i32 = 48;
const NEAR_REACH: f32 = 190.0;
/// A far chunk's side, and how far from the camera the far form is drawn.
const FAR_CHUNK: i32 = 96;
const FAR_FROM: f32 = 160.0;
const FAR_REACH: f32 = 1300.0;
/// How much further than the band a chunk is kept.
const SLACK: f32 = 24.0;
/// Chunks built a frame, after the opening.
const PER_FRAME: usize = 2;

fn field_image(side: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// **The placeholder every paint is bound to until a roofed place is
/// entered**: one black texel. Made with the paint plugin, so nothing is
/// baked for a player who never goes under the roof.
pub fn glow_image() -> Image {
    field_image(1, vec![0, 0, 0, 0])
}

/// **The field as a texture**: `look::crystal::bake`'s grid, linear, read
/// smoothly and clamped at its edge. Baked the first time a roofed place is
/// entered ([`tell`]), then every paint is touched so its bind group is
/// rebuilt on the new texture.
fn baked_image() -> Image {
    let data: Vec<u8> = look::crystal::bake(crystals::table())
        .into_iter()
        .flatten()
        .collect();
    field_image(look::crystal::SIDE as u32, data)
}

/// A dev flag, read once.
fn flag(cell: &'static OnceLock<bool>, name: &str) -> bool {
    *cell.get_or_init(|| crate::platform::flag(name))
}

/// `--no-crystals`: the shards are not drawn (for measuring).
pub fn drawn() -> bool {
    static F: OnceLock<bool> = OnceLock::new();
    !flag(&F, "--no-crystals")
}

fn field_on() -> bool {
    static F: OnceLock<bool> = OnceLock::new();
    !flag(&F, "--no-glow")
}

fn pool_on() -> bool {
    static F: OnceLock<bool> = OnceLock::new();
    !flag(&F, "--no-crystal-lights")
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Layer {
    Near,
    Far,
    /// The halos: their own layer, so that each cluster has one, whichever
    /// of the shards' forms it is drawn in.
    Halo,
}

impl Layer {
    fn side(self) -> i32 {
        match self {
            Layer::Near => NEAR_CHUNK,
            Layer::Far | Layer::Halo => FAR_CHUNK,
        }
    }

    fn band(self) -> (f32, f32) {
        match self {
            Layer::Near => (0.0, NEAR_REACH),
            Layer::Far => (FAR_FROM, FAR_REACH),
            Layer::Halo => (0.0, FAR_REACH),
        }
    }

    fn wants(self, near: f32, far: f32) -> bool {
        let (from, to) = self.band();
        near <= to && far >= from
    }

    fn keeps(self, near: f32, far: f32) -> bool {
        let (from, to) = self.band();
        near <= to + SLACK && far >= from - SLACK
    }
}

/// What is drawn of the table, and which clusters each chunk holds.
#[derive(Default)]
pub struct Crystals {
    index: HashMap<(Layer, i32, i32), Vec<u32>>,
    made: bool,
    drawn: HashMap<(Layer, i32, i32), (Entity, usize)>,
    material: Option<Handle<StandardMaterial>>,
    glow: Option<Handle<StandardMaterial>>,
    /// The lid's lit crystal, once drawn.
    lip: Option<Entity>,
}

impl Crystals {
    /// Drop every chunk drawn: the place the world is in has no roof.
    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, (e, _)) in self.drawn.drain() {
            commands.entity(e).despawn();
        }
        if let Some(e) = self.lip.take() {
            commands.entity(e).despawn();
        }
    }

    /// Is anything drawn?
    pub fn any(&self) -> bool {
        !self.drawn.is_empty() || self.lip.is_some()
    }

    /// Vertices resident, near and far.
    pub fn vertices(&self) -> [usize; 3] {
        let mut v = [0; 3];
        for (&(layer, ..), &(_, n)) in &self.drawn {
            v[layer as usize] += n;
        }
        v
    }
}

fn chunk_of(layer: Layer, x: f32, z: f32) -> (i32, i32) {
    let s = layer.side() as f32;
    ((x / s).floor() as i32, (z / s).floor() as i32)
}

fn distances(layer: Layer, c: (i32, i32), at: Vec3) -> (f32, f32) {
    let s = layer.side() as f32;
    let (x0, z0) = (c.0 as f32 * s, c.1 as f32 * s);
    let dx = (x0 - at.x).max(at.x - (x0 + s)).max(0.0);
    let dz = (z0 - at.z).max(at.z - (z0 + s)).max(0.0);
    let fx = (x0 - at.x).abs().max((x0 + s - at.x).abs());
    let fz = (z0 - at.z).abs().max((z0 + s - at.z).abs());
    ((dx * dx + dz * dz).sqrt(), (fx * fx + fz * fz).sqrt())
}

/// Where a cluster's root is **drawn**: the table hangs every one from the
/// flat roof, and the rock it grows in is the roof's one surface
/// (`forms::pitroof`), over that flat or hanging under it.
fn at_of(c: &Cluster) -> Vec3 {
    let (x, z) = (c.at.x.to_f32_for_render(), c.at.z.to_f32_for_render());
    Vec3::new(
        x,
        c.at.y.to_f32_for_render() + crate::forms::pitroof::height(x, z),
        z,
    )
}

fn dir_of(c: &Cluster) -> Vec3 {
    Vec3::new(
        c.dir.x.to_f32_for_render(),
        c.dir.y.to_f32_for_render(),
        c.dir.z.to_f32_for_render(),
    )
    .normalize_or(Vec3::NEG_Y)
}

fn make_index(l: &mut Crystals) {
    l.made = true;
    for (i, c) in crystals::table().iter().enumerate() {
        for layer in [Layer::Near, Layer::Far, Layer::Halo] {
            let k = chunk_of(
                layer,
                c.at.x.to_f32_for_render(),
                c.at.z.to_f32_for_render(),
            );
            l.index.entry((layer, k.0, k.1)).or_default().push(i as u32);
        }
    }
}

/// Which way a facet faces the light the shards are shaded by: from the
/// side and below, as the pit's own glow reaches a hanging thing.
const FACET_LIGHT: Vec3 = Vec3::new(0.35, -0.55, 0.45);

/// **One shard**: a six-sided prism hung from `root` along `axis`, `len`
/// long and `rad` across, with a pointed tip: a band of faces up to the
/// shoulder and six facets to the point. Each face a flat colour, a step
/// lighter toward the tip.
fn shard(kit: &mut Kit, root: Vec3, axis: Vec3, len: f32, rad: f32, pick: f32, seed: u32) {
    let a = axis.normalize();
    let u = a.any_orthonormal_vector();
    let v = a.cross(u);
    let light = FACET_LIGHT.normalize();
    let at = |h: f32, r: f32, k: usize| {
        let t = std::f32::consts::TAU * k as f32 / 6.0;
        root + a * h + (u * t.cos() + v * t.sin()) * r
    };
    let shoulder = len * (0.66 + 0.12 * hash01(seed, 7, 3));
    let tip = root + a * len;
    for k in 0..6 {
        let k1 = (k + 1) % 6;
        let out = (at(0.0, 1.0, k) + at(0.0, 1.0, k1)) * 0.5 - root;
        let facet =
            (out.normalize().dot(-light) * 0.5 + 0.5) * (0.75 + 0.25 * hash01(seed, k as u32, 9));
        let q = [
            at(0.0, rad * 0.8, k),
            at(0.0, rad * 0.8, k1),
            at(shoulder, rad, k1),
            at(shoulder, rad, k),
        ];
        kit.poly(&q, out, look::crystal::shard(pick, 0.30, facet));
        let tri = [at(shoulder, rad, k), at(shoulder, rad, k1), tip];
        let up = out + a * (rad * 2.5);
        kit.poly(&tri, up, look::crystal::shard(pick, 0.85, facet * 1.1));
    }
}

/// **A cluster, near**: `size` plus a few shards leaning out of one root,
/// the longest `size` metres.
fn cluster_near(kit: &mut Kit, origin: Vec3, c: &Cluster) {
    let (at, dir) = (at_of(c) - origin, dir_of(c));
    let size = c.size as f32;
    let pick = hash01(c.seed, 1, 5);
    let n = 2 + c.size as u32 + (c.seed >> 7) % 2;
    let side = dir.any_orthonormal_vector();
    let other = dir.cross(side);
    for k in 0..n {
        let tilt = if k == 0 {
            0.08
        } else {
            0.25 + 0.55 * hash01(c.seed, k, 11)
        };
        let a = hash01(c.seed, k, 12) * std::f32::consts::TAU;
        let axis = (dir + (side * a.cos() + other * a.sin()) * tilt).normalize();
        let len = if k == 0 {
            size * (0.9 + 0.2 * hash01(c.seed, k, 13))
        } else {
            size * (0.30 + 0.55 * hash01(c.seed, k, 13))
        };
        let spread = 0.18 * size;
        let root = at
            + (side * (hash01(c.seed, k, 14) - 0.5) + other * (hash01(c.seed, k, 15) - 0.5))
                * 2.0
                * spread
                * (k > 0) as u32 as f32;
        shard(
            kit,
            root,
            axis,
            len,
            len * (0.11 + 0.05 * hash01(c.seed, k, 16)),
            pick,
            c.seed ^ k,
        );
    }
}

/// **A cluster, far**: two spikes, three faces each, as long as the cluster's
/// longest: a glint of a shape from a long way off.
fn cluster_far(kit: &mut Kit, origin: Vec3, c: &Cluster) {
    let (at, dir) = (at_of(c) - origin, dir_of(c));
    let size = c.size as f32;
    let pick = hash01(c.seed, 1, 5);
    let side = dir.any_orthonormal_vector();
    let other = dir.cross(side);
    for k in 0..2u32 {
        let a = hash01(c.seed, k, 12) * std::f32::consts::TAU;
        let axis = (dir + (side * a.cos() + other * a.sin()) * (0.1 + 0.4 * k as f32)).normalize();
        let len = size * (1.7 - 0.5 * k as f32);
        let rad = len * 0.2;
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let tip = at + axis * len;
        let ring = |i: usize| {
            let t = std::f32::consts::TAU * i as f32 / 3.0;
            at + (u * t.cos() + v * t.sin()) * rad
        };
        for i in 0..3 {
            let out = (ring(i) + ring(i + 1)) * 0.5 - at;
            let facet = 0.35 + 0.5 * hash01(c.seed, k * 3 + i as u32, 17);
            kit.poly(
                &[ring(i), ring(i + 1), tip],
                out + axis * rad,
                look::crystal::shard(pick, 0.8, facet + 0.3),
            );
        }
    }
}

/// **A cluster's halo**: three soft discs through its middle, one across its
/// axis and two along it, so that it is a glow from every side (seen up its
/// own axis from below, which is how the pit sees it, the one across the
/// axis is what shows). A fan of twelve a ring each, a colour at the
/// middle and nothing at the rim, laid in light added to the picture
/// (`look::crystal::HALO`).
fn halo(kit: &mut Kit, origin: Vec3, c: &Cluster) {
    let (at, dir) = (at_of(c) - origin, dir_of(c));
    let size = c.size;
    let centre = at + dir * (0.55 * size as f32);
    let r = look::crystal::halo_radius(size);
    let lin = look::tint::linear(look::crystal::HALO);
    let a = look::crystal::halo_core(size);
    let core = [lin[0], lin[1], lin[2], a];
    let side = dir.any_orthonormal_vector();
    let other = dir.cross(side);
    for (u, v) in [(side, other), (dir, side), (dir, other)] {
        let ring: [Vec3; 12] = std::array::from_fn(|k| {
            let t = std::f32::consts::TAU * k as f32 / 12.0;
            centre + (u * t.cos() + v * t.sin()) * r
        });
        kit.halo(centre, &ring, core);
    }
}

/// **Load and drop the crystals round the camera.** `at` is the camera on
/// the map, metres; true if more wait to be built. Only for the Underfall.
#[allow(clippy::too_many_arguments)]
pub fn update(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    l: &mut Crystals,
    root: Entity,
    at: Vec3,
    started: &bevy::platform::time::Instant,
    pace: Pace,
    budget_ms: f32,
) -> bool {
    if !l.made {
        make_index(l);
    }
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
        if let Some((e, _)) = l.drawn.remove(&k) {
            commands.entity(e).despawn();
        }
    }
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
    let material = l
        .material
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                unlit: true,
                cull_mode: None,
                ..default()
            })
        })
        .clone();
    // The halos: light added to the picture, unfogged (a lamp is not dimmed
    // by the air it shines through), each disc fading to nothing at its rim.
    let glow = l
        .glow
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                unlit: true,
                cull_mode: None,
                alpha_mode: AlphaMode::Add,
                fog_enabled: false,
                ..default()
            })
        })
        .clone();
    // **The lit crystal on the lid's edge**, the solid the course stands
    // there, unlit like every shard: seen from the Lip, so never culled.
    if l.lip.is_none() {
        let [lit, _] = sim::underfall::course::lip_crystals();
        let c = crate::forms::field::cone(&lit);
        let mut kit = Kit::new();
        crate::forms::field::spire(&mut kit, &c, |t, facet| look::crystal::shard(0.2, t, facet));
        let origin = Vec3::new(c.x, (c.foot + c.top) * 0.5, c.z);
        let e = commands
            .spawn((
                Mesh3d(meshes.add(drawn_only(kit.build()))),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(origin),
                Visibility::default(),
                ChildOf(root),
                bevy::pbr::NotShadowCaster,
                Name::new("the lid's crystal"),
            ))
            .id();
        l.lip = Some(e);
    }
    let table = crystals::table();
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
            let c = &table[i as usize];
            match layer {
                Layer::Near => cluster_near(&mut kit, origin, c),
                Layer::Far => cluster_far(&mut kit, origin, c),
                Layer::Halo => halo(&mut kit, origin, c),
            }
        }
        let mesh = kit.build();
        let vertices = mesh.count_vertices();
        let aabb = bevy::render::mesh::MeshAabb::compute_aabb(&mesh).unwrap_or_default();
        let e = commands
            .spawn((
                Mesh3d(meshes.add(drawn_only(mesh))),
                MeshMaterial3d(if layer == Layer::Halo {
                    glow.clone()
                } else {
                    material.clone()
                }),
                aabb,
                Transform::from_translation(origin),
                Visibility::default(),
                ChildOf(root),
                bevy::pbr::NotShadowCaster,
                Name::new(match layer {
                    Layer::Near => "crystals",
                    Layer::Far => "far crystals",
                    Layer::Halo => "crystal halos",
                }),
            ))
            .id();
        l.drawn.insert(key, (e, vertices));
    }
    behind
}

// ---------------------------------------------------------------------------
// The glow's uniform, and the pool of lights.
// ---------------------------------------------------------------------------

/// Has the field been baked into the texture yet?
#[derive(Resource, Default)]
struct Baked(bool);

/// **Tell every paint whether there is a glow and where the picture's origin
/// is on the map** (`Paint::glow`). Looked at before taken mutably, as
/// `still::tell` does: a changed material is rebuilt on the GPU. The field
/// is baked here, the first time a roofed place is entered; the paints are
/// told the frame after, so they are rebuilt on the new texture.
fn tell(
    sim: Res<crate::Sim>,
    stream: Res<crate::stream::Stream>,
    mut baked: ResMut<Baked>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let want = if crate::cave::roofed(&sim) && field_on() {
        // This frame's origin, or nothing yet: the stream has not placed
        // the map.
        let Some(origin) = stream.origin() else {
            return;
        };
        if !baked.0 {
            baked.0 = true;
            images.insert(crate::paint::GLOW.id(), baked_image());
            return;
        }
        Vec4::new(origin.x, origin.z, origin.y, 1.0)
    } else {
        Vec4::ZERO
    };
    let late: Vec<AssetId<Paint>> = paints
        .iter()
        .filter(|(_, p)| p.glow != want)
        .map(|(id, _)| id)
        .collect();
    for id in late {
        if let Some(p) = paints.get_mut(id) {
            p.glow = want;
        }
    }
}

/// How many point lights the pool has.
pub const POOL: usize = 8;
/// How far from the camera a cluster may be to be given one, and how far
/// its light reaches, metres.
const POOL_FROM: f32 = 170.0;
const POOL_RANGE: f32 = 150.0;
/// Frames a light takes to come up or go out.
const FADE_FRAMES: f32 = 45.0;

/// One of the pool's lights: which slot, and what it is lighting.
#[derive(Component)]
struct PoolLight(usize);

/// **Who has each light, and how bright it is**: fixed arrays.
#[derive(Resource)]
struct Pool {
    root: Option<Entity>,
    /// The cluster each slot is lighting, and how far up it is (0..1).
    held: [Option<u32>; POOL],
    level: [f32; POOL],
}

impl Default for Pool {
    fn default() -> Self {
        Pool {
            root: None,
            held: [None; POOL],
            level: [0.0; POOL],
        }
    }
}

/// **The point lights, given each frame to the clusters nearest the
/// camera.** The nearest [`POOL`] are found by one pass over the table into a
/// fixed array; a slot holding one that is no longer wanted fades out, and
/// a free slot takes a wanted one that has none, fading in, so a light never
/// pops from one cluster to another.
#[allow(clippy::type_complexity)]
fn lights(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    stream: Res<crate::stream::Stream>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut pool: ResMut<Pool>,
    mut lamps: Query<(
        Entity,
        &PoolLight,
        &mut PointLight,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let on = crate::cave::roofed(&sim) && pool_on();
    if !on {
        // Out of the roofed place: the lights go with it, not left at 18
        // million lumens on the persistent root.
        if pool.root.is_some() {
            for (e, _, mut light, _, mut seen) in &mut lamps {
                light.intensity = 0.0;
                *seen = Visibility::Hidden;
                commands.entity(e).despawn();
            }
            *pool = Pool::default();
        }
        return;
    }
    let root = stream.root();
    if !on || root.is_none() || root != pool.root {
        // Gone with the root, or not wanted: forget the slots; spawn afresh.
        if pool.root.is_some() && pool.root != root {
            *pool = Pool::default();
        }
        let Some(r) = root else {
            return;
        };
        pool.root = Some(r);
        for k in 0..POOL {
            commands.spawn((
                PointLight {
                    color: Color::srgb(
                        look::crystal::LIGHT[0],
                        look::crystal::LIGHT[1],
                        look::crystal::LIGHT[2],
                    ),
                    intensity: 0.0,
                    range: POOL_RANGE,
                    radius: 0.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::default(),
                Visibility::Hidden,
                PoolLight(k),
                ChildOf(r),
            ));
        }
        return;
    }
    let (Some(origin), Ok(cam)) = (stream.origin(), cameras.single()) else {
        return;
    };
    let eye = cam.translation() + origin;
    let table = crystals::table();
    // The nearest POOL, by distance from the camera, into fixed arrays.
    let mut best = [f32::MAX; POOL];
    let mut who = [u32::MAX; POOL];
    for (i, c) in table.iter().enumerate() {
        let p = at_of(c) + dir_of(c) * (0.6 * c.size as f32);
        let d = p.distance_squared(eye);
        if d > POOL_FROM * POOL_FROM || d >= best[POOL - 1] {
            continue;
        }
        let mut k = POOL - 1;
        while k > 0 && best[k - 1] > d {
            best[k] = best[k - 1];
            who[k] = who[k - 1];
            k -= 1;
        }
        best[k] = d;
        who[k] = i as u32;
    }
    let step = 1.0 / FADE_FRAMES;
    for s in 0..POOL {
        match pool.held[s] {
            Some(id) if who.contains(&id) => pool.level[s] = (pool.level[s] + step).min(1.0),
            Some(_) => {
                pool.level[s] -= step;
                if pool.level[s] <= 0.0 {
                    pool.level[s] = 0.0;
                    pool.held[s] = None;
                }
            }
            None => {}
        }
    }
    for &id in who.iter().filter(|&&id| id != u32::MAX) {
        if pool.held.contains(&Some(id)) {
            continue;
        }
        if let Some(s) = pool.held.iter().position(|h| h.is_none()) {
            pool.held[s] = Some(id);
            pool.level[s] = 0.0;
        }
    }
    for (_, slot, mut light, mut at, mut seen) in &mut lamps {
        let s = slot.0;
        match pool.held[s] {
            Some(id) => {
                let c = &table[id as usize];
                let k = pool.level[s];
                let k = k * k * (3.0 - 2.0 * k);
                light.intensity = look::crystal::pool_lumens(c.size) * k;
                at.translation = at_of(c) + dir_of(c) * (0.6 * c.size as f32);
                *seen = if k > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            None => {
                light.intensity = 0.0;
                *seen = Visibility::Hidden;
            }
        }
    }
}

pub struct CrystalPlugin;

impl Plugin for CrystalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pool>()
            .init_resource::<Baked>()
            .add_systems(
                Update,
                (tell, lights, crate::scale::run, crate::scale::drift).after(crate::stream::stream),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader reads the grid where `look` baked it.
    /// A colour as the shader writes it: linear, four places.
    fn vec3(c: [f32; 3]) -> String {
        let l = look::tint::linear(c);
        format!("vec3<f32>({:.4}, {:.4}, {:.4})", l[0], l[1], l[2])
    }

    #[test]
    fn the_shader_reads_the_grid_where_it_was_baked() {
        let wgsl = include_str!("paint.wgsl");
        let [x, z] = look::crystal::MIN;
        for want in [
            format!("const GLOW_MIN: vec2<f32> = vec2<f32>({x:.1}, {z:.1});"),
            format!(
                "const GLOW_SPAN: f32 = {:.1};",
                look::crystal::CELL * look::crystal::SIDE as f32
            ),
            format!("const GLOW_GAIN: f32 = {:.1};", look::crystal::GAIN),
            format!(
                "const GLOW_LIGHT: vec3<f32> = {};",
                vec3(look::crystal::LIGHT)
            ),
            format!(
                "const GLOW_SKY: vec3<f32> = {};",
                vec3(look::crystal::SKY_LIGHT)
            ),
            format!(
                "const GLOW_SHAPE_FLOOR: f32 = {:.1};",
                look::crystal::SHAPE_FLOOR
            ),
            format!(
                "const GLOW_SHAPE_TURN: f32 = {:.2};",
                look::crystal::SHAPE_TURN
            ),
            format!("const DAY_Y: f32 = {:.1};", look::crystal::DAY_Y),
            format!("const DAY_LUX: f32 = {:.1};", look::crystal::DAY_LUX),
        ] {
            assert!(wgsl.contains(&want), "paint.wgsl: {want}");
        }
    }

    #[test]
    fn a_chunks_distances_are_flat_and_the_near_is_not_the_far() {
        let (n, f) = distances(Layer::Near, (0, 0), Vec3::new(24.0, 0.0, 24.0));
        assert_eq!(n, 0.0);
        assert!(f > 30.0);
    }
}
