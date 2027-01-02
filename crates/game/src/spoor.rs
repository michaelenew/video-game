//! Weight at a planted foot, a blow through the ground and a flight of quills.
//! The simulation supplies every footprint and shot via `view::spoor`. One
//! batched mesh, bounded work, no entities left on the playing field.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::{NoFrustumCulling, VisibilitySystems};
use sim::arena::Material;
use sim::breed::build::MoveKind;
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
    if w.bred.on {
        use sim::breed::{homes, world};
        for l in &w.bred.live {
            // The first hunt's heavy moves, and the Rush of the animal that
            // tells its lane (the lookout's shelf, `underfall::shelf`).
            let lane = l.kind as usize == homes::LANE_KIND && world::rushing(l);
            // ... and the crossing's hunters' heavy moves (`homes::ROUTE`).
            let told = world::told_on_the_floor(l);
            if (l.kind as usize != homes::FIRST_HUNT && !lane && !told) || l.act != 3 {
                continue;
            }
            let floor = w.terrain();
            let Some(cue) = world::stone_cue(l, w.frame as i32, w.map_origin(), &floor) else {
                continue;
            };
            if let Some(line) = cue.line {
                b.lane(
                    view::spoor::lane_rows(line, &floor),
                    cue.progress.to_f32_for_render(),
                    cue.live,
                );
            } else if let Some((pivot, reach, start, span, inner)) =
                world::blow_wedge(l, w.frame as i32, w.map_origin(), &floor)
            {
                // The tail's sweep is the wedge it sweeps.
                let at = crate::fx3(pivot.sub(w.map_origin())) + Vec3::Y * 0.085;
                let (progress, live) = (cue.progress.to_f32_for_render(), cue.live);
                b.wedge(
                    at,
                    reach.to_f32_for_render(),
                    start.to_f32_for_render() * std::f32::consts::TAU,
                    span.to_f32_for_render() * std::f32::consts::TAU,
                    progress,
                    live,
                );
                b.disc(at, inner.to_f32_for_render(), progress, live);
            } else if let Some((at, radius)) = cue.field {
                b.disc(
                    crate::fx3(at.sub(w.map_origin())) + Vec3::Y * 0.085,
                    radius.to_f32_for_render(),
                    cue.progress.to_f32_for_render(),
                    cue.live,
                );
            }
        }
    }
    for (trace, age) in sim.spoor.shown(w) {
        let at = crate::fx3(trace.at.sub(w.map_origin()));
        let d = camera.translation.distance_squared(at);
        if d > 95. * 95. {
            continue;
        }
        if trace.sign == Sign::Saliva {
            b.saliva(trace, at);
        } else if trace.sign == Sign::Spatter {
            b.spatter(trace, age, at);
        } else if trace.sign == Sign::Bristle {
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

    // Keep the centre translucent so the surface still reads. The rim
    // and advancing front carry most of the warning in tall grass.
    fn lane(
        &mut self,
        mut rows: impl Iterator<Item = (f32, [sim::V3; 5])>,
        progress: f32,
        live: bool,
    ) {
        let point = |p| crate::fx3(p) + Vec3::Y * 0.085;
        let Some((_, first)) = rows.next() else {
            return;
        };
        let mut prev = first.map(point);
        for (fraction, row) in rows {
            let next = row.map(point);
            let (rgb, fill) = if live {
                (Vec3::new(1., 0.025, 0.01), 0.37)
            } else if fraction > progress {
                (Vec3::new(0.4, 0.025, 0.68), 0.14)
            } else if progress - fraction < 0.055 {
                (Vec3::new(0.91, 0.48, 1.), 0.66)
            } else {
                (Vec3::new(0.52, 0.04, 1.), 0.35)
            };
            for i in 0..4 {
                let opacity = if i == 0 || i == 3 { 0.76 } else { fill };
                self.facet([prev[i], prev[i + 1], next[i]], rgb, [opacity; 3]);
                self.facet([next[i], prev[i + 1], next[i + 1]], rgb, [opacity; 3]);
            }
            prev = next;
        }
    }

    /// **The wedge a sweep covers**, a fan from its pivot, in the disc's colours.
    fn wedge(&mut self, at: Vec3, radius: f32, start: f32, span: f32, progress: f32, live: bool) {
        const STEPS: usize = 24;
        let (rgb, fill) = if live {
            (Vec3::new(1., 0.025, 0.01), 0.37)
        } else {
            (Vec3::new(0.52, 0.04, 1.), 0.14 + 0.24 * progress)
        };
        for i in 0..STEPS {
            let (s0, c0) = (start + span * i as f32 / STEPS as f32).sin_cos();
            let (s1, c1) = (start + span * (i + 1) as f32 / STEPS as f32).sin_cos();
            let a = at + Vec3::new(c0, 0., s0) * radius;
            let b = at + Vec3::new(c1, 0., s1) * radius;
            self.facet([at, a, b], rgb, [fill, 0.76, 0.76]);
        }
    }

    /// **Where a heavy blow will land**, in the same colours as the charge's
    /// lane: violet through the windup, filling as it gathers, red while out.
    fn disc(&mut self, at: Vec3, radius: f32, progress: f32, live: bool) {
        const SIDES: usize = 28;
        let (rgb, fill) = if live {
            (Vec3::new(1., 0.025, 0.01), 0.37)
        } else {
            (Vec3::new(0.52, 0.04, 1.), 0.14 + 0.24 * progress)
        };
        for i in 0..SIDES {
            let (s0, c0) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let (s1, c1) = ((i + 1) as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let a = at + Vec3::new(c0, 0., s0) * radius;
            let b = at + Vec3::new(c1, 0., s1) * radius;
            self.facet([at, a, b], rgb, [fill, 0.76, 0.76]);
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

    // A dark lip against bright land and a wet highlight against reeds.
    // The rounded leading edge also reads when coming straight at the eye.
    fn bead(&mut self, at: Vec3, r: f32, opacity: f32) {
        let [rim, acid, glint] = look::hit::SPIT.map(Vec3::from_array);
        let x = self.right * r;
        let y = self.up * r;
        for (colour, d) in [(rim, 1.), (acid, 0.8)] {
            let mut last = at + x * d;
            for i in 1..=8 {
                let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let next = at + (x * c + y * s) * d;
                self.facet([at, last, next], colour, [opacity; 3]);
                last = next;
            }
        }
        self.facet(
            [at - x * 0.65, at + y * 0.73, at + x * 0.36 + y * 0.31],
            glint,
            [opacity; 3],
        );
    }

    // Small drops draw into the open jaw. At release a short fan of
    // spray hangs over the mouth, well behind the moving tip.
    fn saliva(&mut self, t: &Trace, at: Vec3) {
        let r = t.radius;
        let gather = 1. - t.force;
        for (x, y) in [(-1.45, 1.9), (0.42, 2.65), (2.1, 0.9)] {
            let offset = (self.right * x + self.up * y) * (r * (0.55 + gather * 1.5));
            self.bead(at + offset, r * (0.21 + 0.23 * gather), 1.);
        }
        self.bead(at, r, 1.);
    }

    fn spit(&mut self, t: &Trace, age: u32, start: Vec3, end: Vec3) {
        let [rim, acid, glint] = look::hit::SPIT.map(Vec3::from_array);
        let through = age as f32 / t.duration() as f32;
        let life = 1. - through;
        if t.leaves_mouth {
            let r = t.radius;
            for (x, y) in [(-1.5, 2.4), (0.3, 3.3), (2., 1.9)] {
                let drift = self.right * x + self.up * (y - 4. * through);
                let drop = start + drift * (r * (0.35 + 2. * through));
                self.bead(drop, r * (0.23 + 0.28 * life), 1. - through * through);
            }
        }
        // A horizontal shot previously drew a triangle whose base was
        // horizontal too, disappearing when the hunter looked across it.
        let normal = self
            .right
            .cross(self.up)
            .cross(end - start)
            .normalize_or(self.up);
        let half = normal * (t.radius * (0.12 + life * 0.36));
        for (width, colour) in [(1., rim), (0.77, acid), (0.23, glint)] {
            let a = half * (width * 0.8);
            let b = half * width;
            let tail = life * 0.93;
            self.facet([start - a, start + a, end - b], colour, [tail, tail, life]);
            self.facet([end - b, start + a, end + b], colour, [life, tail, life]);
        }
        if age == 0 {
            self.bead(end, t.radius * 0.92, 1.);
        }
    }

    // The strand breaks against the near face of the target. Carry the
    // splash back toward its source so a second attacker stays legible.
    fn spatter(&mut self, t: &Trace, age: u32, at: Vec3) {
        let [_, acid, glint] = look::hit::SPIT.map(Vec3::from_array);
        let through = age as f32 / t.duration() as f32;
        let r = t.radius * (1. - through);
        let back = -crate::fx3(t.to);
        let base =
            (self.right * back.dot(self.right) + self.up * back.dot(self.up)).normalize_or(self.up);
        let cross = self.right.cross(self.up).cross(base);
        let reach = t.radius * (0.7 + 0.92 * (through * 4.).min(1.));
        for (i, bend) in [-1.5_f32, -0.3, 0.62, 1.76].into_iter().enumerate() {
            let (s, c) = bend.sin_cos();
            let tongue = base * c + cross * s;
            let side = (cross * c - base * s) * (r * 0.41);
            let tip = at + tongue * reach * (if i % 2 == 0 { 0.67 } else { 1. })
                - self.up * (through * through * 0.25);
            self.facet([at - side, at + side, tip], acid, [1. - through; 3]);
            self.facet([at, at + side, tip], glint, [1. - through; 3]);
        }
    }

    // Quills fly along the actual swept interval. From head-on, foreshortening
    // hides the shafts, so retain a small dark collar around each light tip.
    fn flight(&mut self, t: &Trace, age: u32, start: Vec3, end: Vec3) {
        if t.kind == MoveKind::Spit {
            self.spit(t, age, start, end);
            return;
        }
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
            if matches!(t.kind, MoveKind::Spew | MoveKind::WebShot) {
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
        let rake = t.sign == Sign::Rake;
        let wet = t.surface == Material::Water;
        let r = t.radius;
        let f = t.force;
        let forward = crate::fx3(t.to);
        let sideways = forward.cross(Vec3::Y);
        let (soil, light) = earth(t.surface);
        let mut state = t.seed;
        let mut noise = move || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f32 / 16777216.
        };
        let phase = noise() * std::f32::consts::TAU;
        let on_ground = |p: Vec3| at + p + Vec3::Y * (t.rise(p.x, p.z) + 0.042);
        // Grass hid the fracture and the victim flashed above clean
        // ground. Raise broken turf from the cracks to the actual rim,
        // showing the low cut face through the grass. In water the same
        // impulse throws a ragged sheet of spray instead of lifting soil.
        let height = t.heave(age);
        if height > 0. {
            // Independent stream so clods keep their paths as the heave settles.
            let mut detail = noise;
            for i in 0..13 {
                let (s, c) = (phase + (i as f32 + 0.31 * detail()) * (std::f32::consts::TAU / 13.))
                    .sin_cos();
                let out = forward * c + sideways * s;
                let w = out.cross(Vec3::Y) * (r * (0.09 + 0.11 * detail()));
                let tip = out * r;
                let root = on_ground(out * (r * (0.14 + 0.23 * detail())));
                let lip = on_ground(tip * (0.71 + 0.19 * detail()) - w * 0.62)
                    + Vec3::Y * height * (0.63 + 0.37 * detail());
                let end = on_ground(tip * 0.96 + w) + Vec3::Y * height * (0.28 + 0.57 * detail());
                let edge = on_ground(tip);
                let face = if wet { light } else { soil };
                self.facet([root, lip, end], face, [0.18, 0.86, 0.7]);
                self.facet([edge, lip, end], light, [0.62, 0.94, 0.68]);
                self.facet([root, lip, edge], light, [0.12, 0.65, 0.27]);
            }
        }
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
            } else if t.skid > 0. {
                // The claws leave paired cuts along the slide. The bright
                // lip at the stop faces the dirt being shoved ahead of it.
                let width = sideways * r * 0.32;
                let back = -forward * t.skid;
                for side in [-1., 1.] {
                    let edge = sideways * (side * r * 0.44);
                    let a = on_ground(edge - width);
                    let b = on_ground(edge + width);
                    let c = on_ground(edge + back - width * 0.57);
                    let d = on_ground(edge + back + width * 0.57);
                    self.facet([a, b, c], torn, [fade, fade, 0.4 * fade]);
                    self.facet([d, b, c], torn, [0.4 * fade, fade, 0.4 * fade]);
                    let lip = on_ground(edge + forward * (0.73 * r));
                    self.facet([a, b, lip], light, [0.84 * fade, 0.84 * fade, 0.]);
                }
            } else {
                let width = sideways * r * 0.63;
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
        // Speed carries soil clear of the print. Driving feet rake it
        // behind them. Braking feet plough it forward. The shock leaves
        // the middle open so the hunter stays visible through the burst.
        let n = if heavy {
            15
        } else if t.skid > 0. || rake {
            9
        } else {
            5
        };
        let travel_range = if heavy {
            r
        } else if rake {
            r + 1.55 * f
        } else {
            r + 0.82 * f
        };
        for i in 0..n {
            let (s, c) = (phase + i as f32 * 2.4).sin_cos();
            let out = if heavy {
                forward * c + sideways * s
            } else {
                let along = if t.skid > 0. || rake {
                    forward
                } else {
                    -forward
                };
                (along + sideways * s * (0.48 + noise())).normalize_or_zero()
            };
            let path = out * (travel_range * (0.52 + 0.48 * noise()));
            let life = if heavy { 23. } else { 16. } + noise() * 13.;
            let travel = (age / life).min(1.);
            let lift = (0.32 + noise() * 0.5) * f * 4. * travel * (1. - travel);
            let size = (0.045 + noise() * 0.087) * f * (1. - travel * travel);
            if travel >= 1. {
                continue;
            }
            let start = if heavy { 0.38 } else { 0.12 };
            let clod = on_ground(path * (start + (1. - start) * travel)) + Vec3::Y * lift;
            let (sin, cos) = (phase + travel * (4. + c * 3.)).sin_cos();
            let side = (self.right * cos + self.up * sin) * size;
            let rise = (self.up * cos - self.right * sin) * size;
            self.facet([clod - side, clod + side, clod + rise * 1.5], soil, [1.; 3]);
            self.facet(
                [clod - side, clod + side, clod - rise * 0.65],
                light,
                [0.93; 3],
            );
            // Finer dust runs out low and slows while the clods fall.
            let spread = 1. - (1. - travel).powi(3);
            let center = on_ground(path * (start + (1. - start) * spread))
                + Vec3::Y * (0.13 + 0.31 * travel) * f;
            let span = (0.18 + spread * 0.33) * f;
            let density = (1. - travel) * 0.65;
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
