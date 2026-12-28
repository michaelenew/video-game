//! **The Lever**, drawn: the Shadow Reaver's ability.
//!
//! Her shadow goes out flat along the ground, ragged and wide, with shards
//! standing off it, and she is not there: she is in it. It runs up the body and
//! she stands out of it with a long black blade already in. Where the blade is
//! there is a hairline split lying in the plate's own surface, black with a
//! thin violet edge; on the wrench it jumps wide and slabs of the plate are
//! kicked up at its lips. Then she goes back by the shadow, and what is left
//! is the quarry's own opened crack.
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
use sim::beast::MAX_PARTS;
use sim::breed::quarry;
use sim::breed::world::PartBox;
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
/// The bottom of the split, and the bright line along its edges and the
/// blade's.
const PIT: Vec4 = Vec4::new(0.003, 0.0006, 0.008, 1.0);
const LINE: Vec4 = Vec4::new(1.5, 0.35, 3.2, 1.0);
/// A slab of the quarry's plate, as it is seen lit: its face, side and end.
const SLAB: [Vec4; 3] = [
    Vec4::new(0.36, 0.075, 0.21, 1.0),
    Vec4::new(0.17, 0.030, 0.10, 1.0),
    Vec4::new(0.055, 0.010, 0.038, 1.0),
];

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
    /// The point the blows are struck at, what the split there lies in, and
    /// what she is on.
    blade: Vec3,
    surface: Surface,
    hold: LeverHold,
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

/// **What the split lies in**: a plate's own face, rounded as it is drawn, or
/// a flat patch of a body facing her.
#[derive(Clone, Copy)]
struct Surface {
    centre: Vec3,
    /// Its two ways across and the way out of it.
    ax: [Vec3; 2],
    up: Vec3,
    /// Half its size along each, and how far out its middle stands.
    half: Vec2,
    high: f32,
    plate: bool,
}

/// The exponent of the soft box the plates are drawn as
/// (`shapes::soft_box` at 0.3): its face's height, told exactly.
const SOFT: f32 = 2.0 / 0.3;
/// How far proud of the surface the split is drawn.
const PROUD: f32 = 0.05;

impl Surface {
    /// `at`, put on the surface: kept inside its edge, and lifted onto it.
    fn on(&self, at: Vec3) -> Vec3 {
        let way = at - self.centre;
        if !self.plate {
            return at - self.up * way.dot(self.up) + self.up * (self.high + PROUD);
        }
        let u = (way.dot(self.ax[0]) / self.half.x).clamp(-0.92, 0.92);
        let v = (way.dot(self.ax[1]) / self.half.y).clamp(-0.92, 0.92);
        let drop = (1.0 - u.abs().powf(SOFT) - v.abs().powf(SOFT)).max(0.0);
        self.centre
            + self.ax[0] * u * self.half.x
            + self.ax[1] * v * self.half.y
            + self.up * (self.high * drop.powf(1.0 / SOFT) + PROUD)
    }

    /// How far a line through `at` along `way` runs on the face, each way.
    fn room(&self, at: Vec3, way: Vec3) -> f32 {
        if !self.plate {
            return f32::MAX;
        }
        let from = at - self.centre;
        let mut room = f32::MAX;
        for (ax, half) in self.ax.iter().zip([self.half.x, self.half.y]) {
            let step = way.dot(*ax).abs();
            if step > 1e-3 {
                room = room.min(((half * 0.9 - from.dot(*ax).abs()) / step).max(0.0));
            }
        }
        room
    }
}

/// Where the wound is and what it is in.
fn wound(world: &sim::World, effect: &Effect) -> (Vec3, Surface) {
    let dir = fx3(effect.dir);
    let blade = fx3(effect.home) + dir;
    let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::Z);
    let tail = world.bred.live.iter().find(|l| quarry::is(l));
    if let (LeverHold::Plate(n), Some(l)) = (LeverHold::from_code(effect.banked), tail) {
        let blank = PartBox {
            centre: sim::V3::ZERO,
            axes: [sim::V3::ZERO; 3],
            half: sim::V3::ZERO,
            name: "",
        };
        let mut boxes = [blank; MAX_PARTS];
        quarry::boxes(l, &mut boxes);
        let n = n.min(quarry::PLATES - 1);
        // Off, the box has no size: the hide under it.
        let b = boxes[quarry::PLATES + n];
        let b = if fx3(b.half).length_squared() > 0.0 {
            b
        } else {
            boxes[n]
        };
        let half = fx3(b.half);
        let surface = Surface {
            centre: fx3(b.centre),
            ax: [fx3(b.axes[0]), fx3(b.axes[1])],
            up: fx3(b.axes[2]),
            half: Vec2::new(half.x, half.y),
            high: half.z,
            plate: true,
        };
        return (blade, surface);
    }
    // A body: a patch facing her.
    let up = -flat;
    let across = Vec3::Y.cross(up).normalize_or(Vec3::X);
    let surface = Surface {
        centre: blade,
        ax: [across, up.cross(across)],
        up,
        half: Vec2::ONE,
        high: 0.0,
        plate: false,
    };
    (blade, surface)
}

fn scene(world: &sim::World, seat: usize, hands: Vec3) -> Option<Scene> {
    let e = world
        .effects
        .iter()
        .flatten()
        .find(|e| e.kind == EffectKind::Lever && usize::from(e.owner) == seat)?;
    let (mut blade, mut surface) = wound(world, e);
    // Once she has gone, what she left stays where it was.
    if e.age >= LeverPhase::leaves() {
        blade = fx3(e.pos) + fx3(e.dir);
        if !surface.plate {
            surface.centre = blade;
        }
    }
    Some(Scene {
        from: fx3(e.pos),
        to: fx3(e.home),
        blade,
        surface,
        hold: LeverHold::from_code(e.banked),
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

/// **The split**: a thin jagged cut lying in the surface, near black, with a
/// thin violet line along each lip. `long` and `wide` in metres; `way` is the
/// way it runs. Where it lies: the middle and half its length.
fn split(sketch: &mut Sketch, f: &Surface, at: Vec3, way: Vec3, long: f32, wide: f32) {
    const PARTS: usize = 14;
    if long <= 0.05 {
        return;
    }
    let way = (way - f.up * way.dot(f.up)).normalize_or(f.ax[1]);
    let side = f.up.cross(way).normalize_or(f.ax[0]);
    let half = (long * 0.5).min(f.room(at, way).max(0.2));
    let point = |i: usize| {
        let u = i as f32 / PARTS as f32 * 2.0 - 1.0;
        let zig = (hash(i as u32 * 17 + 3) - 0.5) * (0.07 + wide * 0.5) * (1.0 - u * u).sqrt();
        let belly = (1.0 - u * u).max(0.0).powf(0.6) * (0.65 + 0.7 * hash(i as u32 * 5));
        (at + way * u * half + side * zig, belly * wide * 0.5)
    };
    for i in 0..PARTS {
        let ((a, wa), (b, wb)) = (point(i), point(i + 1));
        let lift = f.up * 0.012;
        sketch.quad(
            f.on(a + side * wa),
            f.on(b + side * wb),
            f.on(b - side * wb),
            f.on(a - side * wa),
            PIT,
        );
        for hand in [-1.0f32, 1.0] {
            let (ea, eb) = (a + side * hand * wa, b + side * hand * wb);
            let out = side * hand * 0.045;
            sketch.quad(
                f.on(ea) + lift,
                f.on(eb) + lift,
                f.on(eb + out) + lift,
                f.on(ea + out) + lift,
                LINE,
            );
        }
    }
}

/// How many slabs are prised up.
const SLABS: usize = 7;

/// **The slabs prised up at the lips**: hard pieces of the plate's own colour
/// standing off it, thrown up on the wrench, and fallen back into it once she
/// has gone. `up` is how far they are up, `there` how much is left of them.
// A drawing helper: every argument is a different measure of one plate.
#[allow(clippy::too_many_arguments)]
fn slabs(
    sketch: &mut Sketch,
    eye: Vec3,
    f: &Surface,
    at: Vec3,
    way: Vec3,
    wide: f32,
    up: f32,
    there: f32,
) {
    if there <= 0.02 || up <= 0.02 {
        return;
    }
    let way = (way - f.up * way.dot(f.up)).normalize_or(f.ax[1]);
    let side = f.up.cross(way).normalize_or(f.ax[0]);
    // Each slab's five faces seen, kept to be painted far first: the mesh
    // has no depth of its own.
    let mut faces = [([Vec3::ZERO; 4], 0usize, 0.0f32); SLABS * 5];
    let mut n = 0;
    for k in 0..SLABS as u32 {
        let u = (k as f32 - 3.0) / 3.6 + (hash(k + 90) - 0.5) * 0.12;
        let hand = if k % 2 == 0 { 1.0 } else { -1.0 };
        let size = (0.55 + 0.6 * hash(k + 61)) * there;
        let foot = f.on(at + way * u * 0.95 + side * hand * (wide * 0.5 + 0.06));
        let out = side * hand;
        // Tipped up off the lip and leaning away from the split.
        let tip = 0.45 + 0.5 * hash(k + 33);
        let rise = (f.up * tip + out * (1.0 - tip * 0.6)).normalize_or(f.up);
        let long = rise * 0.68 * size * up;
        let broad = way * 0.3 * size + out * (hash(k + 7) - 0.5) * 0.1;
        let thick = rise.cross(way).normalize_or(f.up) * 0.09 * size * hand;
        // Thrown a little clear of the lip.
        let foot = foot + out * 0.08 * up + f.up * 0.03;
        let corner = |a: f32, b: f32, c: f32| {
            let narrow = 1.0 - 0.55 * b;
            foot + broad * a * narrow + long * b + thick * c
        };
        let mut face = |c: [Vec3; 4], shade: usize| {
            let middle = (c[0] + c[1] + c[2] + c[3]) * 0.25;
            faces[n] = (c, shade, middle.distance_squared(eye));
            n += 1;
        };
        for c in [-1.0f32, 1.0] {
            let shade = usize::from(c * hand < 0.0);
            face(
                [
                    corner(-1.0, 0.0, c),
                    corner(1.0, 0.0, c),
                    corner(1.0, 1.0, c),
                    corner(-1.0, 1.0, c),
                ],
                shade,
            );
        }
        for a in [-1.0f32, 1.0] {
            face(
                [
                    corner(a, 0.0, -1.0),
                    corner(a, 0.0, 1.0),
                    corner(a, 1.0, 1.0),
                    corner(a, 1.0, -1.0),
                ],
                2,
            );
        }
        face(
            [
                corner(-1.0, 1.0, -1.0),
                corner(1.0, 1.0, -1.0),
                corner(1.0, 1.0, 1.0),
                corner(-1.0, 1.0, 1.0),
            ],
            1,
        );
    }
    faces[..n].sort_unstable_by(|a, b| b.2.total_cmp(&a.2));
    for (c, shade, _) in &faces[..n] {
        sketch.quad(c[0], c[1], c[2], c[3], SLAB[*shade]);
    }
}

/// **The blade**, a lever's length: from the point in the wound, through her
/// hands, and well on past them; black and flat with a clear bright edge
/// down both sides.
fn blade(sketch: &mut Sketch, eye: Vec3, hands: Vec3, point: Vec3) {
    let way = point - hands;
    let long = way.length();
    if long < 0.05 {
        return;
    }
    let along = way / long;
    let side = along.cross(eye - hands).normalize_or(Vec3::X);
    let butt = hands - along * 1.35;
    let tip = point + along * 0.12;
    let shape = [
        (butt, 0.045),
        (hands - along * 0.15, 0.05),
        (hands + along * 0.22, 0.14),
        (hands + way * 0.7, 0.10),
        (tip, 0.008),
    ];
    let near = (eye - hands).normalize_or(Vec3::Y);
    for (wider, colour, off) in [(0.05, LINE, 0.0), (0.0, DARK, 0.03)] {
        for pair in shape.windows(2) {
            let ((a, wa), (b, wb)) = (pair[0], pair[1]);
            let (wa, wb) = (wa + wider, wb + wider);
            let off = near * off;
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

fn draw(sketch: &mut Sketch, world: &sim::World, mut s: Scene, eye: Vec3) {
    // **A slash on a body is turned to whoever looks**, and drawn just clear
    // of it: a body has no flat face for it to lie in.
    if !s.surface.plate {
        let up = (eye - s.blade).normalize_or(s.surface.up);
        let across = Vec3::Y.cross(up).normalize_or(Vec3::X);
        s.surface.up = up;
        s.surface.ax = [across, up.cross(across)];
        s.surface.centre = s.blade + up * 0.45;
    }
    let age = s.age;
    let arrives = LeverPhase::arrives();
    let wrenches = LeverPhase::wrenches();
    let leaves = LeverPhase::leaves();
    let since = |at: u16| f32::from(age.saturating_sub(at));
    if let Some((head, there)) = run_of(age) {
        shadow_run(sketch, world, &s, head, there);
    }
    let held = age >= arrives && age < leaves;
    // Where she came up, on the floor: gone once she has her weight down.
    if held && s.hold == LeverHold::Ground {
        let wide = 0.6 * (1.0 - smooth(since(arrives) / 8.0));
        if wide > 0.05 {
            pool(sketch, s.to, wide, u32::from(age));
        }
    }
    // The split: a hairline as the blade goes in, several times as wide two
    // frames into the wrench, and gone soon after she is.
    if age >= arrives && s.hold != LeverHold::Nobody {
        let haul = if age >= wrenches {
            (since(wrenches) + 2.0).min(3.0) / 3.0
        } else {
            0.0
        };
        let shut = 1.0 - smooth(since(leaves) / 9.0);
        // Across her line, so that it opens to her left and right.
        let her = Vec3::new(s.blade.x - s.to.x, 0.0, s.blade.z - s.to.z);
        let her = her.normalize_or((s.to - s.from).normalize_or(Vec3::Z));
        let plate = s.surface.plate;
        let across = s.surface.up.cross(her).normalize_or(s.surface.ax[1]);
        let (way, long, hair, wide) = if plate {
            (across, 1.7 + 0.6 * haul, 0.075, 0.45)
        } else {
            // A slash, aslant, much smaller and with nothing thrown up.
            let level = s.surface.ax[0];
            (
                (level + Vec3::Y * 0.7).normalize(),
                0.7 + 0.25 * haul,
                0.03,
                0.13,
            )
        };
        let wide = (hair + wide * haul) * shut;
        let at = if plate { s.blade } else { s.surface.centre };
        split(sketch, &s.surface, at, way, long * shut.sqrt(), wide);
        if plate && age >= wrenches {
            let up = smooth((since(wrenches) + 2.0) / 3.0);
            // A beat of overshoot as they are kicked.
            let kick = up + 0.35 * (1.0 - smooth((since(wrenches) - 2.0) / 5.0)) * up;
            let there = 1.0 - smooth(since(leaves) / 7.0);
            slabs(sketch, eye, &s.surface, s.blade, way, wide, kick, there);
        }
    }
    // The blade is in her hands from the frame she comes up to the frame she
    // goes.
    if held {
        blade(sketch, eye, s.hands, s.blade);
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
