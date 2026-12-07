//! **Things of known size, and air**, for the Underfall's first frame
//! (`docs/world/lip/built/r3_*.png`).
//!
//! A stranger shown the Lip's view cold took the lid for a ceiling tens of
//! metres up, the trees on its rim for shrubs and the fall's spray for a
//! pile of boulders. Every one of those is the same mistake: nothing in the
//! picture has a size the eye knows. This module puts three things there
//! and takes one thing out:
//!
//! - **Mist** that is mist: soft, translucent cards that fade to nothing at
//!   their rims, instead of the opaque puffs `forms::skyfall` used to draw
//!   (an opaque mesh writes depth, and the outline pass inks every depth
//!   step, so each puff came out as a boulder with a line round it). A
//!   blended mesh writes no depth, so it has no outline and the fall behind
//!   it shows through.
//! - **Birds**, a handful of dark slate silhouettes six metres across
//!   drifting in the rent against the sky at 150 to 300 m: a bird is a size
//!   everybody knows. They run on the simulation's frame, so a rollback puts
//!   them back where they were rather than popping.
//! - **A herd of waders**, 3 to 4 m tall, on the lake's shore 300 m from the
//!   Lip. **A STAND-IN**: the creature lead places the real Lakestilts
//!   (`docs/world/creatures`); these are renderer-only, not in the
//!   simulation, and **to be deleted** the day the real herd lands -- delete
//!   [`standin_waders`], its call in [`spawn`], and nothing else.
//!
//! Every colour is `look::Palette`'s.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use look::Palette;
use look::lightwell::MIST_GAIN;

use crate::forms::Kit;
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
/// ([`MIST_GAIN`]), with the fall showing through it.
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
        let at = Vec3::new(
            u * reach,
            -half + m * 0.25 + m * 2.4 * fy.powf(1.3),
            -size.z * 0.5 - m * 0.5 * hash01(s, d, 45),
        );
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

/// A bird drifting: where it circles (in the parent's coordinates), how
/// wide, how fast, and where in its loop it starts.
#[derive(Component)]
pub struct Bird {
    home: Vec3,
    radius: f32,
    /// Radians a second.
    pace: f32,
    phase: f32,
}

/// Where the flocks drift, in map metres: in the rent against the sky, 150 to
/// 300 m from the Lip's spawn and 22 to 40 degrees up from it.
const FLOCKS: [(Vec3, f32, usize); 3] = [
    (Vec3::new(-26.0, 244.0, 236.0), 24.0, 4),
    (Vec3::new(32.0, 240.0, 268.0), 28.0, 3),
    (Vec3::new(2.0, 238.0, 304.0), 20.0, 2),
];

/// **A bird**, seen from below: a body, two wings that rise from it (so
/// flapping them is a scale in `y`) and a tail, six metres across.
fn bird_mesh() -> Mesh {
    let (span, rise) = (3.4, 1.0);
    let pts = [
        // The body.
        [0.0, 0.0, 1.5],
        [-0.7, 0.0, -0.4],
        [0.7, 0.0, -0.4],
        // The left wing, then the right.
        [-0.6, 0.0, 1.0],
        [-span, rise, -0.5],
        [-0.6, 0.0, -1.2],
        [0.6, 0.0, 1.0],
        [span, rise, -0.5],
        [0.6, 0.0, -1.2],
        // The tail.
        [-0.55, 0.0, -0.4],
        [0.0, 0.0, -2.2],
        [0.55, 0.0, -0.4],
    ];
    let idx: [u32; 12] = [0, 1, 2, 3, 4, 5, 6, 8, 7, 9, 10, 11];
    // Both faces, so it is seen from above and from below.
    let mut i: Vec<u32> = Vec::new();
    for t in idx.chunks(3) {
        i.extend_from_slice(&[t[0], t[1], t[2], t[0], t[2], t[1]]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        pts.iter().map(|p| p.map(|v| v * 1.15)).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; pts.len()])
    .with_inserted_indices(Indices::U32(i))
}

/// **What hangs from the lid's strip over the Lip**: the birds in the rent
/// and the stand-in herd on the shore. `centre` is where the box these hang
/// from has its middle, as for `lightwell::spawn`.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    white: &Handle<Paint>,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
) {
    let horizon = look::skies::of(sim::arena::ArenaId::UNDERFALL)
        .resolved()
        .horizon;
    let slate = palette.bird(horizon, look::lightwell::haze(250.0) * 0.25);
    let c = look::tint::linear(slate);
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::linear_rgba(c[0], c[1], c[2], 0.92),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let mesh = meshes.add(bird_mesh());
    let mut n = 0u32;
    for (home, radius, count) in FLOCKS {
        for k in 0..count {
            n += 1;
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(home - centre),
                bevy::pbr::NotShadowCaster,
                Bird {
                    home: home - centre + Vec3::new(0.0, 7.0 * hash01(7, n, 1) - 3.0, 0.0),
                    radius: radius * (0.7 + 0.6 * hash01(7, n, 2)),
                    pace: 0.16 + 0.1 * hash01(7, n, 3),
                    phase: k as f32 * 0.9 + 4.0 * hash01(7, n, 4),
                },
                ChildOf(parent),
            ));
        }
    }
    standin_waders(commands, meshes, white, parent, centre, palette);
}

/// **Each frame**: the birds circle and beat their wings, on the
/// simulation's clock (a function of `World::frame` and nothing else).
pub fn update(sim: Res<crate::Sim>, mut birds: Query<(&Bird, &mut Transform)>) {
    let seconds = sim.cur.frame as f32 / 60.0;
    for (b, mut t) in &mut birds {
        let a = seconds * b.pace + b.phase;
        // A loop that is longer than it is wide, and rises and settles.
        let at = b.home
            + Vec3::new(
                a.cos() * b.radius,
                (a * 1.7).sin() * 3.0,
                a.sin() * b.radius * 0.6,
            );
        // Which way it is going: along the loop.
        let heading = Vec3::new(-a.sin() * b.radius, 0.0, a.cos() * b.radius * 0.6);
        t.translation = at;
        t.rotation = Quat::from_rotation_y(heading.x.atan2(heading.z));
        // Wings: up-stroke and down-stroke, about two beats a second with
        // glides between them.
        let flap = (seconds * 11.0 + b.phase * 3.0).sin();
        let glide = (seconds * 0.7 + b.phase).sin() > 0.35;
        t.scale = Vec3::new(1.0, if glide { 0.55 } else { 0.15 + 0.85 * flap }, 1.0);
    }
}

// ---------------------------------------------------------------------------
// STAND-IN: delete everything below this line, and the call to
// `standin_waders` in `spawn`, when the real Lakestilts herd is placed.
// ---------------------------------------------------------------------------

/// Where the stand-in herd wades, in map metres `(x, z)`, on the lake's
/// shallows 365 to 385 m from the Lip's spawn (nearer is under the Lip's own
/// edge from every camera that draws the fighter; see the report), and how tall each stands
/// (3 to 4 m).
const STAND_IN: [(f32, f32, f32, f32); 8] = [
    (-70.0, 384.0, 3.6, 0.4),
    (-56.0, 390.0, 3.2, 1.3),
    (-42.0, 381.0, 3.9, 2.4),
    (-26.0, 392.0, 3.4, 3.1),
    (40.0, 388.0, 3.7, 4.0),
    (54.0, 380.0, 3.3, 5.1),
    (68.0, 391.0, 3.8, 5.7),
    (82.0, 384.0, 3.5, 0.9),
];

/// One stand-in wader, a metre-scaled heron: legs, body, neck, head and
/// bill. `feeding` has its bill to the water. About 3.5 m at scale one.
fn wader(palette: &Palette, feeding: bool) -> Mesh {
    let (body, legs, bill) = (palette.wader(0), palette.wader(1), palette.wader(2));
    let mut kit = Kit::new();
    for side in [-1.0f32, 1.0] {
        let x = side * 0.16;
        let foot = Vec3::new(x, 0.0, 0.1);
        let knee = Vec3::new(x, 1.15, -0.05);
        let hip = Vec3::new(x, 1.95, 0.0);
        kit.tube(foot, knee, 0.07, 0.06, 5, legs, Some(legs));
        kit.tube(knee, hip, 0.08, 0.1, 5, legs, Some(legs));
    }
    // The body: long, low and deep at the front.
    kit.tube(
        Vec3::new(0.0, 2.05, -0.9),
        Vec3::new(0.0, 2.2, 0.55),
        0.14,
        0.42,
        8,
        body,
        Some(body),
    );
    let shoulder = Vec3::new(0.0, 2.3, 0.6);
    let (mid, head) = if feeding {
        (Vec3::new(0.0, 2.0, 1.2), Vec3::new(0.0, 1.05, 1.7))
    } else {
        (Vec3::new(0.0, 3.0, 0.95), Vec3::new(0.0, 3.4, 0.8))
    };
    kit.tube(shoulder, mid, 0.17, 0.12, 6, body, Some(body));
    kit.tube(mid, head, 0.12, 0.1, 6, body, Some(body));
    let ahead = (head - mid).normalize_or(Vec3::Z);
    let forward = Vec3::new(0.0, 0.0, 1.0);
    let dir = if feeding { ahead } else { forward };
    kit.tube(head, head + dir * 0.75, 0.07, 0.012, 5, bill, Some(bill));
    kit.build()
}

/// **The stand-in herd**: eight waders on the shallows, drawn as
/// ordinary opaque forms (they are animals, so they have an outline like
/// everything standing). Renderer-only.
fn standin_waders(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    white: &Handle<Paint>,
    parent: Entity,
    centre: Vec3,
    palette: &Palette,
) {
    use sim::underfall::layout::land;
    let land = land();
    let upright = meshes.add(wader(palette, false));
    let feeding = meshes.add(wader(palette, true));
    for (i, (x, z, tall, turn)) in STAND_IN.into_iter().enumerate() {
        let s = land.sample(sim::Fx::from_int(x as i32), sim::Fx::from_int(z as i32));
        let ground = s.height.to_f32_for_render();
        let surface = s
            .water
            .map_or(ground, |w| w.to_f32_for_render().max(ground));
        // Their feet are on the bed, knee-deep in the water.
        let at = Vec3::new(x, ground.min(surface), z) - centre;
        let k = tall / 3.5;
        commands.spawn((
            Mesh3d(if i % 3 == 2 {
                feeding.clone()
            } else {
                upright.clone()
            }),
            MeshMaterial3d(white.clone()),
            Transform {
                translation: at,
                rotation: Quat::from_rotation_y(turn),
                scale: Vec3::splat(k),
            },
            bevy::pbr::NotShadowCaster,
            ChildOf(parent),
            Name::new("a stand-in wader"),
        ));
    }
}
