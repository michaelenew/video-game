//! **The Underfall's bred creatures, drawn as animals** (the owner,
//! 2026-12-23: "still just glue blocks"; `docs/world/look18/grown/PLAN.md`):
//! one skinned body a creature in place of a box a part.
//!
//! The body is grown from the genome ([`crate::bred::anatomy_of`]) over the
//! very boxes a blow is tested against, **offline** -- growing takes seconds
//! -- and kept as a file a kind (`assets/bred/`). `./scripts/bake-bred.sh`
//! writes them, and a test here holds each to its genome. Each frame a joint
//! a part is moved from the part's box at rest to its box now
//! (`view::bred`), so a stride, a windup and a strike are the simulation's,
//! and nothing here reads a clock.
//!
//! A kind with no file is drawn as its boxes (`crate::wild`), and so are a
//! creature's stone parts, which glow through a windup.

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::primitives::Aabb;
#[cfg(test)]
use look::brood;
use sim::beast::MAX_PARTS;
use sim::breed::world::{self, ALL, Live, PartBox};
use view::bred::{Frame, Joint, LODS};

use crate::still::SkinMaterial;
use crate::wild::Coats;

/// The kinds with a baked file. A kind is added here and then baked.
///
/// Only what a player would see as an animal and not as its boxes: a file is
/// about 0.7 MB for a browser to fetch. 2, 3, 5, 13, 15, 16, 22 and 25
/// pass the tests too and look much as their boxes do
/// (`docs/world/look19/grown/`).
pub const BAKED: &[usize] = &[
    3,
    4,
    7,
    17,
    24,
    25,
    26,
    29,
    31,
    sim::breed::homes::FIRST_HUNT,
];

#[cfg(test)]
/// The grids a body is grown on, across its longest side.
const CELLS: [f32; LODS] = [125.0, 68.0, 40.0];

/// The file's layout: raised when it changes, so an old file fails the test.
const VERSION: u32 = 2;
const MAGIC: &[u8; 4] = b"BRD1";

/// One grid of a baked body.
#[derive(Default)]
pub struct Grid {
    /// At rest, in the body's frame, metres.
    pub at: Vec<[f32; 3]>,
    pub normal: Vec<[f32; 3]>,
    /// Linear.
    pub colour: Vec<[f32; 4]>,
    /// Up to four parts, and how much each carries the vertex.
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    /// What the skin's shader reads: how much stone, soft or hard it is.
    pub what: Vec<f32>,
    pub indices: Vec<u32>,
}

/// A kind's baked body.
#[derive(Asset, TypePath, Default)]
pub struct BredFile {
    pub hash: u64,
    /// Each part's box at rest.
    pub rest: Vec<Frame>,
    pub grids: [Grid; LODS],
}

const BLANK: PartBox = PartBox {
    centre: sim::V3::ZERO,
    axes: [sim::V3::ZERO; 3],
    half: sim::V3::ZERO,
    name: "",
};

/// A kind's body at rest, as the simulation poses it: standing at the origin,
/// facing ahead.
pub fn rest_boxes(kind: usize) -> Vec<PartBox> {
    let live = world::Live {
        kind: kind as u8,
        health: 1,
        ..world::Live::EMPTY
    };
    let mut boxes = [BLANK; MAX_PARTS];
    let n = world::boxes(&live, 0, sim::V3::ZERO, &mut boxes);
    boxes[..n].to_vec()
}

/// What a file is held to: the genome and the body it builds to (so a kind
/// bred again, or built differently, fails), and the file's layout.
pub fn hash_of(kind: usize) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut put = |bytes: &[u8]| {
        for &b in bytes {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    };
    put(&VERSION.to_le_bytes());
    put(format!("{:?}", world::genome_of(kind)).as_bytes());
    for b in rest_boxes(kind) {
        for v in [b.centre, b.axes[0], b.axes[2], b.half] {
            for x in [v.x, v.y, v.z] {
                put(&x.raw().to_le_bytes());
            }
        }
    }
    h
}

/// The file of a dev stand's body (`BAKE_STAND`): its pick and the length it is
/// stood at, which are what it is a body of.
pub fn stand_path(pick: i32) -> String {
    format!(
        "bred/stand/{pick:02}_{}.bred",
        sim::tuning::bred_stand_length()
    )
}

/// The file of a kind, under the assets.
pub fn path_of(kind: usize) -> String {
    format!("bred/{kind:02}.bred")
}

// ---------------------------------------------------------------------------
// The file
// ---------------------------------------------------------------------------

/// Gamma for a stored colour: eight bits spent where the eye looks.
const GAMMA: f32 = 2.2;

#[cfg(test)]
/// A body as bytes: positions on sixteen bits across the body's own bounds,
/// normals, colours and weights on eight.
pub fn encode(file: &BredFile) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&file.hash.to_le_bytes());
    out.push(file.rest.len() as u8);
    for f in &file.rest {
        for x in
            f.at.iter()
                .chain(f.turn.iter().flatten())
                .chain(f.half.iter())
        {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
    for g in &file.grids {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &g.at {
            lo = lo.min(Vec3::from(*p));
            hi = hi.max(Vec3::from(*p));
        }
        let size = (hi - lo).max(Vec3::splat(1e-3));
        out.extend_from_slice(&(g.at.len() as u32).to_le_bytes());
        out.extend_from_slice(&(g.indices.len() as u32).to_le_bytes());
        for x in lo.to_array().iter().chain(size.to_array().iter()) {
            out.extend_from_slice(&x.to_le_bytes());
        }
        let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        for i in 0..g.at.len() {
            let p = (Vec3::from(g.at[i]) - lo) / size;
            for x in p.to_array() {
                out.extend_from_slice(&((x * 65535.0 + 0.5) as u16).to_le_bytes());
            }
            out.extend(g.normal[i].map(|x| byte(x * 0.5 + 0.5)));
            out.extend(std::array::from_fn::<u8, 3, _>(|k| {
                byte(g.colour[i][k].max(0.0).powf(1.0 / GAMMA))
            }));
            out.extend(g.joints[i].map(|j| j as u8));
            out.extend(g.weights[i].map(byte));
            // -1 (hard) to 4 (soft).
            out.push(byte((g.what[i] + 1.0) / 5.0));
        }
        for &i in &g.indices {
            if g.at.len() <= u16::MAX as usize {
                out.extend_from_slice(&(i as u16).to_le_bytes());
            } else {
                out.extend_from_slice(&i.to_le_bytes());
            }
        }
    }
    out
}

/// [`encode`] read back. `None` for a file that is not one, or is cut short.
pub fn decode(bytes: &[u8]) -> Option<BredFile> {
    let mut at = 0usize;
    let mut take = |n: usize| {
        let s = bytes.get(at..at + n)?;
        at += n;
        Some(s)
    };
    macro_rules! num {
        ($t:ty) => {
            <$t>::from_le_bytes(take(size_of::<$t>())?.try_into().ok()?)
        };
    }
    if take(4)? != MAGIC {
        return None;
    }
    let hash = num!(u64);
    let parts = take(1)?[0] as usize;
    if parts > MAX_PARTS {
        return None;
    }
    let mut rest = Vec::with_capacity(parts);
    for _ in 0..parts {
        let mut x = [0.0f32; 15];
        for v in &mut x {
            *v = num!(f32);
        }
        rest.push(Frame {
            at: [x[0], x[1], x[2]],
            turn: [[x[3], x[4], x[5]], [x[6], x[7], x[8]], [x[9], x[10], x[11]]],
            half: [x[12], x[13], x[14]],
        });
    }
    let mut grids: [Grid; LODS] = Default::default();
    for g in &mut grids {
        let n = num!(u32) as usize;
        let t = num!(u32) as usize;
        if n > 1 << 20 || t > 1 << 22 {
            return None;
        }
        let mut b = [0.0f32; 6];
        for v in &mut b {
            *v = num!(f32);
        }
        for _ in 0..n {
            let mut p = [0.0f32; 3];
            for (k, v) in p.iter_mut().enumerate() {
                *v = b[k] + num!(u16) as f32 / 65535.0 * b[3 + k];
            }
            g.at.push(p);
            let s = take(3 + 3 + 4 + 4 + 1)?;
            let unit = |x: u8| x as f32 / 255.0;
            g.normal.push(
                Vec3::new(unit(s[0]), unit(s[1]), unit(s[2]))
                    .mul_add(Vec3::splat(2.0), Vec3::NEG_ONE)
                    .normalize_or(Vec3::Y)
                    .to_array(),
            );
            g.colour.push([
                unit(s[3]).powf(GAMMA),
                unit(s[4]).powf(GAMMA),
                unit(s[5]).powf(GAMMA),
                1.0,
            ]);
            g.joints.push([s[6], s[7], s[8], s[9]].map(u16::from));
            let w = [s[10], s[11], s[12], s[13]].map(unit);
            let sum: f32 = w.iter().sum::<f32>().max(1e-3);
            g.weights.push(w.map(|x| x / sum));
            g.what.push(unit(s[14]) * 5.0 - 1.0);
        }
        for _ in 0..t {
            let i = if n <= u16::MAX as usize {
                num!(u16) as u32
            } else {
                num!(u32)
            };
            if i as usize >= n {
                return None;
            }
            g.indices.push(i);
        }
    }
    Some(BredFile { hash, rest, grids })
}

fn mesh_of(g: &Grid) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, g.at.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, g.normal.clone())
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        g.at.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_1,
        g.at.iter()
            .zip(&g.what)
            .map(|(p, w)| [p[2], *w])
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, g.colour.clone())
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(g.joints.clone()),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, g.weights.clone())
    .with_inserted_indices(Indices::U32(g.indices.clone()))
}

#[derive(Default)]
struct Loader;

impl AssetLoader for Loader {
    type Asset = BredFile;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<BredFile, std::io::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        decode(&bytes).ok_or_else(|| std::io::Error::other("not a baked body"))
    }

    fn extensions(&self) -> &[&str] {
        &["bred"]
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// How many bodies there are: one a kind, awake, asleep or a carcass
/// (`Pool::body_of`).
pub const POOL: usize = BAKED.len();

/// One body's entity, and whether it is casting shadows now.
#[derive(Clone, Copy)]
struct Body {
    entity: Entity,
    casting: bool,
}

/// One kind, loaded.
struct Kind {
    /// Its skin paled, a light blow\'s and a heavy one\'s (`hitfx`).
    pale: [Handle<SkinMaterial>; 2],
    kind: usize,
    rest: Vec<Frame>,
    length: f32,
    /// Where the eyes sit: how far out from the head's middle the skin is
    /// there, as a share of the head box's width.
    eye_out: f32,
    /// A body a grid.
    bodies: [Body; LODS],
    /// What its joints were last put to: the same again is the same picture.
    posed: Option<(Live, sim::V3, u64)>,
}

#[derive(Resource)]
pub struct Herd {
    /// Asked for once the place is one that keeps creatures.
    asked: Vec<(usize, Handle<BredFile>)>,
    kinds: Vec<Kind>,
    joints: [[Entity; MAX_PARTS]; POOL],
    lod: [usize; POOL],
    frames: u32,
    /// `SHOT_BOXES=1`: the boxes a blow is tested against, drawn as lines
    /// over every creature, to compare the skin with them in a picture.
    outline: bool,
    /// The bred creatures as their boxes: `--box-bred` for them alone (to
    /// compare and to time), `--box-creatures` for every creature.
    boxes: bool,
}

impl Herd {
    /// How far out a grown head's skin is where its eyes sit
    /// ([`eye_out`]), for a kind drawn grown.
    pub fn eye_out(&self, kind: usize) -> Option<f32> {
        self.draws(kind)
            .then(|| self.kinds.iter().find(|k| k.kind == kind))
            .flatten()
            .map(|k| k.eye_out)
    }

    /// Is this kind drawn as a grown body now?
    pub fn draws(&self, kind: usize) -> bool {
        !self.boxes && self.kinds.iter().any(|k| k.kind == kind)
    }
}

pub struct BredSkinPlugin;

impl Plugin for BredSkinPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<BredFile>()
            .init_asset_loader::<Loader>()
            .add_systems(Startup, setup)
            .add_systems(Update, (load, place.after(crate::sighted::update)));
    }
}

fn setup(mut commands: Commands) {
    let joints =
        std::array::from_fn(|_| std::array::from_fn(|_| commands.spawn(Transform::default()).id()));
    commands.insert_resource(Herd {
        asked: Vec::with_capacity(ALL),
        kinds: Vec::with_capacity(ALL),
        joints,
        lod: [0; POOL],
        frames: 0,
        outline: crate::platform::env("SHOT_BOXES").is_some(),
        boxes: crate::grown::off() || crate::platform::flag("--box-bred"),
    });
}

/// Ask for the place's files as soon as it keeps creatures, and make each
/// kind's bodies as its file arrives.
#[allow(clippy::too_many_arguments)]
fn load(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    server: Res<AssetServer>,
    herd: Option<ResMut<Herd>>,
    coats: Option<Res<Coats>>,
    mut files: ResMut<Assets<BredFile>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
) {
    let (Some(mut herd), Some(coats)) = (herd, coats) else {
        return;
    };
    let w = &sim.cur;
    if !w.bred.on || herd.boxes {
        return;
    }
    herd.frames = herd.frames.saturating_add(1);
    if herd.asked.is_empty() && herd.kinds.is_empty() {
        let place = world::kinds_of(w.arena);
        for &kind in BAKED.iter().filter(|k| place.contains(k)) {
            herd.asked.push((kind, server.load(path_of(kind))));
        }
    }
    // **The first hunt's quarry** is drawn grown from its own baked file (its body
    // is the generator's, `breed::first_hunt`), unless a dev pick stands another
    // body in its place (below).
    let quarry = sim::breed::homes::FIRST_HUNT;
    if w.bred.first_hunt != world::FirstHunt::Off
        && sim::breed::stand::pick_of(quarry) == 0
        && BAKED.contains(&quarry)
        && !herd.kinds.iter().any(|k| k.kind == quarry)
        && !herd.asked.iter().any(|(k, _)| *k == quarry)
    {
        herd.asked.push((quarry, server.load(path_of(quarry))));
    }
    // **A dev stand** (`scripts/stand-line-up.sh`): a body of the generator's
    // standing in the first hunt's quarry's place or a small one's is drawn
    // grown if its file was baked (`BAKE_STAND`), not as its boxes.
    if w.bred.first_hunt != world::FirstHunt::Off {
        for kind in sim::breed::homes::FIRST_HUNT..=sim::breed::homes::FIRST_SMALL[2] {
            let pick = sim::breed::stand::pick_of(kind);
            if pick > 0
                && !herd.kinds.iter().any(|k| k.kind == kind)
                && !herd.asked.iter().any(|(k, _)| *k == kind)
            {
                herd.asked.push((kind, server.load(stand_path(pick))));
            }
        }
    }
    while let Some(i) = herd.asked.iter().position(|(_, h)| files.contains(h)) {
        let (kind, handle) = herd.asked.swap_remove(i);
        let Some(file) = files.remove(&handle) else {
            continue;
        };
        if file.hash != hash_of(kind) {
            eprintln!("bred kind {kind}: its baked body is stale; ./scripts/bake-bred.sh");
            continue;
        }
        let inverse: Vec<Mat4> = file.rest.iter().map(|f| rest_matrix(f).inverse()).collect();
        let binds = binds.add(inverse);
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &file.grids[0].at {
            lo = lo.min(Vec3::from(*p));
            hi = hi.max(Vec3::from(*p));
        }
        let length = (hi.x - lo.x).max(0.3);
        // Every pose it takes lies inside this, round where it stands.
        let reach = (hi - lo).length() + 1.0;
        let cull = Aabb::from_min_max(Vec3::splat(-reach), Vec3::splat(reach));
        let skin = coats.skin_of(kind).clone();
        // Its skin struck (`hitfx::struck_look`), made now so that it is
        // there for the first blow.
        let light = look::brood::coats()
            .get(kind)
            .is_some_and(|c| crate::hitfx::light_coat(c.flank));
        let pale = [false, true].map(|hard| {
            let mut struck = skins.get(&skin).cloned()?;
            crate::hitfx::struck_look(&mut struck.base, light, hard);
            Some(skins.add(struck))
        });
        let pale = pale.map(|h| h.unwrap_or_else(|| skin.clone()));
        let handles: [Handle<Mesh>; LODS] =
            std::array::from_fn(|g| meshes.add(mesh_of(&file.grids[g])));
        let parts = file.rest.len();
        let eye_out = rest_boxes(kind)
            .iter()
            .position(|b| b.name == "head")
            .map_or(0.47, |head| eye_out(&file.grids[0], &file.rest[head], head));
        let own = herd.kinds.len();
        let bodies = std::array::from_fn(|g| Body {
            entity: commands
                .spawn((
                    Mesh3d(handles[g].clone()),
                    MeshMaterial3d(skin.clone()),
                    SkinnedMesh {
                        inverse_bindposes: binds.clone(),
                        joints: herd.joints[own][..parts].to_vec(),
                    },
                    Transform::default(),
                    Visibility::Hidden,
                    cull,
                ))
                .id(),
            casting: true,
        });
        if crate::platform::flag("--profile") {
            eprintln!(
                "bred kind {kind}: body ready {} frames after the place was, {} vertices",
                herd.frames,
                file.grids[0].at.len()
            );
        }
        herd.kinds.push(Kind {
            kind,
            pale,
            rest: file.rest,
            length,
            eye_out,
            bodies,
            posed: None,
        });
    }
}

/// The boxes' eyes sit on the box's side (`wild::place`: forward and high,
/// at 0.47 of its width); a grown head is fuller or leaner than its box, so
/// its eyes go where its skin is there. A share of the box's width.
pub fn eye_out(g: &Grid, head: &Frame, part: usize) -> f32 {
    let at = [
        head.half[0] * 2.0 * EYE_AT[0],
        head.half[1] * 2.0 * EYE_AT[1],
    ];
    let near = head.half[1].min(head.half[2]) * 0.3;
    // Only the head's own skin: a collar standing behind the skull is wider than
    // the head and was measured as its face, which put the eye on the collar.
    let out =
        g.at.iter()
            .enumerate()
            .filter(|(i, _)| {
                g.joints[*i]
                    .iter()
                    .zip(g.weights[*i])
                    .any(|(j, w)| *j as usize == part && w > 0.5)
            })
            .map(|(_, &p)| head.inverse_point(p))
            .filter(|q| (q[0] - at[0]).hypot(q[1] - at[1]) < near)
            .map(|q| q[2].abs())
            .filter(|&z| z < head.half[2] * 2.0)
            .fold(0.0f32, f32::max);
    if out > 0.0 {
        out / (head.half[2] * 2.0)
    } else {
        0.47
    }
}

/// A part's rest frame as a matrix: its turn, then its place.
fn rest_matrix(f: &Frame) -> Mat4 {
    Mat4::from_cols(
        Vec3::from(f.turn[0]).extend(0.0),
        Vec3::from(f.turn[1]).extend(0.0),
        Vec3::from(f.turn[2]).extend(0.0),
        Vec3::from(f.at).extend(1.0),
    )
}

/// **Is the camera's arm near this body at all**: within the body's reach and
/// the cut-away's of the line from the eye to the fighter. Only then are its
/// parts tested against the arm (`cut_parts`).
fn arm_near(l: &Live, boom: &crate::beast::Boom) -> bool {
    let bound = world::bound_at(l).to_f32_for_render();
    let p = world::stands(l);
    let at = Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    );
    let arm = boom.to - boom.eye;
    if arm.length_squared() < 1e-4 {
        return false;
    }
    let along = ((at - boom.eye).dot(arm) / arm.length_squared()).clamp(0.0, 1.0);
    (boom.eye + arm * along).distance(at) < bound + crate::beast::ARM_CLEAR
}

/// **Which parts the arm runs through**, one bit each (the same test the boxes
/// are cut by, `Boom::cuts`; not the gland, the flash's warning).
fn cut_parts(boxes: &[world::PartBox], boom: &crate::beast::Boom) -> u64 {
    let mut mask = 0u64;
    for (i, b) in boxes.iter().enumerate().take(64) {
        if b.name.starts_with("gland") {
            continue;
        }
        let (turn, size) = crate::wild::placed(b);
        let p = b.centre;
        let at = Vec3::new(
            p.x.to_f32_for_render(),
            p.y.to_f32_for_render(),
            p.z.to_f32_for_render(),
        );
        if boom.passes_through(at, turn * Vec3::X, turn * Vec3::Y, size) {
            mask |= 1 << i;
        }
    }
    mask
}

fn transform_of(j: &Joint) -> Transform {
    Transform {
        translation: Vec3::from(j.at),
        rotation: Quat::from_array(j.turn),
        scale: Vec3::from(j.scale),
    }
}

/// Pose every creature whose kind has a body: awake, asleep at its home, or
/// lying dead. Nothing here allocates:
/// the shadow marker is a command only on the frame it flips.
#[allow(clippy::too_many_arguments)]
pub(crate) fn place(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    herd: Option<ResMut<Herd>>,
    coats: Option<Res<Coats>>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut transforms: Query<&mut Transform>,
    mut bodies: Query<(&mut Visibility, &mut MeshMaterial3d<SkinMaterial>)>,
    boom: Res<crate::beast::Boom>,
    mut lines: Gizmos,
    stricken: Res<crate::hitfx::Stricken>,
    storey: Res<crate::storey::Storey>,
) {
    let (Some(mut herd), Some(coats)) = (herd, coats) else {
        return;
    };
    let herd = &mut *herd;
    if herd.outline && sim.cur.bred.on && !storey.bowl() {
        let origin = sim.cur.map_origin();
        let mut boxes = [BLANK; MAX_PARTS];
        for live in &sim.cur.bred.live {
            let n = world::boxes(live, sim.cur.frame as i32, origin, &mut boxes);
            for b in &boxes[..n] {
                let (turn, size) = crate::wild::placed(b);
                let p = b.centre;
                lines.cuboid(
                    Transform {
                        translation: Vec3::new(
                            p.x.to_f32_for_render(),
                            p.y.to_f32_for_render(),
                            p.z.to_f32_for_render(),
                        ),
                        rotation: turn,
                        scale: size,
                    },
                    Color::srgb(0.2, 1.0, 0.9),
                );
            }
        }
    }
    if herd.kinds.is_empty() {
        return;
    }
    let w = &sim.cur;
    let origin = w.map_origin();
    let ground = w.terrain();
    let eye = camera
        .single()
        .map(|c| c.translation())
        .unwrap_or(Vec3::splat(f32::MAX));
    let high = world::on_the_lid(w);
    let mut boxes = [BLANK; MAX_PARTS];
    for (own, kind) in herd.kinds.iter_mut().enumerate() {
        let of = kind.kind;
        // A living swarm is drawn as its members (`wild::place_mites`); a
        // resting body as far off as the simulation counts one as seen.
        let live = (w.bred.on && !storey.bowl() && w.bred.drawn(w.arena).any(|k| k == of))
            .then(|| w.bred.body_of(of, w.frame as i32, origin, &ground, high))
            .flatten()
            .filter(|l| world::swarm_of(l).is_none());
        let at = live.map_or(Vec3::ZERO, |l| {
            let p = l.pos();
            Vec3::new(
                p.x.to_f32_for_render(),
                p.y.to_f32_for_render(),
                p.z.to_f32_for_render(),
            )
        });
        let d = eye.distance(at);
        let awake = w.bred.slot_of(of).is_some();
        let live = live.filter(|_| awake || d < world::SEEN_FROM.to_f32_for_render());
        let here = live.is_some();
        if let Some(l) = &live {
            herd.lod[own] = view::bred::grid(herd.lod[own], d, kind.length);
            // Struck, it rocks away from the blow about its foot, and is
            // posed afresh each picture until it is back.
            let jolt = stricken.bred(w, of);
            let rocking = jolt.stamp != 0;
            // **Parts the camera's arm runs through are drawn away**, the grown
            // skin staying (2026-12-28: it fell to its boxes whenever the arm
            // came within about thirteen metres, so a fight looked at its
            // quarry as boxes). The body is skinned, so a part's joint scaled
            // to nothing takes that part's skin with it. Only asked when the
            // arm is near the body at all.
            let mut mask = 0u64;
            let mut known = None;
            if arm_near(l, &boom) {
                let n = world::boxes(l, w.frame as i32, origin, &mut boxes);
                view::wild::fall(l, &ground, &mut boxes[..n]);
                view::wild::spent(l, &mut boxes[..n]);
                crate::flash::swell_gland(w, l, &mut boxes[..n]);
                mask = cut_parts(&boxes[..n], &boom);
                known = Some(n);
            }
            if rocking || kind.posed != Some((*l, origin, mask)) {
                kind.posed = (!rocking).then_some((*l, origin, mask));
                let n = known.unwrap_or_else(|| {
                    let n = world::boxes(l, w.frame as i32, origin, &mut boxes);
                    // Dead, it falls as its boxes do.
                    view::wild::fall(l, &ground, &mut boxes[..n]);
                    crate::flash::swell_gland(w, l, &mut boxes[..n]);
                    n
                });
                for (i, b) in boxes[..n].iter().enumerate() {
                    let rest = kind.rest.get(i);
                    let joint = if mask >> i & 1 == 1 {
                        // Hidden where the part IS, not at the world's origin:
                        // a vertex weighted partly to this joint and partly to
                        // its neighbour is pulled toward the joint, and from
                        // the origin that was a black slab across the screen
                        // (2026-12-28, the first-hunt quarry's flank).
                        Frame::of(b)
                            .zip(rest)
                            .map_or(Joint::HIDDEN, |(f, r)| Joint {
                                scale: [0.02; 3],
                                ..f.joint(r)
                            })
                    } else {
                        Frame::of(b)
                            .zip(rest)
                            .map_or(Joint::HIDDEN, |(f, r)| f.joint(r))
                    };
                    if let Ok(mut t) = transforms.get_mut(herd.joints[own][i]) {
                        *t = transform_of(&joint);
                        if rocking {
                            jolt.apply(&mut t);
                        }
                    }
                }
            }
        }
        for (g, body) in kind.bodies.iter_mut().enumerate() {
            let on = here && g == herd.lod[own];
            let Ok((mut visible, mut material)) = bodies.get_mut(body.entity) else {
                continue;
            };
            let want = if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *visible != want {
                *visible = want;
            }
            if !on {
                continue;
            }
            // Struck, it pales for a moment, whatever else it is doing; the
            // teacher's body dims while its flash gathers.
            let dim = live
                .as_ref()
                .filter(|l| crate::flash::body_dim(w, l).is_some())
                .and_then(|_| w.bred.slot_of(of));
            let skin = match (stricken.bred(w, of).pale, dim) {
                (0, None) => coats.skin_of(kind.kind),
                (0, Some(slot)) => &coats.dim[slot],
                (n, _) => &kind.pale[usize::from(n.min(2)) - 1],
            };
            if material.0 != *skin {
                material.0 = skin.clone();
            }
            if let Ok(mut t) = transforms.get_mut(body.entity) {
                t.translation = at;
            }
            let cast = !view::bred::beyond(!body.casting, d, view::bred::SHADOW_AT);
            if cast != body.casting {
                body.casting = cast;
                if cast {
                    commands.entity(body.entity).remove::<NotShadowCaster>();
                } else {
                    commands.entity(body.entity).insert(NotShadowCaster);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The bake
// ---------------------------------------------------------------------------

/// Which limb a box is of, its mass at the hip with it; `None` for the trunk
/// and all it carries.
#[cfg(test)]
fn chain_of(name: &str) -> Option<&str> {
    ["fore.", "midfore.", "midhind.", "hind."]
        .iter()
        .any(|p| name.starts_with(p))
        .then(|| {
            name.strip_suffix(".root")
                .or_else(|| name.strip_suffix(".lower"))
                .or_else(|| name.strip_suffix(".foot"))
                .unwrap_or(name)
        })
}

/// How far a trunk's skin stands off its box before the rest of the way is
/// drawn in, metres, and the share of that rest it keeps.
#[cfg(test)]
const PROUD: f32 = 0.01;
#[cfg(test)]
const PROUD_KEPT: f32 = 0.3;

/// The point of a box's surface nearest a point outside it.
#[cfg(test)]
fn on_box(f: &Frame, p: Vec3) -> Vec3 {
    let q = Vec3::from(f.inverse_point(p.to_array())).clamp(-Vec3::from(f.half), f.half.into());
    Vec3::from(f.at)
        + Vec3::from(f.turn[0]) * q.x
        + Vec3::from(f.turn[1]) * q.y
        + Vec3::from(f.turn[2]) * q.z
}

/// **A box inside another still has its skin.** A leg's mass at the hip is
/// deeper than the thigh's top and the trunk is deeper than the mass, so by
/// nearness alone the thicker box took all the skin over the thinner one,
/// which then moved off with none. So the trunk's skin by a mass goes with
/// the mass, and a mass's skin by its limb goes with the limb; each hands on
/// wholly within a share of the mass's thickness and by nothing at twice it,
/// so there is no seam.
#[cfg(test)]
fn hand_on(
    held: &mut [f32; MAX_PARTS],
    rest: &[Frame],
    p: Vec3,
    primary: usize,
    trunk: &[bool; MAX_PARTS],
    root: usize,
    limb: usize,
) {
    let thick = Vec3::from(rest[root].half).min_element();
    let (to, reach) = if primary == root {
        (limb, thick * 0.75)
    } else if trunk[primary] {
        (root, thick)
    } else {
        return;
    };
    let x = ((2.0 * reach - box_distance(&rest[to], p)) / reach.max(1e-3)).clamp(0.0, 1.0);
    let share = x * x * (3.0 - 2.0 * x);
    for w in held.iter_mut() {
        *w *= 1.0 - share;
    }
    held[to] += share;
}

#[cfg(test)]
/// How far a point is from the surface of a part's box, negative inside.
fn box_distance(f: &Frame, p: Vec3) -> f32 {
    let q = Vec3::from(f.inverse_point(p.to_array())).abs() - Vec3::from(f.half);
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0)
}

/// A head's mouth and eye sockets, painted: dark where the jaw shuts and
/// round where each eye sits.
#[cfg(test)]
#[derive(Clone, Copy)]
struct Face {
    head: Frame,
    eye: f32,
}

#[cfg(test)]
impl Face {
    fn shade(&self, p: Vec3) -> f32 {
        let [x, y, z] = self.head.inverse_point(p.to_array());
        let h = self.head.half;
        if x.abs() > h[0] * 1.1 || y.abs() > h[2].max(h[1]) * 1.4 || z.abs() > h[2] * 1.4 {
            return 1.0;
        }
        // The mouth: a line along the front half, low on the face.
        if x > 0.0 && (y / h[1] + 0.48).abs() < 0.09 {
            return 0.3;
        }
        let r = eye_radius(&self.head, self.eye);
        let d = (x - EYE_AT[0] * 2.0 * h[0]).hypot(y - EYE_AT[1] * 2.0 * h[1]);
        if z.abs() > h[2] * 0.3 && d < r * 1.3 {
            0.5
        } else {
            1.0
        }
    }
}

/// Where a grown head's eyes are, along and up, as shares of its box.
pub const EYE_AT: [f32; 2] = [0.1, 0.16];

/// How big an eye is on a head (`wild::place`'s rule).
#[cfg(test)]
pub fn eye_radius(head: &Frame, size: f32) -> f32 {
    (head.half[1].min(head.half[2]) * size).clamp(0.035, 0.24)
}

/// **Grow a kind's body**: the whole file, from its genome. Seconds a kind:
/// run offline (`./scripts/bake-bred.sh`), never while playing.
#[cfg(test)]
pub fn bake(kind: usize) -> Option<BredFile> {
    let g = world::genome_of(kind);
    let boxes = rest_boxes(kind);
    let mut actor = sim::breed::actor::Actor::new(g, sim::V3::ZERO, sim::Fx::ZERO);
    let body = actor.body();
    let mut anatomy = crate::bred::anatomy_of(g, &body);
    let stone: Vec<bool> = boxes
        .iter()
        .map(|b| b.name.starts_with("look.stone."))
        .collect();
    let flesh = crate::bred::fleshed(&mut anatomy, g);
    // The cast's brows and jaws, placed off a head box, stand out of a bred
    // one's.
    anatomy.build.horns = 0.0;
    // Nor feelers, which stood a metre and more over every box.
    anatomy.build.antennae = 0.0;
    // The stone is drawn as its boxes, not as flesh.
    for (p, stone) in anatomy.parts.iter_mut().zip(&stone) {
        p.shape.hollow |= stone;
    }
    let rest: Vec<Frame> = boxes
        .iter()
        .map(|b| {
            Frame::of(b).unwrap_or(Frame {
                at: [0.0; 3],
                turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                half: [1e-3; 3],
            })
        })
        .collect();
    // A dev stand's body is no row of the table: its coat is its own genome's.
    let coat = match brood::coats().get(kind) {
        Some(c) => *c,
        None => brood::coat_of_genome(&crate::wild::coat_genome(kind)),
    };
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for f in &rest {
        let m = Mat3::from_cols(f.turn[0].into(), f.turn[1].into(), f.turn[2].into());
        let h = Vec3::from(f.half);
        let reach = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z;
        lo = lo.min(Vec3::from(f.at) - reach);
        hi = hi.max(Vec3::from(f.at) + reach);
    }
    let (length, height, floor) = ((hi.x - lo.x).max(0.3), (hi.y - lo.y).max(0.1), lo.y);
    // Whether two parts meet at a joint: a vertex is carried only by parts
    // that do, so a leg swinging past the belly does not drag its skin.
    let bone = |i: usize| anatomy.parts[i].shape.bone;
    let joined = |a: usize, b: usize| {
        let (x, y) = (bone(a), bone(b));
        x == y || anatomy.bones[x].parent == y || anatomy.bones[y].parent == x
    };
    let mut thick: Vec<f32> = rest
        .iter()
        .map(|f| Vec3::from(f.half).min_element() * 2.0)
        .collect();
    thick.sort_by(f32::total_cmp);
    let soft = (thick[thick.len() / 2] * 0.22).max(0.02);

    // Each leg's mass at the hip with the limb that hangs from it.
    let roots: Vec<(usize, usize)> = (0..rest.len())
        .filter_map(|r| {
            let limb = boxes[r].name.strip_suffix(".root")?;
            Some((r, boxes.iter().position(|b| b.name == limb)?))
        })
        .collect();
    let trunk: [bool; MAX_PARTS] = std::array::from_fn(|i| {
        boxes
            .get(i)
            .is_some_and(|b| ["haunch", "barrel", "shoulders", "thorax"].contains(&b.name))
    });

    let school = brood::accent_of(g);
    let shapes: [brood::Shape; MAX_PARTS] =
        std::array::from_fn(|i| boxes.get(i).map_or(brood::Shape::NONE, brood::Shape::of));
    let marks = school.map(|_| brood::marks(&shapes));

    let face = boxes.iter().position(|b| b.name == "head").map(|h| Face {
        head: rest[h],
        eye: brood::eyes(g).size,
    });

    let mut grids: [Grid; LODS] = Default::default();
    for (lod, out) in grids.iter_mut().enumerate() {
        // The part whose box a part is flesh of.
        let own = |i: usize| {
            if i < rest.len() {
                i
            } else {
                flesh.owner.get(i - rest.len()).copied().unwrap_or(0)
            }
        };
        // **A limb's skin meets the trunk's only inside them**: the trunk
        // and each limb are grown apart. Grown as one, two that touch at
        // rest were one skin, and a raised limb drew a sheet after it.
        // `None` of it all: the whole body's.
        let across = |of: Option<Option<&str>>| {
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for (i, f) in rest.iter().enumerate() {
                if of.is_none_or(|c| chain_of(boxes[i].name) == c) {
                    let r = Vec3::splat(Vec3::from(f.half).length());
                    lo = lo.min(Vec3::from(f.at) - r);
                    hi = hi.max(Vec3::from(f.at) + r);
                }
            }
            (hi - lo).max_element()
        };
        let whole = across(None);
        let mut chains: Vec<Option<&str>> = vec![None];
        for b in &boxes {
            let c = chain_of(b.name);
            if !chains.contains(&c) {
                chains.push(c);
            }
        }
        let (mut at, mut normal, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        let (mut paints, mut region, mut shade) = (Vec::new(), Vec::new(), Vec::new());
        let mut skin_of: Vec<Option<&str>> = Vec::new();
        for &chain in &chains {
            let mut apart = anatomy.clone();
            for (i, p) in apart.parts.iter_mut().enumerate() {
                p.shape.hollow |= chain_of(boxes[own(i)].name) != chain;
            }
            // What is grown off the legs and the head with them, not with
            // every part: else a paw far off is a second, larger body.
            apart
                .legs
                .retain(|l| chain_of(boxes[own(l.foot)].name) == chain);
            if chain.is_some() {
                // Nor what a head wears: it was grown again with every leg.
                apart.build.horns = 0.0;
                (apart.build.crest, apart.build.beak, apart.build.eyes) = (0.0, 0.0, 0.0);
                // The masses placed off a leg stand out of its boxes.
                apart.build.girth = apart.build.girth.min(1.0);
                apart.look.spikes = None;
            }
            // No sinew from a limb back into the trunk: it swung out with
            // the limb.
            if chain.is_some() {
                let of_chain: Vec<usize> = (0..rest.len())
                    .filter(|&i| chain_of(boxes[i].name) == chain)
                    .map(|i| anatomy.parts[i].shape.bone)
                    .collect();
                for &b in &of_chain {
                    if !of_chain.contains(&anatomy.bones[b].parent) {
                        apart.bones[b].parent = sim::beast::NO_PARENT;
                    }
                }
            }
            let cells = (CELLS[lod] * across(Some(chain)) / whole).max(12.0);
            let Some(grown) = crate::grown::grow_at(&apart, cells) else {
                continue;
            };
            let Some(VertexAttributeValues::Float32x3(a)) =
                grown.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                return None;
            };
            let Some(VertexAttributeValues::Float32x3(n)) =
                grown.mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                return None;
            };
            let Some(Indices::U32(t)) = grown.mesh.indices() else {
                return None;
            };
            let from = at.len() as u32;
            indices.extend(t.iter().map(|&i| i + from));
            at.extend_from_slice(a);
            normal.extend_from_slice(n);
            paints.extend_from_slice(&grown.paints);
            region.extend_from_slice(&grown.region);
            shade.extend_from_slice(&grown.shade);
            skin_of.resize(at.len(), chain);
        }
        out.at = at.clone();
        out.normal = normal.clone();
        out.indices = indices;
        for (v, p) in at.iter().enumerate() {
            let mut p = Vec3::from(*p);
            let first = paints[v][0].0 as usize;
            // A pad stands on the floor, flat underneath.
            let pad = flesh.pads.contains(&first);
            if pad {
                p.y = p.y.max(floor);
                out.at[v][1] = p.y;
            }
            let region = region[v];
            let hard = region[2] > 0.0;
            out.what.push(if hard {
                -1.0
            } else if region[1] > 0.5 {
                2.0 + region[1]
            } else {
                region[0]
            });
            // What carries it: a hard part by its own box; flesh by the
            // boxes it is nearest, softly.
            let mut near = [(0usize, f32::MAX); 4];
            let mut count = 0;
            let primary = if hard || pad {
                own(paints[v][0].0 as usize)
            } else {
                let mine = |i: &usize| !stone[*i] && chain_of(boxes[*i].name) == skin_of[v];
                (0..rest.len()).filter(mine).min_by(|&a, &b| {
                    box_distance(&rest[a], p).total_cmp(&box_distance(&rest[b], p))
                })?
            };
            let best = box_distance(&rest[primary], p);
            near[0] = (primary, 1.0);
            count += 1;
            if !hard && !pad {
                let mut others: Vec<(usize, f32)> = (0..rest.len())
                    .filter(|&i| i != primary && !stone[i] && joined(primary, i))
                    .filter(|&i| chain_of(boxes[i].name) == skin_of[v])
                    .map(|i| (i, (-(box_distance(&rest[i], p) - best) / soft).exp()))
                    .filter(|x| x.1 > 0.04)
                    .collect();
                others.sort_by(|a, b| b.1.total_cmp(&a.1));
                for x in others.into_iter().take(3) {
                    near[count] = x;
                    count += 1;
                }
            }
            let mut held = [0.0f32; MAX_PARTS];
            let total: f32 = near[..count].iter().map(|x| x.1).sum();
            for &(i, w) in &near[..count] {
                held[i] += w / total;
            }
            if !pad {
                for &(root, limb) in &roots {
                    hand_on(&mut held, &rest, p, primary, &trunk, root, limb);
                }
            }
            let mut most: [usize; MAX_PARTS] = std::array::from_fn(|i| i);
            most.sort_by(|&a, &b| held[b].total_cmp(&held[a]));
            let total: f32 = most[..4].iter().map(|&i| held[i]).sum();
            out.joints.push(std::array::from_fn(|k| {
                if held[most[k]] > 0.0 {
                    most[k] as u16
                } else {
                    0
                }
            }));
            out.weights
                .push(std::array::from_fn(|k| held[most[k]] / total));
            // **The trunk's skin lies on its boxes**: a swelling trunk
            // carries what stands off it that much further off, and the
            // faces where its pieces meet are then far from any skin.
            if !pad && trunk[most[0]] {
                let i = (0..rest.len()).min_by(|&a, &b| {
                    box_distance(&rest[a], p).total_cmp(&box_distance(&rest[b], p))
                })?;
                let off = box_distance(&rest[i], p);
                if trunk[i] && off > PROUD {
                    let on = on_box(&rest[i], p);
                    p = on + (p - on) * ((PROUD + (off - PROUD) * PROUD_KEPT) / off);
                    out.at[v] = p.to_array();
                }
            }

            // Its colour: what the box's skin would be there
            // (`look::brood::paint`), blended across the parts it is made of.
            let paint_as = |i: usize, worn: Option<(sim::breed::Magic, brood::Worn)>| {
                let f = &rest[i];
                let local: [f32; 3] = std::array::from_fn(|k| {
                    (f.inverse_point(p.to_array())[k] / f.half[k].max(1e-3)).clamp(-1.0, 1.0)
                });
                let rgb = brood::paint(
                    &coat,
                    g,
                    brood::Part::of(boxes[i].name),
                    brood::Point {
                        at: [p.x, p.y - floor, p.z],
                        up: normal[v][1],
                        local,
                        length,
                        height,
                        size: std::array::from_fn(|k| f.half[k] * 2.0),
                        worn,
                    },
                );
                (crate::wild::linear(rgb), local)
            };
            let mut c = [0.0f32; 3];
            let mut sum = 0.0;
            for &(i, w) in &paints[v] {
                if w <= 0.0 {
                    continue;
                }
                let (lin, _) = paint_as(own(i as usize), None);
                for k in 0..3 {
                    c[k] += lin[k] * w;
                }
                sum += w;
            }
            // **The school's marking is carried by shape**: stripes that
            // follow the body, edged, and never blurred into the coat.
            let most = own(paints[v][0].0 as usize);
            let mark = marks.as_ref().and_then(|m| m[most]);
            if let (Some(school), Some(mark)) = (school, mark) {
                let (_, local) = paint_as(most, None);
                if let Some(mut worn) = mark.at(local) {
                    // Chevrons: back along the body as they go down it.
                    let phase =
                        ((p.x + 0.45 * p.z.abs() - 0.25 * p.y) / (length / 7.5)).rem_euclid(1.0);
                    let stripe = phase < 0.44;
                    let edge = !stripe && !(0.08..0.92).contains(&((phase + 0.92).rem_euclid(1.0)));
                    if stripe || (edge && worn == brood::Worn::Colour) {
                        if !stripe {
                            worn = brood::Worn::Rim;
                        }
                        let (lin, _) = paint_as(most, Some((school, worn)));
                        c = [lin[0], lin[1], lin[2]];
                        sum = 1.0;
                    }
                }
            }
            let sum = sum.max(1e-4);
            // The creases dark and the ridges light, as the cast's hides are.
            let lit = 1.0 - 0.3 * shade[v][2].max(0.0) + 0.12 * (-shade[v][2]).max(0.0);
            let lit = lit * face.map_or(1.0, |f| f.shade(p));
            out.colour
                .push([c[0] / sum * lit, c[1] / sum * lit, c[2] / sum * lit, 1.0]);
        }
    }
    Some(BredFile {
        hash: hash_of(kind),
        rest,
        grids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_of(kind: usize) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(path_of(kind))
    }

    /// **The bake**: `./scripts/bake-bred.sh` (every kind in [`BAKED`]), or
    /// with kinds named, `./scripts/bake-bred.sh 3 7`, or `all`.
    #[test]
    fn bake_bred() {
        // `BAKE_STAND=34,36 BAKE_STAND_LEN=5`: bodies of the generator's (`stand`),
        // grown for the dev stand to `assets/bred/stand/<pick>_<length>.bred`.
        if let Some(list) = crate::platform::env("BAKE_STAND") {
            let len = crate::platform::env_parsed::<i32>("BAKE_STAND_LEN").unwrap_or_default();
            sim::oven::set_scalar(sim::oven::Scalar::BredStandLength, len);
            if let Some(n) = crate::platform::env_parsed::<i32>("BAKE_NOSE_HORN") {
                sim::oven::set_scalar(sim::oven::Scalar::BredNoseHorn, n);
            }
            if let Some(n) = crate::platform::env_parsed::<i32>("BAKE_COLLAR_LEAN") {
                sim::oven::set_scalar(sim::oven::Scalar::BredCollarLean, n * 65536 / 1000);
            }
            if let Some(n) = crate::platform::env_parsed::<i32>("BAKE_COLLAR_ROOT") {
                sim::oven::set_scalar(sim::oven::Scalar::BredCollarRoot, n * 65536 / 1000);
            }
            if let Some(n) = crate::platform::env_parsed::<i32>("BAKE_COLLAR") {
                sim::oven::set_scalar(sim::oven::Scalar::BredCollar, n);
            }
            let kind = sim::breed::homes::FIRST_HUNT;
            for pick in list.split(',').filter_map(|k| k.trim().parse::<i32>().ok()) {
                sim::oven::set_scalar(sim::oven::Scalar::BredStand, pick);
                let from = std::time::Instant::now();
                let Some(file) = bake(kind) else {
                    eprintln!("stand {pick}: no body to grow");
                    continue;
                };
                let bytes = encode(&file);
                eprintln!(
                    "stand {pick}: {} bytes, {:.1} s",
                    bytes.len(),
                    from.elapsed().as_secs_f32()
                );
                crate::platform::write_bytes(
                    &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("assets")
                        .join(stand_path(pick)),
                    &bytes,
                    "a stood body",
                );
            }
            return;
        }
        let Some(what) = crate::platform::env("BAKE_BRED") else {
            return;
        };
        let kinds: Vec<usize> = match what.trim() {
            "1" | "" => BAKED.to_vec(),
            "all" => (0..ALL).collect(),
            some => some
                .split([',', ' '])
                .filter_map(|k| k.parse().ok())
                .collect(),
        };
        for kind in kinds {
            let from = std::time::Instant::now();
            let file = bake(kind).unwrap_or_else(|| panic!("kind {kind}: no body"));
            let bytes = encode(&file);
            eprintln!(
                "bred {kind}: {:?} vertices, {} bytes, {:.1} s",
                file.grids.each_ref().map(|g| g.at.len()),
                bytes.len(),
                from.elapsed().as_secs_f32()
            );
            crate::platform::write_bytes(&file_of(kind), &bytes, "a baked body");
            // Where it sleeps, for choosing which to bake next.
            let (x, z) = sim::breed::homes::home(kind);
            let boxes = rest_boxes(kind);
            eprintln!(
                "  home ({x}, {z}), {} parts, swarm {}, dropped hollow: {}",
                boxes.len(),
                world::genome_of(kind).mind.swarm.count,
                boxes
                    .iter()
                    .filter(|b| b.name.starts_with("look.stone."))
                    .count()
            );
        }
    }

    #[test]
    fn every_baked_file_matches_its_genome() {
        for &kind in BAKED {
            let bytes = crate::platform::read_bytes(&file_of(kind));
            let file = decode(&bytes).unwrap_or_else(|| {
                panic!("bred kind {kind} has no baked body: ./scripts/bake-bred.sh {kind}")
            });
            assert!(
                file.hash == hash_of(kind) && file.rest.len() == rest_boxes(kind).len(),
                "bred kind {kind} was bred or built again since it was baked: \
                 ./scripts/bake-bred.sh {kind}"
            );
        }
    }

    /// No file is left behind for a kind that is not on the list, and so
    /// never checked or loaded.
    #[test]
    fn every_file_there_is_has_its_kind_on_the_list() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/bred");
        for name in crate::platform::files_in(&dir) {
            // The dev stand's folder (`BAKE_STAND`) is not a kind's.
            if name == "stand" {
                continue;
            }
            assert!(
                BAKED.iter().any(|&k| path_of(k) == format!("bred/{name}")),
                "assets/bred/{name} is not in BAKED"
            );
        }
    }

    /// Poses a body is judged in: standing, walking, and every move at four
    /// points through it.
    fn poses(kind: usize) -> Vec<(String, world::Live)> {
        let base = world::Live {
            kind: kind as u8,
            health: 100,
            ..world::Live::EMPTY
        };
        let mut all = vec![("stand".to_string(), base)];
        for p in [8_000u16, 24_000, 40_000, 56_000] {
            all.push((
                format!("walk {p}"),
                world::Live {
                    act: 1,
                    act_a: p as i16,
                    share: 16_000,
                    ..base
                },
            ));
        }
        let (moves, n) = world::moves_of(kind);
        for (index, m) in moves.iter().take(n).enumerate() {
            let Some(m) = m.filter(|m| m.damage > 0) else {
                continue;
            };
            for quarter in 1..=4 {
                let frame = (m.startup + m.active) * quarter / 4;
                all.push((
                    format!("{:?} {frame}", m.kind),
                    world::Live {
                        act: 3,
                        index: index as u8,
                        act_a: frame as i16,
                        dist: m.reach.raw(),
                        ..base
                    },
                ));
            }
        }
        all
    }

    /// **No sheet between a limb and what it only touched**: in every pose,
    /// no edge of a triangle that runs from one limb's skin to another's, or
    /// to the trunk's, is drawn much longer than it was grown. (The mass at
    /// a limb's hip may join either.)
    #[test]
    fn no_skin_is_stretched_between_limbs() {
        let mut wrong: Vec<String> = Vec::new();
        for &kind in BAKED {
            let file = decode(&crate::platform::read_bytes(&file_of(kind))).unwrap();
            let g = &file.grids[0];
            let names: Vec<&str> = rest_boxes(kind).iter().map(|b| b.name).collect();
            let limb = |v: u32| {
                let w = g.weights[v as usize];
                let k = (0..4).max_by(|&a, &b| w[a].total_cmp(&w[b])).unwrap_or(0);
                let name = names[g.joints[v as usize][k] as usize];
                (!name.ends_with(".root")).then(|| chain_of(name))
            };
            for (name, live) in poses(kind) {
                let mut boxes = [BLANK; MAX_PARTS];
                let n = world::boxes(&live, 0, sim::V3::ZERO, &mut boxes);
                if n != file.rest.len() {
                    continue;
                }
                let joints: Vec<Joint> = boxes[..n]
                    .iter()
                    .zip(&file.rest)
                    .map(|(b, r)| Frame::of(b).unwrap_or(*r).joint(r))
                    .collect();
                let drawn: Vec<Vec3> = (0..g.at.len())
                    .map(|v| {
                        (0..4).fold(Vec3::ZERO, |sum, k| {
                            let j = g.joints[v][k] as usize;
                            sum + Vec3::from(view::bred::carried(
                                &joints[j],
                                &file.rest[j],
                                g.at[v],
                            )) * g.weights[v][k]
                        })
                    })
                    .collect();
                let mut worst = 0.0f32;
                for t in g.indices.chunks_exact(3) {
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        let (Some(x), Some(y)) = (limb(a), limb(b)) else {
                            continue;
                        };
                        if x == y {
                            continue;
                        }
                        let was = Vec3::from(g.at[a as usize]).distance(g.at[b as usize].into());
                        let is = drawn[a as usize].distance(drawn[b as usize]);
                        if is > 3.0 * was + 0.05 {
                            worst = worst.max(is);
                        }
                    }
                }
                if worst > 0.0 {
                    wrong.push(format!("kind {kind} {name}: a sheet {worst:.2} m long"));
                }
            }
        }
        wrong.truncate(30);
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// **The drawn surface against the solid**, both ways, in every pose: how
    /// far the furthest vertex stands outside every box, and how far the
    /// furthest face middle of a box is from any vertex.
    #[test]
    fn the_skin_stays_by_the_boxes_it_is_hit_as() {
        // Every kind's misses are gathered, so a batch is seen at once.
        let mut wrong: Vec<String> = Vec::new();
        for &kind in BAKED {
            let file = decode(&crate::platform::read_bytes(&file_of(kind))).unwrap();
            let g = &file.grids[0];
            for (name, live) in poses(kind) {
                let mut boxes = [BLANK; MAX_PARTS];
                let n = world::boxes(&live, 0, sim::V3::ZERO, &mut boxes);
                // A move that adds boxes would have them struck and not drawn.
                if n != file.rest.len() {
                    wrong.push(format!(
                        "kind {kind} {name}: boxes the body has no joint for: {n} m of {}.0 m (count)",
                        file.rest.len()
                    ));
                    continue;
                }
                let now: Vec<Frame> = boxes[..n]
                    .iter()
                    .zip(&file.rest)
                    .map(|(b, r)| Frame::of(b).unwrap_or(*r))
                    .collect();
                let joints: Vec<Joint> = now
                    .iter()
                    .zip(&file.rest)
                    .map(|(a, r)| a.joint(r))
                    .collect();
                let drawn: Vec<Vec3> = (0..g.at.len())
                    .map(|v| {
                        (0..4).fold(Vec3::ZERO, |sum, k| {
                            let j = g.joints[v][k] as usize;
                            sum + Vec3::from(view::bred::carried(
                                &joints[j],
                                &file.rest[j],
                                g.at[v],
                            )) * g.weights[v][k]
                        })
                    })
                    .collect();
                let mut out: Vec<f32> = drawn
                    .iter()
                    .map(|&p| {
                        now.iter()
                            .map(|f| box_distance(f, p))
                            .fold(f32::MAX, f32::min)
                    })
                    .collect();
                out.sort_by(f32::total_cmp);
                let mut bare: f32 = 0.0;
                let mut bare_part = "";
                let mut bare_at = 0;
                let mut striking: f32 = 0.0;
                let mut striking_face = (0, "", 0, 0.0);
                for (i, f) in now.iter().enumerate() {
                    if boxes[i].name.starts_with("look.") {
                        continue;
                    }
                    for axis in 0..3 {
                        for sign in [-1.0, 1.0] {
                            let p =
                                Vec3::from(f.at) + Vec3::from(f.turn[axis]) * f.half[axis] * sign;
                            // A face inside another box is not surface.
                            if now
                                .iter()
                                .enumerate()
                                .any(|(j, o)| j != i && box_distance(o, p) < -0.02)
                            {
                                continue;
                            }
                            let d = drawn.iter().map(|v| v.distance(p)).fold(f32::MAX, f32::min);
                            // What strikes is held hardest: a head, a horn,
                            // a tail or a limb drawn short of its box hits
                            // where nothing is seen.
                            let name = boxes[i].name;
                            if d > striking
                                && (["head", "horns"].contains(&name)
                                    || name.starts_with("tail")
                                    || ["fore.", "midfore.", "midhind.", "hind."]
                                        .iter()
                                        .any(|p| name.starts_with(p)))
                            {
                                striking = d;
                                striking_face = (i, name, axis, sign);
                            }
                            if d > bare {
                                bare = d;
                                bare_part = boxes[i].name;
                                bare_at = i;
                            }
                        }
                    }
                }
                let size = {
                    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                    for p in &g.at {
                        lo = lo.min(Vec3::from(*p));
                        hi = hi.max(Vec3::from(*p));
                    }
                    (hi - lo).max_element()
                };
                let (mid, most) = (out[out.len() * 99 / 100], out[out.len() - 1]);
                eprintln!(
                    "kind {kind} {name}: {size:.1} m body; drawn outside the boxes 99th {mid:.2} m, most {most:.2} m; \
                     box face furthest from skin {bare:.2} m ({bare_part}), of a striking part \
                     {striking:.2} m, part {} {} face {} of its {}",
                    striking_face.0,
                    striking_face.1,
                    if striking_face.3 > 0.0 { "far" } else { "near" },
                    ["length", "height", "width"][striking_face.2]
                );
                // Shares of the body's own length (5.4 m for kind 29).
                for (what, is, share) in [
                    ("99 in 100 of the skin outside its boxes", mid, 0.07),
                    ("the furthest of the skin outside its boxes", most, 0.14),
                    ("a box face with no skin by it", bare, 0.15),
                    ("a striking box face with no skin by it", striking, 0.05),
                ] {
                    let (part, named) = if what == "a box face with no skin by it" {
                        (bare_at, bare_part)
                    } else {
                        (striking_face.0, striking_face.1)
                    };
                    if is > share * size {
                        wrong.push(format!(
                            "kind {kind} {name}: {what}: {is:.2} m of {size:.1} m (part {part} {named})"
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }
}
