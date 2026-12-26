//! **Things of known size, and air**, for the Underfall's first frame
//! (`docs/world/lip/built/r3_*.png`).
//!
//! A stranger shown the Lip's view cold took the lid for a ceiling tens of
//! metres up, the trees on its rim for shrubs and the fall's spray for a
//! pile of boulders. Every one of those is the same mistake: nothing in the
//! picture has a size the eye knows. This module puts three things there
//! and lays one thing on the ground:
//!
//! - **Mist** that is mist: soft, translucent cards that fade to nothing at
//!   their rims, instead of the opaque puffs `forms::skyfall` used to draw
//!   (an opaque mesh writes depth, and the outline pass inks every depth
//!   step, so each puff came out as a boulder with a line round it). A
//!   blended mesh writes no depth, so it has no outline and the fall behind
//!   it shows through.
//! - **No birds** (2026-12-16): they were dark slate silhouettes for the old
//!   rent's sky, and under the roof they are black specks in a hole.
//! - **The herd's sign** (`sim::underfall::signs`): prints, feathers and
//!   a pale patch on the shore, each one flat quad on the ground, all one
//!   mesh. The herd itself is the simulation's; this is only what it left.
//!
//! Every colour is `look::Palette`'s.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::Palette;
use look::lightwell::MIST_GAIN;

use crate::paint::{Materials, Paint};
use crate::shapes::hash01;

/// A mesh of soft cards: positions, vertex colours (rgb, and how much of it
/// there is in alpha), triangles.
#[derive(Default)]
struct Soft {
    p: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    i: Vec<u32>,
}

/// How much of a card's strength is left at each ring out from its middle,
/// 0 at the middle to the rim at the end: a bell, so it has no edge to see.
const RINGS: [(f32, f32); 4] = [(0.0, 1.0), (0.4, 0.78), (0.75, 0.26), (1.0, 0.0)];
/// Segments round a card.
const SEGS: usize = 10;

impl Soft {
    /// One card: an ellipse of half-extents `ra` along `a` and `rb` along
    /// `b` about `at`, as strong as `strength` in its middle.
    fn card(
        &mut self,
        at: Vec3,
        a: Vec3,
        b: Vec3,
        (ra, rb): (f32, f32),
        rgb: [f32; 3],
        strength: f32,
    ) {
        let lin = look::tint::linear(rgb);
        let base = self.p.len() as u32;
        for (r, k) in RINGS {
            let n = if r == 0.0 { 1 } else { SEGS };
            for s in 0..n {
                let t = std::f32::consts::TAU * s as f32 / SEGS as f32;
                let q = at + a * (t.cos() * r * ra) + b * (t.sin() * r * rb);
                self.p.push(q.to_array());
                self.c.push([lin[0], lin[1], lin[2], strength * k]);
            }
        }
        let ring = |j: usize, s: usize| -> u32 {
            let s = (s % SEGS) as u32;
            base + 1 + (j as u32 - 1) * SEGS as u32 + s
        };
        for s in 0..SEGS {
            self.i
                .extend_from_slice(&[base, ring(1, s), ring(1, s + 1)]);
        }
        for j in 1..RINGS.len() - 1 {
            for s in 0..SEGS {
                let (a0, a1) = (ring(j, s), ring(j, s + 1));
                let (b0, b1) = (ring(j + 1, s), ring(j + 1, s + 1));
                self.i.extend_from_slice(&[a0, b0, b1, a0, b1, a1]);
            }
        }
    }

    fn build(self) -> Mesh {
        let n = vec![[0.0, 1.0, 0.0]; self.p.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
        .with_inserted_indices(Indices::U32(self.i))
    }
}

/// **The mist at a skyfall's foot**, in the box's own coordinates (the fall
/// is `size` across, tall and deep, its middle the origin; it leans out
/// toward `-z`). Puffs piled wide at the foot and thinning as they climb the
/// fall's face, each three crossed cards so that one of them faces the eye
/// from wherever it is: **a veil**, thickest low down and never opaque
/// ([`MIST_GAIN`]), with the fall showing through it. (The Underfall's falls
/// throw their own spray, `crate::greatfall`.)
pub fn mist(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    parent: Entity,
    size: Vec3,
    seed: u32,
    palette: &Palette,
) {
    let (half, wide) = (size.y * 0.5, size.x * 0.5);
    let s = seed % 977;
    // Its height is the fall's width, though never more than a sixth of its
    // height: as it was when the puffs were solid.
    let m = size.x.min(size.y * 0.15);
    let puffs = if size.x > 20.0 { 18u32 } else { 7 };
    let mut soft = Soft::default();
    for d in 0..puffs {
        let u = hash01(s, d, 40) * 2.0 - 1.0;
        let fy = hash01(s, d, 41);
        let reach = wide * (1.2 + 2.0 * (1.0 - fy));
        let radius = (
            wide * (1.2 + 1.0 * hash01(s, d, 42)),
            m * (0.7 + 0.7 * hash01(s, d, 43)),
        );
        let rise = -half + m * 0.25 + m * 2.4 * fy.powf(1.3);
        let at = Vec3::new(u * reach, rise, -size.z * 0.5 - m * 0.5 * hash01(s, d, 45));
        // Thinner as it climbs: the foot is where the spray is.
        let strength = MIST_GAIN * (1.0 - 0.6 * fy) * (0.7 + 0.3 * hash01(s, d, 47));
        let rgb = palette.mist_puff(hash01(s, d, 46));
        let turn = hash01(s, d, 48) * std::f32::consts::PI;
        for k in 0..3 {
            let a = turn + k as f32 * std::f32::consts::PI / 3.0;
            soft.card(
                at,
                Vec3::new(a.cos(), 0.0, a.sin()),
                Vec3::Y,
                radius,
                rgb,
                strength,
            );
        }
    }
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(soft.build())),
        MeshMaterial3d(material),
        Transform::default(),
        bevy::pbr::NotShadowCaster,
        ChildOf(parent),
    ));
}

/// **Cloud over the holes**: soft translucent cards, flat, high up over each
/// of the roof's holes, in bunches of a few overlapping so that each reads as
/// a cloud with a lit top and a greyer base. A blended, unlit mesh: no
/// light to leave it black, no depth for the outline to ink. `centre` is
/// where the box these hang from has its middle (the meshes are built in
/// the map's coordinates and moved into its own).
pub fn clouds(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
    horizon: [f32; 3],
) {
    let white = palette.cloud(horizon);
    let mut soft = Soft::default();
    let mut n = 0u32;
    for hole in look::lightwell::holes() {
        let (bx, bz) = look::lightwell::bounds(&hole.outline);
        let mid = Vec3::new((bx[0] + bx[1]) * 0.5, 0.0, (bz[0] + bz[1]) * 0.5);
        for c in 0..16u32 {
            n += 1;
            let at = Vec3::new(
                mid.x + (hash01(n, c, 71) - 0.5) * 900.0,
                360.0 + 520.0 * hash01(n, c, 72),
                mid.z + (hash01(n, c, 73) - 0.5) * 900.0,
            );
            let size = 0.6 + 0.9 * hash01(n, c, 74);
            for k in 0..4u32 {
                let off = Vec3::new(
                    (hash01(n, c * 5 + k, 75) - 0.5) * 220.0 * size,
                    (hash01(n, c * 5 + k, 76) - 0.4) * 30.0,
                    (hash01(n, c * 5 + k, 77) - 0.5) * 140.0 * size,
                );
                let base = (1.0 - 0.14 * (1.0 - off.y.clamp(-12.0, 18.0) / 18.0)).clamp(0.8, 1.0);
                let rgb = white.map(|v| (v * base).min(1.0));
                soft.card(
                    at + off,
                    Vec3::X,
                    Vec3::Z,
                    (
                        (90.0 + 110.0 * hash01(n, c * 5 + k, 78)) * size,
                        (60.0 + 70.0 * hash01(n, c * 5 + k, 79)) * size,
                    ),
                    rgb,
                    look::lightwell::CLOUD_GAIN * (0.55 + 0.45 * hash01(n, c * 5 + k, 80)),
                );
            }
        }
    }
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(soft.build())),
        MeshMaterial3d(material),
        Transform::from_translation(-centre),
        bevy::pbr::NotShadowCaster,
        ChildOf(parent),
    ));
}

/// **The bowl's clouds**: a few small ones, high over the ridges, each a
/// bunch of soft cards. In the sky's own scenery, gone when the storey is.
pub fn bowl_clouds(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    palette: &Palette,
    horizon: [f32; 3],
    scenery: impl Bundle,
) {
    let white = palette.cloud(horizon);
    let mut soft = Soft::default();
    let floor = sim::underfall::bowl::DATUM as f32 / 100.0;
    for c in 0..11u32 {
        let turn = (c as f32 + hash01(c, 1, 91)) / 11.0 * std::f32::consts::TAU;
        let far = 900.0 + 600.0 * hash01(c, 2, 91);
        let at = Vec3::new(
            far * turn.cos(),
            floor + 260.0 + 230.0 * hash01(c, 3, 91),
            300.0 + far * turn.sin(),
        );
        let along = Vec3::new(-turn.sin(), 0.0, turn.cos());
        let size = 0.6 + 0.8 * hash01(c, 4, 91);
        for k in 0..5u32 {
            let r = |salt: u32| hash01(c * 7 + k, salt, 92);
            let off = along * ((r(1) - 0.5) * 190.0 * size) + Vec3::Y * ((r(2) - 0.4) * 24.0);
            let shade = if off.y < 0.0 { 0.9 } else { 1.0 };
            // A card that faces the middle of the bowl.
            soft.card(
                at + off,
                along,
                Vec3::Y,
                ((55.0 + 65.0 * r(3)) * size, (16.0 + 18.0 * r(4)) * size),
                white.map(|v| v * shade),
                0.8,
            );
        }
    }
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(soft.build())),
        MeshMaterial3d(material),
        Transform::default(),
        bevy::pbr::NotShadowCaster,
        scenery,
    ));
}

/// **What hangs from the lid's strip over the Lip**: the herd's sign on the shore. `centre` is where the box these hang
/// from has its middle, as for `lightwell::spawn`.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    white: &Handle<Paint>,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
) {
    signs(commands, meshes, white, parent, centre, palette);
}

/// **The herd's sign laid on the bank** (`sim::underfall::signs`, drawn by
/// [`crate::forms::trail`]): the trodden path, prints, drifts of down, the
/// patch and the drag, as one mesh on one entity, drawn when the lid over
/// the Lip is. Underfall only: the table belongs to its map. Nothing is laid
/// where water stands.
fn signs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    white: &Handle<Paint>,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
) {
    let mesh = crate::forms::trail::signs(crate::forms::trail::land(), centre, palette);
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(white.clone()),
        Transform::default(),
        bevy::pbr::NotShadowCaster,
        ChildOf(parent),
        Name::new("the herd's sign"),
    ));
}
