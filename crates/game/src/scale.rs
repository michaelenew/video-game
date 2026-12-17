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
//! - **Birds**, a handful of dark slate silhouettes six metres across
//!   drifting in the rent against the sky at 150 to 300 m: a bird is a size
//!   everybody knows. They run on the simulation's frame, so a rollback puts
//!   them back where they were rather than popping.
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
        let reach = wide * (0.9 + 1.4 * (1.0 - fy));
        let radius = (
            wide * (0.7 + 0.6 * hash01(s, d, 42)),
            m * (0.35 + 0.4 * hash01(s, d, 43)),
        );
        let at = Vec3::new(
            u * reach,
            -half + m * 0.12 + m * 1.0 * fy.powf(1.6),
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

/// A streak of white water running down the fall, in the box's own
/// coordinates: its width and length, how far down its run goes (`low`
/// and `high`, the box's `y`), how fast, and where in the run it starts.
#[derive(Component)]
pub struct Run {
    high: f32,
    low: f32,
    len: f32,
    speed: f32,
    phase: f32,
    /// Where the fall leans to at the height `y`: its own front, `z`.
    lean: (f32, f32),
}

/// A unit strip, tapering to nothing at both ends and soft at both sides:
/// scaled to a streak.
fn strip() -> Mesh {
    let rows = [(-0.5f32, 0.0f32), (-0.3, 0.9), (0.3, 1.0), (0.5, 0.0)];
    let mut p = Vec::new();
    let mut c = Vec::new();
    let mut i = Vec::new();
    for (k, (y, a)) in rows.iter().enumerate() {
        let w = 0.5 * if k == 0 || k == 3 { 0.35 } else { 1.0 };
        for x in [-w, 0.0, w] {
            p.push([x, *y, 0.0]);
            let edge = if x == 0.0 { 1.0 } else { 0.0 };
            c.push([1.0, 1.0, 1.0, a * (0.25 + 0.75 * edge)]);
        }
    }
    for r in 0..3u32 {
        for k in 0..2u32 {
            let a = r * 3 + k;
            i.extend_from_slice(&[a, a + 1, a + 4, a, a + 4, a + 3]);
        }
    }
    let n = vec![[0.0, 0.0, -1.0]; p.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, c)
    .with_inserted_indices(Indices::U32(i))
}

/// **The fall, running**: streaks of white water carried down its face,
/// each at its own pace, on the simulation's clock (`run`). Lit by the
/// daylight down their own hole, so they are the brightest thing in the
/// pit; blended, so the dark water shows between them. `size` is the fall's
/// box (it leans out toward `-z` as it falls, as `forms::skyfall` draws it),
/// `top` how far up the pit's roof lets it be seen (a height in the box's
/// coordinates).
pub fn streaks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    parent: Entity,
    size: Vec3,
    top: f32,
    seed: u32,
) {
    let (half, wide) = (size.y * 0.5, size.x * 0.5);
    let s = seed % 977;
    let mesh = meshes.add(strip());
    let c = look::tint::linear(look::cave::FALL_STREAK);
    let bright = materials.standard.add(StandardMaterial {
        base_color: Color::linear_rgba(c[0], c[1], c[2], 0.9),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let faint = materials.standard.add(StandardMaterial {
        base_color: Color::linear_rgba(c[0], c[1], c[2], 0.28),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let count = if size.x > 20.0 { 72u32 } else { 20 };
    for r in 0..count {
        let wide_one = r % 3 == 0;
        let u = (hash01(s, r, 61) - 0.5) * 2.0 * wide * 0.92;
        let len = (6.0 + 22.0 * hash01(s, r, 62)) * if wide_one { 1.6 } else { 1.0 };
        let w = (0.5 + 1.4 * hash01(s, r, 63))
            * if wide_one { 2.4 } else { 1.0 }
            * (size.x / 36.0).clamp(0.4, 1.0);
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(if wide_one {
                faint.clone()
            } else {
                bright.clone()
            }),
            Transform::from_translation(Vec3::new(u, top, -size.z * 0.5))
                .with_scale(Vec3::new(w, len, 1.0)),
            bevy::pbr::NotShadowCaster,
            Run {
                high: top,
                low: -half + 1.0,
                len,
                speed: 16.0 + 12.0 * hash01(s, r, 64),
                phase: 200.0 * hash01(s, r, 65),
                lean: (size.z * 0.5, size.y),
            },
            ChildOf(parent),
        ));
    }
}

/// **Each frame**: the streaks run down the fall, on the simulation's
/// clock. A streak enters at the top as a point and leaves at the foot, and
/// stands a little off the water's face, which leans out as it drops.
pub fn run(sim: Res<crate::Sim>, mut streaks: Query<(&Run, &mut Transform)>) {
    if !crate::cave::roofed(&sim) {
        return;
    }
    let seconds = sim.cur.frame as f32 / 60.0;
    for (r, mut t) in &mut streaks {
        let span = (r.high - r.low + r.len).max(1.0);
        let down = (seconds * r.speed + r.phase).rem_euclid(span);
        let y = r.high + r.len * 0.5 - down;
        // `f` is how far down the fall it is, 1 at the top to 0 at the foot
        // of the whole box.
        let f = ((y + r.lean.1 * 0.5) / r.lean.1).clamp(0.0, 1.0);
        t.translation.y = y;
        t.translation.z = -r.lean.0 * (1.0 - f) - 0.4;
    }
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
const FLOCKS: [(Vec3, f32, usize); 0] = [
    // None under the roof (2026-12-16): they were drawn for the old rent's
    // sky, and through the new hole they are three dark specks on a bright
    // sky (the Look lead's step 2, item D).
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
/// and the herd's sign on the shore. `centre` is where the box these hang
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
    signs(commands, meshes, white, parent, centre, palette);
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
        t.scale = Vec3::new(
            1.0,
            if glide {
                0.55
            } else {
                0.15 + 0.85 * (flap * 0.5 + 0.5)
            },
            1.0,
        );
    }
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
