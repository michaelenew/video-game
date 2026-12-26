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
/// reads them: blades are drawn between `NEAR_FADE.0` and `.1` by a distance
/// of their own tuft's, from its hash, and tufts come in between `MID_IN` and
/// go out between `MID_OUT` the same way. **No tuft is ever drawn at any size
/// but its own** (the owner, 2026-12-16): the band thins; nothing shrinks.
/// [`SHRINK`] brings back the old way.
/// **How a band hands over**: `false` thins it by a hashed distance a tuft,
/// each drawn whole or not at all (the Underfall's rule: "plants that visibly
/// shrink and regrow as you walk into range are wrong"); `true` sinks the
/// blades into the ground over the band, which a more magical place may want.
/// `cover.wgsl`'s `SHRINK` is held to this by a test.
pub const SHRINK: bool = false;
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

/// The darker middle of a flower's head of this colour.
pub fn heart(head: [f32; 3]) -> [f32; 3] {
    [head[0] * 0.62, head[1] * 0.45, head[2] * 0.34]
}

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
    /// A clover-like rosette: leaves lying round a point, close to the
    /// ground, in mats where the ground is soft and damp enough.
    Clover,
    /// A dry stalk with a seed head, over the grass.
    SeedHead,
    /// Fallen leaves, flat on the ground, under a tree's crown.
    Litter,
    /// A cushion of moss, at the foot of a stone or a trunk, in the lee.
    Moss,
    /// A pebble, at the waterline.
    Pebble,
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
    /// Real blades, to about 32 m.
    Near,
    /// **Dense**, for a tile within about 14 m of the camera: mats of
    /// single-triangle blades in bigger clumps close over the ground, with
    /// the low plants, litter, moss and pebbles among them.
    Dense,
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
}

/// A thing the grass makes room for and gathers round: where its footprint
/// is, and how far its feet reach. Metres.
///
/// **THE GROWTH SWAP (2), done**: these are `sim::underfall::growth::table()`'s
/// trees, boulders, logs and bushes (centimetres in, metres out). Reeds,
/// sedge, scree and deadwood are the table's to draw; the grass leaves
/// them be.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub x: f32,
    pub z: f32,
    /// Half-axes of the footprint, along and across `yaw`.
    pub a: f32,
    pub b: f32,
    pub yaw: f32,
    /// How far a tree's crown spreads from its trunk (0 for the rest): the
    /// leaf litter and the moss lie within it.
    pub crown: f32,
}

/// The placements the grass reads: the growth table's, as footprints.
pub fn footprints() -> Vec<Footprint> {
    use sim::underfall::growth::{Kind as G, table};
    let m = |v: i32| v as f32 / 100.0;
    table()
        .iter()
        .filter_map(|p| {
            let yaw = p.yaw as f32 / 65536.0 * std::f32::consts::TAU;
            let (a, b) = match p.kind {
                G::Tree => (m(p.r) * 0.6, m(p.r) * 0.6),
                G::Boulder | G::Bush => (m(p.r) * 0.9, m(p.r) * 0.9),
                // A log's `r` is half its length and `h` its girth.
                G::Log => (m(p.r), m(p.h) * 0.5),
                _ => return None,
            };
            let crown = if p.kind == G::Tree {
                m(p.h) * if p.variant == 1 { 0.2 } else { 0.27 }
            } else {
                0.0
            };
            Some(Footprint {
                x: m(p.x),
                z: m(p.z),
                a,
                b,
                yaw,
                crown,
            })
        })
        .collect()
}

// -- worn ground --------------------------------------------------------

/// **Ground an animal has worn round a mark** (`sim::breed::marks`,
/// `docs/world/creatures/marks.md`): a den's trodden floor, and the run that
/// leads off it toward where it feeds. The cover is cleared off it where it is
/// placed, and the ground there takes the colour of earth.
#[derive(Clone, Copy, Debug)]
pub struct Worn {
    /// The mouth, metres.
    pub x: f32,
    pub z: f32,
    /// Radians, the way the mouth opens.
    pub yaw: f32,
    /// How wide the mouth is, metres.
    pub width: f32,
    /// The row of the kind that leaves it.
    pub row: u8,
    /// Whether the mark is old: the grass is coming back.
    pub cold: bool,
}

/// How long the run off a fresh mouth is, metres.
const RUN: f32 = 6.0;

/// How hard an old mark's floor is still worn, of a fresh one's 1.
const COLD_WEAR: f32 = 0.4;

impl Worn {
    /// The floor's half-sizes: across, ahead of the mouth, behind it.
    fn reach(&self) -> (f32, f32, f32) {
        let w = self.width;
        let k = if self.cold { 0.7 } else { 1.0 };
        (
            (1.4 * w).max(1.5) * k,
            (2.0 * w).max(2.4) * k,
            (1.3 * w).max(1.3) * k,
        )
    }

    /// The furthest from the mouth it can wear anything, metres.
    pub fn far(&self) -> f32 {
        let (side, ahead, behind) = self.reach();
        side.max(ahead).max(behind).max(RUN) * 1.5 + 1.0
    }

    /// **How worn the ground is at a point**, 0 (untouched, and exactly so)
    /// to 1 (bare). The margin is uneven: two sizes of noise on the reach.
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.x, z - self.z);
        let far = self.far();
        if dx.abs() > far || dz.abs() > far {
            return 0.0;
        }
        let (s, c) = self.yaw.sin_cos();
        // Along the way out, and across it.
        let (a, b) = (dx * c + dz * s, -dx * s + dz * c);
        let (side, ahead, behind) = self.reach();
        let ragged =
            1.0 + 0.7 * (noise(x, z, 1.3, 131) - 0.5) + 0.4 * (noise(x, z, 0.45, 137) - 0.5);
        let r = (b / side).hypot(a / if a > 0.0 { ahead } else { behind }) / ragged;
        let mut worn = 1.0 - smooth((r - 0.7) / 0.5);
        // The run: narrow, wavering, thinning to nothing at its far end. An
        // old mark has lost it.
        if !self.cold && a > 0.0 && a < RUN {
            let t = a / RUN;
            let off = (b - (a * 1.1 + self.row as f32).sin() * 0.4 * t).abs();
            let half = 0.5 - 0.2 * t + 0.25 * (noise(x, z, 0.6, 139) - 0.5);
            let run = (1.0 - smooth((off - half * 0.5) / half)) * (1.0 - smooth((t - 0.6) / 0.4));
            worn = worn.max(run * 0.92);
        }
        if self.cold { worn * COLD_WEAR } else { worn }
    }
}

/// The Underfall's marks, as worn ground: every one fresh but the relicts.
pub fn worn_ground() -> Vec<Worn> {
    sim::breed::marks::underfall()
        .map(|m| Worn {
            x: m.x as f32 / 100.0,
            z: m.z as f32 / 100.0,
            yaw: m.yaw as f32 / 65536.0 * std::f32::consts::TAU,
            width: m.width as f32 / 100.0,
            row: m.row,
            cold: !m.lives,
        })
        .collect()
}

/// **The earth of a worn patch**: trodden, dry at the top, and warm against
/// the turf round it.
pub fn worn_earth(p: &Palette) -> [f32; 3] {
    tint::mix(p.soil(), [0.74, 0.46, 0.18], 0.8)
}

/// **The spoil thrown out of a den**: turned earth, darker than the floor it
/// lies on and warmer than the turf.
pub fn spoil(p: &Palette) -> [f32; 3] {
    tint::mix(p.soil(), [0.66, 0.36, 0.13], 0.8)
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

/// **The field**: the growth table's own damp, lee, trodden and rock
/// ([`soil`]), and the footprints of what it places, in 8 m cells so a point
/// asks only its neighbours.
///
/// **THE GROWTH SWAP (1), done**: `soil` is `sim::underfall::growth`'s
/// `damp`, `lee`, `trodden` and `rock`, each `0..=1000` in map centimetres,
/// read here as `0..1` at metres.
#[derive(Default)]
pub struct Field {
    cells: HashMap<(i32, i32), Vec<Footprint>>,
    /// The ground the marks have worn: a handful, read at every candidate.
    worn: Vec<Worn>,
}

/// How wide a bucket of footprints is, metres.
const CELL: f32 = 8.0;

impl Field {
    pub fn new() -> Field {
        let mut cells: HashMap<(i32, i32), Vec<Footprint>> = HashMap::new();
        for f in footprints() {
            let k = ((f.x / CELL).floor() as i32, (f.z / CELL).floor() as i32);
            cells.entry(k).or_default().push(f);
        }
        Field {
            cells,
            worn: worn_ground(),
        }
    }

    /// How worn a point is by the marks round it, 0 to 1.
    pub fn worn(&self, x: f32, z: f32) -> f32 {
        self.worn.iter().fold(0.0, |m, w| m.max(w.at(x, z)))
    }

    /// The worn patches.
    pub fn patches(&self) -> &[Worn] {
        &self.worn
    }

    /// **A kind killed in this match leaves its mark cold** (`slain` is the
    /// pool's bits): the patch shrinks and grass comes back. True if anything
    /// changed, so that what was built over it can be built again.
    pub fn cool(&mut self, slain: u64) -> bool {
        let mut changed = false;
        for (w, m) in self.worn.iter_mut().zip(sim::breed::marks::underfall()) {
            let cold = !m.lives || (w.row < 64 && (slain >> w.row) & 1 == 1);
            changed |= cold != w.cold;
            w.cold = cold;
        }
        changed
    }

    /// Buckets of footprints held.
    pub fn chunks(&self) -> usize {
        self.cells.len()
    }

    /// The footprints in this point's bucket and the eight round it.
    fn near(&self, x: f32, z: f32) -> impl Iterator<Item = &Footprint> {
        let (cx, cz) = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
        (-1..=1).flat_map(move |dz| {
            (-1..=1).flat_map(move |dx| {
                self.cells
                    .get(&(cx + dx, cz + dz))
                    .into_iter()
                    .flat_map(|v| v.iter())
            })
        })
    }
}

/// A point carried off its place by up to `by` metres, smoothly: what keeps
/// a circle round a stone from being a compass's line.
pub fn warp(x: f32, z: f32, by: f32) -> (f32, f32) {
    let a = (noise(x, z, 6.0, 61) - 0.5) * 2.0 + 0.35 * (noise(x, z, 2.1, 62) - 0.5) * 2.0;
    let b = (noise(x, z, 6.0, 63) - 0.5) * 2.0 + 0.35 * (noise(x, z, 2.1, 64) - 0.5) * 2.0;
    (x + a * by * 0.75, z + b * by * 0.75)
}

/// **The soil at a point**: the one function the placement asks.
///
/// **THE GROWTH SWAP**: this is the place. `damp`, `lee`, `trodden` and
/// `rock` are `sim::underfall::growth`'s own.
pub fn soil(_field: &Field, _g: &dyn Ground, x: f32, z: f32) -> Soil {
    use sim::underfall::growth as grow;
    let (cx, cz) = ((x * 100.0).round() as i32, (z * 100.0).round() as i32);
    let f = |v: i32| (v as f32 / 1000.0).clamp(0.0, 1.0);
    Soil {
        damp: f(grow::damp(cx, cz)),
        lee: f(grow::lee(cx, cz)),
        trodden: f(grow::trodden(cx, cz)),
        rock: f(grow::rock(cx, cz)),
    }
}

/// How the placements affect a point: `(under, feet)`, each 0 to 1 -- 1
/// under one, and 1 on the ring just outside it.
fn footing(field: &Field, x: f32, z: f32) -> (f32, f32, f32) {
    let (mut under, mut feet, mut crown) = (0.0f32, 0.0f32, 0.0f32);
    let (wx, wz) = warp(x, z, 0.9);
    for p in field.near(x, z) {
        let (dx, dz) = (wx - p.x, wz - p.z);
        let big = p.a.max(p.b);
        if p.crown > 0.0 {
            let r = dx.hypot(dz) / p.crown;
            crown = crown.max(1.0 - smooth((r - 0.55) / 0.5));
        }
        if dx.abs() > big + 4.0 || dz.abs() > big + 4.0 {
            continue;
        }
        let (s, c) = p.yaw.sin_cos();
        let (u, v) = (dx * c + dz * s, -dx * s + dz * c);
        // Distance in units of the footprint: 1 at its edge.
        let r = ((u / p.a.max(0.1)).powi(2) + (v / p.b.max(0.1)).powi(2)).sqrt();
        under = under.max(1.0 - smooth((r - 0.85) / 0.35));
        let reach = big + 0.8;
        let ring = (1.0 - ((r - 1.15).abs() * big / reach)).clamp(0.0, 1.0);
        feet = feet.max(ring * (0.35 + 0.65 * noise(x, z, 1.7, 65)));
    }
    (under, feet, crown)
}

// -- placement ----------------------------------------------------------

/// What the density of each kind is, and the cell it is thrown in. Near is
/// a tuft of blades a few hand-spans across; dense is mats of them, close
/// over the ground; mid is bigger cards (not drawn: `game::cover`).
struct Rates {
    cell: f32,
    grass: f32,
    /// The least a drift's gap lets through, 0 to 1: dense leaves hardly
    /// any bare ground between the clumps where nothing wore it.
    floor: f32,
    flower: f32,
    clover: f32,
    seed: f32,
}

const NEAR: Rates = Rates {
    cell: 0.46,
    grass: 1.1,
    floor: 0.12,
    flower: 0.16,
    clover: 0.0,
    seed: 0.0,
};
const DENSE: Rates = Rates {
    cell: 0.3,
    grass: 1.6,
    floor: 0.55,
    flower: 0.3,
    clover: 0.7,
    seed: 0.07,
};
const MID: Rates = Rates {
    cell: 1.5,
    grass: 1.1,
    floor: 0.12,
    flower: 0.0,
    clover: 0.0,
    seed: 0.0,
};

/// **Where every tuft of a tile stands**, for a band. `tile` is in tiles on
/// the map. Pure: the same tile gives the same tufts, and two tiles that
/// meet agree because every candidate is keyed to its global cell.
///
/// **What grows where**, from the growth table's own fields: pebbles at the
/// waterline (damp over 0.85 on dry land); leaf litter and moss under a
/// tree's crown (`crown`); moss at the foot of a stone and where it is
/// damp and sheltered; clover in its own patches; grass in drifts, thin
/// where worn, gone off rock, under crowns less; seed heads and flowers
/// among it. The reeds and the sedge at the water are the table's
/// (`game::growth`), so the two never stand on each other.
pub fn place(field: &mut Field, g: &dyn Ground, tile: (i32, i32), band: Band) -> Vec<Tuft> {
    let r = match band {
        Band::Near => &NEAR,
        Band::Dense => &DENSE,
        Band::Mid => &MID,
    };
    let dense = band == Band::Dense;
    let n = (TILE / r.cell).ceil() as i32;
    let cell = TILE / n as f32;
    let (x0, z0) = (tile.0 as f32 * TILE, tile.1 as f32 * TILE);
    let mut out = Vec::with_capacity((n * n) as usize);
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
            // Not on the Lip's block, and nothing at or under the water's
            // surface: the drawn shore is a vertex a metre, so a tuft a hand
            // above the sampled waterline can still be under the plane.
            if z < 28.0 || g.depth(x, z) > 0.0 || g.height(x, z) < 0.3 {
                continue;
            }
            let trod = field.worn(x, z);
            let s = soil(field, g, x, z);
            let (under, feet, crown) = footing(field, x, z);
            let pick = hash(gi, gj, 3);
            let mut kind = None;
            // Drifts at 14 m, themselves in drifts: a meadow of clumps; in
            // the dense band the gaps between them close up.
            let clump = drift(x, z, 14.0, 7);
            let tallness = drift(x, z, 20.0, 17);
            let patch = drift(x, z, 6.5, 27);
            let clover_patch = smooth((drift(x, z, 5.0, 29) - 0.52) / 0.12);
            let worn = 1.0 - 0.88 * s.trodden;
            let soft = (1.0 - s.rock) * worn;
            if dense {
                // The waterline's gravel: pebbles on the dry edge.
                let shore = smooth((s.damp - 0.8) / 0.15) * (1.0 - s.rock * 0.5);
                if hash(gi, gj, 20) < 0.7 * shore {
                    kind = Some(Kind::Pebble);
                }
                // Under a crown: the litter, and moss on the damp side.
                if kind.is_none() && crown > 0.0 {
                    let mossy = smooth((s.lee * 0.6 + s.damp * 0.6 - 0.35) / 0.3);
                    let roll = hash(gi, gj, 21);
                    if roll < 0.55 * crown * (1.0 - mossy * 0.6) {
                        kind = Some(Kind::Litter);
                    } else if roll > 1.0 - 0.3 * crown * mossy {
                        kind = Some(Kind::Moss);
                    }
                }
                // The foot of a stone or a trunk, sheltered: moss.
                if kind.is_none() && feet > 0.3 {
                    let mossy = smooth((s.lee * 0.8 + s.damp * 0.5 - 0.3) / 0.3);
                    if hash(gi, gj, 22) < 0.5 * feet * mossy {
                        kind = Some(Kind::Moss);
                    }
                }
            }
            // Grass: everywhere soft, worn thin where trodden, gone off
            // rock, thick at the feet of a stone and in the lee, thinner
            // under a crown.
            if kind.is_none() {
                let thick = (0.9 * (0.6 + 0.4 * s.lee) + 0.35 * s.damp + 0.35 * feet).min(1.4);
                let gaps = smooth((clump - 0.3) / 0.35);
                let shade = 1.0 - 0.6 * crown;
                let d = r.grass
                    * soft
                    * thick
                    * (r.floor + (1.0 - r.floor) * gaps)
                    * (1.0 - under)
                    * shade;
                if r.clover > 0.0
                    && soft > 0.2
                    && clover_patch > 0.0
                    && hash(gi, gj, 23) < r.clover * clover_patch * soft
                {
                    kind = Some(Kind::Clover);
                } else if pick < d {
                    kind = Some(Kind::Grass);
                } else if r.seed > 0.0 && soft > 0.3 && s.damp < 0.5 && hash(gi, gj, 24) < r.seed {
                    kind = Some(Kind::SeedHead);
                }
            }
            // Flowers: in patches a few metres across, in the grass.
            if r.flower > 0.0 && kind.is_none() {
                let bloom = smooth((patch - 0.58) / 0.14) * worn * (1.0 - s.rock);
                if hash(gi, gj, 6) < r.flower * bloom * (1.0 - under) {
                    kind = Some(Kind::Flower);
                }
            }
            let Some(kind) = kind else { continue };
            // Worn round a mark: most of it gone, what is left pressed short.
            // Litter and pebbles lie where they are. Keyed to the cell, so
            // nothing off the worn ground changes.
            if trod > 0.0
                && !matches!(kind, Kind::Litter | Kind::Pebble)
                && hash(gi, gj, 30) < smooth(trod * 1.35)
            {
                continue;
            }
            let size = ((hash(gi, gj, 8) * 0.55 + 0.45 * tallness) * (1.0 - 0.6 * s.trodden))
                .clamp(0.0, 1.0)
                * (1.0 - 0.8 * trod);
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
        Kind::Clover => 0.03 + 0.03 * t.size,
        Kind::SeedHead => 0.28 + 0.2 * t.size,
        Kind::Litter => 0.01,
        Kind::Moss => 0.05 + 0.05 * t.size,
        Kind::Pebble => 0.03 + 0.04 * t.size,
    }
}

// -- colour -------------------------------------------------------------

/// **A blade's colours**, root and tip, for a kind, the field's damp and a
/// `tone` 0 to 1 of its own: root dark and tip light, as every blade of
/// grass is, drier and yellower on the high dry ground, deeper in the damp.
/// sRGB; never above 1 (judged lit: `palette::lit` is what the screen shows).
pub fn blade(p: &Palette, kind: Kind, damp: f32, tone: f32) -> ([f32; 3], [f32; 3]) {
    let grass = p.of(sim::arena::Material::Grass);
    let straw = tint::mix(p.of(sim::arena::Material::Sand), grass, 0.62);
    let deep = p.foliage(true);
    let (root, tip) = match kind {
        Kind::Grass => {
            // Dry (low damp) toward straw, damp toward the deep green.
            let body = tint::mix(straw, grass, (damp * 1.2 + 0.4).clamp(0.0, 1.0));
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
        // The ground-hugging kinds have a colour of their own
        // (`clover_leaf`, `litter_leaf`, `moss_cushion`, `pebble_stone`,
        // `seed_straw`); this is only the colour a caller falls back on.
        Kind::Clover | Kind::SeedHead | Kind::Litter | Kind::Moss | Kind::Pebble => {
            (scale(grass, 0.6), scale(grass, 1.0))
        }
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
    // Three scales of noise: drifts of 25 m, patches of 5 m, a hue that
    // wanders over 40 m. The ground is never one colour, and no patch is
    // more than a few steps from its neighbours.
    let broad = drift(x, z, 26.0, 7);
    let fine = noise(x, z, 4.5, 31);
    let hue = noise(x, z, 40.0, 33) - 0.5;
    let damp = smooth((s.damp - 0.25) / 0.6);
    // Damp: darker and greener. Lee: cooler. Dry: a shade warmer.
    let deep = [base[0] * 0.7, base[1] * 0.86, base[2] * 0.78];
    let cool = [base[0] * 0.88, base[1] * 0.97, base[2] * 1.1];
    let warm = [base[0] * 1.06, base[1] * 1.0, base[2] * 0.9];
    let mut c = tint::mix(base, deep, 0.75 * damp);
    c = tint::mix(c, cool, 0.5 * s.lee * (1.0 - damp));
    c = tint::mix(c, warm, 0.5 * (1.0 - lush) * (0.3 + broad));
    // Value: a few tens of percent between a thick patch and a thin one.
    let k = 0.74 + 0.44 * broad + 0.14 * (fine - 0.5);
    c = [
        c[0] * k * (1.0 + 0.12 * hue),
        c[1] * k,
        c[2] * k * (1.0 - 0.12 * hue),
    ];
    // Rock: grey and thin.
    let l = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    c = tint::mix(c, [l * 0.95, l * 0.98, l * 1.04], 0.65 * s.rock);
    // Worn ground: earth, warm.
    c = tint::mix(
        c,
        tint::mix(p.trodden(), base, 0.35),
        0.6 * s.trodden * (1.0 - s.rock),
    );
    clamp1(c)
}

// -- the ground-hugging kinds' colours -------------------------------------

/// **A clover leaf**: a lighter, fresher green than the grass over it. Never
/// above 1.
pub fn clover_leaf(p: &Palette, k: f32) -> [f32; 3] {
    let g = blade(p, Kind::Grass, 0.6, 0.5).1;
    clamp1(tint::mix(
        g,
        [0.5, 0.75, 0.3],
        0.25 + 0.2 * k.clamp(0.0, 1.0),
    ))
}

/// **A fallen leaf**: ochre, rust and olive, a different one each (`k` 0 to 1).
pub fn litter_leaf(p: &Palette, k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    let earth = p.trodden();
    let c = if k < 0.4 {
        tint::mix(earth, [0.78, 0.5, 0.2], 0.6)
    } else if k < 0.75 {
        tint::mix(earth, [0.6, 0.4, 0.2], 0.5)
    } else {
        tint::mix(p.moss(), [0.6, 0.55, 0.25], 0.5)
    };
    clamp1(scale(c, 0.7 + 0.35 * (k * 7.0).fract()))
}

/// **A cushion of moss**, deeper in the damp (`damp` 0 to 1), `k` 0 to 1 its own.
pub fn moss_cushion(p: &Palette, damp: f32, k: f32) -> [f32; 3] {
    let m = p.moss();
    let c = tint::mix(m, p.foliage(true), 0.3 * damp.clamp(0.0, 1.0));
    clamp1(scale(
        tint::mix(c, [0.55, 0.65, 0.25], 0.2 * k.clamp(0.0, 1.0)),
        0.8 + 0.3 * k,
    ))
}

/// **A pebble**, grey to brown, wet and dark at the water.
pub fn pebble_stone(p: &Palette, k: f32) -> [f32; 3] {
    let rock = p.cliff_face(sim::arena::Material::Rock, false);
    let c = tint::mix(rock, p.trodden(), 0.45 * k.clamp(0.0, 1.0));
    clamp1(scale(c, 0.55 + 0.4 * (k * 5.0).fract()))
}

/// **Dry grass at a seed head's stalk**: straw.
pub fn seed_straw(p: &Palette, k: f32) -> [f32; 3] {
    let straw = tint::mix(p.of(sim::arena::Material::Sand), p.moss(), 0.45);
    clamp1(scale(straw, 0.8 + 0.3 * k.clamp(0.0, 1.0)))
}

// -- the far forms' colours -----------------------------------------------

/// A colour lightened by `k` (above 1), never above 1 in any channel.
pub fn lighter(c: [f32; 3], k: f32) -> [f32; 3] {
    clamp1(scale(c, k))
}

/// **A tree's leaves**, each its own green: `yellow` 0..1 is how far toward
/// a yellow-green, `dark` 0..1 how dark. Never above 1.
pub fn tree_leaf(p: &Palette, pine: bool, yellow: f32, dark: f32) -> [f32; 3] {
    let c = tint::mix(
        p.foliage(pine),
        [0.34, 0.42, 0.16],
        0.45 * yellow.clamp(0.0, 1.0),
    );
    clamp1(scale(c, 0.72 + 0.26 * dark.clamp(0.0, 1.0)))
}

/// The lit side of a crown's leaves: toward a warm pale yellow.
pub fn sunlit_leaf(c: [f32; 3]) -> [f32; 3] {
    clamp1(tint::mix(c, [1.0, 1.0, 0.65], 0.2))
}

/// An old tree's leaves: dry, olive.
pub fn gnarled_leaf(c: [f32; 3]) -> [f32; 3] {
    clamp1(tint::mix(c, [0.55, 0.5, 0.2], 0.3))
}

/// A willow's: pale, silvery.
pub fn willow_leaf(c: [f32; 3]) -> [f32; 3] {
    clamp1(tint::mix(c, [0.62, 0.7, 0.35], 0.4))
}

/// **A bush's leaves**: the place's leaf, mossed by `moss` 0..1 and dried a
/// touch by `dry` 0..1.
pub fn bush_leaf(p: &Palette, moss: f32, dry: f32) -> [f32; 3] {
    let c = tint::mix(
        p.foliage(false),
        p.moss(),
        0.25 + 0.45 * moss.clamp(0.0, 1.0),
    );
    clamp1(tint::mix(c, [0.45, 0.4, 0.15], 0.12 * dry.clamp(0.0, 1.0)))
}

/// **A reed's stalk**, `k` 0..1 from moss green to straw.
pub fn reed_stalk(p: &Palette, k: f32) -> [f32; 3] {
    let moss = p.moss();
    let straw = tint::mix(moss, [0.62, 0.55, 0.32], 0.5);
    clamp1(tint::mix(moss, straw, 0.15 + 0.55 * k.clamp(0.0, 1.0)))
}

/// **A sedge blade**, `k` 0..1 from moss green toward yellow.
pub fn sedge_blade(p: &Palette, k: f32) -> [f32; 3] {
    clamp1(tint::mix(
        p.moss(),
        [0.7, 0.68, 0.3],
        0.2 + 0.5 * k.clamp(0.0, 1.0),
    ))
}

/// **A reed's seed head**: the stalk's colour gone dark brown.
pub fn seed_head(root: [f32; 3]) -> [f32; 3] {
    clamp1(tint::mix(root, [0.22, 0.12, 0.06], 0.7))
}

// -- a grown thing's value: crowns, tiers, bark, rock ---------------------

/// **A crown's leaf at one vertex** (`game::forms::growth`): lit on top,
/// dark underneath, darker the deeper into the crown it is, each vertex a
/// little off its neighbours (`k` 0..1, a hash) so a crown is mottled with
/// leaf and not a flat green. `up` is how far the surface faces the sky
/// (0 under, 1 over), `depth` how far inside the crown the vertex is (0 on
/// its skin, 1 at its heart). Never above 1.
pub fn crown_leaf(leaf: [f32; 3], up: f32, depth: f32, k: f32) -> [f32; 3] {
    let up = up.clamp(0.0, 1.0);
    let top = up * up * (3.0 - 2.0 * up);
    let c = tint::mix(scale(leaf, 0.62), sunlit_leaf(lighter(leaf, 1.12)), top);
    // A leaf here and there caught yellower, on the lit side.
    let k = k.clamp(0.0, 1.0);
    let c = tint::mix(c, [0.55, 0.62, 0.2], 0.28 * smooth01(0.62, 1.0, k) * top);
    let c = scale(c, 1.0 - 0.45 * depth.clamp(0.0, 1.0));
    clamp1(scale(c, 0.86 + 0.28 * k.clamp(0.0, 1.0)))
}

/// **A conifer tier's needles**: the upper surface lit, its drooping rim
/// the lightest (`edge` 0 at the trunk, 1 at the tip of a bough), the
/// underside as dark as the inside of a crown. `under` is true for the
/// face that looks down. Never above 1.
pub fn needle_tier(leaf: [f32; 3], edge: f32, under: bool, k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    if under {
        return clamp1(scale(leaf, 0.3 + 0.12 * k));
    }
    let c = tint::mix(scale(leaf, 0.5), leaf, 0.2 + 0.7 * edge.clamp(0.0, 1.0));
    clamp1(scale(c, 0.88 + 0.24 * k))
}

/// **Bark at one vertex**: streaked by `k`, mossed on what faces the sky
/// (`up` 0..1), darker at a root's foot (`foot` 0..1, damp). Never above 1.
pub fn bark_at(p: &Palette, bark: [f32; 3], up: f32, foot: f32, k: f32) -> [f32; 3] {
    let c = scale(bark, 0.72 + 0.5 * k.clamp(0.0, 1.0));
    let c = tint::mix(c, scale(p.moss(), 0.8), 0.45 * up.clamp(0.0, 1.0).powi(2));
    clamp1(scale(c, 1.0 - 0.4 * foot.clamp(0.0, 1.0)))
}

/// **A boulder's stone at one vertex** (`game::forms::shore`): the Lip's
/// own pale rock (`Palette::lip_rock`), varied by `k`; moss on what faces
/// up (`up`); a lichen's pale grey-green spots (`lichen` 0..1); a crack
/// darkening it (`crack` 0..1); damp, dark and mossed at the foot (`wet`
/// 0..1). Albedo, never above 1; the caller lends it the shade's light
/// (`Palette::bounce`).
pub fn boulder_stone(p: &Palette, k: f32, up: f32, lichen: f32, crack: f32, wet: f32) -> [f32; 3] {
    // The Lip's pale bone, cooled toward the crag a little and a step down:
    // lent the shade's warm light after, it is tan enough already.
    let stone = scale(
        tint::mix(p.lip_rock(), p.crag(), 0.4),
        0.62 + 0.3 * k.clamp(0.0, 1.0),
    );
    let up = up.clamp(0.0, 1.0);
    let c = tint::mix(stone, scale(p.moss(), 0.9), 0.4 * smooth01(0.7, 0.97, up));
    let pale = tint::mix(p.lip_rock(), [0.82, 0.84, 0.58], 0.6);
    let c = tint::mix(c, pale, 0.9 * lichen.clamp(0.0, 1.0));
    let c = scale(c, 1.0 - 0.8 * crack.clamp(0.0, 1.0));
    let w = wet.clamp(0.0, 1.0);
    let c = tint::mix(c, scale(p.moss(), 0.6), 0.4 * w);
    clamp1(scale(c, 1.0 - 0.45 * w))
}

fn smooth01(lo: f32, hi: f32, v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat plain with a lake at z 104.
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
            for t in tufts((2, 6), band) {
                assert!(
                    t.x >= 32.0 && t.x < 48.0 && t.z >= 96.0 && t.z < 112.0,
                    "{t:?}"
                );
            }
        }
    }

    /// Grass and flowers only: the reeds and sedge are the growth table's.
    #[test]
    fn only_grass_and_flowers_are_placed() {
        for tz in 5..8 {
            for t in tufts((0, tz), Band::Near) {
                assert!(matches!(t.kind, Kind::Grass | Kind::Flower), "{t:?}");
            }
        }
    }

    /// Nothing stands in the water.
    #[test]
    fn nothing_grows_in_the_lake() {
        for t in tufts((0, 8), Band::Near) {
            assert!(t.z <= 104.0, "{t:?}");
        }
    }

    #[test]
    fn a_meadow_is_thick_and_has_gaps() {
        // The bank east of the carcass, away from the way down and the herd.
        let n = tufts((3, 5), Band::Near).len();
        let cells = (TILE / NEAR.cell).ceil().powi(2) as usize;
        assert!(n > cells / 30, "{n} tufts of {cells} cells is bare");
        assert!(n < cells, "{n} tufts of {cells} cells is a carpet");
    }

    /// Nothing in rows: the nearest neighbours of a tuft are not a regular
    /// distance away. A grid has every nearest-neighbour distance the same;
    /// a scatter has a spread.
    #[test]
    fn tufts_are_not_in_rows() {
        let ts = tufts((3, 5), Band::Near);
        assert!(ts.len() > 20, "{} tufts", ts.len());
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

    /// The growth table's trodden ground is thin: round the carcass there is
    /// far less grass than in the meadow beside it.
    #[test]
    fn the_carcass_ground_is_bare() {
        let count = |x: f32, z: f32| {
            tufts(
                ((x / TILE).floor() as i32, (z / TILE).floor() as i32),
                Band::Near,
            )
            .iter()
            .filter(|t| t.kind == Kind::Grass)
            .count()
        };
        let worn = count(8.0, 78.0);
        let meadow = count(56.0, 90.0);
        assert!(worn < meadow, "worn {worn} against {meadow}");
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
    fn the_grown_forms_colours_are_never_above_white() {
        let p = crate::palette::of(sim::arena::ArenaId::UNDERFALL);
        let ok = |c: [f32; 3]| c.iter().all(|v| (0.0..=1.0).contains(v));
        let leaf = tree_leaf(&p, false, 1.0, 1.0);
        for a in 0..=4 {
            for b in 0..=4 {
                for c in 0..=4 {
                    let (a, b, c) = (a as f32 / 2.0 - 0.25, b as f32 / 4.0, c as f32 / 4.0);
                    assert!(ok(crown_leaf(leaf, a, b, c)));
                    assert!(ok(needle_tier(leaf, a, c > 0.5, b)));
                    assert!(ok(bark_at(&p, p.bark(), a, b, c)));
                    assert!(ok(boulder_stone(&p, a, b, c, a, b)));
                }
            }
        }
    }

    #[test]
    fn a_crown_is_dark_under_and_light_over() {
        let p = crate::palette::of(sim::arena::ArenaId::UNDERFALL);
        let leaf = tree_leaf(&p, false, 0.5, 0.5);
        let l = |c: [f32; 3]| c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
        assert!(l(crown_leaf(leaf, 1.0, 0.0, 0.5)) > 2.0 * l(crown_leaf(leaf, 0.0, 0.0, 0.5)));
        assert!(l(crown_leaf(leaf, 1.0, 1.0, 0.5)) < l(crown_leaf(leaf, 1.0, 0.0, 0.5)));
    }

    #[test]
    fn the_far_forms_colours_are_never_above_white() {
        let p = crate::palette::of(sim::arena::ArenaId::UNDERFALL);
        let ok = |c: [f32; 3]| c.iter().all(|v| (0.0..=1.0).contains(v));
        for k in 0..=4 {
            let k = k as f32 / 4.0;
            assert!(ok(tree_leaf(&p, k > 0.5, k, 1.0 - k)));
            assert!(ok(sunlit_leaf(tree_leaf(&p, false, k, k))));
            assert!(ok(gnarled_leaf(tree_leaf(&p, false, k, k))));
            assert!(ok(willow_leaf(tree_leaf(&p, false, k, k))));
            assert!(ok(bush_leaf(&p, k, k)));
            assert!(ok(lighter(reed_stalk(&p, k), 1.2)));
            assert!(ok(lighter(sedge_blade(&p, k), 1.25)));
            assert!(ok(seed_head(reed_stalk(&p, k))));
        }
    }

    #[test]
    fn the_dense_band_is_denser() {
        let near = tufts((3, 5), Band::Near).len();
        let dense = tufts((3, 5), Band::Dense).len();
        assert!(dense > near * 2, "{dense} dense against {near}");
    }

    #[test]
    fn the_low_kinds_colours_are_never_above_white() {
        let p = crate::palette::of(sim::arena::ArenaId::UNDERFALL);
        let ok = |c: [f32; 3]| c.iter().all(|v| (0.0..=1.0).contains(v));
        for k in 0..=8 {
            let k = k as f32 / 8.0;
            assert!(ok(clover_leaf(&p, k)));
            assert!(ok(litter_leaf(&p, k)));
            assert!(ok(moss_cushion(&p, k, 1.0 - k)));
            assert!(ok(pebble_stone(&p, k)));
            assert!(ok(seed_straw(&p, k)));
        }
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

#[cfg(test)]
mod worn_tests {
    use super::*;

    /// **Where nothing wore the ground the cover is what it was**, and the
    /// floor of a mouth is bare.
    #[test]
    fn a_den_clears_its_own_ground_and_nothing_else() {
        struct Flat;
        impl Ground for Flat {
            fn height(&self, _: f32, _: f32) -> f32 {
                1.0
            }
            fn depth(&self, _: f32, _: f32) -> f32 {
                0.0
            }
        }
        let mut field = Field::new();
        let mut bare = Field::new();
        bare.worn.clear();
        assert!(!field.patches().is_empty(), "the Underfall has a den");
        for w in field.patches() {
            println!(
                "den U{:02} at {:.1}, {:.1} yaw {:.2} width {:.2} cold {}",
                w.row, w.x, w.z, w.yaw, w.width, w.cold
            );
        }
        for w in field.patches().to_vec() {
            assert!(w.at(w.x, w.z) > 0.99, "bare at the mouth");
            assert!(w.at(w.x + w.far() + 0.1, w.z) == 0.0);
            let tile = ((w.x / TILE).floor() as i32, (w.z / TILE).floor() as i32);
            for band in [Band::Near, Band::Dense] {
                let before = place(&mut bare, &Flat, tile, band);
                let after = place(&mut field, &Flat, tile, band);
                assert!(after.len() < before.len(), "something was cleared");
                let key = |t: &Tuft| (t.x.to_bits(), t.z.to_bits(), t.size.to_bits());
                let outside = |v: &[Tuft]| {
                    v.iter()
                        .filter(|t| field.worn(t.x, t.z) == 0.0)
                        .map(key)
                        .collect::<Vec<_>>()
                };
                assert_eq!(outside(&before), outside(&after));
                assert!(after.iter().all(
                    |t| w.at(t.x, t.z) < 0.75 || matches!(t.kind, Kind::Litter | Kind::Pebble)
                ));
            }
        }
        // An old one is worn less, and by fewer metres.
        let slain = field.patches().iter().fold(0u64, |m, w| m | 1 << w.row);
        let fresh = field.patches().to_vec();
        assert!(field.cool(slain));
        for (old, new) in field.patches().iter().zip(&fresh) {
            assert!(old.cold);
            assert!(old.at(old.x, old.z) < new.at(new.x, new.z));
        }
        assert!(!field.cool(slain));
    }
}
