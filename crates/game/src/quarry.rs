//! **The quarry's tail, drawn** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`).
//!
//! As the bred creatures are (`crate::wild`), the body drawn is the body
//! fought: the simulation's own boxes, moved each frame, and **the armour is
//! what is seen**: a back plate and a plate down each flank of every piece,
//! dark plum over a dark brown core. A cracked piece is crazed pale on all
//! three; one whose plate is off is raw red all round, which is told from any
//! side. The ground works before the tail comes out of it and stays thrown up
//! round its root, and a ring of dust stands where a slam's shake reaches, on
//! the frame it strikes: a blow with nothing to see is one nobody can answer.
//!
//! **Never a wall in front of the eye**: a piece that stands on the line from
//! the eye to the fighter, or about the eye, is drawn see-through in its own
//! colours (`view::through`), so a plate still shows whole, cracked, open or
//! off. The camera is not moved: aiming starts from it.
//!
//! Everything is spawned at startup, hidden, in the fighters' own material
//! type, so it is warmed with the rest (`crate::warm`) and nothing is made in
//! a fight.

use bevy::prelude::*;
use bevy::render::view::VisibilitySystems;
use sim::beast::MAX_PARTS;
use sim::breed::quarry::{self, Doing, PLATES, Plate, Tail};
use sim::breed::world::{self, Live, PartBox};
use sim::tuning as t;
use view::through::{Faint, LEVELS, wanted};

use crate::still::{SkinMaterial, skin};

/// Seam strokes on one cracked plate, and the plates of a piece.
const SEAMS: usize = 3;
const FACES: usize = 3;
/// Puffs of dust in the ring where the ground shakes, and frames they stand.
const PUFFS: usize = 56;
const DUST: i32 = 24;
/// Clods in the ring round the root, and in the middle of it.
const RING: usize = 18;
const HEAP: usize = 8;

#[derive(Component, Clone, Copy)]
pub enum Part {
    /// One of the simulation's boxes, by its place among them.
    Box(usize),
    /// The flank plates the boxes have no room for: piece and side.
    Flank(usize, usize),
    /// A crack's stroke: piece, which of its plates, which stroke.
    Seam(usize, usize, usize),
    Clod(usize),
    /// The dark swelling over where it is.
    Swell,
    /// Where the shake reaches: the line of it, and the dust along it.
    Ring,
    Puff(usize),
}

/// How thick a paint is at each step of faintness.
const SHOWN: [f32; LEVELS] = [1.0, 0.55, 0.3, 0.14];

/// A colour at every step of faintness, solid first.
type Steps = [Handle<SkinMaterial>; LEVELS];

#[derive(Resource)]
pub struct Paints {
    plate: Steps,
    cracked: Steps,
    core: Steps,
    bone: Steps,
    raw: Steps,
    seam: Steps,
}

/// Each piece's faintness, and the frame it was last moved on.
#[derive(Default)]
struct Given {
    faint: [Faint; PLATES],
    frame: u32,
}

pub struct QuarryPlugin;

impl Plugin for QuarryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            PostUpdate,
            // After the camera is where it is this frame: what gives way is
            // read off its arm.
            place
                .before(TransformSystem::TransformPropagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
) {
    let mut paint = |r: f32, g: f32, b: f32, glow: f32| -> Steps {
        SHOWN.map(|shown| {
            let colour = Color::srgb(r, g, b);
            skins.add(skin(StandardMaterial {
                base_color: colour.with_alpha(shown),
                emissive: LinearRgba::from(colour) * glow,
                alpha_mode: if shown < 1.0 {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                perceptual_roughness: 0.85,
                reflectance: 0.2,
                ..default()
            }))
        })
    };
    // Dark plum plates on a dark warm brown-grey, spines of bone.
    let plate = paint(0.30, 0.07, 0.22, 0.04);
    let cracked = paint(0.16, 0.05, 0.11, 0.0);
    let core = paint(0.24, 0.16, 0.12, 0.05);
    let bone = paint(0.90, 0.85, 0.68, 0.05);
    let raw = paint(0.80, 0.07, 0.05, 0.35);
    let seam = paint(0.98, 0.86, 0.74, 0.45);
    let earth = paint(0.40, 0.27, 0.15, 0.0);
    let dark = paint(0.15, 0.10, 0.07, 0.0);
    let dust = paint(0.66, 0.54, 0.36, 0.08);
    let cube = meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.3, 6, None));
    let disc = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(32));
    let shake = t::quarry_shock().to_f32_for_render();
    let ring = meshes.add(
        Torus::new(shake - 0.12, shake + 0.12)
            .mesh()
            .major_resolution(64),
    );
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
        spawn(&cube, &material[0], Part::Box(i));
    }
    for n in 0..PLATES {
        if n >= PLATES / 2 {
            for side in 0..2 {
                spawn(&cube, &plate[0], Part::Flank(n, side));
            }
        }
        for face in 0..FACES {
            for k in 0..SEAMS {
                spawn(&cube, &seam[0], Part::Seam(n, face, k));
            }
        }
    }
    for i in 0..RING + HEAP {
        spawn(&cube, &earth[0], Part::Clod(i));
    }
    spawn(&disc, &dark[0], Part::Swell);
    spawn(&ring, &dust[0], Part::Ring);
    for i in 0..PUFFS {
        spawn(&cube, &dust[0], Part::Puff(i));
    }
    commands.insert_resource(Paints {
        plate,
        cracked,
        core,
        bone,
        raw,
        seam,
    });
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

/// **Move each piece's faintness on** by the frames the simulation has made
/// since the last picture: the camera's arm says what each stands in front of.
fn give_way(given: &mut Given, l: &Live, frame: u32, boom: &crate::beast::Boom) {
    let frames = frame.wrapping_sub(given.frame);
    given.frame = frame;
    let pieces = quarry::pieces(l);
    let under = Tail::of(l).doing() == Doing::Under;
    for (faint, p) in given.faint.iter_mut().zip(&pieces) {
        // As long as its box, and as far round as its plates stand.
        let half = v(p.along) * p.long.to_f32_for_render();
        let at = v(p.at);
        let round = p.girth.to_f32_for_render() * 1.4;
        let want = wanted(
            (at - half).to_array(),
            (at + half).to_array(),
            round,
            boom.eye.to_array(),
            boom.to.to_array(),
        );
        // Under the ground nothing is drawn to be in the way.
        let want = if under { 0.0 } else { want };
        faint.toward(want, frames);
    }
}

fn place(
    sim: Res<crate::Sim>,
    boom: Res<crate::beast::Boom>,
    mut given: Local<Given>,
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
    give_way(&mut given, l, w.frame, &boom);
    let level = |n: usize| given.faint[n].level;
    let mut boxes = [blank; MAX_PARTS];
    world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    let tail = Tail::of(l);
    let root = v(l.pos());
    let (far, shaking) = ground(&tail);
    // Buried, it is the ground that is seen and not the boxes under it.
    let under = tail.doing() == Doing::Under;
    let pieces = quarry::pieces(l);
    let flank = |n: usize, side: usize| {
        let s = if side == 0 { -1 } else { 1 };
        quarry::flank(&pieces[n], sim::Fx::from_int(s))
    };
    // How long since a slam's shake struck, and where its end lies.
    let shaken = (tail.doing() == Doing::Slam)
        .then(|| tail.frame() - quarry::lands_at() - 1)
        .filter(|since| (0..DUST).contains(since));
    let tip = v(pieces[PLATES - 1].at);
    let middle = Vec3::new(tip.x, root.y, tip.z);
    let reach = t::quarry_shock().to_f32_for_render();
    let gone = |n: usize| tail.plate(n) == Plate::Off;
    let armour = |n: usize| match tail.plate(n) {
        Plate::Cracked => &paints.cracked[level(n)],
        _ => &paints.plate[level(n)],
    };
    for (part, mut transform, mut visible, mut material) in parts.iter_mut() {
        // What it is painted in, as its piece's plate is.
        let mut wear = |want: &Handle<SkinMaterial>| {
            if material.0 != *want {
                material.0 = want.clone();
            }
        };
        let next = match *part {
            Part::Box(i) => {
                // The core shows raw where its plate is off, and its flanks
                // go with it.
                let mut off = false;
                if i < PLATES {
                    wear(if gone(i) {
                        &paints.raw[level(i)]
                    } else {
                        &paints.core[level(i)]
                    });
                    // Seen through, the core is left out under its plates:
                    // one coat over another is a wall again.
                    off = !gone(i) && level(i) > 1;
                } else if i < 2 * PLATES {
                    wear(armour(i - PLATES));
                } else if i < quarry::BOXES - 4 {
                    let n = (i - 2 * PLATES) / 2;
                    off = gone(n);
                    wear(armour(n));
                } else {
                    wear(&paints.bone[level([1, 4, 7, 10][i - (quarry::BOXES - 4)])]);
                }
                (!under && !off).then(|| at(&boxes[i]))
            }
            Part::Flank(n, side) => {
                wear(armour(n));
                (!under && !gone(n)).then(|| at(&flank(n, side)))
            }
            Part::Seam(n, face, k) => (!under && tail.plate(n) == Plate::Cracked).then(|| {
                // A crack is what says where to strike: it stays a step
                // plainer than the plate.
                wear(&paints.seam[level(n).saturating_sub(1)]);
                // A crooked line down the length of the plate, standing just
                // proud of it.
                let mut b = at(&match face {
                    0 => boxes[PLATES + n],
                    _ => flank(n, face - 1),
                });
                let s = b.scale;
                let step = k as f32 - 1.0;
                let lean = if k == 1 { -1.0 } else { 1.0 };
                b.translation +=
                    b.rotation * Vec3::new(step * s.x * 0.3, s.y * 0.5 + 0.03, lean * s.z * 0.12);
                b.rotation *= Quat::from_rotation_y(lean * 0.65);
                b.scale = Vec3::new(s.x * 0.42, 0.12, (s.z * 0.14).max(0.16));
                b
            }),
            Part::Ring => shaken.map(|_| Transform::from_translation(middle + Vec3::Y * 0.25)),
            Part::Puff(i) => shaken.map(|since| {
                let turn = i as f32 / PUFFS as f32 * std::f32::consts::TAU;
                let age = since as f32 / DUST as f32;
                let size = (0.28 + 0.3 * ((i * 7) % 4) as f32 / 3.0) * (1.0 - 0.6 * age);
                let out = reach - 0.3 * ((i * 5) % 3) as f32 / 2.0;
                Transform {
                    translation: middle
                        + Vec3::new(turn.cos() * out, 0.3 + 1.1 * age, turn.sin() * out),
                    rotation: Quat::from_rotation_y(turn * 3.0 + age),
                    scale: Vec3::splat(size),
                }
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
