//! **The Lever**, drawn: the Shadow Reaver's ability.
//!
//! Her shadow goes out flat along the ground, ragged and wide, with shards
//! standing off it, and she is not there: she is in it. It runs up the body and
//! she stands out of it with a long black blade already in. The wound is drawn
//! where the blade is, a slit with its two lips standing, and on the wrench
//! the lips are levered apart and the violet in it flares. Then she goes back
//! by the shadow, and the wound closes behind her.
//!
//! **Where everything is, is the simulation's** (`Effect::pos`, `home`, `dir`
//! and its age, `sim::effects::LeverPhase`), and the blade runs from where her
//! hands are drawn to the point the blows are struck at.
//!
//! One mesh a seat in one unlit premultiplied material: the dark is opaque and
//! covers what is behind it, and the violet round it adds light.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use sim::aim::LeverHold;
use sim::breed::quarry;
use sim::effects::{Effect, EffectKind, LeverPhase};
use sim::state::MAX_PLAYERS;

use crate::{Fighter, Hands, ShadowRoot, Sim, fx3};

pub struct LeverPlugin;

impl Plugin for LeverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            // After the poses have put her hands somewhere and the camera
            // has moved.
            .add_systems(PostUpdate, pose.before(TransformSystem::TransformPropagate));
    }
}

/// The most triangles one seat's picture is made of; the rest are left flat.
const TRIANGLES: usize = 900;

/// Violet black, hers alone: the dark that covers, the violet it is edged
/// with, and the hot inside of the wound.
const DARK: Vec4 = Vec4::new(0.010, 0.002, 0.022, 0.97);
const BODY: Vec4 = Vec4::new(0.045, 0.008, 0.095, 0.95);
const EDGE: Vec4 = Vec4::new(0.55, 0.06, 1.35, 0.55);
const HOT: Vec4 = Vec4::new(1.9, 0.55, 3.6, 1.0);

#[derive(Component)]
struct Lever {
    seat: usize,
    mesh: Handle<Mesh>,
}

/// The mesh's points as they are being written, kept so that no picture
/// allocates.
#[derive(Resource)]
struct Sketch {
    at: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
    origin: Vec3,
}

impl Sketch {
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, colour: Vec4) {
        self.tri3([a, b, c], [colour; 3]);
    }

    fn tri3(&mut self, at: [Vec3; 3], colour: [Vec4; 3]) {
        if self.at.len() + 3 > TRIANGLES * 3 {
            return;
        }
        for (p, c) in at.into_iter().zip(colour) {
            self.at.push((p - self.origin).to_array());
            self.colour.push(c.to_array());
        }
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, colour: Vec4) {
        self.tri(a, b, c, colour);
        self.tri(a, c, d, colour);
    }

    fn pad(&mut self) {
        while self.at.len() < TRIANGLES * 3 {
            self.at.push([0.0; 3]);
            self.colour.push([0.0; 4]);
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let total = TRIANGLES * 3;
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Premultiplied,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    for seat in 0..MAX_PLAYERS {
        let mesh = meshes.add(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; total])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; total])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; total]),
        );
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            Lever { seat, mesh },
        ));
    }
    commands.insert_resource(Sketch {
        at: Vec::with_capacity(total),
        colour: Vec::with_capacity(total),
        origin: Vec3::ZERO,
    });
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A steady scatter of numbers, nought to one.
fn hash(k: u32) -> f32 {
    let x = k.wrapping_mul(2_654_435_761).rotate_left(13) ^ 0x5bd1_e995;
    (x.wrapping_mul(1_274_126_177) >> 8) as f32 / 16_777_216.0
}

/// What is on the screen this picture.
#[derive(Clone, Copy)]
struct Scene {
    /// Where she was cast from, or once leaving, where she leaves from.
    from: Vec3,
    /// Her feet on the body, or once leaving, where she goes to.
    to: Vec3,
    /// The point the blows are struck at, and the way the wound faces.
    blade: Vec3,
    normal: Vec3,
    age: u16,
    /// Her hands, as drawn.
    hands: Vec3,
}

/// The height of the ground under a point of the picture.
fn ground(world: &sim::World, at: Vec3) -> f32 {
    let fx = |v: f32| sim::Fx::from_raw((v * 65_536.0) as i32);
    let at = sim::V3::new(fx(at.x), fx(at.y), fx(at.z));
    world.terrain().ground_under(at).to_f32_for_render()
}

/// Where the wound is and which way it faces: out of the plate she is on,
/// if its back is the thing under her; else at her.
fn wound(world: &sim::World, effect: &Effect) -> (Vec3, Vec3) {
    let dir = fx3(effect.dir);
    let blade = fx3(effect.home) + dir;
    let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::Z);
    // Level with her feet: she is stood on what the blade is in.
    let on_top = dir.y.abs() < 0.3;
    let tail = world.bred.live.iter().find(|l| quarry::is(l));
    let normal = match (LeverHold::from_code(effect.banked), tail) {
        (LeverHold::Plate(n), Some(l)) if on_top => fx3(quarry::plate_face(l, n).1),
        _ if on_top => Vec3::Y,
        _ => -flat,
    };
    (blade, normal)
}

fn scene(world: &sim::World, seat: usize, hands: Vec3) -> Option<Scene> {
    let e = world
        .effects
        .iter()
        .flatten()
        .find(|e| e.kind == EffectKind::Lever && usize::from(e.owner) == seat)?;
    let (mut blade, normal) = wound(world, e);
    // Once she has gone, what she left stays where it was.
    if e.age >= LeverPhase::leaves() {
        blade = fx3(e.pos) + fx3(e.dir);
    }
    Some(Scene {
        from: fx3(e.pos),
        to: fx3(e.home),
        blade,
        normal,
        age: e.age,
        hands,
    })
}

/// How far through a run of her shadow she is: going out, or going back.
fn run_of(age: u16) -> Option<(f32, f32)> {
    let arrives = LeverPhase::arrives();
    let leaves = LeverPhase::leaves();
    let back = sim::tuning::lever_back().max(1);
    let fade = |since: u16, over: u16| 1.0 - smooth(f32::from(since) / f32::from(over.max(1)));
    if age < arrives + 8 {
        let head = (f32::from(age) / f32::from(arrives)).min(1.0);
        Some((head, fade(age.saturating_sub(arrives), 8)))
    } else if age >= leaves {
        let head = (f32::from(age - leaves) / f32::from(back)).min(1.0);
        let gone = fade(
            (age - leaves).saturating_sub(back),
            sim::tuning::lever_linger(),
        );
        Some((head, gone))
    } else {
        None
    }
}

/// **Her shadow on the run**: a ragged blade of dark lying on the ground from
/// `from` to as far as it has got, broad at the head, edged violet, with
/// shards standing up off it.
fn shadow_run(sketch: &mut Sketch, world: &sim::World, s: &Scene, head: f32, there: f32) {
    const STEPS: usize = 28;
    let way = s.to - s.from;
    let along = Vec3::new(way.x, 0.0, way.z);
    let long = along.length();
    if long < 0.1 || there <= 0.0 {
        return;
    }
    let ahead = along / long;
    let side = Vec3::new(ahead.z, 0.0, -ahead.x);
    // Along the ground, and climbing to the body over the last of the way.
    let climb = (2.5 / long).min(0.45);
    let point = |u: f32| {
        let flat = s.from + along * u;
        let floor = ground(world, flat + Vec3::Y * 0.5) + 0.06;
        let up = smooth((u - (1.0 - climb)) / climb);
        let y = floor + (s.to.y + 0.06 - floor) * up;
        Vec3::new(flat.x, y.max(floor), flat.z)
    };
    let tail = (head - 0.85).max(0.0);
    let flicker = u32::from(s.age / 2);
    let width = |i: usize| {
        let u = i as f32 / STEPS as f32;
        let jag = 0.55 + 0.9 * hash(i as u32 * 7 + flicker);
        (0.08 + 1.05 * u.powf(1.6)) * jag * there
    };
    let mut last: Option<(Vec3, f32)> = None;
    for i in 0..=STEPS {
        let u = i as f32 / STEPS as f32;
        let at = point(tail + (head - tail) * u);
        let w = width(i);
        if let Some((before, b)) = last {
            sketch.quad(
                before + side * (b * 1.45),
                at + side * (w * 1.45),
                at - side * (w * 1.45),
                before - side * (b * 1.45),
                EDGE * there,
            );
            let lift = Vec3::Y * 0.015;
            sketch.quad(
                before + side * b + lift,
                at + side * w + lift,
                at - side * w + lift,
                before - side * b + lift,
                DARK,
            );
        }
        last = Some((at, w));
        // Shards off it, leaning back.
        if i > 2 && i % 2 == 0 {
            for hand in [-1.0f32, 1.0] {
                let k = i as u32 * 31 + flicker + (hand as i32 + 2) as u32;
                let off = side * hand * w * (0.3 + 0.8 * hash(k));
                let tall = (0.25 + 1.0 * hash(k + 1)) * u * there;
                let tip = at + off * 1.5 + Vec3::Y * tall - ahead * (0.7 + hash(k + 2));
                sketch.tri(at + off + ahead * 0.3, at + off - ahead * 0.25, tip, BODY);
                sketch.tri(
                    at + off - ahead * 0.02,
                    at + off - ahead * 0.25,
                    tip,
                    EDGE * there,
                );
            }
        }
    }
    // The head of it: a spearpoint with two barbs.
    let at = point(head) + Vec3::Y * 0.03;
    let w = width(STEPS).max(0.7 * there);
    let tip = at + ahead * 1.5 * there;
    sketch.tri(
        at + side * w * 1.5,
        tip + ahead * 0.3,
        at - side * w * 1.5,
        EDGE * there,
    );
    let lift = Vec3::Y * 0.015;
    sketch.tri(at + side * w + lift, tip + lift, at - side * w + lift, DARK);
    for hand in [-1.0f32, 1.0] {
        sketch.tri(
            at + side * hand * w * 0.8 + lift,
            at - ahead * 1.1 + side * hand * w * 1.9 + Vec3::Y * 0.3 * there,
            at - ahead * 0.4 + side * hand * w * 0.5 + lift,
            DARK,
        );
    }
}

/// **The pool she stands out of**, on whatever is under her feet: a torn disc.
fn pool(sketch: &mut Sketch, at: Vec3, wide: f32, frame: u32) {
    const ARMS: u32 = 22;
    let at = at + Vec3::Y * 0.05;
    let rim = |i: u32, scale: f32| {
        let turn = i as f32 / ARMS as f32 * std::f32::consts::TAU;
        let jag = if i % 2 == 0 {
            1.0 + 0.7 * hash(i % ARMS * 13 + frame / 3)
        } else {
            0.6
        };
        at + Vec3::new(turn.cos(), 0.0, turn.sin()) * wide * jag * scale
    };
    for i in 0..ARMS {
        sketch.tri(at, rim(i, 1.25), rim(i + 1, 1.25), EDGE * 0.8);
    }
    for i in 0..ARMS {
        let lift = Vec3::Y * 0.015;
        sketch.tri(at + lift, rim(i, 1.0) + lift, rim(i + 1, 1.0) + lift, DARK);
    }
}

/// **The wound**: a jagged slit across her line, its inside violet, its two
/// lips standing and levered apart by `gape`. `long` and `gape` in metres.
fn slit(sketch: &mut Sketch, s: &Scene, long: f32, gape: f32, flare: f32) {
    const PARTS: usize = 10;
    if long <= 0.02 {
        return;
    }
    let n = s.normal;
    let her = Vec3::new(s.blade.x - s.hands.x, 0.0, s.blade.z - s.hands.z).normalize_or(Vec3::Z);
    // Across her line, in the face of the wound.
    let across = n
        .cross(her)
        .normalize_or(n.cross(Vec3::X).normalize_or(Vec3::X));
    let open = across.cross(n).normalize_or(her);
    // Clear of the plate, whose face is not quite flat.
    let middle = s.blade + n * 0.2;
    let point = |i: usize| {
        let u = i as f32 / PARTS as f32 * 2.0 - 1.0;
        let zig = (hash(i as u32 * 17) - 0.5) * 0.28;
        let belly = (1.0 - u * u).max(0.0).powf(0.7);
        (middle + across * u * long * 0.5 + open * zig, belly)
    };
    // Violet black down in it, with one hot seam along the bottom: a hole,
    // not a lamp.
    let inside = Vec4::new(0.20, 0.012, 0.55, 1.0) * (1.0 + 0.6 * flare);
    let deep = DARK.lerp(EDGE.with_w(1.0), 0.12 + 0.18 * flare);
    // A lip's crest at part `i`, on the side `hand`: standing off the body and
    // leaning out, higher the wider it is levered.
    let crest = |i: usize, hand: f32| {
        let (at, w) = point(i);
        let tear = 0.8 + 0.45 * hash(i as u32 * 5 + (hand as i32 + 3) as u32);
        let inner = at + open * hand * gape * 0.5 * w;
        let top = inner + (n * (0.1 + gape * 0.42) * tear + open * hand * gape * 0.36) * w;
        let foot = inner + open * hand * (0.30 + gape * 0.28) * w;
        (inner, top, foot)
    };
    for i in 0..PARTS {
        let (a, wa) = point(i);
        let (b, wb) = point(i + 1);
        let (ha, hb) = (open * gape * 0.5 * wa, open * gape * 0.5 * wb);
        // The light in it, hottest along the middle.
        sketch.tri3([a + ha, b + hb, a], [deep, deep, inside]);
        sketch.tri3([b + hb, b, a], [deep, inside, inside]);
        sketch.tri3([a - ha, a, b - hb], [deep, inside, deep]);
        sketch.tri3([b - hb, a, b], [deep, inside, inside]);
        let seam = |w: f32| open * gape * 0.11 * w;
        let lift = n * 0.03;
        sketch.quad(
            a + seam(wa) + lift,
            b + seam(wb) + lift,
            b - seam(wb) + lift,
            a - seam(wa) + lift,
            HOT,
        );
        for hand in [-1.0f32, 1.0] {
            let (ia, ta, fa) = crest(i, hand);
            let (ib, tb, fb) = crest(i + 1, hand);
            // The torn side of the lip, lit from inside.
            sketch.tri3([ia, ib, tb], [deep, deep, BODY]);
            sketch.tri3([ia, tb, ta], [deep, BODY, BODY]);
            // Its outer face, solid dark, and a violet rim along the crest.
            sketch.quad(ta, tb, fb, fa, DARK);
            let rim = n * 0.045;
            sketch.quad(
                ta + rim,
                tb + rim,
                tb - rim * 0.3,
                ta - rim * 0.3,
                EDGE.with_w(0.9),
            );
        }
    }
    // A few cracks running out of it, on the wrench.
    for k in 0..6u32 {
        let turn = (k as f32 + 0.5 + 0.4 * hash(k)) / 6.0 * std::f32::consts::TAU;
        let out = across * turn.cos() + open * turn.sin();
        let reach = (0.35 + 0.55 * hash(k + 40)) * flare;
        if reach <= 0.05 {
            continue;
        }
        let foot =
            middle + across * turn.cos() * long * 0.42 + open * turn.sin() * (gape * 0.5 + 0.3);
        let knee = foot + out * reach * 0.55 + (across * (hash(k + 9) - 0.5)) * 0.3;
        let tip = foot + out * reach;
        let w = out.cross(n).normalize_or(across) * 0.06;
        sketch.quad(
            foot + w,
            knee + w * 0.5,
            knee - w * 0.5,
            foot - w,
            HOT * flare,
        );
        sketch.tri(knee + w * 0.5, tip, knee - w * 0.5, HOT * flare);
    }
}

/// **The blade**, from her hands into the wound: long, flat, broad, black with
/// a violet edge.
fn blade(sketch: &mut Sketch, eye: Vec3, from: Vec3, to: Vec3, grow: f32) {
    let way = to - from;
    let long = way.length();
    if long < 0.05 || grow <= 0.0 {
        return;
    }
    let along = way / long;
    let side = along.cross(eye - from).normalize_or(Vec3::X);
    // The pommel end stands out behind her hands: the long arm of the lever.
    let butt = from - along * 0.55;
    let shoulder = from + along * 0.22;
    let belly = from + way * 0.62;
    let point = to + along * 0.18;
    let shape = |wide: f32| {
        [
            (butt, 0.01),
            (from, 0.05 * wide),
            (shoulder, 0.19 * wide),
            (belly, 0.13 * wide),
            (point, 0.0),
        ]
    };
    for (wide, colour, near) in [(1.7 * grow, EDGE, 0.0), (1.0 * grow, DARK, 0.02)] {
        let off = (eye - from).normalize_or(Vec3::Y) * near;
        let points = shape(wide);
        for pair in points.windows(2) {
            let ((a, wa), (b, wb)) = (pair[0], pair[1]);
            sketch.quad(
                a + side * wa + off,
                b + side * wb + off,
                b - side * wb + off,
                a - side * wa + off,
                colour,
            );
        }
    }
}

/// **Splinters off the wrench**, thrown up and out and falling.
fn splinters(sketch: &mut Sketch, s: &Scene, since: f32) {
    let there = 1.0 - smooth((since - 8.0) / 12.0);
    if there <= 0.0 {
        return;
    }
    for k in 0..14u32 {
        let turn = hash(k * 3) * std::f32::consts::TAU;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let fling = s.normal * (0.09 + 0.14 * hash(k * 3 + 1)) + out * (0.04 + 0.1 * hash(k + 77));
        let at = s.blade + fling * since - Vec3::Y * 0.006 * since * since;
        let size = (0.07 + 0.2 * hash(k * 3 + 2)) * there;
        let spin = out.cross(Vec3::Y);
        let tip = fling.normalize_or(Vec3::Y);
        let colour = if k % 3 == 0 { HOT } else { DARK };
        sketch.tri(
            at + spin * size * 0.4,
            at - spin * size * 0.4,
            at + tip * size * 1.6,
            colour,
        );
    }
}

fn draw(sketch: &mut Sketch, world: &sim::World, s: Scene, eye: Vec3) {
    let age = s.age;
    let arrives = LeverPhase::arrives();
    let wrenches = LeverPhase::wrenches();
    let leaves = LeverPhase::leaves();
    let since = |at: u16| f32::from(age.saturating_sub(at));
    if let Some((head, there)) = run_of(age) {
        shadow_run(sketch, world, &s, head, there);
    }
    if age >= arrives && age < leaves {
        // Where she came up, gone once she has her weight on the blade.
        let wide = 0.85 * (1.0 - smooth(since(arrives + 4) / 10.0));
        if wide > 0.05 {
            pool(sketch, s.to, wide, u32::from(age));
        }
    }
    // The wound: cut on the arrival, wrenched wide, held, and closing once
    // she has gone.
    if age >= arrives {
        let haul = smooth((since(wrenches) + 1.0) / 3.0) * f32::from(age >= wrenches);
        // Loaded: it creaks open a little under her weight first.
        let creak = 0.1 * smooth(since(arrives + 8) / f32::from((wrenches - arrives).max(9) - 8));
        let shut = 1.0 - smooth(since(leaves + 4) / f32::from(sim::tuning::lever_linger().max(5)));
        let gape = (0.36 + creak * 1.5 + 0.85 * haul) * shut;
        let long = (1.8 + 1.2 * haul) * smooth((since(arrives) + 1.0) / 3.0) * shut.sqrt();
        let flare = haul * (1.0 - 0.55 * smooth(since(wrenches + 3) / 10.0)) * shut;
        slit(sketch, &s, long, gape, flare);
        if haul > 0.0 {
            splinters(sketch, &s, since(wrenches));
        }
    }
    // The blade is in her hands from the frame she comes up to the frame she
    // goes.
    if age >= arrives && age < leaves {
        blade(sketch, eye, s.hands, s.blade, 1.0);
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn pose(
    sim: Res<Sim>,
    hands: Res<Hands>,
    mut sketch: ResMut<Sketch>,
    mut meshes: ResMut<Assets<Mesh>>,
    eyes: Query<&Transform, (With<Camera3d>, Without<Lever>)>,
    mut levers: Query<(&Lever, &mut Transform, &mut Visibility)>,
    mut fighters: Query<(&Fighter, &mut Visibility), (Without<Lever>, Without<ShadowRoot>)>,
    mut shadows: Query<(&ShadowRoot, &mut Visibility), (Without<Lever>, Without<Fighter>)>,
) {
    let world = &sim.cur;
    let eye = eyes.iter().next().map_or(Vec3::ZERO, |t| t.translation);
    for (lever, mut transform, mut seen) in &mut levers {
        // **In her shadow she is not to be seen**, and while the move runs
        // the one at her heel is what carries her, so it is not drawn beside
        // her either. Whatever shows a body puts it back the next picture.
        let p = &world.players[lever.seat];
        if sim::state::crossing(p) {
            for (fighter, mut body) in &mut fighters {
                if fighter.0 == lever.seat {
                    *body = Visibility::Hidden;
                }
            }
        }
        if sim::state::levering(p) && sim::shadow::of(p).is_some_and(|s| !s.is_out()) {
            for (shadow, mut body) in &mut shadows {
                if shadow.0 == lever.seat {
                    *body = Visibility::Hidden;
                }
            }
        }
        let held = (hands.0[lever.seat][0] + hands.0[lever.seat][1]) * 0.5;
        let Some(s) = scene(world, lever.seat, held) else {
            *seen = Visibility::Hidden;
            continue;
        };
        let origin = fx3(world.players[lever.seat].pos);
        sketch.at.clear();
        sketch.colour.clear();
        sketch.origin = origin;
        draw(&mut sketch, world, s, eye);
        sketch.pad();
        let Some(mesh) = meshes.get_mut(&lever.mesh) else {
            continue;
        };
        if let Some(VertexAttributeValues::Float32x3(at)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            && at.len() == sketch.at.len()
        {
            at.copy_from_slice(&sketch.at);
        }
        if let Some(VertexAttributeValues::Float32x4(colour)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
            && colour.len() == sketch.colour.len()
        {
            colour.copy_from_slice(&sketch.colour);
        }
        transform.translation = origin;
        *seen = Visibility::Inherited;
    }
}
