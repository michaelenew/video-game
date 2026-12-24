//! **The flash that is seen coming** (`look::flash`, told by
//! `world::light_cue`): the gland of an animal of light swells and whitens
//! with a halo round it, a ring runs out on the ground to the flash's true
//! reach, the burst is three frames of a thin shell, and the gland is dull
//! while it rests. All of it from the snapshot; a fixed pool, no allocation.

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

/// What a creature's flash is doing this frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Gathering(f32),
    /// The burst, so many frames old.
    Burst(usize),
    Dull,
}

/// What the creature in this record is doing with its light, if it has one.
pub fn phase(w: &sim::World, l: &Live) -> Option<Phase> {
    if !l.alive() || l.kind == world::NONE {
        return None;
    }
    if world::genome_of(l.kind as usize).organ.magic != Magic::Light {
        return None;
    }
    let ground = w.terrain();
    let cue = |l: &Live| world::light_cue(l, w.frame as i32, w.map_origin(), &ground);
    let Some(now) = cue(l) else {
        return (l.brain.rest > 0).then_some(Phase::Dull);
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
        return Some(Phase::Dull);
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
    }
}

#[derive(Component, Clone, Copy)]
pub enum Part {
    Gland(usize),
    Halo(usize),
    Shell(usize),
    Dash(usize, usize),
}

#[derive(Resource)]
pub struct Paints {
    gland: [Handle<StandardMaterial>; LIVE],
    shell: [Handle<StandardMaterial>; LIVE],
}

fn rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lights: ResMut<Assets<Light>>,
) {
    let ball = meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap());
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
    let light = lights.add(Light::climb());
    let gland = std::array::from_fn(|_| {
        materials.add(StandardMaterial {
            base_color: rgb(flash::YELLOW),
            unlit: true,
            ..default()
        })
    });
    let shell = std::array::from_fn(|_| {
        materials.add(StandardMaterial {
            base_color: rgb(flash::WHITE).with_alpha(0.1),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            ..default()
        })
    });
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
        let g = drawn(Part::Gland(slot), &ball);
        let s = drawn(Part::Shell(slot), &ball);
        let h = drawn(Part::Halo(slot), &halo);
        let dashes: [Entity; DASHES] = std::array::from_fn(|k| drawn(Part::Dash(slot, k), &dash));
        commands
            .entity(g)
            .insert(MeshMaterial3d(gland_of(&gland, slot)));
        commands
            .entity(s)
            .insert(MeshMaterial3d(gland_of(&shell, slot)));
        for e in dashes.into_iter().chain([h]) {
            commands.entity(e).insert(MeshMaterial3d(light.clone()));
        }
    }
    commands.insert_resource(Paints { gland, shell });
}

fn gland_of(of: &[Handle<StandardMaterial>; LIVE], slot: usize) -> Handle<StandardMaterial> {
    of[slot].clone()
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
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let Some(paints) = paints else {
        return;
    };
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
        if let Phase::Burst(age) = d.phase
            && let Some(m) = materials.get_mut(&paints.shell[slot])
        {
            m.base_color = rgb(flash::RING).with_alpha(flash::BURST[age].1);
        }
    }
    for (part, mut at, mut seen) in &mut parts {
        let (Part::Gland(slot) | Part::Halo(slot) | Part::Shell(slot) | Part::Dash(slot, _)) =
            *part;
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
                        Phase::Gathering(p) => flash::halo(p, across),
                        Phase::Burst(age) => flash::halo(1.0, across) * (1.5 - 0.25 * age as f32),
                        Phase::Dull => return None,
                    };
                    Some(Transform::from_translation(centre).with_scale(Vec3::splat(r)))
                }
                Part::Shell(_) => match d.phase {
                    Phase::Burst(age) => Some(
                        Transform::from_translation(d.burst.0)
                            .with_scale(Vec3::splat(2.0 * d.burst.1 * flash::BURST[age].0)),
                    ),
                    _ => None,
                },
                Part::Dash(_, k) => {
                    let share = match d.phase {
                        Phase::Gathering(p) => flash::ring(p)?,
                        Phase::Burst(_) => 1.0,
                        Phase::Dull => return None,
                    };
                    let r = d.burst.1 * share;
                    let a = std::f32::consts::TAU * k as f32 / DASHES as f32;
                    let (x, z) = (d.burst.0.x + a.cos() * r, d.burst.0.z + a.sin() * r);
                    let fx = |f: f32| sim::Fx::from_raw((f * 65536.0) as i32);
                    // On whatever is there: the ground, a stone, the water.
                    let above = sim::V3::new(fx(x), fx(d.burst.0.y + 1.0), fx(z));
                    let mut y = ground.ground_under(above).to_f32_for_render();
                    if let Some(water) = ground.water_surface_at(above.x, above.z) {
                        y = y.max(water.to_f32_for_render());
                    }
                    let long = std::f32::consts::TAU * r / DASHES as f32 * 0.85;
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
