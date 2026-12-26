//! **Something going into water, seen** (`sim::state::water_shots`): a crown
//! of thick ragged tongues round a jet, drops flung off it, and a ring of
//! broken foam that spreads on the surface; under the water, bubbles rising to
//! a pale boil; behind a swimmer that dodges, spray thrown back and to the
//! sides and two lines of foam.
//!
//! **When and where** are the sound's (`crate::sound::Soundscape::marks`),
//! which takes each frame once, and **how it looks as it ages** is
//! `view::splash`'s. A fixed pool made at startup, three parts a slot, meshes
//! shared by every slot and materials shared at steps of fading, so nothing is
//! made while it plays. With nothing in the water the parts are not read.
//!
//! **The light is in the vertex colours**: dark at the foot, light at the top,
//! each face by how far it looks toward [`SUN`]. A lit `StandardMaterial` gets
//! next to nothing under the Underfall (the world has its own paint shader),
//! and drew every face one grey. **They are sorted as if nearer
//! than they are** ([`OVER_WATER`]): the water is a blended plane a tile, and
//! without it a tile whose middle is nearer the eye is drawn over the splash.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use look::palette::{SPLASH_AMBIENT, SPLASH_FOOT};
use view::splash::{Kind, MARKS};

use crate::sound::Soundscape;

/// The size of a splash under a blow that landed, of a splash alone.
const UNDER_HIT: f32 = 0.3;
/// Steps of fading a part goes through.
const STEPS: usize = 6;
/// The ring's height over the surface, so the two do not fight.
const LIFT: f32 = 0.04;
/// How far nearer the parts are sorted than they are, metres: past the middle
/// of the water tile they lie on (16 m a side). They still depth-test.
const OVER_WATER: f32 = 40.0;
/// The parts of a slot: what is thrown, what goes with it, and the ring.
const ROLES: usize = 3;
/// Where the baked light comes from: high, and off to one side.
const SUN: Vec3 = Vec3::new(0.62, 0.72, 0.31);

#[derive(Component, Clone, Copy)]
pub struct Part {
    slot: usize,
    role: usize,
}

/// The meshes by kind and role, the materials faintest first, and the arena
/// whose water they are.
#[derive(Resource, Default)]
struct Looks {
    shapes: [[Handle<Mesh>; ROLES]; 3],
    spray: Vec<Handle<StandardMaterial>>,
    ring: Vec<Handle<StandardMaterial>>,
    of: Option<sim::arena::ArenaId>,
}

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (staged, draw).chain());
    }
}

/// `SHOT_SPLASHES=n,x,z[,age[,kind]]`: hold `n` splashes of one age on the
/// water in a grid from that point of the map, for a picture or a frame time
/// with that many at once. A screenshot hook only, as `SHOT_AT` is.
fn staged(sim: Res<crate::Sim>, mut scape: ResMut<Soundscape>) {
    let Some(spec) = crate::platform::env("SHOT_SPLASHES") else {
        return;
    };
    let v: Vec<f32> = spec
        .split(',')
        .filter_map(|v| v.trim().parse().ok())
        .collect();
    let [n, x, z, rest @ ..] = v.as_slice() else {
        return;
    };
    let age = rest.first().map_or(8, |a| *a as u32);
    let kind = match rest.get(1).map(|k| *k as u32) {
        Some(1) => Kind::Spent,
        Some(2) => Kind::Dive,
        _ => Kind::Shot,
    };
    let o = sim.cur.map_origin();
    let ground = sim.cur.terrain();
    scape.marks.clear();
    for i in 0..(*n as usize).min(MARKS) {
        let (mx, mz) = (x + (i / 4) as f32 * 3.0, z + (i % 4) as f32 * 3.0);
        let at = |v: f32, o: sim::Fx| sim::Fx::from_int(v as i32).sub(o);
        let Some(surface) =
            ground.water_surface_at(sim::atlas::lower_land(at(mx, o.x), at(mz, o.z)))
        else {
            continue;
        };
        let surface = surface.to_f32_for_render() + o.y.to_f32_for_render();
        let deep = if kind == Kind::Spent { 0.8 } else { 0.0 };
        scape.marks.add(view::splash::Mark {
            kind,
            born: sim.cur.frame.saturating_sub(age),
            at: [mx, surface - deep, mz],
            surface,
            travel: [5.0, 0.0],
        });
    }
}

/// A repeatable scatter, 0..1.
fn odd(i: usize, salt: f32) -> f32 {
    ((i as f32 * 0.618_034 + salt) * 7.31).sin().abs().fract()
}

/// Triangles with a shade at each corner, each face flat.
#[derive(Default)]
struct Faces {
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
}

impl Faces {
    /// One face, turned to look away from `inside`. `k` shades the whole of it.
    fn face(&mut self, mut p: [(Vec3, f32); 3], inside: Vec3, k: f32) {
        let mut n = (p[1].0 - p[0].0).cross(p[2].0 - p[0].0);
        if n.dot((p[0].0 + p[1].0 + p[2].0) / 3.0 - inside) < 0.0 {
            p.swap(1, 2);
            n = -n;
        }
        let n = n.try_normalize().unwrap_or(Vec3::Y);
        let k = 1.0 - (1.0 - k) * 0.5;
        let lit = n.dot(SUN.normalize()).max(0.0);
        let k = k * (SPLASH_AMBIENT + (1.0 - SPLASH_AMBIENT) * lit);
        let n = n.to_array();
        for (v, shade) in p {
            // 0 at a tongue's foot, the water's blue; 1 at its tip.
            let up = ((shade - 0.38) / 0.62).clamp(0.0, 1.0);
            let c = SPLASH_FOOT.map(|f| ((f + (1.0 - f) * up) * k).clamp(0.0, 1.0));
            self.at.push(v.to_array());
            self.normal.push(n);
            self.colour.push([c[0], c[1], c[2], 1.0]);
        }
    }

    /// A thick tongue of spray: three feet, a narrower waist and a point,
    /// dark at the foot and light at the top.
    fn tongue(&mut self, foot: [Vec3; 3], waist: Vec3, tip: Vec3, seed: usize) {
        let middle = (foot[0] + foot[1] + foot[2]) / 3.0;
        let waists = foot.map(|f| waist + (f - middle) * 0.62);
        let inside = waist * 0.8 + middle * 0.2;
        for i in 0..3 {
            let j = (i + 1) % 3;
            let k = 0.82 + 0.18 * odd(seed * 3 + i, 0.35);
            let (a, b) = ((foot[i], 0.38), (foot[j], 0.38));
            let (c, d) = ((waists[j], 0.8), (waists[i], 0.8));
            self.face([a, b, c], inside, k);
            self.face([a, c, d], inside, k);
            self.face([d, c, (tip, 1.0)], inside, k);
        }
    }

    /// A low clump of foam lying on the water: an uneven five-sided dome.
    fn clump(&mut self, at: Vec3, x: f32, z: f32, turn: f32, high: f32, seed: usize) {
        let along = Vec2::from_angle(turn);
        let corner = |i: usize| {
            let a = i as f32 / 5.0 * std::f32::consts::TAU + odd(seed, 0.15);
            let r = 0.7 + 0.6 * odd(seed * 5 + i, 0.65);
            let p = Vec2::new(a.cos() * x, a.sin() * z) * r;
            let p = along.rotate(p);
            at + Vec3::new(p.x, 0.0, p.y)
        };
        let top = at + Vec3::Y * high;
        for i in 0..5 {
            let k = 0.8 + 0.2 * odd(seed * 7 + i, 0.45);
            self.face(
                [(corner(i), 0.6), (corner((i + 1) % 5), 0.6), (top, 1.0)],
                at - Vec3::Y * high,
                k,
            );
        }
    }

    /// A small eight-sided drop, taller than wide.
    fn drop(&mut self, at: Vec3, r: f32, tall: f32) {
        let v = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|d| at + d * r);
        let (up, down) = (at + Vec3::Y * tall, at - Vec3::Y * r);
        for i in 0..4 {
            let (a, b) = ((v[i], 0.7), (v[(i + 1) % 4], 0.7));
            self.face([a, b, (up, 1.0)], at, 1.0);
            self.face([b, a, (down, 0.45)], at, 1.0);
        }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
    }
}

/// A point `r` out at angle `a` round from +z, `y` up.
fn round(a: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(a.sin() * r, y, a.cos() * r)
}

/// One tongue standing on the ring of radius one at `a`, `half` radians wide,
/// reaching `high` and leaning out to `reach`.
fn leaning(out: &mut Faces, a: f32, half: f32, high: f32, reach: f32, seed: usize) {
    let foot = [
        round(a - half, 0.7, 0.0),
        round(a + half, 0.7, 0.0),
        round(a, 1.08, 0.0),
    ];
    let skew = (odd(seed, 0.85) - 0.5) * half;
    out.tongue(
        foot,
        round(a + skew * 0.5, 0.98, high * 0.6),
        round(a + skew, reach, high),
        seed,
    );
}

/// Ragged tongues of uneven height and spacing round a ring of radius one,
/// and a broken jet up the middle to height one.
fn crown() -> Mesh {
    const TONGUES: usize = 11;
    let mut out = Faces::default();
    let step = std::f32::consts::TAU / TONGUES as f32;
    for i in 0..TONGUES {
        let a = (i as f32 + 0.7 * odd(i, 0.1) - 0.35) * step;
        let half = step * (0.34 + 0.3 * odd(i, 0.4));
        let high = 0.16 + 0.46 * odd(i, 0.7) * odd(i, 0.7).sqrt() + 0.08 * (i % 2) as f32;
        leaning(&mut out, a, half, high, 1.12 + 0.3 * odd(i, 0.25), i);
    }
    for (i, (from, high, wide)) in [(0.0, 1.0, 0.27), (2.3, 0.68, 0.22), (4.4, 0.5, 0.2)]
        .into_iter()
        .enumerate()
    {
        let base = round(from, if i == 0 { 0.0 } else { 0.22 }, 0.0);
        let foot = [0.0, 2.1, 4.2].map(|a| base + round(a + from, wide, 0.0));
        out.tongue(
            foot,
            base + round(from, 0.06, high * 0.58),
            base + round(from, 0.16, high),
            20 + i,
        );
    }
    out.mesh()
}

/// Where a swimmer's dodge began: a small burst of short drops, none thrown
/// the way it went (+z). Radius and height one.
fn burst() -> Mesh {
    let mut out = Faces::default();
    for i in 0..18 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        // 70 to 180 degrees round from the way it went.
        let a = side * (1.22 + 1.9 * odd(i, 0.3));
        let at = round(a, 0.25 + 0.75 * odd(i, 0.6), 0.15 + 0.85 * odd(i, 0.9));
        let wide = 0.035 + 0.035 * odd(i, 0.1);
        out.drop(at, wide, wide * 3.5);
    }
    out.mesh()
}

/// Drops on a ring of radius one about height one.
fn drops() -> Mesh {
    let mut out = Faces::default();
    for i in 0..16 {
        let r = 0.55 + 0.5 * odd(i, 0.2);
        let at = round(i as f32 * 2.4, r, 0.4 + 0.6 * odd(i, 0.9));
        let wide = 0.03 + 0.035 * odd(i, 0.5) * odd(i, 0.5);
        out.drop(at, wide, wide * 3.0);
    }
    out.mesh()
}

/// Bubbles in a ball of radius one.
fn bubbles() -> Mesh {
    let mut out = Faces::default();
    for i in 0..16 {
        let r = odd(i, 0.3).sqrt();
        let at = round(i as f32 * 2.4, r, odd(i, 0.8) * 2.0 - 1.0);
        let wide = 0.1 + 0.14 * odd(i, 0.6);
        out.drop(at, wide, wide * 1.2);
    }
    out.mesh()
}

/// The boil: domes of foam crowded in the middle of a disc of radius one and
/// scattered to its edge. Height one.
fn boil() -> Mesh {
    let mut out = Faces::default();
    out.clump(Vec3::ZERO, 0.34, 0.3, 0.4, 1.0, 1);
    for i in 0..15 {
        let r = 0.3 + 0.7 * (i as f32 / 15.0);
        let at = round(i as f32 * 2.4, r, 0.0);
        let wide = (0.27 - 0.18 * r) * (0.6 + 0.8 * odd(i, 0.4));
        out.clump(at, wide, wide * 0.8, i as f32, 0.9 - 0.6 * r, i + 2);
    }
    out.mesh()
}

/// A ring of radius one of broken foam: clumps of uneven size, some strung
/// together and some gaps. Height one.
fn ring() -> Mesh {
    const PIECES: usize = 46;
    let mut out = Faces::default();
    let step = std::f32::consts::TAU / PIECES as f32;
    for i in 0..PIECES {
        if i % 9 == 4 || i % 13 == 7 || odd(i, 0.05) < 0.12 {
            continue;
        }
        let a = (i as f32 + 0.5 * odd(i, 0.75)) * step;
        let r = 0.9 + 0.16 * odd(i, 0.55);
        let size = odd(i, 0.25);
        let (long, wide) = (0.04 + 0.07 * size, 0.02 + 0.055 * size * size);
        // Long along the ring.
        out.clump(round(a, r, 0.0), long, wide, -a, 0.5 + 0.5 * size, i);
    }
    out.mesh()
}

/// A wake, from the start at the origin along +z to length one: two lines of
/// foam that stay apart, wider where the foam is older, with nothing between
/// them and nothing across the front. A unit to each side at the start.
fn wake() -> Mesh {
    let mut out = Faces::default();
    for i in 0..12 {
        let k = i as f32 / 11.0;
        for (n, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let seed = i * 2 + n;
            let off = 0.55 + 0.45 * (1.0 - k) + 0.06 * (odd(seed, 0.35) - 0.5);
            let at = Vec3::new(side * off, 0.0, k);
            let wide = 0.05 + 0.06 * (1.0 - k) * (0.5 + odd(seed, 0.15));
            out.clump(at, wide, 0.045, 0.0, 0.6 + 0.4 * odd(seed, 0.9), seed);
        }
    }
    out.mesh()
}

/// Where a kind sits in [`Looks::shapes`].
fn of_kind(kind: Kind) -> usize {
    match kind {
        Kind::Shot | Kind::Hand => 0,
        Kind::Spent => 1,
        Kind::Dive => 2,
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut looks: ResMut<Looks>,
) {
    let mut set = |top: f32| -> Vec<Handle<StandardMaterial>> {
        (1..=STEPS)
            .map(|k| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(1.0, 1.0, 1.0, top * k as f32 / STEPS as f32),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    double_sided: true,
                    cull_mode: None,
                    depth_bias: OVER_WATER,
                    ..default()
                })
            })
            .collect()
    };
    looks.spray = set(0.95);
    looks.ring = set(0.9);
    let ring = meshes.add(ring());
    looks.shapes = [
        [meshes.add(crown()), meshes.add(drops()), ring.clone()],
        [meshes.add(bubbles()), meshes.add(boil()), ring.clone()],
        [meshes.add(burst()), meshes.add(wake()), ring],
    ];
    for slot in 0..MARKS {
        for role in 0..ROLES {
            commands.spawn((
                Mesh3d(looks.shapes[0][role].clone()),
                MeshMaterial3d(looks.spray[STEPS - 1].clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
                Part { slot, role },
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are what it reads
fn draw(
    sim: Res<crate::Sim>,
    scape: Res<Soundscape>,
    hits: Option<Res<crate::hitfx::Pool>>,
    mut looks: ResMut<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<&Transform, (With<crate::MainCamera>, Without<Part>)>,
    mut parts: Query<(
        &Part,
        &mut Mesh3d,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    // Whether any part was left shown by the last frame.
    mut shown: Local<bool>,
) {
    let now = sim.cur.frame as f32 + sim.clock.alpha();
    let live: [_; MARKS] = std::array::from_fn(|i| scape.marks.showing(i, now));
    let any = sim.cur.valley.on && live.iter().any(Option::is_some);
    if !any && !*shown {
        return;
    }
    *shown = any;
    // The water's own colour, taken when the place changes.
    if any && looks.of != Some(sim.cur.arena) {
        looks.of = Some(sim.cur.arena);
        let palette = look::palette::of(sim.cur.arena);
        let sets = [
            (&looks.spray, palette.splash_spray()),
            (&looks.ring, palette.splash_ring()),
        ];
        for (set, c) in sets {
            for handle in set {
                if let Some(m) = materials.get_mut(handle) {
                    let a = m.base_color.alpha();
                    m.base_color = Color::srgba(c[0], c[1], c[2], a);
                }
            }
        }
    }
    let o = sim.cur.map_origin();
    let origin = Vec3::new(
        o.x.to_f32_for_render(),
        o.y.to_f32_for_render(),
        o.z.to_f32_for_render(),
    );
    let eye = camera.single().map_or(Vec3::ZERO, |t| t.translation);
    for (part, mut mesh, mut tf, mut seen, mut material) in parts.iter_mut() {
        let placed = live[part.slot].filter(|_| any).and_then(|(mark, age)| {
            // The point in the place the world is in: the marks are in map
            // coordinates.
            let point = Vec3::from(mark.at) - origin;
            // **A blow that landed on a body** (`hitfx`) has its own picture:
            // its splash is small under it and gone with its shards. Water
            // struck alone splashes as ever.
            let under = hits
                .as_deref()
                .filter(|_| mark.kind == Kind::Shot)
                .and_then(|h| h.over_water(point, mark.born));
            let (age, small) = match under {
                Some(life) if age >= life => return None,
                Some(life) => (age * mark.kind.life() as f32 / life, UNDER_HIT),
                None => (age, 1.0),
            };
            let mut shape = view::splash::shape(mark.kind, age);
            if scape.marks.echo(part.slot) {
                // The splash has said it: a faint ring and no more.
                if part.role != 2 {
                    return None;
                }
                shape.ring_cover = shape.ring_cover.min(1.0 / STEPS as f32);
            }
            let top = Vec3::new(point.x, mark.surface - origin.y + LIFT, point.z);
            let big = view::splash::grown(mark.kind, eye.distance(top)) * small;
            let along = Vec3::new(mark.travel[0], 0.0, mark.travel[1]).normalize_or_zero();
            let turn = Quat::from_rotation_y(match mark.kind {
                Kind::Dive => along.x.atan2(along.z),
                _ => mark.born as f32 * 2.4,
            });
            let at = |pos: Vec3, scale: Vec3| {
                Transform::from_translation(pos)
                    .with_rotation(turn)
                    .with_scale(scale)
            };
            // A flat part: `r` across and `high` thick.
            let flat = |r: f32, high: f32| at(top, Vec3::new(r * big, high * big, r * big));
            let (spray, foam) = (shape.spray_cover, shape.ring_cover);
            let (tf, cover, set) = match (part.role, mark.kind) {
                (0, Kind::Shot | Kind::Dive | Kind::Hand) if shape.crown_height > 0.0 => {
                    let (r, h) = (shape.crown_radius * big, shape.crown_height * big);
                    (at(top, Vec3::new(r, h, r)), spray, &looks.spray)
                }
                // Up from where the shot stopped to the surface.
                (0, Kind::Spent) => {
                    let up = (age / 22.0).min(1.0);
                    let pos = point.lerp(top - Vec3::Y * 0.1, up);
                    let wide = (0.45 + 0.35 * up) * big;
                    let tall = 0.3 * (1.0 - 0.6 * up) * big;
                    let faint = spray * 0.5;
                    (at(pos, Vec3::new(wide, tall, wide)), faint, &looks.spray)
                }
                (1, Kind::Shot | Kind::Hand) if shape.drops_height > 0.0 => {
                    let (r, h) = (shape.drops_radius * big, shape.drops_height * big);
                    (at(top, Vec3::new(r, h, r)), spray, &looks.spray)
                }
                (1, Kind::Spent) if shape.boil_radius > 0.0 => {
                    (flat(shape.boil_radius, 0.12), foam, &looks.spray)
                }
                (1, Kind::Dive) => {
                    // Short of the swimmer, so it trails and never closes on it.
                    let long = view::splash::wake_length(&mark, age) * 0.85;
                    if long <= 0.05 {
                        return None;
                    }
                    let spread = 0.55 + age / 40.0;
                    (at(top, Vec3::new(spread, 0.08, long)), foam, &looks.ring)
                }
                (2, _) if shape.ring_radius > 0.0 => {
                    (flat(shape.ring_radius, 0.07), foam, &looks.ring)
                }
                _ => return None,
            };
            let step = (cover * STEPS as f32).round() as usize;
            (step > 0).then(|| {
                let shape = &looks.shapes[of_kind(mark.kind)][part.role];
                (tf, shape.clone(), set[step.min(STEPS) - 1].clone())
            })
        });
        let Some((want, shape, handle)) = placed else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        *tf = want;
        if mesh.0 != shape {
            mesh.0 = shape;
        }
        if material.0 != handle {
            material.0 = handle;
        }
        seen.set_if_neq(Visibility::Inherited);
    }
}
