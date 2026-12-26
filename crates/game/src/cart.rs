//! **The cart, drawn** (`sim::cart`): a war sledge on two skids, iron-shod,
//! the film's shapes (`docs/world/intro/staging.md` section 3).
//!
//! Every mesh is built once, at startup, and the whole is **posed** each frame
//! from the record: where it stands and how it lies, how far open it is, who
//! hauls a line and who is lashed. Nothing here keeps a clock of its own, so a
//! rollback cannot make it pop.
//!
//! The outriggers, flukes and the second bow are drawn and are not solid: the
//! simulation stands a body on the deck and stops it on the mast, the two
//! engines and the two drums (`sim::cart_shape`, whose sizes these are).

use bevy::prelude::*;
use sim::arena::ArenaId;
use sim::cart::{Cart, slope};
use sim::cart_shape as shape;
use sim::state::{MAX_PLAYERS, World};

use crate::paint::Paint;
use crate::shapes::{self, Brush};
use crate::{Sim, Torsos, platform};

const WOOD: [f32; 3] = [0.46, 0.31, 0.17];
const DARK: [f32; 3] = [0.25, 0.16, 0.10];
const IRON: [f32; 3] = [0.22, 0.24, 0.29];
const BRIGHT: [f32; 3] = [0.50, 0.52, 0.56];
const LINE: [f32; 3] = [0.72, 0.60, 0.38];
const HEMP: [f32; 3] = [0.36, 0.26, 0.14];
const CRIMSON: [f32; 3] = [0.45, 0.08, 0.08];
const GOLD: [f32; 3] = [0.82, 0.62, 0.18];

const DECK: f32 = 1.5;

/// A part of the cart that moves on its own, by which side of it is on.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Part {
    /// Everything that stands still on the cart, and the root of the rest.
    Frame,
    /// One of an outrigger's two arms: the side, and which of the two.
    Arm(usize, usize),
    Beam(usize),
    Fluke(usize),
    Post(usize),
    Head(usize),
    Bow(usize, usize),
    String(usize, usize),
}

/// A rope outside the cart's own frame, laid in the world.
#[derive(Component, Clone, Copy)]
pub enum Rope {
    /// A seat's hauling line, its two halves.
    Haul(usize, usize),
    /// The lines from a lashed body to the mast: seat, side, half.
    Lash(usize, usize, usize),
    /// The turns round a lashed waist, and round the mast.
    Waist(usize),
    Hoop(usize),
}

/// The mesh under construction: parts added in the frame of the whole.
struct Build {
    mesh: Option<Mesh>,
    brush: Brush,
}

impl Build {
    fn new() -> Build {
        Build {
            mesh: None,
            brush: Brush {
                palette: look::palette::of(ArenaId::PROVING_GROUND),
                edge: look::edge::EDGE,
            },
        }
    }

    fn add(&mut self, mut part: Mesh, at: Transform) {
        part.remove_attribute(Mesh::ATTRIBUTE_UV_0);
        let part = part.transformed_by(at);
        match &mut self.mesh {
            None => self.mesh = Some(part),
            // Both are positions, normals and colours, by construction.
            Some(m) => m.merge(&part).expect("one vertex layout"),
        }
    }

    /// A timber or a plate: a box with its edges taken off.
    fn boxed(&mut self, rgb: [f32; 3], centre: Vec3, size: Vec3, turn: Quat) {
        let bevel = (size.min_element() * 0.2).min(0.07);
        let part = shapes::chamfered_box(size, bevel, Some((centre, rgb, &self.brush)));
        self.add(
            part,
            Transform::from_translation(centre).with_rotation(turn),
        );
    }

    fn block(&mut self, rgb: [f32; 3], centre: Vec3, size: Vec3) {
        self.boxed(rgb, centre, size, Quat::IDENTITY);
    }

    fn turned(&mut self, rgb: [f32; 3], mut part: Mesh, half: Vec3, at: Transform) {
        shapes::paint(&mut part, half, at.translation, rgb, &self.brush);
        self.add(part, at);
    }

    /// A round bar from `a` to `b`.
    fn rod(&mut self, rgb: [f32; 3], a: Vec3, b: Vec3, wide: f32) {
        let long = a.distance(b);
        let part = Cylinder::new(wide * 0.5, long)
            .mesh()
            .resolution(10)
            .build();
        self.turned(
            rgb,
            part,
            Vec3::new(wide * 0.5, long * 0.5, wide * 0.5),
            between(a, b),
        );
    }

    /// A point from `a` out to `b`.
    fn spike(&mut self, rgb: [f32; 3], a: Vec3, b: Vec3, wide: f32) {
        let long = a.distance(b);
        let part = Cone::new(wide * 0.5, long).mesh().resolution(8).build();
        self.turned(
            rgb,
            part,
            Vec3::new(wide * 0.5, long * 0.5, wide * 0.5),
            between(a, b),
        );
    }

    /// A square beam from `a` to `b`.
    fn beam(&mut self, rgb: [f32; 3], a: Vec3, b: Vec3, wide: f32) {
        let at = between(a, b);
        self.boxed(
            rgb,
            at.translation,
            Vec3::new(wide, a.distance(b), wide),
            at.rotation,
        );
    }

    fn done(self) -> Mesh {
        self.mesh.expect("a part has something in it")
    }
}

/// Standing from `a` to `b`, along its own `y`.
fn between(a: Vec3, b: Vec3) -> Transform {
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()))
}

fn mast_foot() -> Vec3 {
    Vec3::new(-1.5, DECK, 0.0)
}

/// Skids, hull, deck, rails, mast, stays, drums and the seal.
fn frame() -> Mesh {
    let mut b = Build::new();
    for side in [-2.0f32, 2.0] {
        // The skid, iron-shod, its nose turned up.
        b.block(DARK, Vec3::new(0.0, 0.22, side), Vec3::new(14.0, 0.30, 0.5));
        b.block(
            IRON,
            Vec3::new(0.0, 0.05, side),
            Vec3::new(14.0, 0.10, 0.58),
        );
        b.beam(
            DARK,
            Vec3::new(6.9, 0.2, side),
            Vec3::new(8.2, 1.0, side),
            0.4,
        );
        b.beam(
            IRON,
            Vec3::new(6.9, 0.03, side),
            Vec3::new(8.3, 0.9, side),
            0.14,
        );
        for x in [-5.0f32, -1.5, 2.0, 5.0] {
            b.block(IRON, Vec3::new(x, 0.65, side), Vec3::new(0.32, 0.7, 0.32));
            b.beam(
                IRON,
                Vec3::new(x + 0.9, 0.35, side),
                Vec3::new(x + 0.1, 0.95, side),
                0.14,
            );
        }
    }
    // The bar between the noses, which the hauling lines are made fast to.
    b.rod(
        IRON,
        Vec3::new(8.2, 1.0, -2.3),
        Vec3::new(8.2, 1.0, 2.3),
        0.22,
    );
    // The hull, strapped.
    b.block(DARK, Vec3::new(0.0, 1.05, 0.0), Vec3::new(13.0, 0.5, 4.6));
    for x in [-6.3f32, -3.2, 0.0, 3.2, 6.3] {
        b.block(IRON, Vec3::new(x, 1.04, 0.0), Vec3::new(0.26, 0.56, 4.72));
        for z in [-2.38f32, 2.38] {
            for y in [0.9, 1.18] {
                b.block(BRIGHT, Vec3::new(x, y, z), Vec3::splat(0.09));
            }
        }
    }
    // Thirteen planks, each a little its own colour.
    for n in 0..13 {
        let x = -6.0 + n as f32;
        let k = 0.9 + 0.2 * shapes::hash01(n, 7, 3);
        let rgb = [WOOD[0] * k, WOOD[1] * k, WOOD[2] * k];
        b.block(rgb, Vec3::new(x, 1.38, 0.0), Vec3::new(0.95, 0.24, 5.0));
    }
    for side in [-2.45f32, 2.45] {
        b.block(
            IRON,
            Vec3::new(0.0, 1.40, side),
            Vec3::new(13.2, 0.24, 0.18),
        );
        for x in [-6.0f32, -4.5, -3.0] {
            b.block(WOOD, Vec3::new(x, 1.95, side), Vec3::new(0.18, 1.0, 0.18));
            b.block(IRON, Vec3::new(x, 2.45, side), Vec3::new(0.24, 0.1, 0.24));
        }
        b.block(
            WOOD,
            Vec3::new(-4.5, 2.38, side),
            Vec3::new(3.2, 0.14, 0.14),
        );
    }
    // The prow: an iron cap and two spikes.
    b.block(IRON, Vec3::new(6.6, 1.15, 0.0), Vec3::new(0.3, 0.75, 4.9));
    for z in [-1.7f32, 0.0, 1.7] {
        b.spike(BRIGHT, Vec3::new(6.7, 1.1, z), Vec3::new(7.7, 1.1, z), 0.3);
    }
    // The crowned seal, on each side: a crimson round and a gold crown.
    for side in [-1.0f32, 1.0] {
        let at = Vec3::new(1.4, 1.03, side * 2.34);
        let out = Vec3::Z * side;
        b.rod(GOLD, at, at + out * 0.08, 1.16);
        b.rod(CRIMSON, at + out * 0.05, at + out * 0.12, 0.96);
        let on = at + out * 0.14;
        b.block(
            GOLD,
            on + Vec3::new(0.0, -0.16, 0.0),
            Vec3::new(0.56, 0.14, 0.05),
        );
        for (x, high) in [(-0.22f32, 0.30), (0.0, 0.40), (0.22, 0.30)] {
            let foot = on + Vec3::new(x, -0.11, 0.0);
            b.spike(GOLD, foot, foot + Vec3::Y * high, 0.17);
        }
    }
    // The mast: three lengths, a band at each joint, a yard, two stays.
    let foot = mast_foot();
    b.block(IRON, foot + Vec3::Y * 0.1, Vec3::new(1.1, 0.2, 1.1));
    for k in 0..3 {
        let low = foot + Vec3::Y * (3.2 * k as f32);
        let high = low + Vec3::Y * 3.2;
        b.rod(DARK, low, high, 0.6 - 0.07 * k as f32);
        b.rod(
            IRON,
            low.lerp(high, 0.84),
            low.lerp(high, 0.92),
            0.69 - 0.07 * k as f32,
        );
    }
    let yard = foot + Vec3::Y * 7.4;
    b.rod(WOOD, yard - Vec3::Z * 1.1, yard + Vec3::Z * 2.4, 0.22);
    b.spike(
        WOOD,
        yard - Vec3::Z * 1.1,
        yard + Vec3::new(0.0, -0.3, -1.6),
        0.2,
    );
    for corner in [Vec3::new(-6.0, DECK, -2.3), Vec3::new(6.0, DECK, 2.3)] {
        b.rod(HEMP, yard, corner, 0.07);
    }
    b.spike(CRIMSON, foot + Vec3::Y * 9.6, foot + Vec3::Y * 10.6, 0.5);
    // The two drums of line, in iron cheeks.
    for side in [-1.4f32, 1.4] {
        let at = Vec3::new(1.6, DECK + 0.75, side);
        b.rod(LINE, at - Vec3::Z * 0.45, at + Vec3::Z * 0.45, 1.0);
        for k in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
            b.rod(
                HEMP,
                at + Vec3::Z * (k * 0.3 - 0.02),
                at + Vec3::Z * (k * 0.3 + 0.02),
                1.04,
            );
        }
        for k in [-0.5f32, 0.5] {
            let z = Vec3::Z * k;
            b.rod(IRON, at + z * 0.9, at + z * 1.14, 1.45);
            b.rod(BRIGHT, at + z * 1.1, at + z * 1.24, 0.3);
            for leg in [-0.55f32, 0.55] {
                b.beam(
                    IRON,
                    at + z * 1.2,
                    at + z * 1.2 + Vec3::new(leg, -0.72, 0.0),
                    0.14,
                );
            }
        }
    }
    b.done()
}

/// An outrigger's arm, along its own `y` from the hinge.
fn arm() -> Mesh {
    let mut b = Build::new();
    b.beam(IRON, Vec3::ZERO, Vec3::Y * 3.3, 0.3);
    b.rod(BRIGHT, Vec3::X * -0.3, Vec3::X * 0.3, 0.36);
    b.rod(
        BRIGHT,
        Vec3::new(-0.26, 3.25, 0.0),
        Vec3::new(0.26, 3.25, 0.0),
        0.3,
    );
    b.done()
}

/// An outrigger's skid.
fn beam() -> Mesh {
    let mut b = Build::new();
    b.block(DARK, Vec3::ZERO, Vec3::new(10.0, 0.4, 0.7));
    b.block(
        IRON,
        Vec3::new(0.0, -0.21, 0.0),
        Vec3::new(10.0, 0.08, 0.76),
    );
    for x in [-4.6f32, -1.5, 1.5, 4.6] {
        b.block(IRON, Vec3::new(x, 0.0, 0.0), Vec3::new(0.24, 0.46, 0.76));
    }
    b.rod(DARK, Vec3::X * 4.9, Vec3::new(6.2, 0.8, 0.0), 0.45);
    b.spike(
        BRIGHT,
        Vec3::new(-5.0, 0.0, 0.0),
        Vec3::new(-5.7, -0.15, 0.0),
        0.4,
    );
    b.done()
}

/// A fluke: its arm and its blade, along its own `y` from the hinge.
fn fluke() -> Mesh {
    let mut b = Build::new();
    b.beam(IRON, Vec3::ZERO, Vec3::Y * 2.0, 0.42);
    let blade = Cone::new(0.5, 1.0).mesh().resolution(8).build();
    b.turned(
        IRON,
        blade,
        Vec3::splat(0.5),
        Transform::from_translation(Vec3::Y * 2.6).with_scale(Vec3::new(1.9, 1.8, 0.5)),
    );
    b.block(BRIGHT, Vec3::Y * 1.78, Vec3::new(1.95, 0.14, 0.55));
    b.done()
}

/// An engine's post, a metre high, from the deck.
fn post() -> Mesh {
    let mut b = Build::new();
    let part = ConicalFrustum {
        radius_top: 0.3,
        radius_bottom: 0.45,
        height: 1.0,
    }
    .mesh()
    .resolution(9)
    .build();
    b.turned(
        IRON,
        part,
        Vec3::new(0.45, 0.5, 0.45),
        Transform::from_translation(Vec3::Y * 0.5),
    );
    b.done()
}

/// The stock and its iron, about the pivot, looking along `x`.
fn head() -> Mesh {
    let mut b = Build::new();
    b.block(IRON, Vec3::new(0.0, -0.12, 0.0), Vec3::new(0.8, 0.3, 0.7));
    b.block(DARK, Vec3::new(0.45, 0.06, 0.0), Vec3::new(3.1, 0.36, 0.38));
    for x in [-0.9f32, 0.5, 1.7] {
        b.block(IRON, Vec3::new(x, 0.06, 0.0), Vec3::new(0.14, 0.44, 0.46));
    }
    // The winding wheel at the back.
    b.rod(
        BRIGHT,
        Vec3::new(-1.0, 0.06, -0.42),
        Vec3::new(-1.0, 0.06, 0.42),
        0.1,
    );
    for z in [-0.42f32, 0.42] {
        b.rod(
            IRON,
            Vec3::new(-1.0, 0.06, z - 0.05),
            Vec3::new(-1.0, 0.06, z + 0.05),
            0.6,
        );
    }
    // Loaded: a shaft, barbs and a head.
    let nose = 1.7f32;
    b.rod(
        BRIGHT,
        Vec3::new(nose - 1.0, 0.32, 0.0),
        Vec3::new(nose + 1.1, 0.32, 0.0),
        0.13,
    );
    b.spike(
        IRON,
        Vec3::new(nose + 1.05, 0.32, 0.0),
        Vec3::new(nose + 1.8, 0.32, 0.0),
        0.42,
    );
    for z in [-1.0f32, 1.0] {
        b.beam(
            IRON,
            Vec3::new(nose + 1.1, 0.32, 0.0),
            Vec3::new(nose + 0.6, 0.32, z * 0.3),
            0.08,
        );
    }
    b.done()
}

/// One limb of a bow, along its own `y` from the nose.
fn bow() -> Mesh {
    let mut b = Build::new();
    b.beam(IRON, Vec3::ZERO, Vec3::Y * 0.75, 0.18);
    b.beam(IRON, Vec3::Y * 0.7, Vec3::Y * 1.3, 0.12);
    b.rod(BRIGHT, Vec3::X * -0.12, Vec3::X * 0.12, 0.16);
    b.done()
}

/// A metre of rope along `y`.
fn cord(wide: f32, rgb: [f32; 3]) -> Mesh {
    let mut b = Build::new();
    b.rod(rgb, Vec3::Y * -0.5, Vec3::Y * 0.5, wide);
    b.done()
}

/// Turns of rope flat about a point.
fn turns(wide: f32, deep: f32) -> Mesh {
    let mut b = Build::new();
    for y in [-0.028f32, 0.03] {
        let at = |k: u32| {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            Vec3::new(a.cos() * deep, y, a.sin() * wide)
        };
        for k in 0..12 {
            b.rod(HEMP, at(k), at(k + 1), 0.04);
        }
    }
    b.done()
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let paint = paints.add(Paint::white());
    let part = |commands: &mut Commands, mesh: Handle<Mesh>, what: Part| {
        commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(paint.clone()),
                Transform::default(),
                Visibility::Hidden,
                what,
            ))
            .id()
    };
    let root = part(&mut commands, meshes.add(frame()), Part::Frame);
    let (arm, beam, fluke) = (meshes.add(arm()), meshes.add(beam()), meshes.add(fluke()));
    let (post, head, bow) = (meshes.add(post()), meshes.add(head()), meshes.add(bow()));
    let string = meshes.add(cord(0.07, LINE));
    let mut children = Vec::new();
    for side in 0..2 {
        for k in 0..2 {
            children.push(part(&mut commands, arm.clone(), Part::Arm(side, k)));
            children.push(part(&mut commands, bow.clone(), Part::Bow(side, k)));
            children.push(part(&mut commands, string.clone(), Part::String(side, k)));
        }
        children.push(part(&mut commands, beam.clone(), Part::Beam(side)));
        children.push(part(&mut commands, fluke.clone(), Part::Fluke(side)));
        children.push(part(&mut commands, post.clone(), Part::Post(side)));
        children.push(part(&mut commands, head.clone(), Part::Head(side)));
    }
    for c in children {
        commands
            .entity(c)
            .insert((ChildOf(root), Visibility::Inherited));
    }
    let haul = meshes.add(cord(0.11, LINE));
    let lash = meshes.add(cord(0.04, HEMP));
    let waist = meshes.add(turns(0.2, 0.17));
    let hoop = meshes.add(turns(0.34, 0.34));
    let mut rope = |mesh: Handle<Mesh>, what: Rope| {
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(paint.clone()),
            Transform::default(),
            Visibility::Hidden,
            what,
        ));
    };
    for seat in 0..MAX_PLAYERS {
        for half in 0..2 {
            rope(haul.clone(), Rope::Haul(seat, half));
            for side in 0..2 {
                rope(lash.clone(), Rope::Lash(seat, side, half));
            }
        }
        rope(waist.clone(), Rope::Waist(seat));
        rope(hoop.clone(), Rope::Hoop(seat));
    }
}

fn v3(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

/// Where the cart is between two snapshots, and how far open.
struct Pose {
    at: Transform,
    open: f32,
}

/// The turn of a cart: its heading, then its pitch and roll.
fn turned(heading: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_rotation_y(-heading * std::f32::consts::TAU)
        * Quat::from_rotation_z(pitch.atan())
        * Quat::from_rotation_x(-roll.atan())
}

fn posed(prev: &Cart, cur: &Cart, k: f32) -> Pose {
    let f = |x: sim::Fx| x.to_f32_for_render();
    // A cart that has just been put down is not slid there from nowhere.
    let prev = if prev.there { prev } else { cur };
    let mut off = f(cur.heading) - f(prev.heading);
    off -= off.round();
    let mix = |a: sim::Fx, b: sim::Fx| f(a) + (f(b) - f(a)) * k;
    let all = sim::tuning::cart_open_frames() as f32;
    Pose {
        at: Transform::from_translation(v3(prev.pos).lerp(v3(cur.pos), k)).with_rotation(turned(
            f(prev.heading) + off * k,
            mix(slope(prev.pitch), slope(cur.pitch)),
            mix(slope(prev.roll), slope(cur.roll)),
        )),
        open: (prev.open as f32 + (cur.open as f32 - prev.open as f32) * k) / all,
    }
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

fn swung(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    let (a, b) = (a.normalize(), b.normalize());
    Quat::IDENTITY.slerp(Quat::from_rotation_arc(a, b), k) * a
}

fn along(from: Vec3, dir: Vec3) -> Transform {
    Transform::from_translation(from).with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
}

/// Where each part is, `s` seconds into an opening of four and a half.
fn part(what: Part, s: f32) -> Transform {
    let z = |side: usize| if side == 0 { -1.0f32 } else { 1.0 };
    // An outrigger: slow to start, fast at the end, one small bounce.
    let out = |side: usize| {
        let lands = if side == 0 { 1.4 } else { 1.9 };
        let fallen = ((s - (lands - 1.3)) / 1.3).clamp(0.0, 1.0);
        let since = (s - lands).max(0.0);
        let bounce = (-since * 5.0).exp() * (since * 11.0).sin().abs();
        fallen * fallen * fallen - 0.09 * bounce
    };
    // The engines: the first rises, the second unfolds beside it.
    let risen = |side: usize| {
        if side == 0 {
            ramp(s, 1.6, 3.0)
        } else {
            ramp(s, 2.9, 4.2)
        }
    };
    let engine = |side: usize| {
        let folded = if side == 0 { 1.0 } else { ramp(s, 2.9, 4.5) };
        let base = Vec3::new(4.6, DECK, 1.3 * z(side) * (0.45 + 0.55 * folded));
        let up = risen(side);
        let pivot = base + Vec3::Y * (0.35 + 1.15 * up);
        let fwd = Vec3::new(1.0, 0.18 * up, 0.0).normalize();
        (base, pivot, fwd, up)
    };
    match what {
        Part::Frame => Transform::default(),
        Part::Arm(side, k) => {
            let hinge = Vec3::new([-4.0, 3.0][k], 1.1, z(side) * 2.55);
            let up = Vec3::new(0.0, 2.3, z(side) * 0.3);
            let down = Vec3::new(0.0, -0.9, z(side) * 3.2);
            // Stowed it is drawn in on itself, so that nothing stands over
            // the heads of whoever is on the deck.
            let long = 0.42 + 0.58 * out(side).clamp(0.0, 1.0);
            along(hinge, swung(up, down, out(side))).with_scale(Vec3::new(1.0, long, 1.0))
        }
        Part::Beam(side) => {
            let out = out(side);
            let up = Vec3::new(-0.5, 2.3, z(side) * 2.85);
            let down = Vec3::new(-0.5, 0.2, z(side) * 5.8);
            let lift = (std::f32::consts::PI * out.clamp(0.0, 1.0)).sin() * 1.2;
            Transform::from_translation(up.lerp(down, out) + Vec3::Y * lift)
        }
        Part::Fluke(side) => {
            let hinge = Vec3::new(-2.0, 1.0, z(side) * 2.6);
            // Stowed it lies back along the hull, out of the way of the deck.
            let down = ramp(s, 1.7, 3.1);
            let dir = swung(
                Vec3::new(-1.0, 0.02, z(side) * 0.08),
                Vec3::new(-0.45, -0.55, z(side) * 1.1),
                down,
            );
            let small = 0.55 + 0.45 * down;
            along(hinge, dir).with_scale(Vec3::new(small, 1.0, small))
        }
        Part::Post(side) => {
            let (base, pivot, _, _) = engine(side);
            Transform::from_translation(base).with_scale(Vec3::new(1.0, pivot.y - base.y, 1.0))
        }
        Part::Head(side) => {
            let (_, pivot, fwd, _) = engine(side);
            Transform::from_translation(pivot).with_rotation(Quat::from_rotation_arc(Vec3::X, fwd))
        }
        Part::Bow(side, k) => {
            let (_, pivot, fwd, up) = engine(side);
            let (from, to) = limb(pivot, fwd, up, k);
            along(from, (to - from).normalize())
        }
        Part::String(side, k) => {
            let (_, pivot, fwd, up) = engine(side);
            let (_, end) = limb(pivot, fwd, up, k);
            let notch = pivot - fwd * (0.4 + 0.4 * up);
            let mut t = between(end, notch);
            t.scale = Vec3::new(1.0, end.distance(notch), 1.0);
            t
        }
    }
}

/// A bow's limb, from the nose to its tip: folded back until the engine is up.
fn limb(pivot: Vec3, fwd: Vec3, up: f32, k: usize) -> (Vec3, Vec3) {
    let side = if k == 0 { -1.0f32 } else { 1.0 };
    let nose = pivot + fwd * 1.7;
    let end = nose + Vec3::new(-0.6 - 0.65 * (1.0 - up), 0.0, side * (0.3 + 1.1 * up));
    (nose, nose + (end - nose).normalize() * 1.3)
}

/// A cord from `a` to `b`.
fn laid(a: Vec3, b: Vec3) -> Transform {
    let long = a.distance(b).max(0.001);
    let mut t = between(a, a + (b - a).normalize_or(Vec3::Y) * long);
    t.scale = Vec3::new(1.0, long, 1.0);
    t
}

/// The two halves of a line from `a` to `b` that hangs `slack` in the middle.
fn hung(a: Vec3, b: Vec3, slack: f32, half: usize) -> Transform {
    let mid = a.lerp(b, 0.5) - Vec3::Y * slack;
    if half == 0 {
        laid(a, mid)
    } else {
        laid(mid, b)
    }
}

/// **How a lashed body sways**: out against the turn, and a little with the
/// ground going by. Drawing only, and a function of the snapshot.
pub fn sway(prev: &World, cur: &World, seat: usize) -> Quat {
    let c = &cur.cart;
    if !c.there || c.lashed & (1 << seat) == 0 {
        return Quat::IDENTITY;
    }
    let speed = v3(c.vel).length();
    let turn = (prev.cart.turn.to_f32_for_render() + c.turn.to_f32_for_render())
        * 0.5
        * std::f32::consts::TAU;
    let (fwd, side) = c.axes();
    let (fwd, side) = (v3(fwd), v3(side));
    let t = cur.frame as f32 / sim::TICK_HZ as f32;
    let own = seat as f32 * 1.7;
    let going = (speed / 20.0).min(1.0);
    let across = (-turn * speed * 0.05).clamp(-0.3, 0.3) + going * 0.07 * (t * 5.2 + own).sin();
    let back = going * 0.05 * (t * 4.1 + own * 2.0).sin();
    // Leaning the head toward `side` turns about the length, and so on.
    Quat::from_axis_angle(fwd, across) * Quat::from_axis_angle(side, back)
}

pub fn place(
    sim: Res<Sim>,
    torsos: Res<Torsos>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility), Without<Rope>>,
    mut ropes: Query<(&Rope, &mut Transform, &mut Visibility), Without<Part>>,
) {
    let cart = sim.cur.cart;
    let pose = posed(&sim.prev.cart, &cart, sim.clock.alpha());
    let s = pose.open.clamp(0.0, 1.0) * 4.5;
    for (&what, mut tf, mut seen) in &mut parts {
        if what == Part::Frame {
            *tf = pose.at;
            seen.set_if_neq(if cart.there {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        } else if cart.there {
            *tf = part(what, s);
        }
    }
    let at = |p: Vec3| pose.at.transform_point(p);
    let mast = mast_foot();
    for (&what, mut tf, mut seen) in &mut ropes {
        let seat = match what {
            Rope::Haul(i, _) | Rope::Lash(i, _, _) | Rope::Waist(i) | Rope::Hoop(i) => i,
        };
        let bit = 1u8 << seat;
        let mask = match what {
            Rope::Haul(..) => cart.hauling,
            _ => cart.lashed,
        };
        let shown = cart.there && mask & bit != 0;
        seen.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        // The body's hips and the way its shoulders lie, as drawn.
        let (hips, turn) = torsos.0[seat][1];
        let waist = hips + turn * Vec3::Y * 0.06;
        *tf = match what {
            Rope::Haul(_, half) => {
                let nose = at(v3(shape::NOSE) + Vec3::Y * 0.6);
                let far = sim.cur.players[seat].pos;
                let slack = (sim::tuning::cart_haul_length().to_f32_for_render()
                    - nose.distance(v3(far)))
                .clamp(0.0, 1.0)
                    * 0.9;
                hung(nose, waist, slack + 0.04, half)
            }
            Rope::Lash(_, side, half) => {
                let edge = if side == 0 { -1.0f32 } else { 1.0 };
                let from = waist + turn * Vec3::new(edge * 0.19, 0.0, 0.0);
                let toward = (from - at(mast)) * Vec3::new(1.0, 0.0, 1.0);
                let on = at(mast + Vec3::Y * 1.15)
                    + toward.normalize_or(Vec3::X) * 0.32
                    + turn * Vec3::new(edge * 0.12, 0.0, 0.0);
                hung(from, on, 0.1, half)
            }
            Rope::Waist(_) => Transform::from_translation(waist).with_rotation(turn),
            Rope::Hoop(_) => {
                Transform::from_translation(at(mast + Vec3::Y * (0.92 + 0.055 * seat as f32)))
                    .with_rotation(pose.at.rotation)
            }
        };
    }
}

/// `SHOT_CART_EYE=x,y,z[,h]`: a camera that goes with the cart, that far from
/// it in the world, looking at a point `h` over its middle. For pictures.
pub fn shot_eye(sim: &Sim) -> Option<(Vec3, Vec3)> {
    static EYE: std::sync::OnceLock<Option<[f32; 4]>> = std::sync::OnceLock::new();
    let e = (*EYE.get_or_init(|| {
        let v: Vec<f32> = platform::env("SHOT_CART_EYE")?
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
        (v.len() >= 3).then(|| [v[0], v[1], v[2], v.get(3).copied().unwrap_or(2.0)])
    }))?;
    if !sim.cur.cart.there {
        return None;
    }
    let mid = posed(&sim.prev.cart, &sim.cur.cart, sim.clock.alpha())
        .at
        .translation;
    Some((mid + Vec3::new(e[0], e[1], e[2]), mid + Vec3::Y * e[3]))
}
