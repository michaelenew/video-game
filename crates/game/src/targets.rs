//! **The targets of the challenge courses, drawn** (`sim::targets`). This
//! draws what the course's table and the critter say and decides nothing.
//!
//! **A target wears a face for each blow left**: the mouse with the asked
//! button lit, on a board whose edge and colour say the button again
//! (`look::targets`); an arrow for "leaving the floor", a heavy ring for
//! "held". One big face is the next blow. Nothing overlaps another:
//!
//! - **In order** and **mending**: the later ones are small whole faces side
//!   by side on a crossbar over the big one, the nearest first from the left.
//!   When a blow counts the big one breaks off, the first small one drops into
//!   its place and grows, and the row closes up.
//! - **Heavy**: one face on a squat barrel of pale wood, and the blows left
//!   are thick iron bands round it, one bursting at each blow.
//! - A mending one stands on a fat green coil, which sinks as its time runs
//!   out. A hung one has a paper balloon over it and a shadow.
//!
//! The target's own box is what a blow meets, and all of it is inside (the
//! balloon apart, thin-strung, pale and plainly no target). The whole is
//! turned to the eye, so it reads from any side.
//!
//! **All that moves is read from the snapshot**, so a rollback corrects
//! itself: a blow that counted is `health` short of whole with `slot` still
//! running, which is also the clock of the break-off; the last one is `DEAD`
//! and `clock`; a wrong one `perch`; a new wave `clock`.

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
/// The most blows shown, as faces or bands.
const STACK: usize = 4;
/// A small face, waiting on the crossbar, and the coil under a mending one
/// (metres).
const SMALL: f32 = 0.38;
const COIL_TALL: f32 = 0.34;
/// Where a heavy one's bands lie, bottom first, as shares of its height: the
/// top one bursts first.
const BANDS: [f32; STACK] = [0.09, 0.747, 0.907, 0.25];
/// The most a face leans back to meet an eye above it (radians).
const LEAN: f32 = 0.95;

pub struct TargetsPlugin;

impl Plugin for TargetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            // Built and then posed in the same frame, so that no picture has
            // a new face unturned.
            .add_systems(Update, (rebuild, pose).chain().after(crate::drive_camera));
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
    /// An iron hoop, one across and one tall about the origin, whole and in
    /// halves.
    band: Handle<Mesh>,
    band_halves: [Handle<Mesh>; 2],
    /// The same bands as seen from over the barrel, on its lid.
    lid: Handle<Mesh>,
    coil: Handle<Mesh>,
    rod: Handle<Mesh>,
    balloon: Handle<Mesh>,
    shadow: Handle<Mesh>,
    /// Unlit, for faces, seen from the front only; unlit both sides, for all
    /// else that must read at a distance; lit, for what holds them up.
    face: Handle<StandardMaterial>,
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

/// A face, where it is and how big; where it was before the blow that just
/// counted; and whether it is the next, which swells at a wrong blow.
#[derive(Component)]
struct Board {
    slot: usize,
    from: (Vec3, f32),
    to: (Vec3, f32),
    next: bool,
}

/// What stands on a mending one's coil, and drops and bobs with it.
#[derive(Component)]
struct Ride(usize);

/// A mending one's coil.
#[derive(Component)]
struct Coil(usize);

/// A large piece broken off: which way it goes and how it tumbles. Timed by
/// the last blow (`clock`) or by a counted one (`slot`).
#[derive(Component)]
struct Piece {
    slot: usize,
    last: bool,
    from: Vec3,
    size: Vec3,
    to: Vec3,
    spin: f32,
    /// A face's half, which leans with the faces.
    face: bool,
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

/// An iron hoop round the upright, from `from` to `to` turns.
fn hoop(from: f32, to: f32) -> Mesh {
    const STEPS: u32 = 24;
    let (mut at, mut normal, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=STEPS {
        let a = TAU * (from + (to - from) * i as f32 / STEPS as f32);
        let (x, z) = (a.cos() * 0.5, a.sin() * 0.5);
        for y in [-0.5f32, 0.5] {
            at.push([x, y, z]);
            normal.push([x * 2.0, 0.0, z * 2.0]);
        }
    }
    for i in 0..STEPS {
        let k = i * 2;
        index.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
    }
    let colour = vec![srgb(paint::IRON); at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(index))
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
    let barrel = meshes.add(solid(
        tube(),
        paint::PALE_WOOD,
        up(0.5),
        still,
        Vec3::new(1.0, 1.0, 1.0),
    ));
    let band = meshes.add(hoop(0.0, 1.0));
    // The near half breaks left and right.
    let band_halves = [meshes.add(hoop(0.25, 0.75)), meshes.add(hoop(-0.25, 0.25))];
    let lid = meshes.add(ring(paint::IRON, 0.0, 1.0, 0.045));
    // Three fat turns, set a little askew, so it is a spring and not a drum.
    let coil = meshes.add(joined(
        [
            (0.17, 0.09, paint::COIL),
            (0.50, -0.09, paint::COIL_DEEP),
            (0.83, 0.09, paint::COIL),
        ]
        .into_iter()
        .map(|(y, tilt, colour)| {
            ring(colour, 0.0, 1.0, 0.15).transformed_by(
                Transform::from_translation(up(y)).with_rotation(Quat::from_rotation_z(tilt)),
            )
        })
        .collect(),
    ));
    let rod = meshes.add(solid(tube(), paint::TIMBER, up(0.5), still, Vec3::ONE));
    let balloon = meshes.add(joined(vec![
        solid(
            ball(),
            paint::PAPER,
            up(0.0),
            still,
            Vec3::new(0.5, 0.6, 0.5),
        ),
        solid(
            tube(),
            paint::TWINE,
            up(-0.31),
            still,
            Vec3::new(0.14, 0.06, 0.14),
        ),
    ]));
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
    // A face passed by the camera is gone, not a black disc in its way.
    let face_paint = materials.add(StandardMaterial {
        unlit: true,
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
        band_halves,
        lid,
        coil,
        rod,
        balloon,
        shadow,
        face: face_paint,
        flat: flat_paint,
        solid: solid_paint,
    };
    // One of each, hidden, so that every pipeline is asked for while the game
    // is starting (`warm`).
    for (mesh, material) in [
        (&kit.faces[0][0][0], &kit.face),
        (&kit.shadow, &kit.flat),
        (&kit.post, &kit.solid),
    ] {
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    One,
    Row,
    Heavy,
}

fn sort(t: &Target) -> Sort {
    if t.blows <= 1 {
        Sort::One
    } else if t.mend > 0 || t.in_order() {
        Sort::Row
    } else {
        Sort::Heavy
    }
}

/// How a target is laid out: its big face's width and the height of its
/// middle over the foot, how far in front of the middle it stands, a small
/// face's width and the coil's height.
struct Lay {
    d: f32,
    mid: f32,
    fore: f32,
    small: f32,
    coil: f32,
}

fn lay(t: &Target) -> Lay {
    let (w, h) = (t.size[0] as f32 / 100.0, t.size[1] as f32 / 100.0);
    let mut l = Lay {
        d: w.min(h),
        mid: 0.0,
        fore: w * 0.2,
        small: 0.0,
        coil: 0.0,
    };
    match sort(t) {
        Sort::One => l.mid = h - l.d * 0.5,
        Sort::Row => {
            let others = (t.blows as usize).clamp(2, STACK) - 1;
            l.small = SMALL.min(w / others as f32);
            l.coil = if t.mend > 0 { COIL_TALL } else { 0.0 };
            let room = h - l.small - 0.02;
            l.d = (w * 0.78).min(room - l.coil);
            l.mid = if t.mend > 0 {
                l.coil + l.d * 0.5
            } else {
                room - l.d * 0.5
            };
        }
        Sort::Heavy => {
            l.d = (w * 0.8).min(h * 0.53);
            l.mid = h * 0.413;
            l.fore = w * 0.5 + 0.01;
        }
    }
    l
}

/// Where the `j`th face after the next one waits, of `later` of them, and how
/// wide it is.
fn waiting(t: &Target, l: &Lay, j: usize, later: usize) -> (Vec3, f32) {
    let h = t.size[1] as f32 / 100.0;
    let x = (j as f32 - (later as f32 + 1.0) * 0.5) * l.small;
    (Vec3::new(x, h - l.small * 0.5, l.fore), l.small * 0.96)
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

fn part(
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    at: Transform,
) -> (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform) {
    (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), at)
}

/// The two halves of the face asking `mark`, flying off.
fn halves(
    kit: &Kit,
    on: &mut ChildSpawnerCommands,
    slot: usize,
    mark: Mark,
    from: Vec3,
    d: f32,
    last: bool,
) {
    let Some(c) = mark.click else { return };
    // In front of what takes its place.
    let from = from + Vec3::Z * 0.05;
    for (i, side) in [(0, -1.0f32), (1, 1.0)] {
        let piece = Piece {
            slot,
            last,
            from,
            size: Vec3::new(d, d, 1.0),
            to: Vec3::new(side * 3.2, 2.2, 0.6),
            spin: -side * 7.0,
            face: true,
        };
        let at = sized(from, piece.size);
        on.spawn((piece, part(&kit.halves[c as usize][i], &kit.face, at)));
    }
}

/// The two near halves of a heavy one's hoop at `y`, flying off.
fn burst_band(
    kit: &Kit,
    on: &mut ChildSpawnerCommands,
    slot: usize,
    t: &Target,
    y: f32,
    last: bool,
) {
    let (w, h) = (t.size[0] as f32 / 100.0, t.size[1] as f32 / 100.0);
    for (i, side) in [(0, -1.0f32), (1, 1.0)] {
        let piece = Piece {
            slot,
            last,
            from: Vec3::Y * y,
            size: Vec3::new(w, h * 0.08, w),
            to: Vec3::new(side * 3.0, 1.2, 0.8),
            spin: -side * 4.0,
            face: false,
        };
        let at = sized(piece.from, piece.size);
        on.spawn((piece, part(&kit.band_halves[i], &kit.flat, at)));
    }
}

/// Everything a standing target is made of, under its turned root.
#[allow(clippy::too_many_arguments)]
fn build(
    kit: &Kit,
    on: &mut ChildSpawnerCommands,
    slot: usize,
    t: &Target,
    left: i16,
    height: f32,
    struck: bool,
) {
    let (w, h) = (t.size[0] as f32 / 100.0, t.size[1] as f32 / 100.0);
    let l = lay(t);
    let sort = sort(t);
    let hung = height > 1.0;
    let n = (left.max(0) as usize).min(STACK);
    if t.asks(left).click.is_none() {
        on.spawn(part(
            &kit.straw,
            &kit.solid,
            sized(Vec3::ZERO, Vec3::new(w, h, w)),
        ));
        return;
    }
    if sort == Sort::Heavy {
        let barrel = sized(Vec3::ZERO, Vec3::new(w * 0.9, h * 0.97, w * 0.9));
        on.spawn(part(&kit.barrel, &kit.solid, barrel));
        for (k, &y) in BANDS.iter().enumerate().take(n) {
            // A ring a blow on the lid too, for a runner looking down.
            let across = w * (0.78 - 0.25 * k as f32);
            let lid = sized(Vec3::Y * (h * 0.975), Vec3::new(across, 0.3, across));
            on.spawn(part(&kit.lid, &kit.flat, lid));
            let band = sized(Vec3::Y * (y * h), Vec3::new(w * 0.98, h * 0.08, w * 0.98));
            on.spawn(part(&kit.band, &kit.flat, band));
        }
        if struck && n < STACK {
            burst_band(kit, on, slot, t, BANDS[n] * h, false);
        }
    } else if t.mend > 0 {
        let coil = sized(Vec3::ZERO, Vec3::new(w * 0.72, l.coil, w * 0.72));
        on.spawn((Coil(slot), part(&kit.coil, &kit.flat, coil)));
    } else if !hung {
        // Down to the floor, under one that stands a little over it.
        on.spawn(part(
            &kit.post,
            &kit.solid,
            sized(Vec3::Y * -height, Vec3::new(0.2, l.mid + height, 0.2)),
        ));
    }
    if hung {
        let balloon = h + 0.85;
        on.spawn(part(
            &kit.rod,
            &kit.flat,
            sized(Vec3::Y * h, Vec3::new(0.05, balloon - 0.3 - h, 0.05)),
        ));
        on.spawn(part(
            &kit.balloon,
            &kit.flat,
            sized(Vec3::Y * balloon, Vec3::ONE),
        ));
    }
    let next = Vec3::new(0.0, l.mid, l.fore);
    on.spawn((Ride(slot), Transform::default(), Visibility::default()))
        .with_children(|on| {
            let board = |on: &mut ChildSpawnerCommands, mark, from, to, next| {
                if let Some(mesh) = face_mesh(kit, mark) {
                    let b = Board {
                        slot,
                        from,
                        to,
                        next,
                    };
                    let (at, d): (Vec3, f32) = if struck { from } else { to };
                    on.spawn((b, part(&mesh, &kit.face, sized(at, Vec3::new(d, d, 1.0)))));
                }
            };
            if sort != Sort::Row {
                board(on, t.asks(left), (next, l.d), (next, l.d), true);
                return;
            }
            let later = n.saturating_sub(1);
            // It drops from the head of the row as it was, and the row closes.
            let from = if struck {
                waiting(t, &l, 1, later + 1)
            } else {
                (next, l.d)
            };
            board(on, t.asks(left), from, (next, l.d), true);
            for j in 1..=later {
                let to = waiting(t, &l, j, later);
                let from = if struck {
                    waiting(t, &l, j + 1, later + 1)
                } else {
                    to
                };
                board(on, t.asks(left - j as i16), from, to, false);
            }
            if later > 0 {
                let y = h - l.small * 0.5;
                let span = (later - 1) as f32 * l.small;
                let stem = l.mid + l.d * 0.3;
                on.spawn(part(
                    &kit.rod,
                    &kit.solid,
                    sized(
                        Vec3::new(0.0, stem, l.fore - 0.05),
                        Vec3::new(0.07, y - stem, 0.07),
                    ),
                ));
                on.spawn(part(
                    &kit.rod,
                    &kit.solid,
                    sized(Vec3::ZERO, Vec3::new(0.07, span + l.small * 0.5, 0.07))
                        .with_rotation(Quat::from_rotation_z(-FRAC_PI_2))
                        .with_translation(Vec3::new(
                            -(span + l.small * 0.5) * 0.5,
                            y,
                            l.fore - 0.05,
                        )),
                ));
            }
            if struck {
                halves(kit, on, slot, t.asks(left + 1), next, l.d, false);
            }
        });
}

/// A broken one: its face in two halves, and what held it, falling.
fn burst(kit: &Kit, on: &mut ChildSpawnerCommands, slot: usize, t: &Target) {
    let l = lay(t);
    let mid = Vec3::new(0.0, l.mid, l.fore);
    let falling = |from, size, to, spin| Piece {
        slot,
        last: true,
        from,
        size,
        to,
        spin,
        face: false,
    };
    let Some(mark) = Some(t.asks(1)).filter(|m| m.click.is_some()) else {
        for side in [-1.0f32, 1.0] {
            let size = Vec3::new(l.d, l.d * 0.7, l.d);
            let piece = falling(
                mid * 0.5,
                size,
                Vec3::new(side * 2.2, 2.0, 0.0),
                side * -2.5,
            );
            on.spawn((piece, part(&kit.straw, &kit.solid, sized(mid * 0.5, size))));
        }
        return;
    };
    halves(kit, on, slot, mark, mid, l.d, true);
    if sort(t) == Sort::Heavy {
        burst_band(kit, on, slot, t, BANDS[0] * t.size[1] as f32 / 100.0, true);
    } else {
        let size = Vec3::new(0.2, l.mid * 0.8, 0.2);
        let piece = falling(Vec3::ZERO, size, Vec3::new(0.4, 1.0, -1.0), 3.0);
        on.spawn((piece, part(&kit.post, &kit.solid, sized(Vec3::ZERO, size))));
    }
}

/// The table a critter's number is read in: the row's, or the course's.
fn table(shown: &Shown, course: &'static Course) -> &'static [Target] {
    shown.0.unwrap_or(course.targets)
}

fn rebuild(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    shown: Option<Res<Shown>>,
    roots: Query<(Entity, &Drawn)>,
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
    for (entity, drawn) in &roots {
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
        let c = &sim.cur.critters[i];
        let foot = point(c.pos);
        // A blow that counted, still in its gap: it is seen breaking off.
        let struck = c.slot > 0 && c.health < target.blows as i16;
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
                            build(&kit, on, i, target, face.left, foot.y, struck);
                        }
                    });
            });
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn pose(
    sim: Res<Sim>,
    shown: Option<Res<Shown>>,
    cameras: Query<&GlobalTransform, With<MainCamera>>,
    mut roots: Query<(&Drawn, &mut Transform)>,
    mut turned: Query<(&ChildOf, &mut Transform), (With<Turned>, Without<Drawn>)>,
    mut boards: Query<(&Board, &mut Transform), (Without<Drawn>, Without<Turned>)>,
    mut rides: Query<(&Ride, &mut Transform), (Without<Drawn>, Without<Turned>, Without<Board>)>,
    mut coils: Query<
        (&Coil, &mut Transform),
        (
            Without<Drawn>,
            Without<Turned>,
            Without<Board>,
            Without<Ride>,
        ),
    >,
    mut pieces: Query<
        (&Piece, &mut Transform),
        (
            Without<Drawn>,
            Without<Turned>,
            Without<Board>,
            Without<Ride>,
            Without<Coil>,
        ),
    >,
) {
    let Some(shown) = shown else {
        return;
    };
    // What moves: turned to the eye, standing up, shaken, closing, falling.
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let standing = sim.cur.standing_course();
    let target_of = |slot: usize| {
        let role = sim.cur.critters[slot].role as usize;
        standing.and_then(|s| table(&shown, s.course).get(role))
    };
    let alpha = sim.clock.alpha();
    for (drawn, mut transform) in &mut roots {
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
        if let Ok((_, root)) = roots.get(parent.parent()) {
            let to = eye - root.translation;
            transform.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
        }
    }
    let gap = sim::tuning::target_blow_gap() as f32;
    // How far through the gap after a counted blow, nought to one.
    let since = |slot: usize| {
        let left = sim.cur.critters[slot].slot as f32;
        if left > 0.0 {
            ((gap - left + alpha) / gap).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    // How far a face leans back to meet the eye: seen from above, it is still
    // a face.
    let lean = |slot: usize| {
        let Some(target) = target_of(slot) else {
            return 0.0;
        };
        let l = lay(target);
        let to = eye - point(sim.cur.critters[slot].pos) - Vec3::Y * l.mid;
        to.y.atan2((to.xz().length() - l.fore).max(0.0))
            .clamp(0.0, LEAN)
    };
    for (board, mut transform) in &mut boards {
        // Falls: slow off the bar, fast home.
        let t = since(board.slot).powi(2);
        let at = board.from.0.lerp(board.to.0, t);
        let mut d = board.from.1 + (board.to.1 - board.from.1) * t;
        let c = &sim.cur.critters[board.slot];
        if board.next {
            // Once, as it is answered wrong.
            let k = c.perch[2].max(0) as f32 / sim::tuning::target_shake() as f32;
            d *= 1.0 + 0.3 * (k * TAU * 0.5).sin().max(0.0);
        }
        let tilt = lean(board.slot);
        // Out from a barrel by as much as its top leans back into it.
        let out = match target_of(board.slot).map(sort) {
            Some(Sort::Heavy) => d * 0.5 * tilt.sin(),
            _ => 0.0,
        };
        transform.translation = at + Vec3::Z * out;
        transform.rotation = Quat::from_rotation_x(-tilt);
        transform.scale = Vec3::new(d, d, 1.0);
    }
    // How much of a mending one's coil stands, and its bob, from the clock.
    let coil = |slot: usize| {
        let c = &sim.cur.critters[slot];
        let Some(target) = target_of(slot).filter(|t| t.mend > 0) else {
            return (0.0, 0.0);
        };
        let share = if c.health >= target.blows as i16 {
            1.0
        } else {
            (c.timer as f32 / target.mend as f32).clamp(0.05, 1.0)
        };
        let bob = 0.025 * ((c.clock as f32 + alpha) * 0.16).sin() - 0.025;
        (lay(target).coil * share + bob, lay(target).coil)
    };
    for (ride, mut transform) in &mut rides {
        let (stands, whole) = coil(ride.0);
        transform.translation.y = stands - whole;
    }
    for (c, mut transform) in &mut coils {
        transform.scale.y = coil(c.0).0.max(0.02);
    }
    for (piece, mut transform) in &mut pieces {
        let c = &sim.cur.critters[piece.slot];
        // Of the last blow, by the clock; of a counted one, for its gap.
        let (frames, over) = if piece.last {
            (c.clock as f32 + alpha, false)
        } else {
            (since(piece.slot) * gap, c.slot == 0)
        };
        let t = frames / sim::TICK_HZ as f32;
        transform.translation = piece.from + piece.to * t + Vec3::Y * -9.0 * t * t;
        let tilt = if piece.face { lean(piece.slot) } else { 0.0 };
        transform.rotation = Quat::from_rotation_x(-tilt) * Quat::from_rotation_z(piece.spin * t);
        transform.scale = if over { Vec3::ZERO } else { piece.size };
    }
}

fn point(p: sim::V3) -> Vec3 {
    Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}
