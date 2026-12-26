//! **The Thorns**, drawn: the Blood mage's ability.
//!
//! Thin threads of dark red lift off the wound, against gravity, to her raised
//! hand and wind down her arm. Her fist shuts and every one of them hangs
//! still. Her wrist turns and they are drawn back into the wound in a few
//! frames, and thorns drive up out of the inside of the body: hard, ridged,
//! forking, tapering to a point, in quick steps.
//!
//! **Where it is and when is the simulation's** (`sim::thorns`): the wound,
//! carried with its body, how big the body is there, the frame her fist
//! closes, the frame of each step of the burst. Everything here is a function
//! of the effect's age; her hand and elbow are read off the pose.
//!
//! The colour is hers alone. Nothing is see-through: a thread thins to
//! nothing, a thorn goes back into the body.

use bevy::asset::RenderAssetUsages;
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::view::NoFrustumCulling;
use sim::effects::{Effect, EffectKind};
use sim::thorns::{Body, STEPS};

use crate::shapes::hash01;
use crate::{Hands, Sim, Torsos, fx3};

pub struct ThornsPlugin;

impl Plugin for ThornsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn)
            // After the posing pass, which says where her hand is.
            .add_systems(PostUpdate, (threads, spikes));
    }
}

/// How many can be out at once.
const SHOWN: usize = 2;
/// Threads, and the points along each.
const THREADS: usize = 14;
const LINKS: usize = 44;
/// Thorns on one body, and the side shoots each may carry.
const THORNS: usize = 11;
const FORKS: usize = 2;
/// Barbs down each: small hooked points, which are what say *thorn*.
const BARBS: usize = 4;
/// Shapes of thorn built.
const SHAPES: usize = 4;
/// Rings along a thorn and faces round it.
const RINGS: usize = 12;
const ROUND: usize = 8;

#[derive(Component)]
struct Thread(usize);

/// Thorn `i` of slot `0`, or its side shoot `fork`.
#[derive(Component)]
struct Thorn {
    slot: usize,
    i: usize,
    fork: Option<usize>,
}

/// The wet patch the threads come out of.
#[derive(Component)]
struct Wound(usize);

/// **How far out along its bend** a thorn's spine is at `t` of its length.
fn bend(t: f32) -> f32 {
    0.42 * t * t * t + 0.06 * (t * 7.0).sin() * (1.0 - t)
}

/// **One thorn**: a metre long up `+Y`, a metre across at the root, ridged,
/// knuckled, hooked over toward `+X` and ending in a point. Flat faces.
fn thorn(seed: u32) -> Mesh {
    let r = |k: u32| hash01(seed, k, 11);
    let mut ring: Vec<[Vec3; ROUND]> = Vec::with_capacity(RINGS);
    for n in 0..RINGS {
        let t = n as f32 / RINGS as f32;
        // Knuckled: swelling and pinching down its length.
        let knuckle = 1.0 + if n % 4 == 1 { 0.34 } else { -0.06 } + (r(n as u32) - 0.5) * 0.2;
        let wide = (1.0 - t).powf(0.95) * knuckle;
        let side = (r(20 + n as u32) - 0.5) * 0.05 * (1.0 - t);
        let middle = Vec3::new(bend(t), t, side);
        ring.push(std::array::from_fn(|k| {
            let a = std::f32::consts::TAU * (k as f32 / ROUND as f32) + t * 1.3;
            // Ridges: every other corner stands proud.
            let out = if k % 2 == 0 { 1.0 } else { 0.55 };
            middle + Vec3::new(a.cos(), 0.0, a.sin()) * 0.5 * wide * out
        }));
    }
    let tip = Vec3::new(bend(1.0) + 0.02, 1.0, 0.0);
    let mut at: Vec<[f32; 3]> = Vec::new();
    let mut normal: Vec<[f32; 3]> = Vec::new();
    let mut colour: Vec<[f32; 4]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut face = |p: [(Vec3, f32); 3]| {
        let mut n = (p[1].0 - p[0].0)
            .cross(p[2].0 - p[0].0)
            .normalize_or(Vec3::Y);
        let mid = (p[0].0 + p[1].0 + p[2].0) / 3.0;
        let core = Vec3::new(bend(mid.y), mid.y, 0.0);
        let mut p = p;
        if n.dot(mid - core) < 0.0 {
            n = -n;
            p.swap(1, 2);
        }
        for (v, ridge) in p {
            at.push(v.to_array());
            normal.push(n.to_array());
            // Dark in the grooves and at the root, wet red on the ridges,
            // nearly black at the point.
            let t = v.y.clamp(0.0, 1.0);
            let point = 1.0 - 0.75 * ((t - 0.7) / 0.3).clamp(0.0, 1.0);
            let lit = (0.28 + 0.72 * ridge) * point;
            colour.push([lit, lit * lit, lit * lit, 1.0]);
            uv.push([0.0, t]);
        }
    };
    let ridge = |k: usize| if k % 2 == 0 { 1.0 } else { 0.2 };
    for n in 0..RINGS - 1 {
        for k in 0..ROUND {
            let j = (k + 1) % ROUND;
            let a = (ring[n][k], ridge(k));
            let b = (ring[n][j], ridge(j));
            let c = (ring[n + 1][k], ridge(k));
            let d = (ring[n + 1][j], ridge(j));
            face([a, b, c]);
            face([b, d, c]);
        }
    }
    for k in 0..ROUND {
        let j = (k + 1) % ROUND;
        face([
            (ring[RINGS - 1][k], ridge(k)),
            (ring[RINGS - 1][j], ridge(j)),
            (tip, 0.5),
        ]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// A thread's strip, all at one point until it is posed.
fn strip() -> Mesh {
    let n = LINKS * 2;
    let mut indices = Vec::new();
    for k in 0..(LINKS - 1) as u32 {
        let a = k * 2;
        indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
    let colour: Vec<[f32; 4]> = (0..n)
        .map(|v| {
            // A wet glint running down one edge of it.
            let glint = if v % 2 == 0 { 1.0 } else { 0.45 };
            [glint, glint, glint, 1.0]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(indices))
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Dark wet red, hers and nobody else's: the threads carry their own light
    // so that they read against night and sand alike.
    let thread = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.015, 0.07),
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let horn = materials.add(StandardMaterial {
        base_color: Color::srgb(0.47, 0.01, 0.05),
        emissive: LinearRgba::rgb(0.055, 0.0, 0.006),
        perceptual_roughness: 0.2,
        reflectance: 0.65,
        ..default()
    });
    let shapes: [Handle<Mesh>; SHAPES] = std::array::from_fn(|k| meshes.add(thorn(k as u32 + 1)));
    let ball = meshes.add(Sphere::new(0.5).mesh().ico(2).expect("a small ball"));
    for slot in 0..SHOWN {
        for k in 0..THREADS {
            commands.spawn((
                Mesh3d(meshes.add(strip())),
                MeshMaterial3d(thread.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
                Thread(slot * THREADS + k),
            ));
        }
        for i in 0..THORNS {
            for fork in std::iter::once(None).chain((0..FORKS + BARBS).map(Some)) {
                let shape = (i * 3 + fork.map_or(0, |f| f + 1)) % SHAPES;
                commands.spawn((
                    Mesh3d(shapes[shape].clone()),
                    MeshMaterial3d(horn.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    Thorn { slot, i, fork },
                ));
            }
        }
        commands.spawn((
            Mesh3d(ball.clone()),
            MeshMaterial3d(horn.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            Wound(slot),
        ));
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What one of them is drawn from.
#[derive(Clone, Copy)]
struct Shape {
    /// The wound, inside the body, and the way the thorns come.
    at: Vec3,
    out: Vec3,
    /// How big the body is there.
    size: f32,
    /// A great body, which they come out of the surface of; a small one they
    /// come out of all round.
    great: bool,
    /// Her side of the wound, on the surface.
    mouth: Vec3,
    owner: usize,
    age: f32,
    clench: f32,
    turn: f32,
    burst: f32,
    step: f32,
    release: f32,
    crumble: f32,
    grown: u16,
    broken: bool,
}

impl Shape {
    fn of(e: &Effect, sim: &Sim) -> Option<Shape> {
        let mark = e.thorn_mark()?;
        let owner = (e.owner as usize).min(sim::state::MAX_PLAYERS - 1);
        let at = fx3(e.pos);
        let out = (fx3(e.home) - at).normalize_or(Vec3::Y);
        let size = e.reach.to_f32_for_render();
        let great = matches!(mark.body, Body::Creature | Body::Tail);
        let to_her = (fx3(sim.cur.players[owner].pos) + Vec3::Y - at).normalize_or(Vec3::Z);
        let surface = if great {
            // The wound shows where she can see it: on the back of the plate,
            // leant her way.
            at + (out + to_her * 0.45).normalize_or(out) * size * 0.75
        } else {
            at + to_her * size * 0.9
        };
        Some(Shape {
            at,
            out,
            size,
            great,
            mouth: surface,
            owner,
            age: f32::from(e.age),
            clench: f32::from(e.thorns_clench()),
            turn: f32::from(e.thorns_turn()),
            burst: f32::from(e.thorns_burst()),
            step: f32::from(sim::tuning::thorns_step().max(1)),
            release: f32::from(e.thorns_release()),
            crumble: f32::from(sim::tuning::thorns_crumble().max(1)),
            grown: e.thorns_grown(e.age),
            broken: e.thorns_broken(),
        })
    }
}

fn shown(sim: &Sim) -> [Option<Shape>; SHOWN] {
    let mut out = [None; SHOWN];
    for (slot, e) in out.iter_mut().zip(
        sim.cur
            .effects
            .iter()
            .flatten()
            .filter(|e| e.kind == EffectKind::Thorns),
    ) {
        *slot = Shape::of(e, sim);
    }
    out
}

/// Her casting arm this picture: the left, elbow and hand.
struct Arm {
    elbow: Vec3,
    hand: Vec3,
}

/// The length of a thread's path that is in the air, the rest being wound
/// round her arm.
const IN_AIR: f32 = 0.66;

/// **Where thread `k` runs**, `u` from the wound (nought) to the end of its
/// winding on her arm (one). `still` is the clock its drift is taken at,
/// which stops with her fist.
fn course(s: &Shape, arm: &Arm, k: usize, u: f32, still: f32) -> Vec3 {
    let r = |salt: u32| hash01(k as u32, salt, 5) - 0.5;
    let grip = arm.hand;
    let fore = arm.elbow - arm.hand;
    let along = fore.normalize_or(-Vec3::Y);
    let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(along);
    // Its own start on the wound, a hand's breadth or more from the others.
    let spread = if s.great { 1.3 } else { 0.55 };
    let start = s.mouth + Vec3::new(r(1), r(2) * 0.8, r(3)) * spread;
    let turns = 2.6 + r(4) * 1.4;
    let phase = std::f32::consts::TAU * (k as f32 / THREADS as f32 + r(5) * 0.3);
    let round = |v: f32| {
        // Down the hand and forearm, coiling.
        let a = phase + v * turns * std::f32::consts::TAU;
        let wide = 0.095 + 0.045 * v + r(6) * 0.06;
        grip + fore * (v * (0.75 + r(7) * 0.45)) + (side * a.cos() + up * a.sin()) * wide
    };
    if u >= IN_AIR {
        return round((u - IN_AIR) / (1.0 - IN_AIR));
    }
    let v = u / IN_AIR;
    let end = round(0.0);
    let long = (end - start).length();
    // Up off the wound first, against gravity, and only then over to her:
    // each on an arc of its own, high or low, wide of the next.
    let a = start + Vec3::Y * (long * (0.04 + 0.5 * (r(8) + 0.5))) + side * r(9) * long * 0.5;
    let b = end + Vec3::Y * (long * (-0.08 + 0.34 * (r(10) + 0.5))) + side * r(11) * long * 0.4;
    let w = 1.0 - v;
    let at =
        start * (w * w * w) + a * (3.0 * w * w * v) + b * (3.0 * w * v * v) + end * (v * v * v);
    // A writhe, gone at both ends.
    let fade = (v * w * 4.0).min(1.0);
    let q = v * (9.0 + 8.0 * (r(12) + 0.5)) + phase * 2.0 - still * 0.21;
    at + (side * q.sin() + Vec3::Y * (q * 1.7 + 1.0).sin()) * (0.05 + 0.09 * (r(13) + 0.5)) * fade
}

fn threads(
    sim: Res<Sim>,
    hands: Res<Hands>,
    torsos: Res<Torsos>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut pieces: Query<(&Thread, &Mesh3d, &mut Visibility)>,
) {
    let all = shown(&sim);
    let eye = camera
        .iter()
        .next()
        .map_or(Vec3::new(0.0, 10.0, 0.0), |c| c.translation());
    for (piece, mesh, mut vis) in pieces.iter_mut() {
        let (slot, k) = (piece.0 / THREADS, piece.0 % THREADS);
        let span = all[slot].as_ref().and_then(|s| {
            let r = hash01(k as u32, 12, 5);
            // Its head: off the wound a moment after its neighbours, and all
            // of it on her arm a few frames before the fist shuts.
            let starts = r * s.clench * 0.45;
            let takes =
                ((s.clench - 4.0 - starts) * (0.7 + 0.3 * hash01(k as u32, 14, 5))).max(1.0);
            let head = smooth((s.age - starts) / takes);
            let (tail, head, thick) = if s.broken {
                (0.0, head, 1.0 - smooth((s.age - s.release) / s.crumble))
            } else if s.age < s.turn {
                (0.0, head, 1.0)
            } else {
                // Back into the wound, all together, faster and faster.
                let u = ((s.age - s.turn) / (s.burst - s.turn).max(1.0)).clamp(0.0, 1.0);
                if u >= 1.0 {
                    return None;
                }
                (0.0, 1.0 - u * u, 1.0 + 1.6 * u)
            };
            (head - tail > 0.01 && thick > 0.02).then_some((s, tail, head, thick))
        });
        let Some((s, tail, head, thick)) = span else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        *vis = Visibility::Inherited;
        let arm = Arm {
            elbow: torsos.3[s.owner],
            hand: hands.0[s.owner][0],
        };
        // **Everything stops** when her fist does.
        let still = if s.age < s.turn {
            s.age.min(s.clench)
        } else {
            s.clench + (s.age - s.turn) * 4.0
        };
        // Fallen, if she lost them.
        let fallen = if s.broken {
            let t = (s.age - s.release).max(0.0) / 60.0;
            11.0 * t * t
        } else {
            0.0
        };
        let wide = (0.006 + 0.012 * hash01(k as u32, 13, 5).powi(2))
            * thick
            * if s.great { 1.7 } else { 1.0 };
        let Some(mesh) = meshes.get_mut(&mesh.0) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(at)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        let point = |n: usize| {
            let u = tail + (head - tail) * n as f32 / (LINKS - 1) as f32;
            let mut p = course(s, &arm, k, u, still);
            p.y -= fallen;
            p
        };
        let mut before = point(0);
        for n in 0..LINKS {
            let here = point(n);
            let next = point((n + 1).min(LINKS - 1));
            let run = (next - before).normalize_or(Vec3::Y);
            let across = run.cross(eye - here).normalize_or(Vec3::X);
            // Heavier where it is wound on her: the arm is wrapped, not haloed.
            // Drawn out to nothing at its loose end, and beaded along it.
            let v = n as f32 / (LINKS - 1) as f32;
            let taper = (1.0 - v).powf(0.35) * 0.8 + 0.2 * (1.0 - v * v);
            let bead = 1.0 + 2.4 * ((v * 27.0 + k as f32 * 2.3).sin().max(0.0)).powi(12);
            let wound = tail + (head - tail) * v;
            let coil = if wound >= IN_AIR { 1.6 } else { 1.0 };
            // Never thinner than a hair on the screen, however far off.
            let least = (eye - here).length() * 0.0007 * thick;
            let half = across * (wide * taper * bead * coil).max(least);
            at[n * 2] = (here + half).to_array();
            at[n * 2 + 1] = (here - half).to_array();
            before = here;
        }
    }
}

/// Where thorn `i` roots, which way it goes, how long and thick it is, and the
/// step of the burst it comes on.
struct Stem {
    root: Vec3,
    way: Vec3,
    hook: Vec3,
    long: f32,
    thick: f32,
    step: u16,
}

fn stem(s: &Shape, i: usize) -> Option<Stem> {
    let r = |salt: u32| hash01(i as u32, salt, 17);
    // Seven on a body the size of a fighter or smaller, so that each stands
    // apart from the next; more over a great one.
    let count = if s.great { 9 } else { 7 };
    if i >= count {
        return None;
    }
    let out = s.out;
    // The frame the fan is laid in: round `out` for a great body, round the
    // upright for one they burst out of on every side.
    let pole = if s.great { out } else { Vec3::Y };
    let east = pole.cross(Vec3::X).normalize_or(Vec3::Z);
    let north = pole.cross(east);
    // Round the clock in golden steps, so no two stand together.
    let turn = i as f32 * 2.399 + r(1) * 0.7;
    // How far off the pole: the first few up, the rest splayed.
    let lean = if s.great {
        0.18 + 0.85 * ((i * 5) % count) as f32 / count as f32 + (r(2) - 0.5) * 0.25
    } else {
        0.3 + 1.45 * ((i * 3) % count) as f32 / count as f32 + (r(2) - 0.5) * 0.3
    };
    let round = east * turn.cos() + north * turn.sin();
    let way = (pole * lean.cos() + round * lean.sin()).normalize_or(pole);
    let size = if s.great {
        s.size.clamp(0.7, 2.6)
    } else {
        s.size.clamp(0.28, 0.6)
    };
    // Uneven: a few long ones and the rest well short of them.
    let pick = if i % 3 == 0 { 1.0 } else { 0.45 + 0.4 * r(3) };
    let (root, long, thick) = if s.great {
        // Spread along the body as well as round it, and out of its hide.
        let at = s.at + (east * turn.cos() + north * turn.sin()) * size * 0.55 * r(4);
        let long = size + 4.4 * pick * (0.75 + 0.25 * size / 2.0);
        (at, long, 0.55 + 0.55 * pick * (size / 2.0).min(1.0))
    } else {
        let at = s.at + Vec3::Y * (r(4) - 0.5) * size;
        let k = size / 0.45;
        (at, (0.7 + 1.75 * pick) * k, (0.27 + 0.17 * pick) * k)
    };
    // Hooked upward and over, each its own way.
    let hook = (Vec3::Y * 0.6 + round.cross(pole) * (r(5) - 0.5) * 2.4)
        .reject_from(way)
        .normalize_or(way.any_orthonormal_vector());
    Some(Stem {
        root,
        way,
        hook,
        long,
        thick,
        // The long ones first: the shape is there on the first frame.
        step: (i % STEPS as usize) as u16,
    })
}

fn placed(root: Vec3, way: Vec3, hook: Vec3, long: f32, thick: f32) -> Transform {
    let z = hook.cross(way);
    Transform {
        translation: root,
        rotation: Quat::from_mat3(&Mat3::from_cols(hook, way, z)),
        scale: Vec3::new(thick, long, thick),
    }
}

/// How much of a stem out on step `step` is out, at this age: nought before,
/// most of it on its first frame, all of it on the next, and drawn back in
/// jerks as it crumbles.
fn out_at(s: &Shape, step: u16, i: usize) -> f32 {
    if s.grown <= step {
        return 0.0;
    }
    let since = s.age - (s.burst + f32::from(step) * s.step);
    let mut out = if since < 1.0 { 0.72 } else { 1.0 };
    let gone =
        (s.age - s.release - hash01(i as u32, 21, 17) * s.crumble * 0.3) / (s.crumble * 0.65);
    if gone > 0.0 {
        out *= (1.0 - (gone * 4.0).floor() / 4.0).max(0.0);
    }
    out
}

fn spikes(
    sim: Res<Sim>,
    mut thorns: Query<(&Thorn, &mut Transform, &mut Visibility), Without<Wound>>,
    mut wounds: Query<(&Wound, &mut Transform, &mut Visibility), Without<Thorn>>,
) {
    let all = shown(&sim);
    for (piece, mut tf, mut vis) in thorns.iter_mut() {
        let at = all[piece.slot].as_ref().and_then(|s| {
            let st = stem(s, piece.i)?;
            let out = out_at(s, st.step, piece.i);
            if out <= 0.0 {
                return None;
            }
            let Some(f) = piece.fork else {
                return Some(placed(
                    st.root,
                    st.way,
                    st.hook,
                    st.long * out,
                    st.thick * (0.55 + 0.45 * out),
                ));
            };
            // A side shoot, on the longer thorns only, off the stem part way
            // up and out on the step after it.
            let r = |salt: u32| hash01((piece.i * 8 + f) as u32, salt, 19);
            if f >= FORKS {
                return Some(barb(&st, f - FORKS, r(1), r(2), out));
            }
            if (f == 1 && piece.i % 3 != 0) || out_at(s, st.step + 1, piece.i) <= 0.0 {
                return (s.grown >= STEPS && f == 0 && st.step + 1 >= STEPS)
                    .then(|| fork(&st, f, r(1), r(2), out));
            }
            Some(fork(&st, f, r(1), r(2), out))
        });
        match at {
            Some(at) => {
                *tf = at;
                *vis = Visibility::Inherited;
            }
            None => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
    for (wound, mut tf, mut vis) in wounds.iter_mut() {
        let at = all[wound.0].as_ref().and_then(|s| {
            // It wells as the threads come out of it, and is gone under the
            // thorns.
            let open = smooth(s.age / 6.0);
            let gone = if s.broken {
                smooth((s.age - s.release) / s.crumble)
            } else {
                smooth((s.age - s.release) / (s.crumble * 0.5))
            };
            let wide = if s.great { 0.75 } else { 0.24 } * open * (1.0 - gone);
            let face = (s.mouth - s.at).normalize_or(Vec3::Y);
            (wide > 0.01).then(|| Transform {
                translation: s.mouth,
                rotation: Quat::from_rotation_arc(Vec3::Z, face),
                scale: Vec3::new(wide, wide * 1.3, wide * 0.3),
            })
        });
        match at {
            Some(at) => {
                *tf = at;
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

/// Side shoot `f` of a stem.
fn fork(st: &Stem, f: usize, a: f32, b: f32, out: f32) -> Transform {
    let along = 0.32 + 0.24 * f as f32 + 0.1 * a;
    // Where the stem's own hooked spine is at that height.
    let root = st.root + st.way * st.long * out * along + st.hook * st.thick * out * bend(along);
    let side = st.way.cross(st.hook);
    let turn = std::f32::consts::TAU * b;
    let away = st.hook * turn.cos() + side * turn.sin();
    let way = (st.way * 0.62 + away * 0.78).normalize_or(st.way);
    let hook = st.way.reject_from(way).normalize_or(away);
    placed(
        root,
        way,
        hook,
        st.long * out * (0.48 - 0.09 * f as f32),
        st.thick * (1.0 - along) * 0.95,
    )
}

/// Barb `b` of a stem: short, hooked back toward the root's side.
fn barb(st: &Stem, b: usize, a: f32, c: f32, out: f32) -> Transform {
    let along = 0.14 + 0.17 * b as f32 + 0.07 * a;
    let side = st.way.cross(st.hook);
    let turn = std::f32::consts::TAU * (c + b as f32 * 0.38);
    let away = st.hook * turn.cos() + side * turn.sin();
    let wide = st.thick * (1.0 - along);
    let root = st.root
        + st.way * st.long * out * along
        + st.hook * st.thick * out * bend(along)
        + away * wide * 0.3;
    let way = (away + st.way * 0.35).normalize_or(away);
    let hook = st.way.reject_from(way).normalize_or(side);
    placed(root, way, hook, wide * 1.25, wide * 0.42)
}
