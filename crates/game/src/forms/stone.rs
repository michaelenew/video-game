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
//! - a **hung stone** ([`Kind::Float`]): the same flat lit top, over a **rough,
//!   tapering underside** that ends in a blunt point -- a stone that floats --
//!   lit enough to read (`look::stone::under`), never black;
//! - a **slab** ([`Kind::Slab`], a rest, a shelf, the lookout): the hung stone,
//!   long;
//! - a **root** ([`Kind::Root`]): a board of grey wood, ridged, its top worn pale,
//!   its rootlets hanging;
//! - a **broken stone** ([`Kind::Broken`]): the rubble's, angular, faceted, each
//!   face its own tone and the fresh breaks pale.
//!
//! One skin builder ([`body`]) makes the first four and the root: a lathe over
//! any outline, with a crease and a bevel where a foot goes, and the colour a
//! function of what each vertex is (`look::stone`). Near and far are the same
//! stone at a fifth of the vertices. Judged lit, in the game.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use bevy::prelude::*;
use look::Palette;
use sim::arena::{Shape, Solid};
use sim::underfall::course::{self, Sort};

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
    rubble: HashSet<(i32, i32)>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let c = course::course();
        let mut by = HashMap::new();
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
            for solid in s.solids() {
                by.insert(key(&solid), kind);
            }
        }
        let rubble = sim::underfall::layout::RUBBLE_STONES
            .iter()
            .map(|&(x, z, ..)| (x, z))
            .collect();
        Table { course: by, rubble }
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
        if t.rubble.contains(&(cx, cz)) {
            return Some(Kind::Broken);
        }
    }
    None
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
fn body(kit: &mut Kit, b: &Body, colour: &dyn Fn(&V) -> [f32; 3]) {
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
    for &(lo, hi, zone) in &bands {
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
        Kind::Float => hung_round(&mut kit, (bottom, top), height, base, seed, p, near),
        Kind::Broken => broken(&mut kit, (bottom, top), height, seed, p, near),
        Kind::Slab | Kind::Root => {}
    }
    kit.build()
}

/// The part of the colour that is the same on every stone's top: pale bone,
/// mottled across it, its rim mossed a little.
fn top_colour(p: &Palette, seed: u32, v: &V, at: Vec2) -> [f32; 3] {
    let k = mottle(seed, at.x, at.y);
    look::stone::top(p, k, smooth(0.55, 1.0, v.frac))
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
            top * (0.93
                + 0.04 * (2.0 * a + hash01(s, 1, 31) * 6.0).sin()
                + 0.03 * (3.0 * a + hash01(s, 2, 31) * 6.0).cos())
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
    };
    let from = kit.len();
    body(kit, &b, &|v: &V| match v.zone {
        Zone::Cap => top_colour(p, seed, v, Vec2::new(v.a.cos(), v.a.sin()) * v.frac * top),
        Zone::Bevel => {
            let c = look::stone::lip(p);
            look::tint::mix(c, look::stone::top(p, v.k, 0.0), 0.25 * v.k)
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
    lend(kit, from, p, false);
}

#[allow(clippy::too_many_arguments)]
fn hung_round(
    kit: &mut Kit,
    (bottom, top): (f32, f32),
    height: f32,
    base: f32,
    seed: u32,
    p: &Palette,
    near: bool,
) {
    let rim = move |_a: f32| top;
    // A taper inside the simulation's cone: a bulge near the top and a blunt
    // point under it.
    let foot = bottom / top;
    let w = move |t: f32| {
        let cone = foot + (1.0 - foot) * t;
        (0.1 + 0.9 * t.powf(0.72)).min(cone)
    };
    let ts: Vec<f32> = if near {
        vec![0.1, 0.26, 0.44, 0.62, 0.78, 0.9]
    } else {
        vec![0.3, 0.7]
    };
    let b = Body {
        h: height,
        base,
        seed,
        sides: if near {
            ((top * 8.0) as usize).clamp(14, 24)
        } else {
            ((top * 3.0) as usize).clamp(7, 10)
        },
        rim: &rim,
        w: &w,
        ts,
        lump: (0.34, 0.07),
        jag: 0.1,
        bevel: 0.11_f32.min(height * 0.2),
        closure: Closure::Point,
        grain: 2.2,
        rings: near,
        cuts: 0,
        waist: 0.0,
    };
    let from = kit.len();
    let depth = height;
    body(kit, &b, &|v: &V| match v.zone {
        Zone::Cap => top_colour(p, seed, v, Vec2::new(v.a.cos(), v.a.sin()) * v.frac * top),
        Zone::Bevel => {
            let c = look::stone::lip(p);
            look::tint::mix(c, look::stone::top(p, v.k, 0.0), 0.25 * v.k)
        }
        Zone::Bottom | Zone::Side => {
            let under = look::stone::under(p, v.k, 1.0 - v.t);
            let face = look::stone::face(p, v.k, 0.0, in_the_lip(v.down));
            // A face at the rim, an underside from a third of the way down.
            look::tint::mix(under, face, smooth(0.55, 0.95, v.t))
        }
    });
    let _ = depth;
    // What hangs under a stone is lit from below by the lake: tilt its
    // normals toward the sky, so it takes the light a top does.
    kit.lift_normals(from, 0.5);
    lend(kit, from, p, true);
}

/// **A long hung slab** (a rest, a shelf, the lookout), `own` its size lying
/// square about its middle (length along `x`, thickness, width along `z`),
/// to be turned by the caller. `thick` roots are not slabs: see [`root`].
pub fn slab(own: Vec3, base: f32, seed: u32, p: &Palette, near: bool) -> Mesh {
    let (hx, hz) = (own.x * 0.5, own.z * 0.5);
    let nth = 5.0_f32;
    let rim = move |a: f32| {
        let (c, s) = (a.cos().abs().max(1e-4), a.sin().abs().max(1e-4));
        1.0 / ((c / hx).powf(nth) + (s / hz).powf(nth)).powf(1.0 / nth)
    };
    // A shallow keel: a slab's underside is rough but not deep.
    let w = move |t: f32| (0.55 + 0.45 * t.powf(0.6)).min(0.99);
    let ts: Vec<f32> = if own.y > 0.8 {
        if near {
            vec![0.2, 0.45, 0.7, 0.88]
        } else {
            vec![0.4, 0.8]
        }
    } else if near {
        vec![0.3, 0.7]
    } else {
        vec![0.5]
    };
    let b = Body {
        h: own.y,
        base,
        seed,
        sides: if near { 36 } else { 14 },
        rim: &rim,
        w: &w,
        ts,
        lump: (0.2, 0.03),
        jag: 0.06,
        bevel: 0.1_f32.min(own.y * 0.25),
        closure: Closure::Flat,
        grain: 1.8,
        rings: near,
        cuts: 0,
        waist: 0.0,
    };
    let mut kit = Kit::new();
    let top = hx.max(hz);
    body(&mut kit, &b, &|v: &V| match v.zone {
        Zone::Cap => top_colour(p, seed, v, Vec2::new(v.a.cos(), v.a.sin()) * v.frac * top),
        Zone::Bevel => look::stone::lip(p),
        Zone::Bottom | Zone::Side => {
            let under = look::stone::under(p, v.k, 1.0 - v.t);
            let face = look::stone::face(p, v.k, 0.0, in_the_lip(v.down));
            look::tint::mix(under, face, smooth(0.5, 0.95, v.t))
        }
    });
    kit.lift_normals(0, 0.45);
    lend(&mut kit, 0, p, true);
    kit.build()
}

/// **A board of root**, `own` its size lying square (length along `x`,
/// thickness, width along `z`), to be turned: ridged grey wood, a worn pale
/// top, a rounded underside and strands hanging from it.
pub fn root(own: Vec3, base: f32, seed: u32, p: &Palette, near: bool) -> Mesh {
    let (hx, hz) = (own.x * 0.5, own.z * 0.5);
    let nth = 3.4_f32;
    let ridges = 9.0 + (seed % 5) as f32;
    let phase = hash01(seed, 3, 55) * std::f32::consts::TAU;
    let rim = move |a: f32| {
        let (c, s) = (a.cos().abs().max(1e-4), a.sin().abs().max(1e-4));
        let r = 1.0 / ((c / hx).powf(nth) + (s / hz).powf(nth)).powf(1.0 / nth);
        r * (0.975 + 0.025 * (ridges * a + phase).cos())
    };
    // A rounded underside: a log's belly.
    let w = move |t: f32| (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt() * 0.92 + 0.04;
    let ts: Vec<f32> = if near {
        vec![0.3, 0.55, 0.78, 0.92]
    } else {
        vec![0.5, 0.85]
    };
    let b = Body {
        h: own.y,
        base,
        seed,
        sides: if near { 34 } else { 14 },
        rim: &rim,
        w: &w,
        ts,
        lump: (0.12, 0.02),
        jag: 0.0,
        bevel: 0.14_f32.min(own.y * 0.25),
        closure: Closure::Flat,
        grain: 1.4,
        rings: near,
        cuts: 0,
        waist: 0.0,
    };
    let mut kit = Kit::new();
    let top = hx.max(hz);
    body(&mut kit, &b, &|v: &V| match v.zone {
        Zone::Cap => {
            let k = mottle(seed, v.a.cos() * v.frac * top, v.a.sin() * v.frac * top);
            look::stone::root_top(p, k)
        }
        Zone::Bevel => look::stone::root_lip(p, v.k),
        Zone::Bottom | Zone::Side => {
            let ridge = 0.5 + 0.5 * (ridges * v.a + phase).cos();
            let c = look::stone::bark(p, 0.35 * v.k + 0.45 * ridge, smooth(0.6, 1.0, v.t) * 0.5);
            look::tint::mix(c, look::stone::under(p, v.k, 0.0), 0.35 * (1.0 - v.t))
        }
    });
    kit.lift_normals(0, 0.25);
    lend(&mut kit, 0, p, true);
    // The rootlets: thin strands hanging from the belly, some long.
    let strands = if near { 5 } else { 2 };
    let y0 = -own.y * 0.5;
    for i in 0..strands {
        let key = i as u32 + 1;
        let a = hash01(seed, key, 61) * std::f32::consts::TAU;
        let at = rim(a) * 0.55;
        let x = a.cos() * at;
        let z = a.sin() * at;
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
/// stands, mottled across its faces, with one paler face where it broke last. Built in the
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
    let sides = if near { 7usize } else { 5 };
    let tau = std::f32::consts::TAU;
    let y0 = -height * 0.5;
    let turn = hash01(seed, 9, 12) * tau;
    // **Cleaved, not turned**: each corner keeps its bearing and its reach all
    // the way up, give or take a little, so a face of the stone runs from foot
    // to crown as one broken plane with a crack's edge either side. A ring
    // turned off the one under it, and each corner reaching its own way, was a
    // harlequin of slivers.
    let corner = |k: usize, q: u32| hash01(seed, k as u32, q);
    let ring = |j: usize| -> Vec<Vec3> {
        let t = j as f32 / (rows - 1) as f32;
        let cone = bottom + (top - bottom) * t;
        let last = j + 1 == rows;
        (0..sides)
            .map(|k| {
                let h = |q: u32| hash01(seed, (j * 16 + k) as u32, q);
                let a = turn
                    + (k as f32 + 0.6 * (corner(k, 13) - 0.5) + 0.12 * (h(18) - 0.5))
                        / sides as f32
                        * tau;
                let reach = 0.78 + 0.17 * corner(k, 14) + 0.05 * h(19);
                // A foot and a crown that are the solid's, near enough.
                let r = cone
                    * if j == 0 || last {
                        reach.max(0.86)
                    } else {
                        reach
                    };
                let dy = if j == 0 || last {
                    0.0
                } else {
                    (h(17) - 0.5) * 0.3 * height / (rows - 1) as f32
                };
                Vec3::new(a.cos() * r, y0 + height * t + dy, a.sin() * r)
            })
            .collect()
    };
    let rs: Vec<Vec<Vec3>> = (0..rows).map(ring).collect();
    let from = kit.len();
    let wet = |y: f32| (1.0 - (y - y0) / (height * 0.3 + 0.05)).clamp(0.0, 1.0);
    // **The tone is the stone's, not the triangle's**: a vertex's own mottle,
    // shared by every face that meets there, so colour changes across a face
    // and never at a line; what parts one face from the next is the light on it.
    // One face of the stone is a newer break, a little paler.
    let fresh_face = (hash01(seed, 3, 16) * sides as f32) as usize % sides;
    let colour = |j: usize, k: usize, k0: usize| {
        let shade = 0.35 + 0.3 * hash01(seed, (j * 16 + k) as u32, 15);
        let fresh = if k0 == fresh_face { 0.45 } else { 0.0 };
        look::stone::broken(p, shade, fresh, 0.4, wet(rs[j][k].y))
    };
    for j in 0..rows - 1 {
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let q = [rs[j][k], rs[j][k1], rs[j + 1][k1], rs[j + 1][k]];
            let c = [
                colour(j, k, k),
                colour(j, k1, k),
                colour(j + 1, k1, k),
                colour(j + 1, k, k),
            ];
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            let out = Vec3::new(mid.x, 0.3, mid.z);
            for t in [[0, 1, 2], [0, 2, 3]] {
                let v = t.map(|i| q[i]);
                let mut n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y);
                if n.dot(out) < 0.0 {
                    n = -n;
                }
                kit.smooth_poly(&v, &[n; 3], &t.map(|i| c[i]));
            }
        }
    }
    // Its top: flat where it stands.
    let up = &rs[rows - 1];
    let c = look::stone::broken(p, 0.65, 0.0, 1.0, 0.0);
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
        let still = |f: &dyn Fn(&course::Stand) -> bool| {
            c.stands.iter().filter(|s| s.bob.is_none() && f(s)).count()
        };
        assert_eq!(steps, still(&|s| s.sort == Sort::Boulder), "steps");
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
                            slab(own, f(s.min.y), seed, &p, near)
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

    /// A far stone is a fraction of a near one.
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
            assert!(f * 3 <= n, "{kind:?}: {f} far, {n} near");
        }
    }
}
