//! **The targets of the challenge courses, drawn** (`sim::targets`). This
//! draws what the course's table and the critter say and decides nothing.
//!
//! **A target wears its marks as a stack of round faces, one for each blow
//! left, the next one on top** (in front), the rest peeking over it. A face is
//! the mouse with the asked button lit, on a board whose edge and colour say
//! the button again (`look::targets`); an arrow for "leaving the floor", a
//! heavy ring for "held". Below it: a post; a straw figure; a heavy one's
//! iron-bound timber; a mending one's green coil, which sinks as its time runs
//! out. A hung one has a thin tether to a small pennant, and a shadow.
//!
//! Nothing is wider than the target's own box, which is what a blow meets
//! (the tether and pennant apart, thin and plainly no target). The stack is
//! turned to the eye, so it reads from any side. All that moves is read from
//! the snapshot: the shake, the frames since it stood up or broke.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use look::targets as paint;
use sim::critter::{MAX_CRITTERS, flag, is};
use sim::targets::{Click, Course, Mark, Target, Use};

use crate::{MainCamera, Sim, platform};

/// Frames the pieces of a broken one are seen, and a target takes to stand up.
const BURST: u16 = 28;
const UP: u16 = 15;
/// How far each face behind the next one peeks over it, in faces.
const PEEK: f32 = 0.24;
/// The most faces a stack shows.
const STACK: usize = 4;

pub struct TargetsPlugin;

impl Plugin for TargetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, place.after(crate::drive_camera));
    }
}

#[derive(Resource)]
struct Kit {
    /// By click, then leaving the floor, then held.
    faces: [[[Handle<Mesh>; 2]; 2]; paint::CLICKS],
    /// By click, then side.
    halves: [[Handle<Mesh>; 2]; paint::CLICKS],
    /// Unit things, each one across and one tall, standing on the origin.
    post: Handle<Mesh>,
    straw: Handle<Mesh>,
    barrel: Handle<Mesh>,
    band: Handle<Mesh>,
    coil: Handle<Mesh>,
    string: Handle<Mesh>,
    pennant: Handle<Mesh>,
    shadow: Handle<Mesh>,
    /// Unlit, for faces and shadows; lit, for what holds them up.
    flat: Handle<StandardMaterial>,
    solid: Handle<StandardMaterial>,
}

/// **The row of every kind** (`SHOT_TARGETS=row`, a picture's hook only): the
/// table it is drawn from, in place of a course's.
#[derive(Resource, Default)]
struct Shown(Option<&'static [Target]>);

/// What a drawn target was built for: rebuilt when this changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Face {
    course: usize,
    left: i16,
    broken: bool,
}

#[derive(Component)]
struct Drawn(usize);

/// The part that is turned to the eye.
#[derive(Component)]
struct Turned;

/// The next face, which swells when it is answered wrong.
#[derive(Component)]
struct Top(usize, f32);

/// A mending one's coil, its height when whole.
#[derive(Component)]
struct Coil(usize, f32);

/// A large piece of a broken one: which way it goes and how it tumbles.
#[derive(Component)]
struct Piece {
    slot: usize,
    from: Vec3,
    to: Vec3,
    spin: f32,
}

fn srgb(c: [f32; 3]) -> [f32; 4] {
    let l = Color::srgb(c[0], c[1], c[2]).to_linear();
    [l.red, l.green, l.blue, 1.0]
}

/// A face's shapes as one flat mesh, one across, looking along `z`.
fn flat(shapes: &[paint::Shape]) -> Mesh {
    let (mut at, mut colour, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for (k, s) in shapes.iter().enumerate() {
        let n = s.at.len();
        let sum =
            s.at.iter()
                .fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
        let z = k as f32 * 0.004;
        let first = at.len() as u32;
        at.push([sum[0] / n as f32, sum[1] / n as f32, z]);
        at.extend(s.at.iter().map(|p| [p[0], p[1], z]));
        let mut c = srgb(s.colour);
        if s.colour == paint::LIT {
            let g = paint::LIT_GAIN;
            c = [c[0] * g, c[1] * g, c[2] * g, 1.0];
        }
        colour.extend(std::iter::repeat_n(c, n + 1));
        for i in 0..n as u32 {
            index.extend([first, first + 1 + i, first + 1 + (i + 1) % n as u32]);
        }
    }
    let normals = vec![[0.0, 0.0, 1.0]; at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(index))
}

/// One solid of a unit thing: a shape, its colour, where and how big.
fn solid(mesh: Mesh, colour: [f32; 3], at: Vec3, turn: Quat, size: Vec3) -> Mesh {
    let mut m = mesh.transformed_by(Transform {
        translation: at,
        rotation: turn,
        scale: size,
    });
    let n = m.count_vertices();
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![srgb(colour); n]);
    m
}

fn joined(parts: Vec<Mesh>) -> Mesh {
    let mut parts = parts.into_iter();
    let mut all = parts.next().expect("a thing has a part");
    for p in parts {
        all.merge(&p).expect("every part is laid out alike");
    }
    all
}

fn tube() -> Mesh {
    Cylinder::new(0.5, 1.0).mesh().resolution(16).build()
}

fn ball() -> Mesh {
    Sphere::new(0.5).mesh().uv(16, 10)
}

fn ring(colour: [f32; 3], y: f32, across: f32, thick: f32) -> Mesh {
    let torus = Torus {
        minor_radius: thick,
        major_radius: across * 0.5 - thick,
    };
    solid(
        torus
            .mesh()
            .major_resolution(20)
            .minor_resolution(8)
            .build(),
        colour,
        Vec3::Y * y,
        Quat::IDENTITY,
        Vec3::ONE,
    )
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let up = |y: f32| Vec3::Y * y;
    let still = Quat::IDENTITY;
    let faces = std::array::from_fn(|c| {
        std::array::from_fn(|takeoff| {
            std::array::from_fn(|held| meshes.add(flat(&paint::face(c, takeoff == 1, held == 1))))
        })
    });
    let halves = std::array::from_fn(|c| {
        std::array::from_fn(|side| {
            meshes.add(flat(&paint::half(&paint::face(c, false, false), side)))
        })
    });
    let post = meshes.add(joined(vec![
        solid(
            tube(),
            paint::TIMBER,
            up(0.5),
            still,
            Vec3::new(0.55, 1.0, 0.55),
        ),
        solid(
            tube(),
            paint::IRON,
            up(0.03),
            still,
            Vec3::new(1.0, 0.06, 1.0),
        ),
    ]));
    // A straw figure, one across and one tall: a sheaf, arms, a head, bound.
    let straw = meshes.add(joined(vec![
        solid(
            tube(),
            paint::TIMBER,
            up(0.12),
            still,
            Vec3::new(0.14, 0.24, 0.14),
        ),
        solid(
            ball(),
            paint::STRAW,
            up(0.44),
            still,
            Vec3::new(0.62, 0.50, 0.55),
        ),
        solid(
            tube(),
            paint::STRAW,
            up(0.56),
            Quat::from_rotation_z(FRAC_PI_2),
            Vec3::new(0.14, 0.98, 0.14),
        ),
        solid(
            ball(),
            paint::STRAW,
            up(0.83),
            still,
            Vec3::new(0.46, 0.32, 0.46),
        ),
        ring(paint::TWINE, 0.40, 0.66, 0.045),
        ring(paint::TWINE, 0.68, 0.30, 0.040),
    ]));
    let barrel = meshes.add(joined(vec![
        solid(
            tube(),
            paint::TIMBER,
            up(0.5),
            still,
            Vec3::new(0.94, 1.0, 0.94),
        ),
        solid(
            tube(),
            paint::IRON,
            up(0.02),
            still,
            Vec3::new(1.0, 0.04, 1.0),
        ),
        solid(
            tube(),
            paint::IRON,
            up(0.98),
            still,
            Vec3::new(1.0, 0.04, 1.0),
        ),
    ]));
    let band = meshes.add(joined(vec![ring(paint::IRON, 0.0, 1.0, 0.05)]));
    let coil = meshes.add(joined(
        (0..4)
            .map(|k| ring(paint::COIL, 0.11 + 0.26 * k as f32, 1.0, 0.11))
            .collect(),
    ));
    let string = meshes.add(solid(tube(), paint::PAPER, up(0.5), still, Vec3::ONE));
    // A small flat pennant, hung from its point.
    let pennant = meshes.add(flat(&[paint::Shape {
        colour: paint::PAPER,
        at: vec![[0.0, 0.0], [0.5, 0.22], [0.0, 0.44]],
    }]));
    let shadow = meshes.add(solid(
        tube(),
        paint::SHADOW,
        up(0.0),
        still,
        Vec3::new(1.0, 0.02, 1.0),
    ));
    let flat_paint = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let solid_paint = materials.add(StandardMaterial {
        perceptual_roughness: 0.95,
        reflectance: 0.1,
        ..default()
    });
    let kit = Kit {
        faces,
        halves,
        post,
        straw,
        barrel,
        band,
        coil,
        string,
        pennant,
        shadow,
        flat: flat_paint,
        solid: solid_paint,
    };
    // One of each, hidden, so that every pipeline is asked for while the game
    // is starting (`warm`).
    for (mesh, material) in [(&kit.faces[0][0][0], &kit.flat), (&kit.post, &kit.solid)] {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(kit);
    commands.insert_resource(Shown(
        (platform::env("SHOT_TARGETS").as_deref() == Some("row")).then_some(&ROW[..]),
    ));
}

// ---------------------------------------------------------------------------
// The row of every kind, for a picture
// ---------------------------------------------------------------------------

const L: Click = Click::Left;
const M: Click = Click::Middle;
const R: Click = Click::Right;

const fn kind(y: i32, size: [i32; 2], marks: &'static [Mark], blows: u8, mend: u16) -> Target {
    Target {
        at: [0, y, 0],
        size,
        marks,
        blows,
        mend,
        wave: 0,
    }
}

/// Straw; the three taps; held; in the air; leaving the floor; heavy; in
/// order; mending. The sizes are the courses' own.
static ROW: [Target; 10] = [
    kind(0, [80, 120], &[Mark::STRAW], 1, 0),
    kind(0, [80, 120], &[Mark::of(L, Use::Any)], 1, 0),
    kind(0, [80, 120], &[Mark::of(M, Use::Any)], 1, 0),
    kind(0, [80, 120], &[Mark::of(R, Use::Any)], 1, 0),
    kind(0, [80, 120], &[Mark::of(M, Use::Held)], 1, 0),
    kind(220, [80, 120], &[Mark::of(L, Use::Air)], 1, 0),
    kind(260, [80, 120], &[Mark::of(R, Use::Takeoff)], 1, 0),
    kind(0, [120, 150], &[Mark::of(M, Use::Any)], 3, 0),
    kind(
        0,
        [110, 150],
        &[
            Mark::of(R, Use::Any),
            Mark::of(M, Use::Any),
            Mark::of(L, Use::Any),
        ],
        3,
        0,
    ),
    kind(
        0,
        [110, 150],
        &[
            Mark::of(L, Use::Any),
            Mark::of(L, Use::Any),
            Mark::of(M, Use::Any),
        ],
        3,
        80,
    ),
];

/// Where the row stands (metres) and how far apart, along `z`.
const ROW_X: f32 = -24.0;
const ROW_APART: f32 = 1.55;

/// Stand the row up in the yard, in place of the course's own targets.
pub fn stand_row(w: &mut sim::World) {
    let fx = |v: f32| sim::Fx::from_raw((v * 65536.0).round() as i32);
    for (i, c) in w.critters.iter_mut().enumerate() {
        *c = sim::critter::Critter::EMPTY;
        let Some(t) = ROW.get(i) else {
            continue;
        };
        // Left to right for one looking along -x.
        let z = ((ROW.len() - 1) as f32 * 0.5 - i as f32) * ROW_APART;
        let at = sim::V3::new(fx(ROW_X), fx(t.at[1] as f32 / 100.0), fx(z));
        *c = sim::targets::stand_one(at, t.size, i as u8, t.blows);
        c.clock = 600;
    }
}

// ---------------------------------------------------------------------------
// The drawing
// ---------------------------------------------------------------------------

/// How a target is laid out: its face's width, the height of the next face's
/// middle over its foot, and how far in front of its middle.
struct Lay {
    d: f32,
    mid: f32,
    fore: f32,
}

fn heavy(t: &Target) -> bool {
    t.blows > 1 && !t.in_order() && t.mend == 0
}

fn lay(t: &Target) -> Lay {
    let (w, h) = (t.size[0] as f32 / 100.0, t.size[1] as f32 / 100.0);
    let n = (t.blows as usize).clamp(1, STACK);
    let tall = 1.0 + PEEK * (n - 1) as f32;
    // Under a mending one's faces its coil must show.
    let below = if t.mend > 0 { 0.38 } else { 0.0 };
    let d = w.min((h - below) / tall);
    let top = h - d * 0.5 - PEEK * d * (n - 1) as f32;
    Lay {
        d,
        mid: top,
        fore: if heavy(t) { w * 0.47 } else { w * 0.2 },
    }
}

fn face_mesh(kit: &Kit, mark: Mark) -> Option<Handle<Mesh>> {
    let c = mark.click? as usize;
    Some(
        kit.faces[c][(mark.using == Use::Takeoff) as usize][(mark.using == Use::Held) as usize]
            .clone(),
    )
}

fn sized(at: Vec3, size: Vec3) -> Transform {
    Transform::from_translation(at).with_scale(size)
}

/// Everything a standing target is made of, under its turned root.
fn build(
    kit: &Kit,
    on: &mut ChildSpawnerCommands,
    slot: usize,
    t: &Target,
    left: i16,
    height: f32,
) {
    let (w, h) = (t.size[0] as f32 / 100.0, t.size[1] as f32 / 100.0);
    let l = lay(t);
    let hung = height > 1.0;
    let part = |mesh: &Handle<Mesh>, m: &Handle<StandardMaterial>, at: Transform| {
        (Mesh3d(mesh.clone()), MeshMaterial3d(m.clone()), at)
    };
    if t.asks(left).click.is_none() {
        on.spawn(part(
            &kit.straw,
            &kit.solid,
            sized(Vec3::ZERO, Vec3::new(w, h, w)),
        ));
    } else if heavy(t) {
        let tall = l.mid + l.d * 0.2;
        on.spawn(part(
            &kit.barrel,
            &kit.solid,
            sized(Vec3::Z * -0.03 * w, Vec3::new(w * 0.94, tall, w * 0.94)),
        ));
        // A band a blow left: it bursts at each.
        for k in 0..(left.max(0) as usize).min(STACK) {
            let y = tall * (0.16 + 0.2 * k as f32);
            on.spawn(part(
                &kit.band,
                &kit.solid,
                sized(Vec3::new(0.0, y, -0.03 * w), Vec3::new(w, 1.0, w)),
            ));
        }
    } else if t.mend > 0 {
        let tall = l.mid - l.d * 0.5;
        on.spawn((
            Coil(slot, tall),
            part(
                &kit.coil,
                &kit.solid,
                sized(Vec3::ZERO, Vec3::new(w * 0.55, tall, w * 0.55)),
            ),
        ));
        on.spawn(part(
            &kit.post,
            &kit.solid,
            sized(Vec3::ZERO, Vec3::new(0.12, l.mid, 0.12)),
        ));
    } else if !hung {
        // Down to the floor, under one that stands a little over it.
        on.spawn(part(
            &kit.post,
            &kit.solid,
            sized(Vec3::Y * -height, Vec3::new(0.22, l.mid + height, 0.22)),
        ));
    }
    if hung {
        let rise = h + 0.9 - l.mid;
        on.spawn(part(
            &kit.string,
            &kit.solid,
            sized(Vec3::Y * l.mid, Vec3::new(0.025, rise, 0.025)),
        ));
        on.spawn(part(
            &kit.pennant,
            &kit.flat,
            sized(Vec3::Y * (h + 0.9 - 0.2), Vec3::splat(0.45)),
        ));
    }
    // The faces, the next one in front and lowest.
    let n = (left.max(0) as usize).min(STACK);
    for k in (0..n).rev() {
        let Some(mesh) = face_mesh(kit, t.asks(left - k as i16)) else {
            continue;
        };
        let at = Vec3::new(0.0, l.mid + PEEK * l.d * k as f32, l.fore - 0.07 * k as f32);
        let mut e = on.spawn(part(&mesh, &kit.flat, sized(at, Vec3::new(l.d, l.d, 1.0))));
        if k == 0 {
            e.insert(Top(slot, l.d));
        }
    }
}

/// A broken one: its face in two halves, and what held it, falling.
fn burst(kit: &Kit, on: &mut ChildSpawnerCommands, slot: usize, t: &Target) {
    let l = lay(t);
    let mid = Vec3::Y * l.mid;
    let piece = |from: Vec3, to: Vec3, spin: f32| Piece {
        slot,
        from,
        to,
        spin,
    };
    let Some(c) = t.asks(1).click else {
        for (side, spin) in [(-1.0f32, 2.5), (1.0, -2.5)] {
            on.spawn((
                piece(mid * 0.5, Vec3::new(side * 2.2, 2.0, 0.0), spin),
                Mesh3d(kit.straw.clone()),
                MeshMaterial3d(kit.solid.clone()),
                Transform::from_scale(Vec3::new(l.d, l.d * 0.7, l.d)),
            ));
        }
        return;
    };
    for (i, side) in [(0, -1.0f32), (1, 1.0)] {
        on.spawn((
            piece(mid, Vec3::new(side * 2.6, 2.6, 0.6), -side * 7.0),
            Mesh3d(kit.halves[c as usize][i].clone()),
            MeshMaterial3d(kit.flat.clone()),
            Transform::from_scale(Vec3::new(l.d, l.d, 1.0)),
        ));
    }
    on.spawn((
        piece(Vec3::ZERO, Vec3::new(0.4, 1.0, -1.0), 3.0),
        Mesh3d(kit.post.clone()),
        MeshMaterial3d(kit.solid.clone()),
        Transform::from_scale(Vec3::new(0.22, l.mid * 0.8, 0.22)),
    ));
}

/// The table a critter's number is read in: the row's, or the course's.
fn table(shown: &Shown, course: &'static Course) -> &'static [Target] {
    shown.0.unwrap_or(course.targets)
}

#[allow(clippy::type_complexity)]
fn place(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    shown: Option<Res<Shown>>,
    cameras: Query<&GlobalTransform, With<MainCamera>>,
    mut roots: Query<(Entity, &Drawn, &mut Transform)>,
    mut turned: Query<(&ChildOf, &mut Transform), (With<Turned>, Without<Drawn>)>,
    mut tops: Query<(&Top, &mut Transform), (Without<Drawn>, Without<Turned>)>,
    mut coils: Query<(&Coil, &mut Transform), (Without<Drawn>, Without<Turned>, Without<Top>)>,
    mut pieces: Query<
        (&Piece, &mut Transform),
        (Without<Drawn>, Without<Turned>, Without<Top>, Without<Coil>),
    >,
    mut faces: Local<[Option<Face>; MAX_CRITTERS]>,
) {
    let (Some(kit), Some(shown)) = (kit, shown) else {
        return;
    };
    let standing = sim.cur.standing_course();
    // What each slot should look like now.
    let mut want = [None; MAX_CRITTERS];
    if let Some(s) = standing {
        for (i, c) in sim.cur.critters.iter().enumerate() {
            if !c.has(flag::TARGET) || c.state == is::EMPTY {
                continue;
            }
            let broken = c.state == is::DEAD;
            if broken && c.clock > BURST {
                continue;
            }
            want[i] = Some(Face {
                course: s.number,
                left: c.health,
                broken,
            });
        }
    }
    for (entity, drawn, _) in &roots {
        if faces[drawn.0] != want[drawn.0] {
            commands.entity(entity).despawn();
        }
    }
    let target_of = |slot: usize| {
        let role = sim.cur.critters[slot].role as usize;
        standing.and_then(|s| table(&shown, s.course).get(role))
    };
    for i in 0..MAX_CRITTERS {
        if faces[i] == want[i] {
            continue;
        }
        faces[i] = want[i];
        let (Some(face), Some(target)) = (want[i], target_of(i)) else {
            continue;
        };
        let foot = point(sim.cur.critters[i].pos);
        commands
            .spawn((
                Drawn(i),
                Transform::from_translation(foot),
                Visibility::default(),
            ))
            .with_children(|root| {
                if !face.broken && foot.y > 0.3 {
                    root.spawn((
                        Mesh3d(kit.shadow.clone()),
                        MeshMaterial3d(kit.flat.clone()),
                        sized(
                            Vec3::Y * (0.02 - foot.y),
                            Vec3::new(lay(target).d, 1.0, lay(target).d),
                        ),
                    ));
                }
                root.spawn((Turned, Transform::default(), Visibility::default()))
                    .with_children(|on| {
                        if face.broken {
                            burst(&kit, on, i, target);
                        } else {
                            build(&kit, on, i, target, face.left, foot.y);
                        }
                    });
            });
    }

    // What moves: turned to the eye, standing up, shaken, closing, falling.
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let alpha = sim.clock.alpha();
    for (_, drawn, mut transform) in &mut roots {
        let c = &sim.cur.critters[drawn.0];
        let mut at = point(c.pos);
        let shake = c.perch[2];
        if shake > 0 && c.state != is::DEAD {
            let k = shake as f32 / sim::tuning::target_shake() as f32;
            let side = (eye - at).cross(Vec3::Y).normalize_or_zero();
            at += side * ((shake as f32 * 1.9).sin() * 0.12 * k);
        }
        transform.translation = at;
        // Springs up: a little past its height and back.
        let t = if c.state == is::DEAD {
            1.0
        } else {
            ((c.clock as f32 + alpha) / UP as f32).min(1.0)
        };
        let up = 1.0 + 2.7 * (t - 1.0).powi(3) + 1.7 * (t - 1.0).powi(2);
        transform.scale = Vec3::new(1.0, up.max(0.05), 1.0);
    }
    for (parent, mut transform) in &mut turned {
        if let Ok((_, _, root)) = roots.get(parent.parent()) {
            let to = eye - root.translation;
            transform.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
        }
    }
    for (top, mut transform) in &mut tops {
        let c = &sim.cur.critters[top.0];
        let k = c.perch[2].max(0) as f32 / sim::tuning::target_shake() as f32;
        // Once, as it is answered wrong.
        let swell = top.1 * (1.0 + 0.3 * (k * TAU * 0.5).sin().max(0.0));
        transform.scale = Vec3::new(swell, swell, 1.0);
    }
    for (coil, mut transform) in &mut coils {
        let c = &sim.cur.critters[coil.0];
        let Some(target) = target_of(coil.0) else {
            continue;
        };
        let share = if c.health >= target.blows as i16 {
            1.0
        } else {
            c.timer as f32 / target.mend.max(1) as f32
        };
        transform.scale.y = coil.1 * share.max(0.05);
    }
    for (piece, mut transform) in &mut pieces {
        let c = &sim.cur.critters[piece.slot];
        let t = (c.clock as f32 + alpha) / sim::TICK_HZ as f32;
        transform.translation = piece.from + piece.to * t + Vec3::Y * -9.0 * t * t;
        transform.rotation = Quat::from_rotation_z(piece.spin * t);
    }
}

fn point(p: sim::V3) -> Vec3 {
    Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}
