//! **The quarry's tail, drawn** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`).
//!
//! As the bred creatures are (`crate::wild`), the body drawn is the body
//! fought: the simulation's own boxes, moved each frame. What is added here is
//! only what says how a plate is -- a pale seam on a cracked one, raw red
//! where one is off -- and the ground, which works before the tail comes out
//! of it and stays thrown up round its root while it is out. A blow that
//! comes out of bare floor with nothing to see is a blow nobody can answer.
//!
//! Everything is spawned at startup, hidden, in the fighters' own material
//! type, so it is warmed with the rest (`crate::warm`) and nothing is made in
//! a fight.

use bevy::prelude::*;
use sim::beast::MAX_PARTS;
use sim::breed::quarry::{self, Doing, PLATES, Plate, Tail};
use sim::breed::world::{self, Live, PartBox};
use sim::tuning as t;

use crate::still::{SkinMaterial, skin};

/// Seam strokes on one cracked plate.
const SEAMS: usize = 2;
/// Clods in the ring round the root, and in the middle of it.
const RING: usize = 18;
const HEAP: usize = 8;

#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One of the simulation's boxes, by its place among them.
    Box(usize),
    /// The flesh under a plate that is off.
    Raw(usize),
    Seam(usize, usize),
    Clod(usize),
    /// The dark swelling over where it is.
    Swell,
}

#[derive(Resource)]
pub struct Paints {
    plate: Handle<SkinMaterial>,
    cracked: Handle<SkinMaterial>,
}

pub struct QuarryPlugin;

impl Plugin for QuarryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, place.after(crate::sighted::update));
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
) {
    let mut paint = |r: f32, g: f32, b: f32, glow: f32| {
        let colour = Color::srgb(r, g, b);
        skins.add(skin(StandardMaterial {
            base_color: colour,
            emissive: LinearRgba::from(colour) * glow,
            perceptual_roughness: 0.85,
            reflectance: 0.2,
            ..default()
        }))
    };
    // Dark plum plates on a paler warm grey, spines of bone.
    let plate = paint(0.50, 0.17, 0.34, 0.06);
    let cracked = paint(0.20, 0.08, 0.14, 0.0);
    let core = paint(0.72, 0.62, 0.52, 0.04);
    let bone = paint(0.90, 0.85, 0.68, 0.05);
    let raw = paint(0.78, 0.07, 0.05, 0.35);
    let seam = paint(0.93, 0.78, 0.70, 0.3);
    let earth = paint(0.40, 0.27, 0.15, 0.0);
    let dark = paint(0.15, 0.10, 0.07, 0.0);
    let cube = meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None));
    let disc = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(32));
    let mut spawn = |mesh: &Handle<Mesh>, material: &Handle<SkinMaterial>, part: Part| {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            part,
        ));
    };
    for i in 0..quarry::BOXES {
        // In the order `quarry::boxes` writes them: the core, the plates, and
        // the spines last.
        let material = match i {
            _ if i < PLATES => &core,
            _ if i < quarry::BOXES - 4 => &plate,
            _ => &bone,
        };
        spawn(&cube, material, Part::Box(i));
    }
    for n in 0..PLATES {
        spawn(&cube, &raw, Part::Raw(n));
        for k in 0..SEAMS {
            spawn(&cube, &seam, Part::Seam(n, k));
        }
    }
    for i in 0..RING + HEAP {
        spawn(&cube, &earth, Part::Clod(i));
    }
    spawn(&disc, &dark, Part::Swell);
    commands.insert_resource(Paints { plate, cracked });
}

/// **A scripted run's camera follows the script**, so a film is taken from
/// where the fighter is looking: its turn eased, so a dodge does not snap it,
/// and lifted while the tail stands over her.
pub fn follow(look: &mut crate::Look, input: sim::Input, w: &sim::World) {
    let Some(l) = of(w) else {
        return;
    };
    let want = input.aim as f32 / 65536.0 * std::f32::consts::TAU;
    let off = (want - look.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    look.yaw += off * 0.08;
    let up = match Tail::of(l).down() {
        true => -0.22,
        false => -0.04,
    };
    look.pitch += (up - look.pitch) * 0.05;
}

/// The tail of this world, if it has one.
pub fn of(w: &sim::World) -> Option<&Live> {
    if !w.bred.on {
        return None;
    }
    w.bred.live.iter().find(|l| quarry::is(l))
}

fn v(p: sim::V3) -> Vec3 {
    Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}

/// A box of the drawing where a `PartBox` says.
fn at(b: &PartBox) -> Transform {
    let (rotation, scale) = crate::wild::placed(b);
    Transform {
        translation: v(b.centre),
        rotation,
        scale,
    }
}

/// **The ground round the root**: how far through working it is, nought to
/// one, and whether it is shaking. `None` shows nothing.
fn ground(tail: &Tail) -> (f32, bool) {
    let warns = t::quarry_warns().max(1);
    match tail.doing() {
        // A small swelling that travels with it.
        Doing::Under => (0.25, true),
        Doing::Burst if tail.frame() < warns => {
            (0.3 + 0.7 * tail.frame() as f32 / warns as f32, true)
        }
        _ => (1.0, false),
    }
}

/// Clod `i` of the ground, when it has worked `far` of the way.
fn clod(i: usize, root: Vec3, far: f32, shaking: bool, frame: u32) -> Transform {
    let radius = t::quarry_thick().to_f32_for_render() * 1.5;
    let (turn, out, size) = if i < RING {
        let turn = i as f32 / RING as f32 * std::f32::consts::TAU;
        (
            turn,
            radius * (0.95 + 0.12 * ((i * 7) % 5) as f32 / 4.0),
            1.1,
        )
    } else {
        let k = i - RING;
        let turn = k as f32 / HEAP as f32 * std::f32::consts::TAU + 0.4;
        (turn, radius * (0.25 + 0.3 * (k % 3) as f32 / 2.0), 0.8)
    };
    let size = size * far * (0.75 + 0.5 * ((i * 5) % 4) as f32 / 3.0);
    let jump = if shaking {
        // A third of a second a hop, no two together.
        ((frame as f32 * 0.31 + i as f32 * 2.3).sin()).abs() * 0.6 * far
    } else {
        0.0
    };
    Transform {
        translation: root + Vec3::new(turn.cos() * out, size * 0.25 + jump, turn.sin() * out),
        rotation: Quat::from_euler(EulerRot::YXZ, -turn, 0.3 + jump, 0.2 * (i % 3) as f32),
        scale: Vec3::new(size, size * 0.6, size * 0.8),
    }
}

fn place(
    sim: Res<crate::Sim>,
    paints: Res<Paints>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<SkinMaterial>,
    )>,
) {
    let w = &sim.cur;
    let Some(l) = of(w) else {
        for (_, _, mut seen, _) in parts.iter_mut() {
            seen.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let blank = PartBox {
        centre: sim::V3::ZERO,
        axes: [sim::V3::ZERO; 3],
        half: sim::V3::ZERO,
        name: "",
    };
    let mut boxes = [blank; MAX_PARTS];
    world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    let tail = Tail::of(l);
    let root = v(l.pos());
    let (far, shaking) = ground(&tail);
    // Buried, it is the ground that is seen and not the boxes under it.
    let under = tail.doing() == Doing::Under;
    for (part, mut transform, mut visible, mut material) in parts.iter_mut() {
        let next = match *part {
            Part::Box(i) => {
                if (PLATES..2 * PLATES).contains(&i) {
                    let want = match tail.plate(i - PLATES) {
                        Plate::Cracked => &paints.cracked,
                        _ => &paints.plate,
                    };
                    if material.0 != *want {
                        material.0 = want.clone();
                    }
                }
                (!under).then(|| at(&boxes[i]))
            }
            Part::Raw(n) => (!under && tail.plate(n) == Plate::Off).then(|| {
                // On the back of the core, where the plate was.
                let c = boxes[n];
                let half = c.half;
                at(&PartBox {
                    centre: c.centre.add(c.axes[2].scale(half.z)),
                    half: sim::V3::new(
                        half.x.mul(sim::Fx::ratio(17, 20)),
                        half.y.mul(sim::Fx::ratio(13, 20)),
                        half.z.mul(sim::Fx::ratio(1, 6)),
                    ),
                    ..c
                })
            }),
            Part::Seam(n, k) => (!under && tail.plate(n) == Plate::Cracked).then(|| {
                // A crooked line over the plate: two strokes set across each
                // other, standing just proud of it.
                let mut b = at(&boxes[PLATES + n]);
                let s = b.scale;
                let side = if k == 0 { -1.0 } else { 1.0 };
                b.translation +=
                    b.rotation * Vec3::new(side * s.x * 0.2, s.y * 0.5 + 0.02, side * s.z * 0.08);
                b.rotation *= Quat::from_rotation_y(side * 0.7);
                b.scale = Vec3::new(s.x * 0.5, 0.16, 0.2);
                b
            }),
            Part::Clod(i) => Some(clod(i, root, far, shaking, w.frame)),
            Part::Swell => {
                let r = t::quarry_thick().to_f32_for_render() * 1.5 * far;
                Some(Transform {
                    translation: root + Vec3::Y * 0.04,
                    scale: Vec3::new(r, 0.08 + if shaking { 0.25 * far } else { 0.0 }, r),
                    ..default()
                })
            }
        };
        match next {
            Some(next) => {
                transform.set_if_neq(next);
                visible.set_if_neq(Visibility::Inherited);
            }
            None => {
                visible.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
