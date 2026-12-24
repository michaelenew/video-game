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
use look::lightwell::{MIST_GAIN, MIST_GAIN_CAVE, VEIL_SHADE, veil};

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
    let cave = palette.height_tone > 0.0;
    let puffs = match (size.x > 20.0, cave) {
        // Under the roof the spray is `greatfall`'s own; this is what stands
        // low over it, and no more.
        (true, true) => 10u32,
        (true, false) => 18,
        (false, _) => 7,
    };
    let gain = if cave { MIST_GAIN_CAVE } else { MIST_GAIN };
    let mut soft = Soft::default();
    for d in 0..puffs {
        let u = hash01(s, d, 40) * 2.0 - 1.0;
        let fy = hash01(s, d, 41);
        // The roofed Underfall's mist is smaller, lower and weaker so the
        // fall shows; every other place's falls keep the mist they had.
        let reach = if cave {
            wide * (0.6 + 0.7 * (1.0 - fy))
        } else {
            wide * (1.2 + 2.0 * (1.0 - fy))
        };
        let radius = if cave {
            (
                wide * (0.3 + 0.3 * hash01(s, d, 42)),
                m * (0.12 + 0.16 * hash01(s, d, 43)),
            )
        } else {
            (
                wide * (1.2 + 1.0 * hash01(s, d, 42)),
                m * (0.7 + 0.7 * hash01(s, d, 43)),
            )
        };
        let rise = if cave {
            -half + m * 0.05 + m * 0.3 * fy.powf(1.6)
        } else {
            -half + m * 0.25 + m * 2.4 * fy.powf(1.3)
        };
        // Under the roof a card stands on the water and never through it:
        // its own soft rim is its foot, where a card cut by the water ends
        // in a ruled line.
        let rise = if cave {
            rise.max(radius.1 - half)
        } else {
            rise
        };
        let at = Vec3::new(u * reach, rise, -size.z * 0.5 - m * 0.5 * hash01(s, d, 45));
        // Thinner as it climbs: the foot is where the spray is.
        let strength = gain * (1.0 - 0.6 * fy) * (0.7 + 0.3 * hash01(s, d, 47));
        let puff = palette.mist_puff(hash01(s, d, 46));
        // Under the roof the spray is lit by the day down the hole: warm white.
        let rgb = if cave {
            look::lightwell::mist_by_day(puff).map(|c| c * VEIL_SHADE)
        } else {
            puff
        };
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
        // Under the roof each puff is its own, to give way to the eye by
        // itself (`near_the_eye`).
        if cave {
            let card = std::mem::take(&mut soft);
            let drawn = spawn_veil(commands, meshes, materials, parent, card, s, cave);
            commands.entity(drawn.0).insert(Veil {
                at,
                radius: radius.0,
                paint: drawn.1,
            });
        }
    }
    if !cave {
        spawn_veil(commands, meshes, materials, parent, soft, s, cave);
    }
}

fn spawn_veil(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    parent: Entity,
    soft: Soft,
    s: u32,
    cave: bool,
) -> (Entity, Handle<StandardMaterial>) {
    let material = materials.standard.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let e = commands
        .spawn((
            Mesh3d(meshes.add(soft.build())),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            bevy::pbr::NotShadowCaster,
            // Under the roof the veil stirs a little, on the simulation's
            // clock (`drift`); elsewhere it stays where it was built.
            Drift {
                phase: std::f32::consts::TAU * hash01(s, 0, 49),
                amp: if cave { MIST_DRIFT } else { 0.0 },
                rise: 0.33,
            },
            ChildOf(parent),
        ))
        .id();
    (e, material)
}

/// A puff of the roofed Underfall's mist: its middle and half-width in its
/// parent's frame, and its own paint.
#[derive(Component)]
pub struct Veil {
    at: Vec3,
    radius: f32,
    paint: Handle<StandardMaterial>,
}

/// **Each frame**: a puff the eye has come up to fades out of the way
/// (`look::lightwell::veil`).
pub fn near_the_eye(
    camera: Query<&Transform, With<crate::MainCamera>>,
    veils: Query<(&Veil, &GlobalTransform)>,
    mut paints: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(eye) = camera.single() else {
        return;
    };
    for (v, place) in &veils {
        let to = eye.translation - place.transform_point(v.at);
        let out = (Vec2::new(to.x, to.z).length() - v.radius).max(0.0);
        let want = veil(Vec2::new(out, to.y).length());
        // Looked at before it is taken mutably, so an unchanged puff is not
        // sent to the card again.
        if paints
            .get(&v.paint)
            .is_some_and(|m| (m.base_color.alpha() - want).abs() > 0.01)
            && let Some(m) = paints.get_mut(&v.paint)
        {
            m.base_color.set_alpha(want);
        }
    }
}

/// **The spray's drift under the roof**, in metres: how far the veil at a
/// fall's foot moves sideways, and a third of that up and down. Slight: the
/// spray is alive without a plume that visibly travels.
const MIST_DRIFT: f32 = 0.6;

/// The veil at a fall's foot, drifting on the simulation's clock
/// (`docs/world/fallgoal`): a sway of `Drift::amp` metres, its phase its own.
/// Off in every place but the roofed one (`amp` is 0 elsewhere, and the system
/// returns before it reads anything).
#[derive(Component)]
pub struct Drift {
    pub phase: f32,
    pub amp: f32,
    /// How much of `amp` the veil rises and falls (a third, for spray; none for a glint).
    pub rise: f32,
}

/// **Each frame**: the spray at a roofed fall's foot sways (`Drift`).
pub fn drift(sim: Res<crate::Sim>, mut mists: Query<(&Drift, &mut Transform)>) {
    if !crate::cave::roofed(&sim) {
        return;
    }
    let seconds = sim.cur.frame as f32 / 60.0;
    for (d, mut t) in &mut mists {
        let w = seconds * 0.45 + d.phase;
        t.translation.x = d.amp * w.sin();
        t.translation.y = d.amp * d.rise * (w * 1.3).sin();
    }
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
