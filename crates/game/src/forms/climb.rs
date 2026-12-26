//! **The climbs on the Underfall's lid and the way to them, drawn**: the
//! mountain's stair, its hung and swaying slabs and fallen treads as broken
//! stone of the mountain's own rock (`sim::shelf::peak`, `way::STRAYS`), the
//! tower's first flight in the tower's stone (`sim::shelf::peg::START`), the
//! root that swings on the tower, and the trodden way. All inside the solids
//! the simulation stands bodies on. Colours are `look::summit`.

use super::*;
use sim::arena::Shape;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// The lid's top, metres.
const TOP: f32 = sim::underfall::layout::SHELF_TOP as f32;

/// **What one of the climbs' solids is drawn as.**
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    /// The rock under a tread: drawn with the tread.
    Under,
    /// A step of a flight: its tread's solid, drawn down to `foot` (map
    /// metres); in the tower's stone or the mountain's.
    Step { foot: f32, tower: bool },
    /// A broken slab: hung, swaying, fallen, or the gate's lintel.
    Slab,
    /// A standing stone of the gate.
    Jamb,
    /// The swinging root of the tower.
    Root,
    /// A patch of the worn way: the way is drawn in one, by [`way`].
    Patch,
}

fn m(v: sim::Fx) -> f32 {
    v.to_f32_for_render()
}

fn turned(s: &Solid) -> Option<(f32, f32, f32, f32)> {
    match s.shape {
        Shape::Turned {
            half,
            half_wide,
            cos,
            sin,
        } => Some((m(half), m(half_wide), m(cos), m(sin))),
        _ => None,
    }
}

fn table() -> &'static [(Solid, Piece)] {
    static ALL: OnceLock<Vec<(Solid, Piece)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        let same_axis = |a: &Solid, b: &Solid| {
            let (a, b) = (middle(a), middle(b));
            (a.x - b.x).abs() < 0.01 && (a.z - b.z).abs() < 0.01
        };
        // A flight: a tread, and under it (the solid before) its rock.
        let mut flight = |solids: &[Solid], tower: bool| {
            let mut under: Option<Solid> = None;
            for &s in solids {
                if turned(&s).is_none() {
                    // The gate's jambs.
                    if !tower && s.material == Material::Stone {
                        out.push((s, Piece::Jamb));
                    }
                    continue;
                }
                match s.material {
                    Material::Rock => under = Some(s),
                    Material::Stone => match under.take().filter(|u| same_axis(u, &s)) {
                        Some(u) => {
                            out.push((u, Piece::Under));
                            let foot = m(u.min.y);
                            out.push((s, Piece::Step { foot, tower }));
                        }
                        None => out.push((s, Piece::Slab)),
                    },
                    _ => {}
                }
            }
        };
        let stair = sim::shelf::peak::stair();
        flight(&stair.solids, false);
        let peg = sim::shelf::peg::part();
        // The tower's flight only: its ledges are Rock with no tread.
        let start: Vec<Solid> = peg
            .solids
            .iter()
            .copied()
            .filter(|s| turned(s).is_some() && (s.material == Material::Stone || m(s.min.y) < TOP))
            .collect();
        flight(&start, true);
        out.extend(stair.drifts.iter().map(|d| (d.solid, Piece::Slab)));
        out.extend(peg.drifts.iter().map(|d| (d.solid, Piece::Root)));
        for s in sim::shelf::way::part().solids {
            match s.material {
                Material::Peat => out.push((s, Piece::Patch)),
                Material::Stone => out.push((s, Piece::Slab)),
                _ => {}
            }
        }
        out
    })
}

/// **Is this solid one of the climbs', and what is it?** (The Underfall's
/// only: the caller asks by arena.)
pub fn of(s: &Solid) -> Option<Piece> {
    table()
        .iter()
        .find(|(a, _)| a.min == s.min && a.max == s.max && a.material == s.material)
        .map(|&(_, p)| p)
}

fn middle(s: &Solid) -> Vec3 {
    Vec3::new(
        (m(s.min.x) + m(s.max.x)) * 0.5,
        (m(s.min.y) + m(s.max.y)) * 0.5,
        (m(s.min.z) + m(s.max.z)) * 0.5,
    )
}

/// **A piece drawn**, about its solid's middle; `None` for what another piece
/// draws.
pub fn draw(piece: Piece, s: &Solid, p: &Palette) -> Option<Mesh> {
    let mid = middle(s);
    let seed = super::seed_of(mid, Vec3::ZERO);
    let horizon = look::skies::of(ArenaId::UNDERFALL).resolved().horizon;
    let rock = |t: f32| look::summit::stair(p, t, horizon);
    let tall = m(s.max.y) - m(s.min.y);
    match piece {
        Piece::Under | Piece::Patch => None,
        Piece::Jamb => Some(jamb(s, seed, rock)),
        Piece::Step { foot, tower } => {
            let (hx, hz, cos, sin) = turned(s)?;
            // On the lid, or hung in the air.
            let grounded = foot < TOP;
            let shape = Broken {
                hx,
                hz,
                top: tall * 0.5,
                foot: foot - mid.y,
                ragged: if grounded { 0.0 } else { 0.45 },
                taper: 0.0,
                rough: 1.0,
            };
            let mut mesh = if tower {
                broken(&shape, seed, |t| look::summit::stem(p, t))
            } else {
                broken(&shape, seed, rock)
            };
            super::turn(&mut mesh, cos, sin);
            Some(mesh)
        }
        Piece::Slab => {
            let (hx, hz, cos, sin) = turned(s)?;
            let grounded = m(s.min.y) < TOP;
            let shape = Broken {
                hx,
                hz,
                top: tall * 0.5,
                foot: -tall * 0.5,
                ragged: if grounded { 0.0 } else { 0.6 },
                taper: 0.0,
                rough: 1.0,
            };
            let mut mesh = broken(&shape, seed, rock);
            super::turn(&mut mesh, cos, sin);
            Some(mesh)
        }
        Piece::Root => Some(root(s, p)),
    }
}

/// A block of broken stone in its own axes: half length and width, its top
/// and foot about the middle of the solid, and how much of its height its
/// underside is broken away (nothing where it stands on the ground).
pub struct Broken {
    pub hx: f32,
    pub hz: f32,
    pub top: f32,
    pub foot: f32,
    pub ragged: f32,
    /// How much further in each bed below the second is, metres.
    pub taper: f32,
    /// How deep its faces and knocked corners are cut, as a share of a
    /// climb's: under 1 for a block that has to stay nearer its solid.
    pub rough: f32,
}

/// **A broken block**: flat on top at the solid's top but for its edge, which
/// is chipped and its corners knocked off; faces of uneven planes, none far
/// inside the solid and none outside it; a ragged underside where it hangs.
pub fn broken(b: &Broken, seed: u32, rock: impl Fn(f32) -> [f32; 3]) -> Mesh {
    let (hx, hz) = (b.hx, b.hz);
    let k = |a: usize, c: u32| hash01(seed, a as u32, 400 + c);
    // The plan: round the rectangle, each corner knocked off by its own.
    let cut: [f32; 4] =
        std::array::from_fn(|i| (0.18 + 0.3 * k(i, 0)).min(hx.min(hz) * 0.4) * b.rough);
    let pts = [
        [-hx + cut[0], -hz],
        [hx - cut[1], -hz],
        [hx, -hz + cut[1]],
        [hx, hz - cut[2]],
        [hx - cut[2], hz],
        [-hx + cut[3], hz],
        [-hx, hz - cut[3]],
        [-hx, -hz + cut[0]],
    ];
    let mut rim: Vec<(Vec3, Vec3)> = Vec::new();
    for i in 0..pts.len() {
        let (a, c) = (pts[i], pts[(i + 1) % pts.len()]);
        let d = Vec3::new(c[0] - a[0], 0.0, c[1] - a[1]);
        let n = (d.length() / 0.75).ceil().max(1.0) as usize;
        let out = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
        for t in 0..n {
            let f = (t as f32
                + if t > 0 {
                    0.5 * (k(i * 17 + t, 1) - 0.5)
                } else {
                    0.0
                })
                / n as f32;
            rim.push((Vec3::new(a[0], 0.0, a[1]) + d * f, out));
        }
    }
    let n = rim.len();
    let tall = b.top - b.foot;
    // Beds down the face: the edge, and one every half metre or so.
    let beds = ((tall / 0.6).round() as usize).clamp(2, 4);
    let lowest = |i: usize| b.foot + tall * b.ragged * k(i / 2, 2) * (0.5 + 0.5 * k(i, 3));
    let point = |j: usize, i: usize| -> Vec3 {
        let i = i % n;
        let (q, out) = rim[i];
        if j == 0 {
            // The chipped edge: a little in and a little down, now and then
            // a bite.
            let bite = if k(i, 4) < 0.14 { 0.14 } else { 0.0 };
            let v = q - out * (0.01 + 0.07 * k(i, 5) + bite);
            return v + Vec3::Y * (b.top - 0.02 - 0.07 * k(i, 6) - bite * 0.6);
        }
        let low = lowest(i);
        let high = b.top - (0.16 + 0.22 * k(i, 7)).min(tall * 0.4);
        let share = (j - 1) as f32 / beds as f32;
        let mut y = high + (low - high) * share;
        if j > 1 && j <= beds {
            y += 0.3 * (k(j * 31 + i, 8) - 0.5) * (high - low) / beds as f32;
        }
        let mut inset = if j == 1 {
            0.06 * k(i, 9)
        } else {
            0.17 * k(j * 31 + i, 10) * k(j * 31 + i, 10) + 0.07 * k(i / 3, 11)
        };
        inset *= b.rough;
        inset += b.taper * j.saturating_sub(2) as f32;
        if j > beds && b.ragged > 0.0 {
            inset += 0.15 + 0.3 * k(i, 12);
        }
        q - out * inset + Vec3::Y * y
    };
    let own = 0.14 * (k(99, 13) - 0.5);
    let mut kit = Kit::new();
    for j in 0..=beds {
        for (i, &(_, away)) in rim.iter().enumerate() {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let out = away + Vec3::Y * if j == 0 { 0.7 } else { 0.0 };
            let tone = if j == 0 {
                // The worn lip.
                0.6 + 0.2 * k(i, 14)
            } else {
                // The face, in the shade of its own lip.
                0.02 + 0.24 * k(i / 2, 15) + 0.12 * k(j * 31, 16) - 0.03 * j as f32
            };
            let tris = if k(j * 41 + i, 17) < 0.5 {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 1, 3], [1, 2, 3]]
            };
            for (t, tri) in tris.iter().enumerate() {
                let jit = 0.1 * (k(j * 41 + i, 18 + t as u32) - 0.5);
                kit.poly(&tri.map(|v| q[v]), out, rock(tone + own + jit));
            }
        }
    }
    // The top: flat at the solid's top, worn paler where it is walked.
    let inner = |i: usize| {
        let q = rim[i % n].0;
        Vec3::new(
            q.x * (1.0 - 0.3 / hx.max(0.4)),
            b.top,
            q.z * (1.0 - 0.3 / hz.max(0.4)),
        )
    };
    let crown = Vec3::new(
        hx * 0.3 * (k(1, 20) - 0.5),
        b.top,
        hz * 0.3 * (k(2, 20) - 0.5),
    );
    for i in 0..n {
        let (a, c) = (point(0, i), point(0, i + 1));
        let (ia, ic) = (inner(i), inner(i + 1));
        let tone = 0.64 + 0.18 * k(i / 2, 21) + own;
        kit.poly(&[a, c, ic], Vec3::Y, rock(tone));
        kit.poly(&[a, ic, ia], Vec3::Y, rock(tone - 0.08));
        kit.poly(
            &[ia, ic, crown],
            Vec3::Y,
            rock(0.7 + 0.14 * k(i / 3, 22) + own),
        );
    }
    // The underside, to a few low points.
    let belly = Vec3::new(0.0, b.foot, 0.0);
    for (i, &(_, away)) in rim.iter().enumerate() {
        kit.poly(
            &[point(beds + 1, i), point(beds + 1, i + 1), belly],
            away - Vec3::Y * 2.0,
            rock(0.12 * k(i / 2, 23)).map(|v| v * 0.8),
        );
    }
    kit.build()
}

/// **A standing stone of the gate**: rough faces about the solid's cone.
fn jamb(s: &Solid, seed: u32, rock: impl Fn(f32) -> [f32; 3]) -> Mesh {
    let c = super::field::cone(s);
    let mid = middle(s);
    const SIDES: usize = 7;
    const ROWS: usize = 6;
    let k = |a: usize, b: u32| hash01(seed, a as u32, 430 + b);
    let point = |j: usize, i: usize| {
        let i = i % SIDES;
        let y = c.foot + (c.top - c.foot) * j as f32 / ROWS as f32;
        let a = TAU * (i as f32 + 0.4 * (k(j * 11 + i, 0) - 0.5)) / SIDES as f32;
        let r = c.radius(y) * (1.06 - 0.22 * k(j * 11 + i, 1));
        Vec3::new(a.cos() * r, y - mid.y, a.sin() * r)
    };
    let mut kit = Kit::new();
    for j in 0..ROWS {
        for i in 0..SIDES {
            let q = [
                point(j, i),
                point(j, i + 1),
                point(j + 1, i + 1),
                point(j + 1, i),
            ];
            let out = (q[0] + q[2]) * Vec3::new(0.5, 0.0, 0.5);
            let tone = 0.2 + 0.4 * k(i, 2) + 0.2 * k(j, 3);
            kit.poly(&[q[0], q[1], q[2]], out, rock(tone));
            kit.poly(&[q[0], q[2], q[3]], out, rock(tone + 0.08));
        }
    }
    for i in 0..SIDES {
        kit.poly(
            &[
                point(ROWS, i),
                point(ROWS, i + 1),
                Vec3::Y * (c.top - mid.y),
            ],
            Vec3::Y,
            rock(0.7),
        );
    }
    kit.build()
}

/// **The swinging root** of the tower, about its solid's middle: a gnarled
/// knee of root, level on top where a body lands, that comes down out of the
/// tower's flank and trails away below in fibres.
fn root(s: &Solid, p: &Palette) -> Mesh {
    let mid = middle(s);
    let seed = super::seed_of(mid, Vec3::ZERO);
    let k = |a: usize, b: u32| hash01(seed, a as u32, 450 + b);
    let (hx, hz, cos, sin) = turned(s).unwrap_or((1.0, 0.9, 1.0, 0.0));
    let tall = m(s.max.y) - m(s.min.y);
    let bark = |t: f32| look::summit::root(p, t);
    let knee = broken(
        &Broken {
            hx,
            hz,
            top: tall * 0.5,
            foot: -tall * 0.5,
            ragged: 0.7,
            taper: 0.2,
            rough: 1.0,
        },
        seed,
        // Furrowed: the same faces, their tones drawn apart.
        |t| bark((t - 0.45) * 1.8 + 0.45),
    );
    let mut kit = Kit::new();
    let mut knee = knee;
    super::turn(&mut knee, cos, sin);
    kit.keep(&knee, Transform::IDENTITY);
    // Toward the tower's axis.
    let peg = sim::shelf::peg::PEG;
    let inward = Vec3::new(
        peg.0 as f32 / 100.0 - mid.x,
        0.0,
        peg.1 as f32 / 100.0 - mid.z,
    )
    .normalize_or(Vec3::X);
    let across = Vec3::new(-inward.z, 0.0, inward.x);
    // A strand: a bent, tapering run of tubes through points.
    let mut strand = |pts: &[Vec3], r0: f32, r1: f32, tone: f32| {
        let n = pts.len() - 1;
        for i in 0..n {
            let r = |i: usize| r0 + (r1 - r0) * i as f32 / n as f32;
            kit.tube(
                pts[i],
                pts[i + 1],
                r(i),
                r(i + 1),
                6,
                bark(tone + 0.3 * (k(i, 1) - 0.5)),
                None,
            );
        }
    };
    // Up and into the tower: two strands wound on each other, from the knee's
    // inner side to well inside the rock at every point of its swing.
    for (w, r) in [(-0.3f32, 0.3f32), (0.3, 0.22)] {
        let pts: [Vec3; 7] = std::array::from_fn(|i| {
            let t = i as f32 / 6.0;
            let turn = t * 5.0 + if w > 0.0 { 3.1 } else { 0.0 };
            inward * (0.55 + 4.4 * t * t)
                + across * (w * (1.0 - t) + 1.1 * w.signum() * (t * PI).sin() + 0.16 * turn.sin())
                + Vec3::Y * (tall * 0.3 + 7.5 * t + 0.16 * turn.cos())
        });
        strand(&pts, r, r * 1.25, 0.5 + w);
    }
    // Down: the root's own end, long and tapering, and its fibres.
    for j in 0..6 {
        let from = Vec3::new((k(j, 2) - 0.5) * hx, -tall * 0.2, (k(j, 3) - 0.5) * hz);
        let long = if j == 0 { 5.5 } else { 1.2 + 2.4 * k(j, 4) };
        let drift = Vec3::new(k(j, 5) - 0.5, 0.0, k(j, 6) - 0.5);
        let pts: [Vec3; 5] = std::array::from_fn(|i| {
            let t = i as f32 / 4.0;
            let wig = Vec3::new(k(j * 7 + i, 7) - 0.5, 0.0, k(j * 7 + i, 8) - 0.5);
            from + drift * t * 0.7 + wig * 0.22 * t - Vec3::Y * long * t
        });
        let thick = if j == 0 { 0.5 } else { 0.1 + 0.08 * k(j, 9) };
        strand(&pts, thick, 0.012, 0.35 + 0.4 * k(j, 10));
    }
    kit.build()
}

/// **The trodden way**, into the lid's ground: bare earth along the worn way's
/// three legs, its edges uneven and faded into the ground's own colour. The
/// way's solid patches stand 6 to 8 cm proud; the earth is drawn half that
/// high and level, so a foot is never more than a boot's sole off it, and with
/// no steps in it for the ink to draw. Colour and height at a point are
/// functions of the point, so where the legs meet the two agree. `o` is the
/// mesh's origin.
pub fn way(kit: &mut Kit, o: Vec3, p: &Palette) {
    let legs: Vec<Vec<Vec2>> = sim::shelf::way::legs()
        .iter()
        .map(|leg| {
            leg.iter()
                .map(|q| Vec2::new(q.0 as f32 / 100.0, q.1 as f32 / 100.0))
                .collect()
        })
        .collect();
    let off = |q: Vec2| {
        legs.iter()
            .flat_map(|l| l.windows(2))
            .map(|w| {
                let d = w[1] - w[0];
                let t = ((q - w[0]).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
                q.distance(w[0] + d * t)
            })
            .fold(f32::MAX, f32::min)
    };
    let colour = |q: Vec2| {
        let ragged = 1.3 * (vnoise(21, q.x / 2.1, q.y / 2.1, 460) - 0.5)
            + 0.5 * (vnoise(22, q.x / 0.7, q.y / 0.7, 461) - 0.5);
        let wear = 1.0 - smooth((off(q) + ragged - 0.65) / 0.95);
        let patch = vnoise(23, q.x / 3.3, q.y / 3.3, 462) * 0.7
            + vnoise(24, q.x / 0.9, q.y / 0.9, 463) * 0.6
            - 0.15;
        look::tint::mix(
            summit::drawn_ground(p, q.x, q.y),
            look::summit::trodden(p, patch),
            wear,
        )
    };
    // Across the way, metres from its middle line.
    const ACROSS: [f32; 9] = [-2.0, -1.5, -1.05, -0.55, 0.0, 0.55, 1.05, 1.5, 2.0];
    /// How high its middle is drawn over the ground, metres.
    const RISE: f32 = 0.04;
    /// Along it, from one row to the next.
    const PACE: f32 = 0.6;
    for leg in &legs {
        let total: f32 = leg.windows(2).map(|w| w[0].distance(w[1])).sum();
        let at = |s: f32| {
            let mut left = s.clamp(0.0, total);
            for w in leg.windows(2) {
                let len = w[0].distance(w[1]);
                if left <= len {
                    return w[0].lerp(w[1], left / len);
                }
                left -= len;
            }
            leg[leg.len() - 1]
        };
        let rows = (total / PACE).ceil() as usize;
        let mut last: Option<[u32; 9]> = None;
        for r in 0..=rows {
            let s = total * r as f32 / rows as f32;
            let dir = (at(s + 2.0) - at(s - 2.0)).normalize_or(Vec2::X);
            let side = Vec2::new(-dir.y, dir.x);
            let row: [u32; 9] = std::array::from_fn(|i| {
                let q = at(s) + side * ACROSS[i];
                let high = 1.0 - smooth((off(q) - 0.9) / 1.0);
                let y = TOP + 0.008 + (RISE - 0.008) * high - o.y;
                kit.vert(Vec3::new(q.x - o.x, y, q.y - o.z), Vec3::Y, colour(q), 1.0)
            });
            if let Some(back) = last {
                for i in 0..8 {
                    kit.tri(back[i], row[i], row[i + 1]);
                    kit.tri(back[i], row[i + 1], back[i + 1]);
                }
            }
            last = Some(row);
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn triangles(mesh: &Mesh) -> Vec<[Vec3; 3]> {
        let ps: Vec<Vec3> = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .iter()
            .map(|&v| Vec3::from(v))
            .collect();
        let idx: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        idx.chunks(3).map(|t| [0, 1, 2].map(|k| ps[t[k]])).collect()
    }

    pub fn first(tris: &[[Vec3; 3]], o: Vec3, d: Vec3) -> Option<f32> {
        tris.iter()
            .filter_map(|t| {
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
            })
            .reduce(f32::min)
    }

    /// **Every tread, slab and the root are drawn where they are stood on**:
    /// the top flat at the solid's top up to a chip's breadth of the edge, and
    /// the upper half of each face no further in than a hand or two nor out.
    #[test]
    fn the_climbs_are_drawn_where_they_are_solid() {
        let p = look::palette::of(ArenaId::UNDERFALL);
        let mut pieces = [0usize; 3];
        let (mut worst_top, mut worst_side, mut count) = (0.0f32, 0.0f32, 0usize);
        for &(s, piece) in table() {
            if matches!(piece, Piece::Under | Piece::Patch) {
                assert!(draw(piece, &s, &p).is_none());
                continue;
            }
            let mesh = draw(piece, &s, &p).expect("drawn");
            count += triangles(&mesh).len();
            let Some((hx, hz, cos, sin)) = turned(&s) else {
                continue;
            };
            match piece {
                Piece::Step { .. } => pieces[0] += 1,
                Piece::Slab => pieces[1] += 1,
                Piece::Root => pieces[2] += 1,
                _ => {}
            }
            // The root's strands rise over its own top, so only its seat is
            // asked about from under them.
            let tris = triangles(&mesh);
            let top = (m(s.max.y) - m(s.min.y)) * 0.5;
            let way = |x: f32, z: f32| Vec3::new(x * cos - z * sin, 0.0, x * sin + z * cos);
            let steps = 8;
            for i in 0..=steps {
                for j in 0..=steps {
                    let (u, v) = (
                        i as f32 / steps as f32 * 2.0 - 1.0,
                        j as f32 / steps as f32 * 2.0 - 1.0,
                    );
                    let o = way(u * (hx - 0.45), v * (hz - 0.45)) + Vec3::Y * (top + 0.05);
                    let at = first(&tris, o, -Vec3::Y).expect("a top");
                    worst_top = worst_top.max((at - 0.05).abs());
                }
            }
            if piece == Piece::Root {
                continue;
            }
            for i in 0..=steps {
                let u = (i as f32 / steps as f32 * 2.0 - 1.0) * 0.7;
                for (from, dir, edge) in [
                    (way(u * hx, hz + 1.0), way(0.0, -1.0), 1.0),
                    (way(u * hx, -hz - 1.0), way(0.0, 1.0), 1.0),
                    (way(hx + 1.0, u * hz), way(-1.0, 0.0), 1.0),
                    (way(-hx - 1.0, u * hz), way(1.0, 0.0), 1.0),
                ] {
                    // Down the face as far as the underside is not broken
                    // away: no lower than 0.4 m, or half a thin slab.
                    for down in [0.15f32, 0.3, 0.45] {
                        let y = top - down.min(top * 0.8);
                        let at = first(&tris, from + Vec3::Y * y, dir).expect("a face");
                        if (at - edge).abs() > worst_side {
                            println!("{piece:?} {hx}x{hz} down {down}: {}", at - edge);
                        }
                        worst_side = worst_side.max((at - edge).abs());
                    }
                }
            }
        }
        println!(
            "{pieces:?} pieces, {count} triangles, top {worst_top:.3} m, side {worst_side:.3} m"
        );
        assert_eq!(pieces[0], 8 + 8 + 4);
        assert_eq!(pieces[2], 1);
        assert!(worst_top < 0.13, "the top is {worst_top} m off");
        assert!(worst_side < 0.3, "a face is {worst_side} m off");
    }
}
