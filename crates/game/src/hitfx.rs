//! **A blow that lands, shown by the body it lands on** (`--hits body`, on
//! trial; the owner, 2026-12-24: "I can feel the impact of that image without
//! motion", of `docs/world/hits/3_spray.jpg`).
//!
//! For every blow that takes health off a creature, whoever threw it: the
//! struck body goes pale and rocks away from the blow, and where it was met
//! there is drawn, in ink and flat colour, one hard streak along the blow,
//! two rings round the struck part, a fan of shards flung on to the side the
//! blow went and a few lines of wind; all gone within half a second. A miss
//! shows none of it.
//!
//! It is laid in a plane facing the eye, as the picture it was chosen from is
//! drawn: from behind the striker a blow runs straight away and would be a
//! dot.
//!
//! **When** is `view::hits::Hits` (`Coach::hits`): each hit once through any
//! rollback. **Where** is `view::hits::place`. **How heavy** is the sound's
//! own weight of the move (`sound::cue::blow`). **What it looks like** is a
//! row of `look::hit`. Drawn only: nothing is read back, and the boxes it is
//! hit as do not move.
//!
//! A fixed pool made at the start; no frame allocates. With the switch off
//! nothing is made at all.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use view::bars::{BRED_AT, SLOTS};

/// Bursts at once; the oldest goes first.
const BURSTS: usize = 4;
/// How long the longest part of a burst lasts, frames: half a second.
const LIFE: f32 = 30.0;
/// **The recoil**: out in this many frames and back over the rest, about its
/// feet; the least turn, radians, and what a blow of a third of its health or
/// more adds.
const OUT: f32 = 2.0;
const ROCK: f32 = 14.0;
const ROCKS: [f32; 2] = [0.09, 0.2];

#[derive(Clone, Copy, Default)]
struct Burst {
    at: Vec3,
    /// The way the blow went, level.
    dir: Vec3,
    /// Half the struck body's size, metres.
    size: f32,
    weight: f32,
    born: u32,
    live: bool,
    /// Whose trail the line is drawn along, and the path copied from it: the
    /// last of them when it has stopped growing.
    keys: [u32; 3],
    path: [Vec3; view::trail::TRAIL],
    points: usize,
}

/// How long after a blow lands its line still follows the blade on, frames.
const FOLLOWS: f32 = 4.0;
/// Columns of the drawn line.
const COLUMNS: usize = 32;

/// The trails a blow's line may be drawn along: the thrown thing's, or the
/// striker's weapon's.
fn trails(by: Option<view::hits::By>) -> [u32; 3] {
    use crate::swing::{key, source};
    match by {
        Some(view::hits::By {
            effect: Some(slot),
            seat,
            ..
        }) => [
            key(source::EFFECT, usize::from(slot), 0),
            key(source::SPELL, usize::from(seat), 0),
            0,
        ],
        Some(by) => {
            let seat = usize::from(by.seat);
            [
                key(source::CHAMPION, seat, 0),
                key(source::SCYTHE, seat, 0),
                key(source::VOLUME, seat, 0),
            ]
        }
        None => [0; 3],
    }
}

/// What the struck bodies are to do, by bred kind: read where they are drawn
/// (`bredskin`).
#[derive(Resource)]
pub struct Stricken {
    /// 0 as it is, 1 paled, 2 paled hard.
    pub pale: [u8; sim::breed::world::ALL],
    /// A turn about its own foot, away from the blow.
    pub rock: [Quat; sim::breed::world::ALL],
}

impl Default for Stricken {
    fn default() -> Stricken {
        Stricken {
            pale: [0; sim::breed::world::ALL],
            rock: [Quat::IDENTITY; sim::breed::world::ALL],
        }
    }
}

#[derive(Resource)]
struct Pool {
    hoops: [Handle<Mesh>; 4],
    lines: [Handle<Mesh>; BURSTS],
    bursts: [Burst; BURSTS],
    next: usize,
    /// The frame of the last blow shown on each creature.
    shown: [u32; SLOTS],
    /// The way it went, how heavy, and its share of the struck one's health,
    /// for the body's own answer.
    blows: [(Vec3, f32, f32); SLOTS],
}

#[derive(Component, Clone, Copy)]
enum Part {
    Line(usize),
    Ring(usize),
    Halo(usize),
    Wind(usize, usize),
    Shard(usize, usize),
}

pub struct HitFxPlugin;

impl Plugin for HitFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stricken>()
            .add_systems(Startup, spawn)
            .add_systems(Update, watch.before(crate::bredskin::place))
            // After the camera has settled: it is drawn facing it.
            .add_systems(
                PostUpdate,
                draw.before(bevy::transform::TransformSystem::TransformPropagate),
            );
    }
}

/// A flat colour with hard edges, the same whatever light it is in; its mesh's
/// own vertex colours (the ink) multiply it.
fn flat(colour: [f32; 3], alpha: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgba(colour[0], colour[1], colour[2], alpha),
        unlit: true,
        fog_enabled: false,
        double_sided: true,
        cull_mode: None,
        alpha_mode: if alpha < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        ..default()
    }
}

/// Flat triangles in the `xy` plane, each with a shade of its own.
fn plane(tris: &[([Vec2; 3], f32)]) -> Mesh {
    let mut at = Vec::with_capacity(tris.len() * 3);
    let mut shade = Vec::with_capacity(tris.len() * 3);
    for (t, v) in tris {
        for q in t {
            at.push([q.x, q.y, 0.0]);
            shade.push([*v, *v, *v, 1.0]);
        }
    }
    let up = vec![[0.0f32, 0.0, 1.0]; at.len()];
    let ids = (0..at.len() as u32).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shade)
    .with_inserted_indices(Indices::U32(ids))
}

/// A long diamond a unit long along `x` and a unit wide, widest a third of the
/// way from its tail, with an ink edge `edge` of its half width, if any.
fn diamond(edge: f32) -> Mesh {
    let rim = [
        Vec2::new(-0.5, 0.0),
        Vec2::new(-0.15, -0.5),
        Vec2::new(0.5, 0.0),
        Vec2::new(-0.15, 0.5),
    ];
    let middle = Vec2::new(-0.08, 0.0);
    let inner = rim.map(|q| middle + (q - middle) * (1.0 - edge));
    let mut tris = Vec::new();
    for i in 0..4 {
        let j = (i + 1) % 4;
        tris.push(([middle, inner[i], inner[j]], 1.0));
        if edge > 0.0 {
            tris.push(([inner[i], rim[i], rim[j]], 0.04));
            tris.push(([inner[i], rim[j], inner[j]], 0.04));
        }
    }
    plane(&tris)
}

/// The line's strip: a hot ribbon and a white core over it,
/// each corner's place written every picture.
fn ribbon(white: [f32; 3], hot: [f32; 3]) -> Mesh {
    let mut at = Vec::with_capacity(COLUMNS * 4);
    let mut shade = Vec::with_capacity(COLUMNS * 4);
    for _ in 0..COLUMNS {
        for c in [hot, hot, white, white] {
            at.push([0.0f32; 3]);
            let c = Color::linear_rgb(c[0], c[1], c[2]).to_linear();
            shade.push([c.red, c.green, c.blue, 1.0]);
        }
    }
    let up = vec![[0.0f32, 1.0, 0.0]; at.len()];
    let mut ids = Vec::with_capacity((COLUMNS - 1) * 12);
    for i in 0..COLUMNS as u32 - 1 {
        let n = i * 4;
        for a in [n, n + 2] {
            ids.extend([a, a + 1, a + 5, a, a + 5, a + 4]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shade)
    .with_inserted_indices(Indices::U32(ids))
}

/// A ring of radius one, `wide` thick.
fn hoop(wide: f32) -> Mesh {
    const N: usize = 64;
    let mut tris = Vec::with_capacity(N * 2);
    for i in 0..N {
        let at =
            |k: usize, r: f32| Vec2::from_angle(k as f32 / N as f32 * std::f32::consts::TAU) * r;
        let (a, b) = (at(i, 1.0), at(i + 1, 1.0));
        let (c, d) = (at(i, 1.0 - wide), at(i + 1, 1.0 - wide));
        tris.push(([c, a, b], 1.0));
        tris.push(([c, b, d], 1.0));
    }
    plane(&tris)
}

fn spawn(
    mut commands: Commands,
    trial: Res<crate::hits::Trial>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !trial.0.body() {
        return;
    }
    // The one row there is yet: a second brings its own materials here.
    let row = look::hit::GENERAL;
    let inked = meshes.add(diamond(0.3));
    let line = meshes.add(diamond(0.0));
    // A ring thins as it opens: one mesh for each thickness.
    let hoops = [0.072, 0.05, 0.032, 0.02].map(|w| meshes.add(hoop(w)));
    let thick = hoops[0].clone();
    let thin = hoops[3].clone();
    let white = materials.add(flat([1.0; 3], 1.0));
    let lines: [Handle<Mesh>; BURSTS] =
        std::array::from_fn(|_| meshes.add(ribbon(row.streak, row.core)));
    let ring = materials.add(flat(row.ring, 1.0));
    let halo = materials.add(flat(row.halo, 0.3));
    let wind = materials.add(flat(row.wind_colour, 0.75));
    let shards = row.shards.map(|c| materials.add(flat(c, 1.0)));
    for (b, strip) in lines.iter().enumerate() {
        let parts = [
            (Part::Line(b), strip.clone(), white.clone()),
            (Part::Ring(b), thick.clone(), ring.clone()),
            (Part::Halo(b), thin.clone(), halo.clone()),
        ]
        .into_iter()
        .chain((0..look::hit::WIND).map(|k| (Part::Wind(b, k), line.clone(), wind.clone())))
        .chain(
            (0..look::hit::SHARDS)
                .map(|k| (Part::Shard(b, k), inked.clone(), shards[k % 3].clone())),
        );
        for (part, mesh, material) in parts {
            commands.spawn((
                part,
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
            ));
        }
    }
    commands.insert_resource(Pool {
        hoops,
        lines,
        bursts: [Burst::default(); BURSTS],
        next: 0,
        shown: [0; SLOTS],
        blows: [(Vec3::X, 0.0, 0.0); SLOTS],
    });
}

/// How heavy a blow is, 0 to 1: the sound's own weight of the move, and for
/// what nobody threw, its share of the hardest.
fn weight(w: &sim::World, blow: &view::hits::Blow) -> f32 {
    blow.by
        .and_then(|by| {
            let p = w.players.get(by.seat as usize)?;
            Some(sound::cue::blow(p.class, by.kind).0)
        })
        .unwrap_or(blow.share)
        .clamp(0.1, 1.0)
}

/// Start a burst for each blow not yet shown, and tell the struck bodies what
/// to do.
fn watch(
    sim: Res<crate::Sim>,
    coach: Res<crate::tutorial::Coach>,
    pool: Option<ResMut<Pool>>,
    mut stricken: ResMut<Stricken>,
) {
    let Some(mut pool) = pool else {
        return;
    };
    let w = &sim.cur;
    let now = w.frame;
    *stricken = Stricken::default();
    for slot in 0..SLOTS {
        let Some(blow) = coach.hits.struck(slot) else {
            continue;
        };
        let born = now.saturating_sub(blow.ago);
        // A new fight counts its frames from the start again.
        if pool.shown[slot] > now {
            pool.shown[slot] = 0;
        }
        if blow.ago < 4 && born > pool.shown[slot] {
            pool.shown[slot] = born;
            let heavy = weight(w, &blow);
            if let Some(place) = view::hits::place(w, slot, blow.by) {
                let dir = Vec3::from(place.dir);
                let next = pool.next;
                pool.bursts[next] = Burst {
                    at: Vec3::from(place.at),
                    dir,
                    size: place.size.clamp(0.5, 2.2),
                    weight: heavy,
                    born,
                    live: true,
                    keys: trails(blow.by),
                    path: [Vec3::ZERO; view::trail::TRAIL],
                    points: 0,
                };
                pool.next = (next + 1) % BURSTS;
                let full = slot
                    .checked_sub(BRED_AT)
                    .and_then(|i| w.bred.live.get(i))
                    .map_or(1, |l| sim::breed::world::health_of(l.kind as usize).max(1));
                pool.blows[slot] = (dir, heavy, blow.amount as f32 / full as f32);
            }
        }
        // The body's own answer, for a bred animal.
        let Some(kind) = slot
            .checked_sub(BRED_AT)
            .and_then(|i| w.bred.live.get(i))
            .map(|l| l.kind as usize)
            .filter(|&k| k < sim::breed::world::ALL)
        else {
            continue;
        };
        if pool.shown[slot] == 0 {
            continue;
        }
        let (dir, heavy, share) = pool.blows[slot];
        let ago = now.saturating_sub(pool.shown[slot]) as f32 + sim.clock.alpha();
        if ago < 3.0 + 3.0 * heavy {
            stricken.pale[kind] = if heavy >= 0.45 { 2 } else { 1 };
        }
        if ago < ROCK {
            // It starts on the frame of the hit: fast out, slow back.
            let gone = if ago < OUT {
                (ago + 1.0) / (OUT + 1.0)
            } else {
                let back = 1.0 - (ago - OUT) / (ROCK - OUT);
                back * back
            };
            let angle = (ROCKS[0] + ROCKS[1] * (share * 3.0).min(1.0)) * gone;
            let axis = Vec3::Y.cross(dir).normalize_or(Vec3::X);
            stricken.rock[kind] = Quat::from_axis_angle(axis, angle);
        }
    }
}

/// A number from 0 to 1 for shard `k` of a blow, the same every time.
fn hash(seed: u32, k: usize) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ (k as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

fn draw(
    sim: Res<crate::Sim>,
    pool: Option<ResMut<Pool>>,
    slots: Res<crate::swing::Slots>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shapes: Query<&mut Mesh3d, With<Part>>,
    camera: Query<&Transform, (With<crate::MainCamera>, Without<Part>)>,
    mut parts: Query<(Entity, &Part, &mut Transform, &mut Visibility)>,
) {
    let (Some(mut pool), Ok(eye)) = (pool, camera.single()) else {
        return;
    };
    let now = sim.cur.frame;
    let alpha = sim.clock.alpha();
    for b in &mut pool.bursts {
        b.live &= now >= b.born && (now - b.born) as f32 <= LIFE;
        if !b.live || (now - b.born) as f32 > FOLLOWS {
            continue;
        }
        // **The path the blade really took**, copied from its trail while it
        // goes on: the part of it that struck and followed through.
        let Some(path) = b.keys.iter().find_map(|&k| slots.path_of(k)) else {
            continue;
        };
        let mut points = 0;
        for s in path.samples().iter().filter(|s| s.glow > 0.05) {
            b.path[points] = Vec3::from(s.outer);
            points += 1;
        }
        b.points = points;
    }
    let row = &look::hit::GENERAL;
    for (entity, part, mut tf, mut seen) in &mut parts {
        let n = match *part {
            Part::Line(n)
            | Part::Ring(n)
            | Part::Halo(n)
            | Part::Wind(n, _)
            | Part::Shard(n, _) => n,
        };
        let b = pool.bursts[n];
        let age = now.saturating_sub(b.born) as f32 + alpha;
        let w = b.weight;
        let by = |pair: [f32; 2]| pair[0] + (pair[1] - pair[0]) * w;
        let count = (row.count[0] as f32 + (row.count[1] - row.count[0]) as f32 * w) as usize;
        let shown = b.live
            && match *part {
                Part::Line(_) => age < row.streak_frames,
                Part::Ring(_) | Part::Halo(_) => row.hoop.is_some() && age < row.ring_frames,
                Part::Wind(_, k) => k < row.wind && age < row.streak_frames,
                Part::Shard(_, k) => k < count && age < by(row.shard_frames),
            };
        let want = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
        if !shown {
            continue;
        }
        // **The picture's plane**: facing the eye, in front of the body it
        // struck. The blow goes to the side it leans on the screen.
        let to_eye = (eye.translation - b.at).normalize_or(Vec3::Y);
        let right = eye.up().as_vec3().cross(to_eye).normalize_or(Vec3::X);
        let up = to_eye.cross(right);
        let side = if right.dot(b.dir) < -0.05 { -1.0 } else { 1.0 };
        // A direction on the screen, `turn` radians up from the side the blow
        // went.
        let ray = |turn: f32| right * (side * turn.cos()) + up * turn.sin();
        // Everything is measured against the body, a light blow's smaller.
        let s = b.size * by(row.reach);
        let at = b.at + to_eye * (b.size * 0.7 + 0.2);
        // Laid along `x`, `long` by `wide`, `lift` layers nearer the eye.
        let mut lay = |x: Vec3, centre: Vec3, long: f32, wide: f32, lift: f32| {
            let y = to_eye.cross(x).normalize_or(up);
            tf.translation = centre + to_eye * (0.01 * lift);
            tf.rotation = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
            tf.scale = Vec3::new(long, wide, 1.0);
        };
        match *part {
            Part::Line(n) => {
                // It streaks on over three frames the way the blade went, and
                // then fades from its tail.
                let head = ((age + 2.0) / 3.0).min(1.0);
                let gone = ((age - 3.0) / (row.streak_frames - 3.0)).clamp(0.0, 1.0);
                // As long as the inner ring is wide.
                let long = 2.0 * s * row.hoop.map_or(1.0, |h| h[0]);
                // A blow with no drawn blade: a curved cut through where it
                // met, in the picture's plane.
                let x = ray(row.tilt);
                let y = to_eye.cross(x).normalize_or(up);
                let arc: [Vec3; 7] = std::array::from_fn(|k| {
                    let t = k as f32 / 6.0 - 0.5;
                    b.at + x * t * long - y * side * (0.25 - t * t) * s
                });
                let path: &[Vec3] = if b.points >= 3 {
                    &b.path[..b.points]
                } else {
                    &arc
                };
                let whole: f32 = path.windows(2).map(|v| v[0].distance(v[1])).sum();
                let point = |along: f32| {
                    let mut left = along.clamp(0.0, whole);
                    for v in path.windows(2) {
                        let d = v[0].distance(v[1]);
                        if left <= d {
                            return v[0].lerp(v[1], left / d.max(1e-4));
                        }
                        left -= d;
                    }
                    path[path.len() - 1]
                };
                // **The blade's own path, through where it met**: the stretch
                // of it nearest there, moved on to the meeting point. Where
                // the path is short, it runs on straight from its ends.
                let near = (0..=24)
                    .map(|k| k as f32 / 24.0 * whole)
                    .min_by(|a, c| {
                        point(*a)
                            .distance_squared(b.at)
                            .total_cmp(&point(*c).distance_squared(b.at))
                    })
                    .unwrap_or(0.0);
                let moved = at - point(near);
                let here = |share: f32| {
                    let along = near + (share - 0.5) * long;
                    let run = (point(whole) - point(whole - 0.2)).normalize_or(x);
                    let lead = (point(0.2) - point(0.0)).normalize_or(x);
                    let beyond = run * (along - whole).max(0.0) + lead * along.min(0.0);
                    point(along) + beyond + moved
                };
                let wide = s * row.thick;
                if let Some(mesh) = meshes.get_mut(&pool.lines[n])
                    && let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ps)) =
                        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
                {
                    for i in 0..COLUMNS {
                        let f = i as f32 / (COLUMNS - 1) as f32;
                        let share = gone + (head - gone).max(0.0) * f;
                        let p = here(share);
                        let along = here(share + 0.03) - here(share - 0.03);
                        let towards = (eye.translation - p).normalize_or(to_eye);
                        let across = along.cross(towards).normalize_or(up);
                        // Pointed at both ends.
                        let w = wide * (std::f32::consts::PI * (0.02 + 0.96 * f)).sin();
                        ps[i * 4] = (p + across * w * 0.5).to_array();
                        ps[i * 4 + 1] = (p - across * w * 0.5).to_array();
                        let core = p + towards * 0.03;
                        ps[i * 4 + 2] = (core + across * w * 0.27).to_array();
                        ps[i * 4 + 3] = (core - across * w * 0.27).to_array();
                    }
                }
            }
            Part::Ring(_) | Part::Halo(_) => {
                // **Never still** (the owner): the thick one opens fast from
                // half its size and thins as it goes; the faint one runs on
                // ahead of it.
                let t = age / row.ring_frames;
                let out = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
                let [r, over] = row.hoop.unwrap_or_default();
                let thick = matches!(part, Part::Ring(_));
                let (r, lift) = if thick {
                    (s * r * (0.5 + 0.75 * out), 1.0)
                } else {
                    (s * r * over * (0.55 + 0.95 * out), 0.0)
                };
                if thick && let Ok(mut mesh) = shapes.get_mut(entity) {
                    let step = &pool.hoops[((t * 4.0) as usize).min(3)];
                    if mesh.0 != *step {
                        mesh.0 = step.clone();
                    }
                }
                // Square to the blow, seen a little from the side: narrow
                // along its line.
                lay(ray(row.tilt), at, r * 0.78, r, lift);
            }
            Part::Wind(_, k) => {
                // Thin lines of wind among the shards, the way the blow went:
                // longer the harder it was, streaking out and fading from the
                // tail.
                let turn = [0.24, -0.04, -0.3, 0.45][k];
                let way = ray(turn * 0.7);
                let long = b.size.max(0.9) * (0.6 + 1.3 * w) * [1.0, 0.8, 0.65, 0.5][k];
                let from = b.size.max(0.9) * [0.8, 1.25, 0.95, 1.1][k];
                let head = ((age + 1.0) / 4.0).min(1.0);
                let tail = ((age - 2.0) / (row.streak_frames - 2.0)).clamp(0.0, 0.98);
                let start = from + long * tail;
                let shown = long * (head - tail).max(0.02);
                lay(
                    way,
                    at + ray(turn) * from + way * (start - from + shown * 0.5),
                    shown,
                    s * 0.03,
                    2.0,
                );
            }
            Part::Shard(_, k) => {
                let seed = b.born.wrapping_mul(31) ^ n as u32;
                let (u, v, q) = (hash(seed, k), hash(seed, k + 57), hash(seed, k + 131));
                // **A narrow fan thrown away from the blade**, to the side the
                // blow went: strung out from just off it to well past the
                // outer ring, smaller the further.
                let turn = (u - 0.5) * row.fan + row.drift;
                let far = (k as f32 + v) / row.count[1] as f32;
                let gone = 1.0 - (-(age + 1.0) / 6.0).exp();
                let out = b.size.max(0.9) * (0.25 + (0.3 + 1.7 * far) * (0.5 + 0.8 * gone));
                let fall = up * (-0.0016 * age * age * s);
                let long = s
                    * row.shard
                    * (1.3 - 0.95 * far)
                    * (0.7 + 0.6 * q)
                    * (1.0 - (age / by(row.shard_frames)).powi(3)).max(0.1);
                lay(
                    ray(turn + (q - 0.5) * 0.25),
                    at + ray(turn) * out + fall,
                    long,
                    long * row.slim,
                    5.0 + k as f32 * 0.05,
                );
            }
        }
    }
}
