//! **The seed pods drawn** (`sim::glide`, `look::pod`): a lantern-seed with a
//! fringe of petals, drawn in the game's own paint (vertex colours, lit like
//! everything standing still), hanging by a tendril from the nearest bough,
//! with a soft pool of light laid on what it hangs over. Gone while it grows
//! back. Drawing only: the catch is the simulation's.
//!
//! What a colour is, how the pod swells as a fighter comes under it and how it
//! drifts are `look::pod`; this builds the meshes and puts them where the
//! snapshot says. **No point light**: the glow is two additive meshes (a halo
//! round the pod, a pool on the floor) in the material the crystals' halos
//! are drawn in.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use sim::glide::{self, PODS};
use sim::underfall::root::LIMBS;

use crate::forms::Kit;
use crate::paint::Paint;

/// Round the body.
const ROUND: usize = 16;
/// Its profile, `(radius, height)` about where the hands take it, metres.
const BODY: [(f32, f32); 9] = [
    (0.02, -0.85),
    (0.40, -0.74),
    (0.72, -0.40),
    (0.85, 0.05),
    (0.72, 0.50),
    (0.40, 0.82),
    (0.20, 0.98),
    (0.14, 1.12),
    (0.02, 1.20),
];
/// Where the tendril meets the neck, and the fringe's size.
const NECK: f32 = 1.0;
const PETALS: usize = 8;
const PETAL: (f32, f32) = (2.1, 0.75);
/// The longest a tendril to a bough is, metres, and how far a bough is
/// still a bough.
const BOUGH_REACH: f32 = 20.0;
/// How far above the floor the pool lies.
const FLOOR_LIFT: f32 = 0.06;

fn lin(c: [f32; 3], a: f32) -> [f32; 4] {
    let l = look::tint::linear(c);
    [l[0], l[1], l[2], a]
}

/// **The body**: a round lantern with a neck, shaded smoothly from its lit
/// top to its shade, ribbed, with a soft rim.
fn body() -> Mesh {
    let mut kit = Kit::new();
    let at = |k: usize, i: usize| {
        let (r, y) = BODY[k];
        let (a, b) = (BODY[k.saturating_sub(1)], BODY[(k + 1).min(BODY.len() - 1)]);
        let n = Vec2::new(b.1 - a.1, a.0 - b.0).normalize_or(Vec2::X);
        let t = i as f32 / ROUND as f32 * std::f32::consts::TAU;
        let (s, c) = t.sin_cos();
        let rib = (0.5 + 0.5 * (t * 4.0).cos()).powi(4);
        (
            Vec3::new(c * r, y, s * r),
            Vec3::new(c * n.x, n.y, s * n.x),
            look::pod::body_tone(n.y, rib),
        )
    };
    for k in 0..BODY.len() - 1 {
        for i in 0..ROUND {
            let q = [at(k, i), at(k, i + 1), at(k + 1, i + 1), at(k + 1, i)];
            kit.smooth_poly(&q.map(|v| v.0), &q.map(|v| v.1), &q.map(|v| v.2));
        }
    }
    kit.build()
}

/// **The fringe**: `PETALS` leaves flaring down and out from the waist, each
/// a strip of rows and three columns (edge, vein, edge), toned across and
/// along.
fn fringe() -> Mesh {
    let mut kit = Kit::new();
    let rows = 5;
    for p in 0..PETALS {
        let yaw = p as f32 / PETALS as f32 * std::f32::consts::TAU;
        let (s, c) = yaw.sin_cos();
        let grid = |r: usize, col: usize| {
            let t = r as f32 / (rows - 1) as f32;
            let across = col as f32 - 1.0;
            let out = 0.55 + PETAL.0 * t * 0.8;
            let y = -0.15 - PETAL.0 * t * 0.55
                + 0.35 * (t * 3.1).sin().max(0.0)
                + if col == 1 { 0.06 } else { 0.0 };
            let wide = PETAL.1 * (std::f32::consts::PI * t.powf(0.8)).sin().max(0.04);
            (
                Vec3::new(c * out - s * wide * across, y, s * out + c * wide * across),
                look::pod::petal_tone(t, across),
            )
        };
        for r in 0..rows - 1 {
            for col in 0..2 {
                let q = [
                    grid(r, col),
                    grid(r, col + 1),
                    grid(r + 1, col + 1),
                    grid(r + 1, col),
                ];
                let mut n = (q[1].0 - q[0].0)
                    .cross(q[3].0 - q[0].0)
                    .normalize_or(Vec3::Y);
                if n.y < 0.0 {
                    n = -n;
                }
                kit.smooth_poly(&q.map(|v| v.0), &[n; 4], &q.map(|v| v.1));
            }
        }
    }
    kit.build()
}

/// **A tendril** through `points`, from the free end to the pod, tapering from
/// `from` to `to` metres thick, toned from the bough's own colour to the pod's.
fn tendril(points: &[Vec3], from: f32, to: f32, tones: (f32, f32)) -> Mesh {
    let mut kit = Kit::new();
    let n = points.len() - 1;
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let t = (a + b) * 0.5;
        kit.tube(
            points[k],
            points[k + 1],
            from + (to - from) * a,
            from + (to - from) * b,
            5,
            look::pod::tendril_tone(tones.0 + (tones.1 - tones.0) * t),
            None,
        );
    }
    kit.build()
}

/// The point at `t` of a cubic Bezier.
fn bezier(p: [Vec3; 4], t: f32) -> Vec3 {
    let u = 1.0 - t;
    p[0] * (u * u * u) + p[1] * (3.0 * u * u * t) + p[2] * (3.0 * u * t * t) + p[3] * (t * t * t)
}

/// **Where the nearest bough is from a pod**, metres.
fn bough(pod: Vec3) -> Vec3 {
    let mut best = Vec3::Y * 1000.0;
    for limb in &LIMBS {
        for j in limb.nodes {
            let at = Vec3::new(j.x as f32, j.top as f32, j.z as f32) * 0.01 - pod;
            if at.length() < best.length() {
                best = at;
            }
        }
    }
    best
}

/// **The pod's tendril, in the pod's own frame**, free end first: a curve from
/// the bough (with a bow in it, and a droop) down to the neck; or, with no
/// bough in reach (pod C's is 51 m off), a short thin curl that rises from the
/// neck and winds to a soft point.
fn tendril_of(pod: usize, toward: Vec3) -> Mesh {
    let neck = Vec3::Y * NECK;
    if toward.length() <= BOUGH_REACH {
        let len = toward.length();
        let side = Vec3::Y.cross(toward).normalize_or(Vec3::X);
        let p = [
            toward,
            toward + (neck - toward) * 0.33 + side * len * 0.16,
            neck + Vec3::Y * len * 0.32 - side * len * 0.06,
            neck,
        ];
        let pts: Vec<Vec3> = (0..=10).map(|i| bezier(p, i as f32 / 10.0)).collect();
        return tendril(&pts, 0.20, 0.045, (0.0, 1.0));
    }
    // A turtle in a vertical plane: up, then turning over on itself ever
    // tighter, the step shortening toward the tip.
    let yaw = Quat::from_rotation_y(pod as f32 * 2.1);
    let (mut at, mut heading) = (Vec2::ZERO, std::f32::consts::FRAC_PI_2 + 0.25);
    let mut pts = vec![neck];
    for i in 0..12 {
        let s = i as f32 / 12.0;
        heading -= 1.7 * s * s + 0.06;
        at += Vec2::new(heading.cos(), heading.sin()) * 0.5 * (1.0 - 0.6 * s);
        pts.push(neck + yaw * Vec3::new(at.x, at.y, 0.0));
    }
    pts.reverse();
    tendril(&pts, 0.012, 0.055, (0.45, 1.0))
}

/// **The glow round a pod**: three crossing soft discs, for blending in `Add`.
fn halo() -> Mesh {
    let mut kit = Kit::new();
    let core = lin(look::pod::GLOW, 1.0);
    let centre = Vec3::Y * 0.2;
    for (u, v) in [(Vec3::X, Vec3::Z), (Vec3::X, Vec3::Y), (Vec3::Z, Vec3::Y)] {
        let ring: [Vec3; 12] = std::array::from_fn(|k| {
            let t = std::f32::consts::TAU * k as f32 / 12.0;
            centre + (u * t.cos() + v * t.sin()) * 2.6
        });
        kit.halo(centre, &ring, core);
    }
    kit.build()
}

/// **The pool on the floor under a pod**, one metre in radius at rest, flat.
fn pool() -> Mesh {
    let mut kit = Kit::new();
    let ring: [Vec3; 16] = std::array::from_fn(|k| {
        let t = std::f32::consts::TAU * k as f32 / 16.0;
        Vec3::new(t.cos(), 0.0, t.sin())
    });
    kit.halo(Vec3::ZERO, &ring, lin(look::pod::GLOW, 1.0));
    kit.build()
}

/// One pod as drawn: which, how far under it the floor is (found from the
/// terrain now and then, since the map streams in), and the glow's two
/// materials.
#[derive(Component)]
struct Pod {
    k: usize,
    halo: Handle<StandardMaterial>,
}

/// The fringe of one.
#[derive(Component)]
struct Fringe;

/// The tendril of pod `k`: a fixed mesh in the pod's home frame.
#[derive(Component)]
struct Tendril(usize);

/// The pool of light under pod `k`, and the drop to the floor it lies on.
#[derive(Component)]
struct Pool {
    k: usize,
    drop: Option<f32>,
    glow: Handle<StandardMaterial>,
}

fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    let (solid, both) = (
        paints.add(Paint::white()),
        paints.add(Paint {
            two_sided: true,
            ..Paint::white()
        }),
    );
    let (body, fringe, halo, pool) = (
        meshes.add(body()),
        meshes.add(fringe()),
        meshes.add(halo()),
        meshes.add(pool()),
    );
    // The crystals' own: unlit, added to the picture, unfogged.
    let glow = |a: f32| StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, a),
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Add,
        fog_enabled: false,
        ..default()
    };
    for k in 0..PODS.len() {
        let home = place(k, sim::V3::ZERO);
        let halo_glow = standard.add(glow(look::pod::HALO));
        commands
            .spawn((
                Pod {
                    k,
                    halo: halo_glow.clone(),
                },
                Transform::from_translation(home),
                Visibility::Hidden,
                Name::new("a pod"),
                NotShadowCaster,
            ))
            .with_children(|p| {
                p.spawn((Mesh3d(body.clone()), MeshMaterial3d(solid.clone())));
                p.spawn((
                    Fringe,
                    Mesh3d(fringe.clone()),
                    MeshMaterial3d(both.clone()),
                    Transform::default(),
                ));
                p.spawn((Mesh3d(halo.clone()), MeshMaterial3d(halo_glow)));
            });
        commands.spawn((
            Tendril(k),
            Mesh3d(meshes.add(tendril_of(k, bough(home)))),
            MeshMaterial3d(solid.clone()),
            Transform::from_translation(home),
            Visibility::Hidden,
            NotShadowCaster,
        ));
        let pool_glow = standard.add(glow(look::pod::POOL));
        commands.spawn((
            Pool {
                k,
                drop: None,
                glow: pool_glow.clone(),
            },
            Mesh3d(pool.clone()),
            MeshMaterial3d(pool_glow),
            Transform::from_translation(home),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

fn place(k: usize, map_origin: sim::V3) -> Vec3 {
    let v = glide::at(k, map_origin);
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

/// Set a glow material's strength if it is not already.
fn strength(materials: &mut Assets<StandardMaterial>, h: &Handle<StandardMaterial>, a: f32) {
    let want = Color::srgba(1.0, 1.0, 1.0, a);
    // Looked at before taken mutably: a changed material is rebuilt.
    if materials.get(h).is_some_and(|m| m.base_color != want)
        && let Some(m) = materials.get_mut(h)
    {
        m.base_color = want;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pods: Query<(&Pod, &mut Transform, &mut Visibility, &Children)>,
    mut fringes: Query<
        &mut Transform,
        (With<Fringe>, Without<Pod>, Without<Pool>, Without<Tendril>),
    >,
    mut tendrils: Query<
        (&Tendril, &mut Transform, &mut Visibility),
        (Without<Pod>, Without<Pool>, Without<Fringe>),
    >,
    mut pools: Query<
        (&mut Pool, &mut Transform, &mut Visibility),
        (Without<Pod>, Without<Tendril>),
    >,
) {
    let w = &sim.cur;
    let there = w.valley.on && sim::underfall::is(w.arena) && !storey.bowl();
    let me = w.players[sim.local_player()].pos;
    let me = Vec3::new(
        me.x.to_f32_for_render(),
        me.y.to_f32_for_render(),
        me.z.to_f32_for_render(),
    );
    let ripe = |k: usize| there && w.pods[k] == 0;
    let near_of = |k: usize| place(k, w.map_origin()).distance(me);
    let anchor = Vec3::Y * NECK;
    for (pod, mut at, mut seen, kids) in &mut pods {
        let k = pod.k;
        seen.set_if_neq(if ripe(k) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !ripe(k) {
            continue;
        }
        let home = place(k, w.map_origin());
        let near = near_of(k);
        let size = look::pod::swell(near);
        let (rise, sway, flutter) = look::pod::drift(w.frame, k);
        let turn = Quat::from_rotation_z(sway) * Quat::from_rotation_x(sway * 0.6);
        // Turned and swollen about the neck, where the tendril holds it.
        at.translation = home + anchor + Vec3::Y * rise - turn * (anchor * size);
        at.rotation = turn;
        at.scale = Vec3::splat(size);
        for kid in kids.iter() {
            if let Ok(mut t) = fringes.get_mut(kid) {
                t.scale = Vec3::new(
                    1.0 + 0.12 * flutter,
                    1.0 - 0.18 * flutter,
                    1.0 + 0.12 * flutter,
                );
            }
        }
        strength(
            &mut materials,
            &pod.halo,
            look::pod::HALO * look::pod::brighten(near),
        );
    }
    for (tendril, mut at, mut seen) in &mut tendrils {
        seen.set_if_neq(if ripe(tendril.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        at.translation = place(tendril.0, w.map_origin());
    }
    let terrain = (w.frame % 90 == 0).then(|| w.terrain());
    for (mut pool, mut at, mut seen) in &mut pools {
        let k = pool.k;
        seen.set_if_neq(if ripe(k) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !ripe(k) {
            continue;
        }
        let at_v = glide::at(k, w.map_origin());
        // How far down the floor is: asked of the terrain every second and a
        // half, since the map streams in under a pod.
        if let Some(terrain) = &terrain {
            let floor = terrain.floor_below(at_v).to_f32_for_render();
            pool.drop = Some(at_v.y.to_f32_for_render() - floor);
        }
        let home = place(k, w.map_origin());
        let near = near_of(k);
        let drop = pool.drop.unwrap_or(0.0);
        at.translation = home - Vec3::Y * (drop - FLOOR_LIFT);
        at.scale = Vec3::splat(look::pod::POOL_RADIUS * look::pod::swell(near));
        strength(
            &mut materials,
            &pool.glow,
            look::pod::POOL * look::pod::brighten(near),
        );
    }
}

pub struct PodPlugin;

impl Plugin for PodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hang).add_systems(Update, show);
    }
}
