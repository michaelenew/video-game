//! **The Champion's bear**, drawn: a bear of pale light rearing over him
//! while he winds up, and swinging one great paw with him.
//!
//! **One smooth skin.** The bear is built once, as the surface of a field of
//! rounded shapes run into each other (`field`), so it has no seams and reads
//! as one animal from any side. It is posed by moving that skin's points:
//! each knows how much it belongs to the trunk, the head and each part of
//! each foreleg.
//!
//! **Where the paw is, is the simulation's** (`Effect::paw_at`,
//! `Effect::bear_shoulder`): the striking foreleg is laid along the same
//! line the hit is tested on. Through the wind-up there is no effect yet, so
//! one is made here to be asked the same questions.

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
const MIDDLE: Vec4 = Vec4::new(0.34, 0.62, 1.0, 0.84);
const OUTLINE: Vec4 = Vec4::new(1.15, 1.35, 1.9, 0.98);

impl Material for BearLight {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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
/// The right foreleg's upper part, fore part and paw; the left's follow.
const UPPER: usize = 2;
const FORE: usize = 3;
const PAW: usize = 4;
const LEG: usize = 3;
const GROUPS: usize = 8;

const SHOULDER: Vec3 = Vec3::new(1.0, 3.75, 0.25);
const ELBOW: Vec3 = Vec3::new(2.15, 2.65, 0.4);
const WRIST: Vec3 = Vec3::new(2.3, 1.75, 1.75);
const HIPS: Vec3 = Vec3::new(0.0, 1.8, -0.35);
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
    // Neck, skull, a long muzzle, an open jaw and two round ears.
    put(
        Shape::Limb(v(0.0, 3.9, 0.15), 0.72, v(0.0, 4.55, 0.85), 0.52),
        HEAD,
        0.35,
    );
    put(Shape::Egg(v(0.0, 4.8, 1.0), v(0.62, 0.56, 0.6)), HEAD, 0.2);
    put(
        Shape::Limb(v(0.0, 4.72, 1.35), 0.34, v(0.0, 4.64, 2.1), 0.21),
        HEAD,
        0.14,
    );
    put(
        Shape::Egg(v(0.0, 4.72, 2.22), v(0.17, 0.15, 0.14)),
        HEAD,
        0.04,
    );
    put(
        Shape::Limb(v(0.0, 4.34, 1.2), 0.24, v(0.0, 4.14, 1.9), 0.12),
        HEAD,
        0.08,
    );
    for side in [-1.0f32, 1.0] {
        put(
            Shape::Egg(v(0.52 * side, 5.42, 0.8), v(0.31, 0.34, 0.17)),
            HEAD,
            0.06,
        );
        // A hind leg: a heavy haunch, a bent shin, a long flat foot.
        let hip = v(0.7 * side, 1.9, -0.35);
        let knee = v(0.95 * side, 1.15, 0.5);
        let heel = v(0.95 * side, 0.32, -0.15);
        put(Shape::Limb(hip, 0.68, knee, 0.4), TRUNK, 0.3);
        put(Shape::Limb(knee, 0.4, heel, 0.3), TRUNK, 0.15);
        put(
            Shape::Limb(heel, 0.3, v(0.95 * side, 0.2, 0.7), 0.22),
            TRUNK,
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
            Shape::Egg(w + v(0.0, -0.1, 0.25), v(0.78, 0.55, 0.8)),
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
}

struct Skin {
    points: Vec<Point>,
    indices: Vec<u32>,
    /// Where the eyes begin: points from here on burn.
    eyes: usize,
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
            let x = (k as f32 - 1.5) * 0.36;
            let root = w + Vec3::new(x, -0.3, 0.88);
            let mid = root + Vec3::new(x * 0.15, -0.08, 0.34);
            let tip = root + Vec3::new(x * 0.22, -0.42, 0.44);
            spike(
                &mut points,
                &mut indices,
                paw,
                &[(root, 0.17), (mid, 0.12), (tip, 0.0)],
            );
        }
    }
    let eyes = points.len();
    for side in [-1.0f32, 1.0] {
        let c = Vec3::new(0.3 * side, 4.96, 1.53);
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
    Skin {
        points,
        indices,
        eyes,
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
    Point { at, normal, weight }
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
        .map(|(i, p)| [p.at.y, f32::from(i >= animal.eyes)])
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
            .with_inserted_indices(Indices::U32(animal.indices.clone())),
        );
        let mut light = |depth_only| {
            lights.add(BearLight {
                middle: MIDDLE,
                outline: OUTLINE,
                hero: Vec4::ZERO,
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
    /// How far through the paw's swing, 0 to 1.
    swung: f32,
    /// How much of it is there.
    there: f32,
}

fn doing(world: &sim::World, seat: usize) -> Option<Doing> {
    let p = world.players[seat];
    if let Action::Startup { kind, left } = p.action
        && p.class == sim::Class::Champion
        && kind == champion::BEAR
    {
        let startup = sim::moves::get(p.class, kind).startup.max(1);
        let reared = 1.0 - f32::from(left.min(startup)) / f32::from(startup);
        let facing = sim::V3::new(p.facing.x, sim::fixed::Fx::ZERO, p.facing.z).normalized();
        return Some(Doing {
            effect: Effect::cast(
                EffectKind::Bear,
                seat as u8,
                p.class,
                kind,
                p.pos,
                facing,
                sim::tuning::bear_reach(),
            ),
            reared,
            swung: 0.0,
            there: smooth(reared / 0.45),
        });
    }
    let effect = *world
        .effects
        .iter()
        .flatten()
        .find(|e| e.kind == EffectKind::Bear && usize::from(e.owner) == seat)?;
    let swing = sim::tuning::bear_swing().max(1);
    let linger = sim::tuning::bear_linger().max(1);
    let after = f32::from(effect.age.saturating_sub(swing)) / f32::from(linger);
    Some(Doing {
        effect,
        reared: 1.0,
        swung: f32::from(effect.age.min(swing)) / f32::from(swing),
        there: 1.0 - smooth((after - 0.25) / 0.75),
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
    lean: f32,
    back: f32,
    nod: f32,
    legs: [Bone; 6],
}

impl Pose {
    /// The trunk's bow and lunge, more the higher a point is.
    fn trunk(&self, p: Vec3) -> (Vec3, Quat) {
        let high = smooth((p.y - 0.9) / 3.0);
        // It rises onto its hind legs as he winds up.
        let crouch = (1.0 - self.reared) * 1.4 * high;
        let turn = Quat::from_rotation_x(self.lean * 0.3 * high - (1.0 - self.lean) * 0.08 * high);
        let bent = HIPS + turn * (p - HIPS);
        // The whole of it pounces after the paw, the top of it furthest and
        // sinking: the foreleg keeps a bear's length that way.
        // And off to its other side, so the striking leg is not behind its
        // own head from where its Champion's eye is.
        let lunge = Vec3::new(0.9 * high, -0.8 * high, 1.4 + 2.7 * high) * self.lean;
        (bent + lunge + Vec3::new(0.0, -crouch, -self.back), turn)
    }

    fn head(&self, p: Vec3) -> (Vec3, Quat) {
        let turn = Quat::from_rotation_x(self.nod);
        // Thrust forward as it rears, clear of its own paws.
        let out = Vec3::new(0.0, 0.0, 0.4) * self.reared;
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
    let back = sim::tuning::bear_behind().to_f32_for_render();
    let lean = smooth(doing.swung * 1.15);
    let raise = smooth((doing.reared - 0.1) / 0.8);
    // It roars, chin up, as it rears, and puts its head down behind the blow.
    let nod = -0.3 * raise * (1.0 - lean) - 0.16 * lean;
    let mut pose = Pose {
        reared: smooth(doing.reared / 0.7),
        lean,
        back,
        nod,
        legs: [Bone::rigid(Vec3::ZERO, Vec3::ZERO, Quat::IDENTITY); 6],
    };
    // Where the simulation has its paw, when it is swinging.
    let age = effect.age;
    let struck = local(effect.paw_at(age));
    let high = local(effect.paw_at(0));
    for side in [-1.0f32, 1.0] {
        let striking = side < 0.0;
        let shoulder = pose.trunk(mirror(SHOULDER, side)).0;
        // Held forward as a rearing bear holds them, then up and back.
        let held = shoulder + Vec3::new(0.7 * side, -1.3, 1.5);
        let up = if striking {
            high + Vec3::new(-1.3, -0.2, -0.8)
        } else {
            shoulder + Vec3::new(1.5 * side, 1.45, 0.45)
        };
        let mut paw = held.lerp(up, raise);
        if doing.swung > 0.0 {
            paw = if striking {
                // The hit's own path, joined on in the first frames.
                paw.lerp(struck, smooth(doing.swung * 3.0))
            } else {
                paw.lerp(shoulder + Vec3::new(1.7 * side, -0.2, 1.1), lean)
            };
        }
        let line = paw - shoulder;
        // The elbow bows out -- forward while the paw is up, back as it comes
        // down -- less as the leg is stretched.
        let slack = (1.0 - line.length() / 7.0).clamp(0.2, 1.0);
        let bow = Vec3::new(2.0 * side, -0.5, 0.2 - 1.0 * lean);
        let elbow = shoulder + line * 0.48 + bow * slack;
        let upper = Bone::lay(mirror(SHOULDER, side), mirror(ELBOW, side), shoulder, elbow);
        let fore = Bone::lay(mirror(ELBOW, side), mirror(WRIST, side), elbow, paw);
        // The paw tips with the leg, claws first, and the striking one swells
        // as it comes down: it is what hits.
        let mut hand = Bone::rigid(mirror(WRIST, side), paw, fore.turn);
        if striking {
            hand.size = 1.0 + 0.45 * smooth(doing.swung * 1.5);
        }
        let first = if striking { 0 } else { LEG };
        pose.legs[first] = upper;
        pose.legs[first + 1] = fore;
        pose.legs[first + 2] = hand;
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
