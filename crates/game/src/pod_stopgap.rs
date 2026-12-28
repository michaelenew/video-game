//! **A plain stopgap for the two pods** (`sim::glide`) until the drawing lead
//! draws them: a pear on a stalk where the hands take each, gone while it grows
//! back. To be thrown away whole, with its one line in `main`.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use sim::glide::{self, PODS};
use sim::underfall::root::LIMBS;

/// Round the pear.
const ROUND: u32 = 16;
/// Its profile, `(radius, height)` about where the hands take it, metres.
const PEAR: [(f32, f32); 7] = [
    (0.02, -0.55),
    (0.42, -0.42),
    (0.55, -0.08),
    (0.40, 0.25),
    (0.20, 0.50),
    (0.14, 0.72),
    (0.02, 0.82),
];
/// The limb whose tip each hangs by: the fork, the low limb.
const HANGS_FROM: [usize; PODS.len()] = [2, 0, 2];

fn pear() -> Mesh {
    let (mut at, mut normal, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for (k, &(r, y)) in PEAR.iter().enumerate() {
        let (a, b) = (PEAR[k.saturating_sub(1)], PEAR[(k + 1).min(PEAR.len() - 1)]);
        let n = Vec2::new(b.1 - a.1, a.0 - b.0).normalize_or(Vec2::X);
        for i in 0..ROUND {
            let t = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            let (s, c) = t.sin_cos();
            at.push([c * r, y, s * r]);
            normal.push([c * n.x, n.y, s * n.x]);
        }
    }
    for k in 0..PEAR.len() as u32 - 1 {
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

/// One pod as drawn.
#[derive(Component)]
struct Pod(usize);

/// A rod from one point to another.
fn rod(a: Vec3, b: Vec3) -> Transform {
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            (b - a).normalize_or(Vec3::Y),
        ))
        .with_scale(Vec3::new(1.0, a.distance(b), 1.0))
}

fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let fruit = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.72, 0.22),
        emissive: LinearRgba::rgb(0.5, 0.28, 0.04),
        perceptual_roughness: 0.6,
        ..default()
    });
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.27, 0.17),
        emissive: LinearRgba::rgb(0.05, 0.035, 0.02),
        perceptual_roughness: 0.9,
        ..default()
    });
    let (body, stalk) = (meshes.add(pear()), meshes.add(Cylinder::new(0.07, 1.0)));
    for k in 0..PODS.len() {
        let pod = place(k, sim::V3::ZERO);
        let tip = LIMBS[HANGS_FROM[k]].nodes[LIMBS[HANGS_FROM[k]].nodes.len() - 1];
        let tip = Vec3::new(tip.x as f32, tip.top as f32, tip.z as f32) * 0.01;
        // Up from the pear, out to one side of the way a body jumps, and down
        // to the limb's end: nothing across the jump.
        let top = Vec3::Y * PEAR[PEAR.len() - 1].1;
        let flat = Vec3::new(pod.x - tip.x, 0.0, pod.z - tip.z).normalize_or(Vec3::X);
        let aside = Vec3::new(-flat.z, 0.0, flat.x);
        let knee = tip.lerp(pod, 0.5) + aside * 3.0 + Vec3::Y * 5.0 - pod;
        commands
            .spawn((
                Pod(k),
                Mesh3d(body.clone()),
                MeshMaterial3d(fruit.clone()),
                Transform::from_translation(pod),
                Visibility::Hidden,
                Name::new("a pod"),
            ))
            .with_children(|p| {
                for t in [rod(top, knee), rod(knee, tip - pod)] {
                    p.spawn((Mesh3d(stalk.clone()), MeshMaterial3d(wood.clone()), t));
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
    mut pods: Query<(&Pod, &mut Transform, &mut Visibility)>,
) {
    let w = &sim.cur;
    let there = w.valley.on && sim::underfall::is(w.arena) && !storey.bowl();
    for (pod, mut at, mut seen) in &mut pods {
        let k = pod.0;
        let ripe = there && w.pods[k] == 0;
        at.set_if_neq(Transform::from_translation(place(k, w.map_origin())));
        seen.set_if_neq(if ripe {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub struct PodPlugin;

impl Plugin for PodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang).add_systems(Update, show);
    }
}
