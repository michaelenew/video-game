//! **The relief party's camp** at the top of the Underfall's climb
//! (`sim::underfall::camp`): the captain and five hunters standing by a small
//! fire, in the classes' own bodies, each holding what tells the class apart,
//! each turning to whoever comes near. **Pictures**: no seat, nothing in the
//! world, nothing to hit. Where they stand and what they say are the
//! simulation's table; the colours are `look::party`'s.
//!
//! Made as soon as the recruit's game is in the Underfall, so the models are
//! there before the climb ends. At Harrowgate the captain teaches in the
//! yard, and the same five stand round the camp (`sim::harrow::camp::HUNTERS`):
//! the Recruit with the plate hands it to one of them, and that is the class
//! (`sim::advance`). **One set of people, two tables**: the summit's pictures
//! from `underfall::camp::HUNTERS`, the camp's from `harrow::camp::HUNTERS`;
//! the captain only at the summit's mark (in the yard, at his board).
pub(crate) mod captain;
pub(crate) mod guidance;
pub(crate) mod show;

use bevy::gltf::GltfMaterialName;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::scene::SceneInstanceReady;
use sim::class::Class;
use sim::underfall::camp;
use view::skeleton::{JOINT_COUNT, JOINTS, Joint, Skin, skeleton_for, solve};
use view::{Clip, Pose};

use crate::still::{self, Dye, SkinMaterial};

/// The captain and the five.
const PEOPLE: usize = 6;
/// The captain's body is the Champion's, in a coat of his own.
const CAPTAIN_BODY: Class = Class::Champion;
/// Within this, metres, a person's head comes round to the player.
const NOTICE: f32 = 9.0;
/// How far a head turns before the body has to, degrees.
const NECK: f32 = 55.0;

fn class_of(i: usize) -> Class {
    if i == 0 {
        CAPTAIN_BODY
    } else {
        sim::harrow::camp::HUNTERS[i - 1].class
    }
}

/// Where hunter `i` (1 to 5) stands at Harrowgate's camp, in the world's own
/// coordinates, on the ground there.
fn camp_spot(w: &sim::World, i: usize) -> Vec3 {
    let (x, z) = sim::harrow::camp::HUNTERS[i - 1].body;
    let mut p = sim::V3::new(sim::arena::cm(x), sim::Fx::from_int(12), sim::arena::cm(z))
        .sub(w.map_origin());
    p.y = w.terrain().ground_under(p);
    crate::fx3(p)
}

/// Where person `i` stands, map centimetres: the captain at his mark, a
/// hunter at their body, which is beside the mark you hear them from.
fn spot_of(i: usize) -> (i32, i32) {
    if i == 0 {
        camp::CAPTAIN.at
    } else {
        camp::HUNTERS[i - 1].body
    }
}

/// Which way person `i` faces, degrees from `+x` toward `+z`: at the summit
/// their mark's, at the camp the camp mark's (toward its fire).
fn facing_deg(i: usize, field: bool) -> i32 {
    if i == 0 {
        camp::CAPTAIN.facing
    } else if field {
        sim::harrow::camp::HUNTERS[i - 1].mark.facing
    } else {
        camp::HUNTERS[i - 1].mark.facing
    }
}

/// What one of them holds, by what it follows.
#[derive(Clone, Copy, Debug)]
enum Held {
    Sword,
    Orbit(u8),
    Blood,
    Bandage(u8),
    Book,
    Light,
    Dark,
    Roll,
    /// The Champion's practice post, standing in the world where she drills.
    Post,
    /// The Reaver's shadow, standing off her right hand.
    Shadow,
    /// The Blood mage's pool, welling at her feet.
    Pool,
    /// One piece of a veteran's show (`show`), by its number; nothing (no
    /// size) when it is not going on.
    Fx(u8),
    /// A veteran's cloak, hung from the shoulders, and the scarf at the neck.
    Cloak,
    Scarf,
}

#[derive(Component)]
pub struct Prop {
    who: usize,
    held: Held,
}

#[derive(Component)]
pub struct Person(usize);

#[derive(Component)]
pub struct Flicker(f32);

#[derive(Resource, Default)]
pub struct Camp {
    /// The fire, and each person's root and model, once made.
    fire: Option<Entity>,
    plate: Option<Entity>,
    guides: [Option<Entity>; 2],
    way: [Option<Entity>; guidance::SLOTS],
    roots: [Option<Entity>; PEOPLE],
    joints: [Option<[Entity; JOINT_COUNT]>; PEOPLE],
    /// The ground under each and under the fire, map metres, once asked.
    ground: Option<[f32; PEOPLE + 1]>,
    /// How far each body has turned from its mark's facing, radians, eased.
    turned: [f32; PEOPLE],
    /// The frame the captain's last answer to a newcomer began on, and whether
    /// this approach has had it: once per approach (`captain`), a picture and
    /// not the simulation's.
    pointed: Option<f32>,
    answered: bool,
    /// Each veteran's show (`show`): the frame and the way it began on, and
    /// whether this approach has had it.
    shows: [Shown; PEOPLE],
}

#[derive(Clone, Copy, Default)]
struct Shown {
    began: Option<(f32, f32)>,
    done: bool,
}

fn flat(v: (i32, i32)) -> Vec2 {
    Vec2::new(v.0 as f32 / 100.0, v.1 as f32 / 100.0)
}

/// The yaw that takes `+z` to the flat way `d`.
fn yaw_of(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}

/// A mark's facing (degrees from `+x` toward `+z`) as that yaw.
fn facing_of(degrees: i32) -> f32 {
    let (z, x) = (degrees as f32).to_radians().sin_cos();
    yaw_of(Vec2::new(x, z))
}

fn wrap(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

/// How far a head and then a body turn for somebody `off` radians from where
/// the body faces: the head first, the body for what is past it.
fn turn_of(off: f32) -> (f32, f32) {
    let neck = NECK.to_radians();
    let head = off.clamp(-neck, neck);
    (head, off - head)
}

/// The pose of person `i` on `frame`, the head turned `head` radians.
fn pose(i: usize, frame: f32, head: f32) -> Pose {
    // Each on its own beat, so they do not breathe as one.
    let t = frame as u32 + 37 * i as u32;
    let mut p = Clip::Idle.at(t);
    let beat = |period: f32| (std::f32::consts::TAU * (frame + 37.0 * i as f32) / period).sin();
    p = match i {
        // The captain, a roll under one arm.
        0 => p.shoulder_l(18.0, 10.0, 0.0).elbow_l(75.0),
        // Sword drill at the post: guard, then a cut across, again and again.
        1 => {
            let u = drill(frame);
            p.spine(9.0 - 4.0 * u, 0.0, -14.0 * u)
                .shoulder_r(30.0 + 62.0 * u, 6.0 + 10.0 * u, 0.0)
                .elbow_r(55.0 - 38.0 * u)
                .shoulder_l(34.0 + 40.0 * u, -8.0, 0.0)
                .elbow_l(62.0 - 20.0 * u)
        }
        // Her right hand out toward her shadow, the other on her hip.
        2 => {
            let s = beat(200.0);
            p.shoulder_r(58.0 + 6.0 * s, 34.0, 0.0)
                .elbow_r(24.0 + 10.0 * s)
                .shoulder_l(8.0, 10.0, 0.0)
                .elbow_l(96.0)
        }
        // Both hands out, palm up, stone, fire and air turning over them.
        3 => p
            .shoulder_r(38.0, 18.0, 0.0)
            .forearm_r(62.0, -60.0)
            .shoulder_l(20.0, 14.0, 0.0)
            .elbow_l(40.0),
        // Rebandaging her own arm.
        4 => {
            let s = beat(90.0);
            p.shoulder_l(24.0, 4.0, 0.0)
                .elbow_l(88.0)
                .shoulder_r(32.0 + 8.0 * s, -14.0, 0.0)
                .elbow_r(84.0 + 12.0 * beat(45.0))
        }
        // Reading, and both forces waiting beside her.
        _ => p.shoulders(26.0, 4.0, 0.0).elbow_l(92.0).elbow_r(92.0),
    };
    let deg = head.to_degrees();
    let nod = if i == 5 && head == 0.0 { 20.0 } else { 0.0 };
    p.head(nod, 0.0, deg * 0.65).neck(0.0, 0.0, deg * 0.35)
}

/// How far into a cut the Champion's drill is, `0..=1`: a guard held, then a cut.
fn drill(frame: f32) -> f32 {
    let t = (frame / 150.0).fract();
    let s = ((t - 0.55) * 4.0).clamp(0.0, 1.0);
    let back = ((1.0 - t) * 5.0).clamp(0.0, 1.0);
    s * back
}

fn lin(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

fn solid(
    materials: &mut Assets<StandardMaterial>,
    c: [f32; 3],
    metal: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: lin(c),
        perceptual_roughness: if metal > 0.0 { 0.35 } else { 0.85 },
        metallic: metal,
        ..default()
    })
}

/// A thing that gives its own light, `gain` bright.
fn glow(
    materials: &mut Assets<StandardMaterial>,
    c: [f32; 3],
    gain: f32,
) -> Handle<StandardMaterial> {
    let l = lin(c).to_linear();
    materials.add(StandardMaterial {
        base_color: Color::linear_rgb(l.red * gain, l.green * gain, l.blue * gain),
        unlit: true,
        ..default()
    })
}

/// Make the camp the first time the recruit's game is in the Underfall.
pub fn spawn(
    mut commands: Commands,
    server: Res<AssetServer>,
    sim: Res<crate::Sim>,
    mut here: ResMut<Camp>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if here.fire.is_some() || !wanted(&sim) {
        return;
    }
    use look::party as c;
    let fire = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .id();
    here.fire = Some(fire);
    (here.guides, here.way) = guidance::spawn(&mut commands, &mut meshes, &mut materials);
    // One loose scute with a warm broken edge. It belongs to the kill,
    // independently of the fire and the model's asynchronously loaded skin.
    let scute = meshes.add(Sphere::new(0.60).mesh().ico(1).unwrap());
    let plate = commands
        .spawn((
            Mesh3d(scute.clone()),
            MeshMaterial3d(solid(&mut materials, [0.38, 0.20, 0.41], 0.28)),
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    here.plate = Some(plate);
    let edge = glow(&mut materials, [0.99, 0.75, 0.32], 1.35);
    for i in [-1.0, 0.0, 1.0] {
        let chip = commands
            .spawn((
                Mesh3d(scute.clone()),
                MeshMaterial3d(edge.clone()),
                Transform::from_xyz(0.30, 0.30, i * 0.28).with_scale(Vec3::new(0.61, 0.55, 0.24)),
            ))
            .id();
        commands.entity(plate).add_child(chip);
    }
    let log = meshes.add(Cylinder::new(0.09, 0.95));
    let bark = solid(&mut materials, c::LOG, 0.0);
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + std::f32::consts::FRAC_PI_2 * k as f32;
        let e = commands
            .spawn((
                Mesh3d(log.clone()),
                MeshMaterial3d(bark.clone()),
                Transform::from_xyz(0.30 * a.cos(), 0.12, 0.30 * a.sin())
                    .with_rotation(Quat::from_rotation_y(-a) * Quat::from_rotation_z(1.35)),
            ))
            .id();
        commands.entity(fire).add_child(e);
    }
    let tongue = meshes.add(Cone {
        radius: 0.5,
        height: 1.0,
    });
    for (at, size, colour, gain, beat) in [
        (
            Vec3::ZERO,
            Vec3::new(0.46, 0.80, 0.46),
            c::FIRE_OUTER,
            1.6,
            0.0,
        ),
        (
            Vec3::new(0.16, 0.0, 0.08),
            Vec3::new(0.24, 0.52, 0.24),
            c::FIRE_OUTER,
            1.6,
            2.1,
        ),
        (
            Vec3::new(-0.10, 0.0, -0.06),
            Vec3::new(0.24, 0.48, 0.24),
            c::FIRE_INNER,
            2.2,
            4.2,
        ),
    ] {
        let e = commands
            .spawn((
                Mesh3d(tongue.clone()),
                MeshMaterial3d(glow(&mut materials, colour, gain)),
                Transform::from_translation(at + Vec3::Y * (size.y * 0.5 + 0.08)).with_scale(size),
                NotShadowCaster,
                Flicker(beat),
            ))
            .id();
        commands.entity(fire).add_child(e);
    }
    let light = commands
        .spawn((
            PointLight {
                color: lin(c::FIRE_OUTER),
                intensity: 60_000.0,
                range: 7.0,
                radius: 0.2,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, 0.9, 0.0),
        ))
        .id();
    commands.entity(fire).add_child(light);

    // The shapes the props are made of.
    let ball = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
    let rough = meshes.add(Sphere::new(0.5).mesh().ico(0).unwrap());
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let rod = meshes.add(Cylinder::new(0.5, 1.0));
    let ring = meshes.add(Torus::new(0.30, 0.50));
    let steel = solid(&mut materials, c::STEEL, 0.6);
    let brass = solid(&mut materials, c::BRASS, 0.6);
    let grip = solid(&mut materials, c::GRIP, 0.0);
    let leather = solid(&mut materials, c::LEATHER, 0.0);
    let page = solid(&mut materials, c::PAGE, 0.0);
    let linen = solid(&mut materials, c::BANDAGE, 0.0);
    let stone = solid(&mut materials, c::STONE, 0.0);
    let flame = glow(&mut materials, c::FLAME, 2.0);
    let air = glow(&mut materials, c::AIR, 1.4);
    let blood = glow(&mut materials, c::BLOOD, 1.0);
    let light_orb = glow(&mut materials, c::LIGHT, 1.8);
    let dark_orb = glow(&mut materials, c::DARK, 1.0);
    let shade = glow(&mut materials, c::DARK, 0.22);

    #[allow(clippy::needless_range_loop)] // `i` names the person: class, mark, model and prop
    for i in 0..PEOPLE {
        let root = commands
            .spawn((Transform::default(), Visibility::Hidden))
            .id();
        here.roots[i] = Some(root);
        let model = crate::models::model_of(class_of(i)).expect("every mover has a model");
        let scene =
            server.load(GltfAssetLabel::Scene(0).from_asset(crate::models::MODELS[model].1));
        let body = commands
            .spawn((
                Person(i),
                SceneRoot(scene),
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        commands.entity(root).add_child(body);
        // A prop's root follows what it is held by; its parts are in its own
        // room.
        type Part<'a> = (&'a Handle<Mesh>, &'a Handle<StandardMaterial>, Vec3, Vec3);
        let prop = |commands: &mut Commands, held: Held, parts: &[Part]| {
            let e = commands
                .spawn((
                    Prop { who: i, held },
                    Transform::default(),
                    Visibility::default(),
                ))
                .id();
            commands.entity(root).add_child(e);
            for &(mesh, material, at, size) in parts {
                let part = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(at).with_scale(size),
                    ))
                    .id();
                commands.entity(e).add_child(part);
            }
        };
        match i {
            0 => prop(
                &mut commands,
                Held::Roll,
                &[(&rod, &page, Vec3::ZERO, Vec3::new(0.09, 0.46, 0.09))],
            ),
            1 => {
                // Along its own +y, the grip at the hand.
                prop(
                    &mut commands,
                    Held::Sword,
                    &[
                        (&cube, &steel, Vec3::Y * 0.66, Vec3::new(0.085, 1.06, 0.022)),
                        (&cube, &brass, Vec3::Y * 0.11, Vec3::new(0.30, 0.05, 0.055)),
                        (&rod, &grip, Vec3::Y * -0.02, Vec3::new(0.045, 0.24, 0.045)),
                        (&ball, &brass, Vec3::Y * -0.16, Vec3::splat(0.08)),
                    ],
                );
                prop(
                    &mut commands,
                    Held::Post,
                    &[
                        (&rod, &bark, Vec3::Y * 0.85, Vec3::new(0.20, 1.70, 0.20)),
                        (&rod, &leather, Vec3::Y * 1.25, Vec3::new(0.30, 0.55, 0.30)),
                        (&cube, &bark, Vec3::Y * 1.45, Vec3::new(0.80, 0.10, 0.10)),
                    ],
                );
            }
            2 => prop(
                &mut commands,
                Held::Shadow,
                &[
                    (&ball, &shade, Vec3::Y * 0.92, Vec3::new(0.62, 1.66, 0.36)),
                    (&ball, &shade, Vec3::Y * 1.82, Vec3::splat(0.34)),
                ],
            ),
            3 => {
                prop(
                    &mut commands,
                    Held::Orbit(0),
                    &[(&rough, &stone, Vec3::ZERO, Vec3::splat(0.42))],
                );
                prop(
                    &mut commands,
                    Held::Orbit(1),
                    &[
                        (&ball, &flame, Vec3::ZERO, Vec3::splat(0.28)),
                        (&ball, &flame, Vec3::Y * 0.16, Vec3::new(0.15, 0.34, 0.15)),
                    ],
                );
                prop(
                    &mut commands,
                    Held::Orbit(2),
                    &[(&ring, &air, Vec3::ZERO, Vec3::splat(0.42))],
                );
            }
            4 => {
                prop(
                    &mut commands,
                    Held::Blood,
                    &[(&ball, &blood, Vec3::ZERO, Vec3::splat(0.22))],
                );
                prop(
                    &mut commands,
                    Held::Pool,
                    &[
                        (&rod, &blood, Vec3::ZERO, Vec3::new(1.1, 0.02, 1.0)),
                        (
                            &rod,
                            &blood,
                            Vec3::new(0.5, 0.01, 0.3),
                            Vec3::new(0.4, 0.02, 0.36),
                        ),
                    ],
                );
                for k in 0..3 {
                    prop(
                        &mut commands,
                        Held::Bandage(k),
                        &[(&rod, &linen, Vec3::ZERO, Vec3::new(0.125, 0.055, 0.125))],
                    );
                }
            }
            _ => {
                prop(
                    &mut commands,
                    Held::Book,
                    &[
                        (&cube, &leather, Vec3::ZERO, Vec3::new(0.42, 0.03, 0.28)),
                        (&cube, &page, Vec3::Y * 0.025, Vec3::new(0.38, 0.025, 0.25)),
                    ],
                );
                prop(
                    &mut commands,
                    Held::Light,
                    &[(&ball, &light_orb, Vec3::ZERO, Vec3::splat(0.30))],
                );
                prop(
                    &mut commands,
                    Held::Dark,
                    &[(&ball, &dark_orb, Vec3::ZERO, Vec3::splat(0.30))],
                );
            }
        }
        // What the veteran's show is made of: the pooled shapes, in the
        // materials the props above are in.
        let pieces: &[(&Handle<Mesh>, &Handle<StandardMaterial>)] = match i {
            1 => &[
                (&ring, &flame),
                (&ring, &flame),
                (&cube, &stone),
                (&cube, &stone),
                (&cube, &stone),
                (&cube, &stone),
            ],
            2 => &[(&ball, &shade); 4],
            3 => &[
                (&rod, &stone),
                (&rod, &stone),
                (&rod, &stone),
                (&rough, &stone),
                (&rough, &stone),
            ],
            4 => &[
                (&tongue, &blood),
                (&tongue, &blood),
                (&tongue, &blood),
                (&rod, &blood),
            ],
            5 => &[
                (&ball, &light_orb),
                (&ball, &dark_orb),
                (&ball, &light_orb),
                (&ball, &dark_orb),
                (&ball, &light_orb),
                (&ball, &dark_orb),
            ],
            _ => &[],
        };
        debug_assert!(pieces.len() <= show::PIECES);
        for (k, &(mesh, material)) in pieces.iter().enumerate() {
            prop(
                &mut commands,
                Held::Fx(k as u8),
                &[(mesh, material, Vec3::ZERO, Vec3::ONE)],
            );
        }
        // A veteran's cloak and scarf, in the earth of the camp and a share
        // of the class's colour: the people who stand here have worn this
        // for years, and the Recruit who takes the class has not.
        if i > 0 {
            let earth = [0.30, 0.25, 0.17];
            let own = look::class::colour(class_of(i));
            let mix = |k: f32| {
                std::array::from_fn::<f32, 3, _>(|n| earth[n] * (1.0 - k) + own[n] * 0.62 * k)
            };
            let cloth = solid(&mut materials, mix(0.32), 0.0);
            let wrap = solid(&mut materials, mix(0.7), 0.0);
            let e = commands
                .spawn((
                    Prop {
                        who: i,
                        held: Held::Cloak,
                    },
                    Transform::default(),
                    Visibility::default(),
                ))
                .id();
            commands.entity(root).add_child(e);
            // A cape: a cone flattened against the back, narrow at the
            // shoulders and flaring to the knee.
            let part = commands
                .spawn((
                    Mesh3d(tongue.clone()),
                    MeshMaterial3d(cloth.clone()),
                    Transform::from_translation(Vec3::new(0.0, -0.46, 0.0))
                        .with_scale(Vec3::new(0.95, 1.0, 0.12)),
                ))
                .id();
            commands.entity(e).add_child(part);
            let e = commands
                .spawn((
                    Prop {
                        who: i,
                        held: Held::Scarf,
                    },
                    Transform::default(),
                    Visibility::default(),
                ))
                .id();
            commands.entity(root).add_child(e);
            let part = commands
                .spawn((
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(wrap),
                    Transform::from_translation(Vec3::Y * -0.04).with_scale(Vec3::splat(0.36)),
                ))
                .id();
            commands.entity(e).add_child(part);
        }
    }
}

/// Once a model is in the world: its joints by name, and its materials, the
/// team piece in the class's colour and the captain's cloth in his coat's.
#[allow(clippy::too_many_arguments)] // a Bevy observer: its arguments are what it reads
pub fn ready(
    trigger: Trigger<SceneInstanceReady>,
    people: Query<&Person>,
    children: Query<&Children>,
    names: Query<&Name>,
    looks: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
    standard: Res<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
    mut squeeze: ResMut<crate::squeeze::Squeeze>,
    mut here: ResMut<Camp>,
    mut commands: Commands,
) {
    let root = trigger.target();
    let Ok(&Person(i)) = people.get(root) else {
        return;
    };
    let mut joints = [Entity::PLACEHOLDER; JOINT_COUNT];
    for entity in children.iter_descendants(root) {
        if let Ok(name) = names.get(entity)
            && let Some(j) = JOINTS.iter().position(|j| j.name() == name.as_str())
        {
            joints[j] = entity;
        }
        let Ok((look, material)) = looks.get(entity) else {
            continue;
        };
        let Some(base) = standard.get(&look.0) else {
            continue;
        };
        let mut base = base.clone();
        squeeze.take(&base);
        base.reflectance = 0.12;
        let name = material.map_or("", |m| m.0.as_str());
        // The five are veterans: the class's colour worn down to what years
        // of camp make of it, and the cloth a shade dulled. The Recruit who
        // takes the class is in the bright standard one.
        if i > 0 && name == "team" {
            let c = look::class::colour(class_of(i));
            let worn = [0.42, 0.38, 0.32];
            base.base_color = lin(std::array::from_fn(|n| (c[n] * 0.5 + worn[n] * 0.5) * 0.8));
        } else if i > 0 && name == "costume" {
            base.base_color = Color::srgb(0.74, 0.70, 0.64);
        }
        let mut skin = still::skin(base);
        let dyed = match name {
            "costume" if i == 0 => Some((look::party::COAT_LIGHT, look::party::COAT_DARK)),
            "team" if i == 0 => Some((look::party::SASH_LIGHT, look::party::SASH_DARK)),
            _ => None,
        };
        if let Some((light, dark)) = dyed {
            let linear = |c: [f32; 3], w: f32| {
                let c = lin(c).to_linear();
                Vec4::new(c.red, c.green, c.blue, w)
            };
            skin.extension.dye = Dye {
                light: linear(light, 1.0),
                dark: linear(dark, look::party::DYE_FULL),
                stain: linear(dark, 1.0),
                leather: linear(look::party::LEATHER, 1.0),
            };
        }
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(skins.add(skin)));
    }
    if joints.iter().all(|e| *e != Entity::PLACEHOLDER) {
        here.joints[i] = Some(joints);
    }
}

/// The five at the summit also supply the one who witnesses this kill.
fn wanted(sim: &crate::Sim) -> bool {
    (sim.camp.is_some() && sim::underfall::is(sim.cur.arena)) || sim.cur.harrow_hunt_laid()
}

/// The ground under each mark and under the fire, map metres.
fn grounds(w: &sim::World) -> [f32; PEOPLE + 1] {
    let o = w.map_origin();
    std::array::from_fn(|i| {
        let mark = if i < PEOPLE { spot_of(i) } else { camp::FIRE };
        let mut p = camp::at(mark).sub(o);
        p.y = p.y.add(sim::Fx::from_int(5));
        w.terrain().ground_under(p).add(o.y).to_f32_for_render()
    })
}

/// Stand them on their marks, pose them, turn them to whoever is near, and
/// keep what they hold in their hands.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system
pub fn update(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    time: Res<Time>,
    mut here: ResMut<Camp>,
    mut seen: Query<&mut Visibility>,
    mut places: Query<&mut Transform, (Without<crate::Fighter>, Without<Prop>, Without<Flicker>)>,
    mut props: Query<(&Prop, &mut Transform), Without<Flicker>>,
    mut flames: Query<(&Flicker, &mut Transform), Without<Prop>>,
) {
    let Some(fire) = here.fire else {
        return;
    };
    let field = sim.cur.harrow_hunt_laid() && sim.cur.standing_course().is_none();
    let shown = field || (sim.camp.is_some() && sim::underfall::is(sim.cur.arena) && storey.bowl());
    let me = sim.local_player();
    let signals = guidance::signals(&sim.cur, me);
    let way = guidance::way(&sim.cur, me);
    for (id, signal) in here
        .guides
        .into_iter()
        .zip(signals)
        .chain(here.way.into_iter().zip(way))
    {
        let Some(id) = id else {
            continue;
        };
        if let Ok(mut v) = seen.get_mut(id) {
            v.set_if_neq(if signal.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        if let Some(tf) = signal
            && let Ok(mut place) = places.get_mut(id)
        {
            *place = tf;
        }
    }
    if let Some(id) = here.plate {
        let loose = sim.cur.harrow_plate();
        if let Ok(mut v) = seen.get_mut(id) {
            v.set_if_neq(if loose.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        if let Some(at) = loose
            && let Ok(mut tf) = places.get_mut(id)
        {
            tf.translation = crate::fx3(at) + Vec3::Y * 0.24;
            tf.rotation = Quat::from_rotation_z(0.25);
            tf.scale = Vec3::new(1.0, 0.32, 0.76);
        }
    }
    let want = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if let Ok(mut v) = seen.get_mut(fire) {
        v.set_if_neq(if field { Visibility::Hidden } else { want });
    }
    for i in 0..PEOPLE {
        // Nobody stands about as a mannequin's bind pose.
        if let Some(root) = here.roots[i]
            && let Ok(mut v) = seen.get_mut(root)
        {
            v.set_if_neq(if here.joints[i].is_some() {
                want
            } else {
                Visibility::Hidden
            });
        }
    }
    if !shown {
        return;
    }
    let ground = if field {
        [0.; PEOPLE + 1]
    } else {
        *here.ground.get_or_insert_with(|| grounds(&sim.cur))
    };
    let o = sim.cur.map_origin();
    let origin = Vec3::new(
        o.x.to_f32_for_render(),
        o.y.to_f32_for_render(),
        o.z.to_f32_for_render(),
    );
    let stood = |mark: (i32, i32), y: f32| {
        let m = flat(mark);
        Vec3::new(m.x, y, m.y) - origin
    };
    if let Ok(mut tf) = places.get_mut(fire) {
        tf.translation = stood(camp::FIRE, ground[PEOPLE]);
    }
    let frame = sim.prev.frame as f32 + sim.clock.alpha();
    for (flicker, mut tf) in &mut flames {
        let t = frame * 0.21 + flicker.0;
        let grow = 1.0 + 0.16 * t.sin() + 0.09 * (t * 2.7).sin();
        let tall = tf.scale.x * 1.9 * grow;
        tf.scale.y = tall;
        tf.translation.y = tall * 0.5 + 0.08;
    }
    let player = sim.cur.players[sim.local_player()].pos;
    let player = Vec3::new(
        player.x.to_f32_for_render(),
        player.y.to_f32_for_render(),
        player.z.to_f32_for_render(),
    );
    let ease = 1.0 - (-time.delta_secs() * 5.0).exp();
    let mut skins: [Option<Skin>; PEOPLE] = [None; PEOPLE];
    let mut bodies = [0.0_f32; PEOPLE];
    let mut shows: [Option<(f32, f32)>; PEOPLE] = [None; PEOPLE];
    for i in 0..PEOPLE {
        // The captain teaches at his board in the yard; the five stand where
        // the camp's table puts them.
        let at = if field && i == 0 {
            guidance::teacher(&sim.cur)
        } else if field {
            camp_spot(&sim.cur, i)
        } else {
            stood(spot_of(i), ground[i])
        };
        let facing = if field && i == 0 {
            yaw_of(Vec2::X)
        } else {
            facing_of(facing_deg(i, field))
        };
        let to = Vec2::new(player.x - at.x, player.z - at.z);
        let off = if to.length() < NOTICE && to.length() > 0.2 {
            wrap(yaw_of(to) - facing)
        } else {
            0.0
        };
        // Eased as one turn, then shared between the head and the body.
        let turned = here.turned[i];
        let turned = wrap(turned + wrap(off - turned) * ease);
        here.turned[i] = turned;
        let (head, body) = turn_of(turned);
        // The captain's answer to a newcomer: a turn to the way and an arm out.
        let answer = if i == 0 && field {
            let gap = to.length();
            let newcomer = sim.cur.players[me].class == Class::Recruit
                && sim.cur.bred.first_hunt == sim::breed::world::FirstHunt::HarrowLaid;
            if captain::due(newcomer, gap, here.answered) {
                here.pointed = Some(frame);
                here.answered = true;
            } else {
                here.answered = captain::answered(here.answered, newcomer, gap);
            }
            here.pointed
                .map_or(0.0, |began| captain::envelope(frame - began))
        } else {
            0.0
        };
        let mut at = at;
        let (head, body) = if answer > 0.0 {
            let saddle = crate::fx3(sim.cur.harrow_saddle());
            let road = Vec2::new(saddle.x - at.x, saddle.z - at.z);
            let aim = wrap(yaw_of(road) - facing);
            at = captain::stepped(at, road.normalize_or_zero(), answer);
            captain::turns(answer, head, body, aim, off)
        } else {
            (head, body)
        };
        bodies[i] = body;
        if let Some(root) = here.roots[i]
            && let Ok(mut tf) = places.get_mut(root)
        {
            tf.translation = at;
            tf.rotation = Quat::from_rotation_y(facing + body);
        }
        let mut posed = pose(i, frame, head);
        // The veteran's show: the class's move, once an approach.
        if i > 0 {
            let gap = to.length();
            let recruit =
                sim.cur.players[me].class == Class::Recruit && sim.cur.becoming(me).is_none();
            let mut s = here.shows[i];
            if show::due(recruit, gap, s.done) {
                s.began = Some((frame, off + show::ASIDE));
                s.done = true;
            } else {
                s.done = show::shown(s.done, recruit, gap);
            }
            here.shows[i] = s;
            shows[i] = s
                .began
                .filter(|_| recruit)
                .and_then(|(began, way)| show::age(Some(began), frame).map(|a| (a, way)));
        }
        if let Some((age, way)) = shows[i] {
            posed = show::pose(class_of(i), posed, age);
            let moved = show::moved(class_of(i), age, way);
            let world = Quat::from_rotation_y(facing) * moved;
            if let Some(root) = here.roots[i]
                && let Ok(mut tf) = places.get_mut(root)
            {
                tf.translation += world;
            }
        }
        if answer > 0.0 {
            let age = frame - here.pointed.unwrap_or(frame);
            posed = captain::point(posed, answer, age);
        }
        let skin = solve(&skeleton_for(class_of(i)), &posed);
        for (j, entity) in here.joints[i].iter().flatten().enumerate() {
            if let Ok(mut tf) = places.get_mut(*entity) {
                let [x, y, z, w] = skin.rot[j].0;
                tf.translation = Vec3::from_array(skin.origin[j]);
                tf.rotation = Quat::from_xyzw(x, y, z, w);
            }
        }
        skins[i] = Some(skin);
    }
    for (prop, mut tf) in &mut props {
        if let Some(skin) = skins[prop.who].as_ref() {
            *tf = held(
                prop.held,
                skin,
                frame,
                bodies[prop.who],
                class_of(prop.who),
                shows[prop.who],
            );
        }
    }
}

/// **The first pose of a new class**: the ready stance it takes as it
/// becomes (`World::becoming`), in over the flash's first frames and out over
/// its last thirty, so that the body that stands up out of the light has its
/// weapon arm up and is plainly not the Recruit. Only the classes' own
/// joints are bent, with the clip system's own calls: no clip is added.
pub fn first_stance(sim: &crate::Sim, owner: usize, pose: Pose) -> Pose {
    let Some((elapsed, length)) = sim.cur.becoming(owner) else {
        return pose;
    };
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let (e, n) = (f32::from(elapsed), f32::from(length));
    let weight = smooth(e / 12.0) * smooth((n - e) / 30.0);
    let ready = match sim.cur.players[owner].class {
        // The blade up and across in both hands.
        Class::Champion => pose
            .spine(-3.0, 0.0, -8.0)
            .shoulder_r(62.0, 12.0, 0.0)
            .elbow_r(78.0)
            .shoulder_l(52.0, -6.0, 0.0)
            .elbow_l(84.0)
            .head(-4.0, 0.0, 0.0),
        // Low and ready to spring.
        Class::ShadowReaver => pose
            .spine(16.0, 0.0, 10.0)
            .knees(14.0)
            .shoulder_r(40.0, 26.0, 0.0)
            .elbow_r(60.0)
            .shoulder_l(30.0, 22.0, 0.0)
            .elbow_l(70.0),
        // Palms up and open, the forces gathering over them.
        Class::Elementalist => pose
            .shoulders(44.0, 22.0, 0.0)
            .forearm_r(66.0, -60.0)
            .elbow_l(50.0),
        // One arm thrown wide, the other drawn in.
        Class::BloodMage => pose
            .spine(6.0, 0.0, 8.0)
            .shoulder_l(70.0, 40.0, 0.0)
            .elbow_l(30.0)
            .shoulder_r(34.0, 10.0, 0.0)
            .elbow_r(88.0),
        // Both arms out to either side, a force in each hand.
        Class::DualMage => pose
            .shoulders(28.0, 62.0, 0.0)
            .elbow_l(24.0)
            .elbow_r(24.0)
            .head(-6.0, 0.0, 0.0),
        _ => return pose,
    };
    pose.blend(&ready, weight)
}

/// Where a thing is, in its holder's own frame (`+z` ahead of them).
fn held(
    what: Held,
    skin: &Skin,
    frame: f32,
    turn: f32,
    class: Class,
    show: Option<(f32, f32)>,
) -> Transform {
    let joint = |j: Joint| Vec3::from_array(skin.origin[j.index()]);
    // The slots the pose above bends, by their own names.
    let left = joint(Joint::HandL);
    // Out from the hand toward the fingers.
    let palm = |j: Joint| {
        let [x, y, z, w] = skin.rot[j.index()].0;
        joint(j) + Quat::from_xyzw(x, y, z, w) * Vec3::new(0.0, -0.07, 0.0)
    };
    let palms = (palm(Joint::HandR), palm(Joint::HandL));
    // The sword lies from the hand, down and ahead.
    let along = Vec3::new(0.30, -0.42, 0.86).normalize();
    // Out of the world's own turn, so what stands in the world stays put
    // while its person's body comes round to somebody.
    let fixed = Quat::from_rotation_y(-turn);
    match what {
        Held::Sword => {
            // Low in the guard, up and across in the cut.
            let cut = Vec3::new(-0.45, 0.62, 0.64).normalize();
            let u = drill(frame);
            let dir = along.lerp(cut, u).normalize();
            let (dir, long) = show.map_or((dir, 1.0), |(age, _)| show::blade(class, dir, age));
            Transform::from_translation(palms.0)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
                .with_scale(Vec3::new(
                    1.0 + 0.4 * (long - 1.0),
                    long,
                    1.0 + 0.4 * (long - 1.0),
                ))
        }
        Held::Fx(k) => match show.and_then(|(age, way)| {
            show::piece(class, k as usize, age, way).map(|p| (p, show::moved(class, age, way)))
        }) {
            Some(((at, turn_of, size), moved)) => Transform::from_translation(fixed * (at - moved))
                .with_rotation(fixed * turn_of)
                .with_scale(size),
            None => Transform::from_scale(Vec3::ZERO),
        },
        Held::Post => Transform::from_translation(fixed * Vec3::new(0.0, 0.0, 1.9)),
        Held::Shadow => {
            let s = (std::f32::consts::TAU * frame / 200.0).sin();
            let at = Vec3::new(-1.25 - 0.3 * s, 0.0, 0.35 + 0.1 * s);
            let at = show.map_or(at, |(age, way)| show::shadow(age, way, at));
            Transform::from_translation(fixed * at)
                .with_rotation(Quat::from_rotation_y(-0.5 * s))
                .with_scale(Vec3::new(1.0, 1.0 + 0.03 * s, 1.0))
        }
        Held::Pool => {
            let k = 0.95 + 0.3 * (frame * 0.025).sin();
            Transform::from_translation(fixed * Vec3::new(0.3, 0.03, 0.75))
                .with_scale(Vec3::new(k, 1.0, k))
        }
        // Hung in the person's own frame (+z ahead, -z the back): the
        // joints' own turns are not the body's axes.
        Held::Cloak => {
            Transform::from_translation(joint(Joint::Chest) + Vec3::new(0.0, 0.05, -0.16))
        }
        Held::Scarf => Transform::from_translation(joint(Joint::Neck) + Vec3::new(0.0, 0.0, 0.0)),
        Held::Orbit(k) => {
            let a = frame * 0.035 + k as f32 * std::f32::consts::TAU / 3.0;
            let spin = if k == 2 {
                Quat::from_rotation_x(1.2) * Quat::from_rotation_y(frame * 0.1)
            } else {
                Quat::from_rotation_y(frame * 0.02 + k as f32)
            };
            Transform::from_translation(
                palms.0
                    + Vec3::new(
                        0.36 * a.cos(),
                        0.34 + 0.06 * (a * 2.0).sin(),
                        0.36 * a.sin(),
                    ),
            )
            .with_rotation(spin)
        }
        Held::Blood => {
            Transform::from_translation(palms.0 + Vec3::Y * (0.14 + 0.02 * (frame * 0.08).sin()))
        }
        Held::Bandage(k) => {
            let elbow = joint(Joint::ForearmL);
            let along = left - elbow;
            Transform::from_translation(elbow + along * (0.35 + 0.19 * k as f32)).with_rotation(
                Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y)),
            )
        }
        Held::Book => Transform::from_translation((palms.0 + palms.1) * 0.5 + Vec3::Y * 0.04)
            .with_rotation(Quat::from_rotation_x(-0.55)),
        Held::Light | Held::Dark => {
            let side = if matches!(what, Held::Light) {
                1.0
            } else {
                -1.0
            };
            let bob = (frame * 0.05 + side).sin() * 0.08;
            let a = frame * 0.03
                + if side > 0.0 {
                    0.0
                } else {
                    std::f32::consts::PI
                };
            Transform::from_xyz(0.70 * a.cos(), 1.45 + bob, 0.70 * a.sin())
        }
        Held::Roll => {
            let elbow = joint(Joint::ForearmL);
            Transform::from_translation(left.lerp(elbow, 0.35) + Vec3::Y * 0.05)
                .with_rotation(Quat::from_rotation_x(1.35))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summit_and_the_camp_show_the_same_five_in_the_same_order() {
        for (summit, camp) in camp::HUNTERS.iter().zip(sim::harrow::camp::HUNTERS.iter()) {
            assert_eq!(summit.class, camp.class);
        }
        assert_eq!(camp::HUNTERS.len(), sim::harrow::camp::HUNTERS.len());
        assert_eq!(camp::HUNTERS.len() + 1, PEOPLE);
    }

    #[test]
    fn the_head_turns_toward_who_comes() {
        for off in [0.6_f32, -0.6] {
            let skin = solve(&skeleton_for(Class::Champion), &pose(0, 0.0, off));
            let [x, y, z, w] = skin.rot[Joint::Head.index()].0;
            let ahead = Quat::from_xyzw(x, y, z, w) * Vec3::Z;
            assert!(ahead.x.signum() == off.signum(), "{off}: {ahead}");
        }
    }

    #[test]
    fn the_head_turns_first_and_the_body_after() {
        assert_eq!(turn_of(0.5), (0.5, 0.0));
        let (head, body) = turn_of(2.0);
        assert!((head - NECK.to_radians()).abs() < 1e-6 && (head + body - 2.0).abs() < 1e-6);
    }
}
