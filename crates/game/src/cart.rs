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

pub(crate) mod crew;

use bevy::prelude::*;
use sim::arena::ArenaId;
use sim::cart::{Cart, FarEnd, IronState, slope};
use sim::cart_shape as shape;
use sim::state::{MAX_PLAYERS, World};

use crate::paint::Paint;
use crate::shapes::{self, Brush};
use crate::{Sim, Torsos, platform};

const WOOD: [f32; 3] = [0.46, 0.31, 0.17];
const DARK: [f32; 3] = [0.25, 0.16, 0.10];
const IRON: [f32; 3] = [0.22, 0.24, 0.29];
const BRIGHT: [f32; 3] = [0.50, 0.52, 0.56];
const LINE: [f32; 3] = [0.90, 0.78, 0.50];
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
    /// The iron lying ready on a stock.
    Loaded(usize),
    /// A drum of line, which turns as line runs off it.
    Drum(usize),
    /// A rope axe in the recorded crew's hands, on the drum's side.
    Axe(usize),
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
    // The legs the two drums of line turn on.
    for side in [-1.4f32, 1.4] {
        let at = drum_at(side);
        for k in [-0.5f32, 0.5] {
            let z = Vec3::Z * k;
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

/// A two-handed rope axe, grip at the origin, cutting edge under +x.
fn rope_axe() -> Mesh {
    let mut b = Build::new();
    b.rod(DARK, Vec3::X * (-0.36), Vec3::X * 2.08, 0.11);
    for x in [-0.32, -0.12, 0.20, 1.70, 1.81] {
        b.rod(HEMP, Vec3::X * x, Vec3::X * (x + 0.09), 0.16);
    }
    b.block(IRON, Vec3::new(1.99, 0.02, 0.), Vec3::new(0.33, 0.36, 0.18));
    b.block(
        BRIGHT,
        Vec3::new(1.99, -0.21, 0.),
        Vec3::new(0.52, 0.20, 0.11),
    );
    b.block(
        [0.93, 0.95, 1.],
        Vec3::new(1.99, -0.33, 0.),
        Vec3::new(0.62, 0.07, 0.06),
    );
    b.done()
}

fn drum_at(side: f32) -> Vec3 {
    Vec3::new(1.6, DECK + 0.75, side)
}

/// A drum: line wound on a barrel between two iron cheeks, spoked so that
/// its turning shows. About its own middle, its axle along `z`.
fn drum() -> Mesh {
    let mut b = Build::new();
    b.rod(LINE, -Vec3::Z * 0.45, Vec3::Z * 0.45, 1.0);
    for k in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
        b.rod(
            HEMP,
            Vec3::Z * (k * 0.3 - 0.02),
            Vec3::Z * (k * 0.3 + 0.02),
            1.04,
        );
    }
    // Lashings along the barrel: what shows it going round.
    for a in 0..5 {
        let (s, c) = (a as f32 / 5.0 * std::f32::consts::TAU).sin_cos();
        let on = Vec3::new(c, s, 0.0) * 0.5;
        b.rod(DARK, on - Vec3::Z * 0.44, on + Vec3::Z * 0.44, 0.09);
    }
    for k in [-0.5f32, 0.5] {
        let z = Vec3::Z * k;
        b.rod(IRON, z * 0.9, z * 1.14, 1.45);
        for a in 0..3 {
            let (s, c) = (a as f32 / 3.0 * std::f32::consts::PI).sin_cos();
            let arm = Vec3::new(c, s, 0.0) * 0.68;
            b.beam(BRIGHT, z * 1.18 - arm, z * 1.18 + arm, 0.11);
        }
        // One white boss off the middle, the eye follows it.
        b.block(
            [0.85, 0.83, 0.75],
            z * 1.2 + Vec3::X * 0.5,
            Vec3::splat(0.2),
        );
    }
    b.done()
}

/// An iron: its point at the origin, its shaft back along `-x`.
fn iron() -> Mesh {
    let mut b = Build::new();
    b.rod(BRIGHT, Vec3::X * -IRON_LONG, Vec3::X * -0.5, 0.17);
    b.spike(IRON, Vec3::X * -0.6, Vec3::ZERO, 0.46);
    for z in [-1.0f32, 1.0] {
        b.beam(IRON, Vec3::X * -0.5, Vec3::new(-1.05, 0.0, z * 0.36), 0.09);
    }
    // The ring the line is made fast to, and a binding.
    b.rod(
        CRIMSON,
        Vec3::X * -(IRON_LONG - 0.25),
        Vec3::X * -(IRON_LONG - 0.7),
        0.24,
    );
    b.rod(
        IRON,
        Vec3::X * -IRON_LONG,
        Vec3::X * -(IRON_LONG - 0.14),
        0.36,
    );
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
    b.done()
}

/// Where the loaded iron's point lies, ahead of the pivot.
const LOADED: Vec3 = Vec3::new(3.5, 0.34, 0.0);
const IRON_LONG: f32 = 2.4;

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
    let axe = meshes.add(rope_axe());
    let (drum, dart) = (meshes.add(drum()), meshes.add(iron()));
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
        children.push(part(&mut commands, dart.clone(), Part::Loaded(side)));
        children.push(part(&mut commands, drum.clone(), Part::Drum(side)));
        children.push(part(&mut commands, axe.clone(), Part::Axe(side)));
    }
    for c in children {
        commands
            .entity(c)
            .insert((ChildOf(root), Visibility::Inherited));
    }
    let haul = meshes.add(cord(0.11, LINE));
    let lash = meshes.add(cord(0.045, [0.60, 0.42, 0.24]));
    // The pale running end on the new hand's hitch stays readable
    // against the darker old hemp even at the stern of a moving cart.
    let fresh = meshes.add(cord(0.07, LINE));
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
        let lash = if seat == sim::scene::RECRUIT {
            &fresh
        } else {
            &lash
        };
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

/// `x` turned to look along `d`, level across: yaw, then the climb.
fn facing(d: Vec3) -> Quat {
    Quat::from_rotation_y((-d.z).atan2(d.x))
        * Quat::from_rotation_z(d.y.atan2(Vec2::new(d.x, d.z).length()))
}

/// How an engine stands now, against how it unfolds: the turn about its pivot
/// that its crosshair or its line has given it, the pivot, and how far back
/// it has kicked.
struct Laid {
    pivot: Vec3,
    turn: Quat,
    kick: Vec3,
}

/// An engine's pivot, open, in the cart's frame.
fn pivot(side: usize) -> Vec3 {
    v3(shape::PIVOTS[side])
}

fn laid_on(
    prev: &Cart,
    cur: &Cart,
    k: f32,
    pose: &Transform,
    side: usize,
    lip: Option<Vec3>,
) -> Laid {
    let ahead = Vec3::new(1.0, 0.18, 0.0).normalize();
    let way = |c: &Cart| {
        let iron = &c.irons[side];
        let local = match iron.state {
            IronState::Loose => v3(iron.vel),
            _ => {
                pose.rotation.inverse()
                    * (lip.unwrap_or(v3(iron.at)) - pose.transform_point(pivot(side)))
            }
        };
        local.normalize_or(ahead)
    };
    let dir = way(prev).lerp(way(cur), k).normalize_or(ahead);
    let iron = &cur.irons[side];
    let fired = matches!(
        iron.state,
        IronState::Flying | IronState::Fast | IronState::Taut
    );
    let since = iron.clock as f32 + k;
    let back = if fired && since < 40.0 {
        0.7 * (-since / 7.0).exp() * (1.0 - (since / 40.0))
    } else {
        0.0
    };
    Laid {
        pivot: pivot(side),
        turn: facing(dir) * facing(ahead).inverse(),
        kick: -dir * back,
    }
}

impl Laid {
    fn on(&self, t: Transform) -> Transform {
        Transform {
            translation: self.pivot + self.kick + self.turn * (t.translation - self.pivot),
            rotation: self.turn * t.rotation,
            scale: t.scale,
        }
    }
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
        Part::Frame | Part::Axe(_) => Transform::default(),
        Part::Drum(side) => Transform::from_translation(drum_at(1.4 * z(side))),
        Part::Loaded(side) => {
            let (_, pivot, fwd, _) = engine(side);
            let turn = facing(fwd);
            Transform::from_translation(pivot + turn * LOADED).with_rotation(turn)
        }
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
            Transform::from_translation(pivot).with_rotation(facing(fwd))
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
    let pull = v3(c.line_pull(0).add(c.line_pull(1)));
    let back = going * 0.05 * (t * 4.1 + own * 2.0).sin()
        + (pull.dot(fwd) * (0.009 + 0.002 * own.sin())).clamp(-0.22, 0.22);
    // Leaning the head toward `side` turns about the length, and so on.
    Quat::from_axis_angle(fwd, across) * Quat::from_axis_angle(side, back)
}

pub fn place(
    sim: Res<Sim>,
    torsos: Res<Torsos>,
    hands: Res<crate::Hands>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility), Without<Rope>>,
    mut ropes: Query<(&Rope, &mut Transform, &mut Visibility), Without<Part>>,
) {
    let cart = sim.cur.cart;
    let pose = posed(&sim.prev.cart, &cart, sim.clock.alpha());
    let s = pose.open.clamp(0.0, 1.0) * 4.5;
    let k = sim.clock.alpha();
    let ground = sim.cur.heave.breach().map(|_| sim.cur.terrain());
    let laid: [Laid; 2] = std::array::from_fn(|side| {
        let lip = ground
            .as_ref()
            .and_then(|g| sim::irons::tow_lip(&sim.cur, side, g))
            .map(v3);
        laid_on(&sim.prev.cart, &cart, k, &pose.at, side, lip)
    });
    for (&what, mut tf, mut seen) in &mut parts {
        if let Part::Axe(side) = what {
            if let Some(pose) = crew::axe_pose(&sim, side, &hands, &pose.at) {
                *tf = pose;
                seen.set_if_neq(Visibility::Inherited);
            } else {
                seen.set_if_neq(Visibility::Hidden);
            }
            continue;
        }
        if let Part::Loaded(side) = what {
            seen.set_if_neq(if cart.irons[side].state == IronState::Loose {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        if what == Part::Frame {
            *tf = pose.at;
            seen.set_if_neq(if cart.there {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        } else if cart.there {
            let t = part(what, s);
            *tf = match what {
                Part::Head(side)
                | Part::Loaded(side)
                | Part::Bow(side, _)
                | Part::String(side, _) => laid[side].on(t),
                Part::Drum(side) => {
                    let out = drum_turned(&sim.prev.cart, &cart, k, side);
                    t.with_rotation(Quat::from_rotation_z(-out / 0.5))
                }
                _ => t,
            };
        }
    }
    let at = |p: Vec3| pose.at.transform_point(p);
    let mast = mast_foot();
    let slack = 0.14 - 0.13 * crew::strain(&cart);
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
                hung(from, on, slack, half)
            }
            Rope::Waist(_) => Transform::from_translation(waist).with_rotation(turn),
            Rope::Hoop(_) => {
                Transform::from_translation(at(mast + Vec3::Y * (0.92 + 0.055 * seat as f32)))
                    .with_rotation(pose.at.rotation)
            }
        };
    }
}

/// How much line has run off drum `side`, for its turning: what is out, and
/// wound back in while the engine is loaded again.
fn drum_turned(prev: &Cart, cur: &Cart, k: f32, side: usize) -> f32 {
    let (a, b) = (&prev.irons[side], &cur.irons[side]);
    let f = |x: sim::Fx| x.to_f32_for_render();
    let paid = match (a.state, b.state) {
        (IronState::Loose, _) | (_, IronState::Loose) => f(b.paid),
        // It bites, and the drum runs free to what it pays out to.
        (IronState::Flying, IronState::Fast) => f(a.paid),
        _ => f(a.paid) + (f(b.paid) - f(a.paid)) * k,
    };
    if b.state == IronState::Cut {
        let all = sim::tuning::cart_load_frames() as f32;
        return paid * (1.0 - (b.clock as f32 + k) / all);
    }
    paid
}

/// How many straight pieces a line is drawn as.
const PIECES: usize = 16;

/// A piece of a line, or the iron at its far end.
#[derive(Component, Clone, Copy)]
pub enum Cast {
    Piece(usize, usize),
    /// From the drum up to the engine.
    Feed(usize),
    Iron(usize),
}

pub fn setup_lines(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let paint = paints.add(Paint::white());
    // A metre long and a metre thick: scaled to its piece.
    let piece = meshes.add(cord(1.0, LINE));
    let dart = meshes.add(iron());
    let mut put = |mesh: Handle<Mesh>, what: Cast| {
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(paint.clone()),
            Transform::default(),
            Visibility::Hidden,
            what,
        ));
    };
    for k in 0..2 {
        for i in 0..PIECES {
            put(piece.clone(), Cast::Piece(k, i));
        }
        put(piece.clone(), Cast::Feed(k));
        put(dart.clone(), Cast::Iron(k));
    }
}

/// One line as it is this picture.
#[derive(Clone, Copy)]
struct Run {
    points: [Vec3; PIECES + 1],
    /// The iron: its point, and which way it points. `None` once it is gone.
    iron: Option<(Vec3, Vec3)>,
    feed: (Vec3, Vec3),
    shown: bool,
}

/// **Where an iron in the quarry is seen to stand**: on the flank of the
/// piece it holds that faces the cart, whichever way the back it holds by
/// has turned, so that it shows and is not buried. Drawing only.
fn stands_out(sim: &Sim, iron: &sim::cart::Iron, at: Vec3, out: Vec3) -> Vec3 {
    use sim::breed::quarry;
    let Some(l) = sim.cur.bred.live.get(iron.slot as usize) else {
        return at;
    };
    if !quarry::is(l) {
        return at;
    }
    let p = quarry::pieces(l)[iron.part as usize % quarry::PLATES];
    let (middle, along) = (v3(p.at), v3(p.along).normalize_or(Vec3::Y));
    let on_axis = middle + along * (at - middle).dot(along);
    let flank = out.reject_from(along).normalize_or(Vec3::Y);
    on_axis + flank * (p.girth.to_f32_for_render() * 0.8)
}

/// **The line**: straight and trembling when taut, hanging and lying on the
/// ground when slack, falling when cut. All read off the two snapshots.
fn run_of(sim: &Sim, pose: &Transform, side: usize, ground: &sim::arena::Terrain) -> Run {
    let (a, b) = (&sim.prev.cart.irons[side], &sim.cur.cart.irons[side]);
    let k = sim.clock.alpha();
    let mut run = Run {
        points: [Vec3::ZERO; PIECES + 1],
        iron: None,
        feed: (Vec3::ZERO, Vec3::ZERO),
        shown: false,
    };
    let gone = sim::tuning::cart_fall_frames() as f32;
    let since = b.clock as f32 + k;
    let sheared = sim.cur.cart.sheared & (1 << side) != 0;
    if b.state == IronState::Loose || (b.state == IronState::Cut && since > gone) {
        return run;
    }
    run.shown = true;
    let at = if a.state == IronState::Loose {
        v3(b.at)
    } else {
        v3(a.at).lerp(v3(b.at), k)
    };
    let pivot = pose.transform_point(pivot(side));
    let drum = pose.transform_point(drum_at(if side == 0 { -1.4 } else { 1.4 }) + Vec3::Y * 0.5);
    // Sight the engine along the same loaded run that we draw to the
    // rim. The part below it still ends at the embedded harpoon.
    let lip = sim::irons::tow_lip(&sim.cur, side, ground).map(v3);
    let toward = (lip.unwrap_or(at) - pivot).normalize_or(Vec3::X);
    let mouth = pivot + toward * 1.7;
    run.feed = (drum, mouth - toward * 0.6);
    // The iron: flying along its way, standing out of what it is in.
    let (tip, way) = match b.state {
        IronState::Flying => (at, v3(b.vel).normalize_or(toward)),
        IronState::Fast | IronState::Taut => {
            let back = -toward;
            let lift = if b.far == FarEnd::Ground { 0.7 } else { 1.0 };
            let out = (back + Vec3::Y * lift).normalize_or(Vec3::Y);
            // Out of the hide, not buried in the middle of it.
            let on = if b.far == FarEnd::Bred {
                stands_out(sim, b, at, out)
            } else {
                at - out * 0.4
            };
            (on, -out)
        }
        _ => (
            at + Vec3::Y * 0.15,
            Vec3::new(-toward.x, -0.1, -toward.z).normalize_or(Vec3::X),
        ),
    };
    run.iron = Some((tip, way));
    let end = tip - way * IRON_LONG;
    let span = mouth.distance(end);
    let paid = b.paid.to_f32_for_render();
    let t = (sim.cur.frame as f32 + k) / sim::TICK_HZ as f32;
    let across = (end - mouth).cross(Vec3::Y).normalize_or(Vec3::Z);
    let up = across.cross(end - mouth).normalize_or(Vec3::Y);
    let (sag, shake) = match b.state {
        IronState::Flying => (0.05 * span, 0.12),
        IronState::Taut => (0.0, 0.07),
        IronState::Fast => {
            // What is out over what is spanned hangs, coming on as the drum
            // runs on after the bite.
            let slack = ((paid * paid - span * span).max(0.0).sqrt() * 0.5).min(7.0);
            (
                slack * ramp(since, 40.0, 100.0) + 0.05 * span.min(20.0),
                0.0,
            )
        }
        _ => (0.05 * span, 0.0),
    };
    let fallen = if b.state == IronState::Cut {
        let s = since / sim::TICK_HZ as f32;
        12.0 * s * s
    } else {
        0.0
    };
    for (i, point) in run.points.iter_mut().enumerate().take(PIECES + 1) {
        let u = i as f32 / PIECES as f32;
        let bow = 4.0 * u * (1.0 - u);
        // Fix a knot to the last supported point. Otherwise even a
        // fully taut cable dives through solid earth at the muzzle.
        let chord = match lip {
            Some(edge) if u <= 0.5 => mouth.lerp(edge, u * 2.),
            Some(edge) => edge.lerp(end, u * 2. - 1.),
            None => mouth.lerp(end, u),
        };
        let mut p = chord - Vec3::Y * (sag * bow);
        // A taut line hums; one running out whips.
        let hum = (u * std::f32::consts::PI).sin() * (t * 47.0 + side as f32 * 2.0).sin();
        p += up * (shake * hum);
        if b.state == IronState::Flying {
            p += across * (0.1 * (u * 19.0 - t * 31.0).sin() * bow);
        }
        if b.state == IronState::Cut {
            // Release the inboard end too. A severed cable must not keep
            // dragging its near end along with the muzzle as the sled turns.
            let free = 1. - u;
            // At the pivot the line is already outside the last guide.
            let slip = if sheared { 0. } else { 22. };
            p += (end - mouth) * (free * 0.44 * ramp(since, slip, gone));
            p += up * (free * 0.85 * ramp(since, 13., 25.) * (1. - ramp(since, 25., 43.)));
        }
        p.y -= fallen;
        if sag > 0.3 || fallen > 0.0 {
            let y = sim::fixed::Fx::from_raw((p.x * 65536.0) as i32);
            let z = sim::fixed::Fx::from_raw((p.z * 65536.0) as i32);
            let high = sim::fixed::Fx::from_raw(((p.y + 8.0) * 65536.0) as i32);
            let floor = ground
                .floor_below(sim::V3::new(y, high, z))
                .to_f32_for_render();
            p.y = p.y.max(floor + 0.06);
        }
        *point = p;
    }
    if b.state == IronState::Cut {
        // The loose end springs away from the blow. A cut at the drum
        // runs forward through the guide. A sheared feed whips back.
        let clear = ramp(since, 0., 24.);
        let (loose, fixed) = if sheared {
            (&mut run.feed.1, run.feed.0)
        } else {
            (&mut run.feed.0, run.feed.1)
        };
        *loose = if clear < 1. {
            loose.lerp(fixed, clear) + Vec3::Y * (1.15 * (std::f32::consts::PI * clear).sin())
        } else {
            fixed
        };
    }
    run
}

/// **How thick a line is drawn**: six centimetres, and never under about two
/// and a half pixels, so that it is still there at thirty metres and past.
fn thick(at: Vec3, eye: Vec3, pixel: f32) -> f32 {
    (at.distance(eye) * pixel * 3.6).max(0.09)
}

pub fn place_lines(
    sim: Res<Sim>,
    camera: Query<(&GlobalTransform, &Projection, &Camera), With<Camera3d>>,
    mut casts: Query<(&Cast, &mut Transform, &mut Visibility)>,
) {
    let cart = sim.cur.cart;
    let out = cart.there && cart.irons.iter().any(|i| i.state != IronState::Loose);
    if !out {
        for (_, _, mut seen) in &mut casts {
            seen.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    // Where the eye is, and how many metres a pixel is a metre from it.
    let (eye, pixel) = camera
        .iter()
        .find(|(_, _, c)| c.is_active)
        .map(|(at, projection, c)| {
            let high = c.physical_viewport_size().map_or(720.0, |s| s.y as f32);
            let fov = match projection {
                Projection::Perspective(p) => p.fov,
                _ => 1.0,
            };
            (at.translation(), 2.0 * (fov * 0.5).tan() / high.max(1.0))
        })
        .unwrap_or((Vec3::ZERO, 0.0015));
    let pose = posed(&sim.prev.cart, &cart, sim.clock.alpha());
    let ground = sim.cur.terrain();
    let runs: [Run; 2] = std::array::from_fn(|side| run_of(&sim, &pose.at, side, &ground));
    let strand = |a: Vec3, b: Vec3| {
        let mut t = laid(a, b);
        let wide = thick((a + b) * 0.5, eye, pixel);
        t.scale.x = wide;
        t.scale.z = wide;
        t
    };
    for (&what, mut tf, mut seen) in &mut casts {
        let at = match what {
            Cast::Piece(k, i) => runs[k]
                .shown
                .then(|| strand(runs[k].points[i], runs[k].points[i + 1])),
            Cast::Feed(k) => (runs[k].shown && runs[k].feed.0 != runs[k].feed.1)
                .then(|| strand(runs[k].feed.0, runs[k].feed.1)),
            Cast::Iron(k) => runs[k].iron.filter(|_| runs[k].shown).map(|(tip, way)| {
                Transform::from_translation(tip)
                    .with_rotation(facing(way))
                    .with_scale(Vec3::new(1.0, 1.8, 1.8))
            }),
        };
        seen.set_if_neq(match at {
            Some(t) => {
                *tf = t;
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        });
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
