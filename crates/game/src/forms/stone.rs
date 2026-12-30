//! **The Underfall's jump course, drawn as what each stone is**
//! (`sim::underfall::course`): a step, a shore plate, a hung stone, a slab, a
//! root, and the broken boulders of the rubble -- each built inside the very
//! solid the simulation stands bodies on, with its top **exactly** where feet
//! stand, so the drawing is the collision.
//!
//! What a stone is comes from the course's own table (`course::course()`),
//! read off its collision box ([`kind_of`]): the game can tell a step from a
//! plate from a hung stone because the simulation says so, not by guessing
//! from size. Anything else of the Underfall (the shore's boulders, the
//! spires, the pillar, the stems) is drawn as it was: only the course's
//! stones, and the rubble's, come here.
//!
//! - a **step** ([`Kind::Step`]): a boulder on the bed that a body climbs.
//!   Worn, lumpy, rounded as a boulder is, but with **a flat top that catches
//!   the light** and **a lit lip** round it, a bevel the width of a hand, over
//!   a face darker still just under the lip (the dark a ledge leaves) and a wet
//!   dark band at the waterline;
//! - a **plate** ([`Kind::Plate`]): the shore's, a hand over the water: the same
//!   thick, wet-edged stone you climb out onto, not a lily pad;
//! - a **hung stone** ([`Kind::Float`]): a lump of the roof. A flat lit top
//!   with a broken outline (straight fractures and bites, within a hand of the
//!   solid's edge: a jump is judged by it), cracked and patched, over flat
//!   fracture faces that step in to an off-centre broken bottom ([`rock`]);
//!   lit enough to read (`look::stone::under`), never black;
//! - a **slab** ([`Kind::Slab`], a rest, a shelf, the lookout): the same rock
//!   from a broken rectangle: long edges, chipped corners, deep faces;
//! - what is **locked into** a stone is a second rock of its own tone, and what
//!   **hangs under** it ([`is_lump`]) a rough block broken off the same fall;
//! - a **root** ([`Kind::Root`]): a board of grey wood, ridged, its top worn pale,
//!   its rootlets hanging;
//! - a **broken stone** ([`Kind::Broken`]): the rubble's, angular, faceted, each
//!   face its own tone and the fresh breaks pale.
//!
//! A step, a plate and a root are a lathe over an outline ([`body`]); a hung
//! stone and a slab are facets ([`rock`]). Every stone's flat top is one
//! builder ([`cap`]), and every colour a function of what the vertex is
//! (`look::stone`). Near and far are the same outline and the same faces, the
//! far one without the bites, the cracks and the middle of its underside. Judged lit, in the game.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use bevy::prelude::*;
use look::Palette;
use sim::arena::{Shape, Solid};
use sim::underfall::course::{self, Sort};
use sim::underfall::seam;

use super::Kit;
use super::bluff::{fbm, noise, smooth};
use crate::shapes::hash01;

/// What a stone of the course is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A boulder on the bed that is climbed.
    Step,
    /// A plate of the shore, a hand over the water.
    Plate,
    /// A stone hung in the air.
    Float,
    /// A long slab hung in the air: a rest, a shelf, the lookout.
    Slab,
    /// A board of root.
    Root,
    /// A boulder of the rubble.
    Broken,
}

type Key = [i32; 6];

fn key(s: &Solid) -> Key {
    [
        s.min.x.raw(),
        s.min.y.raw(),
        s.min.z.raw(),
        s.max.x.raw(),
        s.max.y.raw(),
        s.max.z.raw(),
    ]
}

struct Table {
    course: HashMap<Key, Kind>,
    /// The solids of a stone that are not the one stood on: what is locked
    /// into it (`false`) and what hangs under it (`true`).
    crag: HashMap<Key, bool>,
    rubble: HashSet<(i32, i32)>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let c = course::course();
        let mut by = HashMap::new();
        let mut crag = HashMap::new();
        for (i, s) in c.stands.iter().enumerate() {
            let kind = match s.sort {
                Sort::Boulder => Kind::Step,
                Sort::Float if c.shore.contains(&i) => Kind::Plate,
                Sort::Float | Sort::Bare => Kind::Float,
                Sort::Rest | Sort::Shelf | Sort::Lookout => Kind::Slab,
                Sort::Root => Kind::Root,
                // A spire and the pillar are tall rock, drawn as they were.
                Sort::Spire | Sort::Pillar | Sort::Exit => continue,
            };
            let flank_top = sim::arena::cm(s.top - course::FLANK_DOWN);
            for (j, solid) in s.solids().iter().enumerate() {
                by.insert(key(solid), kind);
                if j > 0 && s.sort != Sort::Spire {
                    crag.insert(key(solid), solid.max.y != flank_top);
                }
            }
        }
        let rubble = sim::underfall::layout::RUBBLE_STONES
            .iter()
            .map(|&(x, z, ..)| (x, z))
            .collect();
        Table {
            course: by,
            crag,
            rubble,
        }
    })
}

/// **Which stone of the course a solid is**, or `None` for anything else.
pub fn kind_of(s: &Solid) -> Option<Kind> {
    let t = table();
    if let Some(&k) = t.course.get(&key(s)) {
        return Some(k);
    }
    if matches!(s.shape, Shape::Round { .. }) && s.material == sim::arena::Material::Rock {
        let f = |v: sim::Fx| v.to_f32_for_render();
        let cx = ((f(s.min.x) + f(s.max.x)) * 50.0).round() as i32;
        let cz = ((f(s.min.z) + f(s.max.z)) * 50.0).round() as i32;
        // The lips that catch a swimmer are flanks of the same boulder.
        // They are ordinary round solids in the terrain, outside the list
        // of jump destinations. Give them the same worn edge and wet band.
        if seam::LAID
            && seam::LIPS
                .iter()
                .any(|l| l.at == (cx, cz) && sim::arena::cm(l.top) == s.max.y)
        {
            return Some(Kind::Step);
        }
        if t.rubble.contains(&(cx, cz)) {
            return Some(Kind::Broken);
        }
    }
    None
}

/// Is this solid a lump hung under a stone, with nothing to stand on?
pub fn is_lump(s: &Solid) -> bool {
    table().crag.get(&key(s)) == Some(&true)
}

/// Is it the second rock locked into a stone's side?
fn is_flank(s: &Solid) -> bool {
    table().crag.get(&key(s)) == Some(&false)
}

// ---------------------------------------------------------------------------
// The skin
// ---------------------------------------------------------------------------

/// Which part of the skin a vertex is on.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Zone {
    Side,
    Bevel,
    Cap,
    Bottom,
}

/// What a vertex is, for its colour.
struct V {
    zone: Zone,
    /// Bearing round the stone.
    a: f32,
    /// World height, metres over the lake's surface.
    wy: f32,
    /// How far down from the top, metres.
    down: f32,
    /// 0 at the bottom to 1 at the top (a side row).
    t: f32,
    /// On the cap, how far out from the middle, 0..1.
    frac: f32,
    /// A mottle, 0..1.
    k: f32,
}

/// One ring of the skin.
struct Row {
    y: f32,
    r: Vec<f32>,
    centre: Vec2,
    zone: Zone,
    t: f32,
    frac: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Closure {
    /// A flat bed under it.
    Flat,
    /// A blunt point.
    Point,
}

/// A lathe's recipe.
struct Body<'a> {
    /// Its height, metres, and the world height of its bottom.
    h: f32,
    base: f32,
    seed: u32,
    sides: usize,
    /// The radius of its top's outline at a bearing, and the share of it at a
    /// height `t` (0 bottom, 1 top).
    rim: &'a dyn Fn(f32) -> f32,
    w: &'a dyn Fn(f32) -> f32,
    /// The side's rows, `t` each, from the bottom up, under the bevel.
    ts: Vec<f32>,
    /// How far the outline is pulled in by a lump, at the bottom and at the
    /// top, as a share of its radius (never out: the collision is the limit).
    lump: (f32, f32),
    /// How much the side's rows move up and down, a share of the height.
    jag: f32,
    /// The lip's width, metres.
    bevel: f32,
    closure: Closure,
    /// The side's lumps' scale round the stone.
    grain: f32,
    /// Whether the cap has middle rings (near) or is one fan (far).
    rings: bool,
    /// Flat planes cut into the side, inward only, a few big faces; the
    /// foot (under a metre of lake) is left whole, bedded.
    cuts: usize,
    /// How far the metre under the lip is drawn in, a share: an overhang.
    waist: f32,
    /// Whether it closes its own top; a stone's is laid by [`cap`].
    closed: bool,
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Body<'_> {
    /// The pull-in at a bearing and a world height: 0..1, as a noise.
    fn pull(&self, a: f32, wy: f32) -> f32 {
        let (c, s) = (a.cos(), a.sin());
        let g = self.grain;
        let low = noise(self.seed, c * g + 40.0, s * g + wy * 0.7 + 40.0);
        let mid = noise(
            self.seed ^ 0x11,
            c * g * 2.3 + 7.0,
            s * g * 2.3 + wy * 1.7 + 7.0,
        );
        (0.7 * low + 0.3 * mid).clamp(0.0, 1.0)
    }

    /// **Break the side**: a few flat planes cut in (never out), strongest
    /// up where the stone is seen and none in the lake, and an overhang under
    /// the lip. `r` is the radius at bearing `a`; the new radius is never more.
    fn carve(&self, a: f32, r: f32, t: f32, wy: f32, down: f32) -> f32 {
        if self.cuts == 0 && self.waist == 0.0 {
            return r;
        }
        let tau = std::f32::consts::TAU;
        // Bedded: whole under a metre of lake, cut from the waterline up.
        let live = smooth(-0.6, 1.2, wy);
        let reach = (self.rim)(0.0).max((self.rim)(1.57)) * (self.w)(t);
        let mut p = Vec2::new(a.cos(), a.sin()) * r;
        for i in 0..self.cuts {
            let h = |q: u32| hash01(self.seed, i as u32 * 8 + q, 0x51);
            let ta = h(0) * tau;
            let nrm = Vec2::new(ta.cos(), ta.sin());
            let lim = reach * (0.68 + 0.2 * h(2));
            let lim = lerp(reach * 2.0, lim, live);
            let proj = nrm.dot(p);
            if proj > lim {
                p *= (lim / proj).max(0.7);
            }
        }
        // Overhang: the first metre and a half under the lip, drawn in.
        let under = 1.0 - smooth(0.2, 1.5, down);
        let mut out = p.length() * (1.0 - self.waist * under * live);
        out = out.min(r);
        out.max(0.0)
    }

    fn rows(&self) -> Vec<Row> {
        let n = self.sides;
        let tau = std::f32::consts::TAU;
        let y0 = -self.h * 0.5;
        let top = self.h * 0.5;
        let mut out = Vec::new();
        let angle = |k: usize| k as f32 / n as f32 * tau;
        let point = self.closure == Closure::Point;
        // The point under a hung stone, a little off its middle.
        let apex_at = Vec2::new(
            (hash01(self.seed, 1, 90) - 0.5) * 0.2 * (self.rim)(0.0),
            (hash01(self.seed, 2, 90) - 0.5) * 0.2 * (self.rim)(1.57),
        );
        out.push(Row {
            y: y0,
            r: vec![0.0; n],
            centre: if point { apex_at } else { Vec2::ZERO },
            zone: Zone::Side,
            t: 0.0,
            frac: 0.0,
        });
        let bt = 1.0 - self.bevel / self.h;
        let skip0 = !point && self.ts[0] < 0.001;
        for (j, &t) in self.ts.iter().enumerate() {
            if t >= bt - 0.02 || (skip0 && j == 0) {
                continue;
            }
            let jig = if j == 0 {
                0.0
            } else {
                (hash01(self.seed, j as u32, 91) - 0.5) * self.jag * self.h
            };
            let y = (y0 + self.h * t + jig)
                .max(y0 + 0.01)
                .min(top - self.bevel - 0.02);
            let r: Vec<f32> = (0..n)
                .map(|k| {
                    let a = angle(k);
                    let pull = lerp(self.lump.0, self.lump.1, t) * self.pull(a, self.base + y - y0);
                    let r = (self.rim)(a) * (self.w)(t) * (1.0 - pull);
                    self.carve(a, r, t, self.base + y - y0, top - y)
                })
                .collect();
            let centre = if point {
                apex_at * (1.0 - t).max(0.0)
            } else {
                Vec2::ZERO
            };
            // A ring off the middle is drawn in by how far, so it stays in the cone.
            let r: Vec<f32> = r
                .into_iter()
                .map(|v: f32| (v - centre.length()).max(0.0))
                .collect();
            out.push(Row {
                y,
                r,
                centre,
                zone: Zone::Side,
                t,
                frac: 1.0,
            });
        }
        // A flat bed: a ring on the floor, closed by a disc.
        if !point {
            let t0 = if skip0 { 0.0 } else { self.ts[0] };
            let r = (0..n)
                .map(|k| {
                    let a = angle(k);
                    let pull = lerp(self.lump.0, self.lump.1, t0) * self.pull(a, self.base);
                    (self.rim)(a) * (self.w)(t0) * (1.0 - pull)
                })
                .collect();
            out[0].zone = Zone::Bottom;
            out.insert(
                1,
                Row {
                    y: y0,
                    r,
                    centre: Vec2::ZERO,
                    zone: Zone::Bottom,
                    t: 0.0,
                    frac: 1.0,
                },
            );
        }
        // The lip: a ring at the bevel's foot (the side's last), then the cap's
        // edge (the bevel), then the cap's rings and its middle.
        let lip_r: Vec<f32> = (0..n)
            .map(|k| {
                let a = angle(k);
                let pull = self.lump.1 * 0.6 * self.pull(a, self.base + self.h - self.bevel);
                (self.rim)(a) * (self.w)(bt) * (1.0 - pull)
            })
            .collect();
        let edge: Vec<f32> = lip_r
            .iter()
            .enumerate()
            .map(|(k, &r)| {
                // The cap reaches the outline's own top, less the lip.
                let own = (self.rim)(angle(k)) * (self.w)(1.0);
                (r - self.bevel).max(r * 0.84).min(own)
            })
            .collect();
        out.push(Row {
            y: top - self.bevel,
            r: lip_r,
            centre: Vec2::ZERO,
            zone: Zone::Side,
            t: bt,
            frac: 1.0,
        });
        out.push(Row {
            y: top,
            r: edge.clone(),
            centre: Vec2::ZERO,
            zone: Zone::Bevel,
            t: 1.0,
            frac: 1.0,
        });
        for f in if self.rings {
            vec![0.62f32, 0.3]
        } else {
            vec![0.45f32]
        } {
            out.push(Row {
                y: top,
                r: edge.iter().map(|r| r * f).collect(),
                centre: Vec2::ZERO,
                zone: Zone::Cap,
                t: 1.0,
                frac: f,
            });
        }
        out.push(Row {
            y: top,
            r: vec![0.0; n],
            centre: Vec2::ZERO,
            zone: Zone::Cap,
            t: 1.0,
            frac: 0.0,
        });
        out
    }
}

/// Build the lathe of `b` into `kit`, each vertex coloured by `colour`.
// The rows and the sides are indexed by number on purpose: a vertex is its row's
// and its bearing's, and a neighbour is one more or one less of either.
#[allow(clippy::needless_range_loop)]
fn body(kit: &mut Kit, b: &Body, colour: &dyn Fn(&V) -> [f32; 3]) -> Vec<Vec2> {
    let rows = b.rows();
    let n = b.sides;
    let tau = std::f32::consts::TAU;
    let y0 = -b.h * 0.5;
    let top = b.h * 0.5;
    let pos = |j: usize, k: usize| {
        let row = &rows[j];
        let a = (k % n) as f32 / n as f32 * tau;
        let r = row.r[k % n];
        Vec3::new(
            row.centre.x + a.cos() * r,
            row.y,
            row.centre.y + a.sin() * r,
        )
    };
    // The rows split into bands, a band the run of rows of one zone (a row's
    // zone is the band that ends at it) and the row before the run, which it
    // is made from again with this band's own normals: a crease where two
    // zones meet.
    let mut bands: Vec<(usize, usize, Zone)> = Vec::new();
    let mut j = 1;
    while j < rows.len() {
        let zone = rows[j].zone;
        let mut e = j;
        while e + 1 < rows.len() && rows[e + 1].zone == zone {
            e += 1;
        }
        bands.push((j - 1, e, zone));
        j = e + 1;
    }
    // The top's own edge, for who lays the top instead.
    let edge = rows
        .iter()
        .position(|r| r.zone == Zone::Bevel)
        .map(|j| {
            (0..n)
                .map(|k| {
                    let p = pos(j, k);
                    Vec2::new(p.x, p.z)
                })
                .collect()
        })
        .unwrap_or_default();
    for &(lo, hi, zone) in &bands {
        if zone == Zone::Cap && !b.closed {
            continue;
        }
        let m = hi - lo + 1;
        let mut ids = vec![vec![0u32; n]; m];
        for jj in 0..m {
            let j = lo + jj;
            let apex = rows[j].r.iter().all(|&r| r < 1e-4);
            let mut shared: Option<u32> = None;
            for k in 0..n {
                if apex && let Some(id) = shared {
                    ids[jj][k] = id;
                    continue;
                }
                let p = pos(j, k);
                let along = pos(j, k + 1) - pos(j, k + n - 1);
                let up = pos(lo + (jj + 1).min(m - 1), k) - pos(lo + jj.saturating_sub(1), k);
                let radial = Vec3::new(p.x - rows[j].centre.x, 0.0, p.z - rows[j].centre.y);
                let raw = up.cross(along);
                let nrm = match zone {
                    Zone::Cap => Vec3::Y,
                    Zone::Bottom => Vec3::NEG_Y,
                    _ if apex || raw.length_squared() < 1e-10 => Vec3::NEG_Y,
                    _ => {
                        let r = raw.normalize();
                        if r.dot(radial) < 0.0 { -r } else { r }
                    }
                };
                let a = (k % n) as f32 / n as f32 * tau;
                let row = &rows[j];
                let v = V {
                    zone,
                    a,
                    wy: b.base + p.y - y0,
                    down: top - p.y,
                    t: row.t,
                    frac: row.frac,
                    k: fbm(
                        b.seed ^ 0x43,
                        a.cos() * 1.7 + 2.0,
                        a.sin() * 1.7 + (b.base + p.y) * 1.3 + 2.0,
                    ),
                };
                let id = kit.vert(p, nrm, colour(&v), 1.0);
                ids[jj][k] = id;
                if apex {
                    shared = Some(id);
                }
            }
        }
        for jj in 0..m - 1 {
            for k in 0..n {
                let k1 = (k + 1) % n;
                let q = [ids[jj][k], ids[jj][k1], ids[jj + 1][k1], ids[jj + 1][k]];
                if q[0] != q[1] && q[1] != q[2] && q[0] != q[2] {
                    kit.tri(q[0], q[1], q[2]);
                }
                if q[0] != q[2] && q[2] != q[3] && q[0] != q[3] {
                    kit.tri(q[0], q[2], q[3]);
                }
            }
        }
    }
    edge
}

/// **Lend what was built since `from` the shade's light**, a top more than a
/// face (`look::stone::lent`).
fn lend(kit: &mut Kit, from: usize, p: &Palette, hung: bool) {
    kit.recolour(from, |_, n, c| {
        let b = look::stone::lent(p, n.y, hung);
        [c[0] * b.tint[0], c[1] * b.tint[1], c[2] * b.tint[2], b.gain]
    });
}

/// The mottle of a flat top, across it.
fn mottle(seed: u32, x: f32, z: f32) -> f32 {
    fbm(seed ^ 0x77, x * 0.45 + 11.0, z * 0.45 + 11.0)
}

// ---------------------------------------------------------------------------
// The stones
// ---------------------------------------------------------------------------

/// **A round stone of the course**, in the box's own coordinates about its
/// middle: `radii` are the solid's, across its foot and its top, `height` its
/// height, `seed` the stone's. `near` is whether it is seen close.
pub fn round(
    kind: Kind,
    solid: &Solid,
    radii: (f32, f32),
    height: f32,
    seed: u32,
    p: &Palette,
    near: bool,
) -> Mesh {
    let (bottom, top) = radii;
    let base = solid.min.y.to_f32_for_render();
    let mut kit = Kit::new();
    match kind {
        Kind::Step | Kind::Plate => {
            grounded(&mut kit, kind, (bottom, top), height, base, seed, p, near)
        }
        Kind::Float => hung_round(&mut kit, solid, (bottom, top), height, seed, p, near),
        Kind::Broken => broken(&mut kit, (bottom, top), height, seed, p, near),
        Kind::Slab | Kind::Root => {}
    }
    kit.build()
}

/// Which of a few stones a seed is, as a tone (`look::stone::tone`): 0 cool
/// and dark, 1 warm and pale.
fn tone_of(seed: u32) -> f32 {
    hash01(seed, 5, 77)
}

/// Under this reach (the far point of its top from its middle, metres) a top
/// is small: one short crack or none. Over [`BIG`] a branch leaves its main one.
const SMALL: f32 = 1.8;
const BIG: f32 = 2.6;

/// **A flat polygon, filled**, by clipping ears off it: `ring` in either
/// turn, not crossing itself. No point is added, so no fan has a middle.
fn fill(kit: &mut Kit, ring: &[Vec2], y: f32, c: [f32; 3]) {
    let n = ring.len();
    if n < 3 {
        return;
    }
    let area: f32 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
    let turn = area.signum();
    let ids: Vec<u32> = ring
        .iter()
        .map(|v| kit.vert(Vec3::new(v.x, y, v.y), Vec3::Y, c, 1.0))
        .collect();
    let mut left: Vec<usize> = (0..n).collect();
    while left.len() >= 3 {
        let m = left.len();
        let corner = |i: usize| {
            let (a, b, c) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
            [a, b, c]
        };
        let bend = |[a, b, c]: [usize; 3]| (ring[b] - ring[a]).perp_dot(ring[c] - ring[b]) * turn;
        let holds = |t: [usize; 3]| {
            let side = |i: usize, at: Vec2| {
                let (a, b) = (ring[t[i]], ring[t[(i + 1) % 3]]);
                (b - a).perp_dot(at - a) * turn
            };
            left.iter()
                .any(|&k| !t.contains(&k) && (0..3).all(|i| side(i, ring[k]) > 1e-6))
        };
        // The fattest ear there is, so no sliver runs across the stone.
        let fat = |t: [usize; 3]| {
            let [a, b, c] = t.map(|k| ring[k]);
            let long = a
                .distance_squared(b)
                .max(b.distance_squared(c))
                .max(c.distance_squared(a));
            bend(t) / long.max(1e-9)
        };
        let ear = (0..m)
            .filter(|&i| bend(corner(i)) > 1e-7 && !holds(corner(i)))
            .max_by(|&i, &j| fat(corner(i)).total_cmp(&fat(corner(j))));
        // Only points on one line are left to choose from: drop the flattest.
        let i = ear.unwrap_or_else(|| {
            (0..m)
                .min_by(|&i, &j| bend(corner(i)).abs().total_cmp(&bend(corner(j)).abs()))
                .unwrap_or(0)
        });
        let [a, b, c] = corner(i);
        if bend([a, b, c]).abs() > 1e-7 {
            kit.tri(ids[a], ids[b], ids[c]);
        }
        left.remove(i);
    }
}

/// A patch against the rim: the run of the edge it takes, and its own inner
/// line, from the run's end back to its start.
struct Patch {
    from: usize,
    len: usize,
    inner: Vec<Vec2>,
}

/// One flat polygon of a top and its colour.
type Piece = (Vec<Vec2>, [f32; 3]);

/// The area a polygon holds, or none if it crosses itself.
fn held(ring: &[Vec2]) -> Option<f32> {
    let n = ring.len();
    let turn = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    for i in 0..n {
        for j in i + 2..n {
            let (a, b, c, d) = (ring[i], ring[(i + 1) % n], ring[j], ring[(j + 1) % n]);
            if (j + 1) % n != i
                && turn(a, b, c) * turn(a, b, d) < -1e-10
                && turn(c, d, a) * turn(c, d, b) < -1e-10
            {
                return None;
            }
        }
    }
    let twice: f32 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
    Some(twice.abs() * 0.5)
}

/// **A flat top**, inside the edge `edge` (bearings ascending) at height `y`.
/// One fracture runs across it, edge to edge, off its middle and bent once or
/// twice, the tone stepping clean from one side of it to the other; a large
/// top has a shorter branch off it that dies on the way; a small one has one
/// short crack in from its edge, or none. Moss and damp lie in small patches
/// against the rim. All of it in the one plane, nothing over anything: what is
/// drawn flat is what feet stand on. Far, the same two slabs of tone.
fn slabs(edge: &[Vec2], seed: u32, p: &Palette, near: bool, plain: u32) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let n = edge.len();
    let h = |i: u32| hash01(seed, i, 0x200);
    let reach = edge.iter().map(|v| v.length()).fold(0.0, f32::max);
    let tone = tone_of(seed);
    let base = look::stone::top(p, mottle(seed, 0.0, 0.0), 0.0);
    let slab = |t: f32| look::stone::tone(look::stone::patch(base, t), tone);
    let dark = look::stone::tone(look::stone::crack(p), tone);
    let moss = look::stone::tone(look::stone::moss(p, base, 0.9), tone);
    let damp = look::stone::tone(look::stone::damp(p, base, 0.9), tone);

    // Across a long top's short way; a round one any way at all.
    let span = edge.iter().fold(Vec2::ZERO, |a, v| a.max(v.abs()));
    let along = if span.x > 1.25 * span.y {
        Vec2::X
    } else if span.y > 1.25 * span.x {
        Vec2::Y
    } else {
        Vec2::from_angle(h(1) * std::f32::consts::TAU)
    };
    let across = along.perp();
    let small = reach < SMALL;
    // Where the fracture meets the edge: the points nearest a line off the middle.
    let extent = edge.iter().map(|v| v.dot(along).abs()).fold(0.0, f32::max);
    let off = extent * (0.14 + 0.24 * h(2)) * if h(3) > 0.5 { 1.0 } else { -1.0 };
    let meets = |side: f32| {
        (0..n)
            .filter(|&i| edge[i].dot(across) * side > 0.0)
            .min_by(|&i, &j| {
                let d = |k: usize| (edge[k].dot(along) - off).abs();
                d(i).total_cmp(&d(j))
            })
    };
    let ends = match (small || plain >= 3, meets(-1.0), meets(1.0)) {
        (false, Some(a), Some(b)) if a != b => Some((a, b)),
        _ => None,
    };

    // Patches: moss on most tops, damp on some, clear of the fracture's ends.
    let mut patches: Vec<Patch> = Vec::new();
    if near && plain == 0 {
        for (q, share) in [(0u32, 0.65), (1, 0.4)] {
            let k = 20 + q * 10;
            if h(k) > share {
                continue;
            }
            let len = if n > 9 {
                2 + (h(k + 1) * 2.0) as usize
            } else {
                2
            };
            let from = (h(k + 2) * n as f32) as usize % n;
            let taken = |i: usize| {
                let i = i % n;
                ends.is_some_and(|(a, b)| {
                    let by = |e: usize| (i + n - e) % n <= 1 || (e + n - i) % n <= 1;
                    by(a) || by(b)
                }) || patches
                    .iter()
                    .any(|p| (i + n + 1 - p.from) % n <= p.len + 2)
            };
            if len + 1 >= n / 2 || (0..=len).any(|i| taken(from + i)) {
                continue;
            }
            // The run's own points drawn in toward the middle, each by its
            // own depth: in the edge's own order, so the line cannot cross.
            let deep = (0.3 + 0.35 * h(k + 3)).min(reach * 0.22);
            let on = |j: usize| edge[(from + j) % n];
            let pull = |at: Vec2, i: u32| {
                let by = deep * (0.5 + 0.8 * h(k + 4 + i)) / at.length().max(1.0);
                at * (1.0 - by.min(0.6))
            };
            // From the run's end back to its start.
            let mut inner = vec![pull(on(len).lerp(on(len - 1), 0.5), 0)];
            inner.extend((1..len).rev().map(|j| pull(on(j), j as u32)));
            inner.push(pull(on(0).lerp(on(1), 0.5), 4));
            patches.push(Patch { from, len, inner });
        }
    }
    for (i, patch) in patches.iter().enumerate() {
        let mut ring: Vec<Vec2> = (0..=patch.len)
            .map(|j| edge[(patch.from + j) % n])
            .collect();
        ring.extend(&patch.inner);
        // The second is damp, unless it is the only one and the dice say so.
        let green = i == 0 && (patches.len() > 1 || h(40) > 0.3);
        pieces.push((ring, if green { moss } else { damp }));
    }
    // The edge from point `a` round to `b`, patches cut out of it.
    let arc = |a: usize, b: usize, out: &mut Vec<Vec2>| {
        let mut i = a;
        loop {
            out.push(edge[i]);
            if i == b {
                break;
            }
            if let Some(patch) = patches.iter().find(|p| p.from == i) {
                out.extend(patch.inner.iter().rev());
                i = (i + patch.len) % n;
            } else {
                i = (i + 1) % n;
            }
        }
    };

    let inside = |at: Vec2, margin: f32| {
        (0..n).all(|i| {
            let (p, q) = (edge[i], edge[(i + 1) % n]);
            (q - p).perp_dot(at - p) > margin * p.distance(q)
        })
    };
    let Some((a, b)) = ends else {
        // One slab. Half of the small ones have a short crack in from the edge.
        let t = 0.2 + 0.7 * h(4);
        let want = (h(5) * n as f32) as usize;
        let from = (0..n)
            .map(|i| (want + i) % n)
            .find(|&i| patches.iter().all(|p| (i + n - p.from) % n > p.len))
            .unwrap_or(0);
        let mut ring = Vec::new();
        arc((from + 1) % n, from, &mut ring);
        let at = edge[from];
        let tip = at * (0.5 + 0.2 * h(7)) + at.perp().normalize_or_zero() * (h(8) - 0.5) * 0.2;
        // Only where it has room: inside the top and clear of every patch.
        let clear = inside(tip, 0.12)
            && patches.iter().all(|p| {
                p.inner.iter().all(|&v| {
                    let t = ((v - at).dot(tip - at) / (tip - at).length_squared().max(1e-6))
                        .clamp(0.0, 1.0);
                    v.distance(at.lerp(tip, t)) > 0.45
                })
            });
        if near && h(6) > 0.5 && clear && plain < 2 {
            // A slit: the edge point parts in two round the crack's tip.
            let (before, after) = (edge[(from + n - 1) % n], edge[(from + 1) % n]);
            let back = at.lerp(before, (0.08 / at.distance(before).max(1e-3)).min(0.3));
            let on = at.lerp(after, (0.08 / at.distance(after).max(1e-3)).min(0.3));
            ring.pop();
            ring.extend([back, tip, on]);
            pieces.push((vec![back, on, tip], dark));
        }
        pieces.push((ring, slab(t)));
        return pieces;
    };

    // The fracture, from `a` to `b`, its bends shoved to one side or the other.
    let (s, e) = (edge[a], edge[b]);
    let normal = (e - s).perp().normalize_or_zero();
    let bent = if plain >= 2 { 0.0 } else { 0.36 };
    let shove = |i: u32| (h(i) - 0.5) * bent * reach.min(s.distance(e) * 0.6);
    let bends: Vec<Vec2> = if h(9) > 0.5 {
        vec![
            s.lerp(e, 0.3 + 0.1 * h(10)) + normal * shove(11),
            s.lerp(e, 0.68) + normal * shove(12) * 0.6,
        ]
    } else {
        vec![s.lerp(e, 0.35 + 0.3 * h(10)) + normal * shove(11)]
    };
    let line: Vec<Vec2> = [s].into_iter().chain(bends).chain([e]).collect();
    let last = line.len() - 1;
    let width = 0.045 + 0.03 * h(13);
    // Each side's copy of the line: half a width off it, closed at the ends.
    let side = |sign: f32| -> Vec<Vec2> {
        (0..=last)
            .map(|i| {
                if !near || i == 0 || i == last {
                    line[i]
                } else {
                    line[i] + normal * width * sign
                }
            })
            .collect()
    };
    // Which side of `normal` the arc from `b` round to `a` lies on.
    let mid = edge[(b + ((a + n - b) % n) / 2) % n];
    let sign = if (mid - s).dot(normal) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let (mine, theirs) = (side(sign), side(-sign));
    let step = if h(14) > 0.5 {
        (1.0, 0.05)
    } else {
        (0.05, 1.0)
    };

    // The branch: from along the first leg, into the slab on `sign`'s side.
    let branch = (near && reach > BIG && plain < 2).then(|| {
        let leg = line[1] - line[0];
        let f = 0.55 + 0.25 * h(15);
        // On the slab's own side of the crack.
        let root = mine[0].lerp(mine[1], f);
        let dir = leg.normalize_or_zero();
        let away = normal * sign;
        let angle = 0.8 + 0.45 * h(16);
        let way = dir * angle.cos() + away * angle.sin();
        let tip = root + way * reach * (0.3 + 0.15 * h(17));
        (root, dir, tip)
    });
    // Only if it dies inside the top and clear of the patches.
    let branch = branch.filter(|&(_, _, tip)| {
        inside(tip, 0.3)
            && patches
                .iter()
                .all(|p| p.inner.iter().all(|v| v.distance(tip) > 0.7))
    });

    let mut ring = Vec::new();
    arc(b, a, &mut ring);
    // Back along the fracture from `a` to `b`, out round the branch on the way.
    for (i, &bend) in mine.iter().enumerate().take(last).skip(1) {
        if i == 1
            && let Some((root, dir, tip)) = branch
        {
            let (near_side, far_side) = (root - dir * 0.09, root + dir * 0.09);
            ring.extend([near_side, tip, far_side]);
            pieces.push((vec![near_side, far_side, tip], dark));
        }
        ring.push(bend);
    }
    pieces.push((ring, slab(step.0)));
    let mut ring = Vec::new();
    arc(a, b, &mut ring);
    ring.extend(theirs[1..last].iter().rev());
    pieces.push((ring, slab(step.1)));
    if near {
        let mut crack: Vec<Vec2> = mine.clone();
        if let Some((root, dir, _)) = branch {
            crack.splice(1..1, [root - dir * 0.09, root + dir * 0.09]);
        }
        crack.extend(theirs[1..last].iter().rev());
        pieces.push((crack, dark));
    }
    pieces
}

/// **Lay a top** ([`slabs`]). Where an awkward outline would make its pieces
/// cross or overlap, lay it again plainer: no patches, then a straight crack,
/// then none.
fn cap(kit: &mut Kit, edge: &[Vec2], y: f32, seed: u32, p: &Palette, near: bool) {
    let whole = held(edge).unwrap_or(0.0);
    for plain in 0..4 {
        let pieces = slabs(edge, seed, p, near, plain);
        let filled = pieces
            .iter()
            .try_fold(0.0, |sum, (ring, _)| Some(sum + held(ring)?));
        if plain == 3 || filled.is_some_and(|f| (f - whole).abs() < 0.003 * whole) {
            for (ring, c) in &pieces {
                fill(kit, ring, y, *c);
            }
            return;
        }
    }
}

/// How far the drawn edge of a top may stand inside its solid's, metres: a
/// jump is judged by it.
pub const EDGE_BITE: f32 = 0.13;

/// **A hung disc's outline**, seen from above: straight fractures between
/// corners on the solid's own edge, some of them bitten into, never more than
/// [`EDGE_BITE`] inside it. `near` has the bites.
fn broken_round(r: f32, seed: u32, near: bool) -> Vec<Vec2> {
    let tau = std::f32::consts::TAU;
    let flat = 0.11_f32.min(r * 0.12);
    let n = ((0.7 * tau / (1.0 - flat / r).acos()).ceil() as usize).clamp(7, 24);
    // Far, the rim's extra cut of a few centimetres is under a pixel or two.
    let n = if near { n } else { n.min(13) };
    let turn = hash01(seed, 9, 12) * tau;
    let angle = |k: usize| {
        let j = hash01(seed, (k % n) as u32, 0x61) - 0.5;
        turn + (k as f32 + 0.4 * j) / n as f32 * tau
    };
    let corner = |a: f32| Vec2::new(a.cos(), a.sin()) * r * 0.998;
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b) = (angle(k), angle(k + 1));
        out.push(corner(a));
        let h = hash01(seed, k as u32, 0x62);
        if near && h > 0.4 {
            let m = lerp(a, b, 0.3 + 0.4 * hash01(seed, k as u32, 0x63));
            let chord = corner(a).lerp(corner(b), 0.5).length();
            let deep = lerp(chord, r - EDGE_BITE, (h - 0.4) / 0.6);
            out.push(Vec2::new(m.cos(), m.sin()) * deep.min(chord));
        }
    }
    out
}

/// **A slab's outline**: its rectangle, broken along every side and chipped at
/// every corner, never more than [`EDGE_BITE`] inside it.
pub(crate) fn broken_square(hx: f32, hz: f32, seed: u32, near: bool) -> Vec<Vec2> {
    let corners = [
        Vec2::new(hx, -hz),
        Vec2::new(hx, hz),
        Vec2::new(-hx, hz),
        Vec2::new(-hx, -hz),
    ];
    let mut out = Vec::new();
    for s in 0..4 {
        let (a, b) = (corners[s], corners[(s + 1) % 4]);
        let along = (b - a).normalize_or_zero();
        let inward = Vec2::new(-along.y, along.x);
        let len = a.distance(b);
        let h = |i: usize, q: u32| hash01(seed, (s * 16 + i) as u32, 0x70 + q);
        let chip = |q: u32| (0.1 + 0.17 * h(15, q)).min(len * 0.2);
        out.push(a + along * chip(0));
        let steps = ((len / if near { 1.1 } else { 2.4 }) as usize).clamp(1, 7);
        for i in 1..=steps {
            let f = (i as f32 + 0.5 * (h(i, 1) - 0.5)) / (steps + 1) as f32;
            let deep = EDGE_BITE * h(i, 2);
            out.push(a + along * len * f + inward * deep);
        }
        out.push(b - along * chip(1));
    }
    out
}

/// The far rim's width and depth, metres.
const FAR_RIM: f32 = 0.11;

/// A broken rock's recipe: [`rock`].
struct Rock<'a> {
    /// The edge of its top, bearings ascending.
    outline: &'a [Vec2],
    /// Its height, metres; it is drawn about its middle.
    h: f32,
    seed: u32,
    /// A round solid's radii at its foot and its top, which nothing may pass.
    cone: Option<(f32, f32)>,
    /// Faces round the middle of its underside, at most.
    faces: usize,
    /// Whether its top is seen: a lump's is inside the stone over it.
    topped: bool,
}

/// **A rock broken off the roof**: a flat cracked top, a chipped rim of uneven
/// depth, and flat fracture faces stepping in, past a ledge or two, to a
/// broken bottom off its middle. Every point of it is inside the solid (which
/// is convex, so every face is too).
fn rock(kit: &mut Kit, r: &Rock, p: &Palette, near: bool) {
    let m = r.outline.len();
    let (h, seed) = (r.h, r.seed);
    let (top, foot) = (h * 0.5, -h * 0.5);
    let hash = |a: usize, b: u32| hash01(seed, a as u32, 0x300 + b);
    let tone = tone_of(seed);
    // The rim. The top runs out to the solid's own edge, pale for a band of
    // uneven width, and its arris is chipped away under it to an uneven
    // depth, so the line round it is no even stripe.
    let inside = |at: Vec2, y: f32| match r.cone {
        Some((under, over)) => {
            at.clamp_length_max(under + (over - under) * ((y - foot) / h).clamp(0.0, 1.0) - 0.005)
        }
        None => at,
    };
    // Far, the rim is the climb's sign from below: one width, a hand wide.
    let lip: Vec<Vec3> = (0..m)
        .map(|k| {
            let drop = if near {
                0.05 + 0.19 * hash(k, 1) * hash(k, 2).sqrt()
            } else {
                FAR_RIM
            }
            .min(h * 0.25);
            let at = r.outline[k];
            let at = inside(
                at * (1.0 - 0.05 * hash(k, 5) / at.length().max(0.5)),
                top - drop,
            );
            Vec3::new(at.x, top - drop, at.y)
        })
        .collect();
    let edge: Vec<Vec2> = (0..m)
        .map(|k| {
            let at = r.outline[k];
            let inset = if near {
                0.05 + 0.17 * hash(k, 3) * hash(k, 13)
            } else {
                FAR_RIM
            };
            at * (1.0 - inset / at.length().max(0.5))
        })
        .collect();
    let rim_from = kit.len();
    for k in 0..m {
        let out = r.outline[k].normalize_or_zero();
        let worn = hash(k, 4);
        let c = look::stone::worn_lip(p, mottle(seed, lip[k].x, lip[k].z), worn);
        let c = if worn > 0.9 {
            look::stone::moss(p, c, 0.8)
        } else {
            c
        };
        let chip = look::tint::mix(c, look::stone::face(p, 0.6, 0.0, 0.0), 0.5 * hash(k, 14));
        let (c, chip) = if near {
            (look::stone::tone(c, tone), look::stone::tone(chip, tone))
        } else {
            // Pale all round, on every stone.
            let pale = look::tint::mix(
                look::stone::lip(p),
                look::stone::top(p, mottle(seed, lip[k].x, lip[k].z), 0.0),
                0.12,
            );
            (pale, pale)
        };
        let at = r.outline[k];
        kit.vert(Vec3::new(edge[k].x, top, edge[k].y), Vec3::Y, c, 1.0);
        // Far, the band runs straight from the top to the chip.
        if near {
            kit.vert(
                Vec3::new(at.x, top, at.y),
                Vec3::new(out.x * 0.4, 1.0, out.y * 0.4),
                c,
                1.0,
            );
        }
        kit.vert(lip[k], Vec3::new(out.x, 0.6, out.y), chip, 1.0);
    }
    let each = if near { 3 } else { 2 };
    for k in 0..m {
        let (a, b) = (
            (rim_from + each * k) as u32,
            (rim_from + each * ((k + 1) % m)) as u32,
        );
        // Wound by where they are, not by their leaned normals: under a
        // cone's lip the chip faces down, and wound the other way it is a
        // hole.
        let axis = Vec3::new(0.0, top - 0.3, 0.0);
        for i in 0..each as u32 - 1 {
            kit.tri_about(a + i, b + i, b + i + 1, axis);
            kit.tri_about(a + i, b + i + 1, a + i + 1, axis);
        }
    }
    cap(kit, &edge, top, seed, p, near && r.topped);

    // Under the rim. A ring is a few of the outline's own bearings, drawn in
    // and let down, each by its own share; `off` shifts it off the middle.
    let off = Vec2::new(hash(1, 5) - 0.5, hash(2, 5) - 0.5)
        * r.outline
            .iter()
            .map(|v| v.length())
            .fold(f32::MAX, f32::min)
        * 0.5;
    let k_of = r.faces.min(m).max(4);
    // A slab's own rectangle, which nothing may pass.
    let half = r.outline.iter().fold(Vec2::ZERO, |a, v| a.max(v.abs()));
    let ring = |level: u32, depth: (f32, f32), share: (f32, f32), slide: f32| -> Vec<(f32, Vec3)> {
        let mut out: Vec<(f32, Vec3)> = (0..k_of)
            .map(|i| {
                let j = (i * m / k_of + level as usize) % m;
                let q = 16 * level + 8;
                // Every other corner or so stands out: masses, not a cone.
                let proud = hash(i, q);
                let f = lerp(share.0, share.1, proud * proud * (3.0 - 2.0 * proud));
                let y = top - h * lerp(depth.0, depth.1, hash(i, q + 1));
                let y = y.min(lip[j].y - 0.04).max(foot);
                let mut at = r.outline[j] * f + off * slide;
                at = inside(at.clamp(-half, half), y);
                let around = at.y.atan2(at.x);
                (around, Vec3::new(at.x, y, at.y))
            })
            .collect();
        // By bearing: the shift can carry one past its neighbour, and faces
        // stitched out of order fold over and show as holes.
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    };
    let deep = h > 0.9;
    let mut rings: Vec<Vec<(f32, Vec3)>> = vec![
        r.outline
            .iter()
            .zip(&lip)
            .map(|(o, &l)| (o.y.atan2(o.x), l))
            .collect(),
    ];
    let slab = r.cone.is_none();
    if near && deep {
        rings.push(ring(
            0,
            (0.25, 0.6),
            if slab { (0.86, 1.0) } else { (0.76, 1.0) },
            0.2,
        ));
    }
    rings.push(ring(
        1,
        if deep { (0.62, 1.0) } else { (0.7, 1.0) },
        if slab { (0.55, 0.9) } else { (0.52, 0.95) },
        0.7,
    ));
    let under_from = kit.len();
    let mut count = 0usize;
    let mut facet = |kit: &mut Kit, a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1e-9 {
            return;
        }
        let n = n.normalize();
        count += 1;
        let mid = (a + b + c) / 3.0;
        let shade = 0.3 + 0.4 * hash(count, 6);
        let joint = if hash(count, 7) > 0.88 { 0.45 } else { 0.0 };
        let face = look::stone::face(p, shade, joint, in_the_lip(top - mid.y) * 0.8);
        let under = look::stone::under(p, shade, (top - mid.y) / h);
        let col = look::tint::mix(face, under, 0.7 * smooth(0.25, 0.9, -n.y));
        let col = if mid.y > top - 0.5 && hash(count, 9) > 0.93 {
            look::stone::moss(p, col, 0.6)
        } else {
            col
        };
        kit.poly(&[a, b, c], n, look::stone::tone(col, tone));
    };
    let tau = std::f32::consts::TAU;
    for pair in rings.windows(2) {
        let (up, low) = (&pair[0], &pair[1]);
        // Both rings from their first bearing on, stitched by bearing.
        let start = up[0].0;
        let from = |v: &[(f32, Vec3)]| -> (usize, Vec<f32>) {
            let turn = |a: f32| (a - start).rem_euclid(tau);
            let first = (0..v.len())
                .min_by(|&i, &j| turn(v[i].0).total_cmp(&turn(v[j].0)))
                .unwrap_or(0);
            let mut a: Vec<f32> = (0..v.len())
                .map(|i| turn(v[(first + i) % v.len()].0))
                .collect();
            a.push(a[0] + tau);
            (first, a)
        };
        let (fu, au) = from(up);
        let (fl, al) = from(low);
        let (mut i, mut j) = (0, 0);
        while i < up.len() || j < low.len() {
            let u = up[(fu + i) % up.len()].1;
            let l = low[(fl + j) % low.len()].1;
            if j >= low.len() || (i < up.len() && au[i + 1] <= al[j + 1]) {
                facet(kit, u, up[(fu + i + 1) % up.len()].1, l);
                i += 1;
            } else {
                facet(kit, u, low[(fl + j + 1) % low.len()].1, l);
                j += 1;
            }
        }
    }
    // The broken bottom: the last ring to a point off the middle.
    let last = &rings[rings.len() - 1];
    let mut end = off * 0.35;
    if let Some((under, _)) = r.cone {
        end = end.clamp_length_max(under * 0.8);
    }
    let end = Vec3::new(end.x, foot, end.y);
    for i in 0..last.len() {
        facet(kit, end, last[i].1, last[(i + 1) % last.len()].1);
    }
    // What hangs is lit from below by the lake: lean its normals to the sky.
    kit.lift_normals(under_from, 0.35);
}

/// The darker band the lake leaves on a stone at its waterline, 0..1.
fn wetness(wy: f32) -> f32 {
    if wy > 0.0 {
        1.0 - smooth(0.05, 0.55, wy)
    } else {
        1.0
    }
}

/// How far a point is in the lip's shadow, 0..1.
fn in_the_lip(down: f32) -> f32 {
    1.0 - smooth(0.0, 0.4, down)
}

#[allow(clippy::too_many_arguments)]
fn grounded(
    kit: &mut Kit,
    kind: Kind,
    (bottom, top): (f32, f32),
    height: f32,
    base: f32,
    seed: u32,
    p: &Palette,
    near: bool,
) {
    let plate = kind == Kind::Plate;
    let rim = move |a: f32| {
        if plate {
            // A broad, irregular outline: kidney or bean, never a circle.
            let s = seed;
            top * (0.975
                + 0.015 * (2.0 * a + hash01(s, 1, 31) * 6.0).sin()
                + 0.01 * (3.0 * a + hash01(s, 2, 31) * 6.0).cos())
        } else {
            top
        }
    };
    // How much wider than the top it is at a share of the height: the
    // simulation's cone.
    let w = move |t: f32| (bottom + (top - bottom) * t) / top;
    let sides = if near {
        ((top * 6.0) as usize).clamp(18, 34)
    } else {
        ((top * 2.0) as usize).clamp(8, 14)
    };
    // The waterline's rows, so the wet band is a band: a share of the height
    // at the lake's surface (world 0) and a hand under and over it.
    let t_of = |wy: f32| ((wy - base) / height).clamp(0.0, 1.0);
    let mut ts: Vec<f32> = vec![0.0];
    let dry = (base + height).max(0.0);
    let _ = dry;
    let lo_t = t_of(-0.5);
    let wl_t = t_of(0.0);
    let hi_t = t_of(0.35);
    let top_t = 1.0 - 0.45 / height;
    let mut push = |t: f32| {
        if t > *ts.last().unwrap_or(&0.0) + 0.002 && t < top_t {
            ts.push(t);
        }
    };
    if near {
        push(0.02);
        for f in [0.25, 0.5] {
            push(f * lo_t);
        }
        push(lo_t);
        push(wl_t);
        push(hi_t);
        for i in 1..=3 {
            push(lerp(hi_t, top_t, i as f32 / 4.0));
        }
    } else {
        // Far, the lake's wet band is one ring and the lip is another.
        push(wl_t);
    }
    push(top_t);
    let bevel = if plate {
        0.15_f32.min(height * 0.2)
    } else {
        0.16
    };
    let b = Body {
        h: height,
        base,
        seed,
        sides,
        rim: &rim,
        w: &w,
        ts,
        lump: if plate { (0.12, 0.05) } else { (0.2, 0.06) },
        jag: 0.0,
        bevel,
        closure: Closure::Flat,
        grain: if plate { 1.2 } else { 1.6 },
        rings: near,
        cuts: if plate { 2 } else { 6 },
        waist: if plate { 0.03 } else { 0.1 },
        closed: false,
    };
    let from = kit.len();
    let edge = body(kit, &b, &|v: &V| match v.zone {
        Zone::Cap | Zone::Bevel => {
            let worn = noise(seed ^ 0x29, v.a.cos() * 3.0 + 5.0, v.a.sin() * 3.0 + 5.0);
            let c = look::stone::worn_lip(p, v.k, worn);
            look::stone::tone(c, tone_of(seed))
        }
        Zone::Bottom => look::stone::face(p, 0.3, 0.0, 1.0),
        Zone::Side => {
            let crack = {
                let (c, s) = (v.a.cos(), v.a.sin());
                let r = noise(seed ^ 0x31, c * 1.9 + 3.0, s * 1.9 + v.wy * 0.25 + 3.0);
                smooth(0.9, 0.985, 1.0 - (2.0 * r - 1.0).abs())
            };
            let f = look::stone::face(p, v.k, crack, in_the_lip(v.down));
            look::stone::wet(p, f, wetness(v.wy))
        }
    });
    cap(kit, &edge, height * 0.5, seed, p, near);
    lend(kit, from, p, false);
}

fn hung_round(
    kit: &mut Kit,
    solid: &Solid,
    (bottom, top): (f32, f32),
    height: f32,
    seed: u32,
    p: &Palette,
    near: bool,
) {
    let lump = is_lump(solid);
    // The rock locked into a stone is another rock: not the stone's own tone.
    let seed = if is_flank(solid) { seed ^ 0x5a5 } else { seed };
    let outline = broken_round(top, seed, near && !lump);
    let from = kit.len();
    let faces = match (near, lump) {
        (true, false) => 7 + (seed % 3) as usize,
        (true, true) => 6,
        (false, _) => 4,
    };
    rock(
        kit,
        &Rock {
            outline: &outline,
            h: height,
            seed,
            cone: Some((bottom, top)),
            faces,
            topped: !lump,
        },
        p,
        near,
    );
    lend(kit, from, p, true);
}

/// **A long hung slab** (a rest, a shelf, the lookout), `own` its size lying
/// square about its middle (length along `x`, thickness, width along `z`),
/// to be turned by the caller; `lump` when it hangs under another. Roots are
/// not slabs: see [`root`].
pub fn slab(own: Vec3, seed: u32, p: &Palette, near: bool, lump: bool) -> Mesh {
    let outline = broken_square(own.x * 0.5, own.z * 0.5, seed, near && !lump);
    let mut kit = Kit::new();
    rock(
        &mut kit,
        &Rock {
            outline: &outline,
            h: own.y,
            seed,
            cone: None,
            faces: if near { 10 } else { 5 },
            topped: !lump,
        },
        p,
        near,
    );
    lend(&mut kit, 0, p, true);
    kit.build()
}

/// **A board of root**, `own` its size lying square (length along `x`,
/// thickness, width along `z`), to be turned: ridged grey wood, a worn pale
/// top, a rounded underside and strands hanging from it.
pub fn root(own: Vec3, base: f32, seed: u32, p: &Palette, near: bool) -> Mesh {
    let (hx, hz) = (own.x * 0.5, own.z * 0.5);
    // **A root is round**: one as broad as this and as thin would be a
    // squashed log, so it is as many roots side by side as keep each one's
    // section about as wide as it is deep, their tops worn to one footing.
    let n = crate::forms::logs_across(own.z, own.y);
    let wide = own.z / n as f32;
    let nth = if n > 1 { 6.0_f32 } else { 3.4 };
    // A rounded underside: a log's belly.
    let w = move |t: f32| (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt() * 0.92 + 0.04;
    let ts: Vec<f32> = if near {
        vec![0.3, 0.55, 0.78, 0.92]
    } else {
        vec![0.5, 0.85]
    };
    let mut kit = Kit::new();
    let top = hx.max(wide * 0.5);
    for i in 0..n {
        let seed = seed ^ (i as u32).wrapping_mul(0x9E37_79B1);
        let ridges = 9.0 + (seed % 5) as f32;
        let phase = hash01(seed, 3, 55) * std::f32::consts::TAU;
        let rim = move |a: f32| {
            let (c, s) = (a.cos().abs().max(1e-4), a.sin().abs().max(1e-4));
            let r = 1.0 / ((c / hx).powf(nth) + (s / (wide * 0.5)).powf(nth)).powf(1.0 / nth);
            r * (0.975 + 0.025 * (ridges * a + phase).cos())
        };
        let b = Body {
            h: own.y,
            base,
            seed,
            sides: if near { 34 } else { 14 },
            rim: &rim,
            w: &w,
            ts: ts.clone(),
            lump: (0.12, 0.02),
            jag: 0.0,
            bevel: 0.14_f32.min(own.y * 0.25),
            closure: Closure::Flat,
            grain: 1.4,
            rings: near,
            cuts: 0,
            waist: 0.0,
            closed: true,
        };
        let from = kit.len();
        body(&mut kit, &b, &|v: &V| match v.zone {
            Zone::Cap => {
                let k = mottle(seed, v.a.cos() * v.frac * top, v.a.sin() * v.frac * top);
                look::stone::root_top(p, k)
            }
            Zone::Bevel => look::stone::root_lip(p, v.k),
            Zone::Bottom | Zone::Side => {
                let ridge = 0.5 + 0.5 * (ridges * v.a + phase).cos();
                let c =
                    look::stone::bark(p, 0.35 * v.k + 0.45 * ridge, smooth(0.6, 1.0, v.t) * 0.5);
                look::tint::mix(c, look::stone::under(p, v.k, 0.0), 0.35 * (1.0 - v.t))
            }
        });
        let z = -hz + wide * (i as f32 + 0.5);
        for v in &mut kit.p[from..] {
            v[2] += z;
        }
    }
    kit.lift_normals(0, 0.25);
    lend(&mut kit, 0, p, true);
    // The rootlets: thin strands hanging from the belly, some long.
    let strands = if near { 5 } else { 2 };
    let y0 = -own.y * 0.5;
    for i in 0..strands {
        let key = i as u32 + 1;
        let a = hash01(seed, key, 61) * std::f32::consts::TAU;
        let x = a.cos() * hx * 0.55;
        let z = a.sin() * hz * 0.55;
        let len = (0.8 + 1.6 * hash01(seed, key, 62)).min(own.y * 2.0 + 1.0);
        let from = Vec3::new(x, y0 + own.y * 0.12, z);
        let to = from
            + Vec3::new(0.0, -len, 0.0)
            + Vec3::new(
                (hash01(seed, key, 63) - 0.5) * 0.6,
                0.0,
                (hash01(seed, key, 64) - 0.5) * 0.6,
            );
        let bark = look::stone::bark(p, 0.3, 0.0);
        kit.tube(from, to, 0.09, 0.015, 4, bark, None);
    }
    let _ = base;
    kit.build()
}

/// **A broken boulder of the rubble**: angular, faceted, flat on top where it
/// stands, each face its own tone and the fresh breaks pale. Built in the
/// box's coordinates, inside its cone.
fn broken(
    kit: &mut Kit,
    (bottom, top): (f32, f32),
    height: f32,
    seed: u32,
    p: &Palette,
    near: bool,
) {
    let rows = if near { 4usize } else { 2 };
    let sides = if near { 8usize } else { 5 };
    let tau = std::f32::consts::TAU;
    let y0 = -height * 0.5;
    let turn = hash01(seed, 9, 12) * tau;
    let ring = |j: usize| -> Vec<Vec3> {
        let t = j as f32 / (rows - 1) as f32;
        let cone = bottom + (top - bottom) * t;
        let last = j + 1 == rows;
        (0..sides)
            .map(|k| {
                let h = |q: u32| hash01(seed, (j * 16 + k) as u32, q);
                // Each ring turned off the one under it, each corner pulled
                // in by its own share and up or down by its own: broken, not
                // turned. The top ring stays at the top, flat.
                let a =
                    turn + (k as f32 + 0.5 * (h(13) - 0.5)) / sides as f32 * tau + 0.4 * j as f32;
                let pull = if j == 0 {
                    0.86
                } else if last {
                    0.88
                } else {
                    0.68
                };
                let r = cone * (pull + 0.12 * h(14)) * if last { 0.98 } else { 1.0 };
                let dy = if j == 0 || last {
                    0.0
                } else {
                    (h(17) - 0.5) * 0.35 * height / (rows - 1) as f32
                };
                Vec3::new(a.cos() * r, y0 + height * t + dy, a.sin() * r)
            })
            .collect()
    };
    let rs: Vec<Vec<Vec3>> = (0..rows).map(ring).collect();
    let from = kit.len();
    let wet = |y: f32| (1.0 - (y - y0) / (height * 0.3 + 0.05)).clamp(0.0, 1.0);
    for j in 0..rows - 1 {
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let q = [rs[j][k], rs[j][k1], rs[j + 1][k1], rs[j + 1][k]];
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            let out = Vec3::new(mid.x, 0.3, mid.z);
            // Each face is two triangles, each its own plane and its own
            // tone: a quad of a broken stone is never flat.
            let shade = hash01(seed, (j * 16 + k) as u32, 15);
            let fresh = if hash01(seed, (j * 16 + k) as u32, 16) > 0.68 {
                1.0
            } else {
                0.0
            };
            let c = look::stone::broken(p, shade, fresh, 0.4, wet(mid.y));
            let c2 = look::stone::broken(p, (shade + 0.35) % 1.0, 1.0 - fresh, 0.5, wet(mid.y));
            kit.poly(&[q[0], q[1], q[2]], out, c);
            kit.poly(&[q[0], q[2], q[3]], out, c2);
        }
    }
    // Its top: flat where it stands.
    let up = &rs[rows - 1];
    let c = look::stone::broken(p, 0.8, 0.0, 1.0, 0.0);
    let cap = look::tint::mix(c, look::stone::lip(p), 0.35);
    kit.poly(up, Vec3::Y, cap);
    lend(kit, from, p, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::ArenaId;

    fn positions(m: &Mesh) -> Vec<[f32; 3]> {
        m.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .map(|v| v.to_vec())
            .unwrap_or_default()
    }

    /// **The table finds the course's stones**: every foot boulder, every plate and
    /// hung stone in the plan is a kind, and the spires and the pillar are not.
    #[test]
    fn the_table_names_the_courses_stones() {
        let atlas = sim::atlas::underfall();
        let (mut steps, mut plates, mut floats, mut slabs, mut roots, mut broken) =
            (0, 0, 0, 0, 0, 0);
        for s in &atlas.solids {
            match kind_of(s) {
                Some(Kind::Step) => steps += 1,
                Some(Kind::Plate) => plates += 1,
                Some(Kind::Float) => floats += 1,
                Some(Kind::Slab) => slabs += 1,
                Some(Kind::Root) => roots += 1,
                Some(Kind::Broken) => broken += 1,
                None => {}
            }
        }
        let c = course::course();
        // A stone of the line is one solid and whatever is locked into it or hangs under it.
        let still = |f: &dyn Fn(&course::Stand) -> bool| -> usize {
            let kept = c.stands.iter().filter(|s| s.bob.is_none() && f(s));
            kept.map(|s| s.solids().len()).sum()
        };
        let lips = if seam::LAID { seam::LIPS.len() } else { 0 };
        assert_eq!(
            steps,
            still(&|s| s.sort == Sort::Boulder) + lips,
            "steps and their lips"
        );
        assert_eq!(plates, c.shore.len(), "plates");
        let hung = still(&|s| matches!(s.sort, Sort::Float | Sort::Bare));
        assert_eq!(floats, hung - c.shore.len(), "hung stones");
        assert_eq!(
            slabs,
            still(&|s| matches!(s.sort, Sort::Rest | Sort::Shelf | Sort::Lookout)),
            "slabs"
        );
        assert_eq!(roots, still(&|s| s.sort == Sort::Root), "roots");
        assert_eq!(
            broken,
            sim::underfall::layout::RUBBLE_STONES.len(),
            "rubble"
        );
    }

    /// **Every stone of the course is drawn inside its solid, its top at its
    /// top**: no vertex past the box, none above the top, and a flat cap at the
    /// top's own height covering most of its disc.
    #[test]
    fn every_stone_stays_in_its_solid_with_its_top_at_its_top() {
        let atlas = sim::atlas::underfall();
        let p = look::palette::of(ArenaId::UNDERFALL);
        let mut seen = 0;
        for s in &atlas.solids {
            let Some(kind) = kind_of(s) else { continue };
            let f = |v: sim::Fx| v.to_f32_for_render();
            let size = Vec3::new(
                f(s.max.x) - f(s.min.x),
                f(s.max.y) - f(s.min.y),
                f(s.max.z) - f(s.min.z),
            );
            for (near, seed) in [true, false]
                .into_iter()
                .flat_map(|n| [7u32, 11, 123, 9999, 31337].map(move |sd| (n, sd)))
            {
                let mesh = match s.shape {
                    Shape::Round { bottom, top, .. } => {
                        round(kind, s, (f(bottom), f(top)), size.y, seed, &p, near)
                    }
                    Shape::Turned {
                        half, half_wide, ..
                    } => {
                        let own = Vec3::new(f(half) * 2.0, size.y, f(half_wide) * 2.0);
                        if kind == Kind::Root {
                            root(own, f(s.min.y), seed, &p, near)
                        } else {
                            slab(own, seed, &p, near, is_lump(s))
                        }
                    }
                    _ => continue,
                };
                let ps = positions(&mesh);
                assert!(!ps.is_empty(), "{kind:?} is empty");
                let half = size.y * 0.5;
                let top_cap = ps.iter().filter(|v| (v[1] - half).abs() < 1e-4).count();
                for v in &ps {
                    assert!(v[1] <= half + 1e-4, "{kind:?} above its top: {}", v[1]);
                    // Rootlets hang below the box, as a form's roots may.
                    if kind != Kind::Root {
                        assert!(v[1] >= -half - 1e-4, "{kind:?} under its foot: {}", v[1]);
                    }
                    let flat = Vec2::new(v[0], v[2]);
                    match s.shape {
                        // Inside the cone at the vertex's own height.
                        Shape::Round { bottom, top, .. } => {
                            let t = ((v[1] + half) / size.y).clamp(0.0, 1.0);
                            let cone = f(bottom) + (f(top) - f(bottom)) * t;
                            assert!(
                                flat.length() <= cone + 1e-3,
                                "{kind:?} seed {seed} near {near}: {} out of a cone of {cone} at {}",
                                flat.length(),
                                v[1]
                            );
                        }
                        // Inside the turned rectangle, in its own axes.
                        Shape::Turned {
                            half, half_wide, ..
                        } => assert!(
                            v[0].abs() <= f(half) + 1e-3 && v[2].abs() <= f(half_wide) + 1e-3,
                            "{kind:?} seed {seed} near {near}: ({}, {}) out of {} x {}",
                            v[0],
                            v[2],
                            f(half),
                            f(half_wide)
                        ),
                        _ => {}
                    }
                }
                assert!(
                    top_cap >= 6,
                    "{kind:?} has no flat top at its top ({top_cap})"
                );
                seen += 1;
            }
        }
        assert!(seen > 200, "only {seen} stones looked at");
    }

    /// **A jump is judged by the drawn edge**: every outline of every hung disc
    /// and slab, at every point along it, is inside its solid and no further
    /// inside than [`EDGE_BITE`] (a slab's chipped corners a hair more).
    #[test]
    fn a_broken_edge_stays_by_the_solids_edge() {
        let along = |o: &[Vec2], f: &mut dyn FnMut(Vec2)| {
            for k in 0..o.len() {
                for i in 0..8 {
                    f(o[k].lerp(o[(k + 1) % o.len()], i as f32 / 8.0));
                }
            }
        };
        for seed in [7u32, 11, 123, 9999, 31337] {
            for near in [true, false] {
                for r in [1.0f32, 1.65, 2.3, 3.0, 4.3] {
                    let mut worst = 0.0f32;
                    let mut out = f32::MIN;
                    along(&broken_round(r, seed, near), &mut |at| {
                        worst = worst.max(r - at.length());
                        out = out.max(at.length() - r);
                    });
                    let most = if near { 0.15 } else { 0.3 };
                    assert!(out <= 0.0 && worst <= most, "disc {r}: {out} {worst}");
                }
                for (hx, hz) in [(2.8f32, 2.1f32), (4.3, 3.3), (1.55, 1.13), (6.4, 6.4)] {
                    let mut worst = 0.0f32;
                    let mut out = f32::MIN;
                    along(&broken_square(hx, hz, seed, near), &mut |at| {
                        let inside = (hx - at.x.abs()).min(hz - at.y.abs());
                        worst = worst.max(inside);
                        out = out.max(-inside);
                    });
                    assert!(
                        out <= 1e-4 && worst <= 0.16,
                        "slab {hx}x{hz}: {out} {worst}"
                    );
                }
            }
        }
    }

    /// **No holes**: every face of a broken stone is wound to face out, so
    /// no edge is walked the same way twice (a face wound backwards is culled,
    /// and shows as a black notch).
    #[test]
    fn a_broken_stone_has_no_face_turned_in() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        for (own, seed) in [
            (Vec3::new(6.0, 1.8, 4.0), 7u32),
            (Vec3::new(8.6, 0.7, 6.6), 123),
            (Vec3::new(3.1, 1.2, 2.3), 9999),
        ] {
            for near in [true, false] {
                let mut kit = Kit::new();
                let cone = (own.x * 0.275, own.x * 0.5);
                let outline = broken_round(cone.1, seed, near);
                rock(
                    &mut kit,
                    &Rock {
                        outline: &outline,
                        h: own.y,
                        seed,
                        cone: Some(cone),
                        faces: 8,
                        topped: true,
                    },
                    &p,
                    near,
                );
                for mesh in [kit.build(), slab(own, seed, &p, near, false)] {
                    let ps = positions(&mesh);
                    let ix: Vec<usize> = mesh.indices().unwrap().iter().collect();
                    let at = |i: usize| ps[i].map(|v| (v * 2000.0).round() as i64);
                    let mut walked = HashSet::new();
                    for t in ix.chunks(3) {
                        let c = [at(t[0]), at(t[1]), at(t[2])];
                        if c[0] == c[1] || c[1] == c[2] || c[2] == c[0] {
                            continue;
                        }
                        for i in 0..3 {
                            assert!(
                                walked.insert((c[i], c[(i + 1) % 3])),
                                "seed {seed} near {near}: a face turned in at {:?}",
                                c[i]
                            );
                        }
                    }
                }
            }
        }
    }

    /// **A top is covered once**: its pieces add up to the edge's own area,
    /// every one of them on the one plane, near and far.
    #[test]
    fn a_top_is_filled_with_no_gap_and_no_overlap() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        for seed in 0..400u32 {
            let r = 1.2 + (seed % 9) as f32 * 0.4;
            for near in [true, false] {
                let edge = if seed % 2 == 0 {
                    broken_round(r, seed, near)
                } else {
                    broken_square(r, r * 0.55, seed, near)
                };
                let n = edge.len();
                let area: f32 = (0..n).map(|i| edge[i].perp_dot(edge[(i + 1) % n])).sum();
                let mut kit = Kit::new();
                cap(&mut kit, &edge, 0.5, seed, &p, near);
                let mesh = kit.build();
                let ps = positions(&mesh);
                assert!(ps.iter().all(|v| v[1] == 0.5));
                let ix: Vec<usize> = mesh.indices().unwrap().iter().collect();
                let filled: f32 = ix
                    .chunks(3)
                    .map(|t| {
                        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec2::new(ps[i][0], ps[i][2]));
                        (b - a).perp_dot(c - a).abs()
                    })
                    .sum();
                assert!(
                    (filled - area.abs()).abs() < 0.004 * area.abs(),
                    "seed {seed} near {near}: {filled} of {}",
                    area.abs()
                );
            }
        }
    }

    /// The same stone is built the same twice, and its far form reaches as
    /// deep as its near one: nothing jumps as it changes detail.
    #[test]
    fn a_stone_is_the_same_twice_and_near_and_far_agree() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let own = Vec3::new(6.0, 1.8, 4.0);
        let near = positions(&slab(own, 7, &p, true, false));
        assert_eq!(near, positions(&slab(own, 7, &p, true, false)));
        let far = positions(&slab(own, 7, &p, false, false));
        for axis in 0..3 {
            let span = |v: &[[f32; 3]]| {
                let low = v.iter().map(|a| a[axis]).fold(f32::MAX, f32::min);
                let high = v.iter().map(|a| a[axis]).fold(f32::MIN, f32::max);
                (low, high)
            };
            let (a, b) = (span(&near), span(&far));
            assert!(
                (a.0 - b.0).abs() < 0.3 && (a.1 - b.1).abs() < 0.3,
                "{a:?} {b:?}"
            );
        }
    }

    /// A far stone is under two fifths of a near one.
    #[test]
    fn a_far_stone_is_cheap() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let solid = sim::arena::Solid::round(
            sim::Fx::ratio(0, 1),
            sim::Fx::ratio(0, 1),
            sim::Fx::ratio(-450, 100),
            sim::Fx::ratio(245, 100),
            sim::Fx::ratio(300, 100),
            sim::Fx::ratio(250, 100),
            sim::arena::Material::Rock,
        );
        for (kind, h) in [(Kind::Step, 6.95), (Kind::Float, 1.0), (Kind::Plate, 0.9)] {
            let n = positions(&round(kind, &solid, (3.0, 2.5), h, 7, &p, true)).len();
            let f = positions(&round(kind, &solid, (3.0, 2.5), h, 7, &p, false)).len();
            let old = positions(&super::super::shore::boulder(
                (3.0, 2.5),
                h,
                Vec3::ZERO,
                7,
                &p,
            ))
            .len();
            eprintln!("{kind:?}: {n} near, {f} far, {old} the old drum (near or far)");
            assert!(f * 5 <= n * 2, "{kind:?}: {f} far, {n} near");
        }
    }
}
