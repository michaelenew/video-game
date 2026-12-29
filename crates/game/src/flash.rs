//! **The flash that is seen coming** (`look::flash`, told by
//! `world::light_cue`): the gland of an animal of light goes dark, swells and
//! whitens with a halo round it, a ring runs out on the ground to the flash's
//! true reach and stands there, the flash is light at its full size at once
//! and fades where it is, and the gland is dull until it can flash again. All
//! of it from the snapshot; a fixed pool, no allocation.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use look::flash;
use sim::beast::MAX_PARTS;
use sim::breed::Magic;
use sim::breed::world::{self, LIVE, Live, PartBox};

use crate::lightwell::{Light, Sheet};

/// Pieces of the ring on the ground, a creature.
const DASHES: usize = 48;
/// How far in height a piece may differ from its ends and neighbours, metres.
const STEP: f32 = 0.4;

/// What a creature's flash is doing this frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Gathering(f32),
    /// The burst, so many frames old.
    Burst(usize),
    Dull,
    /// The first hunt's animal spent: nought, dark and slack, to one, its
    /// colour back.
    Spent(f32),
}

/// What the creature in this record is doing with its light, if it has one.
pub fn phase(w: &sim::World, l: &Live) -> Option<Phase> {
    if !l.alive() || l.kind == world::NONE {
        return None;
    }
    if world::genome_of(l.kind as usize).organ.magic != Magic::Light {
        return None;
    }
    let spent = world::spent_cue(l).map(|s| Phase::Spent(1.0 - view::wild::slackness(s).0));
    let ground = w.terrain();
    let cue = |l: &Live| world::light_cue(l, w.frame as i32, w.map_origin(), &ground);
    let Some(now) = cue(l) else {
        return spent.or_else(|| world::light_spent(l).then_some(Phase::Dull));
    };
    if now.live || now.spent {
        // How long since it went off: ask what it was doing just before.
        for back in 0..flash::BURST.len() {
            let mut then = *l;
            then.act_a -= back as i16;
            if cue(&then).is_some_and(|c| c.live) {
                return Some(Phase::Burst(back));
            }
        }
        return spent.or(Some(Phase::Dull));
    }
    Some(Phase::Gathering(
        now.progress.to_f32_for_render().clamp(0.0, 1.0),
    ))
}

/// How big the gland is in this phase.
fn swell(phase: Phase) -> f32 {
    match phase {
        Phase::Gathering(p) => flash::swell(p),
        Phase::Burst(_) => flash::FULL,
        Phase::Dull => 0.95,
        Phase::Spent(back) => 0.7 + 0.3 * back,
    }
}

/// **The gland's own box grows with it**: for whoever poses a body from its
/// boxes, drawn as boxes or under a grown skin.
pub fn swell_gland(w: &sim::World, l: &Live, boxes: &mut [PartBox]) {
    let Some(phase) = phase(w, l) else {
        return;
    };
    let k = sim::Fx::from_raw((swell(phase) * 65536.0) as i32);
    if let Some(b) = boxes.iter_mut().find(|b| b.name.starts_with("gland")) {
        b.half = b.half.scale(k);
    }
}

/// What is left of the body's own colour round its gland.
pub fn body_dim(w: &sim::World, l: &Live) -> Option<f32> {
    match phase(w, l)? {
        Phase::Gathering(p) => Some(flash::body(p)),
        Phase::Burst(_) => Some(flash::BODY_DIM),
        Phase::Dull => None,
        // The whole body greys with it.
        Phase::Spent(back) => Some(0.45 + 0.55 * back),
    }
}

#[derive(Component, Clone, Copy)]
pub enum Part {
    Gland(usize),
    Halo(usize),
    Ball(usize),
    Streaks(usize),
    Dash(usize, usize),
}

#[derive(Resource)]
pub struct Paints {
    gland: [Handle<StandardMaterial>; LIVE],
    /// The burst on each of its frames, for a reach of one metre.
    ball: [Handle<Mesh>; flash::BURST.len()],
    streaks: [Handle<Mesh>; flash::BURST.len()],
}

fn rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

/// Rings of the soft ball, out from its middle: how far, and how much is left.
const RINGS: [(f32, f32); 5] = [
    (0.0, 1.0),
    (0.3, 0.82),
    (0.55, 0.5),
    (0.8, 0.18),
    (1.0, 0.0),
];
/// Segments round it.
const SEGS: u32 = 24;

/// **The soft ball `age` frames old**, a metre to its rim: a disc to be turned
/// to the eye, nothing at its rim, so there is no edge to see.
fn ball_mesh(age: usize) -> Mesh {
    let ball = flash::BURST[age].0;
    let mut disc = Sheet::default();
    for (r, left) in RINGS {
        for n in 0..SEGS {
            let a = std::f32::consts::TAU * n as f32 / SEGS as f32;
            let at = Vec3::new(a.cos() * r, a.sin() * r, 0.0);
            disc.lit(
                at,
                Vec3::ZERO,
                flash::RING,
                ball * left,
                [0.0; 2],
                [4.0, 0.0],
            );
        }
    }
    for k in 0..RINGS.len() as u32 - 1 {
        for n in 0..SEGS {
            let (a, b) = (k * SEGS + n, k * SEGS + (n + 1) % SEGS);
            // Both ways round: the material culls the backs.
            disc.i.extend([a, a + SEGS, b + SEGS, a, b + SEGS, b]);
            disc.i.extend([a, b + SEGS, a + SEGS, a, b, b + SEGS]);
        }
    }
    disc.build()
}

/// **The streaks `age` frames old**, of a metre's reach: from the middle to
/// the reach on every frame, two crossed blades each, tapered, thinner and
/// fainter as they age.
fn streak_mesh(age: usize) -> Mesh {
    let (_, strong, wide) = flash::BURST[age];
    // The width is metres: taken off the reach the mesh is scaled by.
    let wide = wide / 3.2;
    let mut s = Sheet::default();
    for k in 0..flash::STREAKS {
        // Round about, some low and some high, none two alike.
        let a = std::f32::consts::TAU * (k as f32 + 0.37 * (k % 3) as f32) / flash::STREAKS as f32;
        let up = [0.05, 0.45, 0.2, 0.75][k % 4];
        let out = Vec3::new(a.cos(), up, a.sin()).normalize();
        let side = out.cross(Vec3::Y).normalize_or(Vec3::X);
        let long = 1.0 - 0.14 * (k % 3) as f32;
        for across in [side, side.cross(out)] {
            let base = s.p.len() as u32;
            let (near, far) = (out * 0.06, out * long);
            for (at, a) in [
                (near - across * wide, strong),
                (near + across * wide, strong),
                (far + across * wide * 0.1, strong * 0.3),
                (far - across * wide * 0.1, strong * 0.3),
            ] {
                s.lit(at, Vec3::ZERO, flash::WHITE, a, [0.0; 2], [4.0, 0.0]);
            }
            s.i.extend([0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2].map(|i| base + i));
        }
    }
    s.build()
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lights: ResMut<Assets<Light>>,
) {
    let orb = meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap());
    // The halo: one soft speck a metre to its rim, drawn a little toward the
    // eye so the body does not cut it in half.
    let mut halo = Sheet::default();
    for uv in [[-1.0f32, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        let size = Vec3::new(1.0, 2.0, 0.6);
        halo.lit(Vec3::ZERO, size, flash::RING, 0.55, uv, [4.0, 0.0]);
    }
    halo.i.extend([0, 1, 2, 0, 2, 3]);
    // A dash of the ring: a metre by a metre, lying flat, both ways round.
    let mut dash = Sheet::default();
    for (x, z) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
        let at = Vec3::new(x, 0.0, z);
        dash.lit(at, Vec3::ZERO, flash::RING, 0.95, [0.0; 2], [4.0, 0.0]);
    }
    dash.i.extend([0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]);
    let (halo, dash) = (meshes.add(halo.build()), meshes.add(dash.build()));
    let paints = Paints {
        gland: std::array::from_fn(|_| {
            materials.add(StandardMaterial {
                base_color: rgb(flash::YELLOW),
                unlit: true,
                ..default()
            })
        }),
        ball: std::array::from_fn(|age| meshes.add(ball_mesh(age))),
        streaks: std::array::from_fn(|age| meshes.add(streak_mesh(age))),
    };
    let light = lights.add(Light::climb());
    for slot in 0..LIVE {
        let mut drawn = |part: Part, mesh: &Handle<Mesh>| {
            commands
                .spawn((
                    part,
                    Mesh3d(mesh.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                ))
                .id()
        };
        let gland = drawn(Part::Gland(slot), &orb);
        let lights: [Entity; 3 + DASHES] = std::array::from_fn(|k| match k {
            0 => drawn(Part::Halo(slot), &halo),
            1 => drawn(Part::Ball(slot), &paints.ball[0]),
            2 => drawn(Part::Streaks(slot), &paints.streaks[0]),
            _ => drawn(Part::Dash(slot, k - 3), &dash),
        });
        commands
            .entity(gland)
            .insert(MeshMaterial3d(paints.gland[slot].clone()));
        for e in lights {
            commands.entity(e).insert(MeshMaterial3d(light.clone()));
        }
    }
    commands.insert_resource(paints);
}

#[derive(Clone, Copy)]
struct Drawn {
    phase: Phase,
    gland: (Vec3, Quat, Vec3),
    burst: (Vec3, f32),
}

/// **Each frame**: every awake creature of light's gland, halo, ring and
/// burst.
pub fn draw(
    sim: Res<crate::Sim>,
    paints: Option<Res<Paints>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(&Part, &mut Mesh3d, &mut Transform, &mut Visibility)>,
    camera: Query<&Transform, (With<crate::MainCamera>, Without<Part>)>,
    storey: Res<crate::storey::Storey>,
) {
    let Some(paints) = paints else {
        return;
    };
    if storey.bowl() {
        for (_, _, _, mut seen) in &mut parts {
            seen.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    let w = &sim.cur;
    let ground = w.terrain();
    let origin = w.map_origin();
    let v = |p: sim::V3| {
        Vec3::new(
            p.x.to_f32_for_render(),
            p.y.to_f32_for_render(),
            p.z.to_f32_for_render(),
        )
    };
    let blank = PartBox {
        centre: sim::V3::ZERO,
        axes: [sim::V3::ZERO; 3],
        half: sim::V3::ZERO,
        name: "",
    };
    let drawn: [Option<Drawn>; LIVE] = std::array::from_fn(|slot| {
        let l = &w.bred.live[slot];
        let phase = w.bred.on.then(|| phase(w, l)).flatten()?;
        let mut boxes = [blank; MAX_PARTS];
        let n = world::boxes(l, w.frame as i32, origin, &mut boxes);
        view::wild::spent(l, &mut boxes[..n]);
        let b = boxes[..n].iter().find(|b| b.name.starts_with("gland"))?;
        let (turn, size) = crate::wild::placed(b);
        let burst = world::light_cue(l, w.frame as i32, origin, &ground)
            .map_or((Vec3::ZERO, 0.0), |c| {
                (v(c.burst.0), c.burst.1.to_f32_for_render())
            });
        Some(Drawn {
            phase,
            gland: (v(b.centre), turn, size),
            burst,
        })
    });
    for (slot, d) in drawn.iter().enumerate() {
        let Some(d) = d else {
            continue;
        };
        let want = rgb(match d.phase {
            Phase::Gathering(p) => flash::colour(p),
            Phase::Burst(_) => flash::WHITE,
            Phase::Dull => flash::DULL,
            Phase::Spent(back) => std::array::from_fn(|k| {
                flash::DULL[k] * 0.55 + (flash::YELLOW[k] - flash::DULL[k] * 0.55) * back
            }),
        });
        // Looked at before it is taken mutably, so an unchanged gland is not
        // sent to the card again.
        if materials
            .get(&paints.gland[slot])
            .is_some_and(|m| m.base_color != want)
            && let Some(m) = materials.get_mut(&paints.gland[slot])
        {
            m.base_color = want;
        }
    }
    let eye = camera.single().map_or(Vec3::ZERO, |c| c.translation);
    for (part, mut mesh, mut at, mut seen) in &mut parts {
        let slot = match *part {
            Part::Gland(s) | Part::Halo(s) | Part::Ball(s) | Part::Streaks(s) => s,
            Part::Dash(s, _) => s,
        };
        let place = drawn[slot].and_then(|d| {
            let (centre, turn, size) = d.gland;
            let grown = size * swell(d.phase);
            let across = size.max_element();
            match *part {
                Part::Gland(_) => Some(Transform {
                    translation: centre,
                    rotation: turn,
                    // Proud of the box or the skin under it.
                    scale: grown.max(Vec3::splat(flash::LEAST * swell(d.phase))) * 1.12,
                }),
                Part::Halo(_) => {
                    let r = match d.phase {
                        Phase::Gathering(p) => flash::halo(p, across)?,
                        Phase::Burst(age) => flash::halo(1.0, across)? * (1.0 - 0.1 * age as f32),
                        Phase::Dull | Phase::Spent(_) => return None,
                    };
                    Some(Transform::from_translation(centre).with_scale(Vec3::splat(r)))
                }
                Part::Ball(_) => {
                    let Phase::Burst(age) = d.phase else {
                        return None;
                    };
                    if mesh.0 != paints.ball[age] {
                        mesh.0 = paints.ball[age].clone();
                    }
                    // Turned to the eye, and drawn toward it so that the
                    // ground does not cut it with a line: smaller by as much,
                    // to look the same size.
                    let to = eye - centre;
                    let off = to.length().max(0.1);
                    let near = (off - 1.5).clamp(0.0, 2.6);
                    Some(
                        Transform::from_translation(centre + to / off * near)
                            .looking_to(-to / off, Vec3::Y)
                            .with_scale(Vec3::splat(d.burst.1 * (off - near) / off)),
                    )
                }
                Part::Streaks(_) => {
                    let Phase::Burst(age) = d.phase else {
                        return None;
                    };
                    if mesh.0 != paints.streaks[age] {
                        mesh.0 = paints.streaks[age].clone();
                    }
                    Some(Transform::from_translation(centre).with_scale(Vec3::splat(d.burst.1)))
                }
                Part::Dash(_, k) => {
                    let share = match d.phase {
                        Phase::Gathering(p) => flash::ring(p)?,
                        Phase::Burst(_) => 1.0,
                        Phase::Dull | Phase::Spent(_) => return None,
                    };
                    let r = d.burst.1 * share;
                    let step = std::f32::consts::TAU / DASHES as f32;
                    let a = step * k as f32;
                    let fx = |f: f32| sim::Fx::from_raw((f * 65536.0) as i32);
                    let on = |a: f32| (d.burst.0.x + a.cos() * r, d.burst.0.z + a.sin() * r);
                    // On whatever is there: the ground, a stone, the water.
                    let height = |a: f32| {
                        let (x, z) = on(a);
                        let above = sim::V3::new(fx(x), fx(d.burst.0.y + 1.0), fx(z));
                        let y = ground.ground_under(above).to_f32_for_render();
                        ground
                            .water_surface_at(above)
                            .map_or(y, |w| y.max(w.to_f32_for_render()))
                    };
                    let ((x, z), y) = (on(a), height(a));
                    // **The ring breaks at a stone**: no piece of it where its
                    // ends or its neighbours stand much higher or lower, or it
                    // hangs in the air as a loose bar.
                    let centre =
                        sim::V3::new(fx(d.burst.0.x), fx(d.burst.0.y + 1.0), fx(d.burst.0.z));
                    let under = ground.ground_under(centre).to_f32_for_render();
                    if (y - under).abs() > STEP
                        || [-1.0f32, -0.45, 0.45, 1.0]
                            .iter()
                            .any(|&o| (height(a + o * step) - y).abs() > STEP)
                    {
                        return None;
                    }
                    let long = step * r * 0.85;
                    Some(Transform {
                        translation: Vec3::new(x, y + 0.06, z),
                        rotation: Quat::from_rotation_y(-a + std::f32::consts::FRAC_PI_2),
                        scale: Vec3::new(long, 1.0, 0.18),
                    })
                }
            }
        });
        match place {
            Some(place) => {
                *at = place;
                seen.set_if_neq(Visibility::Inherited);
            }
            None => {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
