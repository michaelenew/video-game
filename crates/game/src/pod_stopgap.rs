//! **The seed pods drawn** (`sim::glide`, `look::pod`): a lit magenta lantern
//! where the hands take each, on a short stem, gone while it grows back.
//! `POD_LOOK` 1 is that alone, 2 adds a swell as the fighter comes under it,
//! 3 (the default) adds a drifting skirt. Drawing only: the catch is the sim's.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::glide::{self, PODS};
use sim::underfall::root::LIMBS;

/// Round a pod.
const ROUND: u32 = 20;
/// Its profile, `(radius, height)` about where the hands take it, metres: a
/// round lantern with a neck, bigger than the old pear so it holds at 15 m.
const BODY: [(f32, f32); 9] = [
    (0.02, -0.85),
    (0.40, -0.74),
    (0.72, -0.40),
    (0.85, 0.05),
    (0.72, 0.50),
    (0.40, 0.82),
    (0.20, 0.98),
    (0.14, 1.12),
    (0.02, 1.20),
];
/// The petals of option 3's skirt, and how long and how wide each is, metres.
const PETALS: usize = 8;
const PETAL: (f32, f32) = (2.1, 0.75);
/// The longest a stem is, metres: the nearest bough, or this.
const STEM_LONGEST: f32 = 8.0;

/// Which of the three drawings (`POD_LOOK` 1, 2 or 3), 3 by default.
#[derive(Resource, Clone, Copy, PartialEq)]
struct Style(u8);

fn lathe(profile: &[(f32, f32)]) -> Mesh {
    let (mut at, mut normal, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for (k, &(r, y)) in profile.iter().enumerate() {
        let (a, b) = (
            profile[k.saturating_sub(1)],
            profile[(k + 1).min(profile.len() - 1)],
        );
        let n = Vec2::new(b.1 - a.1, a.0 - b.0).normalize_or(Vec2::X);
        for i in 0..ROUND {
            let t = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            let (s, c) = t.sin_cos();
            at.push([c * r, y, s * r]);
            normal.push([c * n.x, n.y, s * n.x]);
        }
    }
    for k in 0..profile.len() as u32 - 1 {
        for i in 0..ROUND {
            let (a, b) = (k * ROUND + i, k * ROUND + (i + 1) % ROUND);
            index.extend([a, a + ROUND, b, b, a + ROUND, b + ROUND]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normal);
    mesh.insert_indices(Indices::U32(index));
    mesh
}

/// **The skirt**: `PETALS` leaf-shaped blades flaring down and out from the
/// pod's waist, each a strip of four quads, seen from both sides.
fn skirt() -> Mesh {
    let (mut at, mut normal, mut index) = (Vec::new(), Vec::new(), Vec::new());
    let rows = 5u32;
    for p in 0..PETALS {
        let yaw = p as f32 / PETALS as f32 * std::f32::consts::TAU;
        let (s, c) = yaw.sin_cos();
        let base = at.len() as u32;
        for r in 0..rows {
            let t = r as f32 / (rows - 1) as f32;
            // Out along the petal and down, widest a third of the way.
            let out = 0.55 + PETAL.0 * t * 0.8;
            let y = -0.15 - PETAL.0 * t * 0.55 + 0.35 * (t * 3.1).sin().max(0.0);
            let wide = PETAL.1 * (std::f32::consts::PI * t.powf(0.8)).sin().max(0.04);
            for side in [-1.0f32, 1.0] {
                at.push([c * out - s * wide * side, y, s * out + c * wide * side]);
                normal.push([0.0, 1.0, 0.0]);
            }
        }
        for r in 0..rows - 1 {
            let a = base + r * 2;
            index.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
            index.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normal);
    mesh.insert_indices(Indices::U32(index));
    mesh
}

/// One pod as drawn: which, and the material that glows (so the swell can
/// brighten it).
#[derive(Component)]
struct Pod(usize, Handle<StandardMaterial>);

/// The skirt of one.
#[derive(Component)]
struct Skirt;

/// A rod from one point to another.
fn rod(a: Vec3, b: Vec3) -> Transform {
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            (b - a).normalize_or(Vec3::Y),
        ))
        .with_scale(Vec3::new(1.0, a.distance(b), 1.0))
}

/// Where the nearest bough is from a pod, metres (the joints of the limbs).
fn bough(pod: Vec3) -> Vec3 {
    let mut best = Vec3::new(0.0, 1.0, 0.0) * 1000.0;
    for limb in &LIMBS {
        for j in limb.nodes {
            let at = Vec3::new(j.x as f32, j.top as f32, j.z as f32) * 0.01 - pod;
            if at.length() < best.length() {
                best = at;
            }
        }
    }
    best
}

fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let style = Style(
        crate::platform::env_parsed::<u8>("POD_LOOK")
            .unwrap_or(3)
            .clamp(1, 3),
    );
    commands.insert_resource(style);
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb_from_array(look::pod::STEM),
        perceptual_roughness: 0.9,
        ..default()
    });
    let knot = meshes.add(Sphere::new(0.28).mesh().ico(1).unwrap());
    let (body, stalk, fringe) = (
        meshes.add(lathe(&BODY)),
        meshes.add(Cylinder::new(0.07, 1.0)),
        meshes.add(skirt()),
    );
    for k in 0..PODS.len() {
        let pod = place(k, sim::V3::ZERO);
        let fruit = materials.add(StandardMaterial {
            base_color: Color::srgb_from_array(look::pod::SKIN),
            emissive: LinearRgba::rgb(look::pod::GLOW[0], look::pod::GLOW[1], look::pod::GLOW[2]),
            perceptual_roughness: 0.5,
            cull_mode: None,
            ..default()
        });
        // A short stem toward the nearest bough, turned up so it hangs from
        // above, and no longer than the bough is.
        let toward = bough(pod);
        // With no bough in reach (pod C's is 51 m off) it hangs by a short
        // thin tendril ending in a small knot, not a rope to nowhere.
        let near_bough = toward.length() <= 20.0;
        let length = if near_bough {
            toward.length().min(STEM_LONGEST)
        } else {
            2.2
        };
        let up = (toward.normalize_or(Vec3::Y) + Vec3::Y).normalize_or(Vec3::Y);
        let top = Vec3::Y * BODY[BODY.len() - 1].1;
        commands
            .spawn((
                Pod(k, fruit.clone()),
                Mesh3d(body.clone()),
                MeshMaterial3d(fruit.clone()),
                Transform::from_translation(pod),
                Visibility::Hidden,
                Name::new("a pod"),
            ))
            .with_children(|p| {
                let mut stem = rod(top, top + up * length);
                if !near_bough {
                    stem.scale.x = 0.55;
                    stem.scale.z = 0.55;
                    p.spawn((
                        Mesh3d(knot.clone()),
                        MeshMaterial3d(wood.clone()),
                        Transform::from_translation(top + up * length),
                    ));
                }
                p.spawn((Mesh3d(stalk.clone()), MeshMaterial3d(wood.clone()), stem));
                if style.0 == 3 {
                    p.spawn((
                        Skirt,
                        Mesh3d(fringe.clone()),
                        MeshMaterial3d(fruit.clone()),
                        Transform::default(),
                    ));
                }
            });
    }
}

fn place(k: usize, map_origin: sim::V3) -> Vec3 {
    let v = glide::at(k, map_origin);
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

fn show(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    style: Res<Style>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pods: Query<(&Pod, &mut Transform, &mut Visibility, &Children)>,
    mut skirts: Query<&mut Transform, (With<Skirt>, Without<Pod>)>,
) {
    let w = &sim.cur;
    let there = w.valley.on && sim::underfall::is(w.arena) && !storey.bowl();
    let me = w.players[sim.local_player()].pos;
    for (pod, mut at, mut seen, kids) in &mut pods {
        let k = pod.0;
        let ripe = there && w.pods[k] == 0;
        seen.set_if_neq(if ripe {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !ripe {
            continue;
        }
        let home = place(k, w.map_origin());
        let near = home.distance(Vec3::new(
            me.x.to_f32_for_render(),
            me.y.to_f32_for_render(),
            me.z.to_f32_for_render(),
        ));
        let (mut size, mut light) = (1.0, 1.0);
        let mut moved = Transform::from_translation(home);
        if style.0 >= 2 {
            // Option 2 swells as you come under it; 3 keeps it too.
            size = look::pod::swell(near);
            light = look::pod::brighten(near);
        }
        if style.0 == 3 {
            let (rise, sway, flutter) = look::pod::drift(w.frame, k);
            moved.translation.y += rise;
            moved.rotation = Quat::from_rotation_z(sway) * Quat::from_rotation_x(sway * 0.6);
            for kid in kids.iter() {
                if let Ok(mut t) = skirts.get_mut(kid) {
                    t.scale = Vec3::new(
                        1.0 + 0.12 * flutter,
                        1.0 - 0.18 * flutter,
                        1.0 + 0.12 * flutter,
                    );
                }
            }
        }
        moved.scale = Vec3::splat(size);
        *at = moved;
        if let Some(m) = materials.get_mut(&pod.1) {
            let g = look::pod::GLOW;
            let e = LinearRgba::rgb(g[0] * light, g[1] * light, g[2] * light);
            if m.emissive != e {
                m.emissive = e;
            }
        }
    }
}

pub struct PodPlugin;

impl Plugin for PodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang).add_systems(Update, show);
    }
}
