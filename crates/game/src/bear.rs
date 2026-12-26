//! **The Champion's bear**, drawn: a bear of pale light rearing over him
//! while he winds up, and swinging one great paw with him.
//!
//! **One smooth skin.** The bear is built once, as the surface of a field of
//! rounded shapes run into each other (`field`), so it has no seams and reads
//! as one animal from any side. It is posed by moving that skin's points:
//! each knows how much it belongs to the trunk, the head and each part of
//! each foreleg.
//!
//! **Where the paw and shoulder are, is the simulation's** (`Effect::paw_at`,
//! `Effect::bear_shoulder_at`): the striking foreleg is laid along the same
//! line the hit is tested on. Through the wind-up there is no effect yet, so
//! one is made here to be asked the same questions. The swing is the end of
//! the wind-up, so the paw lands as his hammer does.
//!
//! **Light, not a thing**: it is added to the picture (premultiplied, with
//! less of what is behind taken away than colour put in), furred with loose
//! tufts and streaks, dense at its head and forelegs and gone by its hips.

use bevy::asset::weak_handle;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{
    Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues,
};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{
    AsBindGroup, ColorWrites, RenderPipelineDescriptor, ShaderRef, SpecializedMeshPipelineError,
};
use bevy::render::view::NoFrustumCulling;
use sim::effects::{Effect, EffectKind};
use sim::moves::champion;
use sim::state::{Action, MAX_PLAYERS};

use crate::shapes::hash01;
use crate::{Sim, fx3};

const SHADER: Handle<Shader> = weak_handle!("b41e7c09-52ad-4f7b-8a16-9c3d5e20f4a8");

/// The light the bear is made of.
///
/// **Drawn twice**: once into the depth alone (`depth_only`), and then its
/// colour, so that only the nearest of it is seen. Without that its far leg
/// shows through its belly and it reads as glass rather than as an animal.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(BearKey)]
pub struct BearLight {
    #[uniform(0)]
    pub middle: Vec4,
    #[uniform(1)]
    pub outline: Vec4,
    #[uniform(2)]
    pub hero: Vec4,
    /// `x`: seconds of the simulation since it was cast, for its fur to drift
    /// by. `y`, `z`: which way it faces along the floor (`x` and `z`), so
    /// that it is thinned for an eye behind it and for no other.
    #[uniform(3)]
    pub time: Vec4,
    /// The first of the two: writes how near it is and no colour.
    pub depth_only: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BearKey {
    depth_only: bool,
}

impl From<&BearLight> for BearKey {
    fn from(light: &BearLight) -> Self {
        BearKey {
            depth_only: light.depth_only,
        }
    }
}

/// Dace's colour, and only his: pale blue, deeper in the middle than a pale
/// sky so that the bear still stands against one.
const MIDDLE: Vec4 = Vec4::new(0.16, 0.44, 1.0, 0.82);
const OUTLINE: Vec4 = Vec4::new(0.22, 0.72, 1.65, 0.94);

impl Material for BearLight {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// The depth goes in first: everything see-through is drawn from the far
    /// side of the picture to the near, and this moves it back in the queue.
    fn depth_bias(&self) -> f32 {
        if self.depth_only { -0.05 } else { 0.0 }
    }

    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(bevy::render::render_resource::Face::Back);
        if key.bind_group_data.depth_only {
            if let Some(depth) = descriptor.depth_stencil.as_mut() {
                depth.depth_write_enabled = true;
            }
            if let Some(fragment) = descriptor.fragment.as_mut() {
                for target in fragment.targets.iter_mut().flatten() {
                    target.write_mask = ColorWrites::empty();
                }
            }
        }
        Ok(())
    }
}

pub struct BearPlugin;

impl Plugin for BearPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("bear.wgsl"), "game/src/bear.wgsl"),
        );
        app.add_plugins(MaterialPlugin::<BearLight> {
            prepass_enabled: false,
            shadows_enabled: false,
            ..default()
        })
        .add_systems(Startup, spawn)
        .add_systems(Update, pose);
    }
}

// -- The animal ---------------------------------------------------------------
//
// Built standing on its hind legs at its own origin, looking along +z, about
// five and a half metres tall. Its right is -x.

/// What a point of the skin moves with.
const TRUNK: usize = 0;
const HEAD: usize = 1;
/// The right foreleg's upper part, fore part and paw; the left's follow,
/// then the two hind legs.
const UPPER: usize = 2;
const FORE: usize = 3;
const PAW: usize = 4;
const LEG: usize = 3;
const HIND: usize = 8;
const GROUPS: usize = 10;

const SHOULDER: Vec3 = Vec3::new(1.0, 3.75, 0.25);
const ELBOW: Vec3 = Vec3::new(2.15, 2.65, 0.4);
const WRIST: Vec3 = Vec3::new(2.3, 1.75, 1.75);
const HIPS: Vec3 = Vec3::new(0.0, 1.8, -0.35);
const HIP: Vec3 = Vec3::new(0.7, 1.85, -0.35);
const FOOT: Vec3 = Vec3::new(0.95, 0.28, -0.1);
const NECK: Vec3 = Vec3::new(0.0, 4.0, 0.35);

/// A shape in the field: a cone rounded at both ends, or an egg.
enum Shape {
    Limb(Vec3, f32, Vec3, f32),
    Egg(Vec3, Vec3),
}

struct Part {
    shape: Shape,
    group: usize,
    /// How far it runs into what it touches.
    blend: f32,
}

fn mirror(v: Vec3, side: f32) -> Vec3 {
    Vec3::new(v.x * side, v.y, v.z)
}

fn parts() -> Vec<Part> {
    let mut out = Vec::new();
    let mut put = |shape, group, blend| {
        out.push(Part {
            shape,
            group,
            blend,
        })
    };
    let v = Vec3::new;
    // Rump, belly, chest and the hump over the shoulders, which says bear.
    put(
        Shape::Egg(v(0.0, 1.9, -0.45), v(1.05, 1.0, 1.0)),
        TRUNK,
        0.4,
    );
    put(
        Shape::Egg(v(0.0, 2.6, -0.1), v(1.05, 1.2, 0.95)),
        TRUNK,
        0.5,
    );
    put(
        Shape::Egg(v(0.0, 3.45, 0.1), v(1.2, 1.05, 0.95)),
        TRUNK,
        0.5,
    );
    put(
        Shape::Egg(v(0.0, 4.05, -0.45), v(0.85, 0.75, 0.75)),
        TRUNK,
        0.35,
    );
    put(
        Shape::Egg(v(0.0, 1.75, -1.45), v(0.25, 0.25, 0.3)),
        TRUNK,
        0.15,
    );
    // A heavy neck, a broad skull under a brow, a deep muzzle, an open jaw.
    put(
        Shape::Limb(v(0.0, 3.85, 0.15), 0.85, v(0.0, 4.5, 0.85), 0.66),
        HEAD,
        0.35,
    );
    put(Shape::Egg(v(0.0, 4.75, 1.0), v(0.8, 0.62, 0.66)), HEAD, 0.2);
    put(
        Shape::Egg(v(0.0, 5.08, 1.42), v(0.62, 0.2, 0.3)),
        HEAD,
        0.08,
    );
    put(
        Shape::Limb(v(0.0, 4.66, 1.45), 0.42, v(0.0, 4.6, 2.08), 0.27),
        HEAD,
        0.12,
    );
    put(
        Shape::Egg(v(0.0, 4.71, 2.24), v(0.21, 0.17, 0.15)),
        HEAD,
        0.04,
    );
    put(
        Shape::Limb(v(0.0, 4.22, 1.2), 0.28, v(0.0, 4.02, 1.92), 0.14),
        HEAD,
        0.07,
    );
    for side in [-1.0f32, 1.0] {
        put(
            Shape::Egg(v(0.64 * side, 5.27, 0.72), v(0.21, 0.22, 0.13)),
            HEAD,
            0.06,
        );
        // A hind leg: a heavy haunch, a bent shin, a long flat foot.
        let hip = v(0.7 * side, 1.9, -0.35);
        let knee = v(0.95 * side, 1.15, 0.5);
        let heel = v(0.95 * side, 0.32, -0.15);
        let hind = HIND + usize::from(side > 0.0);
        put(Shape::Limb(hip, 0.72, knee, 0.46), hind, 0.3);
        put(Shape::Limb(knee, 0.46, heel, 0.36), hind, 0.15);
        put(
            Shape::Limb(heel, 0.34, v(0.95 * side, 0.22, 0.7), 0.24),
            hind,
            0.12,
        );
        // A foreleg, held out from the trunk, and the great paw.
        let leg = if side < 0.0 { 0 } else { LEG };
        let (s, e, w) = (
            mirror(SHOULDER, side),
            mirror(ELBOW, side),
            mirror(WRIST, side),
        );
        put(Shape::Limb(s, 0.72, e, 0.52), UPPER + leg, 0.3);
        put(Shape::Limb(e, 0.54, w, 0.52), FORE + leg, 0.15);
        put(
            Shape::Egg(w + v(0.0, -0.06, 0.3), v(0.74, 0.34, 0.82)),
            PAW + leg,
            0.18,
        );
    }
    out
}

impl Part {
    /// How far `p` is outside it (negative inside).
    fn reach(&self, p: Vec3) -> f32 {
        match self.shape {
            Shape::Limb(a, ra, b, rb) => {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                (p - a - ab * t).length() - (ra + (rb - ra) * t)
            }
            Shape::Egg(c, r) => {
                let q = p - c;
                let k0 = (q / r).length();
                let k1 = (q / (r * r)).length();
                if k1 < 1e-5 {
                    -r.min_element()
                } else {
                    k0 * (k0 - 1.0) / k1
                }
            }
        }
    }
}

/// The whole animal as one field: its parts run into each other.
fn field(parts: &[Part], p: Vec3) -> f32 {
    let mut d = 1e3f32;
    for part in parts {
        let e = part.reach(p);
        let k = part.blend;
        let h = (k - (d - e).abs()).max(0.0) / k;
        d = d.min(e) - h * h * k * 0.25;
    }
    d
}

/// One point of the skin as built.
#[derive(Clone, Copy)]
struct Point {
    at: Vec3,
    normal: Vec3,
    weight: [f32; GROUPS],
    /// Nought on the skin, up to 0.45 at the end of a tuft.
    tip: f32,
}

struct Skin {
    points: Vec<Point>,
    indices: Vec<u32>,
    /// Where the eyes begin, and the fur: the points between burn.
    eyes: usize,
    fur: usize,
}

const CELL: f32 = 0.085;
const LOW: Vec3 = Vec3::new(-3.3, -0.2, -2.1);
const HIGH: Vec3 = Vec3::new(3.3, 6.0, 2.8);

/// The surface of the field, one point to each grid cell it passes through.
fn skin() -> Skin {
    let parts = parts();
    let size = ((HIGH - LOW) / CELL).ceil().as_uvec3() + UVec3::ONE;
    let (nx, ny, nz) = (size.x as usize, size.y as usize, size.z as usize);
    let at = |i: usize, j: usize, k: usize| LOW + Vec3::new(i as f32, j as f32, k as f32) * CELL;
    let index = |i: usize, j: usize, k: usize| i + nx * (j + ny * k);
    let mut values = vec![0.0f32; nx * ny * nz];
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                values[index(i, j, k)] = field(&parts, at(i, j, k));
            }
        }
    }
    let mut points = Vec::new();
    let mut cell = vec![u32::MAX; nx * ny * nz];
    for k in 0..nz - 1 {
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let corner = |c: usize| (i + (c & 1), j + (c >> 1 & 1), k + (c >> 2));
                let value = |c: usize| {
                    let (a, b, d) = corner(c);
                    values[index(a, b, d)]
                };
                let mut sum = Vec3::ZERO;
                let mut crossings = 0;
                for axis in 0..3 {
                    for c in 0..8 {
                        if c >> axis & 1 == 1 {
                            continue;
                        }
                        let other = c | 1 << axis;
                        let (va, vb) = (value(c), value(other));
                        if (va < 0.0) != (vb < 0.0) {
                            let (a, b) = (corner(c), corner(other));
                            let t = va / (va - vb);
                            sum += at(a.0, a.1, a.2).lerp(at(b.0, b.1, b.2), t);
                            crossings += 1;
                        }
                    }
                }
                if crossings == 0 {
                    continue;
                }
                cell[index(i, j, k)] = points.len() as u32;
                points.push(point(&parts, sum / crossings as f32));
            }
        }
    }
    // A square of the surface across every grid edge it cuts, wound to face
    // out of the animal.
    let mut indices = Vec::new();
    for k in 1..nz - 1 {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let here = values[index(i, j, k)];
                for axis in 0..3 {
                    let step = |a: usize| usize::from(a == axis);
                    let there = values[index(i + step(0), j + step(1), k + step(2))];
                    if (here < 0.0) == (there < 0.0) {
                        continue;
                    }
                    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                    let back = |du: usize, dv: usize| {
                        let mut c = [i, j, k];
                        c[u] -= du;
                        c[v] -= dv;
                        cell[index(c[0], c[1], c[2])]
                    };
                    let mut q = [back(1, 1), back(0, 1), back(0, 0), back(1, 0)];
                    if here >= 0.0 {
                        q.reverse();
                    }
                    indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
        }
    }
    // Claws, curving down and forward off each paw, and the eyes.
    for side in [-1.0f32, 1.0] {
        let paw = PAW + if side < 0.0 { 0 } else { LEG };
        let w = mirror(WRIST, side);
        for k in 0..4 {
            let x = (k as f32 - 1.5) * 0.34;
            let root = w + Vec3::new(x, -0.08, 1.0);
            let mid = root + Vec3::new(x * 0.12, -0.04, 0.2);
            let tip = root + Vec3::new(x * 0.18, -0.24, 0.28);
            spike(
                &mut points,
                &mut indices,
                paw,
                &[(root, 0.11), (mid, 0.07), (tip, 0.0)],
            );
        }
    }
    let eyes = points.len();
    for side in [-1.0f32, 1.0] {
        let c = Vec3::new(0.34 * side, 4.9, 1.62);
        spike(
            &mut points,
            &mut indices,
            HEAD,
            &[
                (c - Vec3::Z * 0.1, 0.0),
                (c - Vec3::Z * 0.04, 0.11),
                (c + Vec3::Z * 0.04, 0.11),
                (c + Vec3::Z * 0.1, 0.0),
            ],
        );
    }
    let fur = points.len();
    tufts(&mut points, &mut indices, fur.min(eyes));
    Skin {
        points,
        indices,
        eyes,
        fur,
    }
}

/// Which way the hair lies: down and back.
const LIE: Vec3 = Vec3::new(0.0, -0.75, -0.66);

/// **The ragged edge**: loose tufts off the hump, the jaw and cheeks, the
/// elbows, the backs of the forelegs and the flanks, lying as the hair does.
/// Points `0..skin` of `points` are the skin they grow from.
fn tufts(points: &mut Vec<Point>, indices: &mut Vec<u32>, skin: usize) {
    // (middle, how far round it, how long, one point in how many)
    const PATCHES: [(Vec3, f32, f32, usize); 7] = [
        (Vec3::new(0.0, 4.6, -0.5), 1.0, 0.62, 9),
        (Vec3::new(0.0, 4.25, 1.3), 0.7, 0.4, 7),
        (Vec3::new(0.75, 4.6, 0.9), 0.45, 0.42, 6),
        (Vec3::new(2.3, 2.6, 0.2), 0.75, 0.6, 9),
        (Vec3::new(1.1, 3.0, -0.3), 0.8, 0.5, 14),
        (Vec3::new(2.45, 2.0, 1.2), 0.6, 0.4, 9),
        (Vec3::new(0.0, 3.4, -0.9), 0.9, 0.5, 14),
    ];
    for i in 0..skin {
        let point = points[i];
        let mirrored = Vec3::new(point.at.x.abs(), point.at.y, point.at.z);
        let roll = hash01(i as u32, 7, 3);
        let Some(&(_, _, long, _)) = PATCHES.iter().find(|&&(c, r, _, one)| {
            mirrored.distance_squared(c) < r * r && hash01(i as u32, 1, 9) * (one as f32) < 1.0
        }) else {
            continue;
        };
        let n = point.normal;
        let lie = (LIE - n * LIE.dot(n)).normalize_or(LIE);
        let long = long * (0.55 + 0.8 * roll);
        let out = (lie + n * (0.35 + 0.4 * hash01(i as u32, 5, 1))).normalize_or(n);
        let across = out.cross(n).normalize_or(Vec3::X);
        let base = points.len() as u32;
        let root = point.at - n * 0.03;
        for (at, tip) in [
            (root + across * 0.1, 0.0),
            (root + n * 0.09, 0.0),
            (root - across * 0.1, 0.0),
            (root + out * long, 0.45),
        ] {
            points.push(Point {
                at,
                normal: n,
                weight: point.weight,
                tip,
            });
        }
        for tri in [[0u32, 3, 1], [1, 3, 2], [0, 1, 3], [1, 2, 3]] {
            indices.extend(tri.map(|k| base + k));
        }
    }
}

/// A point on the field's surface: which way it faces and what it moves with.
fn point(parts: &[Part], at: Vec3) -> Point {
    let e = 0.03;
    let slope = |d: Vec3| field(parts, at + d * e) - field(parts, at - d * e);
    let normal = Vec3::new(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z)).normalize_or(Vec3::Y);
    let mut near = [1e3f32; GROUPS];
    for part in parts {
        near[part.group] = near[part.group].min(part.reach(at));
    }
    let mut weight = near.map(|d| (-d.max(0.0) * 9.0).exp());
    let sum: f32 = weight.iter().sum();
    for w in &mut weight {
        *w /= sum.max(1e-6);
    }
    Point {
        at,
        normal,
        weight,
        tip: 0.0,
    }
}

/// A round spike through `rings` of (middle, radius), moving with `group`.
fn spike(points: &mut Vec<Point>, indices: &mut Vec<u32>, group: usize, rings: &[(Vec3, f32)]) {
    const ROUND: usize = 6;
    let base = points.len() as u32;
    let mut weight = [0.0; GROUPS];
    weight[group] = 1.0;
    for (n, &(c, r)) in rings.iter().enumerate() {
        let along = (rings[(n + 1).min(rings.len() - 1)].0 - rings[n.saturating_sub(1)].0)
            .normalize_or(Vec3::Z);
        let (a, b) = along.any_orthonormal_pair();
        for s in 0..ROUND {
            let t = s as f32 / ROUND as f32 * std::f32::consts::TAU;
            let out = a * t.cos() + b * t.sin();
            points.push(Point {
                at: c + out * r,
                normal: out,
                weight,
                tip: 0.0,
            });
        }
    }
    for n in 0..rings.len() - 1 {
        for s in 0..ROUND {
            let at = |ring: usize, s: usize| base + (ring * ROUND + s % ROUND) as u32;
            let (a, b, c, d) = (at(n, s), at(n, s + 1), at(n + 1, s + 1), at(n + 1, s));
            indices.extend([a, b, c, a, c, d]);
        }
    }
}

// -- On the stage ---------------------------------------------------------------

/// How much of it a point is, 0 to 1: all of it at the head, forequarters
/// and paws, thinning to nothing by the hips.
fn density(point: &Point) -> f32 {
    let body = smooth((point.at.y + 0.25 * point.at.z - 1.9) / 1.6);
    let legs: f32 = (UPPER..HIND).map(|g| point.weight[g]).sum();
    let paws = point.weight[PAW] + point.weight[PAW + LEG];
    body.max(legs * 0.85).max(paws)
}

/// The built animal, kept to pose from.
#[derive(Resource)]
struct Animal(Skin);

/// One seat's bear.
#[derive(Component)]
struct Bear {
    seat: usize,
    mesh: Handle<Mesh>,
    light: Handle<BearLight>,
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lights: ResMut<Assets<BearLight>>,
) {
    let animal = skin();
    let positions: Vec<[f32; 3]> = animal.points.iter().map(|p| p.at.to_array()).collect();
    let normals: Vec<[f32; 3]> = animal.points.iter().map(|p| p.normal.to_array()).collect();
    let uvs: Vec<[f32; 2]> = animal
        .points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let eye = i >= animal.eyes && i < animal.fur;
            [density(p), if eye { 1.0 } else { p.tip }]
        })
        .collect();
    // Where each point was built, for the fur's streaks to stay on it.
    let built: Vec<[f32; 4]> = animal
        .points
        .iter()
        .map(|p| [p.at.x, p.at.y, p.at.z, 1.0])
        .collect();
    for seat in 0..MAX_PLAYERS {
        let mesh = meshes.add(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, built.clone())
            .with_inserted_indices(Indices::U32(animal.indices.clone())),
        );
        let mut light = |depth_only| {
            lights.add(BearLight {
                middle: MIDDLE,
                outline: OUTLINE,
                hero: Vec4::ZERO,
                time: Vec4::ZERO,
                depth_only,
            })
        };
        let (depth, light) = (light(true), light(false));
        let drawn = |mesh: &Handle<Mesh>| {
            (
                Mesh3d(mesh.clone()),
                Transform::default(),
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
            )
        };
        let under = commands
            .spawn((drawn(&mesh), MeshMaterial3d(depth), Visibility::Inherited))
            .id();
        commands
            .spawn((
                drawn(&mesh),
                MeshMaterial3d(light.clone()),
                Visibility::Hidden,
                Bear { seat, mesh, light },
            ))
            .add_child(under);
    }
    commands.insert_resource(Animal(animal));
}

/// What the bear is doing on this picture.
struct Doing {
    /// The effect to ask where its paw and shoulder are: the world's, or
    /// through the wind-up one made to be asked.
    effect: Effect,
    /// How far through the wind-up, 0 to 1.
    reared: f32,
    /// Frames into the swing, which is the wind-up's last.
    swung: u16,
    /// How much of it is there.
    there: f32,
    /// Seconds since it came.
    seconds: f32,
}

fn doing(world: &sim::World, seat: usize) -> Option<Doing> {
    let p = world.players[seat];
    let swing = sim::tuning::bear_swing().max(1);
    if let Action::Startup { kind, left } = p.action
        && p.class == sim::Class::Champion
        && kind == champion::BEAR
    {
        let startup = sim::moves::get(p.class, kind).startup.max(1);
        let reared = 1.0 - f32::from(left.min(startup)) / f32::from(startup);
        let facing = sim::V3::new(p.facing.x, sim::fixed::Fx::ZERO, p.facing.z).normalized();
        let reach = sim::tuning::bear_reach();
        let mut effect = Effect::cast(
            EffectKind::Bear,
            seat as u8,
            p.class,
            kind,
            p.pos,
            facing,
            reach,
        );
        // Where the paw will come down, asked as the world will ask it.
        effect.home = sim::aim::bear_lands(
            p.pos,
            facing,
            p.aim_path.dir(),
            p.grounded,
            reach,
            sim::tuning::bear_rests(),
            &world.terrain(),
        );
        return Some(Doing {
            effect,
            reared,
            swung: swing.saturating_sub(left),
            there: smooth(reared / 0.45),
            seconds: reared * f32::from(startup) / 60.0,
        });
    }
    let effect = *world
        .effects
        .iter()
        .flatten()
        .find(|e| e.kind == EffectKind::Bear && usize::from(e.owner) == seat)?;
    let through = f32::from(effect.age) / f32::from(effect.life.max(1));
    Some(Doing {
        effect,
        reared: 1.0,
        swung: swing,
        there: 1.0 - smooth((through - 0.4) / 0.6),
        seconds: 0.6 + f32::from(effect.age) / 60.0,
    })
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A rigid move with a stretch along one line: what one part of the skin
/// does.
#[derive(Clone, Copy)]
struct Bone {
    from: Vec3,
    to: Vec3,
    turn: Quat,
    along: Vec3,
    stretch: f32,
    size: f32,
}

impl Bone {
    fn rigid(from: Vec3, to: Vec3, turn: Quat) -> Bone {
        Bone {
            from,
            to,
            turn,
            along: Vec3::Y,
            stretch: 1.0,
            size: 1.0,
        }
    }

    /// The segment `a`-`b` as built, laid on `c`-`d`.
    fn lay(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> Bone {
        let built = b - a;
        let now = d - c;
        Bone {
            from: a,
            to: c,
            turn: Quat::from_rotation_arc(built.normalize_or(Vec3::Y), now.normalize_or(Vec3::Y)),
            along: built.normalize_or(Vec3::Y),
            stretch: now.length() / built.length().max(0.01),
            size: 1.0,
        }
    }

    fn place(&self, p: Vec3) -> Vec3 {
        let q = p - self.from;
        let long = q + self.along * q.dot(self.along) * (self.stretch - 1.0);
        self.to + self.turn * long * self.size
    }
}

/// Where every part of the animal goes, in its own space: origin at its
/// Champion's feet, +z the way he faces.
struct Pose {
    reared: f32,
    /// How far into the lunge, 0 to 1.
    lean: f32,
    back: f32,
    nod: f32,
    /// How far the lunge has carried the whole of it.
    carried: Vec3,
    /// The forelegs' six parts, then the hind legs.
    legs: [Bone; 8],
}

/// How far the trunk tips forward in the lunge, in radians.
const TIP: f32 = 0.95;

impl Pose {
    /// The trunk: tipped forward about the hips, and carried by the lunge.
    fn trunk(&self, p: Vec3) -> (Vec3, Quat) {
        let high = smooth((p.y - 1.2) / 1.4);
        // It rises onto its hind legs as he winds up.
        let crouch = (1.0 - self.reared) * 1.4 * smooth((p.y - 0.9) / 3.0);
        let turn = Quat::from_rotation_x((self.lean * TIP - (1.0 - self.lean) * 0.08) * high);
        let bent = HIPS + turn * (p - HIPS);
        (
            bent + self.carried + Vec3::new(0.0, -crouch, -self.back),
            turn,
        )
    }

    fn head(&self, p: Vec3) -> (Vec3, Quat) {
        let turn = Quat::from_rotation_x(self.nod);
        // Thrust forward as it rears, clear of its own paws.
        let out = Vec3::new(0.0, 0.0, 0.3) * self.reared;
        let (at, lean) = self.trunk(NECK + turn * (p - NECK) + out);
        (at, lean * turn)
    }

    fn at(&self, point: &Point) -> Vec3 {
        let (mut at, mut total) = (Vec3::ZERO, 0.0);
        for (group, &w) in point.weight.iter().enumerate() {
            if w < 0.002 {
                continue;
            }
            at += w * match group {
                TRUNK => self.trunk(point.at).0,
                HEAD => self.head(point.at).0,
                leg => self.legs[leg - UPPER].place(point.at),
            };
            total += w;
        }
        at / total.max(1e-6)
    }

    fn normal(&self, point: &Point) -> Vec3 {
        let mut normal = Vec3::ZERO;
        for (group, &w) in point.weight.iter().enumerate() {
            if w < 0.002 {
                continue;
            }
            let turn = match group {
                TRUNK => self.trunk(point.at).1,
                HEAD => self.head(point.at).1,
                leg => self.legs[leg - UPPER].turn,
            };
            normal += w * (turn * point.normal);
        }
        normal.normalize_or(Vec3::Y)
    }
}

/// The pose for a moment of it. `local` takes a place of the world's into
/// the animal's own space.
fn posed(doing: &Doing, local: impl Fn(sim::V3) -> Vec3) -> Pose {
    let effect = &doing.effect;
    let swing = sim::tuning::bear_swing().max(1);
    let swung = f32::from(doing.swung) / f32::from(swing);
    let back = sim::tuning::bear_behind().to_f32_for_render();
    let lean = smooth(swung);
    let raise = smooth((doing.reared - 0.1) / 0.65);
    let mut pose = Pose {
        reared: smooth(doing.reared / 0.6),
        lean,
        back,
        // Chin up as it rears; level, behind the blow, as it lunges.
        nod: -0.25 * raise * (1.0 - lean) - 0.8 * TIP * lean,
        carried: Vec3::ZERO,
        legs: [Bone::rigid(Vec3::ZERO, Vec3::ZERO, Quat::IDENTITY); 8],
    };
    // **The lunge**: the body goes so that its shoulders are where the
    // simulation has them, short of the paw by a foreleg.
    let paw_now = local(effect.paw_at(doing.swung));
    let high = local(effect.paw_at(0));
    let struck = local(effect.bear_shoulder_at(swing));
    // Where the tipped trunk would have them, uncarried.
    let level = Vec3::new(0.0, SHOULDER.y, SHOULDER.z);
    let tipped = HIPS + Quat::from_rotation_x(TIP) * (level - HIPS) - Vec3::Z * back;
    pose.carried = (struck - tipped) * lean;
    for side in [-1.0f32, 1.0] {
        let striking = side < 0.0;
        let shoulder = pose.trunk(mirror(SHOULDER, side)).0;
        // Held forward as a rearing bear holds them, then up and back.
        let held = shoulder + Vec3::new(0.7 * side, -1.3, 1.5);
        let up = if striking {
            high + Vec3::new(-1.3, -0.4, -0.6)
        } else {
            shoulder + Vec3::new(1.4 * side, 1.3, 0.45)
        };
        let mut paw = held.lerp(up, raise);
        if swung > 0.0 {
            paw = if striking {
                // The hit's own path, joined on as it starts down.
                paw.lerp(paw_now, smooth(swung * 1.6))
            } else {
                // The other comes down to brace beside it, short and wide.
                let brace = Vec3::new(
                    shoulder.x + 0.9 * side,
                    paw_now.y.min(shoulder.y),
                    shoulder.z + 1.0,
                );
                paw.lerp(brace, lean)
            };
        }
        let line = paw - shoulder;
        // The elbow bows out, less as the leg is stretched.
        let slack = (1.0 - line.length() / 5.0).clamp(0.12, 0.6);
        let bow = Vec3::new(1.6 * side, -0.2, 0.3 - 1.4 * lean);
        let elbow = shoulder + line * 0.5 + bow * slack;
        let upper = Bone::lay(mirror(SHOULDER, side), mirror(ELBOW, side), shoulder, elbow);
        let fore = Bone::lay(mirror(ELBOW, side), mirror(WRIST, side), elbow, paw);
        // The paw tips with the leg until it lands, and lands flat; the
        // striking one swells as it comes down: it is what hits.
        let mut hand = Bone::rigid(
            mirror(WRIST, side),
            paw,
            fore.turn.slerp(Quat::IDENTITY, lean),
        );
        if striking {
            hand.size = 1.0 + 0.4 * lean;
        }
        let first = if striking { 0 } else { LEG };
        pose.legs[first] = upper;
        pose.legs[first + 1] = fore;
        pose.legs[first + 2] = hand;
        // A hind leg: planted where it stood, and in the lunge set behind
        // the hips to drive off.
        let hip = pose.trunk(mirror(HIP, side)).0;
        let planted = mirror(FOOT, side) - Vec3::Z * back;
        let driving = hip + Vec3::new(0.35 * side, -(HIP.y - FOOT.y), -1.0);
        let foot = planted.lerp(driving, lean);
        pose.legs[6 + usize::from(side > 0.0)] =
            Bone::lay(mirror(HIP, side), mirror(FOOT, side), hip, foot);
    }
    pose
}

fn pose(
    sim: Res<Sim>,
    animal: Res<Animal>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lights: ResMut<Assets<BearLight>>,
    mut bears: Query<(&Bear, &mut Transform, &mut Visibility)>,
) {
    for (bear, mut at, mut visible) in &mut bears {
        let Some(doing) = doing(&sim.cur, bear.seat).filter(|d| d.there > 0.001) else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        *visible = Visibility::Inherited;
        let feet = fx3(doing.effect.pos);
        let facing = fx3(doing.effect.dir).with_y(0.0).normalize_or(Vec3::Z);
        at.translation = feet;
        at.rotation = Quat::from_rotation_y(facing.x.atan2(facing.z));
        let inverse = at.rotation.inverse();
        let pose = posed(&doing, |p| inverse * (fx3(p) - feet));
        if let Some(light) = lights.get_mut(&bear.light) {
            let chest = fx3(sim.cur.players[bear.seat].pos) + Vec3::Y;
            light.hero = chest.extend(doing.there);
            light.time = Vec4::new(doing.seconds, facing.x, facing.z, 0.0);
        }
        let Some(mesh) = meshes.get_mut(&bear.mesh) else {
            continue;
        };
        // In place, both: no picture allocates.
        if let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            for (to, point) in positions.iter_mut().zip(&animal.0.points) {
                *to = pose.at(point).to_array();
            }
        }
        if let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
        {
            for (to, point) in normals.iter_mut().zip(&animal.0.points) {
                *to = pose.normal(point).to_array();
            }
        }
    }
}
