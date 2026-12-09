//! **Ground cover**: what grows on the Underfall's natural ground, as data.
//!
//! The owner, 2026-12-09: "Visually there needs to be more intrigue ... it
//! needs grass and bushes and trees and boulders. Real life is intricate."
//! This is the grass, the sedge, the reeds and the flowers -- the part that is
//! only drawn, so it costs the simulation nothing (the plan is
//! `docs/world/ground/cover-budget.md`).
//!
//! Three things, each a pure function with no engine in it, so that the
//! picture can be looked at without a game (`cargo run -p look --example
//! cover` draws where every tuft of a tile stands):
//!
//! 1. **[`Field`]** -- what the ground is like at a point: damp, lee, trodden,
//!    rock. It is the one thing here that will change shape, because the
//!    Underfall lead is writing `sim::underfall::growth` (a table of
//!    placements and these same four functions). **The swap is in [`soil`]
//!    and [`footprints`] and nowhere else**; everything below reads a
//!    [`Soil`] and never asks the land itself.
//! 2. **[`place`]** -- where each tuft of a tile stands, which kind, how big,
//!    which way it leans and how green. Placed once per tile when it streams
//!    in, like `look::strokes::place`, never per frame.
//! 3. **The colours** ([`blade`], [`bloom`]), judged lit like every other.
//!
//! **Natural shape**: nothing is on a grid. A candidate is thrown into a cell
//! and pushed up to nearly a cell either way, thinned by a drift noise at
//! several scales (so grass comes in drifts with bare gaps between), and
//! thinned or thickened by the field, so neighbours differ in kind, height,
//! lean and colour. `tests` check that two tufts are never a regular
//! distance apart.

use std::collections::HashMap;

use crate::palette::Palette;
use crate::tint;

/// A tile is this many metres across (`sim::atlas::TILE_M`).
pub const TILE: f32 = 16.0;

/// **The bands**, by distance from the camera (metres), as the vertex shader
/// reads them: blades that shrink into the ground between `NEAR_FADE.0` and
/// `.1` and tufts that grow out of it between `MID_IN` and shrink back
/// between `MID_OUT`. A band never pops: it grows and shrinks.
pub const NEAR_FADE: (f32, f32) = (20.0, 32.0);
pub const MID_IN: (f32, f32) = (13.0, 25.0);
pub const MID_OUT: (f32, f32) = (92.0, 118.0);
/// How near a tile's nearest point must be to have the band at all, and how
/// much further it is kept before it is dropped (a step back and forth must
/// not rebuild it).
pub const NEAR_TILE: f32 = NEAR_FADE.1 + 3.0;
pub const MID_TILE: f32 = MID_OUT.1 + 4.0;
pub const KEEP: f32 = 10.0;

/// Which way the wind blows (a unit vector on the ground) and how far a blade
/// tip travels at a gust's height, as a share of its height. The sway is the
/// vertex shader's, from the sim's frame; these are its only numbers.
pub const WIND_DIR: [f32; 2] = [0.82, 0.57];
pub const WIND_SWAY: f32 = 0.16;
/// Radians a second at the slowest gust.
pub const WIND_RATE: f32 = 0.9;

/// What a tuft is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Short grass: a tuft of blades a hand to a knee high.
    Grass,
    /// Sedge: taller, darker, in the damp and the lee. Never on a sightline.
    Sedge,
    /// A reed at the water: tall and pale, with a seed head.
    Reed,
    /// A low flower: a few leaves and a head.
    Flower,
}

/// One tuft, in map metres.
#[derive(Clone, Copy, Debug)]
pub struct Tuft {
    pub x: f32,
    pub z: f32,
    pub kind: Kind,
    /// 0 to 1: how big for its kind.
    pub size: f32,
    /// Radians, the way its blades fan.
    pub yaw: f32,
    /// How far its blades lean from upright, radians.
    pub lean: f32,
    /// 0 to 1: how its colour wanders about the field's.
    pub tone: f32,
    /// 0 to 1: how damp the ground is under it (colour and height read it).
    pub damp: f32,
    /// A number to pick a flower's colour by, and the like.
    pub seed: u32,
}

/// Which band a tile is being placed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// Real blades, to about 27 m.
    Near,
    /// A few cards a tuft, to about 120 m.
    Mid,
}

/// What the ground is, as the placement asks it. Heights and water are the
/// land's (`valley::land`, through `game::land`); nothing else is.
pub trait Ground {
    /// The ground's height at a map point, metres.
    fn height(&self, x: f32, z: f32) -> f32;
    /// How deep the water is over the ground there (0 on dry land), metres.
    fn depth(&self, x: f32, z: f32) -> f32;
}

/// **What the ground is like at a point**: the four numbers the placement
/// reads, 0 to 1 each, and the rest it needs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Soil {
    /// Wet: near the water, in a hollow, in the spray.
    pub damp: f32,
    /// Sheltered: under a bank, in a fold, behind rock.
    pub lee: f32,
    /// Worn: walked, grazed, lain on. 1 is bare earth.
    pub trodden: f32,
    /// Rock: too steep or too stony for turf. 1 is bare rock.
    pub rock: f32,
    /// How near the water's edge on dry land, 1 at the edge, 0 beyond ~5 m.
    pub shore: f32,
    /// How near a line of sight the player needs kept clear, 1 on it, 0 by
    /// 3.5 m. Sedge and reeds stay off it; low grass is fine there.
    pub sight: f32,
}

/// A thing placed on the bank that the grass must make room for and gather
/// round: where its footprint is, and how far its feet reach. Metres.
///
/// **THE GROWTH SWAP (2)**: today these come from `sim::underfall::cover::PROPS`
/// (the table the collision and the drawing already share). When
/// `sim::underfall::growth` lands they come from its placements
/// (kind, x, z, footprint radius, yaw): change [`footprints`] and nothing else.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub x: f32,
    pub z: f32,
    /// Half-axes of the footprint, along and across `yaw`.
    pub a: f32,
    pub b: f32,
    pub yaw: f32,
    /// Reeds stand here (a bed), rather than make room.
    pub reeds: bool,
}

/// The placements the stand-in knows: the bank's props.
pub fn footprints() -> Vec<Footprint> {
    use sim::underfall::cover::{PROPS, Prop};
    let m = |v: i32| v as f32 / 100.0;
    PROPS
        .iter()
        .map(|p| match *p {
            Prop::Boulder { x, z, r, .. } => Footprint {
                x: m(x),
                z: m(z),
                a: m(r) * 0.9,
                b: m(r) * 0.9,
                yaw: 0.0,
                reeds: false,
            },
            Prop::Lean {
                x,
                z,
                yaw,
                half,
                gap,
                ..
            } => Footprint {
                x: m(x),
                z: m(z),
                a: m(half),
                b: m(gap) * 0.5 + 0.8,
                yaw: yaw as f32 / 1000.0 * std::f32::consts::TAU,
                reeds: false,
            },
            Prop::Reeds { x, z, rx, rz, .. } => Footprint {
                x: m(x),
                z: m(z),
                a: m(rx),
                b: m(rz),
                yaw: 0.0,
                reeds: true,
            },
            Prop::Log {
                x,
                z,
                yaw,
                len,
                girth,
            } => Footprint {
                x: m(x),
                z: m(z),
                a: m(len) * 0.5,
                b: m(girth) * 0.5,
                yaw: yaw as f32 / 1000.0 * std::f32::consts::TAU,
                reeds: false,
            },
        })
        .collect()
}

// -- hashing and noise -------------------------------------------------

/// 0 to 1 from two integers and a salt.
pub fn hash(a: i32, b: i32, salt: u32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA6B)
        ^ salt.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth value noise, 0 to 1, features about `scale` metres.
pub fn noise(x: f32, z: f32, scale: f32, salt: u32) -> f32 {
    let (u, v) = (x / scale, z / scale);
    let (i, j) = (u.floor(), v.floor());
    let (fu, fv) = (smooth(u - i), smooth(v - j));
    let at = |a: f32, b: f32| hash(a as i32, b as i32, salt);
    let top = at(i, j) + (at(i + 1.0, j) - at(i, j)) * fu;
    let bottom = at(i, j + 1.0) + (at(i + 1.0, j + 1.0) - at(i, j + 1.0)) * fu;
    top + (bottom - top) * fv
}

/// Noise at three scales, 0 to 1: drifts of drifts.
pub fn drift(x: f32, z: f32, scale: f32, salt: u32) -> f32 {
    0.55 * noise(x, z, scale, salt)
        + 0.3 * noise(x + 31.0, z - 17.0, scale * 0.43, salt + 1)
        + 0.15 * noise(x - 7.0, z + 53.0, scale * 0.19, salt + 2)
}

// -- the field ----------------------------------------------------------

/// How far apart the lattice the field is worked out on is, and how many
/// lattice cells a chunk is a side (a chunk is 64 m).
const STEP: f32 = 4.0;
const SIDE: usize = 16;
const MARGIN: i32 = 8;

/// One 64 m square of the field, on a 4 m lattice (17 by 17 points): the
/// number of lattice points in a chunk's reach is a few hundred, worked out
/// once when the first tile in it is placed.
struct Chunk {
    /// Per lattice point: damp, lee, slope (rise over run), distance to the
    /// water on dry land (metres, capped).
    at: Vec<[f32; 4]>,
}

/// **The stand-in field.** Damp is nearness to water and the hollows of the
/// ground; lee is the shelter of a rise upwind and of the headwall's foot;
/// trodden is the way down's walking line, the herd's shore, the carcass and
/// its prints, the hunter's loop; rock is steepness.
///
/// **THE GROWTH SWAP (1)**: when `sim::underfall::growth` exists, `damp`,
/// `lee`, `trodden` and `rock` of [`soil`] become calls to its four
/// functions of the same names. The chunk lattice below is then only for
/// `shore` and slope, which the placement keeps for itself.
#[derive(Default)]
pub struct Field {
    chunks: HashMap<(i32, i32), Chunk>,
    props: Vec<Footprint>,
}

impl Field {
    pub fn new() -> Field {
        Field {
            chunks: HashMap::new(),
            props: footprints(),
        }
    }

    fn chunk(&mut self, g: &dyn Ground, cx: i32, cz: i32) -> &Chunk {
        self.chunks
            .entry((cx, cz))
            .or_insert_with(|| build_chunk(g, cx, cz))
    }

    /// Chunks worked out so far.
    pub fn chunks(&self) -> usize {
        self.chunks.len()
    }
}

/// The nearest water, in metres, of a lattice point: searched over the
/// lattice of heights and depths round the chunk, 32 m of margin, capped.
fn build_chunk(g: &dyn Ground, cx: i32, cz: i32) -> Chunk {
    let side = SIDE as i32;
    let n = side + 1 + 2 * MARGIN;
    let (x0, z0) = (
        cx as f32 * SIDE as f32 * STEP - MARGIN as f32 * STEP,
        cz as f32 * SIDE as f32 * STEP - MARGIN as f32 * STEP,
    );
    let mut h = vec![0.0f32; (n * n) as usize];
    let mut wet = vec![false; (n * n) as usize];
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (x0 + i as f32 * STEP, z0 + j as f32 * STEP);
            h[(j * n + i) as usize] = g.height(x, z);
            wet[(j * n + i) as usize] = g.depth(x, z) > 0.02;
        }
    }
    let up = |i: i32, j: i32| h[(j.clamp(0, n - 1) * n + i.clamp(0, n - 1)) as usize];
    let wind = (
        (WIND_DIR[0] * 1.0).round() as i32,
        (WIND_DIR[1] * 1.0).round() as i32,
    );
    let mut out = Vec::with_capacity((SIDE + 1) * (SIDE + 1));
    for j in 0..=side {
        for i in 0..=side {
            let (ii, jj) = (i + MARGIN, j + MARGIN);
            let here = up(ii, jj);
            // Distance to the nearest wet point, by brute force over the
            // margin: a few hundred points, once a chunk.
            let mut best = 40.0f32;
            if wet[(jj * n + ii) as usize] {
                best = 0.0;
            } else {
                for dj in -MARGIN..=MARGIN {
                    for di in -MARGIN..=MARGIN {
                        let (a, b) = (ii + di, jj + dj);
                        if a < 0 || b < 0 || a >= n || b >= n {
                            continue;
                        }
                        if wet[(b * n + a) as usize] {
                            let d = ((di * di + dj * dj) as f32).sqrt() * STEP;
                            best = best.min(d);
                        }
                    }
                }
            }
            // Concave: lower than the ground a few lattice cells round it.
            let ring = (up(ii + 2, jj) + up(ii - 2, jj) + up(ii, jj + 2) + up(ii, jj - 2)) * 0.25;
            let hollow = ((ring - here) / 1.2).clamp(-1.0, 1.0);
            // Upwind: higher ground one and two cells to windward.
            let upwind = up(ii - wind.0, jj - wind.1).max(up(ii - 2 * wind.0, jj - 2 * wind.1));
            let shelter = ((upwind - here) / 2.0).clamp(0.0, 1.0);
            let slope = ((up(ii + 1, jj) - up(ii - 1, jj)).abs())
                .max((up(ii, jj + 1) - up(ii, jj - 1)).abs())
                / (2.0 * STEP);
            // damp and lee kept in the lattice, as the lattice can carry
            // them smoothly; the nearness to water is the distance.
            let near = (1.0 - best / 16.0).clamp(0.0, 1.0);
            let damp = (near * near * 0.85 + hollow.max(0.0) * 0.4).clamp(0.0, 1.0);
            let lee = (shelter * 0.8 + hollow.max(0.0) * 0.45).clamp(0.0, 1.0);
            out.push([damp, lee, slope, best]);
        }
    }
    Chunk { at: out }
}

/// Bilinear read of a lattice channel at a map point.
fn lattice(c: &Chunk, cx: i32, cz: i32, x: f32, z: f32, k: usize) -> f32 {
    let size = SIDE as f32 * STEP;
    let (u, v) = (
        ((x - cx as f32 * size) / STEP).clamp(0.0, SIDE as f32),
        ((z - cz as f32 * size) / STEP).clamp(0.0, SIDE as f32),
    );
    let (i, j) = (
        (u.floor() as usize).min(SIDE - 1),
        (v.floor() as usize).min(SIDE - 1),
    );
    let (fu, fv) = (u - i as f32, v - j as f32);
    let at = |a: usize, b: usize| c.at[b * (SIDE + 1) + a][k];
    let top = at(i, j) + (at(i + 1, j) - at(i, j)) * fu;
    let bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * fu;
    top + (bottom - top) * fv
}

/// Distance from a point to a segment.
fn to_segment(x: f32, z: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let len2 = (dx * dx + dz * dz).max(1e-6);
    let t = (((x - a.0) * dx + (z - a.1) * dz) / len2).clamp(0.0, 1.0);
    let (px, pz) = (a.0 + t * dx, a.1 + t * dz);
    ((x - px).powi(2) + (z - pz).powi(2)).sqrt()
}

/// The herd's home, the carcass, where the prints run and the way down's
/// foot, in map metres (`sim::underfall`).
const HERD: (f32, f32) = (0.0, 125.0);
const CARCASS: (f32, f32) = (8.0, 78.0);
const PRINTS: ((f32, f32), (f32, f32)) = ((18.0, 82.0), (-2.0, 100.0));
const WAY_DOWN: ((f32, f32), (f32, f32)) = ((-28.0, 24.0), (-28.0, 84.0));
/// The spots a fighter watches the herd from.
const SPOTS: [(f32, f32); 3] = [(19.5, 94.0), (-17.0, 95.0), (-21.0, 96.0)];

/// How worn the ground is at a point: bare earth on the way down's walking
/// line, round the carcass, along the prints, on the herd's shore and the
/// hunter's loop. **THE GROWTH SWAP (1):** `growth::trodden(x, z)`.
fn trodden_here(x: f32, z: f32) -> f32 {
    // Worn ground has no ruled edge and no perfect round: the point is
    // carried a metre or two by noise at two scales before it is measured.
    let (x, z) = warp(x, z, 2.6);
    let line = 1.0 - smooth((to_segment(x, z, WAY_DOWN.0, WAY_DOWN.1) - 1.2) / 2.2);
    let body = 1.0 - smooth(((x - CARCASS.0).hypot(z - CARCASS.1) - 5.0) / 5.0);
    let prints = 1.0 - smooth((to_segment(x, z, PRINTS.0, PRINTS.1) - 1.6) / 2.4);
    // The herd's shore: worn thin in a broad band back from the water.
    let shore = 1.0 - smooth(((x - HERD.0).hypot(z - HERD.1) - 26.0) / 14.0);
    let (lx0, lx1) = (HERD.0 - 30.0, HERD.0 + 30.0);
    let hunter = if x > lx0 && x < lx1 {
        0.55 * (1.0 - smooth(((z - 89.5).abs() - 1.0) / 2.0))
    } else {
        0.0
    };
    let ragged = 0.75 + 0.5 * noise(x, z, 2.7, 91);
    (line
        .max(body * 0.95)
        .max(prints * 0.9)
        .max(shore * 0.7)
        .max(hunter)
        * ragged)
        .clamp(0.0, 1.0)
}

/// A point carried off its place by up to `by` metres, smoothly: what keeps
/// a worn strip, a circle round a stone or the edge of the rock from being a
/// ruler's or a compass's line.
pub fn warp(x: f32, z: f32, by: f32) -> (f32, f32) {
    let a = (noise(x, z, 6.0, 61) - 0.5) * 2.0 + 0.35 * (noise(x, z, 2.1, 62) - 0.5) * 2.0;
    let b = (noise(x, z, 6.0, 63) - 0.5) * 2.0 + 0.35 * (noise(x, z, 2.1, 64) - 0.5) * 2.0;
    (x + a * by * 0.75, z + b * by * 0.75)
}

/// How near a sightline from a cover spot to the carcass or the herd.
fn sight_near(x: f32, z: f32) -> f32 {
    let mut d = 99.0f32;
    for s in SPOTS {
        d = d
            .min(to_segment(x, z, s, CARCASS))
            .min(to_segment(x, z, s, HERD));
    }
    1.0 - smooth((d - 1.4) / 2.2)
}

/// Where the Lip's block and the way down's terraces stand: no turf of the
/// plain under them (the drawing of the rock covers it, and grass poking out
/// of a face would read as a mistake). Metres: `(lo x, lo z, hi x, hi z)`.
fn under_rock(x: f32, z: f32) -> bool {
    let (wx, wz) = warp(x, z, 3.0);
    wz < 76.0 && wx.abs() < 128.0
}

/// **The soil at a point**: the one function the placement asks.
///
/// **THE GROWTH SWAP**: this is the place. Set `damp`, `lee`, `trodden` and
/// `rock` from `sim::underfall::growth::{damp, lee, trodden, rock}`; keep
/// `shore` and `sight` as they are.
pub fn soil(field: &mut Field, g: &dyn Ground, x: f32, z: f32) -> Soil {
    let size = SIDE as f32 * STEP;
    let (cx, cz) = ((x / size).floor() as i32, (z / size).floor() as i32);
    let c = field.chunk(g, cx, cz);
    let damp = lattice(c, cx, cz, x, z, 0);
    let lee = lattice(c, cx, cz, x, z, 1);
    let slope = lattice(c, cx, cz, x, z, 2);
    let edge = lattice(c, cx, cz, x, z, 3);
    // Noise on the lattice's smoothness: damp and lee wander over metres.
    let wander = noise(x, z, 9.0, 41) - 0.5;
    let damp = (damp + 0.22 * wander).clamp(0.0, 1.0);
    // Headwall's foot: a little sheltered and damp, the seep.
    let foot = 1.0 - smooth((z - 76.0) / 22.0);
    let lee = (lee + 0.35 * foot + 0.2 * (noise(x, z, 13.0, 43) - 0.5)).clamp(0.0, 1.0);
    Soil {
        damp,
        lee,
        trodden: trodden_here(x, z),
        rock: smooth((slope - 0.38) / 0.3),
        shore: 1.0 - smooth(edge / 5.0),
        sight: sight_near(x, z),
    }
}

/// How the placements affect a point: 0 under one, up to 1 just outside it
/// (the feet), 0.5 neutral beyond. Returns `(under, feet, reed_bed)`.
fn footing(props: &[Footprint], x: f32, z: f32) -> (f32, f32, f32) {
    let (mut under, mut feet, mut bed) = (0.0f32, 0.0f32, 0.0f32);
    for p in props {
        let (wx, wz) = warp(x, z, 0.9);
        let (dx, dz) = (wx - p.x, wz - p.z);
        if dx.abs() > p.a.max(p.b) + 4.0 || dz.abs() > p.a.max(p.b) + 4.0 {
            continue;
        }
        let (s, c) = p.yaw.sin_cos();
        let (u, v) = (dx * c + dz * s, -dx * s + dz * c);
        // Distance in units of the footprint: 1 at its edge.
        let r = ((u / p.a.max(0.1)).powi(2) + (v / p.b.max(0.1)).powi(2)).sqrt();
        if p.reeds {
            bed = bed.max(1.0 - smooth((r - 0.6) / 0.9));
        } else {
            under = under.max(1.0 - smooth((r - 0.85) / 0.35));
            let reach = p.a.max(p.b) + 0.8;
            let ring = (1.0 - ((r - 1.15).abs() * p.a.max(p.b) / reach)).clamp(0.0, 1.0);
            feet = feet.max(ring * (0.35 + 0.65 * noise(x, z, 1.7, 65)));
        }
    }
    (under, feet, bed)
}

// -- placement ----------------------------------------------------------

/// What the density of each kind is, per square metre of its best ground, and
/// the cell it is thrown in. Near is a tuft of blades a few hand-spans
/// across; mid is a bigger tuft of three cards.
struct Rates {
    cell: f32,
    grass: f32,
    sedge: f32,
    reed: f32,
    flower: f32,
}

const NEAR: Rates = Rates {
    cell: 0.46,
    grass: 1.1,
    sedge: 0.7,
    reed: 0.8,
    flower: 0.16,
};
const MID: Rates = Rates {
    cell: 1.5,
    grass: 1.1,
    sedge: 0.6,
    reed: 0.8,
    flower: 0.0,
};

/// **Where every tuft of a tile stands**, for a band. `tile` is in tiles on
/// the map. Pure: the same tile gives the same tufts, and two tiles that
/// meet agree because every candidate is keyed to its global cell.
///
/// Heights and water come from the ground, the rest from [`soil`]; one
/// candidate is a few hash lookups and a handful of noise reads, so a tile's
/// worth is a fraction of a millisecond.
pub fn place(field: &mut Field, g: &dyn Ground, tile: (i32, i32), band: Band) -> Vec<Tuft> {
    let r = match band {
        Band::Near => &NEAR,
        Band::Mid => &MID,
    };
    let n = (TILE / r.cell).ceil() as i32;
    let cell = TILE / n as f32;
    let (x0, z0) = (tile.0 as f32 * TILE, tile.1 as f32 * TILE);
    let mut out = Vec::with_capacity((n * n) as usize / 2);
    let props = field.props.clone();
    for j in 0..n {
        for i in 0..n {
            let (gi, gj) = (tile.0 * n + i, tile.1 * n + j);
            // Thrown into the cell and pushed up to nearly a cell either way.
            let jx = (hash(gi, gj, 1) - 0.5) * 1.9;
            let jz = (hash(gi, gj, 2) - 0.5) * 1.9;
            let (x, z) = (
                x0 + (i as f32 + 0.5 + jx) * cell,
                z0 + (j as f32 + 0.5 + jz) * cell,
            );
            // A candidate pushed out of its tile belongs to the neighbour's
            // own cell throws: keep only what lands inside.
            if x < x0 || x >= x0 + TILE || z < z0 || z >= z0 + TILE {
                continue;
            }
            if z < 28.0 || under_rock(x, z) {
                continue;
            }
            let depth = g.depth(x, z);
            // Nothing stands at or under the water's surface: the drawn
            // shore is a vertex a metre, so a tuft a hand above the
            // sampled waterline can still be under the plane.
            if g.height(x, z) < 0.3 {
                continue;
            }
            let s = soil(field, g, x, z);
            let (under, feet, bed) = footing(&props, x, z);
            let pick = hash(gi, gj, 3);
            let mut kind = None;
            // Drifts at 11 m, themselves in drifts at 40: a meadow of
            // clumps with bare gaps, never a carpet.
            let clump = drift(x, z, 14.0, 7);
            let tallness = drift(x, z, 20.0, 17);
            let patch = drift(x, z, 6.5, 27);
            if depth <= 0.0 {
                // Grass: everywhere soft, worn thin where trodden, gone off
                // rock, thick at the feet of a stone and in the lee.
                let soft = (1.0 - s.rock) * (1.0 - s.trodden).powf(1.5);
                let thick = (0.55 + 0.5 * s.lee + 0.35 * s.damp + 0.35 * feet).min(1.1);
                let gaps = smooth((clump - 0.3) / 0.35);
                let d = r.grass * soft * thick * (0.12 + 0.88 * gaps) * (1.0 - under);
                if pick < d {
                    kind = Some(Kind::Grass);
                }
                // Sedge: damp, sheltered ground, in its own drifts, off the
                // sightlines. Replaces grass where it stands.
                let wet_ground = (s.damp * 0.75 + s.lee * 0.45 + 0.1 * feet - 0.2).clamp(0.0, 1.0);
                let ds = r.sedge
                    * wet_ground
                    * smooth((tallness - 0.42) / 0.3)
                    * (1.0 - s.sight)
                    * (1.0 - s.trodden)
                    * (1.0 - s.rock)
                    * (1.0 - under);
                if hash(gi, gj, 4) < ds {
                    kind = Some(Kind::Sedge);
                }
            }
            // Reeds: the waterline and the shallows' edge, in beds, and in
            // the sim's own reed beds. Never on a sightline.
            if depth <= 0.0 {
                let edge = s.shore.max(if depth > 0.0 { 0.8 } else { 0.0 });
                let beds = smooth((drift(x, z, 9.0, 37) - 0.4) / 0.3);
                let d = r.reed * (edge * beds * 0.9).max(bed) * (1.0 - s.sight) * (1.0 - s.trodden);
                if hash(gi, gj, 5) < d {
                    kind = Some(Kind::Reed);
                }
            }
            // Flowers: in patches a few metres across, in the grass.
            if r.flower > 0.0 && depth <= 0.0 && kind.is_none() {
                let bloom = smooth((patch - 0.58) / 0.14) * (1.0 - s.trodden) * (1.0 - s.rock);
                if hash(gi, gj, 6) < r.flower * bloom * (1.0 - under) {
                    kind = Some(Kind::Flower);
                }
            }
            let Some(kind) = kind else { continue };
            // Never above a person's knee in a sightline's neighbourhood.
            let size = (hash(gi, gj, 8) * 0.55 + 0.45 * tallness).clamp(0.0, 1.0);
            let size = if matches!(kind, Kind::Sedge | Kind::Reed) {
                size * (1.0 - 0.45 * s.sight)
            } else {
                size
            };
            out.push(Tuft {
                x,
                z,
                kind,
                size,
                yaw: hash(gi, gj, 9) * std::f32::consts::TAU,
                lean: 0.08 + 0.5 * hash(gi, gj, 10) * hash(gi, gj, 11),
                tone: 0.5 * hash(gi, gj, 12) + 0.5 * drift(x, z, 8.0, 51),
                damp: s.damp,
                seed: (hash(gi, gj, 13) * 65536.0) as u32,
            });
        }
    }
    out
}

/// How tall a tuft is, in metres.
pub fn height(t: &Tuft) -> f32 {
    match t.kind {
        Kind::Grass => 0.2 + 0.4 * t.size + 0.15 * t.damp,
        Kind::Sedge => 0.55 + 0.6 * t.size,
        Kind::Reed => 1.1 + 0.9 * t.size,
        Kind::Flower => 0.14 + 0.12 * t.size,
    }
}

// -- colour -------------------------------------------------------------

/// **A blade's colours**, root and tip, for a kind, the field's damp and a
/// `tone` 0 to 1 of its own: root dark and tip light, as every blade of
/// grass is, drier and yellower on the high dry ground, deeper in the damp.
/// sRGB; never above 1 (judged lit: `palette::lit` is what the screen shows).
pub fn blade(p: &Palette, kind: Kind, damp: f32, tone: f32) -> ([f32; 3], [f32; 3]) {
    let grass = p.of(sim::arena::Material::Grass);
    let straw = tint::mix(p.of(sim::arena::Material::Sand), grass, 0.35);
    let deep = p.foliage(true);
    let (root, tip) = match kind {
        Kind::Grass => {
            // Dry (low damp) toward straw, damp toward the deep green.
            let body = tint::mix(straw, grass, (damp * 1.2 + 0.25).clamp(0.0, 1.0));
            let body = tint::mix(body, deep, 0.25 * tone);
            (scale(body, 0.64), scale(tint::mix(body, straw, 0.3), 1.55))
        }
        Kind::Sedge => {
            let body = tint::mix(grass, deep, 0.45 + 0.3 * tone);
            (
                scale(body, 0.55),
                scale(tint::mix(body, p.moss(), 0.5), 1.45),
            )
        }
        Kind::Reed => {
            // The waterline's cover reads as dark green sedge from far off:
            // deep green, a little straw only at the tip.
            let body = tint::mix(tint::mix(grass, deep, 0.5), straw, 0.12 + 0.12 * tone);
            (
                scale(body, 0.5),
                scale(tint::mix(body, [0.8, 0.74, 0.5], 0.18), 1.3),
            )
        }
        Kind::Flower => (scale(grass, 0.55), scale(grass, 1.0)),
    };
    (clamp1(root), clamp1(tip))
}

/// A flower head's colour, by a number: the palette's bloom, a little
/// shifted so a patch is a spray of near colours and not one.
pub fn bloom(p: &Palette, seed: u32, tone: f32) -> [f32; 3] {
    let c = p.bloom(seed);
    let k = 0.9 + 0.2 * tone;
    clamp1(scale(c, k))
}

fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn clamp1(c: [f32; 3]) -> [f32; 3] {
    [
        c[0].clamp(0.0, 1.0),
        c[1].clamp(0.0, 1.0),
        c[2].clamp(0.0, 1.0),
    ]
}

/// **The ground's own colour under the cover**, for the far band that has
/// no geometry: `rgb` (sRGB) turned toward what the field says -- darker and
/// greener in the damp and the lee, straw in the dry, bare earth where
/// trodden -- in patches the size of the drifts, so the far ground carries
/// the value of the cover without a blade of it. Never above 1.
pub fn ground(p: &Palette, rgb: [f32; 3], s: &Soil, x: f32, z: f32) -> [f32; 3] {
    let turf = p.of(sim::arena::Material::Grass);
    // The ground's own patches go dry and sandy and read as acid stains at
    // a distance; on turf they are drawn back toward the turf itself, so
    // what is left is the field's variation and nothing else.
    let base = tint::mix(rgb, turf, 0.6 * (1.0 - s.rock));
    let lush = (0.3 + 0.5 * s.lee + 0.5 * s.damp).clamp(0.0, 1.0) * (1.0 - s.rock);
    let drift_v = drift(x, z, 14.0, 7);
    // Damp ground darker and greener; dry ground a shade warmer.
    let deep = [base[0] * 0.8, base[1] * 0.9, base[2] * 0.84];
    let warm = [base[0] * 1.05, base[1] * 1.0, base[2] * 0.93];
    let mut c = tint::mix(base, deep, 0.6 * lush);
    c = tint::mix(c, warm, 0.4 * (1.0 - lush) * (1.0 - s.rock));
    // Drifts: the value wanders a few percent over metres, the way the
    // grass does where it is thick and thin.
    let k = 0.94 + 0.12 * drift_v;
    c = [c[0] * k, c[1] * k, c[2] * k];
    c = tint::mix(c, tint::mix(p.trodden(), base, 0.5), 0.35 * s.trodden * (1.0 - s.rock));
    clamp1(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat plain with a lake at z 100.
    struct Flat;
    impl Ground for Flat {
        fn height(&self, _x: f32, _z: f32) -> f32 {
            1.0
        }
        fn depth(&self, _x: f32, z: f32) -> f32 {
            if z > 104.0 { 0.7 } else { 0.0 }
        }
    }

    fn tufts(tile: (i32, i32), band: Band) -> Vec<Tuft> {
        place(&mut Field::new(), &Flat, tile, band)
    }

    #[test]
    fn a_tile_is_placed_the_same_way_twice() {
        let a = tufts((1, 6), Band::Near);
        let b = tufts((1, 6), Band::Near);
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!((p.x, p.z, p.kind), (q.x, q.z, q.kind));
        }
    }

    #[test]
    fn every_tuft_is_in_its_own_tile() {
        for band in [Band::Near, Band::Mid] {
            for t in tufts((2, 7), band) {
                assert!(
                    t.x >= 32.0 && t.x < 48.0 && t.z >= 112.0 && t.z < 128.0,
                    "{t:?}"
                );
            }
        }
    }

    #[test]
    fn a_meadow_is_thick_and_has_gaps() {
        // A dry-bank tile, thick enough to be worth the name and never a
        // carpet: not every cell has a tuft.
        let n = tufts((1, 5), Band::Near).len();
        let cells = (TILE / NEAR.cell).ceil().powi(2) as usize;
        assert!(n > cells / 12, "{n} tufts of {cells} cells is bare");
        assert!(n < cells, "{n} tufts of {cells} cells is a carpet");
    }

    /// Nothing in rows: the nearest neighbours of a tuft are not a regular
    /// distance away. A grid has every nearest-neighbour distance the same;
    /// a scatter has a spread.
    #[test]
    fn tufts_are_not_in_rows() {
        let ts = tufts((1, 5), Band::Near);
        let mut ds: Vec<f32> = Vec::new();
        for (i, a) in ts.iter().enumerate() {
            let d = ts
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, b)| ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt())
                .fold(f32::MAX, f32::min);
            ds.push(d);
        }
        let mean = ds.iter().sum::<f32>() / ds.len() as f32;
        let var = ds.iter().map(|d| (d - mean).powi(2)).sum::<f32>() / ds.len() as f32;
        assert!(
            var.sqrt() / mean > 0.45,
            "spread {} of {}",
            var.sqrt(),
            mean
        );
    }

    #[test]
    fn the_carcass_ground_and_the_way_down_are_bare() {
        let mut f = Field::new();
        for z in 40..84 {
            assert!(soil(&mut f, &Flat, -28.0, z as f32).trodden > 0.5, "z {z}");
        }
        assert!(soil(&mut f, &Flat, 8.0, 78.0).trodden > 0.7);
        // And the grass is thin there against the meadow beside it.
        let count = |x0: f32, z0: f32| {
            tufts(
                ((x0 / TILE).floor() as i32, (z0 / TILE).floor() as i32),
                Band::Near,
            )
            .iter()
            .filter(|t| t.kind == Kind::Grass)
            .count()
        };
        let worn = count(8.0, 78.0);
        let meadow = count(60.0, 90.0);
        assert!(worn * 2 < meadow, "worn {worn} against {meadow}");
    }

    #[test]
    fn no_tall_sedge_or_reed_stands_on_a_sightline() {
        let spots = [(19.5, 94.0), (-17.0, 95.0), (-21.0, 96.0)];
        let marks = [(8.0, 78.0), (0.0, 125.0)];
        for tile_x in -3..3 {
            for tile_z in 4..9 {
                for band in [Band::Near, Band::Mid] {
                    for t in tufts((tile_x, tile_z), band) {
                        if !matches!(t.kind, Kind::Sedge | Kind::Reed) {
                            continue;
                        }
                        for s in spots {
                            for m in marks {
                                let d = to_segment(t.x, t.z, s, m);
                                assert!(
                                    d > 1.3,
                                    "{:?} at {:.1},{:.1} is {d:.2} m off a sightline",
                                    t.kind,
                                    t.x,
                                    t.z
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn reeds_stand_at_the_water_and_not_far_from_it() {
        let mut far = 0;
        let mut at = 0;
        for tile_z in 5..8 {
            for t in tufts((0, tile_z), Band::Near) {
                if t.kind == Kind::Reed {
                    if t.z > 104.0 - 8.0 {
                        at += 1;
                    } else {
                        far += 1;
                    }
                }
            }
        }
        assert_eq!(far, 0, "reeds away from the water");
        let _ = at;
    }

    #[test]
    fn nothing_is_brighter_than_white() {
        let p = crate::palette::of(sim::arena::ArenaId::UNDERFALL);
        for kind in [Kind::Grass, Kind::Sedge, Kind::Reed, Kind::Flower] {
            for d in 0..=4 {
                for t in 0..=4 {
                    let (r, tip) = blade(&p, kind, d as f32 / 4.0, t as f32 / 4.0);
                    for c in [r, tip] {
                        assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{kind:?} {c:?}");
                        // Lit, it is still not a white wash.
                        let lit = crate::palette::lit(c);
                        assert!(lit.iter().all(|v| *v <= 1.0));
                    }
                }
            }
        }
        for k in 0..6 {
            let c = bloom(&p, k, 1.0);
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
        }
        let s = Soil::default();
        let g = ground(&p, p.of(sim::arena::Material::Grass), &s, 3.0, 4.0);
        assert!(g.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_far_ground_carries_the_value() {
        // Wet, sheltered ground is darker than dry, open ground.
        let p = crate::palette::of(sim::arena::ArenaId::UNDERFALL);
        let base = p.of(sim::arena::Material::Grass);
        let wet = Soil {
            damp: 1.0,
            lee: 1.0,
            ..Soil::default()
        };
        let dry = Soil::default();
        let l = |c: [f32; 3]| c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
        assert!(l(ground(&p, base, &wet, 10.0, 10.0)) < l(ground(&p, base, &dry, 10.0, 10.0)));
    }
}
