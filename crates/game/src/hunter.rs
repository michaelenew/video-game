//! **The dying hunter on the Underfall's wake ledge** (`sim::underfall::
//! orders`): the Reaver's model with her blades taken off, her coat dyed to
//! old buff leather with a stain on the side, half lying on the ground by a
//! small lantern, pointing the way. Drawn only: not a fighter, no seat
//! colour, nothing in the simulation. The pose is `view::hunter`'s, the
//! colours `look::hunter`'s.
//!
//! **Made only in the Underfall**, the first time the game is in it, and
//! hidden anywhere else.
//!
//! The ground's paint takes no point light, so the lantern's pool on the
//! ground is a drawn disc; its real light (one, casting no shadow) falls on
//! the figure.

use bevy::gltf::GltfMaterialName;
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::scene::SceneInstanceReady;
use view::skeleton::{JOINT_COUNT, JOINTS};

use crate::coat::TAIL_NAMES;
use crate::still::{self, Dye, SkinMaterial};

/// Where the lantern stands and where the recruit wakes, in the hunter's
/// frame (metres).
const LANTERN: Vec3 = Vec3::new(0.56, 0.0, -0.22);
const EYES_UP: f32 = 1.6;

#[derive(Resource, Default)]
pub struct Hunter {
    /// The thing everything hangs under, at the hunter's frame.
    root: Option<Entity>,
    /// The model's scene, at the pose's own place in that frame.
    body: Option<Entity>,
    joints: Option<[Entity; JOINT_COUNT]>,
    /// The coat's joints, and each one's offset under its parent as bound.
    tails: [Option<(Entity, Vec3)>; TAIL_NAMES.len()],
    pub looks: Vec<Handle<SkinMaterial>>,
    lantern_light: Option<Entity>,
}

impl Hunter {
    /// Whether the figure is there to be seen, where one is wanted.
    pub fn arrived(&self, w: &sim::World) -> bool {
        !wanted(w) || self.joints.is_some()
    }
}

#[derive(Component)]
pub struct Body;

/// `SHOT_NO_HUNTER=1` leaves the figure out, to measure what it costs.
fn wanted(w: &sim::World) -> bool {
    sim::underfall::is(w.arena) && crate::platform::env("SHOT_NO_HUNTER").is_none()
}

/// The hunter's frame in the picture: where the ground under the hips is,
/// and the turn that takes `+z` to the flat way to what is pointed at.
fn frame_of(w: &sim::World) -> (Vec3, Quat) {
    let v = |v: sim::V3| {
        Vec3::new(
            v.x.to_f32_for_render(),
            v.y.to_f32_for_render(),
            v.z.to_f32_for_render(),
        )
    };
    let at = v(sim::underfall::orders::hunter(w));
    let to = mark(w) - at;
    (at, Quat::from_rotation_y(to.x.atan2(to.z)))
}

/// What the arm points at, in the picture.
fn mark(w: &sim::World) -> Vec3 {
    let (x, y, z) = sim::underfall::orders::POINTS_AT;
    let o = w.map_origin();
    Vec3::new(
        x as f32 / 100.0 - o.x.to_f32_for_render(),
        y as f32 / 100.0 - o.y.to_f32_for_render(),
        z as f32 / 100.0 - o.z.to_f32_for_render(),
    )
}

/// The pose on this picture's frame.
fn lie(sim: &crate::Sim) -> view::hunter::Lie {
    let w = &sim.cur;
    let (at, turn) = frame_of(w);
    let back = turn.inverse();
    let aim = back * (mark(w) - at);
    // Where the first recruit wakes: the spur beside them.
    let (x, _, _) = sim::underfall::orders::HUNTER;
    let spawn = (sim::underfall::lip::SPAWN_X[0] * 100 - x) as f32 / 100.0;
    // Back toward their camera, which is behind them: the face is seen.
    let watch = back * Vec3::new(spawn, EYES_UP, -2.0);
    let frame = sim.prev.frame as f32 + sim.clock.alpha();
    view::hunter::lie(frame, aim.to_array(), watch.to_array())
}

/// Make the figure the first time the game is in the Underfall.
pub fn spawn(
    mut commands: Commands,
    server: Res<AssetServer>,
    sim: Res<crate::Sim>,
    mut hunter: ResMut<Hunter>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    storey: Res<crate::storey::Storey>,
) {
    if hunter.root.is_some() || !wanted(&sim.cur) || storey.bowl() {
        return;
    }
    let reaver = crate::models::model_of(sim::Class::ShadowReaver).expect("the Reaver has a model");
    let scene = server.load(GltfAssetLabel::Scene(0).from_asset(crate::models::MODELS[reaver].1));
    let root = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .id();
    let body = commands
        .spawn((
            Body,
            SceneRoot(scene),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    commands.entity(root).add_child(body);
    hunter.root = Some(root);
    hunter.body = Some(body);

    // **The lantern**: an iron foot and cap, four bars, a lit glass, and a
    // pool of its light on the ground.
    let lin = |c: [f32; 3]| Color::srgb(c[0], c[1], c[2]);
    let iron = plain.add(StandardMaterial {
        base_color: lin(look::hunter::LANTERN_IRON),
        perceptual_roughness: 0.6,
        metallic: 0.4,
        ..default()
    });
    let flame = plain.add(StandardMaterial {
        base_color: lin(look::hunter::FLAME),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let pool = plain.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    let lamp = commands
        .spawn((Transform::from_translation(LANTERN), Visibility::default()))
        .id();
    commands.entity(root).add_child(lamp);
    let part = |commands: &mut Commands,
                mesh: Handle<Mesh>,
                material: &Handle<StandardMaterial>,
                at: Vec3| {
        let e = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at),
                NotShadowCaster,
            ))
            .id();
        commands.entity(lamp).add_child(e);
    };
    let disc = meshes.add(Cylinder::new(0.085, 0.035));
    part(&mut commands, disc, &iron, Vec3::Y * 0.018);
    let glass = meshes.add(Cylinder::new(0.055, 0.15));
    part(&mut commands, glass, &flame, Vec3::Y * 0.11);
    let bar = meshes.add(Cuboid::new(0.012, 0.17, 0.012));
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_2 * k as f32 + 0.5;
        part(
            &mut commands,
            bar.clone(),
            &iron,
            Vec3::new(a.cos() * 0.066, 0.115, a.sin() * 0.066),
        );
    }
    let cap = meshes.add(Cone {
        radius: 0.095,
        height: 0.07,
    });
    part(&mut commands, cap, &iron, Vec3::Y * 0.23);
    let ring = meshes.add(Torus::new(0.028, 0.040));
    let handle = commands
        .spawn((
            Mesh3d(ring),
            MeshMaterial3d(iron.clone()),
            Transform::from_xyz(0.0, 0.29, 0.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            NotShadowCaster,
        ))
        .id();
    commands.entity(lamp).add_child(handle);
    let spill = commands
        .spawn((
            Mesh3d(meshes.add(pool_mesh(1.7))),
            MeshMaterial3d(pool),
            Transform::from_xyz(0.0, 0.015, -0.2),
            NotShadowCaster,
            NotShadowReceiver,
        ))
        .id();
    commands.entity(lamp).add_child(spill);
    let light = commands
        .spawn((
            PointLight {
                color: lin(look::hunter::LANTERN_LIGHT),
                intensity: 14_000.0,
                range: 4.0,
                radius: 0.05,
                shadows_enabled: false,
                ..default()
            },
            // Up and toward the figure from the flame, so it lights the face
            // and the flank and not only the ground.
            Transform::from_xyz(-0.04, 0.6, 0.02),
        ))
        .id();
    commands.entity(lamp).add_child(light);
    hunter.lantern_light = Some(light);
}

/// A round pool of light: a fan whose middle is the look's alpha and whose
/// rim is nothing.
fn pool_mesh(radius: f32) -> Mesh {
    const SIDES: u32 = 40;
    let [r, g, b, a] = look::hunter::POOL;
    let lin = Color::srgb(r, g, b).to_linear();
    let ring = |k: u32, part: f32| {
        let t = std::f32::consts::TAU * k as f32 / SIDES as f32;
        [t.cos() * radius * part, 0.0, t.sin() * radius * part]
    };
    let shade = |k: f32| [lin.red * a * k, lin.green * a * k, lin.blue * a * k, 1.0];
    let mut at = vec![[0.0, 0.0, 0.0]];
    let mut colour = vec![shade(1.0)];
    for (part, k) in [(0.4, 0.45), (1.0, 0.0)] {
        for i in 0..SIDES {
            at.push(ring(i, part));
            colour.push(shade(k));
        }
    }
    let mut index = Vec::new();
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        let (a, b, c, d) = (1 + i, 1 + j, 1 + SIDES + i, 1 + SIDES + j);
        index.extend([0, b, a, a, b, c, b, d, c]);
    }
    let up = vec![[0.0, 1.0, 0.0]; at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(index))
}

/// The model's own copy of a mesh: her blades cut away (every triangle held
/// wholly by a hand) and the stain written into the vertex alpha.
fn dressed(mesh: &Mesh, hands: [u16; 2]) -> Mesh {
    let mut mesh = mesh.clone();
    let (
        Some(VertexAttributeValues::Float32x3(at)),
        Some(VertexAttributeValues::Uint16x4(joint)),
        Some(VertexAttributeValues::Float32x4(weight)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT),
    )
    else {
        return mesh;
    };
    let held: Vec<bool> = joint
        .iter()
        .zip(weight)
        .map(|(j, w)| {
            (0..4)
                .filter(|&k| hands.contains(&j[k]))
                .map(|k| w[k])
                .sum::<f32>()
                > 0.99
        })
        .collect();
    // The stain: the left side of the jerkin as bound, below the ribs,
    // ragged at its edge.
    let colour: Vec<[f32; 4]> = at
        .iter()
        .map(|p| {
            let p = Vec3::from_array(*p);
            let ragged = (p.y * 97.0).sin() * (p.z * 83.0).sin() * 0.22;
            let d = ((p - Vec3::new(0.12, 1.16, 0.07)) / Vec3::new(0.08, 0.12, 0.11)).length();
            let stained = ((1.0 + ragged - d) * 4.0).clamp(0.0, 1.0);
            [1.0, 1.0, 1.0, 1.0 - stained]
        })
        .zip(joint.iter().zip(weight))
        .map(|([r, g, b, a], (j, w))| {
            let _ = (r, g, b);
            let most = (0..4).max_by(|&x, &y| w[x].total_cmp(&w[y])).unwrap_or(0);
            (j[most] as usize, a)
        })
        .zip(at)
        .map(|((j, a), p)| {
            let legs = JOINTS.get(j).is_some_and(|j| {
                use view::Joint::*;
                matches!(
                    j,
                    ThighL | ThighR | ShinL | ShinR | FootL | FootR | ToeL | ToeR
                )
            });
            let head = j == view::Joint::Head.index();
            // As bound: the mask is the front of the head under the eyes.
            let part = if legs {
                look::hunter::LEGS
            } else if head && p[1] < 1.722 && p[2] > 0.035 {
                look::hunter::BEARD
            } else if head {
                look::hunter::HOOD
            } else {
                [1.0; 3]
            };
            [part[0], part[1], part[2], a]
        })
        .collect();
    let kept: Option<Vec<u32>> = mesh.indices().map(|all| {
        let all: Vec<usize> = all.iter().collect();
        all.chunks_exact(3)
            .filter(|t| !t.iter().all(|&v| held[v]))
            .flat_map(|t| t.iter().map(|&v| v as u32))
            .collect()
    });
    if let Some(kept) = kept {
        mesh.insert_indices(Indices::U32(kept));
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colour);
    mesh
}

/// Once the model is in the world: its joints by name, and its own meshes
/// and materials.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy observer
pub fn ready(
    trigger: Trigger<SceneInstanceReady>,
    bodies: Query<(), With<Body>>,
    children: Query<&Children>,
    names: Query<&Name>,
    binds: Query<&Transform>,
    pieces: Query<(
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        Option<&GltfMaterialName>,
    )>,
    standard: Res<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
    mut squeeze: ResMut<crate::squeeze::Squeeze>,
    mut hunter: ResMut<Hunter>,
    mut commands: Commands,
) {
    let root = trigger.target();
    if !bodies.contains(root) {
        return;
    }
    let mut joints = [Entity::PLACEHOLDER; JOINT_COUNT];
    for entity in children.iter_descendants(root) {
        if let Ok(name) = names.get(entity) {
            let name = name.as_str();
            if let Some(j) = JOINTS.iter().position(|j| j.name() == name) {
                joints[j] = entity;
            }
            if let (Some(t), Ok(bind)) = (
                TAIL_NAMES.iter().position(|t| *t == name),
                binds.get(entity),
            ) {
                hunter.tails[t] = Some((entity, bind.translation));
            }
        }
        let Ok((mesh, look, material)) = pieces.get(entity) else {
            continue;
        };
        let Some(base) = standard.get(&look.0) else {
            continue;
        };
        let mut base = base.clone();
        squeeze.take(&base);
        base.reflectance = 0.12;
        // No blades, so nothing of theirs glows or is steel.
        base.emissive = LinearRgba::BLACK;
        base.metallic = 0.0;
        let name = material.map_or("", |m| m.0.as_str());
        let linear = |c: [f32; 3], w: f32| {
            let c = Color::srgb(c[0], c[1], c[2]).to_linear();
            Vec4::new(c.red, c.green, c.blue, w)
        };
        let mut skin = still::skin(base);
        let dyed = match name {
            "costume" => Some((look::hunter::BUFF_LIGHT, look::hunter::BUFF_DARK)),
            "team" => Some((look::hunter::SASH_LIGHT, look::hunter::SASH_DARK)),
            _ => None,
        };
        if let Some((light, dark)) = dyed {
            skin.extension.dye = Dye {
                light: linear(light, 1.0),
                dark: linear(dark, look::hunter::DYE_FULL),
                stain: linear(look::hunter::STAIN, 1.0),
                leather: linear(look::hunter::LEATHER, 1.0),
            };
        }
        let skin = skins.add(skin);
        hunter.looks.push(skin.clone());
        let mut e = commands.entity(entity);
        e.remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(skin));
        // The hands are the skin's ninth and thirteenth joints, as
        // `view::skeleton::JOINTS` orders them.
        let hands = [
            view::Joint::HandL.index() as u16,
            view::Joint::HandR.index() as u16,
        ];
        if let Some(m) = meshes.get(&mesh.0) {
            let mine = dressed(m, hands);
            e.insert(Mesh3d(meshes.add(mine)));
        }
    }
    if joints.iter().all(|e| *e != Entity::PLACEHOLDER) {
        hunter.joints = Some(joints);
        if crate::platform::flag("--profile") {
            eprintln!("the hunter is ready");
        }
    }
}

/// `SHOT_HUNTER=degrees,metres,height` puts the camera that far from the
/// figure, the angle round from the way they point toward the recruit's side,
/// looking at `height` over the ground: a picture hook, as `SHOT_PORTRAIT`
/// is for a fighter.
pub fn shot(
    sim: Res<crate::Sim>,
    hunter: Res<Hunter>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let Some(spec) = crate::platform::env("SHOT_HUNTER") else {
        return;
    };
    let v: Vec<f32> = spec.split(',').filter_map(|v| v.parse().ok()).collect();
    let (&[deg, far, height], Some(_)) = (v.as_slice(), hunter.root) else {
        return;
    };
    let (at, turn) = frame_of(&sim.cur);
    let look = at + turn * Vec3::new(0.05, height, 0.1);
    let way = turn * Quat::from_rotation_y(deg.to_radians()) * Vec3::new(0.0, 0.28, 1.0);
    for mut tf in &mut cameras {
        // The still world's shadow camera is orthographic and elsewhere.
        if tf.translation.distance(at) < 60.0 {
            *tf =
                Transform::from_translation(look + way.normalize() * far).looking_at(look, Vec3::Y);
        }
    }
}

/// Put them on the ledge and pose them.
pub fn pose(
    sim: Res<crate::Sim>,
    hunter: Res<Hunter>,
    mut seen: Query<&mut Visibility>,
    mut places: Query<&mut Transform, Without<crate::Fighter>>,
    storey: Res<crate::storey::Storey>,
) {
    let Some(root) = hunter.root else {
        return;
    };
    let here = wanted(&sim.cur) && !storey.bowl() && hunter.joints.is_some();
    if let Ok(mut v) = seen.get_mut(root) {
        v.set_if_neq(if here {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let (Some(body), true) = (hunter.body, here) else {
        return;
    };
    let (at, turn) = frame_of(&sim.cur);
    if let Ok(mut tf) = places.get_mut(root) {
        tf.translation = at;
        tf.rotation = turn;
    }
    let lie = lie(&sim);
    let [x, y, z, w] = lie.turn.0;
    let laid = Quat::from_xyzw(x, y, z, w);
    if let Ok(mut tf) = places.get_mut(body) {
        tf.translation = Vec3::from_array(lie.at);
        tf.rotation = laid;
    }
    let skin = lie.skin();
    crate::models::pose(hunter.joints, Some(&skin), &mut places);
    // The coat lies out behind them along the ground: each panel's upper
    // half turned that way, its lower half straight on from it.
    let back = laid.inverse();
    for k in 0..TAIL_NAMES.len() / 2 {
        let (Some((upper, _)), Some((lower, down))) =
            (hunter.tails[2 * k], hunter.tails[2 * k + 1])
        else {
            continue;
        };
        let fan = [0.55, 0.2, -0.1, -0.35][k];
        let way = back * Vec3::new(fan, -0.2, -1.0).normalize();
        if let Ok(mut tf) = places.get_mut(upper) {
            tf.rotation = Quat::from_rotation_arc(down.normalize_or(Vec3::NEG_Y), way);
        }
        if let Ok(mut tf) = places.get_mut(lower) {
            tf.rotation = Quat::IDENTITY;
        }
    }
}
