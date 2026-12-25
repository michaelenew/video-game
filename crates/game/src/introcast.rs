//! **The intro film's two moves made again** (`docs/world/look22/briefs/
//! look22-introcut-brief.md`): the Elementalist's stone and the Blood mage's
//! blood, to be seen close and slowed. Everything is a function of the
//! action's clock, so any picture can be drawn on its own.

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use look::introcast::{DEEP_SOIL, DUST, RED_LIGHT, SOD, SOIL};
use std::f32::consts::{PI, TAU};

use crate::introland::Tris;

/// One move to be drawn this picture, in the film's picture frame.
pub enum Cast {
    /// The Elementalist at the action's `t`, `tail` the place the tail is
    /// held and `along` the way it lies there.
    Stone { t: f32, tail: Vec3, along: Vec3 },
    /// The Blood mage at `t`: her, the plate over the crack and the way the
    /// tail lies.
    Blood {
        t: f32,
        caster: Vec3,
        plate: Vec3,
        along: Vec3,
    },
}

const PLANTS: f32 = 3.4;
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Out fast, past the mark and back.
fn thrust(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.9 * k * k * k + 1.9 * k * k
}

fn hash(a: u32, b: u32) -> f32 {
    crate::shapes::hash01(a, b, 77)
}

// ---------------------------------------------------------------------------
// Shapes
// ---------------------------------------------------------------------------

/// A six-sided column of rough stone in a unit box: faceted, its girth uneven
/// up its height and its head broken off aslant.
fn column(seed: u32) -> Mesh {
    let mut t = Tris::default();
    let rows = 5;
    let ring = |j: usize, i: usize| {
        let i = i % 6;
        let w = TAU * i as f32 / 6.0 + (hash(seed, i as u32) - 0.5) * 0.35;
        let y = j as f32 / rows as f32;
        let r = 0.5 * (1.0 - 0.16 * y) * (0.86 + 0.28 * hash(seed * 31 + i as u32, j as u32));
        let top = if j == rows {
            (hash(seed, 20 + i as u32) - 0.5) * 0.09 + (w.cos()) * 0.035
        } else {
            (hash(seed * 7 + i as u32, j as u32) - 0.5) * 0.06
        };
        Vec3::new(w.cos() * r, y - 0.5 + top, w.sin() * r)
    };
    for i in 0..6 {
        for j in 0..rows {
            t.quad(
                ring(j, i),
                ring(j + 1, i),
                ring(j + 1, i + 1),
                ring(j, i + 1),
                WHITE,
            );
        }
        t.tri(Vec3::Y * 0.53, ring(rows, i + 1), ring(rows, i), WHITE);
        t.tri(-Vec3::Y * 0.5, ring(0, i), ring(0, i + 1), WHITE);
    }
    let mut mesh = t.mesh();
    crate::fx::wrap_uv(&mut mesh);
    mesh
}

/// A torn piece of turf, a metre across: grass above, earth broken below.
fn sod(seed: u32) -> Mesh {
    let mut t = Tris::default();
    let n = 6;
    let rim = |i: usize, y: f32, k: f32| {
        let i = i % n;
        let w = TAU * i as f32 / n as f32;
        let r = (0.38 + 0.3 * hash(seed, i as u32)) * k;
        Vec3::new(
            w.cos() * r,
            y + (hash(seed, 10 + i as u32) - 0.5) * 0.08,
            w.sin() * r,
        )
    };
    for i in 0..n {
        t.tri(
            Vec3::Y * 0.12,
            rim(i + 1, 0.08, 1.0),
            rim(i, 0.08, 1.0),
            SOD,
        );
        t.quad(
            rim(i, 0.08, 1.0),
            rim(i + 1, 0.08, 1.0),
            rim(i + 1, -0.08, 0.86),
            rim(i, -0.08, 0.86),
            SOIL,
        );
        t.tri(
            Vec3::Y * (-0.42 - 0.2 * hash(seed, 30)),
            rim(i, -0.08, 0.86),
            rim(i + 1, -0.08, 0.86),
            DEEP_SOIL,
        );
    }
    t.mesh()
}

/// A tube along `path`, `thick(k)` its radius at `k` of the way, closed to a
/// point at the far end; its texture runs along it.
fn tube(t: &mut Tris, path: &[Vec3], sides: usize, thick: impl Fn(f32) -> f32) {
    if path.len() < 2 {
        return;
    }
    let last = path.len() - 1;
    let mut prev: Vec<Vec3> = Vec::new();
    let mut up = Vec3::Y;
    for (n, &p) in path.iter().enumerate() {
        let d = (path[(n + 1).min(last)] - path[n.saturating_sub(1)]).normalize_or(Vec3::Y);
        let side = d.cross(up).normalize_or(d.any_orthonormal_vector());
        up = side.cross(d);
        let r = thick(n as f32 / last as f32);
        let ring: Vec<Vec3> = (0..sides)
            .map(|i| {
                let w = TAU * i as f32 / sides as f32;
                p + (side * w.cos() + up * w.sin()) * r
            })
            .collect();
        if n > 0 {
            for i in 0..sides {
                let j = (i + 1) % sides;
                t.quad(prev[i], prev[j], ring[j], ring[i], WHITE);
            }
        }
        prev = ring;
    }
}

// ---------------------------------------------------------------------------
// What is kept
// ---------------------------------------------------------------------------

#[derive(Resource)]
struct Casts {
    columns: [Handle<Mesh>; 4],
    sods: [Handle<Mesh>; 3],
    /// Rebuilt each picture: the blood, the thorns, the soft dust and glow.
    blood: Handle<Mesh>,
    thorns: Handle<Mesh>,
    soft: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    mist: Handle<StandardMaterial>,
    /// Her stone, her blood and its set stalk: the game's own.
    stone: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    stalk: Handle<StandardMaterial>,
    pool: Vec<Entity>,
}

fn made(world: &mut World) -> Option<Casts> {
    let look = world.get_resource::<crate::EffectLook>()?;
    let (stone, red, stalk) = (look.stone.clone(), look.blood.clone(), look.plant.clone());
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.96,
        reflectance: 0.12,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let mist = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let nothing = || {
        let mut t = Tris::default();
        t.tri(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, WHITE);
        t.mesh()
    };
    Some(Casts {
        columns: std::array::from_fn(|i| meshes.add(column(3 + i as u32))),
        sods: std::array::from_fn(|i| meshes.add(sod(11 + i as u32))),
        blood: meshes.add(nothing()),
        thorns: meshes.add(nothing()),
        soft: meshes.add(nothing()),
        paint,
        mist,
        stone,
        red,
        stalk,
        pool: Vec::new(),
    })
}

#[derive(Default)]
struct Picture {
    pieces: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform)>,
    blood: Tris,
    thorns: Tris,
    soft: Tris,
    light: f32,
    light_at: Vec3,
}

// ---------------------------------------------------------------------------
// The Elementalist
// ---------------------------------------------------------------------------

impl Casts {
    /// A column from its foot, `high` above the ground, leaning to `toward`.
    fn stone(&self, p: &mut Picture, seed: u32, foot: Vec3, way: Vec3, high: f32, wide: f32) {
        let up = way.normalize_or(Vec3::Y);
        // Its root stays in the ground.
        let root = foot - up * 0.8;
        let long = high + 0.8;
        let turn =
            Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(hash(seed, 3) * TAU);
        p.pieces.push((
            self.columns[seed as usize % 4].clone(),
            self.stone.clone(),
            Transform {
                translation: root + up * long * 0.5,
                rotation: turn,
                scale: Vec3::new(wide, long, wide),
            },
        ));
    }

    fn earth(&self, p: &mut Picture, t: f32, caster: Vec3, tail: Vec3, along: Vec3) {
        if !(PLANTS..10.7).contains(&t) {
            return;
        }
        let tail = tail.with_y(0.0);
        let caster = caster.with_y(0.0);
        let way = (tail - caster).normalize_or(Vec3::X);
        let side = Vec3::new(-way.z, 0.0, way.x);
        let across = Vec3::new(along.z, 0.0, -along.x);
        // The turf round her lifts in a ring, hangs, and falls.
        for n in 0..9u32 {
            let w = TAU * n as f32 / 9.0 + 0.45 * hash(n, 1);
            let r = 1.15 + 1.2 * hash(n, 2);
            let up = smooth(
                PLANTS + 0.12 * hash(n, 3),
                PLANTS + 0.75 + 0.2 * hash(n, 4),
                t,
            );
            let fall = (t - 4.75 - 0.15 * hash(n, 5)).max(0.0);
            let bob = 0.06 * (t * 4.0 + n as f32).sin() * up;
            let y = ((0.45 + 0.9 * hash(n, 6)) * up + bob - 6.0 * fall * fall).max(-0.04);
            let at = caster + Vec3::new(w.cos() * r, y + 0.04, w.sin() * r);
            let tip = Quat::from_euler(
                EulerRot::XYZ,
                (hash(n, 7) - 0.5) * 1.1 * up,
                w + t * 0.4 * (hash(n, 8) - 0.5),
                (hash(n, 9) - 0.5) * 1.1 * up,
            );
            let size = 0.7 + 0.55 * hash(n, 10);
            p.pieces.push((
                self.sods[n as usize % 3].clone(),
                self.paint.clone(),
                Transform {
                    translation: at,
                    rotation: tip,
                    scale: Vec3::splat(size),
                },
            ));
        }
        let gone = smooth(10.05, 10.6, t);
        // The ridge: each block out of the last, quicker and quicker.
        let blocks = 15u32;
        let from = caster + way * 2.6;
        let to = tail - way * 3.4;
        let when = |n: u32| PLANTS + 0.4 + 0.85 * (n as f32 / blocks as f32).powf(0.55);
        for n in 0..blocks {
            let k = (n as f32 + 0.5) / blocks as f32;
            let start = when(n);
            if t < start {
                continue;
            }
            let up = thrust((t - start) / 0.2);
            for (m, off) in [(0u32, 0.0f32), (1, 0.85), (2, -0.8)] {
                if m == 1 && n % 2 == 1 || m == 2 && n % 2 == 0 {
                    continue;
                }
                let seed = 100 + n * 3 + m;
                let small = if m == 0 { 1.0 } else { 0.55 };
                let high = (0.55 + 1.9 * k + 0.6 * hash(seed, 1)) * small * up * (1.0 - gone);
                let foot = from.lerp(to, k) + side * (off + (hash(seed, 2) - 0.5) * 0.7);
                let lean = Vec3::Y
                    + way * (0.55 + 0.3 * hash(seed, 4))
                    + side * (off * 0.5 + (hash(seed, 5) - 0.5) * 0.4);
                self.stone(
                    p,
                    seed,
                    foot,
                    lean,
                    high,
                    (0.55 + 0.7 * k) * small.sqrt() + 0.1,
                );
                if t - start < 0.5 {
                    let k = (t - start) / 0.5;
                    let at = foot + side * (hash(seed, 6) - 0.5) * 2.0 + Vec3::Y * (0.25 + 0.5 * k);
                    p.soft.puff(at, 0.4 + 1.1 * k, DUST, 0.20 * (1.0 - k));
                }
            }
        }
        // At the tail it splits and rears up either side, closing like fingers.
        for row in [-1.0f32, 1.0] {
            for n in 0..6u32 {
                let seed = 200 + n * 2 + u32::from(row > 0.0);
                let start = PLANTS + 1.12 + 0.045 * n as f32 + 0.05 * hash(seed, 1);
                if t < start {
                    continue;
                }
                let up = thrust((t - start) / 0.24);
                let off = (n as f32 - 2.5) * 1.15 + (hash(seed, 2) - 0.5) * 0.5;
                let foot = tail + across * row * (3.0 + 0.5 * hash(seed, 3)) + along * off;
                // Two of each row are the long ones that close over it.
                let holds = n == 1 || n == 4;
                let high = if holds {
                    6.6 + 1.2 * hash(seed, 4)
                } else {
                    3.4 + 2.8 * hash(seed, 4)
                };
                let close = smooth(start + 0.2, start + 0.62, t);
                let strain = 0.018 * (t * 33.0 + seed as f32).sin() * smooth(5.0, 5.3, t);
                let inward = 0.10
                    + close
                        * if holds {
                            0.52
                        } else {
                            0.16 + 0.14 * hash(seed, 5)
                        }
                    + strain;
                let lean = Vec3::Y - across * row * inward
                    + along * (hash(seed, 6) - 0.5) * 0.16
                    + across * row * 1.6 * gone;
                self.stone(
                    p,
                    seed,
                    foot,
                    lean,
                    high * up * (1.0 - 0.8 * gone),
                    1.0 + 0.55 * hash(seed, 7) + if holds { 0.2 } else { 0.0 },
                );
                // Broken stone round each foot, and its dust.
                for m in 0..2u32 {
                    let s = seed * 5 + m;
                    let at = foot + Vec3::new(hash(s, 8) - 0.5, 0.0, hash(s, 9) - 0.5) * 2.6;
                    self.stone(
                        p,
                        s,
                        at,
                        Vec3::new(hash(s, 10) - 0.5, 0.7, hash(s, 11) - 0.5),
                        (0.4 + 0.6 * hash(s, 12)) * up.min(1.0) * (1.0 - gone),
                        0.5 + 0.4 * hash(s, 13),
                    );
                }
                if t - start < 0.9 {
                    let k = (t - start) / 0.9;
                    let at = foot + across * row * (0.4 + 1.6 * k) + Vec3::Y * (0.3 + 0.5 * k);
                    p.soft.puff(at, 0.7 + 1.5 * k, DUST, 0.22 * (1.0 - k));
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // The Blood mage
    // -----------------------------------------------------------------------

    fn blood(
        &self,
        p: &mut Picture,
        t: f32,
        caster: Vec3,
        hand: Vec3,
        elbow: Vec3,
        plate: Vec3,
        along: Vec3,
    ) {
        if !(6.6..9.3).contains(&t) {
            return;
        }
        let across = Vec3::new(along.z, 0.0, -along.x);
        // Toward her from the crack.
        let near = if (caster - plate).dot(across) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let lip = |n: u32| {
            let k = (n as f32 / 15.0 - 0.5) * 2.8;
            plate
                + along * k
                + across * near * (0.9 + 0.5 * hash(n, 20))
                + Vec3::Y * (0.1 + 0.15 * hash(n, 21))
        };
        // Everything stops for a beat at the fist.
        let flow = t.min(7.36);
        // Drawn out, then all taken back at once.
        let back = smooth(7.56, 7.74, t);
        for n in 0..15u32 {
            let start = 6.6 + 0.3 * hash(n, 22);
            let head = smooth(start, start + 0.55, flow) * (1.0 - back);
            if head <= 0.01 {
                continue;
            }
            let a = lip(n);
            let lift = a + Vec3::Y * (1.5 + 2.2 * hash(n, 23)) + along * (hash(n, 24) - 0.5) * 2.0;
            let high = hand
                + Vec3::Y * (0.5 + 1.2 * hash(n, 25))
                + (a - hand) * 0.3
                + along * (hash(n, 26) - 0.5) * 1.6;
            let pieces = 22;
            let path: Vec<Vec3> = (0..=pieces)
                .map(|i| {
                    let s = head * i as f32 / pieces as f32;
                    let u = 1.0 - s;
                    let q = a * u * u * u
                        + lift * 3.0 * u * u * s
                        + high * 3.0 * u * s * s
                        + hand * s * s * s;
                    let wave = (s * (9.0 + 5.0 * hash(n, 27)) - flow * 9.0 + n as f32).sin()
                        * 0.16
                        * (PI * s).sin();
                    q + (along * wave + Vec3::Y * wave * 0.6)
                })
                .collect();
            let fat = smooth(6.8, 7.35, flow);
            tube(&mut p.blood, &path, 5, |k| {
                let s = k * head;
                let drop = 1.0
                    + 0.45
                        * ((s * 16.0 - flow * 11.0 + n as f32 * 2.0).sin())
                            .max(0.0)
                            .powi(3);
                (0.012 + (0.012 + 0.035 * fat) * s) * drop * (1.0 - 0.6 * smooth(0.9, 1.0, k))
            });
        }
        // Wound round her arm.
        let wound = smooth(6.95, 7.36, flow) * (1.0 - back);
        if wound > 0.0 {
            let arm = elbow - hand;
            let d = arm.normalize_or(-Vec3::Y);
            let u = d.any_orthonormal_vector();
            let v = d.cross(u);
            for r in 0..3u32 {
                let path: Vec<Vec3> = (0..=40)
                    .map(|i| {
                        let s = wound * i as f32 / 40.0;
                        let w = s * TAU * 2.6 + r as f32 * TAU / 3.0 - flow * 5.0;
                        hand + arm * s * 1.15
                            + (u * w.cos() + v * w.sin())
                                * (0.085 + 0.03 * s + 0.02 * (s * 20.0).sin())
                    })
                    .collect();
                tube(&mut p.blood, &path, 5, |k| {
                    0.028 * (1.0 - k).powf(0.4) + 0.006
                });
            }
        }
        // Back into the crack: a rush of it from her hand.
        let rush = ((t - 7.56) / 0.2).clamp(0.0, 1.0);
        if rush > 0.0 && rush < 1.0 {
            for n in 0..15u32 {
                let a = lip(n);
                let mid = a.lerp(hand, 0.5) + Vec3::Y * (0.6 + 1.0 * hash(n, 23));
                let at = |s: f32| hand.lerp(mid, s).lerp(mid.lerp(a, s), s);
                let lead = (rush * 1.25 + 0.05 * hash(n, 28)).min(1.0);
                let path: Vec<Vec3> = (0..=8)
                    .map(|i| at((lead - 0.4 + 0.4 * i as f32 / 8.0).max(0.0)))
                    .collect();
                tube(&mut p.blood, &path, 4, |k| {
                    0.015 + 0.06 * k * (1.0 - k) * 3.0
                });
            }
        }
        // It grows: thorns as thick as a leg, forking and curling, under the
        // plate and prising it.
        let off = smooth(8.8, 9.25, t);
        for n in 0..9u32 {
            let start = 7.72 + 0.06 * hash(n, 30) + 0.025 * n as f32;
            let grown = thrust((t - start) / 0.38) * (1.0 - off);
            if t < start || grown <= 0.02 {
                continue;
            }
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let base =
                plate + along * ((n as f32 / 8.0 - 0.5) * 2.8) + across * (hash(n, 31) - 0.5) * 0.9
                    - Vec3::Y * 0.7;
            let out = across * side * (0.5 + 0.7 * hash(n, 32)) + along * (hash(n, 33) - 0.5) * 1.1;
            let long = (1.9 + 1.7 * hash(n, 34)) * grown;
            // Up, out, and curling back over.
            let curl = |k: f32| {
                base + Vec3::Y * long * (1.25 * k - 0.55 * k * k)
                    + out * long * (0.25 * k + 0.55 * k * k * k)
                    + along * (k * 5.0 + n as f32).sin() * 0.12 * k
            };
            let path: Vec<Vec3> = (0..=14).map(|i| curl(i as f32 / 14.0)).collect();
            let thick = 0.17 + 0.09 * hash(n, 35);
            tube(&mut p.thorns, &path, 6, |k| {
                thick * (1.0 - k).powf(0.75) * (1.0 + 0.16 * (k * 23.0).sin()) + 0.004
            });
            // Forks, and barbs along it.
            for m in 0..5u32 {
                let at = 0.2 + 0.15 * m as f32;
                let from = curl(at);
                let w = hash(n * 7 + m, 36) * TAU;
                let dir = Vec3::new(w.cos(), 0.5, w.sin()).normalize();
                let size = if m < 2 { 0.95 } else { 0.28 } * grown.min(1.0) * (1.0 - at * 0.4);
                let path: Vec<Vec3> = (0..=6)
                    .map(|i| {
                        let k = i as f32 / 6.0;
                        from + dir * size * k + Vec3::Y * size * 0.5 * k * k
                            - out.normalize_or(Vec3::X) * size * 0.3 * k * k
                    })
                    .collect();
                let root = thick * (1.0 - at) * if m < 2 { 0.75 } else { 0.55 };
                tube(&mut p.thorns, &path, 5, |k| root * (1.0 - k) + 0.003);
            }
            // Her blood running up it, alight.
            let vein: Vec<Vec3> = (0..=14)
                .map(|i| {
                    let k = i as f32 / 14.0 * 0.85;
                    let w = k * 11.0 + n as f32;
                    curl(k)
                        + (along * w.cos() + across * w.sin()) * thick * (1.0 - k).powf(0.75) * 1.05
                })
                .collect();
            tube(&mut p.blood, &vein, 4, |k| 0.035 * (1.0 - k) + 0.006);
        }
        // The crack weeps; light comes out from under the plate.
        let glow = smooth(7.7, 8.0, t) * (1.0 - off);
        let weep = smooth(6.6, 6.9, t) * (1.0 - back);
        for n in 0..10u32 {
            let at = plate
                + along * (hash(n, 40) - 0.5) * 2.8
                + across * near * (hash(n, 41) - 0.2) * 0.7;
            p.soft
                .puff(at, 0.22 + 0.2 * hash(n, 42), RED_LIGHT, 0.20 * weep);
            p.soft.puff(
                at,
                0.5 + 0.7 * hash(n, 43),
                RED_LIGHT,
                0.17 * glow * (0.8 + 0.2 * (t * 17.0 + n as f32).sin()),
            );
        }
        p.light = glow * 900_000.0 + weep * 120_000.0;
        p.light_at = plate + Vec3::Y * 0.6 + across * near * 0.5;
    }
}

// ---------------------------------------------------------------------------
// The picture
// ---------------------------------------------------------------------------

#[derive(Component)]
struct RedLight;

/// Where one of a fighter's joints is in the world, by its name.
fn joint(world: &mut World, seat: usize, name: &str) -> Option<Vec3> {
    let mut fighters = world.query::<(Entity, &crate::Fighter)>();
    let root = fighters.iter(world).find(|(_, f)| f.0 == seat)?.0;
    let mut open = vec![root];
    while let Some(e) = open.pop() {
        if world.get::<Name>(e).is_some_and(|n| n.as_str() == name) {
            return world.get::<GlobalTransform>(e).map(|t| t.translation());
        }
        if let Some(children) = world.get::<Children>(e) {
            open.extend(children.iter());
        }
    }
    None
}

/// Draw this picture's casts: queued by the film each time it draws. `stood`
/// is where the Elementalist stood as she cast, `seat` the Blood mage's.
pub fn show(casts: Vec<Cast>, origin: Vec3, stood: Vec3, seat: usize) -> impl Command {
    move |world: &mut World| {
        let kept = world.remove_resource::<Casts>().or_else(|| made(world));
        let Some(mut kept) = kept else {
            return;
        };
        let mut p = Picture::default();
        for cast in casts {
            match cast {
                Cast::Stone { t, tail, along } => kept.earth(&mut p, t, stood, tail, along),
                Cast::Blood {
                    t,
                    caster,
                    plate,
                    along,
                } => {
                    // Her hand and elbow as the model has them, or about where
                    // a raised hand would be.
                    let to = (plate - caster).with_y(0.0).normalize_or(Vec3::X);
                    let guess = caster + Vec3::Y * 1.45 + to * 0.5;
                    let near = |v: Option<Vec3>, or: Vec3| {
                        v.map(|v| v - origin)
                            .filter(|v| v.distance(guess) < 2.5)
                            .unwrap_or(or)
                    };
                    let hand = near(joint(world, seat, "hand.r"), guess);
                    let elbow = near(
                        joint(world, seat, "forearm.r"),
                        guess - to * 0.3 - Vec3::Y * 0.2,
                    );
                    kept.blood(&mut p, t, caster, hand, elbow, plate, along);
                }
            }
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mut blood = p.blood.mesh();
        crate::fx::wrap_uv(&mut blood);
        meshes.insert(&kept.blood, blood);
        let mut thorns = p.thorns.mesh();
        crate::fx::wrap_uv(&mut thorns);
        meshes.insert(&kept.thorns, thorns);
        meshes.insert(&kept.soft, p.soft.mesh());
        p.pieces
            .push((kept.blood.clone(), kept.red.clone(), Transform::IDENTITY));
        p.pieces
            .push((kept.thorns.clone(), kept.stalk.clone(), Transform::IDENTITY));
        p.pieces
            .push((kept.soft.clone(), kept.mist.clone(), Transform::IDENTITY));
        for (i, (mesh, paint, mut at)) in p.pieces.iter().cloned().enumerate() {
            at.translation += origin;
            let e = match kept.pool.get(i) {
                Some(&e) => e,
                None => {
                    let e = world
                        .spawn((
                            Transform::IDENTITY,
                            Visibility::Visible,
                            bevy::render::view::NoFrustumCulling,
                        ))
                        .id();
                    kept.pool.push(e);
                    e
                }
            };
            let mut e = world.entity_mut(e);
            e.insert((Mesh3d(mesh), MeshMaterial3d(paint), at, Visibility::Visible));
            if i + 1 == p.pieces.len() {
                e.insert(NotShadowCaster);
            } else {
                e.remove::<NotShadowCaster>();
            }
        }
        for &e in kept.pool.iter().skip(p.pieces.len()) {
            if let Some(mut v) = world.get_mut::<Visibility>(e) {
                *v = Visibility::Hidden;
            }
        }
        let mut lights =
            world.query_filtered::<(&mut PointLight, &mut Transform), With<RedLight>>();
        let mut lit = false;
        for (mut light, mut at) in lights.iter_mut(world) {
            light.intensity = p.light;
            at.translation = origin + p.light_at;
            lit = true;
        }
        if !lit {
            let colour = Color::srgb(RED_LIGHT[0], RED_LIGHT[1], RED_LIGHT[2]);
            world.spawn((
                PointLight {
                    color: colour,
                    intensity: p.light,
                    range: 16.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(origin + p.light_at),
                RedLight,
            ));
        }
        world.insert_resource(kept);
    }
}
