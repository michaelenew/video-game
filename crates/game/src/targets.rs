//! **The targets of the challenge courses, drawn** (`sim::targets`).
//!
//! Every target is a board turned to the camera: its shape and colour are the
//! click it asks for next (`look::targets`), the glyph on it that click's
//! weapon. A thick white rim is "held"; wings, "in the air"; a chevron under
//! it, "leaving the floor". Under the board, a pip a blow, each in the shape
//! and colour of the blow it wants; a mending one has a bar that runs out as
//! it closes up. A wrong blow shakes it and swells its glyph; a right one
//! that breaks it bursts it.
//!
//! All of it is read from the snapshot: what is left, the shake, the frames
//! since it stood up or broke.

use bevy::prelude::*;
use sim::critter::{MAX_CRITTERS, flag, is};
use sim::targets::{Click, Mark, Target, Use};

use crate::{MainCamera, Sim};

/// Frames a burst lasts, and a target takes to stand up.
const BURST: u16 = 26;
const UP: u16 = 8;
const SHARDS: usize = 10;

pub struct TargetsPlugin;

impl Plugin for TargetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, place.after(crate::drive_camera));
    }
}

/// The colours a piece can be.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Paint {
    Left,
    Middle,
    Right,
    Straw,
    Ink,
    White,
    Dark,
}

impl Paint {
    const ALL: [Paint; 7] = [
        Paint::Left,
        Paint::Middle,
        Paint::Right,
        Paint::Straw,
        Paint::Ink,
        Paint::White,
        Paint::Dark,
    ];

    fn of(click: Option<Click>) -> Paint {
        match click {
            Some(Click::Left) => Paint::Left,
            Some(Click::Middle) => Paint::Middle,
            Some(Click::Right) => Paint::Right,
            None => Paint::Straw,
        }
    }

    fn rgb(self) -> [f32; 3] {
        use look::targets as t;
        match self {
            Paint::Left => t::board(Some(Click::Left)),
            Paint::Middle => t::board(Some(Click::Middle)),
            Paint::Right => t::board(Some(Click::Right)),
            Paint::Straw => t::board(None),
            Paint::Ink => t::INK,
            Paint::White => t::WHITE,
            Paint::Dark => t::DARK,
        }
    }
}

#[derive(Resource)]
struct Kit {
    cube: Handle<Mesh>,
    /// A round slab, its faces toward `z`, one across.
    disc: Handle<Mesh>,
    octagon: Handle<Mesh>,
    paints: [Handle<StandardMaterial>; 7],
}

impl Kit {
    fn paint(&self, p: Paint) -> Handle<StandardMaterial> {
        self.paints[p as usize].clone()
    }
}

/// What a drawn target was built for: rebuilt when this changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Face {
    course: usize,
    left: i16,
    broken: bool,
}

#[derive(Component)]
struct Drawn(usize);

/// The part that is turned to the camera.
#[derive(Component)]
struct Turned;

/// The glyph, which swells when it is answered wrong.
#[derive(Component)]
struct Glyph(usize);

/// A mending one's bar, one wide when full.
#[derive(Component)]
struct MendBar(usize);

#[derive(Component)]
struct Shard {
    slot: usize,
    k: usize,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let disc = meshes.add(
        Mesh::from(Cylinder::new(0.5, 1.0).mesh().resolution(32)).rotated_by(flat),
    );
    let octagon = meshes.add(
        Mesh::from(Cylinder::new(0.5, 1.0).mesh().resolution(8)).rotated_by(flat),
    );
    let paints = Paint::ALL.map(|p| {
        let [r, g, b] = p.rgb();
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            unlit: true,
            ..default()
        })
    });
    // One of each, hidden, so that every pipeline is asked for while the game
    // is starting (`warm`).
    for mesh in [&cube, &disc, &octagon] {
        for paint in &paints {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Visibility::Hidden,
            ));
        }
    }
    commands.insert_resource(Kit {
        cube,
        disc,
        octagon,
        paints,
    });
}

/// A slab of `mesh` in `paint`: `size` wide, tall and deep, at `at`, turned
/// `turn` in the face.
fn slab(
    kit: &Kit,
    mesh: &Handle<Mesh>,
    paint: Paint,
    at: Vec3,
    size: Vec3,
    turn: f32,
) -> (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform) {
    (
        Mesh3d(mesh.clone()),
        MeshMaterial3d(kit.paint(paint)),
        Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_z(turn))
            .with_scale(size),
    )
}

const EIGHTH: f32 = std::f32::consts::FRAC_PI_4;

/// The board's shape for a click: a diamond, a square, a disc, an octagon,
/// `d` across.
fn shape(
    kit: &Kit,
    click: Option<Click>,
    paint: Paint,
    at: Vec3,
    d: f32,
    deep: f32,
) -> (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform) {
    match click {
        Some(Click::Left) => slab(
            kit,
            &kit.cube,
            paint,
            at,
            Vec3::new(d * 0.82, d * 0.82, deep),
            EIGHTH,
        ),
        Some(Click::Middle) => slab(
            kit,
            &kit.cube,
            paint,
            at,
            Vec3::new(d * 0.90, d * 0.90, deep),
            0.0,
        ),
        Some(Click::Right) => slab(kit, &kit.disc, paint, at, Vec3::new(d, d, deep), 0.0),
        None => slab(kit, &kit.octagon, paint, at, Vec3::new(d, d, deep), 0.0),
    }
}

/// The weapon, in ink, on a board one across.
fn glyph(kit: &Kit, on: &mut ChildSpawnerCommands, click: Option<Click>) {
    let ink = |on: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, turn: f32| {
        on.spawn(slab(
            kit,
            &kit.cube,
            Paint::Ink,
            Vec3::new(x, y, 0.0),
            Vec3::new(w, h, 0.04),
            turn,
        ));
    };
    match click {
        // A sword, on the diagonal: blade, point, guard, grip.
        Some(Click::Left) => {
            let (s, c) = EIGHTH.sin_cos();
            let along = |d: f32| (d * s, d * c);
            let (x, y) = along(0.06);
            ink(on, x, y, 0.11, 0.48, -EIGHTH);
            let (x, y) = along(0.30);
            ink(on, x, y, 0.078, 0.078, 0.0);
            let (x, y) = along(-0.20);
            ink(on, x, y, 0.32, 0.08, -EIGHTH);
            let (x, y) = along(-0.30);
            ink(on, x, y, 0.09, 0.15, -EIGHTH);
        }
        // A hammer: a broad head on a haft.
        Some(Click::Middle) => {
            ink(on, 0.0, 0.17, 0.60, 0.27, 0.0);
            ink(on, 0.0, -0.17, 0.12, 0.44, 0.0);
        }
        // A spear: a long shaft and a leaf of a point.
        Some(Click::Right) => {
            ink(on, 0.0, -0.09, 0.075, 0.60, 0.0);
            ink(on, 0.0, 0.23, 0.20, 0.20, EIGHTH);
        }
        None => {}
    }
}

/// Everything a standing target is made of, under its turned root.
fn build(kit: &Kit, face: &mut ChildSpawnerCommands, slot: usize, target: &Target, left: i16) {
    let mark: Mark = target.asks(left);
    let (w, h) = (target.size[0] as f32 / 100.0, target.size[1] as f32 / 100.0);
    let d = (w.max(h * 0.75)).max(0.62) * 1.05;
    let mid = Vec3::new(0.0, h * 0.5, 0.0);
    let paint = Paint::of(mark.click);
    if mark.using == Use::Held {
        // A thick rim: held.
        face.spawn(shape(
            kit,
            mark.click,
            Paint::White,
            mid - Vec3::Z * 0.05,
            d * 1.42,
            0.05,
        ));
        face.spawn(shape(
            kit,
            mark.click,
            Paint::Ink,
            mid - Vec3::Z * 0.03,
            d * 1.20,
            0.05,
        ));
    } else {
        face.spawn(shape(
            kit,
            mark.click,
            Paint::Ink,
            mid - Vec3::Z * 0.03,
            d * 1.10,
            0.05,
        ));
    }
    face.spawn(shape(kit, mark.click, paint, mid, d, 0.07));
    face.spawn((
        Glyph(slot),
        Transform::from_translation(mid + Vec3::Z * 0.06).with_scale(Vec3::new(d, d, 1.0)),
        Visibility::default(),
    ))
    .with_children(|g| glyph(kit, g, mark.click));
    match mark.using {
        // Wings: in the air.
        Use::Air => {
            for side in [-1.0f32, 1.0] {
                for (k, len) in [(0.0f32, 0.52f32), (1.0, 0.40), (2.0, 0.28)] {
                    face.spawn(slab(
                        kit,
                        &kit.cube,
                        Paint::White,
                        mid + Vec3::new(
                            side * d * (0.62 + len * 0.5),
                            d * (0.22 - k * 0.17),
                            0.0,
                        ),
                        Vec3::new(d * len, d * 0.10, 0.04),
                        side * 0.35,
                    ));
                }
            }
        }
        // Chevrons under it: up, off the floor.
        Use::Takeoff => {
            for k in [0.0f32, 1.0] {
                for side in [-1.0f32, 1.0] {
                    face.spawn(slab(
                        kit,
                        &kit.cube,
                        Paint::White,
                        mid + Vec3::new(side * d * 0.2, -d * (0.80 + k * 0.28), 0.03),
                        Vec3::new(d * 0.52, d * 0.13, 0.04),
                        -side * EIGHTH * 0.8,
                    ));
                }
            }
        }
        _ => {}
    }
    // A pip a blow, over the board: what is left, and what each wants.
    if target.blows > 1 {
        let n = target.blows as usize;
        let done = n - (left.max(0) as usize).min(n);
        let step = d * 0.38;
        for k in 0..n {
            let at = mid
                + Vec3::new(
                    (k as f32 - (n as f32 - 1.0) * 0.5) * step,
                    d * 0.93,
                    0.02,
                );
            let asks = target.asks(target.blows as i16 - k as i16);
            face.spawn(shape(kit, asks.click, Paint::Ink, at, d * 0.36, 0.03));
            let fill = if k < done {
                Paint::Dark
            } else {
                Paint::of(asks.click)
            };
            face.spawn(shape(kit, asks.click, fill, at + Vec3::Z * 0.02, d * 0.27, 0.04));
        }
    }
    if target.mend > 0 {
        let at = mid + Vec3::new(0.0, d * 1.2, 0.02);
        face.spawn(slab(
            kit,
            &kit.cube,
            Paint::Ink,
            at,
            Vec3::new(d * 1.2, d * 0.14, 0.03),
            0.0,
        ));
        face.spawn((
            MendBar(slot),
            slab(
                kit,
                &kit.cube,
                Paint::White,
                at + Vec3::Z * 0.03,
                Vec3::new(d * 1.12, d * 0.08, 0.03),
                0.0,
            ),
        ));
    }
}

#[allow(clippy::type_complexity)]
fn place(
    mut commands: Commands,
    sim: Res<Sim>,
    kit: Option<Res<Kit>>,
    cameras: Query<&GlobalTransform, With<MainCamera>>,
    mut roots: Query<(Entity, &Drawn, &mut Transform), Without<Glyph>>,
    mut turned: Query<
        (&ChildOf, &mut Transform),
        (With<Turned>, Without<Drawn>, Without<Glyph>),
    >,
    mut glyphs: Query<(&Glyph, &mut Transform), (Without<Drawn>, Without<Turned>)>,
    mut bars: Query<(&MendBar, &mut Transform), (Without<Drawn>, Without<Turned>, Without<Glyph>)>,
    mut shards: Query<
        (&Shard, &mut Transform),
        (
            Without<Drawn>,
            Without<Turned>,
            Without<Glyph>,
            Without<MendBar>,
        ),
    >,
    mut faces: Local<[Option<Face>; MAX_CRITTERS]>,
) {
    let Some(kit) = kit else { return };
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
    for i in 0..MAX_CRITTERS {
        if faces[i] == want[i] {
            continue;
        }
        faces[i] = want[i];
        let (Some(face), Some(s)) = (want[i], standing) else {
            continue;
        };
        let c = &sim.cur.critters[i];
        let Some(target) = s.course.targets.get(c.role as usize) else {
            continue;
        };
        let foot = point(c.pos);
        let h = target.size[1] as f32 / 100.0;
        let d = (target.size[0] as f32 / 100.0).max(h * 0.75).max(0.62) * 1.05;
        commands
            .spawn((Drawn(i), Transform::from_translation(foot), Visibility::default()))
            .with_children(|root| {
                if face.broken {
                    let click = target.asks(1).click;
                    for k in 0..SHARDS {
                        let paint = if k % 3 == 0 {
                            Paint::White
                        } else {
                            Paint::of(click)
                        };
                        root.spawn((
                            Shard { slot: i, k },
                            slab(
                                &kit,
                                &kit.cube,
                                paint,
                                Vec3::new(0.0, h * 0.5, 0.0),
                                Vec3::splat(d * 0.25),
                                k as f32,
                            ),
                        ));
                    }
                    return;
                }
                // The stake under it, or, hanging, its shadow on the floor.
                if foot.y < 0.3 {
                    root.spawn(slab(
                        &kit,
                        &kit.cube,
                        Paint::Dark,
                        Vec3::new(0.0, h * 0.25 - 0.2, 0.0),
                        Vec3::new(0.09, h * 0.5 + 0.4, 0.09),
                        0.0,
                    ));
                } else {
                    let mut shadow = slab(
                        &kit,
                        &kit.disc,
                        Paint::Dark,
                        Vec3::new(0.0, 0.03 - foot.y, 0.0),
                        Vec3::new(d * 0.8, d * 0.8, 0.02),
                        0.0,
                    );
                    shadow.2.rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
                    root.spawn(shadow);
                }
                root.spawn((Turned, Transform::default(), Visibility::default()))
                    .with_children(|f| build(&kit, f, i, target, face.left));
            });
    }

    // What moves: turned to the eye, standing up, shaken, closing, bursting.
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    for (_, drawn, mut transform) in &mut roots {
        let c = &sim.cur.critters[drawn.0];
        let mut at = point(c.pos);
        let shake = c.perch[2];
        if shake > 0 && c.state != is::DEAD {
            let k = shake as f32 / sim::tuning::target_shake() as f32;
            let side = (eye - at).cross(Vec3::Y).normalize_or_zero();
            at += side * ((shake as f32 * 1.9).sin() * 0.22 * k);
        }
        transform.translation = at;
        let up = if c.state == is::DEAD {
            1.0
        } else {
            (c.clock.min(UP) as f32 / UP as f32).max(0.05)
        };
        transform.scale = Vec3::new(1.0, up, 1.0);
    }
    for (parent, mut transform) in &mut turned {
        if let Ok((_, _, root)) = roots.get(parent.parent()) {
            let to = eye - root.translation;
            transform.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
        }
    }
    for (glyph, mut transform) in &mut glyphs {
        let c = &sim.cur.critters[glyph.0];
        let k = c.perch[2].max(0) as f32 / sim::tuning::target_shake() as f32;
        let Some(target) = standing.and_then(|s| s.course.targets.get(c.role as usize)) else {
            continue;
        };
        let h = target.size[1] as f32 / 100.0;
        let d = (target.size[0] as f32 / 100.0).max(h * 0.75).max(0.62) * 1.05;
        let swell = d * (1.0 + 0.7 * k);
        transform.scale = Vec3::new(swell, swell, 1.0 + 4.0 * k);
    }
    for (bar, mut transform) in &mut bars {
        let c = &sim.cur.critters[bar.0];
        let Some(target) = standing.and_then(|s| s.course.targets.get(c.role as usize)) else {
            continue;
        };
        let h = target.size[1] as f32 / 100.0;
        let d = (target.size[0] as f32 / 100.0).max(h * 0.75).max(0.62) * 1.05;
        let full = c.health >= target.blows as i16;
        let share = if full {
            1.0
        } else {
            c.timer as f32 / target.mend.max(1) as f32
        };
        transform.scale.x = d * 1.12 * share;
        transform.translation.x = -d * 1.12 * (1.0 - share) * 0.5;
    }
    for (shard, mut transform) in &mut shards {
        let c = &sim.cur.critters[shard.slot];
        let Some(target) = standing.and_then(|s| s.course.targets.get(c.role as usize)) else {
            continue;
        };
        let h = target.size[1] as f32 / 100.0;
        let d = (target.size[0] as f32 / 100.0).max(h * 0.75).max(0.62) * 1.05;
        let t = (c.clock as f32 + sim.clock.alpha()) / sim::TICK_HZ as f32;
        let angle = shard.k as f32 / SHARDS as f32 * std::f32::consts::TAU;
        let speed = 4.0 + (shard.k % 4) as f32;
        let out = Vec3::new(
            angle.cos() * speed * t,
            angle.sin() * speed * t + 2.0 * t - 9.0 * t * t,
            (angle * 3.0).sin() * speed * 0.6 * t,
        );
        transform.translation = Vec3::new(0.0, h * 0.5, 0.0) + out;
        transform.rotation = Quat::from_rotation_z(angle + t * 14.0);
        transform.scale = Vec3::splat(d * 0.26 * (1.0 - c.clock as f32 / BURST as f32).max(0.0));
    }
}

fn point(p: sim::V3) -> Vec3 {
    Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}
