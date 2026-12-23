//! **The wounded hunter's thread** (`sim::underfall::trail`), as far as it
//! can be worked out without an engine: what each mark is made of
//! ([`blots`], [`blades`]), the ground under it ([`Ground`]), the vertices
//! that come of the two ([`write`], [`dye`]), where the grass is pressed down
//! over it ([`press`]), and which of the renderer's [`MARKS`] meshes holds
//! which mark and what is to be written this frame ([`Pool`]). The colours
//! are `look::thread`'s and the drawing `game::thread`'s.
//!
//! A pure function of the marks and the land, so a rewind draws the same
//! trail. **Nothing here touches the heap** (`tests/thread_alloc.rs`): the
//! vertices are written into buffers made once, and at most
//! [`BUILDS_A_FRAME`] marks are written in a frame.

use sim::Fx;
use sim::arena::ArenaId;
use sim::underfall::trail::{Kind, MARKS, Mark};

/// What a part of a mark is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The darker edge of what has soaked in.
    Rim,
    Soak,
    Blood,
    /// The light on what is still wet.
    Glint,
    /// Mud turned up beside a furrow.
    Spoil,
    /// The furrow's wet bottom.
    Trough,
    /// Grass broken and laid over.
    Straw,
    /// Grass still green, at the foot or the top of a streaked blade.
    Green,
    /// Blood or silt spreading in water.
    Wisp,
    /// The mat of what was trodden down, under the grass pressed over it.
    Mat,
}

/// How old a mark looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    Fresh,
    Recent,
    Old,
    Faint,
}

/// Blots in a mark, and corners round each.
pub const BLOTS: usize = 16;
pub const RIM: usize = 14;
/// The blot that is the trodden mat.
const MAT: usize = BLOTS - 1;
/// Blades of grass in a mark, where it lies in grass.
pub const BLADES: usize = 24;
/// The blots' corners (a middle and a rim each), then three to a blade.
pub const FLAT: usize = BLOTS * (RIM + 1);
pub const VERTS: usize = FLAT + BLADES * 3;
/// Marks written in one frame: a restart or a crossing that brings all
/// [`MARKS`] at once is spread over eight.
pub const BUILDS_A_FRAME: usize = 4;
/// Corners a side of the patch of land sampled under a mark, a metre apart:
/// the near land's own vertices, so the mark lies on what is drawn.
const GRID: usize = 6;
/// The furthest a blot's edge drapes down or up from its own middle, metres:
/// past that it is another ledge, and the edge is drawn in.
pub const DRAPE: f32 = 0.45;

/// One flat ragged blot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blot {
    /// Its middle, metres from the mark's place, map `x` and `z`.
    pub at: [f32; 2],
    /// Half its length (along `turn`) and half its width, metres.
    pub half: [f32; 2],
    /// Which way its length lies, radians from `+x` toward `+z`.
    pub turn: f32,
    /// How far over the ground its edge lies, and its middle over that.
    pub lift: f32,
    pub heap: f32,
    /// How far its edge's normals lean out (a heap) or in (a hollow).
    pub lean: f32,
    pub tone: Tone,
    seed: u32,
}

impl Blot {
    /// Corner `k` of its edge, metres from the mark's place.
    pub fn rim(&self, k: usize) -> [f32; 2] {
        let k = k % RIM;
        let a = k as f32 / RIM as f32 * std::f32::consts::TAU;
        // Round, and uneven: two slow lobes and a little jitter.
        let tau = std::f32::consts::TAU;
        let (p, q) = (odd(self.seed, 77) * tau, odd(self.seed, 78) * tau);
        let ragged = if self.tone == Tone::Mat { 0.55 } else { 0.12 };
        let r = 1.0
            + 0.13 * (2.0 * a + p).sin()
            + 0.09 * (3.0 * a + q).sin()
            + ragged * (odd(self.seed, k as u32) - 0.5);
        let (u, v) = (a.cos() * self.half[0] * r, a.sin() * self.half[1] * r);
        let (s, c) = self.turn.sin_cos();
        [self.at[0] + u * c - v * s, self.at[1] + u * s + v * c]
    }
}

/// A number in 0..1 from two: the same on every machine and every frame.
fn odd(seed: u32, i: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ i.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h & 0xFFFF) as f32 / 65535.0
}

/// Where a mark is, in map metres.
pub fn place(m: &Mark) -> [f32; 2] {
    [m.x as f32 / 100.0, m.z as f32 / 100.0]
}

/// Where its mesh is drawn, in the place's own metres: `origin` is where the
/// place's zero is on the map (`World::map_origin`), `base` the map height
/// the mesh is about.
pub fn drawn(m: &Mark, base: f32, origin: [f32; 3]) -> [f32; 3] {
    let [x, z] = place(m);
    [x - origin[0], base - origin[1], z - origin[2]]
}

/// **How old the `i`th mark of `n`, oldest first, is drawn.** Only the order
/// is known. The two the ring drops next are faint, so none pops.
pub fn age(i: usize, n: usize) -> Age {
    let newer = n.saturating_sub(i + 1);
    if n == MARKS && i < 2 {
        Age::Faint
    } else if newer < 2 {
        Age::Fresh
    } else if newer < 12 {
        Age::Recent
    } else {
        Age::Old
    }
}

/// From the place, not the ring: the same mark keeps its shape as older
/// ones are dropped.
fn seed_of(m: &Mark) -> u32 {
    (m.x.div_euclid(20) as u32).wrapping_mul(7919)
        ^ (m.z.div_euclid(20) as u32).wrapping_mul(104_729)
}

/// One blade of grass it went through: rooted at `foot`, its point `tip`
/// metres on and `height` up, one colour at its root and another at its tip,
/// so it is streaked and not dipped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blade {
    pub foot: [f32; 2],
    pub tip: [f32; 2],
    pub height: f32,
    pub half: f32,
    pub root: Tone,
    pub top: Tone,
}

/// The blades of a mark: thin, few and spread. A blade of no height is not
/// drawn.
pub fn blades(m: &Mark) -> [Blade; BLADES] {
    let yaw = m.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let size = m.size as f32 / 100.0;
    let seed = seed_of(m).wrapping_add(17);
    let (s, c) = yaw.sin_cos();
    let at = |along: f32, across: f32| [along * c - across * s, along * s + across * c];
    std::array::from_fn(|i| {
        let i = i as u32;
        let (a, b, d) = (odd(seed, 100 + i), odd(seed, 200 + i), odd(seed, 300 + i));
        let (foot, lean, height, root, top) = match m.kind {
            // Brushed past and spattered, spread well past the patch.
            Kind::Blood => {
                let turn = i as f32 * 2.399 + a;
                let r = size * (0.5 + 1.1 * b.sqrt());
                let (root, top) = if i % 2 == 0 {
                    (Tone::Blood, Tone::Green)
                } else {
                    (Tone::Green, Tone::Blood)
                };
                (
                    at(r * turn.cos(), r * turn.sin() * 0.8),
                    0.08 + 0.16 * d,
                    if i < 12 { 0.24 + 0.18 * d } else { 0.0 },
                    root,
                    top,
                )
            }
            // Laid over the way it went, along the whole furrow.
            Kind::Drag => (
                at(
                    size * (i as f32 / BLADES as f32 - 0.7),
                    size * 0.75 * (b - 0.5),
                ),
                0.34 + 0.18 * a,
                0.14 + 0.14 * d,
                Tone::Green,
                if i % 6 == 0 { Tone::Blood } else { Tone::Straw },
            ),
        };
        Blade {
            foot,
            tip: at(lean, 0.12 * (a - 0.5)),
            height,
            half: 0.014 + 0.010 * b,
            root,
            top,
        }
    })
}

/// The blots of a mark, on the ground or, `wet`, on water.
pub fn blots(m: &Mark, wet: bool) -> [Blot; BLOTS] {
    let yaw = m.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let size = m.size as f32 / 100.0;
    let seed = seed_of(m);
    let (s, c) = yaw.sin_cos();
    let at = |along: f32, across: f32| [along * c - across * s, along * s + across * c];
    let blot = |i: u32, along: f32, across: f32, half: [f32; 2], tone: Tone| Blot {
        at: at(along, across),
        half,
        turn: yaw,
        lift: 0.022,
        heap: 0.0,
        lean: 0.0,
        tone,
        seed: seed.wrapping_add(i * 31),
    };
    std::array::from_fn(|i| {
        let i = i as u32;
        let (a, b, d) = (odd(seed, 100 + i), odd(seed, 200 + i), odd(seed, 300 + i));
        // The last is the trodden mat, drawn only in grass (`write`): under
        // everything else, and as wide as what is pressed.
        if i as usize == MAT {
            let r = reach_of(m) * 0.68;
            return Blot {
                lift: 0.012,
                ..blot(i, 0.0, 0.0, [r * 1.08, r * 0.88], Tone::Mat)
            };
        }
        if wet {
            // **Wisps**: broken curls strung behind, thinner and further apart
            // the further from where it fell, and nothing like a plate.
            let t = i as f32 / (BLOTS - 1) as f32;
            let reach = if m.kind == Kind::Blood { 1.5 } else { 0.9 };
            let along = size * reach * (0.45 - 1.4 * t) + size * 0.2 * (a - 0.5);
            let across = size
                * (0.3 + 0.5 * t)
                * (t * 7.0 + 6.0 * odd(seed, 9)).sin()
                * if m.kind == Kind::Blood { 1.0 } else { 0.45 }
                + size * 0.25 * (b - 0.5);
            let thin = 1.0 - 0.75 * t;
            let body = if m.kind == Kind::Blood { 1.0 } else { 0.65 };
            let tone = if i < 3 && m.kind == Kind::Blood {
                Tone::Blood
            } else {
                Tone::Wisp
            };
            let long = size * (0.08 + 0.16 * d) * body * (0.5 + 0.5 * thin);
            return Blot {
                turn: yaw + 1.6 * (d - 0.5) + 0.6 * (t * 9.0).sin(),
                lift: 0.02 + 0.0006 * i as f32,
                ..blot(
                    i,
                    along,
                    across,
                    [long, long * (0.14 + 0.22 * thin * b)],
                    tone,
                )
            };
        }
        match m.kind {
            Kind::Blood => {
                let r = size * 0.5;
                match i {
                    // The soaked edge, darkest, and inside it what soaked.
                    0 => blot(i, 0.0, 0.0, [r * 1.55, r * 1.3], Tone::Rim),
                    1 => Blot {
                        lift: 0.027,
                        ..blot(i, r * 0.08, 0.0, [r * 1.25, r * 1.02], Tone::Soak)
                    },
                    2 => Blot {
                        lift: 0.034,
                        heap: 0.006,
                        ..blot(i, r * 0.12, r * 0.06, [r * 0.82, r * 0.62], Tone::Blood)
                    },
                    3 => Blot {
                        lift: 0.044,
                        ..blot(i, r * 0.3, -r * 0.2, [r * 0.18, r * 0.06], Tone::Glint)
                    },
                    // A tongue run off it, and drops, mostly behind.
                    4 => Blot {
                        lift: 0.031,
                        ..blot(i, -r * 0.9, r * 0.35, [r * 0.7, r * 0.22], Tone::Soak)
                    },
                    _ => {
                        let t = (i - 5) as f32 / (BLOTS - 5) as f32;
                        let along = if i % 4 == 0 {
                            r * (1.5 + 1.4 * a)
                        } else {
                            -r * (1.4 + 3.2 * t + 0.5 * a)
                        };
                        let wide = 0.025 + 0.050 * d * (1.0 - 0.5 * t);
                        Blot {
                            lift: 0.028,
                            ..blot(
                                i,
                                along,
                                r * 2.4 * (b - 0.5),
                                [wide * 1.3, wide],
                                Tone::Blood,
                            )
                        }
                    }
                }
            }
            Kind::Drag => match i {
                // The two banks thrown up, one longer than the other.
                0 | 1 => {
                    let side = if i == 0 { 1.0 } else { -1.0 };
                    Blot {
                        lift: 0.026,
                        heap: 0.045,
                        lean: 0.5,
                        ..blot(
                            i,
                            -0.05 * size * i as f32,
                            side * size * 0.15,
                            [size * (0.46 - 0.05 * i as f32), size * 0.085],
                            Tone::Spoil,
                        )
                    }
                }
                // The furrow, the length the mark says.
                2 => Blot {
                    lift: 0.050,
                    lean: -0.5,
                    ..blot(i, 0.0, 0.0, [size * 0.5, size * 0.11], Tone::Trough)
                },
                3 => Blot {
                    lift: 0.045,
                    ..blot(
                        i,
                        -size * 0.6,
                        size * 0.04,
                        [size * 0.2, size * 0.06],
                        Tone::Trough,
                    )
                },
                // Blood smeared in it.
                4 => Blot {
                    lift: 0.058,
                    ..blot(
                        i,
                        size * (a - 0.5) * 0.4,
                        0.0,
                        [size * 0.16, size * 0.045],
                        Tone::Blood,
                    )
                },
                _ => {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let wide = 0.03 + 0.05 * d;
                    Blot {
                        heap: 0.03,
                        lean: 0.6,
                        ..blot(
                            i,
                            size * 1.1 * (a - 0.6),
                            side * size * (0.24 + 0.2 * b),
                            [wide * 1.3, wide],
                            if i % 3 == 0 {
                                Tone::Trough
                            } else {
                                Tone::Spoil
                            },
                        )
                    }
                }
            },
        }
    })
}

/// **The drawn ground under one mark**, map metres: the land on its
/// metre-spaced vertices, the terraces of the way down over it, and the water.
#[derive(Clone, Copy)]
pub struct Ground {
    x0: f32,
    z0: f32,
    h: [[f32; GRID]; GRID],
    /// The surface of water standing over its place: what is on it floats.
    pub water: Option<f32>,
    /// Whether the Underfall's terraces stand over this land.
    terraced: bool,
    /// Grass stands on it, and would hide what lies flat.
    pub grassy: bool,
}

impl Ground {
    /// Ask the world's terrain what is under `m`. `grassy` is told the slope
    /// there and says whether the cover grows.
    pub fn under(world: &sim::World, m: &Mark, grassy: impl FnOnce(f32) -> bool) -> Ground {
        let o = world.map_origin();
        let terrain = world.terrain();
        let [x, z] = place(m);
        let (x0, z0) = (x.floor() - 2.0, z.floor() - 2.0);
        let here = |v: f32, o: Fx| Fx::from_raw((v * 65536.0) as i32).sub(o);
        let up = o.y.to_f32_for_render();
        let h = std::array::from_fn(|j| {
            std::array::from_fn(|i| {
                let (x, z) = (here(x0 + i as f32, o.x), here(z0 + j as f32, o.z));
                terrain.relief_at(x, z).to_f32_for_render() + up
            })
        });
        let water = terrain
            .water_surface_at(here(x, o.x), here(z, o.z))
            .map(|s| s.to_f32_for_render() + up);
        let mut ground = Ground {
            x0,
            z0,
            h,
            water: None,
            terraced: world.arena == ArenaId::UNDERFALL,
            grassy: false,
        };
        let (floor, n) = ground.at(x, z);
        ground.water = water.filter(|w| *w > floor + 0.02);
        ground.grassy = ground.water.is_none() && grassy(n[0].hypot(n[2]) / n[1].max(0.1));
        ground
    }

    /// The land's height and slope (`dx`, `dz`) at a map point, over the two
    /// triangles of its cell as `land::grid_mesh` cuts them.
    fn land(&self, x: f32, z: f32) -> (f32, f32, f32) {
        let cell = |v: f32| (v.floor().max(0.0) as usize).min(GRID - 2);
        let (i, j) = (cell(x - self.x0), cell(z - self.z0));
        let (u, v) = (x - self.x0 - i as f32, z - self.z0 - j as f32);
        let h = |a: usize, b: usize| self.h[j + b][i + a];
        let (y, dx, dz) = if u + v <= 1.0 {
            let (dx, dz) = (h(1, 0) - h(0, 0), h(0, 1) - h(0, 0));
            (h(0, 0) + u * dx + v * dz, dx, dz)
        } else {
            let (dx, dz) = (h(1, 1) - h(0, 1), h(1, 1) - h(1, 0));
            (h(1, 1) - (1.0 - u) * dx - (1.0 - v) * dz, dx, dz)
        };
        (y, dx, dz)
    }

    /// Height at a map point and the way the ground faces there: the land, a
    /// terrace's top where one stands over it, or the water.
    pub fn at(&self, x: f32, z: f32) -> (f32, [f32; 3]) {
        let (y, dx, dz) = self.land(x, z);
        if self.terraced {
            let cm = |v: f32| (v * 100.0).round() as i32;
            let top = sim::underfall::growth::height(cm(x), cm(z)) as f32 / 100.0;
            if top > y + 0.25 {
                return (top, [0.0, 1.0, 0.0]);
            }
        }
        match self.water {
            Some(w) if w > y => (w, [0.0, 1.0, 0.0]),
            _ => {
                let k = (dx * dx + dz * dz + 1.0).sqrt().recip();
                (y, [-dx * k, k, -dz * k])
            }
        }
    }
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let k = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
        .sqrt()
        .max(1e-6)
        .recip();
    v.map(|a| a * k)
}

/// **Write a mark's vertices** into buffers of [`VERTS`], about its place and
/// the height `base`: each blot's rim corners and then its middle, then three
/// to a blade.
pub fn write(m: &Mark, g: &Ground, base: f32, at: &mut [[f32; 3]], normal: &mut [[f32; 3]]) {
    let [x, z] = place(m);
    let wet = g.water.is_some();
    let blots = blots(m, wet);
    for (b, blot) in blots.iter().enumerate() {
        let first = b * (RIM + 1);
        if b == MAT && !g.grassy {
            at[first..first + RIM + 1].fill([0.0; 3]);
            normal[first..first + RIM + 1].fill([0.0, 1.0, 0.0]);
            continue;
        }
        let (own, up) = g.at(x + blot.at[0], z + blot.at[1]);
        at[first] = [blot.at[0], own + blot.lift + blot.heap - base, blot.at[1]];
        normal[first] = up;
        for k in 0..RIM {
            let rim = blot.rim(k);
            // Drawn in toward the middle where it would hang over a ledge.
            let (mut p, mut y, mut up) = (blot.at, own, up);
            for keep in [1.0f32, 0.65, 0.35] {
                let q = [
                    blot.at[0] + (rim[0] - blot.at[0]) * keep,
                    blot.at[1] + (rim[1] - blot.at[1]) * keep,
                ];
                let (h, n) = g.at(x + q[0], z + q[1]);
                if (h - own).abs() <= DRAPE {
                    (p, y, up) = (q, h, n);
                    break;
                }
            }
            let out = [p[0] - blot.at[0], p[1] - blot.at[1]];
            let len = out[0].hypot(out[1]).max(1e-6);
            at[first + 1 + k] = [p[0], y + blot.lift - base, p[1]];
            normal[first + 1 + k] = unit([
                up[0] + blot.lean * out[0] / len,
                up[1],
                up[2] + blot.lean * out[1] / len,
            ]);
        }
    }
    for (b, blade) in blades(m).iter().enumerate() {
        let first = FLAT + b * 3;
        let len = blade.tip[0].hypot(blade.tip[1]).max(1e-6);
        let across = [
            -blade.tip[1] / len * blade.half,
            blade.tip[0] / len * blade.half,
        ];
        let [fx, fz] = blade.foot;
        let (own, up) = g.at(x + fx, z + fz);
        let points = [
            [fx - across[0], own, fz - across[1]],
            [fx + across[0], own, fz + across[1]],
            [fx + blade.tip[0], own + blade.height, fz + blade.tip[1]],
        ];
        let shown = g.grassy && blade.height > 0.0;
        for (k, p) in points.into_iter().enumerate() {
            at[first + k] = if shown {
                [p[0], p[1] - base, p[2]]
            } else {
                [0.0; 3]
            };
            normal[first + k] = up;
        }
    }
}

/// **Colour a mark's vertices** for its age, in [`write`]'s order.
pub fn dye(
    m: &Mark,
    wet: bool,
    age: Age,
    colour: &mut [[f32; 4]],
    of: impl Fn(Tone, Age) -> [f32; 4],
) {
    for (b, blot) in blots(m, wet).iter().enumerate() {
        colour[b * (RIM + 1)..(b + 1) * (RIM + 1)].fill(of(blot.tone, age));
    }
    for (b, blade) in blades(m).iter().enumerate() {
        let first = FLAT + b * 3;
        colour[first..first + 2].fill(of(blade.root, age));
        colour[first + 2] = of(blade.top, age);
    }
}

/// How far round a mark the grass is laid, metres.
fn reach_of(m: &Mark) -> f32 {
    let size = m.size as f32 / 100.0;
    match m.kind {
        Kind::Blood => size * 2.8,
        Kind::Drag => size * 1.4,
    }
}

/// **Where the grass is pressed down over a mark**: map `x`, `z`, how far
/// out (metres) and how hard (0..1). Wide enough to be a shape at fourteen
/// metres.
pub fn press(m: &Mark, age: Age) -> [f32; 4] {
    let [x, z] = place(m);
    let radius = reach_of(m);
    let hard = match age {
        Age::Fresh | Age::Recent => 1.0,
        Age::Old => 0.85,
        Age::Faint => 0.45,
    };
    [x, z, radius, hard]
}

/// A mark held by a slot.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub mark: Mark,
    /// The age it was last written at; none until it has been written.
    pub age: Option<Age>,
    /// The map height its mesh is about.
    pub base: f32,
    /// Whether its ground is water.
    pub wet: bool,
}

/// What is to be done to a slot this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub slot: usize,
    pub mark: Mark,
    pub age: Age,
    /// Its vertices are to be written, not only its colours.
    pub shape: bool,
}

/// **Which slot holds which mark.** The marks move along the ring; a mark
/// stays in its slot.
#[derive(Clone, Copy, Default)]
pub struct Pool {
    held: [Option<Held>; MARKS],
}

impl Pool {
    pub fn held(&self, slot: usize) -> Option<&Held> {
        self.held[slot].as_ref()
    }

    /// **Take this frame's marks** (the first `n`, oldest first): free the
    /// slots of those gone, give each new one a slot, and return what to
    /// write now, newest first, at most [`BUILDS_A_FRAME`].
    pub fn step(
        &mut self,
        marks: &[Option<Mark>; MARKS],
        n: usize,
    ) -> [Option<Step>; BUILDS_A_FRAME] {
        let mut slot_of: [Option<usize>; MARKS] = [None; MARKS];
        let mut taken = [false; MARKS];
        for (i, mark) in marks.iter().take(n).enumerate() {
            slot_of[i] = (0..MARKS)
                .find(|&s| !taken[s] && self.held[s].is_some_and(|h| Some(h.mark) == *mark));
            if let Some(s) = slot_of[i] {
                taken[s] = true;
            }
        }
        for (s, held) in self.held.iter_mut().enumerate() {
            if !taken[s] {
                *held = None;
            }
        }
        let mut out = [None; BUILDS_A_FRAME];
        let mut full = 0;
        for i in (0..n.min(MARKS)).rev() {
            let Some(mark) = marks[i] else { continue };
            let s = match slot_of[i] {
                Some(s) => s,
                None => {
                    let Some(s) = self.held.iter().position(Option::is_none) else {
                        continue;
                    };
                    self.held[s] = Some(Held {
                        mark,
                        age: None,
                        base: 0.0,
                        wet: false,
                    });
                    s
                }
            };
            let age = age(i, n);
            let written = self.held[s].and_then(|h| h.age);
            if written != Some(age) && full < BUILDS_A_FRAME {
                out[full] = Some(Step {
                    slot: s,
                    mark,
                    age,
                    shape: written.is_none(),
                });
                full += 1;
            }
        }
        out
    }

    /// A step has been written.
    pub fn done(&mut self, step: Step, base: f32, wet: bool) {
        if let Some(h) = self.held[step.slot].as_mut() {
            h.age = Some(step.age);
            if step.shape {
                h.base = base;
                h.wet = wet;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(kind: Kind, yaw: u16, size: i32) -> Mark {
        Mark {
            kind,
            x: 1234,
            z: -5678,
            yaw,
            size,
        }
    }

    /// How far the blots of one tone reach along and across the mark's yaw.
    fn reach(m: &Mark, tone: Tone) -> (f32, f32) {
        let yaw = m.yaw as f32 / 65536.0 * std::f32::consts::TAU;
        let (s, c) = yaw.sin_cos();
        let b = blots(m, false);
        let main = b.iter().find(|b| b.tone == tone).unwrap();
        let (mut along, mut across) = (0.0f32, 0.0f32);
        for k in 0..RIM {
            let [x, z] = main.rim(k);
            along = along.max((x * c + z * s).abs());
            across = across.max((-x * s + z * c).abs());
        }
        (along, across)
    }

    #[test]
    fn a_mark_is_drawn_where_and_as_big_as_it_says() {
        assert_eq!(place(&mark(Kind::Blood, 0, 60)), [12.34, -56.78]);
        // The wet patch is about the mark's size across.
        let (a, b) = reach(&mark(Kind::Blood, 0, 60), Tone::Blood);
        assert!((0.2..=0.42).contains(&a) && b <= 0.36, "{a} {b}");
        // The furrow is that long, and lies along its yaw: a quarter turn is +z.
        for yaw in [0, 16384] {
            let (a, b) = reach(&mark(Kind::Drag, yaw, 120), Tone::Trough);
            assert!((0.42..=0.82).contains(&a) && b < 0.2, "{a} {b}");
        }
        // Nothing is thrown further than the renderer samples the ground.
        for kind in [Kind::Blood, Kind::Drag] {
            let size = if kind == Kind::Blood { 60 } else { 120 };
            for wet in [false, true] {
                for blot in blots(&mark(kind, 9000, size), wet) {
                    for k in 0..RIM {
                        let [x, z] = blot.rim(k);
                        assert!(x.abs() < 1.9 && z.abs() < 1.9, "{x} {z}");
                    }
                }
            }
            for b in blades(&mark(kind, 9000, 120)) {
                let (x, z) = (b.foot[0] + b.tip[0], b.foot[1] + b.tip[1]);
                assert!(x.abs() < 1.9 && z.abs() < 1.9 && b.height <= 0.6);
            }
        }
    }

    #[test]
    fn the_oldest_dull_and_the_two_the_ring_drops_next_are_faint() {
        assert_eq!(age(0, 1), Age::Fresh);
        assert_eq!(age(0, 5), Age::Recent);
        assert_eq!(age(4, 5), Age::Fresh);
        assert_eq!(age(0, 20), Age::Old);
        assert_eq!(age(0, MARKS), Age::Faint);
        assert_eq!(age(1, MARKS), Age::Faint);
        assert_eq!(age(2, MARKS), Age::Old);
        assert_eq!(age(MARKS - 1, MARKS), Age::Fresh);
    }

    #[test]
    fn a_mark_at_a_ledge_draws_its_edge_in_and_does_not_hang_over() {
        // Land level but for a two-metre drop a hand past the mark's middle.
        let g = Ground {
            x0: 10.0,
            z0: -59.0,
            h: std::array::from_fn(|_| std::array::from_fn(|i| if i < 3 { 2.0 } else { 0.0 })),
            water: None,
            terraced: false,
            grassy: false,
        };
        let m = mark(Kind::Blood, 0, 60);
        let (mut at, mut normal) = ([[0.0; 3]; VERTS], [[0.0; 3]; VERTS]);
        write(&m, &g, 2.0, &mut at, &mut normal);
        for blot in at[..FLAT].chunks(RIM + 1) {
            let own = blot[0][1];
            for p in blot {
                assert!((p[1] - own).abs() <= DRAPE + 0.05, "{p:?} from {own}");
            }
        }
    }
}
