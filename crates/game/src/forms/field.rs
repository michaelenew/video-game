//! **The things standing on the Underfall's lid, drawn**: the tussock mat's
//! hummocks and bushes (`sim::shelf::mat`), the Tumble's broken blocks and the
//! mat's scree (`sim::shelf::tumble`), all inside the solids the simulation
//! stands bodies on. Colours are `look::summit`; nothing here decides one.
//!
//! A lump is a truncated cone with a flat top ([`Cone`]). What is drawn of it
//! keeps that top where feet go and stays within a hand of the cone's side:
//! a hummock is a level grazed crown with a worn shoulder, not a dome a body
//! would sink into; a block is a few broad broken planes about the cone. What
//! sticks further out is soft (grass blades, the rubble at a foot) and is in
//! the relief mesh, which casts no shadow.

use super::*;
use sim::arena::Shape;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// The lid's top, metres.
const TOP: f32 = sim::underfall::layout::SHELF_TOP as f32;

/// **What one of the lid's solids is drawn as.**
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thing {
    /// A tussock of turf (the mat's hummocks, its hollows' rims, plugs).
    Hummock,
    /// A low shrub.
    Bush,
    /// A broken block of the mountain's rock: the Tumble, its scatter, the
    /// mat's scree.
    Block,
    /// A drum of the peg's stem: its core or one of the lumps round it.
    Trunk,
    /// The peg's cut top.
    Cut,
    /// A ledge winding up the peg.
    Ledge,
    /// The dark twin of the lid's crystal.
    Twin,
    /// The lid's lit crystal: drawn by `crate::crystal`, unlit.
    Lit,
}

/// A solid of `parts`, told apart as the Shelf made it.
fn told(s: &Solid) -> Thing {
    if s.material == Material::Rock {
        return Thing::Block;
    }
    // A bush is made of one number `n`: `h = 80 + n / 25`, `r = 70 + n / 20`.
    let c = cone(s);
    let (h, r) = (
        ((c.top - TOP) * 100.0).round() as i32,
        (c.radius(TOP - SINK) * 100.0).round() as i32,
    );
    let k = (h - 80) * 25;
    if (80..120).contains(&h) && (70 + k / 20..=70 + (k + 24) / 20).contains(&r) {
        Thing::Bush
    } else {
        Thing::Hummock
    }
}

/// How far a lump's foot is sunk into the lid, metres.
const SINK: f32 = sim::shelf::kit::SINK as f32 / 100.0;

/// The round lumps of the mat and the Tumble, with what each is.
fn lumps() -> &'static [(Solid, Thing)] {
    static ALL: OnceLock<Vec<(Solid, Thing)>> = OnceLock::new();
    ALL.get_or_init(|| {
        sim::shelf::mat::part()
            .solids
            .into_iter()
            .chain(sim::shelf::tumble::part().solids)
            // The broken rock lying by the way to the mountain.
            .chain(
                sim::shelf::way::part()
                    .solids
                    .into_iter()
                    .filter(|s| s.material == Material::Rock),
            )
            .filter(|s| matches!(s.shape, Shape::Round { .. }))
            .map(|s| (s, told(&s)))
            .chain(peg_solids())
            .chain(lip_solids())
            .collect()
    })
}

/// The peg's solids, told apart: its cut top is the one drum as wide as
/// [`sim::shelf::peg::CAP_R`], its ledges are the turned slabs. The blocks of
/// its first flight ([`sim::shelf::peg::START`]) are left out: they are the
/// mountain's stair's own (`sim::shelf::kit::block`), and drawn as it is.
fn peg_solids() -> Vec<(Solid, Thing)> {
    let cap = sim::shelf::peg::CAP_R as f32 / 100.0;
    sim::shelf::peg::part()
        .solids
        .into_iter()
        .filter(|s| !of_the_flight(s))
        .map(|s| {
            let c = cone(&s);
            let t = match s.shape {
                Shape::Turned { .. } => Thing::Ledge,
                _ if (c.radius(c.foot) - cap).abs() < 0.01 => Thing::Cut,
                _ => Thing::Trunk,
            };
            (s, t)
        })
        .collect()
}

/// Is this solid of the peg a block of its first flight: a dark tread, or the
/// rock under one, which stands on the lid where a ledge hangs?
fn of_the_flight(s: &Solid) -> bool {
    matches!(s.shape, Shape::Turned { .. }) && (s.material == Material::Stone || cone(s).foot < TOP)
}

/// **The lip's two spires as the bowl's boxes are drawn**, moved down to the
/// lid's own heights (`stream::as_drawn`): which of the two this is.
pub fn lip_drawn(s: &Solid) -> Option<Thing> {
    let down = sim::Fx::ratio(sim::underfall::bowl::DATUM, 100);
    lip_solids()
        .into_iter()
        .find(|(a, _)| {
            a.material == s.material
                && a.min.x == s.min.x
                && a.min.z == s.min.z
                && a.min.y.sub(down) == s.min.y
                && a.max.y.sub(down) == s.max.y
        })
        .map(|(_, t)| t)
}

/// The lit crystal and its dark twin on the lid's edge.
fn lip_solids() -> [(Solid, Thing); 2] {
    let [a, b] = sim::underfall::course::lip_crystals();
    [(a, Thing::Lit), (b, Thing::Twin)]
}

/// **Is this solid one of the lid's own, and what is it?** (The Underfall's
/// only: the caller asks by arena.)
pub fn of(s: &Solid) -> Option<Thing> {
    lumps()
        .iter()
        .find(|(a, _)| a.min == s.min && a.max == s.max && a.material == s.material)
        .map(|&(_, t)| t)
}

/// A round solid as numbers, map metres.
#[derive(Clone, Copy)]
pub struct Cone {
    pub x: f32,
    pub z: f32,
    pub foot: f32,
    pub top: f32,
    low: f32,
    high: f32,
}

impl Cone {
    /// Its radius at a height.
    pub fn radius(&self, y: f32) -> f32 {
        let t = ((y - self.foot) / (self.top - self.foot)).clamp(0.0, 1.0);
        self.low + (self.high - self.low) * t
    }

    fn middle(&self) -> Vec3 {
        Vec3::new(self.x, (self.foot + self.top) * 0.5, self.z)
    }
}

pub fn cone(s: &Solid) -> Cone {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let (low, high) = match s.shape {
        Shape::Round { bottom, top, .. } => (f(bottom), f(top)),
        _ => (
            (f(s.max.x) - f(s.min.x)) * 0.5,
            (f(s.max.x) - f(s.min.x)) * 0.5,
        ),
    };
    Cone {
        x: (f(s.min.x) + f(s.max.x)) * 0.5,
        z: (f(s.min.z) + f(s.max.z)) * 0.5,
        foot: f(s.min.y),
        top: f(s.max.y),
        low,
        high,
    }
}

/// A lump's own number, from where it stands.
fn seed_at(c: &Cone) -> u32 {
    super::seed_of(Vec3::new(c.x, c.top, c.z), Vec3::ZERO)
}

/// Does what is drawn stand on the lid and so hide from under it? The two
/// crystals are seen from the Lip, far below.
pub fn under_the_lid(thing: Thing) -> bool {
    !matches!(thing, Thing::Lit | Thing::Twin)
}

/// **A lump drawn**, about its middle: the mesh that casts shadows and the
/// soft things that do not.
/// **The rock across from the lit crystal**, a faceted spike of stone inside
/// its cone, mossed at the foot.
pub fn stone_spire(s: &Solid) -> Mesh {
    let mut kit = Kit::new();
    spire(&mut kit, &cone(s), |t, facet| {
        look::bowl::stone(0.1 + 0.75 * facet, t, (0.35 - t).max(0.0) * 2.0)
    });
    kit.build()
}

pub fn draw(thing: Thing, s: &Solid, p: &Palette) -> (Mesh, Option<Mesh>) {
    let c = cone(s);
    let mut kit = Kit::new();
    let mut soft = Kit::new();
    match thing {
        Thing::Hummock => tussock(&mut kit, &mut soft, &c, false, p),
        Thing::Bush => tussock(&mut kit, &mut soft, &c, true, p),
        Thing::Block => block(&mut kit, &mut soft, &c, p),
        Thing::Trunk => trunk(&mut kit, &c, p),
        Thing::Cut => cut(&mut kit, &mut soft, &c, p),
        Thing::Ledge => ledge(&mut kit, s, p),
        Thing::Twin => spire(&mut kit, &c, |t, f| look::summit::dark_glass(p, t, f)),
        // Drawn unlit, by `crate::crystal`.
        Thing::Lit => {}
    }
    let soft = (!soft.is_empty()).then(|| soft.build());
    (kit.build(), soft)
}

/// The ground's own colour at a map point.
fn earth(p: &Palette, x: f32, z: f32) -> [f32; 3] {
    look::summit::ground(p, summit::ground_at(x, z))
}

/// A point `r` from a lump's axis at bearing `a`, `y` map metres, in the
/// lump's own frame.
fn at(c: &Cone, a: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(a.cos() * r, y - c.middle().y, a.sin() * r)
}

/// **A tussock** (or, `bush`, a low shrub of the same solid): a ragged side
/// that leaves the ground through a skirt of the ground's own colour, a worn
/// shoulder, a crown level with the solid's top, straw hanging over the edge
/// and tufts standing on it.
fn tussock(kit: &mut Kit, soft: &mut Kit, c: &Cone, bush: bool, p: &Palette) {
    let seed = seed_at(c);
    let k = |a: usize, b: u32| hash01(seed, a as u32, 300 + b);
    let tall = c.top - TOP;
    let crown = c.radius(c.top);
    let sides = ((crown * 9.0).round() as usize).clamp(9, 17);
    let bearing = |i: usize| {
        let i = i % sides;
        TAU * (i as f32 + 0.5 * (k(i, 0) - 0.5)) / sides as f32
    };
    // How dry this whole tussock is: some gone to straw, some green.
    let lean_dry = (vnoise(15, c.x / 6.0, c.z / 6.0, 303) - 0.5) * 1.3 + 0.5 * (k(77, 39) - 0.45);
    // How dry each column is: whole streaks of straw, not speckle.
    let straw = |i: usize| {
        let i = i % sides;
        let broad = vnoise(11, i as f32 * 0.9, seed as f32 * 0.001, 301);
        ((broad - 0.5) * 3.2 + 0.6 * (k(i, 1) - 0.4) + 0.2 + lean_dry).clamp(0.0, 1.0)
    };
    let colour = |up: f32, i: usize| {
        if bush {
            look::summit::heath(p, up, k(i % sides, 2))
        } else {
            look::summit::tussock(p, up, straw(i))
        }
    };
    // The rows up the side: height share, and how far off the cone.
    let rows: &[(f32, f32, f32)] = if tall > 1.6 {
        &[
            (0.0, 0.08, 0.0),
            (0.17, -0.08, 0.2),
            (0.39, 0.08, 0.45),
            (0.60, -0.08, 0.55),
            (0.81, 0.06, 0.75),
        ]
    } else {
        &[(0.0, 0.09, 0.0), (0.26, -0.07, 0.2), (0.66, 0.08, 0.65)]
    };
    let wild = if bush { 1.25 } else { 1.0 };
    let shoulder = (0.09f32).min(tall * 0.2);
    let n = rows.len() + 3;
    let point = |j: usize, i: usize| -> Vec3 {
        let i = i % sides;
        let a = bearing(i);
        if j == n - 1 {
            // The crown's rim: just inside the solid, at its top.
            return at(c, a, crown * (0.93 + 0.05 * k(i, 3)), c.top);
        }
        if j == n - 2 {
            // The shoulder's roll: a finger under the top, almost at the edge.
            return at(c, a, crown * (0.995 + 0.03 * k(i, 26)), c.top - 0.025);
        }
        if j == n - 3 {
            let y = c.top - shoulder * (0.7 + 0.6 * k(i, 4));
            return at(c, a, c.radius(y) + 0.02 + 0.04 * k(i, 5), y);
        }
        let (share, off, _) = rows[j];
        let loose = if j == 0 { 0.0 } else { 1.0 };
        let y = TOP + tall * (share + loose * 0.1 * (k(j * 31 + i, 6) - 0.5));
        let jag = loose * 0.09 * wild * (k(j * 31 + i, 7) - 0.5);
        // Broad lumps in the side, the same up a column.
        let lump = 0.16 * (k(i, 8) - 0.55);
        at(c, a, c.radius(y) + off * wild.min(1.2) + jag + lump, y)
    };
    let normal = |j: usize, i: usize| -> Vec3 {
        let a = bearing(i);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let up = if j == n - 1 {
            2.2
        } else if j == n - 2 {
            1.4
        } else if j == n - 3 {
            0.7
        } else {
            0.15 + 0.3 * k(j * 31 + i % sides, 9)
        };
        (out + Vec3::Y * up).normalize()
    };
    let up_of = |j: usize| {
        if j >= n - 3 { 0.92 } else { rows[j].2 }
    };
    let rgb = |j: usize, i: usize| -> [f32; 3] {
        if j == 0 {
            // The foot is the ground it grows from.
            let v = point(0, i);
            let g = earth(p, c.x + v.x, c.z + v.z);
            return look::tint::mix(g, colour(0.0, i), 0.25);
        }
        // The undercut is in its own shade, the shoulder catches the day.
        let shade = 0.7 + 0.42 * smooth(up_of(j) * 1.1);
        let c = vary(colour(up_of(j), i), k(j * 31 + i % sides, 10), 0.14);
        c.map(|v| (v * shade).min(1.0))
    };
    for j in 0..n - 1 {
        for i in 0..sides {
            let q = [(j, i), (j, i + 1), (j + 1, i + 1), (j + 1, i)];
            let v = q.map(|(j, i)| point(j, i));
            let nm = q.map(|(j, i)| normal(j, i));
            let col = q.map(|(j, i)| rgb(j, i));
            for t in [[0, 1, 2], [0, 2, 3]] {
                kit.smooth_poly(&t.map(|m| v[m]), &t.map(|m| nm[m]), &t.map(|m| col[m]));
            }
        }
    }
    // ---- The crown: level, grazed, patched --------------------------------
    let top_colour = |a: f32, r: f32| {
        let (x, z) = (c.x + a.cos() * r, c.z + a.sin() * r);
        let patch = vnoise(12, x / 0.7, z / 0.7, 302);
        if bush {
            look::summit::heath(p, 0.6 + 0.4 * patch, patch)
        } else {
            let turf =
                look::summit::tussock(p, 0.75 + 0.25 * patch, 1.6 * (patch - 0.55) + lean_dry);
            look::tint::mix(turf, earth(p, x, z), 0.3)
        }
    };
    let middle = at(c, 0.0, 0.0, c.top);
    let inner = |i: usize| {
        let a = bearing(i) + 0.2;
        let r = crown * (0.45 + 0.2 * k(i % sides, 11));
        (at(c, a, r, c.top - 0.006 * k(i % sides, 12)), a, r)
    };
    for i in 0..sides {
        let (a, b) = (point(n - 1, i), point(n - 1, i + 1));
        let ((ia, aa, ra), (ib, ab, rb)) = (inner(i), inner(i + 1));
        let edge = [normal(n - 1, i), normal(n - 1, i + 1)];
        let rim = [
            top_colour(bearing(i), crown),
            top_colour(bearing(i + 1), crown),
        ];
        let (ca, cb) = (top_colour(aa, ra), top_colour(ab, rb));
        kit.smooth_poly(
            &[a, b, ib],
            &[edge[0], edge[1], Vec3::Y],
            &[rim[0], rim[1], cb],
        );
        kit.smooth_poly(
            &[a, ib, ia],
            &[edge[0], Vec3::Y, Vec3::Y],
            &[rim[0], cb, ca],
        );
        kit.smooth_poly(
            &[ia, ib, middle],
            &[Vec3::Y; 3],
            &[ca, cb, top_colour(0.0, 0.0)],
        );
    }
    // ---- Straw hanging over the shoulder, and down the side ---------------
    let tiers: &[f32] = if tall > 1.6 {
        &[1.0, 0.68, 0.42]
    } else {
        &[1.0, 0.6]
    };
    for (t, &tier) in tiers.iter().enumerate() {
        for i in 0..sides * 2 {
            if k(i * 3 + t, 13) < 0.3 {
                continue;
            }
            let a = TAU * (i as f32 + k(i, 14 + t as u32)) / (sides * 2) as f32;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-out.z, 0.0, out.x);
            let y = TOP + tall * tier - 0.03 - 0.12 * k(i, 15 + t as u32);
            let fall = (tall * (0.14 + 0.22 * k(i, 16 + t as u32)))
                .min(0.4)
                .min(y - TOP);
            let width = 0.028 + 0.035 * k(i, 17);
            let base = at(c, a, c.radius(y) + 0.04, y);
            let lean = (k(i, 27 + t as u32) - 0.5) * 0.2;
            let tip = at(c, a, c.radius(y - fall) + 0.07 + 0.05 * k(i, 18), y - fall) + side * lean;
            // The colour of the side it lies on, a shade dry: a strand, not
            // a tooth.
            let dry = straw(i / 2) + 0.25 * (k(i, 19) - 0.4);
            let col = if bush {
                look::summit::heath(p, 0.45 + 0.4 * k(i, 29), k(i, 19))
            } else {
                look::summit::tussock(p, 0.25 + 0.6 * tier, dry)
            };
            // Two strands to a lock, so it reads as grass and not as a tooth.
            let w = side * width * 0.6;
            let other = tip + side * width * 2.2 + Vec3::Y * fall * 0.35;
            soft.poly_lit(
                &[base, base + side * width * 1.4, other],
                out,
                out + Vec3::Y * 1.2,
                col,
            );
            soft.poly_lit(&[base - w, base + w, tip], out, out + Vec3::Y * 1.2, col);
        }
    }
    // ---- Sprays of grass out of the shoulder, which break its outline ----
    let sprays = sides * 2 / 3 + 2;
    for m in 0..sprays {
        let a = TAU * (m as f32 + 0.7 * k(m, 50)) / sprays as f32;
        let y = c.top - (0.05 + 0.3 * k(m, 51) * k(m, 51)) * tall.min(1.4);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-out.z, 0.0, out.x);
        let root = at(c, a, c.radius(y) - 0.02, y);
        let dry = straw(m * sides / sprays) + 0.4 * (k(m, 52) - 0.4);
        for b in 0..5usize {
            let fan = (b as f32 - 2.0) * 0.09 + 0.06 * (k(m * 5 + b, 53) - 0.5);
            let reach = 0.1 + 0.16 * k(m * 5 + b, 54);
            let rise = 0.2 - 0.34 * k(m * 5 + b, 55);
            let tip = root + out * reach + side * fan + Vec3::Y * rise;
            let w = side * 0.028;
            let col = if bush {
                look::summit::heath(p, 0.7, k(m, 52))
            } else {
                look::summit::tussock(p, 0.8 + 0.2 * k(m * 5 + b, 56), dry)
            };
            for face in [out + Vec3::Y, -out - Vec3::Y] {
                soft.poly_lit(&[root - w, root + w, tip], face, Vec3::Y, col);
            }
        }
    }
    // ---- Tufts on the crown and round its edge ----------------------------
    let tufts = ((crown * crown * 10.0) as usize).clamp(7, 24) + sides;
    for m in 0..tufts {
        let edge = m < sides;
        let a = if edge {
            bearing(m) + 0.25 * k(m, 40)
        } else {
            TAU * k(m, 20)
        };
        let r = if edge {
            crown * 0.97
        } else {
            crown * 0.85 * k(m, 21).sqrt()
        };
        let base = at(c, a, r, c.top - 0.02);
        let high = if bush { 0.08 } else { 0.07 } + 0.17 * k(m, 22) * k(m, 22);
        let dry = (k(m, 23) - 0.4) * 2.0;
        for b in 0..3u32 {
            let t = TAU * (b as f32 / 3.0 + k(m, 24));
            let way = Vec3::new(t.cos(), 0.0, t.sin());
            let lean = if edge {
                Vec3::new(a.cos(), 0.0, a.sin()) * 0.08
            } else {
                Vec3::ZERO
            };
            let w = Vec3::new(-way.z, 0.0, way.x) * 0.035;
            let tip = base + way * (0.05 + 0.1 * k(m, 25 + b)) + lean + Vec3::Y * high;
            let col = if bush {
                look::summit::heath(p, 0.9, k(m, 28))
            } else {
                look::summit::tussock(p, 1.0, dry + 0.15 * b as f32)
            };
            for face in [way, -way] {
                soft.poly_lit(&[base - w, base + w, tip], face, Vec3::Y, col);
            }
        }
    }
    // ---- The crown's own colour, broken by pads of dry and wet ------------
    for m in 0..3 {
        let (a, r) = (TAU * k(m, 41), crown * 0.6 * k(m, 42).sqrt());
        let centre = at(c, a, r, c.top + 0.006 + 0.002 * m as f32);
        let wide = crown * (0.16 + 0.2 * k(m, 43));
        let col = if bush {
            look::summit::heath(p, 0.45 + 0.5 * k(m, 44), 0.3)
        } else {
            look::summit::tussock(p, 0.55 + 0.45 * k(m, 44), k(m, 45))
        };
        pad(soft, centre, wide, |n| k(m * 9 + n, 46), col);
    }
    // ---- The soft join at the foot: blades of the ground round it ---------
    for i in 0..sides {
        let a = bearing(i) + TAU * 0.5 / sides as f32;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-out.z, 0.0, out.x);
        let r = c.radius(TOP) - 0.03;
        for m in 0..2u32 {
            let base = at(c, a, r + 0.06 * m as f32, TOP) + side * (k(i, 30 + m) - 0.5) * 0.5;
            let tip =
                base + out * (0.1 + 0.22 * k(i, 32 + m)) + Vec3::Y * (0.09 + 0.2 * k(i, 34 + m));
            let w = side * 0.07;
            let col = look::tint::mix(earth(p, c.x + base.x, c.z + base.z), colour(0.5, i), 0.5);
            soft.poly_lit(&[base - w, base + w, tip], out, Vec3::Y, col);
        }
    }
}

/// A ragged flat patch lying on a top: a fan about its middle.
fn pad(kit: &mut Kit, centre: Vec3, wide: f32, k: impl Fn(usize) -> f32, rgb: [f32; 3]) {
    let ring: [Vec3; 8] = std::array::from_fn(|n| {
        let t = TAU * n as f32 / 8.0;
        let w = wide * (0.5 + 0.8 * k(n));
        centre + Vec3::new(t.cos() * w, 0.0, t.sin() * w)
    });
    for n in 0..8 {
        kit.poly(&[centre, ring[n], ring[(n + 1) % 8]], Vec3::Y, rgb);
    }
}

/// A stem's own tone at a bearing round a drum, so that the streaks run the
/// height of it.
fn grain(seed: u32, i: usize) -> f32 {
    0.3 * hash01(seed, i as u32, 320) + 0.25 * hash01(seed, (i / 3) as u32, 321)
}

/// The corners round a fluted drum: ribs a little proud, grooves cut in.
fn flutes(c: &Cone, seed: u32) -> (usize, impl Fn(usize, f32) -> (f32, f32) + '_) {
    let sides = (((c.radius(c.foot) * 4.0).round() as usize).clamp(10, 26) / 2) * 2;
    let at = move |i: usize, y: f32| {
        let i = i % sides;
        let k = |s: u32| hash01(seed, i as u32, s);
        let a = TAU * (i as f32 + 0.4 * (k(322) - 0.5)) / sides as f32;
        let out = if i % 2 == 0 {
            0.09 - 0.07 * k(323)
        } else {
            -0.12 - 0.1 * k(324)
        };
        (a, c.radius(y) + out)
    };
    (sides, at)
}

/// **A drum of the peg's stem**: silvered ribs and dark grooves up it, a
/// break or two round it, and its head a flat ledge of weathered end grain
/// where the next drum up does not cover it.
fn trunk(kit: &mut Kit, c: &Cone, p: &Palette) {
    let seed = seed_at(c);
    let (sides, round) = flutes(c, seed);
    let tall = c.top - c.foot;
    let foot = c.foot.max(TOP - 0.1);
    let rows = if tall > 3.0 { 3 } else { 1 };
    let point = |j: usize, i: usize| {
        let y = if j == 0 {
            foot
        } else if j == rows {
            c.top
        } else {
            foot + (c.top - foot)
                * (j as f32 + 0.5 * (hash01(seed, (j * 71 + i % sides) as u32, 325) - 0.5))
                / rows as f32
        };
        let (a, mut r) = round(i, y);
        if j > 0 && j < rows {
            r -= 0.1 * hash01(seed, (j * 71 + i % sides) as u32, 326);
        }
        at(c, a, r, y)
    };
    for j in 0..rows {
        for i in 0..sides {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let mid = (q[0] + q[2]) * 0.5;
            let out = Vec3::new(mid.x, 0.0, mid.z);
            let rib = 0.62 - 0.34 * (i % 2) as f32;
            let tone = rib + grain(seed, i) - 0.25 + 0.06 * hash01(seed, (j * 71 + i) as u32, 327);
            let green = if foot <= TOP && j == 0 { 0.25 } else { 0.0 };
            let rgb = look::tint::mix(
                look::summit::stem(p, tone),
                look::summit::tussock(p, 0.4, 0.3),
                green,
            );
            kit.poly(&[q[0], q[1], q[2]], out, rgb);
            let rgb = vary(rgb, hash01(seed, (j * 71 + i) as u32, 328), 0.07);
            kit.poly(&[q[0], q[2], q[3]], out, rgb);
        }
    }
    // The underside of a drum that hangs out past the one beneath.
    if foot > TOP {
        let under = at(c, 0.0, 0.0, foot);
        for i in 0..sides {
            kit.poly(
                &[point(0, i), point(0, i + 1), under],
                -Vec3::Y,
                look::summit::stem(p, 0.12),
            );
        }
    }
    let middle = at(c, 0.0, 0.0, c.top);
    for i in 0..sides {
        let tone = 0.45 + 0.35 * hash01(seed, (i / 2) as u32, 329);
        kit.poly(
            &[point(rows, i), point(rows, i + 1), middle],
            Vec3::Y,
            look::summit::stem(p, tone),
        );
    }
}

/// **The cut top of the peg**: the flat face, its growth rings off-centre
/// and uneven, radial checks across them, and splinters left standing round
/// the edge.
fn cut(kit: &mut Kit, soft: &mut Kit, c: &Cone, p: &Palette) {
    let seed = seed_at(c);
    let (sides, round) = flutes(c, seed);
    let foot = c.foot.max(TOP - 0.1);
    for i in 0..sides {
        let side = |i: usize, y: f32| {
            let (a, r) = round(i, y);
            at(c, a, r, y)
        };
        let q = [
            side(i, foot),
            side(i + 1, foot),
            side(i + 1, c.top),
            side(i, c.top),
        ];
        let out = Vec3::new(q[0].x + q[1].x, 0.0, q[0].z + q[1].z);
        let tone = 0.62 - 0.34 * (i % 2) as f32 + grain(seed, i) - 0.25;
        kit.poly(&q, out, look::summit::stem(p, tone));
    }
    const RINGS: usize = 11;
    const ROUND: usize = 32;
    let off = Vec3::new(0.7, 0.0, -0.45);
    let ring = |n: usize, i: usize| -> Vec3 {
        let i = i % ROUND;
        let a = TAU * i as f32 / ROUND as f32;
        if n == RINGS {
            let (b, r) = round(i * sides / ROUND, c.top);
            let _ = b;
            return at(c, a, r.min(c.radius(c.top)) - 0.02, c.top);
        }
        let t = n as f32 / RINGS as f32;
        let wob =
            1.0 + 0.16 * (vnoise(14, a.cos() * 2.0 + n as f32 * 0.37, a.sin() * 2.0, 330) - 0.5);
        at(c, a, c.radius(c.top) * t * wob * 0.96, c.top) + off * (1.0 - t)
    };
    for n in 0..RINGS {
        let early =
            0.25 + 0.6 * hash01(seed, n as u32, 331) + if n % 2 == 0 { 0.15 } else { -0.15 };
        let bark = n + 1 == RINGS;
        for i in 0..ROUND {
            let rgb = if bark {
                look::summit::stem(p, 0.35 + 0.3 * hash01(seed, i as u32, 332))
            } else {
                vary(
                    look::summit::ring(p, early),
                    hash01(seed, (i / 3) as u32, 333),
                    0.08,
                )
            };
            kit.poly(
                &[ring(n, i), ring(n, i + 1), ring(n + 1, i + 1)],
                Vec3::Y,
                rgb,
            );
            if n > 0 {
                kit.poly(
                    &[ring(n, i), ring(n + 1, i + 1), ring(n + 1, i)],
                    Vec3::Y,
                    rgb,
                );
            }
        }
    }
    for m in 0..6 {
        let a = TAU * (m as f32 + 0.6 * hash01(seed, m, 334)) / 6.0;
        let along = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-along.z, 0.0, along.x) * (0.05 + 0.06 * hash01(seed, m, 335));
        let from = at(c, a, c.radius(c.top) * 0.25, c.top + 0.008) + off * 0.6;
        let to = at(
            c,
            a,
            c.radius(c.top) * (0.8 + 0.16 * hash01(seed, m, 336)),
            c.top + 0.008,
        );
        kit.poly(
            &[from, to - side, to + side],
            Vec3::Y,
            look::summit::stem(p, 0.05),
        );
    }
    for m in 0..24 {
        if hash01(seed, m, 337) < 0.35 {
            continue;
        }
        let a = TAU * (m as f32 + 0.5 * hash01(seed, m, 338)) / 24.0;
        let along = Vec3::new(-a.sin(), 0.0, a.cos()) * (0.15 + 0.25 * hash01(seed, m, 339));
        let base = at(c, a, c.radius(c.top) - 0.08, c.top);
        let tip = base
            + Vec3::Y * (0.08 + 0.24 * hash01(seed, m, 340))
            + along * (hash01(seed, m, 341) - 0.5);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let rgb = look::summit::stem(p, 0.4 + 0.5 * hash01(seed, m, 342));
        for face in [out, -out] {
            soft.poly(&[base - along, base + along, tip], face, rgb);
        }
    }
}

/// **A ledge of the peg**: a broken shelf of the stem itself, flat on top to
/// its solid's edge and drawn in underneath.
fn ledge(kit: &mut Kit, s: &Solid, p: &Palette) {
    let f = |v: sim::Fx| v.to_f32_for_render();
    let Shape::Turned {
        half,
        half_wide,
        cos,
        sin,
    } = s.shape
    else {
        return;
    };
    let c = cone(s);
    let own = Vec3::new(f(half) * 2.0, c.top - c.foot, f(half_wide) * 2.0);
    let mut mesh = summit::spur_in(own, seed_at(&c), |t| look::summit::stem(p, t * 0.95));
    super::turn(&mut mesh, f(cos), f(sin));
    kit.keep(&mesh, Transform::IDENTITY);
}

/// **A crystal spire**, the lid's lit one or its dark twin: a six-sided
/// shaft following the solid's cone to a point at its top, and lesser points
/// broken out round its foot. `colour` is of how far up (0..1) and how much
/// the facet is turned to the light (0..1).
pub fn spire(kit: &mut Kit, c: &Cone, colour: impl Fn(f32, f32) -> [f32; 3]) {
    let seed = seed_at(c);
    let k = |a: usize, b: u32| hash01(seed, a as u32, 350 + b);
    const ROWS: [f32; 6] = [0.0, 0.2, 0.42, 0.63, 0.82, 0.93];
    let tall = c.top - c.foot;
    let light = Vec3::new(0.4, 0.5, -0.6).normalize();
    let bearing = |i: usize| {
        let i = i % 6;
        TAU * (i as f32 + 0.3 * (k(i, 0) - 0.5)) / 6.0
    };
    let point = |j: usize, i: usize| {
        let y = c.foot + tall * ROWS[j];
        let step = if j == 0 { 0.0 } else { k(j * 7 + i % 6, 1) };
        at(c, bearing(i), c.radius(y) * (1.09 - 0.07 * step), y)
    };
    let tip = at(c, 0.0, 0.0, c.top);
    let facet = |out: Vec3, m: usize| {
        (0.5 + 0.5 * out.normalize_or(Vec3::Y).dot(light)) * (0.75 + 0.25 * k(m, 2))
    };
    for i in 0..6 {
        for j in 0..ROWS.len() - 1 {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let mid = (q[0] + q[2]) * 0.5;
            let out = Vec3::new(mid.x, 0.0, mid.z);
            let t = (ROWS[j] + ROWS[j + 1]) * 0.5;
            let lit = facet(out, j * 7 + i);
            kit.poly(&[q[0], q[1], q[2]], out, colour(t, lit));
            kit.poly(&[q[0], q[2], q[3]], out, colour(t + 0.08, lit * 0.8));
        }
        let (a, b) = (point(ROWS.len() - 1, i), point(ROWS.len() - 1, i + 1));
        let out = Vec3::new(a.x + b.x, 0.5, a.z + b.z);
        kit.poly(&[a, b, tip], out, colour(1.0, facet(out, i)));
    }
    // The lesser points, their ends no further out than the cone and a hand.
    for m in 0..7 {
        let a = TAU * (m as f32 + 0.6 * k(m, 3)) / 7.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-out.z, 0.0, out.x);
        let high = c.foot + tall * (0.08 + 0.3 * k(m, 4) * k(m, 4));
        let wide = 0.35 + 0.45 * k(m, 5);
        let root = c.foot.max(high - tall * 0.3);
        let ring = [
            at(c, a, c.radius(root) * 0.9, root) - side * wide,
            at(c, a, c.radius(root) + 0.15, root + wide),
            at(c, a, c.radius(root) * 0.9, root) + side * wide,
        ];
        let end = at(c, a, c.radius(high) + 0.12, high);
        for n in 0..2 {
            let face = out + side * (n as f32 * 2.0 - 1.0);
            let t = (high - c.foot) / tall + 0.3;
            kit.poly(
                &[ring[n], ring[n + 1], end],
                face,
                colour(t, facet(face, m * 3 + n)),
            );
        }
    }
}

/// How far out of the cone a block's corner stands, metres, at most.
const PROUD: f32 = 0.18;

/// **A broken block**: a few broad planes about the cone, a fracture round it
/// and a crack down it, its top one flat face at the solid's top with a
/// chipped edge and a little lichen, and rubble at its foot.
fn block(kit: &mut Kit, soft: &mut Kit, c: &Cone, p: &Palette) {
    let seed = seed_at(c);
    let k = |a: usize, b: u32| hash01(seed, a as u32, 340 + b);
    let tall = c.top - TOP;
    let crown = c.radius(c.top);
    // Enough corners that no face's middle is far inside the cone.
    let sides = ((crown * 2.8).round() as usize).clamp(6, 8);
    let bearing = |i: usize| {
        let i = i % sides;
        TAU * (i as f32 + 0.22 * (k(i, 0) - 0.5) + k(99, 0)) / sides as f32
    };
    // This block's own stone: a shade off its neighbours.
    let own = 0.34 * (k(98, 1) - 0.5) + 0.12 * (vnoise(13, c.x / 9.0, c.z / 9.0, 303) - 0.5);
    // How far out a corner stands: enough to share the error with the middle
    // of a face.
    let corner = |r: f32| (r * (0.5 / (TAU * 0.5 / sides as f32).cos() - 0.5)).min(PROUD);
    let crack = (k(97, 2) * sides as f32) as usize % sides;
    let rows = if tall > 4.0 {
        6
    } else if tall > 1.6 {
        4
    } else {
        3
    };
    // Its strata lie askew, as the block fell.
    let (tilt, toward) = (0.35 * (k(96, 3) - 0.5), TAU * k(95, 3));
    let cut = 1 + (k(94, 4) * (rows - 1) as f32) as usize % (rows - 1).max(1);
    let point = |j: usize, i: usize| -> Vec3 {
        let i = i % sides;
        let a = bearing(i);
        if j == rows {
            // The top's rim: the solid's own, chipped a finger down.
            let mut r = crown + corner(crown) * (1.1 - 0.4 * k(i, 5));
            // One corner broken off a big block.
            if i == crack && crown > 1.0 {
                r -= 0.32;
            }
            return at(c, a, r, c.top - 0.05 * k(i, 6) * k(i, 6));
        }
        if j == 0 {
            return at(c, a, c.radius(TOP) + corner(c.radius(TOP)), TOP - 0.1);
        }
        let share = j as f32 / rows as f32;
        let y = TOP
            + tall * (share + 0.45 * (k(j * 41, 7) - 0.5) / rows as f32)
            + tilt * tall / rows as f32 * 2.0 * (a - toward).cos()
            + 0.1 * (k(j * 41 + i, 8) - 0.5);
        let y = y.clamp(TOP + 0.05, c.top - 0.12);
        // Each bed a little turned and in or out on its neighbour.
        let a = a + 0.16 * (k(j, 44) - 0.5);
        let mut r = c.radius(y) + corner(c.radius(y))
            - 0.16 * k(j * 41 + i, 9) * k(j * 41 + i, 9)
            - 0.12 * k(j, 45);
        if j == cut {
            r -= 0.11 + 0.04 * k(i, 10);
        }
        if i == crack {
            r -= 0.17 * (1.0 - 0.6 * share);
        }
        at(c, a, r, y)
    };
    let stone = |tone: f32| look::summit::rock(p, tone + own);
    for j in 0..rows {
        for i in 0..sides {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let mid = (q[0] + q[2]) * 0.5;
            let out = Vec3::new(mid.x, 0.0, mid.z) + Vec3::Y * 0.05;
            // Broad planes: a column of faces shares most of its tone.
            let broad = 0.3 + 0.34 * k(i, 11) + 0.14 * k(j * 41, 12);
            let broad = if j + 1 == cut { broad - 0.16 } else { broad };
            let tris = if k(j * 41 + i, 13) < 0.5 {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 1, 3], [1, 2, 3]]
            };
            for (m, t) in tris.iter().enumerate() {
                let tone = broad + 0.09 * (k(j * 41 + i, 14 + m as u32) - 0.5);
                let mut rgb = stone(tone);
                // The damp and the soil at the foot.
                if j == 0 {
                    let v = t.map(|m| q[m]).iter().copied().sum::<Vec3>() / 3.0;
                    rgb = look::tint::mix(rgb, earth(p, c.x + v.x, c.z + v.z), 0.22);
                }
                kit.poly(&t.map(|m| q[m]), out, rgb);
            }
        }
    }
    // The top: one face, in broad wedges a shade apart.
    let middle = at(c, TAU * k(93, 15), crown * 0.35 * k(92, 15), c.top);
    for i in 0..sides {
        let (a, b) = (point(rows, i), point(rows, i + 1));
        let tone = 0.36 + 0.26 * k((i + crack) / 2, 17) + 0.05 * k(i, 18);
        kit.poly(&[a, b, middle], Vec3::Y, stone(tone));
    }
    // Cracks across the top, lichen, and on some a skin of turf.
    for m in 0..1 + (crown > 1.0) as usize {
        let turn = bearing((crack + m * sides / 2 + m) % sides);
        let mut from = Vec3::new(middle.x, c.top - c.middle().y + 0.005, middle.z);
        let end = at(c, turn, crown - 0.22, c.top + 0.005);
        for n in 1..=4 {
            let t = n as f32 / 4.0;
            let side = Vec3::new(-turn.sin(), 0.0, turn.cos());
            let mut to = from.lerp(end, 1.0 / (5 - n) as f32);
            if n < 4 {
                to += side * crown * 0.12 * (k(m * 7 + n, 46) - 0.5);
            }
            let w = side * 0.045 * (1.0 - 0.6 * t);
            kit.poly(
                &[from - w, from + w, to + w * 0.7, to - w * 0.7],
                Vec3::Y,
                stone(0.1),
            );
            from = to;
        }
    }
    let patches = 1 + (k(91, 19) * crown * 1.6) as usize;
    for m in 0..patches {
        let (a, r) = (TAU * k(m, 20), crown * 0.62 * k(m, 21).sqrt());
        let centre = at(c, a, r, c.top + 0.008 + 0.002 * m as f32);
        let wide = (0.1 + 0.3 * k(m, 22)).min(crown * 0.25);
        let col = look::tint::mix(stone(0.55), look::summit::lichen(p, k(m, 24)), 0.65);
        pad(kit, centre, wide, |n| k(m * 9 + n, 23), col);
    }
    if k(89, 47) < 0.3 {
        let (a, r) = (TAU * k(89, 48), crown * 0.4);
        let centre = at(c, a, r, c.top + 0.016);
        let col = look::summit::tussock(p, 0.6, 0.35);
        pad(kit, centre, crown * 0.34, |n| k(n, 49), col);
    }
    if k(90, 25) < 0.3 && crown > 0.8 {
        let (a, r) = (bearing(crack), crown * 0.55);
        for b in 0..14 {
            let base = at(
                c,
                a + 0.5 * (k(b, 26) - 0.5),
                r + 0.4 * (k(b, 27) - 0.5),
                c.top,
            );
            let t = TAU * k(b, 28);
            let way = Vec3::new(t.cos(), 0.0, t.sin());
            let w = Vec3::new(-way.z, 0.0, way.x) * 0.03;
            let tip = base + way * 0.08 + Vec3::Y * (0.07 + 0.09 * k(b, 29));
            let col = look::summit::tussock(p, 0.9, k(b, 30));
            for face in [way, -way] {
                soft.poly_lit(&[base - w, base + w, tip], face, Vec3::Y, col);
            }
        }
    }
    // Rubble at the foot: low enough to walk through.
    let chips = ((crown * 2.5) as usize).min(7);
    for m in 0..chips {
        let a = TAU * (m as f32 + 0.8 * k(m, 31)) / chips as f32;
        let size = 0.09 + 0.16 * k(m, 32) * k(m, 32);
        let base = at(c, a, c.radius(TOP) + 0.12 + 0.3 * k(m, 33), TOP);
        let ring: [Vec3; 5] = std::array::from_fn(|n| {
            let t = TAU * (n as f32 + 0.6 * k(m * 5 + n, 34)) / 5.0;
            base + Vec3::new(t.cos(), 0.0, t.sin()) * size * (0.7 + 0.7 * k(m * 5 + n, 35))
        });
        let apex = base + Vec3::Y * size * (0.7 + 0.5 * k(m, 36));
        for n in 0..5 {
            let (u, v) = (ring[n], ring[(n + 1) % 5]);
            let out = (u + v) * 0.5 - base + Vec3::Y * size;
            soft.poly(&[u, v, apex], out, stone(0.3 + 0.45 * k(m * 5 + n, 37)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangles(m: &Mesh) -> Vec<[Vec3; 3]> {
        let ps: Vec<Vec3> = m
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .iter()
            .map(|&v| Vec3::from(v))
            .collect();
        let idx: Vec<usize> = m.indices().expect("indices").iter().collect();
        idx.chunks(3).map(|t| [0, 1, 2].map(|k| ps[t[k]])).collect()
    }

    fn hit(o: Vec3, d: Vec3, t: [Vec3; 3]) -> Option<f32> {
        let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-8 {
            return None;
        }
        let s = o - t[0];
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        let at = e2.dot(q) / det;
        (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4 && at > 0.0).then_some(at)
    }

    /// **Every solid of the mat and the Tumble has its drawing**, plugs
    /// included, and each kind is told apart.
    #[test]
    fn every_lump_of_the_mat_and_the_tumble_is_claimed() {
        let mat = sim::shelf::mat::part().solids;
        let tumble = sim::shelf::tumble::part().solids;
        let mut seen = [0usize; 3];
        for s in mat.iter().chain(&tumble) {
            match s.shape {
                Shape::Round { .. } => {
                    let t = of(s).expect("claimed");
                    seen[t as usize] += 1;
                    assert_eq!(t == Thing::Block, s.material == Material::Rock);
                }
                _ => assert_eq!(s.material, Material::Wood, "only the logs are not lumps"),
            }
        }
        for &(x, z, r, h) in &sim::shelf::tumble::PLUGS {
            let lump = sim::shelf::kit::lump(x, z, h, r, Material::Rock);
            assert_eq!(of(&lump), Some(Thing::Block));
        }
        for &(x, z, r, h) in &sim::shelf::mat::PLUGS {
            let lump = sim::shelf::kit::lump(x, z, h, r, Material::Grass);
            assert_eq!(of(&lump), Some(Thing::Hummock));
        }
        println!(
            "hummocks {}, bushes {}, blocks {}",
            seen[0], seen[1], seen[2]
        );
        assert!(seen.iter().all(|&n| n > 5), "{seen:?}");
    }

    /// The peg's every solid has its drawing, the hanging root apart (it
    /// swings, and is drawn as every drift is) and its first flight, which is
    /// drawn as the mountain's stair is; so have the two crystals.
    #[test]
    fn every_solid_of_the_peg_is_claimed() {
        let mut n = std::collections::HashMap::new();
        let (flight, stem): (Vec<_>, Vec<_>) = sim::shelf::peg::part()
            .solids
            .into_iter()
            .partition(of_the_flight);
        // A tread and the rock under it, each.
        assert_eq!(flight.len(), 2 * sim::shelf::peg::START.len());
        assert!(flight.iter().all(|s| of(s).is_none()));
        for s in stem {
            *n.entry(of(&s).expect("claimed") as u32).or_insert(0) += 1;
        }
        let count = |t: Thing| n.get(&(t as u32)).copied().unwrap_or(0);
        let drums = (sim::shelf::peg::DRUMS * (sim::shelf::peg::RING_N + 1)) as usize;
        assert_eq!(count(Thing::Trunk), drums);
        assert_eq!(count(Thing::Cut), 1);
        assert_eq!(count(Thing::Ledge), sim::shelf::peg::TOPS.len());
        let [lit, dark] = sim::underfall::course::lip_crystals();
        assert_eq!(of(&lit), Some(Thing::Lit));
        assert_eq!(of(&dark), Some(Thing::Twin));
    }

    /// The peg is drawn where it is solid: its drums and cut top within the
    /// cone, its ledges inside their boxes with their tops where feet go.
    #[test]
    fn the_peg_is_drawn_where_it_is_solid() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let f = |v: sim::Fx| v.to_f32_for_render();
        let (mut over, mut off, mut verts) = (0.0f32, 0.0f32, 0);
        for (s, t) in peg_solids() {
            let c = cone(&s);
            let (mesh, soft) = draw(t, &s, &p);
            verts += mesh.count_vertices() + soft.map_or(0, |m| m.count_vertices());
            let tris = triangles(&mesh);
            let mid = c.middle().y;
            for v in tris.iter().flatten() {
                over = over.max(v.y + mid - c.top);
                match s.shape {
                    Shape::Turned {
                        half,
                        half_wide,
                        cos,
                        sin,
                    } => {
                        // Back into the slab's own frame.
                        let along = v.x * f(cos) + v.z * f(sin);
                        let across = v.z * f(cos) - v.x * f(sin);
                        over = over
                            .max(along.abs() - f(half))
                            .max(across.abs() - f(half_wide));
                    }
                    _ if t != Thing::Block => {
                        over = over.max(v.x.hypot(v.z) - c.radius(v.y + mid));
                    }
                    _ => {}
                }
            }
            if matches!(t, Thing::Ledge | Thing::Cut) {
                let near = tris
                    .iter()
                    .filter_map(|&t| hit(Vec3::new(0.3, c.top - mid + 3.0, 0.2), -Vec3::Y, t))
                    .fold(f32::MAX, f32::min);
                off = off.max((near - 3.0).abs());
            }
        }
        println!("peg: {over:.2} m out, tops off {off:.3} m, {verts} vertices");
        assert!(over < 0.2, "{over}");
        assert!(off < 0.02, "{off}");
    }

    /// **Drawn is solid**: on every lump, the face that casts shadows is never
    /// more than a few centimetres outside the cone or far inside it, and the
    /// top is where feet are.
    #[test]
    fn the_lumps_are_drawn_where_they_are_solid() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        // Outside, inside, and the top off level, per kind.
        let mut gaps = [[0.0f32; 4]; 3];
        let mut verts = [(0usize, 0usize); 3];
        let grown = |t: &Thing| matches!(t, Thing::Hummock | Thing::Bush | Thing::Block);
        for &(s, t) in lumps().iter().filter(|(_, t)| grown(t)) {
            let c = cone(&s);
            let (mesh, soft) = draw(t, &s, &p);
            let n = mesh.count_vertices() + soft.map_or(0, |m| m.count_vertices());
            verts[t as usize] = (verts[t as usize].0 + 1, verts[t as usize].1 + n);
            let tris = triangles(&mesh);
            let mid = c.middle().y;
            let g = &mut gaps[t as usize];
            // Outside: every vertex above the lid.
            for v in tris.iter().flatten() {
                let y = v.y + mid;
                if y > TOP + 0.01 {
                    g[0] = g[0].max(v.x.hypot(v.z) - c.radius(y));
                    g[0] = g[0].max(y - c.top);
                }
            }
            // Inside: rays in toward the axis, from just over the lid up.
            for step in 0..6 {
                let y = TOP + 0.08 + (c.top - TOP - 0.3) * step as f32 / 5.0;
                for k in 0..24 {
                    let a = TAU * k as f32 / 24.0 + 0.01;
                    let d = Vec3::new(a.cos(), 0.0, a.sin());
                    let o = Vec3::new(0.0, y - mid, 0.0) + d * 20.0;
                    let near = tris
                        .iter()
                        .filter_map(|&t| hit(o, -d, t))
                        .fold(f32::MAX, f32::min);
                    g[1] = g[1].max(c.radius(y) - (20.0 - near));
                }
            }
            // The top: straight down, out to all but its chipped edge.
            for k in 0..40 {
                let a = TAU * k as f32 / 40.0 * 7.0;
                let r = (c.radius(c.top) - 0.35).max(0.0) * ((k as f32 + 0.5) / 40.0).sqrt();
                let o = Vec3::new(a.cos() * r, c.top - mid + 3.0, a.sin() * r);
                let near = tris
                    .iter()
                    .filter_map(|&t| hit(o, -Vec3::Y, t))
                    .fold(f32::MAX, f32::min);
                g[2] = g[2].max((near - 3.0).abs());
            }
        }
        for (i, name) in ["hummock", "bush", "block"].iter().enumerate() {
            let [over, under, off, _] = gaps[i];
            let (n, v) = verts[i];
            println!(
                "{name}: {over:.2} m out, {under:.2} m in, top off {off:.3} m; {n} lumps, {v} vertices"
            );
        }
        for g in gaps {
            assert!(g[0] < 0.2, "{g:?}: outside");
            assert!(g[1] < 0.55, "{g:?}: inside");
            assert!(g[2] < 0.06, "{g:?}: the top");
        }
    }
}
