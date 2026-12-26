//! **The Vise**, drawn: the Elementalist's ability.
//!
//! A crack opens ahead of a ridge of broken stone that thrusts up out of the
//! floor, each block out of the last, and runs to the place she pointed at.
//! There two rows of her stone rear up either side and close like fingers,
//! stop dead, and stand until they let go: they crack, the tips fall and the
//! rest slumps back into the ground.
//!
//! **Where it is and when is the simulation's** (`sim::vise`): the front of
//! the ridge, the frame the fingers close, how tall they came up, when they
//! let go. Everything here is a function of the effect's age, and the floor
//! under each piece.
//!
//! Her stone as the game draws it (`EffectLook::stone`), in six-sided
//! columns: solid, never see-through, and nothing fades -- it goes back into
//! the ground.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::PrimitiveTopology;
use bevy::render::render_asset::RenderAssetUsages;
use sim::arena::Terrain;
use sim::effects::{Effect, EffectKind};
use sim::{Fx, V3};

use crate::{EffectLook, Sim, fx3};

pub struct VisePlugin;

impl Plugin for VisePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn)
            .add_systems(Update, pose);
    }
}

/// How many can stand in the picture at once.
const SHOWN: usize = 4;
/// Blocks in a ridge.
const BLOCKS: usize = 80;
/// Fingers a side.
const FINGERS: usize = 6;
/// Lengths of crack: ahead of the ridge, and round the closing.
const CRACKS: usize = 40;
/// Puffs of low dust.
const PUFFS: usize = 18;
/// Chips of the ground stood up round the closing.
const SHARDS: usize = 16;

#[derive(Component, Clone, Copy)]
enum Piece {
    Block(usize),
    /// Side (0 or 1), which finger along it, and which length of the finger.
    Finger(usize, usize, usize),
    Crack(usize),
    Puff(usize),
    Shard(usize),
}

#[derive(Component)]
struct Of(usize);

/// **One column**: six-sided, standing on the origin, a metre high and a metre
/// across, narrowing a little, its head broken off at a slant. Flat faces.
fn column(seed: u32, top: f32) -> Mesh {
    let r = |k: u32| crate::shapes::hash01(seed, k, 7);
    let corner = |k: usize| {
        let a = std::f32::consts::TAU * k as f32 / 6.0 + (r(k as u32) - 0.5) * 0.35;
        let out = 0.5 * (0.86 + 0.14 * r(10 + k as u32));
        Vec2::new(a.cos() * out, a.sin() * out)
    };
    let foot: Vec<Vec3> = (0..6)
        .map(|k| {
            let c = corner(k);
            Vec3::new(c.x, 0.0, c.y)
        })
        .collect();
    let head: Vec<Vec3> = (0..6)
        .map(|k| {
            let c = corner(k) * top;
            Vec3::new(c.x, 0.84 + 0.14 * r(20 + k as u32), c.y)
        })
        .collect();
    let peak = Vec3::new((r(30) - 0.5) * 0.3, 1.0, (r(31) - 0.5) * 0.3);
    let mut at: Vec<[f32; 3]> = Vec::new();
    let mut normal: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut face = |a: Vec3, b: Vec3, c: Vec3| {
        let mut n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let mid = (a + b + c) / 3.0 - Vec3::new(0.0, 0.45, 0.0);
        let tri = if n.dot(mid) < 0.0 {
            n = -n;
            [a, c, b]
        } else {
            [a, b, c]
        };
        for p in tri {
            at.push(p.to_array());
            normal.push(n.to_array());
            uv.push([(p.x + p.z) * 0.9 + r(40), -p.y * 1.4]);
        }
    };
    for k in 0..6 {
        let j = (k + 1) % 6;
        face(foot[k], foot[j], head[k]);
        face(foot[j], head[j], head[k]);
        face(head[k], head[j], peak);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    look: Res<EffectLook>,
) {
    let blocks: [Handle<Mesh>; 4] = std::array::from_fn(|k| meshes.add(column(k as u32 + 1, 0.72)));
    let shafts: [Handle<Mesh>; 4] =
        std::array::from_fn(|k| meshes.add(column(k as u32 + 11, 0.86)));
    let tips: [Handle<Mesh>; 3] = std::array::from_fn(|k| meshes.add(column(k as u32 + 21, 0.42)));
    let flat = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let ball = meshes.add(Sphere::new(0.5));
    // The dark inside a crack in the floor.
    let dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.07, 0.06),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    });
    // Dust: thin, low and pale.
    let dust = materials.add(StandardMaterial {
        base_color: Color::srgba(0.74, 0.69, 0.60, 0.22),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for slot in 0..SHOWN {
        let mut put = |piece: Piece, mesh: &Handle<Mesh>, skin: &Handle<StandardMaterial>| {
            let mut e = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(skin.clone()),
                Transform::default(),
                Visibility::Hidden,
                piece,
                Of(slot),
            ));
            if matches!(piece, Piece::Puff(_) | Piece::Crack(_)) {
                e.insert((NotShadowCaster, NotShadowReceiver));
            }
        };
        for k in 0..BLOCKS {
            put(Piece::Block(k), &blocks[k % 4], &look.stone);
        }
        for side in 0..2 {
            for i in 0..FINGERS {
                put(
                    Piece::Finger(side, i, 0),
                    &shafts[(side + i) % 4],
                    &look.stone,
                );
                put(
                    Piece::Finger(side, i, 1),
                    &tips[(side + i) % 3],
                    &look.stone,
                );
            }
        }
        for k in 0..CRACKS {
            put(Piece::Crack(k), &flat, &dark);
        }
        for k in 0..PUFFS {
            put(Piece::Puff(k), &ball, &dust);
        }
        for k in 0..SHARDS {
            put(Piece::Shard(k), &blocks[(k + 1) % 4], &look.stone);
        }
    }
}

/// A fixed scatter for piece `k`: nought to one.
fn scatter(k: usize, salt: u32) -> f32 {
    crate::shapes::hash01(k as u32, salt, 3)
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a picture of one Vise is worked from.
struct Shape {
    from: Vec3,
    to: Vec3,
    along: Vec3,
    side: Vec3,
    long: f32,
    age: f32,
    run: f32,
    slam: f32,
    release: f32,
    crumble: f32,
    /// The mean speed share the ridge starts at (`tuning::vise_starts_at`).
    even: f32,
    radius: f32,
    tall: f32,
    big: bool,
}

impl Shape {
    fn of(e: &Effect) -> Shape {
        let along = fx3(e.dir);
        let along = Vec3::new(along.x, 0.0, along.z).normalize_or(Vec3::Z);
        Shape {
            from: fx3(e.pos),
            to: fx3(e.home),
            along,
            side: along.cross(Vec3::Y),
            long: e.reach.to_f32_for_render(),
            age: f32::from(e.age),
            run: f32::from(e.vise_run().max(1)),
            slam: f32::from(e.vise_slam()),
            release: f32::from(e.vise_release()),
            crumble: f32::from(sim::tuning::vise_crumble().max(1)),
            even: sim::tuning::vise_starts_at().to_f32_for_render(),
            radius: e.source().radius.to_f32_for_render(),
            tall: e.vise_tall().to_f32_for_render(),
            big: e.vise_size() == sim::vise::BIG,
        }
    }

    /// How far along the ridge's front is at `age`: `Effect::vise_front`, in
    /// the picture's numbers.
    fn front(&self, age: f32) -> f32 {
        let u = (age / self.run).clamp(0.0, 1.0);
        self.long * u * (self.even + (1.0 - self.even) * u)
    }

    /// The age at which the front passes `dist`.
    fn passes(&self, dist: f32) -> f32 {
        let part = (dist / self.long.max(0.1)).clamp(0.0, 1.0);
        let (e, c) = (self.even, 1.0 - self.even);
        let u = if c < 1e-3 {
            part
        } else {
            (-e + (e * e + 4.0 * c * part).sqrt()) / (2.0 * c)
        };
        u * self.run
    }

    /// The floor under a point near the line.
    fn floor(&self, at: Vec3, ground: &Terrain) -> f32 {
        let above = self.from.y.max(self.to.y) + 3.0;
        ground
            .floor_below(V3::new(fx(at.x), fx(above), fx(at.z)))
            .to_f32_for_render()
    }

    fn on_ground(&self, at: Vec3, ground: &Terrain) -> Vec3 {
        Vec3::new(at.x, self.floor(at, ground), at.z)
    }
}

/// A column from `base`, `long` up `way`, `thick` across.
fn stand(base: Vec3, way: Vec3, long: f32, thick: Vec2, twist: f32) -> Transform {
    Transform {
        translation: base,
        rotation: Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y))
            * Quat::from_rotation_y(twist),
        scale: Vec3::new(thick.x, long.max(0.001), thick.y),
    }
}

/// Block `k` of the ridge: two to a pace, a big one and a smaller beside it.
fn block(s: &Shape, k: usize, ground: &Terrain) -> Option<Transform> {
    let pace = 0.62;
    let pair = k % 2;
    let d = 0.7 + (k / 2) as f32 * pace + pair as f32 * 0.28;
    // As far as the fingers' own ground.
    if d > s.long - s.radius * 0.55 {
        return None;
    }
    let born = s.passes(d) - 0.5;
    let local = s.age - born;
    if local <= 0.0 {
        return None;
    }
    // Up in four frames, a beat standing, and back down behind the front.
    let up = 1.0 - (1.0 - (local / 4.0).min(1.0)).powi(3);
    let sunk = smooth((local - 17.0) / 26.0);
    if sunk >= 1.0 {
        return None;
    }
    let u = (d / 24.0).min(1.0);
    let jitter = 0.72 + 0.5 * scatter(k, 1);
    let high = (0.5 + 2.0 * u) * jitter * if pair == 1 { 0.6 } else { 1.0 };
    let thick = (0.4 + 0.85 * u) * (0.8 + 0.4 * scatter(k, 2));
    let off = (scatter(k, 3) - 0.5) * (0.5 + 0.6 * u)
        + if pair == 1 {
            (if k % 4 == 1 { 0.5 } else { -0.5 }) * (0.5 + u)
        } else {
            0.0
        };
    let at = s.on_ground(s.from + s.along * d + s.side * off, ground);
    let lean = s.along * (0.25 + 0.4 * scatter(k, 4)) + s.side * (scatter(k, 5) - 0.5) * 0.9;
    let way = (Vec3::Y + lean).normalize();
    let long = high + 0.5;
    let base = at - way * 0.45 - Vec3::Y * ((1.0 - up) * high + sunk * (high + 0.3));
    Some(stand(
        base,
        way,
        long,
        Vec2::new(thick, thick * (0.75 + 0.4 * scatter(k, 6))),
        scatter(k, 7) * 6.0,
    ))
}

/// **One finger**: a shaft out of the ground and a tip bent in from its head,
/// so that closing it curls like one. Side 0 and 1, `i` from her side of the
/// place to the far one.
fn finger(s: &Shape, which: usize, i: usize, part: usize, ground: &Terrain) -> Option<Transform> {
    let k = which * FINGERS + i;
    let out = if which == 0 { 1.0 } else { -1.0 };
    // Along the line, the two rows off by half a finger so that they mesh.
    let span = s.radius * 0.82;
    let place = (i as f32 + 0.25 + 0.5 * which as f32) / FINGERS as f32;
    let z = (place * 2.0 - 1.0) * span;
    // Up out of the ground as the ridge gets there, one after another from
    // her side.
    let starts = s.run + i as f32 * 0.7 + which as f32 * 0.4;
    let local = s.age - starts;
    if local <= 0.0 {
        return None;
    }
    let up = 1.0 - (1.0 - (local / 7.0).min(1.0)).powi(2);
    // Closing: slow, then all at once, arriving one after another with the
    // last on the frame of the blow.
    let arrives = s.slam - (FINGERS - 1 - i) as f32 * 0.8;
    let from = starts + 4.0;
    let shut = ((s.age - from) / (arrives - from).max(1.0)).clamp(0.0, 1.0);
    let shut = shut * shut * shut;
    // Lower on her side, so that what is held can be seen from there.
    let near = 0.66 + 0.34 * smooth(place * 1.5);
    let tall = s.tall * near * (0.84 + 0.22 * scatter(k, 11));
    // Rooted this far out; a person's closer than the quarry's.
    let wide = if s.big {
        3.5
    } else {
        (s.tall * 0.95).clamp(1.5, 2.6)
    } * (0.92 + 0.16 * scatter(k, 12));
    let thick = if s.big {
        1.5 + 0.8 * scatter(k, 13)
    } else {
        s.tall * (0.26 + 0.11 * scatter(k, 13))
    };

    let knuckle = Vec2::new(wide * 0.80, tall * 0.70);
    let tip = Vec2::new(0.05 - 0.3 * scatter(k, 14), tall * 0.97);
    // Angles from upright, toward the middle positive.
    let shaft_shut = (wide - knuckle.x).atan2(knuckle.y);
    let tip_shut = (knuckle.x - tip.x).atan2(tip.y - knuckle.y);
    let shaft_long = Vec2::new(wide - knuckle.x, knuckle.y).length();
    let tip_long = Vec2::new(knuckle.x - tip.x, tip.y - knuckle.y).length();
    let shaft_at = -0.45 + (shaft_shut + 0.45) * shut;
    let tip_at = -0.15 + (tip_shut + 0.15) * shut;

    // Letting go: it cracks, the tip falls, the shaft slumps back out and
    // down.
    let p = ((s.age - s.release - scatter(k, 15) * 8.0) / (s.crumble - 8.0)).clamp(0.0, 1.0);
    if p >= 1.0 {
        return None;
    }
    let slump = smooth((p - 0.2) / 0.8);
    let shaft_at = shaft_at - 0.55 * smooth(p / 0.6);

    let root = s.on_ground(s.to + s.along * z + s.side * out * wide, ground);
    let inward = -s.side * out;
    let dir = |a: f32| Vec3::Y * a.cos() + inward * a.sin();
    let sunk = (1.0 - up) * (tall + 0.6) + slump * (tall + 0.6);
    let root = root - Vec3::Y * sunk;
    let twist = scatter(k, 16) * 6.0;
    let shaft_way = dir(shaft_at) + s.along * (scatter(k, 17) - 0.5) * 0.16;
    let shaft_way = shaft_way.normalize();
    let head = root + shaft_way * shaft_long;
    if part == 0 {
        return Some(stand(
            root - shaft_way * 0.6,
            shaft_way,
            shaft_long + 0.6 + thick * 0.2,
            Vec2::splat(thick),
            twist,
        ));
    }
    // The tip: broken off and dropping once it has let go.
    let broke = (p * 1.9 - 0.15).clamp(0.0, 1.0);
    let way = dir(tip_at + broke * (0.5 + scatter(k, 18)));
    let fall = Vec3::Y * (broke * broke * tall * 1.1);
    Some(stand(
        head - way * thick * 0.25 - fall - inward * broke * 0.5,
        way,
        tip_long + thick * 0.25,
        Vec2::splat(thick * 0.84),
        twist + 0.5,
    ))
}

/// A flat dark strip on the floor from `a` to `b`.
fn strip(a: Vec3, b: Vec3, wide: f32) -> Option<Transform> {
    let along = b - a;
    let long = along.length();
    if long < 0.02 || wide < 0.01 {
        return None;
    }
    Some(Transform {
        translation: (a + b) * 0.5 + Vec3::Y * 0.02,
        rotation: Transform::default()
            .looking_to(along / long, Vec3::Y)
            .rotation,
        scale: Vec3::new(wide, 0.03, long + wide * 0.6),
    })
}

/// The cracks: the first sixteen run ahead of the ridge, the rest star out
/// from the closing on the frame it shuts.
fn crack(s: &Shape, k: usize, ground: &Terrain) -> Option<Transform> {
    let gone = 1.0 - smooth((s.age - s.release - s.crumble * 0.4) / (s.crumble * 0.6));
    if k < 16 {
        if s.age > s.slam {
            return None;
        }
        // A zigzag a few metres out ahead of the front.
        let lead = (s.front(s.age) + 0.5 + s.age.min(8.0) * 0.5).min(s.long);
        let step = 0.55;
        let d1 = lead - k as f32 * step;
        let d0 = d1 - step;
        if d0 < 0.3 {
            return None;
        }
        let zig = |d: f32| {
            let n = (d / step).floor();
            (scatter(n as usize, 21) - 0.5) * 0.6
        };
        let a = s.on_ground(s.from + s.along * d0 + s.side * zig(d0), ground);
        let b = s.on_ground(s.from + s.along * d1 + s.side * zig(d1), ground);
        return strip(a, b, 0.07 + 0.016 * k as f32);
    }
    if s.age < s.slam {
        return None;
    }
    // Eight arms of three lengths each, all there at once.
    let k = k - 16;
    let (arm, link) = (k / 3, k % 3);
    let turn = std::f32::consts::TAU * (arm as f32 + 0.7 * scatter(arm, 22)) / 8.0;
    let reach = s.radius * (1.55 + 0.7 * scatter(arm, 23));
    let point = |n: usize| {
        let r = 0.4 + reach * n as f32 / 3.0;
        let a = turn + (scatter(arm * 4 + n, 24) - 0.5) * 0.45;
        s.on_ground(s.to + (s.along * a.cos() + s.side * a.sin()) * r, ground)
    };
    strip(
        point(link),
        point(link + 1),
        (0.3 - 0.085 * link as f32) * gone,
    )
}

/// Low dust: along the front of the ridge, and pushed out along the floor from
/// the closing. It spreads and thins by sinking; it never stands high enough
/// to be over the picture.
fn puff(s: &Shape, k: usize, ground: &Terrain) -> Option<Transform> {
    let (at, wide, high) = if k < 6 {
        // Behind the front, one every few frames' travel.
        let back = k as f32 * 3.0;
        let age = s.age - back;
        if age <= 0.0 || age > s.run + 2.0 {
            return None;
        }
        let d = s.front(age);
        let old = back / 18.0;
        let off = (scatter(k, 31) - 0.5) * 1.6;
        (
            s.from + s.along * d + s.side * off,
            0.7 + 1.3 * old,
            0.28 * (1.0 - old) + 0.06,
        )
    } else {
        let t = (s.age - s.slam) / 34.0;
        if !(0.0..1.0).contains(&t) {
            return None;
        }
        let turn = std::f32::consts::TAU * (k as f32 + scatter(k, 32)) / 12.0;
        let out = 1.0 - (1.0 - t) * (1.0 - t);
        let r = s.radius * (0.9 + 1.1 * out);
        (
            s.to + (s.along * turn.cos() + s.side * turn.sin()) * r,
            0.8 + 1.2 * out,
            0.55 * (1.0 - t),
        )
    };
    let at = s.on_ground(at, ground);
    Some(Transform {
        translation: at,
        rotation: Quat::IDENTITY,
        scale: Vec3::new(wide, high.max(0.02), wide),
    })
}

/// **The ground shows the stop**: slabs of the floor heaved up in a ring round
/// the closing, there all at once on that frame.
fn shard(s: &Shape, k: usize, ground: &Terrain) -> Option<Transform> {
    if s.age < s.slam {
        return None;
    }
    let sink = smooth((s.age - s.release - s.crumble * 0.3) / (s.crumble * 0.7));
    if sink >= 1.0 {
        return None;
    }
    let turn = std::f32::consts::TAU * (k as f32 + 0.6 * scatter(k, 41)) / SHARDS as f32;
    let out = Vec3::from(s.along) * turn.cos() + s.side * turn.sin();
    // Outside the fingers' roots.
    let r = if s.big {
        4.6
    } else {
        (s.tall * 1.1).clamp(2.2, 3.2)
    } + 0.5 * scatter(k, 42);
    let at = s.on_ground(s.to + out * r, ground);
    let way = (Vec3::Y + out * (0.7 + 0.6 * scatter(k, 43))).normalize();
    let long = 0.35 + 0.4 * scatter(k, 44);
    Some(stand(
        at - way * 0.12 - Vec3::Y * sink * long,
        way,
        long,
        Vec2::new(0.55 + 0.4 * scatter(k, 45), 0.2),
        0.0,
    ))
}

fn pose(sim: Res<Sim>, mut pieces: Query<(&Of, &Piece, &mut Transform, &mut Visibility)>) {
    let mut shown: [Option<Shape>; SHOWN] = [None, None, None, None];
    for (slot, e) in shown.iter_mut().zip(
        sim.cur
            .effects
            .iter()
            .flatten()
            .filter(|e| e.kind == EffectKind::Vise),
    ) {
        *slot = Some(Shape::of(e));
    }
    let ground = sim.cur.terrain();
    for (of, piece, mut tf, mut vis) in pieces.iter_mut() {
        let placed = shown[of.0].as_ref().and_then(|s| match *piece {
            Piece::Block(k) => block(s, k, &ground),
            Piece::Finger(side, i, part) => finger(s, side, i, part, &ground),
            Piece::Crack(k) => crack(s, k, &ground),
            Piece::Puff(k) => puff(s, k, &ground),
            Piece::Shard(k) => shard(s, k, &ground),
        });
        match placed {
            Some(at) => {
                *tf = at;
                *vis = Visibility::Inherited;
            }
            None => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}
