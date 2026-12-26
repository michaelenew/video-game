//! **The Brackenmaw, drawn as the animal it is** (`docs/world/creatures/brackenmaw.md`,
//! the families route of decision 0106, as the Lakestilts are, `crate::waders`):
//! a skinned body grown at runtime over the species' own skeleton and boxes
//! (`sim::family::hound`), posed each frame from the monster's snapshot by
//! `view::brackenmaw::pose`. No Blender, no new material type.
//!
//! What the boxes do not say is added to the grown flesh as pieces of their
//! own, each bound to one bone: **three overlapping bone plates** down the
//! back (shingled, tilted, the shoulder one the tallest) and **the fan** of
//! bone across the shoulders, spoked and scalloped. The three plates and the
//! fan are left out of the smooth union (they are marked hollow in this
//! copy of the anatomy only: a lump of flesh on the back would be a hump).
//! **The withered left foreleg** is drawn thin and the grey-brown of dry wood,
//! so that it reads at twenty metres, where the secret is watched from.
//!
//! The simulation's boxes are the truth and stay as they are; this only
//! draws. It is swapped for the old box drawing by `--box-creatures` or
//! `--box-brackenmaw`, to compare.
//!
//! Cost, as the herd's: three grids by camera distance, no shadow past forty
//! metres, a fixed culling box that rides with the body, and past seventy
//! metres on the Underfall the far shape (`FarShape`, one unskinned mesh a
//! pose). Nothing allocates in a frame.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::render::mesh::{Indices, VertexAttributeValues};
use bevy::render::primitives::Aabb;
use sim::fixed::Fx;
use sim::monster::MAX_MONSTERS;
use sim::species::SpeciesId;
use sim::species::brackenmaw as species;

use crate::far_waders::{Build, Ring};
use crate::grown;
use look::brackenmaw as paint;
use sim::family::hound::{b, p};

/// Cells across the longest side, by grid: fine inside [`LOD_AT`]`[0]`, the
/// coarsest past the second. One animal, so the fine grid is dear but alone.
const CELLS: [f32; LODS] = [170.0, 100.0, 60.0];
const LODS: usize = 3;
const LOD_AT: [f32; LODS - 1] = [18.0, 45.0];
const SHADOW_AT: f32 = 40.0;
const HOLD: f32 = 0.12;
/// Past this far on the Underfall the far shape draws it.
pub const HAND_OVER: f32 = crate::waders::HAND_OVER;
const CULL_MIN: Vec3 = Vec3::new(-6.5, -1.5, -6.5);
const CULL_MAX: Vec3 = Vec3::new(6.5, 5.5, 6.5);

/// Is the Brackenmaw drawn as an animal rather than as boxes?
pub fn draws() -> bool {
    !grown::off() && !crate::platform::flag("--box-brackenmaw")
}

/// Set by `setup` once the pool exists (it can return early, and then
/// nothing is drawn here and the boxes must be).
static POOL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// **Is this body drawn by this module** rather than as boxes? Only when its
/// pool really exists and the body is a world monster's -- a pool slot below
/// [`MAX_MONSTERS`], not the apparition or a sighted record, which this
/// module does not draw.
pub fn covers(slot: usize, id: SpeciesId) -> bool {
    POOL.load(std::sync::atomic::Ordering::Relaxed)
        && slot < MAX_MONSTERS
        && id == SpeciesId::BRACKENMAW
        && draws()
}

// ---------------------------------------------------------------------------
// The anatomy
// ---------------------------------------------------------------------------

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn shrink(shape: &mut sim::beast::Shape, kx: f32, kz: f32) {
    let k = |k: f32| Fx::from_raw((k * 65536.0) as i32);
    let mid = shape.min.add(shape.max).scale(Fx::ratio(1, 2));
    let half = shape.max.sub(shape.min).scale(Fx::ratio(1, 2));
    let (hx, hz) = (half.x.mul(k(kx)), half.z.mul(k(kz)));
    shape.min.x = mid.x.sub(hx);
    shape.max.x = mid.x.add(hx);
    shape.min.z = mid.z.sub(hz);
    shape.max.z = mid.z.add(hz);
}

/// The anatomy of the Brackenmaw: its species table's boxes made into flesh,
/// less the plates and the fan, which are drawn as pieces of their own.
pub(crate) fn anatomy() -> grown::Anatomy {
    let mut a = grown::Anatomy::of_species(&species::SPECIES);
    for part in a.parts.iter_mut() {
        part.weak = false;
        part.shape.breakable = false;
        part.shape.mountable = false;
    }
    // Left out of the flesh (a lump of it on the back is a hump); drawn as
    // bone below.
    for i in [p::PLATE_NECK, p::PLATE_MIDDLE, p::PLATE_TAIL, p::FAN] {
        a.parts[i].shape.hollow = true;
    }
    // The left flank is a *place on the trunk*, painted by where it is
    // (`colours`), not a slab standing out of it: a slab of flesh beside the
    // barrel read as a box strapped to the animal.
    a.parts[p::FLANK].shape.hollow = true;
    // The withered leg: thinner than its box, which is the strong one's.
    // Thin and wasted beside the right, but thick enough to read at twenty
    // metres (it was 0.55, which is a few pixels there).
    shrink(&mut a.parts[p::FORELEG_L].shape, 0.70, 0.70);
    shrink(&mut a.parts[p::FOREFOOT_L].shape, 0.70, 0.64);
    a.capsules = true;
    use crate::contour::{Contour, Kind};
    a.shapes[p::SKULL] = Some(Contour::of(Kind::Wedge).muscle(0.3));
    a.shapes[p::NECK] = Some(Contour::of(Kind::Taper));
    a.shapes[p::THROAT] = Some(Contour::of(Kind::Taper));
    a.shapes[p::TAIL_ROOT] = Some(Contour::of(Kind::Whip));
    // **The trunk is an egg, not a can**: round in section (a deep barrel of
    // a chest, not a slab) and drawn in at both ends, so the shoulders and the
    // barrel run into each other as one body.
    a.shapes[p::BARREL] = Some(Contour::of(Kind::Barrel).fat(0.55).rounded(0.9, 0.42));
    a.shapes[p::BELLY] = Some(Contour::of(Kind::Barrel).fat(0.6).rounded(1.0, 0.5));
    a.shapes[p::SHOULDERS] = Some(Contour::of(Kind::Barrel).fat(0.6).rounded(0.85, 0.34));
    a.build = crate::species::Build {
        fat: 0.35,
        muscle: 0.75,
        heavy: 0.4,
        belly: 0.1,
        girth: 1.2,
        claws: 3,
        ..crate::species::Build::DEFAULT
    };
    a.look.head = p::SKULL;
    a.look.spikes = None;
    a.look.horns = None;
    a.look.stance = None;
    a
}

// ---------------------------------------------------------------------------
// The bone pieces
// ---------------------------------------------------------------------------

/// A piece of geometry in the rest pose's world, bound to one bone.
#[derive(Default)]
struct Piece {
    at: Vec<Vec3>,
    /// A brightness multiplier per vertex: the growth lines, the spokes.
    tone: Vec<f32>,
    tris: Vec<u32>,
}

impl Piece {
    fn push(&mut self, p: Vec3, tone: f32) -> u32 {
        self.at.push(p);
        self.tone.push(tone);
        self.at.len() as u32 - 1
    }

    /// A `nu` by `nv` grid of points, wound so the outside faces the way
    /// `flip` says.
    fn grid(
        &mut self,
        nu: usize,
        nv: usize,
        flip: bool,
        mut at: impl FnMut(usize, usize) -> (Vec3, f32),
    ) {
        let first = self.at.len() as u32;
        for i in 0..nu {
            for j in 0..nv {
                let (p, t) = at(i, j);
                self.push(p, t);
            }
        }
        for i in 0..nu as u32 - 1 {
            for j in 0..nv as u32 - 1 {
                let a = first + i * nv as u32 + j;
                let (b, c, d) = (a + 1, a + nv as u32, a + nv as u32 + 1);
                if flip {
                    self.tris.extend_from_slice(&[a, b, c, b, d, c]);
                } else {
                    self.tris.extend_from_slice(&[a, c, b, b, c, d]);
                }
            }
        }
    }

    fn normals(&self) -> Vec<Vec3> {
        let mut n = vec![Vec3::ZERO; self.at.len()];
        for t in self.tris.chunks(3) {
            let (a, b, c) = (
                self.at[t[0] as usize],
                self.at[t[1] as usize],
                self.at[t[2] as usize],
            );
            let face = (b - a).cross(c - a);
            for &i in t {
                n[i as usize] += face;
            }
        }
        n.iter().map(|v| v.normalize_or(Vec3::Y)).collect()
    }
}

/// A box part's corners in its own frame, in metres.
fn local_box(a: &grown::Anatomy, part: usize) -> (Vec3, Vec3) {
    let s = a.parts[part].shape;
    (
        Vec3::new(f(s.min.x), f(s.min.y), f(s.min.z)),
        Vec3::new(f(s.max.x), f(s.max.y), f(s.max.z)),
    )
}

/// One bone plate: a shingle over the plate's box, longer than it so that
/// each lies on the next, domed across, with a ridge down it and growth lines
/// across it, its rear edge lifted. Written in the box's own frame (x forward,
/// y up, z across) and carried to the rest world by `frame`.
fn plate(piece: &mut Piece, frame: Mat4, lo: Vec3, hi: Vec3, sink: f32, tilt: f32, rise: f32) {
    let len = (hi.x - lo.x) * 1.75;
    let wid = (hi.z - lo.z) * 0.5 * 1.3;
    let thick = (hi.y - lo.y) * rise;
    let mid_x = (lo.x + hi.x) * 0.5 + len * 0.04;
    let base = lo.y - sink;
    let (nu, nv) = (13, 9);
    piece.grid(nu, nv, true, |i, j| {
        let u = i as f32 / (nu - 1) as f32;
        let v = j as f32 / (nv - 1) as f32 * 2.0 - 1.0;
        // The outline: a lozenge, blunt at the rear, pointed at the front.
        let reach = (std::f32::consts::PI * (0.04 + 0.92 * u)).sin().powf(0.55) * (0.62 + 0.38 * u);
        let z = v * wid * reach;
        // The height: nothing at the rim, a dome inside it, a ridge down the
        // middle and a lifted rear.
        // (`sin` of pi is a hair under nought in f32, and a root of that is NaN:
        // the rear edge of a plate was a row of NaN vertices.)
        let rim =
            (1.0 - v * v).max(0.0).powf(0.7) * (std::f32::consts::PI * u).sin().max(0.0).powf(0.6);
        let ridge = 1.0 + 0.25 * (1.0 - v.abs()).powi(3);
        let h = (thick + sink) * rim * ridge;
        let x = mid_x + (u - 0.5) * len;
        let y = base + h + tilt * (u - 0.5) * len * (rim.min(1.0) * 0.0 + 1.0);
        // Growth lines: bands across it, darker where one tucks under.
        let lines = 0.88 + 0.12 * (u * 9.0 * std::f32::consts::PI).sin();
        (
            frame.transform_point3(Vec3::new(x, y, z)),
            lines * (0.8 + 0.2 * rim),
        )
    });
}

/// The fan: a half-disc of bone across the shoulders, scalloped between its
/// spokes, the spokes thicker. In the fan bone's frame (x forward, y up, z
/// across): the box says how high and how wide.
fn fan(piece: &mut Piece, frame: Mat4, lo: Vec3, hi: Vec3) {
    // Its root reaches down into the back (the box floats above it).
    let lo = Vec3::new(lo.x, lo.y - 0.34, lo.z);
    let high = (hi.y - lo.y) * 1.15;
    let half = (hi.z - lo.z) * 0.5 * 1.25;
    let spokes = 9.0;
    let (na, nr) = (37usize, 4usize);
    for (side, flip) in [(1.0f32, false), (-1.0, true)] {
        piece.grid(na, nr, flip, |i, j| {
            let a = (i as f32 / (na - 1) as f32 * 2.0 - 1.0) * 1.35;
            let s = (j as f32 / (nr - 1) as f32).powf(0.9);
            let spoke = (a / 1.35 * spokes * std::f32::consts::PI * 0.5).cos().abs();
            let scallop = 0.86 + 0.14 * spoke;
            let r = scallop * s;
            let z = a.sin() * half * r;
            let y = lo.y + a.cos() * high * r * 0.98;
            let rib = spoke.powi(6);
            let thick = 0.004 + 0.011 * rib * s.min(1.0) + 0.006 * (1.0 - s) * (1.0 - s);
            let p = Vec3::new((lo.x + hi.x) * 0.5 + side * thick, y, z);
            (frame.transform_point3(p), 0.7 + 0.3 * (0.3 + 0.7 * rib))
        });
    }
}

/// Everything the boxes do not say, appended to the grown body.
fn adorn(g: &mut grown::Grown, a: &grown::Anatomy) {
    let mut pieces: Vec<(usize, usize, Piece)> = Vec::new();
    for (part, sink, tilt, rise) in [
        (p::PLATE_TAIL, 0.07, 0.10, 1.1),
        (p::PLATE_MIDDLE, 0.07, 0.10, 1.25),
        (p::PLATE_NECK, 0.14, 0.12, 1.5),
    ] {
        let (lo, hi) = local_box(a, part);
        let mut pc = Piece::default();
        plate(&mut pc, a.frames[part], lo, hi, sink, tilt, rise);
        pieces.push((part, a.parts[part].shape.bone, pc));
    }
    {
        let (lo, hi) = local_box(a, p::FAN);
        let mut pc = Piece::default();
        fan(&mut pc, a.frames[p::FAN], lo, hi);
        pieces.push((p::FAN, a.parts[p::FAN].shape.bone, pc));
    }
    for (part, bone, pc) in pieces {
        let base = g.paints.len() as u32;
        // **One convention for every piece: a vertex normal is the normal of
        // the winding, and the winding is the face Bevy draws.** The plates are
        // wound with `grid(.., true)`, which puts the dome's top toward `+y`
        // (a right-handed `frame()`, determinant 1, so nothing mirrors it); the
        // fan is two sheets wound opposite ways, each drawn from the other's
        // side, and its normals are the same cross products. A plate wound the
        // other way has its top culled (seen from above, only the underside of
        // its far wall is drawn); `a_plate_is_drawn_from_above` pins it, and
        // `brackenmaw-reel/plates_from_above.png` shows it.
        let norms = pc.normals();
        let (mut pos, mut nrm, mut uv0, mut uv1, mut joints, mut weights) =
            (vec![], vec![], vec![], vec![], vec![], vec![]);
        for ((p, n), t) in pc.at.iter().zip(&norms).zip(&pc.tone) {
            pos.push(p.to_array());
            nrm.push(n.to_array());
            uv0.push([p.x, p.y]);
            uv1.push([p.z, 0.0]);
            joints.push([bone as u16, 0, 0, 0]);
            weights.push([1.0f32, 0.0, 0.0, 0.0]);
            g.paints.push([(part as u16, 1.0), (0, 0.0), (0, 0.0)]);
            g.shade.push([n.y * 0.5 + 0.5, 0.0, 0.0, *t, 1.0]);
            g.region.push([0.0; 4]);
            g.stone.push([9.0, 0.0, 1.0, 0.0]);
        }
        extend(
            &mut g.mesh,
            Mesh::ATTRIBUTE_POSITION,
            VertexAttributeValues::Float32x3(pos),
        );
        extend(
            &mut g.mesh,
            Mesh::ATTRIBUTE_NORMAL,
            VertexAttributeValues::Float32x3(nrm),
        );
        extend(
            &mut g.mesh,
            Mesh::ATTRIBUTE_UV_0,
            VertexAttributeValues::Float32x2(uv0),
        );
        extend(
            &mut g.mesh,
            Mesh::ATTRIBUTE_UV_1,
            VertexAttributeValues::Float32x2(uv1),
        );
        extend(
            &mut g.mesh,
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        );
        extend(
            &mut g.mesh,
            Mesh::ATTRIBUTE_JOINT_WEIGHT,
            VertexAttributeValues::Float32x4(weights),
        );
        if let Some(Indices::U32(ix)) = g.mesh.indices_mut() {
            ix.extend(pc.tris.iter().map(|t| t + base));
        }
    }
}

/// Append `more` to a mesh's attribute of the same layout.
fn extend(
    mesh: &mut Mesh,
    id: bevy::render::mesh::MeshVertexAttribute,
    more: VertexAttributeValues,
) {
    match (mesh.attribute_mut(id), more) {
        (Some(VertexAttributeValues::Float32x3(a)), VertexAttributeValues::Float32x3(b)) => {
            a.extend(b)
        }
        (Some(VertexAttributeValues::Float32x2(a)), VertexAttributeValues::Float32x2(b)) => {
            a.extend(b)
        }
        (Some(VertexAttributeValues::Float32x4(a)), VertexAttributeValues::Float32x4(b)) => {
            a.extend(b)
        }
        (Some(VertexAttributeValues::Uint16x4(a)), VertexAttributeValues::Uint16x4(b)) => {
            a.extend(b)
        }
        _ => {}
    }
}

/// The vertex colours of the grown body: each part's colour, shaded.
///
/// **The weak points (throat, belly) are a patch with an edge**: how much of
/// a vertex's paint is theirs is passed through `paint::patch`, a hard step
/// and a dark ring just outside it, so they read by value and shape at thirty
/// metres and not by a hue blended softly into a hide of the same lightness.
fn colours(g: &grown::Grown, a: &grown::Anatomy) -> Vec<[f32; 4]> {
    let at: Vec<Vec3> = match g.mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|p| Vec3::from(*p)).collect(),
        _ => Vec::new(),
    };
    // The weak boxes (belly, throat) and the flank patch, in their own frames.
    let weak_boxes: Vec<(Mat4, Vec3, Vec3)> = [p::BELLY, p::THROAT]
        .iter()
        .map(|&i| {
            let (lo, hi) = local_box(a, i);
            (a.frames[i].inverse(), lo, hi)
        })
        .collect();
    let (flank_lo, flank_hi) = local_box(a, p::FLANK);
    let flank_to = a.frames[p::FLANK].inverse();
    g.paints
        .iter()
        .zip(&g.shade)
        .enumerate()
        .map(|(vi, (pick, s))| {
            let mut c = [0.0f32; 3];
            let mut sum = 0.0;
            for &(i, w) in pick {
                if w <= 0.0 {
                    continue;
                }
                let part = i as usize;
                // A weak part's own paint is laid by position, below.
                if matches!(part, p::THROAT | p::BELLY) {
                    continue;
                }
                let bone = matches!(
                    part,
                    p::PLATE_NECK | p::PLATE_MIDDLE | p::PLATE_TAIL | p::FAN
                );
                let rgb = if bone {
                    let base = paint::part_rgb(part);
                    [base[0] * s[3], base[1] * s[3], base[2] * s[3]]
                } else if paint::is_flesh(part) {
                    let base = paint::part_rgb(part);
                    let k = 0.9 + 0.2 * s[0];
                    [base[0] * k, base[1] * k, base[2] * k]
                } else {
                    paint::shaded(paint::part_rgb(part), s[0], s[3])
                };
                for k in 0..3 {
                    c[k] += rgb[k] * w;
                }
                sum += w;
            }
            let mut rgb = if sum > 1e-4 {
                [c[0] / sum, c[1] / sum, c[2] / sum]
            } else {
                paint::shaded(paint::HIDE, s[0], s[3])
            };
            // **The weak points are painted exactly where their boxes are**:
            // a rounded rectangle of the box's own x/y extent, and no further
            // across (z), found from where the vertex is in the box's frame,
            // with its dark ring outside that edge. The painted target must not
            // promise a hit the box refuses. (A vertex's colour is blended to its
            // neighbours across a triangle, so the edge is a cell soft: 2.6 cm
            // on the fine grid.) Only the trunk, neck and head are asked, so a
            // leg that hangs through a box's span is not.
            let skin = matches!(
                pick[0].0 as usize,
                p::BARREL | p::SHOULDERS | p::BELLY | p::NECK | p::THROAT | p::SKULL
            );
            let mut weak = 0.0f32;
            let mut soft = 0.0f32;
            if skin {
                if let Some(&pos) = at.get(vi) {
                    for (to, lo, hi) in &weak_boxes {
                        weak = weak.max(paint::patch_at(
                            to.transform_point3(pos).to_array(),
                            lo.to_array(),
                            hi.to_array(),
                        ));
                    }
                    // The left flank: soft, an oval, not a weak point.
                    let f = flank_to.transform_point3(pos);
                    if f.z < 0.0 {
                        let c = (flank_lo + flank_hi) * 0.5;
                        let h = (flank_hi - flank_lo) * 0.5;
                        let r = ((f.x - c.x) / h.x).powi(2) + ((f.y - c.y) / h.y).powi(2);
                        soft = ((1.0 - r.sqrt()) * h.x.min(h.y) / 0.12).clamp(0.0, 1.0);
                    }
                }
            }
            if soft > 0.0 {
                let warm = paint::part_rgb(p::FLANK);
                for i in 0..3 {
                    rgb[i] += (warm[i] * (0.9 + 0.2 * s[0]) - rgb[i]) * soft * 0.85;
                }
            }
            if weak > 0.0 {
                let (share, ring) = paint::patch(weak);
                let k = 1.0 - paint::RIM * ring;
                let bright = paint::WEAK;
                let lit = 0.92 + 0.08 * s[0];
                for i in 0..3 {
                    let hide = rgb[i] * k;
                    rgb[i] = (hide + (bright[i] * lit - hide) * share).min(1.0);
                }
            }
            let lin = LinearRgba::from(Color::srgb(rgb[0], rgb[1], rgb[2]));
            [lin.red, lin.green, lin.blue, 1.0]
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The bodies
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Body {
    entity: Entity,
    casting: bool,
}

struct Slot {
    joints: Vec<Entity>,
    bodies: [Body; LODS],
    lod: usize,
    /// Where it is when the far shape has it: place, yaw, pose.
    far: Option<(Vec3, f32, view::brackenmaw::Far)>,
}

#[derive(Resource)]
pub struct Bracken {
    slots: Vec<Slot>,
    /// The far shape: one entity a slot, one mesh a pose.
    far_entities: Vec<Entity>,
    far_poses: [Handle<Mesh>; view::brackenmaw::FAR_POSES],
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut grids: Local<Vec<Handle<Mesh>>>,
) -> bool {
    if !draws() {
        return true;
    }
    // A grid a call (`crate::load`).
    let a = anatomy();
    let Some(mut g) = grown::grow_at(&a, CELLS[grids.len()]) else {
        return true;
    };
    adorn(&mut g, &a);
    let c = colours(&g, &a);
    g.mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
    // Every grid is over the same skeleton: one set of bind poses.
    let inverse: Vec<Mat4> = g.rest.iter().map(|m| m.inverse()).collect();
    grids.push(meshes.add(g.mesh));
    if grids.len() < LODS {
        return false;
    }
    let Ok(mesh) = <[Handle<Mesh>; LODS]>::try_from(std::mem::take(&mut *grids)) else {
        return true;
    };
    let binds = binds.add(inverse);
    // The hide is dark, so it is given a fill of its own colour
    // (`look::brackenmaw::FILL`, `skin.wgsl`) and a little sheen: under the
    // Underfall's shade, which has no sun in it, an albedo this low came out
    // black and flat, and a rough one models nothing.
    let mut skin = crate::still::skin(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: paint::ROUGHNESS,
        reflectance: paint::REFLECTANCE,
        ..default()
    });
    skin.extension.detail.on = Vec4::new(0.0, 0.0, paint::FILL, 0.0);
    let hide = skins.add(skin);
    let mut slots = Vec::new();
    for i in 0..MAX_MONSTERS {
        let of = || crate::hitfx::Of::new(crate::hitfx::Who::Monster(i));
        let joints: Vec<Entity> = (0..b::COUNT)
            .map(|_| commands.spawn((Transform::default(), of())).id())
            .collect();
        let mut bodies = [Body {
            entity: Entity::PLACEHOLDER,
            casting: true,
        }; LODS];
        for (g, m) in mesh.iter().enumerate() {
            bodies[g].entity = commands
                .spawn((
                    Mesh3d(m.clone()),
                    MeshMaterial3d(hide.clone()),
                    SkinnedMesh {
                        inverse_bindposes: binds.clone(),
                        joints: joints.clone(),
                    },
                    Transform::default(),
                    Visibility::Hidden,
                    Aabb::from_min_max(CULL_MIN, CULL_MAX),
                    of(),
                ))
                .id();
        }
        slots.push(Slot {
            joints,
            bodies,
            lod: 0,
            far: None,
        });
    }
    // The far shape: one material, a mesh a pose.
    let far_poses = view::brackenmaw::Far::ALL.map(|pose| meshes.add(far_shape(pose)));
    // The same fill the near body has (`skin.wgsl`), as the hide's own
    // colour: the hand-over at seventy metres does not change its value.
    let far_fill = {
        let [r, g, b] = paint::FAR_HIDE;
        let lin = LinearRgba::from(Color::srgb(r, g, b));
        LinearRgba::rgb(lin.red, lin.green, lin.blue) * paint::FILL
    };
    let far_material = standard.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        emissive: far_fill,
        ..default()
    });
    let far_entities = (0..MAX_MONSTERS)
        .map(|_| {
            commands
                .spawn((
                    Mesh3d(far_poses[0].clone()),
                    MeshMaterial3d(far_material.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                    bevy::render::view::NoFrustumCulling,
                ))
                .id()
        })
        .collect();
    POOL.store(true, std::sync::atomic::Ordering::Relaxed);
    commands.insert_resource(Bracken {
        slots,
        far_entities,
        far_poses,
    });
    true
}

fn beyond(was: bool, d: f32, at: f32) -> bool {
    if was { d > at * (1.0 - HOLD) } else { d > at }
}

fn grid(was: usize, d: f32) -> usize {
    let mut g = was;
    while g < LODS - 1 && d > LOD_AT[g] {
        g += 1;
    }
    while g > 0 && !beyond(true, d, LOD_AT[g - 1]) {
        g -= 1;
    }
    g
}

fn at(m: &sim::monster::Monster) -> Vec3 {
    Vec3::new(
        m.pos.x.to_f32_for_render(),
        m.pos.y.to_f32_for_render(),
        m.pos.z.to_f32_for_render(),
    )
}

fn yaw(m: &sim::monster::Monster) -> f32 {
    m.yaw.to_f32_for_render() * std::f32::consts::TAU
}

/// Pose and place every body from the snapshot.
#[allow(clippy::too_many_arguments)] // A Bevy system: one argument per resource it reads.
pub fn place(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    bracken: Option<ResMut<Bracken>>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut transforms: Query<&mut Transform>,
    mut seen: Query<&mut Visibility>,
    mut meshes: Query<&mut Mesh3d>,
    storey: Res<crate::storey::Storey>,
) {
    let Some(mut bracken) = bracken else { return };
    let bracken = &mut *bracken;
    let show = |seen: &mut Query<&mut Visibility>, e: Entity, on: bool| {
        if let Ok(mut v) = seen.get_mut(e) {
            let want = if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *v != want {
                *v = want;
            }
        }
    };
    let eye = camera
        .single()
        .map(|c| c.translation())
        .unwrap_or(Vec3::splat(f32::MAX));
    let alpha = sim.clock.alpha();
    let far_ok = sim::underfall::is(sim.cur.arena);
    for (i, slot) in bracken.slots.iter_mut().enumerate() {
        let cur =
            sim.cur.monsters[i].filter(|m| m.species == SpeciesId::BRACKENMAW && !storey.bowl());
        let Some(m) = cur else {
            slot.far = None;
            for body in slot.bodies {
                show(&mut seen, body.entity, false);
            }
            show(&mut seen, bracken.far_entities[i], false);
            continue;
        };
        // Between the last two frames, as the herd is.
        let (place, turn) = match sim.prev.monsters[i].filter(|p| p.species == m.species) {
            Some(prev) if at(&prev).distance(at(&m)) < 3.0 => {
                let mut d = yaw(&m) - yaw(&prev);
                d = (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                (at(&prev).lerp(at(&m), alpha), yaw(&prev) + d * alpha)
            }
            _ => (at(&m), yaw(&m)),
        };
        let d = eye.distance(place);
        let cue = view::brackenmaw::cue(&m);
        let far = far_ok && beyond(slot.far.is_some(), d, HAND_OVER);
        slot.far = far.then(|| (place, turn, view::brackenmaw::far(&cue)));
        slot.lod = grid(slot.lod, d);
        let near = !far;
        for (g, body) in slot.bodies.iter_mut().enumerate() {
            let on = near && g == slot.lod;
            show(&mut seen, body.entity, on);
            if !on {
                continue;
            }
            if let Ok(mut t) = transforms.get_mut(body.entity) {
                t.translation = place;
            }
            let cast = !beyond(!body.casting, d, SHADOW_AT);
            if cast != body.casting {
                body.casting = cast;
                if cast {
                    commands.entity(body.entity).remove::<NotShadowCaster>();
                } else {
                    commands.entity(body.entity).insert(NotShadowCaster);
                }
            }
        }
        // The far shape.
        let fe = bracken.far_entities[i];
        match slot.far {
            Some((at, yaw, pose)) => {
                show(&mut seen, fe, true);
                if let Ok(mut t) = transforms.get_mut(fe) {
                    let w = look::waders::far_width(d);
                    *t = Transform {
                        translation: at,
                        rotation: Quat::from_rotation_y(-yaw),
                        scale: Vec3::new(w, 1.0, w),
                    };
                }
                if let Ok(mut mesh) = meshes.get_mut(fe) {
                    let want = &bracken.far_poses[pose as usize];
                    if mesh.0 != *want {
                        mesh.0 = want.clone();
                    }
                }
            }
            None => show(&mut seen, fe, false),
        }
        if far {
            continue;
        }
        let pose = view::brackenmaw::pose(&m);
        let rig = sim::beast::Rig::build(&species::SPECIES, sim::V3::ZERO, Fx::ZERO, &pose);
        let world = Mat4::from_translation(place) * Mat4::from_rotation_y(-turn);
        for (bone, e) in slot.joints.iter().enumerate() {
            if let Ok(mut t) = transforms.get_mut(*e) {
                *t = Transform::from_matrix(world * grown::frame(&rig.bone[bone]));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The far shape
// ---------------------------------------------------------------------------

/// The far shape of the Brackenmaw in one pose, feet on the floor at the
/// origin, nose toward `+x`: a long low dark body, a neck and head carried low,
/// the withered leg thin, and **the plates and the fan pale on its back**, which
/// is how a dark animal reads at a hundred metres. Limbs and neck are drawn
/// thicker than true, as the wader's are (`look::waders::far_width`).
fn far_shape(pose: view::brackenmaw::Far) -> Mesh {
    use view::brackenmaw::Far;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let ring = |at: Vec3, radius: f32| Ring { at, radius };
    let hide = paint::FAR_HIDE;
    let mut bld = Build::default();
    // How the body is held.
    let (drop, neck_up, lift, rear) = match pose {
        Far::Stand => (0.0, 0.0, [0.0; 4], 0.0),
        Far::Flat => (0.55, -0.55, [0.0; 4], 0.0),
        Far::WalkA => (0.0, 0.0, [0.35, 0.0, 0.0, 0.35], 0.0),
        Far::WalkB => (0.0, 0.0, [0.0, 0.0, 0.35, 0.0], 0.0),
        Far::Rush => (0.15, 0.55, [0.0, 0.0, 0.0, 0.0], 0.4),
        Far::Down => (1.0, 0.0, [0.0; 4], 0.0),
    };
    if pose == Far::Down {
        // On its side: a long dark lump on the floor, the neck let go.
        bld.tube(
            &[
                ring(v(-1.4, 0.45, 0.0), 0.12),
                ring(v(-0.4, 0.55, 0.0), 0.5),
                ring(v(1.0, 0.5, 0.0), 0.45),
                ring(v(1.6, 0.35, 0.0), 0.1),
            ],
            7,
            hide,
        );
        bld.tube(
            &[
                ring(v(1.0, 0.4, 0.0), 0.2),
                ring(v(2.1, 0.2, 0.3), 0.17),
                ring(v(2.7, 0.15, 0.4), 0.1),
            ],
            6,
            hide,
        );
        return bld.into_mesh();
    }
    let top = 1.42 - drop;
    // Legs: right fore, left fore (the withered one, short and thin, grey),
    // two hind.
    let legs: [(f32, f32, f32, [f32; 3], f32); 4] = [
        (1.0, 0.3, 1.0, hide, lift[0]),
        (1.0, -0.3, 0.45, paint::WITHERED, lift[1]),
        (-0.9, 0.3, 1.0, hide, lift[2]),
        (-0.9, -0.3, 1.0, hide, lift[3]),
    ];
    for (x, z, len, rgb, up) in legs {
        let hip = v(x, top - 0.1, z);
        let foot = v(x + 0.3 * up, (up).max(if len < 1.0 { 0.6 } else { 0.0 }), z);
        bld.tube(
            &[
                ring(foot, 0.14 * len.max(0.6)),
                ring(hip.lerp(foot, 0.5), 0.2 * len.max(0.6)),
                ring(hip, 0.24),
            ],
            5,
            rgb,
        );
    }
    // The body.
    bld.tube(
        &[
            ring(v(-1.1, top - 0.1 + rear * 0.3, 0.0), 0.18),
            ring(v(-0.5, top, 0.0), 0.4),
            ring(v(0.4, top + 0.05, 0.0), 0.5),
            ring(v(1.2, top + 0.1, 0.0), 0.42),
        ],
        7,
        hide,
    );
    // The tail and its knob.
    bld.tube(
        &[
            ring(v(-1.0, top - 0.2, 0.0), 0.12),
            ring(v(-2.2, top - 0.5, 0.0), 0.1),
            ring(v(-2.7, top - 0.5, 0.0), 0.17),
        ],
        5,
        hide,
    );
    // The neck and head, carried low.
    let nh = top + 0.15 + neck_up;
    let (reach, hh) = if pose == Far::Rush {
        (2.4, nh + 0.1)
    } else {
        (2.1, (top - 0.6 + neck_up).max(0.3))
    };
    bld.tube(
        &[
            ring(v(1.2, top + 0.15, 0.0), 0.3),
            ring(v(1.2 + reach * 0.5, (nh + hh) * 0.5, 0.0), 0.2),
            ring(v(1.2 + reach, hh, 0.0), 0.16),
        ],
        6,
        hide,
    );
    bld.tube(
        &[
            ring(v(1.2 + reach, hh, 0.0), 0.17),
            ring(v(1.2 + reach + 0.7, hh - 0.1, 0.0), 0.06),
        ],
        5,
        paint::FAR_BILL,
    );
    // The plates (pale, three along the back) and the fan.
    let bone = look::brackenmaw::BONE;
    for x in [-0.6f32, 0.45, 1.35] {
        bld.tube(
            &[
                ring(v(x - 0.28, top + 0.42, 0.0), 0.22),
                ring(v(x, top + 0.5, 0.0), 0.3),
                ring(v(x + 0.28, top + 0.42, 0.0), 0.22),
            ],
            5,
            bone,
        );
    }
    bld.tube(
        &[
            ring(v(1.1, top + 0.45, 0.0), 0.3),
            ring(v(1.1, top + 0.95, 0.0), 0.3),
        ],
        6,
        look::brackenmaw::FAN,
    );
    bld.into_mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: &[f32; 4]) -> f32 {
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    /// **The read** (2026-12-08): the weak points, the plates and the
    /// withered leg are brighter than the hide by *value* in the body as it
    /// is painted -- not only in `look`'s table -- and there is a ring darker
    /// than the hide round a weak patch.
    #[test]
    fn the_painted_body_reads_by_value() {
        let a = anatomy();
        let mut g = grown::grow_at(&a, 60.0).expect("a body grows");
        adorn(&mut g, &a);
        let c = colours(&g, &a);
        assert_eq!(c.len(), g.paints.len());
        let mut by_part = vec![Vec::new(); p::COUNT];
        for (pick, col) in g.paints.iter().zip(&c) {
            let (i, w) = pick[0];
            if w > 0.9 {
                by_part[i as usize].push(lum(col));
            }
        }
        let mean = |i: usize| {
            let v = &by_part[i];
            assert!(!v.is_empty(), "part {i} has vertices");
            v.iter().sum::<f32>() / v.len() as f32
        };
        let hide = mean(p::HINDLEG_R);
        // Every colour is in range, so the renderer never clips one (and
        // none is NaN, which a plate's rear edge once was).
        assert!(
            c.iter()
                .all(|c| c[..3].iter().all(|x| (0.0..=1.0).contains(x)))
        );
        let darkest = c.iter().map(lum).fold(f32::MAX, f32::min);
        assert!(darkest < hide * 0.9, "a ring round the weak patch");
    }

    /// The depth of the grown barrel in a slice
    /// across it: the middle, and 6% of its length in from each end. **Read
    /// off the body as built** -- `grown::contour_of` swaps a part's own
    /// span for its chain's, so the contour alone says nothing.
    fn trunk_depths(a: &grown::Anatomy) -> (f32, f32, f32) {
        let g = grown::grow_at(a, 100.0).expect("a body grows");
        let Some(VertexAttributeValues::Float32x3(pos)) =
            g.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let trunk: Vec<Vec3> = g
            .paints
            .iter()
            .zip(pos)
            .filter(|(k, _)| k[0].1 > 0.5 && k[0].0 as usize == p::BARREL)
            .map(|(_, p)| Vec3::from(*p))
            .collect();
        let (x0, x1) = trunk
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.x), b.max(v.x)));
        let span = x1 - x0;
        let depth = |x: f32| {
            let s: Vec<f32> = trunk
                .iter()
                .filter(|v| (v.x - x).abs() < 0.03 * span)
                .map(|v| v.y)
                .collect();
            assert!(!s.is_empty(), "a slice at {x}");
            s.iter().cloned().fold(f32::MIN, f32::max) - s.iter().cloned().fold(f32::MAX, f32::min)
        };
        (
            depth((x0 + x1) * 0.5),
            depth(x0 + 0.06 * span),
            depth(x1 - 0.06 * span),
        )
    }

    /// The trunk is an egg, as built: the barrel's rear end falls away more
    /// than it did as a can. (Its front end lies inside the shoulders, which
    /// are drawn in at theirs, so only the rear is a free end to measure.)
    #[test]
    fn the_trunk_is_drawn_in_at_its_ends() {
        use crate::contour::{Contour, Kind};
        let a = anatomy();
        let (mid, _, rear) = trunk_depths(&a);
        let mut can = anatomy();
        can.shapes[p::BARREL] = Some(Contour::of(Kind::Barrel).fat(0.55));
        can.shapes[p::SHOULDERS] = Some(Contour::of(Kind::Barrel).fat(0.6));
        can.shapes[p::BELLY] = None;
        let (cmid, _, crear) = trunk_depths(&can);
        let (egg, old) = (rear / mid, crear / cmid);
        assert!(egg < 0.45, "the egg's rear is {egg} of its middle");
        assert!(egg < old - 0.05, "{egg} against the can's {old}");
    }

    /// A plate is drawn from above: the topmost vertex of each plate has a
    /// lighting normal toward `+y` and is wound with its top toward `+y`, so
    /// the dome's top is the face Bevy draws and not the underside of its far
    /// wall.
    #[test]
    fn a_plate_is_drawn_from_above() {
        let a = anatomy();
        let mut g = grown::grow_at(&a, 60.0).expect("a body grows");
        let before = g.paints.len();
        adorn(&mut g, &a);
        let Some(VertexAttributeValues::Float32x3(pos)) =
            g.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let Some(VertexAttributeValues::Float32x3(nrm)) = g.mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("no normals");
        };
        let Some(Indices::U32(ix)) = g.mesh.indices() else {
            panic!("no indices");
        };
        for part in [p::PLATE_NECK, p::PLATE_MIDDLE, p::PLATE_TAIL] {
            let mine: Vec<usize> = (before..g.paints.len())
                .filter(|&i| g.paints[i][0].0 as usize == part)
                .collect();
            let top = *mine
                .iter()
                .max_by(|&&i, &&j| pos[i][1].total_cmp(&pos[j][1]))
                .expect("a plate has vertices");
            assert!(nrm[top][1] > 0.5, "plate {part}: normal {:?}", nrm[top]);
            // The triangle's own winding, as the rasteriser sees it.
            let t = ix
                .chunks(3)
                .find(|t| t.contains(&(top as u32)))
                .expect("the top is in a triangle");
            let v = |k: usize| Vec3::from(pos[t[k] as usize]);
            let face = (v(1) - v(0)).cross(v(2) - v(0));
            assert!(face.y > 0.0, "plate {part} is wound top-down: {face:?}");
        }
    }
}
