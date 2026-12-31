//! Weight at a planted foot, a blow through the ground and a flight of quills.
//! The simulation supplies every footprint and shot via `view::spoor`. One
//! batched mesh, bounded work, no entities left on the playing field.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::{NoFrustumCulling, VisibilitySystems};
use sim::arena::Material;
use view::spoor::{Sign, Trace};

pub struct SpoorPlugin;

impl Plugin for SpoorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            PostUpdate,
            draw.before(TransformSystem::TransformPropagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

const VERTICES: usize = 8192 * 3;

#[derive(Resource)]
struct Batch {
    entity: Entity,
    mesh: Handle<Mesh>,
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    used: usize,
    right: Vec3,
    up: Vec3,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0_f32; 3]; VERTICES])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0_f32, 1., 0.]; VERTICES])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0_f32; 4]; VERTICES]),
    );
    let paint = materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let entity = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
            Name::new("spoor and quills"),
        ))
        .id();
    commands.insert_resource(Batch {
        entity,
        mesh,
        positions: vec![[0.; 3]; VERTICES],
        colours: vec![[0.; 4]; VERTICES],
        used: 0,
        right: Vec3::X,
        up: Vec3::Y,
    });
}

fn draw(
    sim: Res<crate::Sim>,
    mut batch: ResMut<Batch>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&Transform, With<crate::MainCamera>>,
    mut drawn: Query<&mut Visibility>,
) {
    let Ok(mut seen) = drawn.get_mut(batch.entity) else {
        return;
    };
    let w = &sim.cur;
    let Ok(camera) = cameras.single() else {
        return;
    };
    let b = &mut *batch;
    b.right = camera.right().as_vec3();
    b.up = camera.up().as_vec3();
    let old = b.used;
    b.used = 0;
    for (trace, age) in sim.spoor.shown(w) {
        let at = crate::fx3(trace.at.sub(w.map_origin()));
        let d = camera.translation.distance_squared(at);
        if d > 95. * 95. {
            continue;
        }
        if trace.sign == Sign::Bristle {
            b.bristles(trace, at);
        } else if trace.sign == Sign::Flight {
            b.flight(trace, age, at, crate::fx3(trace.to.sub(w.map_origin())));
        } else if d > 0.7 {
            b.strike(trace, age as f32 + sim.clock.alpha(), at);
        }
    }
    if b.used == 0 {
        seen.set_if_neq(Visibility::Hidden);
        // Retain the previous upload length so stale triangles are
        // erased when this batch becomes visible again.
        b.used = old;
        return;
    }
    let Some(mesh) = meshes.get_mut(&b.mesh) else {
        return;
    };
    if let Some(VertexAttributeValues::Float32x3(to)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        to[..b.used].copy_from_slice(&b.positions[..b.used]);
        if old > b.used {
            to[b.used..old].fill([0.; 3]);
        }
    }
    if let Some(VertexAttributeValues::Float32x4(to)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        to[..b.used].copy_from_slice(&b.colours[..b.used]);
    }
    seen.set_if_neq(Visibility::Inherited);
}

/// Linear colours. A wet step sheds drops and leaves no fissure.
fn earth(m: Material) -> (Vec3, Vec3) {
    match m {
        Material::Water => (Vec3::new(0.08, 0.4, 0.55), Vec3::new(0.6, 0.95, 1.0)),
        Material::Stone | Material::Rock | Material::Crystal => {
            (Vec3::new(0.15, 0.12, 0.11), Vec3::new(0.62, 0.58, 0.50))
        }
        Material::Snow | Material::Ash => (Vec3::splat(0.31), Vec3::splat(0.9)),
        Material::Sand => (Vec3::new(0.36, 0.18, 0.05), Vec3::new(0.92, 0.64, 0.34)),
        _ => (Vec3::new(0.20, 0.084, 0.03), Vec3::new(0.74, 0.48, 0.22)),
    }
}

impl Batch {
    fn facet(&mut self, points: [Vec3; 3], rgb: Vec3, alpha: [f32; 3]) {
        if self.used + 3 > VERTICES {
            return;
        }
        for (p, a) in points.into_iter().zip(alpha) {
            self.positions[self.used] = p.to_array();
            self.colours[self.used] = rgb.extend(a).to_array();
            self.used += 1;
        }
    }

    // The rack unbends and fans on the tail before the actual volley.
    fn bristles(&mut self, t: &Trace, root: Vec3) {
        let out = crate::fx3(t.to);
        let side = out.cross(Vec3::Y);
        for i in -2..=2 {
            let blade = (Vec3::Y + side * (i as f32 * 0.52) + out * (t.force - 0.6)).normalize();
            let foot = root + side * t.radius * 0.11 * i as f32;
            let tip = foot + blade * t.radius * (0.18 + 1.13 * t.force);
            let edge = (self.right * 0.14 + self.up * 0.045) * t.radius;
            self.facet(
                [foot - edge, foot + edge, tip],
                Vec3::new(0.09, 0.05, 0.02),
                [1.; 3],
            );
            self.facet([foot, foot + edge, tip], Vec3::new(1., 0.73, 0.28), [1.; 3]);
        }
    }

    // Quills fly along the actual swept interval. From head-on, foreshortening
    // hides the shafts, so retain a small dark collar around each light tip.
    fn flight(&mut self, t: &Trace, age: u32, start: Vec3, end: Vec3) {
        let across = self.right;
        let up = self.up;
        let spine = end - start;
        let r = t.radius;
        let a = (1. - age as f32 / 4.).powi(2);
        for (x, y) in [
            (0., 0.),
            (-0.51, 0.35),
            (0.31, 0.67),
            (0.6, -0.34),
            (-0.35, -0.65),
        ] {
            let side = (across * x + up * y) * r;
            let tip = end + side;
            let back = start + side * 0.76;
            let w = across * (0.17 * r);
            let h = up * (0.18 * r);
            use sim::breed::build::MoveKind;
            if matches!(t.kind, MoveKind::Spit | MoveKind::Spew | MoveKind::WebShot) {
                let fluid = if t.kind == MoveKind::WebShot {
                    Vec3::new(0.87, 0.88, 0.94)
                } else {
                    Vec3::new(0.43, 0.82, 0.14)
                };
                self.facet([back, tip - w, tip + w], fluid, [0.15 * a, a, a]);
                self.facet([tip - h, tip - w, tip + h], fluid, [a; 3]);
                self.facet([tip - h, tip + w, tip + h], fluid * 0.72, [a; 3]);
                continue;
            }
            let dark = Vec3::new(0.095, 0.04, 0.018);
            let light = Vec3::new(1., 0.78, 0.29);
            self.facet([back - w, back + w, tip], dark, [0.4 * a, 0.4 * a, a]);
            self.facet([back - h, back + h, tip], light, [0.3 * a, 0.3 * a, a]);
            self.facet([tip - w - h, tip + w - h, tip + h], dark, [a; 3]);
            let lit = tip + spine.normalize_or_zero() * 0.01;
            self.facet(
                [lit - w * 0.6, lit + w * 0.6, lit + h * 0.85],
                light,
                [a; 3],
            );
        }
    }

    fn strike(&mut self, t: &Trace, age: f32, at: Vec3) {
        let heavy = t.sign == Sign::Break;
        let wet = t.surface == Material::Water;
        let r = t.radius;
        let f = t.force;
        let forward = crate::fx3(t.to);
        let sideways = forward.cross(Vec3::Y);
        let (soil, light) = earth(t.surface);
        let mut state = t.seed;
        let mut noise = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f32 / 16777216.
        };
        let phase = noise() * std::f32::consts::TAU;
        let on_ground = |p: Vec3| at + p + Vec3::Y * (p.x * t.grade[0] + p.z * t.grade[1] + 0.042);
        if !wet {
            let fade = ((t.duration() as f32 - age) / 34.).clamp(0., 1.);
            let torn = soil * 0.29;
            if heavy {
                // Broken wedges of contrasting cut faces and forked cracks,
                // irregular even on level pasture. Full reach on the hit tick.
                let reach = r;
                for i in 0..9 {
                    let (s, c) = (phase + (i as f32 + noise() * 0.53) * 0.698).sin_cos();
                    let out = forward * c + sideways * s;
                    let edge = out.cross(Vec3::Y);
                    let p = out * (reach * (0.28 + noise() * 0.26));
                    let q = p + edge * ((noise() - 0.5) * 0.27 * reach) + out * (reach * 0.15);
                    let tip = out * (reach * (0.78 + noise() * 0.22));
                    let w = edge * (reach * (0.038 + noise() * 0.05));
                    self.facet(
                        [on_ground(-w * 0.35), on_ground(p - w), on_ground(q)],
                        torn,
                        [0.85 * fade; 3],
                    );
                    self.facet(
                        [on_ground(p - w), on_ground(q), on_ground(p + w)],
                        soil,
                        [0.95 * fade; 3],
                    );
                    self.facet(
                        [
                            on_ground(q - w * 0.55),
                            on_ground(q + w * 0.55),
                            on_ground(tip),
                        ],
                        torn,
                        [fade; 3],
                    );
                    self.facet(
                        [
                            on_ground(q - w * 0.4),
                            on_ground(q),
                            on_ground(q - edge * 0.17 * reach + out * 0.14 * reach),
                        ],
                        torn,
                        [0.83 * fade; 3],
                    );
                }
            } else {
                let width = sideways * r * 0.45;
                let back = -forward * r;
                self.facet(
                    [on_ground(width), on_ground(-width), on_ground(back * 2.2)],
                    torn,
                    [0.86 * fade, 0.86 * fade, 0.12 * fade],
                );
                self.facet(
                    [on_ground(width), on_ground(-width), on_ground(-back * 0.65)],
                    soil,
                    [0.85 * fade; 3],
                );
            }
        }
        if age > 39. {
            return;
        }
        let n = if heavy { 15 } else { 5 };
        for i in 0..n {
            let (s, c) = (phase + i as f32 * 2.4).sin_cos();
            let out = if heavy {
                forward * c + sideways * s
            } else {
                sideways * s - forward * (0.3 + noise())
            };
            let path = out * (r * (0.48 + 0.52 * noise()));
            let life = if heavy {
                21. + noise() * 16.
            } else {
                12. + noise() * 10.
            };
            let travel = (age / life).min(1.);
            let lift = (0.28 + noise() * 0.66) * f * 4. * travel * (1. - travel);
            let at = on_ground(path * (0.22 + travel * 0.78)) + Vec3::Y * lift;
            let size = (0.04 + noise() * 0.105) * f * (1. - travel);
            let side = self.right * size;
            let rise = self.up * size;
            self.facet([at - side, at + side, at + rise * 1.65], soil, [0.95; 3]);
            self.facet([at - side, at + side, at - rise], light, [0.8; 3]);
            let center =
                on_ground(path * (0.28 + 0.77 * travel)) + Vec3::Y * (0.1 + 0.3 * travel) * f;
            let span = (0.13 + travel * 0.44) * f;
            let density = (1. - travel).powi(2) * 0.51;
            let mut prev = center + self.right * span;
            for j in 1..=7 {
                let (y, x) = (j as f32 * std::f32::consts::TAU / 7.).sin_cos();
                let next = center + (self.right * x + self.up * y * 0.73) * span;
                self.facet([center, prev, next], light, [density, 0., 0.]);
                prev = next;
            }
        }
    }
}
