//! **The city's wall over the hunters' camp**, with its towers, batter,
//! buttresses, battlements and shut gate, and the plain roofs behind it: one
//! mesh, from the wall's own tables (`sim::harrow::wall`). What a body meets
//! is the tables' boxes; battlements, arch and roofs are drawn only, where
//! nobody can reach. `look::camp` has the colours.

use bevy::prelude::*;
use sim::arena::{Material, Solid};
use sim::harrow::Kind;
use sim::harrow::wall::{self, Run};

use crate::forms::Kit;
use crate::shapes::hash01;
use look::camp as col;

/// How far under the floor the masonry starts.
const FOOT: f32 = -3.0;
/// The joint between two blocks.
const JOINT: f32 = 0.07;

fn m(cm: i32) -> f32 {
    cm as f32 / 100.0
}

/// Is this box the one the whole wall is drawn with: the gate's lintel?
pub fn is_anchor(s: &Solid) -> bool {
    s.material == Material::Stone
        && (s.min.y.to_f32_for_render() - m(wall::GATE_HEIGHT)).abs() < 0.05
}

/// Is this box the gate's doors?
pub fn is_doors(s: &Solid) -> bool {
    let x = (s.min.x.to_f32_for_render() + s.max.x.to_f32_for_render()) * 0.5;
    let z = s.max.z.to_f32_for_render();
    s.material == Material::Wood && z < -35.0 && x > m(wall::GATE.0) && x < m(wall::GATE.1)
}

/// A run of the wall on the floor: its west end, its way, the way out of its
/// face toward the camp, and its length.
#[derive(Clone, Copy)]
struct Line {
    from: Vec3,
    dir: Vec3,
    out: Vec3,
    long: f32,
}

impl Line {
    fn of(r: &Run) -> Line {
        let from = Vec3::new(m(r.from.0), 0.0, m(r.from.1));
        let way = Vec3::new(m(r.to.0), 0.0, m(r.to.1)) - from;
        let dir = way.normalize();
        Line {
            from,
            dir,
            out: Vec3::new(-dir.z, 0.0, dir.x),
            long: way.length(),
        }
    }

    fn at(&self, t: f32, out: f32, y: f32) -> Vec3 {
        self.from + self.dir * t + self.out * out + Vec3::Y * y
    }

    fn t_at(&self, x: i32) -> f32 {
        (m(x) - self.from.x) / self.dir.x
    }
}

/// An upright face: from `o` (at height nought) `long` metres along `u`,
/// facing `n`.
#[derive(Clone, Copy)]
struct Face {
    o: Vec3,
    u: Vec3,
    n: Vec3,
    long: f32,
}

impl Face {
    fn at(&self, a: f32, y: f32) -> Vec3 {
        self.o + self.u * a + Vec3::Y * y
    }
}

/// The courses' beds, from the foot up: large at the foot, smaller above.
fn beds() -> Vec<f32> {
    let mut y = FOOT;
    let mut out = vec![y];
    let mut i = 0;
    while y < 48.0 {
        let high = 2.4 - 1.6 * (y.max(0.0) / 22.0).min(1.0);
        y += high * (0.85 + 0.3 * hash01(i, 7, 211));
        out.push(y);
        i += 1;
    }
    out
}

pub(crate) struct Mason<'a> {
    pub k: &'a mut Kit,
    pub p: &'a look::Palette,
    beds: Vec<f32>,
}

impl<'a> Mason<'a> {
    pub fn new(k: &'a mut Kit, p: &'a look::Palette) -> Mason<'a> {
        Mason { k, p, beds: beds() }
    }

    fn colour(&self, rgb: [f32; 3], k: f32) -> [f32; 3] {
        self.p.surface(rgb).map(|v| (v * k).min(1.0))
    }

    fn quad(&mut self, f: Face, (a, b): (f32, f32), (y0, y1): (f32, f32), rgb: [f32; 3]) {
        let pts = [f.at(a, y0), f.at(b, y0), f.at(b, y1), f.at(a, y1)];
        self.k.poly(&pts, f.n, rgb);
    }

    /// **A face in courses of blocks**, `y0` to `y1`, in three tones, each
    /// block's width its own.
    fn courses(&mut self, f: Face, (y0, y1): (f32, f32), tones: [[f32; 3]; 3], seed: u32) {
        let beds = std::mem::take(&mut self.beds);
        for (c, pair) in beds.windows(2).enumerate() {
            let (lo, hi) = (pair[0].max(y0), pair[1].min(y1));
            if hi - lo < 0.02 {
                continue;
            }
            let tall = pair[1] - pair[0];
            let joint = self.colour(tones[1], 0.72);
            let bed = (lo + JOINT).min(hi);
            self.quad(f, (0.0, f.long), (lo, bed), joint);
            let c = c as u32;
            let mut a = -tall * 2.0 * hash01(seed, c, 213);
            let mut i = 0;
            while a < f.long {
                let wide = tall * (1.3 + 1.7 * hash01(seed + i, c, 215));
                let (from, to) = (a.max(0.0), (a + wide).min(f.long));
                a += wide;
                i += 1;
                if to - from < 0.02 || hi - bed < 0.01 {
                    continue;
                }
                let tone = tones[(hash01(seed + i, c, 217) * 3.0) as usize % 3];
                let rgb = self.colour(tone, 0.95 + 0.1 * hash01(seed + i, c, 219));
                let cut = (from + JOINT).min(to);
                self.quad(f, (from, cut), (bed, hi), joint);
                self.quad(f, (cut, to), (bed, hi), rgb);
            }
        }
        self.beds = beds;
    }

    /// A box lying along a line, `t` along it, `out` off its face, `y` up:
    /// its front, ends and top, in courses.
    fn block(
        &mut self,
        line: Line,
        t: (f32, f32),
        out: (f32, f32),
        y: (f32, f32),
        tones: [[f32; 3]; 3],
        seed: u32,
    ) {
        let front = Face {
            o: line.at(t.0, out.1, 0.0),
            u: line.dir,
            n: line.out,
            long: t.1 - t.0,
        };
        self.courses(front, y, tones, seed);
        for (at, n, side) in [(t.0, -line.dir, 1), (t.1, line.dir, 2)] {
            let end = Face {
                o: line.at(at, out.0, 0.0),
                u: line.out,
                n,
                long: out.1 - out.0,
            };
            self.courses(end, y, tones, seed + 100 * side);
        }
        let top = self.colour(col::WALL_TOP, 1.0);
        self.k.poly(
            &[
                line.at(t.0, out.0, y.1),
                line.at(t.1, out.0, y.1),
                line.at(t.1, out.1, y.1),
                line.at(t.0, out.1, y.1),
            ],
            Vec3::Y,
            top,
        );
    }

    /// **A stepped foot with sloped tops**, inside the steps a body meets:
    /// `(half width, how far out, how high)` from the lowest and widest.
    fn stepped(&mut self, line: Line, t: f32, steps: &[(f32, f32, f32)], fall: f32, seed: u32) {
        let mut low = FOOT;
        for (i, &(half, proud, high)) in steps.iter().enumerate() {
            let back = steps.get(i + 1).map_or(0.0, |s| s.1);
            let lip = high - fall.min((high - low) * 0.6);
            self.wedge(
                line,
                (t - half, t + half),
                (proud, back),
                (low, lip, high),
                seed + i as u32,
            );
            low = high;
        }
    }

    /// One step: a front in courses up to its lip, the sloped top back to the
    /// next step, and its two ends.
    fn wedge(
        &mut self,
        line: Line,
        t: (f32, f32),
        (proud, back): (f32, f32),
        (low, lip, high): (f32, f32, f32),
        seed: u32,
    ) {
        let front = Face {
            o: line.at(t.0, proud, 0.0),
            u: line.dir,
            n: line.out,
            long: t.1 - t.0,
        };
        self.courses(front, (low, lip), col::WALL, seed);
        let slope = [
            line.at(t.0, proud, lip),
            line.at(t.1, proud, lip),
            line.at(t.1, back, high),
            line.at(t.0, back, high),
        ];
        let top = self.colour(col::WALL_TOP, 1.0);
        let up = Vec3::Y * (proud - back) + line.out * (high - lip);
        self.k.poly(&slope, up, top);
        for (at, n) in [(t.0, -line.dir), (t.1, line.dir)] {
            let end = Face {
                o: line.at(at, 0.0, 0.0),
                u: line.out,
                n,
                long: proud,
            };
            self.courses(end, (FOOT, lip), col::WALL, seed + 50);
            let rgb = self.colour(col::WALL[1], 1.0);
            self.k.poly(
                &[
                    line.at(at, 0.0, lip),
                    line.at(at, proud, lip),
                    line.at(at, back, high),
                    line.at(at, 0.0, high),
                ],
                n,
                rgb,
            );
        }
    }

    /// Battlements along a face's top: a merlon every couple of metres,
    /// standing `high` on the wall.
    fn merlons(&mut self, f: Face, top: f32, tones: [[f32; 3]; 3]) {
        const WIDE: f32 = 1.3;
        const APART: f32 = 2.4;
        let count = ((f.long + APART - WIDE) / APART).floor().max(1.0) as u32;
        let spare = (f.long - WIDE) / (count.max(2) - 1) as f32;
        for i in 0..count {
            let a = i as f32 * spare;
            let rgb = self.colour(tones[i as usize % 3], 1.0);
            let cap = self.colour(col::WALL_TOP, 1.0);
            let c = |a: f32, back: f32, y: f32| f.at(a, y) - f.n * back;
            let (y0, y1) = (top, top + 1.4);
            let front = [
                c(a, 0.0, y0),
                c(a + WIDE, 0.0, y0),
                c(a + WIDE, 0.0, y1),
                c(a, 0.0, y1),
            ];
            self.k.poly(&front, f.n, rgb);
            for (x, n) in [(a, -f.u), (a + WIDE, f.u)] {
                let side = [c(x, 0.0, y0), c(x, 0.7, y0), c(x, 0.7, y1), c(x, 0.0, y1)];
                self.k.poly(&side, n, rgb);
            }
            let lid = [
                c(a, 0.0, y1),
                c(a + WIDE, 0.0, y1),
                c(a + WIDE, 0.7, y1),
                c(a, 0.7, y1),
            ];
            self.k.poly(&lid, Vec3::Y, cap);
        }
    }

    fn wall(&mut self) {
        for (k, r) in wall::RUNS.iter().enumerate() {
            let line = Line::of(r);
            let top = m(r.top);
            let seed = 1000 * k as u32;
            let body = (-m(wall::THICK), 0.0);
            let (a, b) = (-0.5, line.long + 0.5);
            if k == wall::GATE_RUN {
                let (g0, g1) = (line.t_at(wall::GATE.0), line.t_at(wall::GATE.1));
                self.block(line, (a, g0), body, (FOOT, top), col::WALL, seed);
                self.block(line, (g1, b), body, (FOOT, top), col::WALL, seed + 300);
                self.block(
                    line,
                    (g0, g1),
                    body,
                    (m(wall::GATE_HEIGHT), top),
                    col::WALL,
                    seed + 600,
                );
                self.gate(line, (g0, g1));
            } else {
                self.block(line, (a, b), body, (FOOT, top), col::WALL, seed);
            }
            let face = Face {
                o: line.at(0.0, 0.0, 0.0),
                u: line.dir,
                n: line.out,
                long: line.long,
            };
            self.merlons(face, top, col::WALL);
            // The batter, along the foot but for the gate and its towers.
            let spans = if k == wall::GATE_RUN {
                [
                    Some((0.0, line.t_at(wall::GATE_FLANKS.0))),
                    Some((line.t_at(wall::GATE_FLANKS.1), line.long)),
                ]
            } else {
                [Some((0.0, line.long)), None]
            };
            for (t0, t1) in spans.into_iter().flatten() {
                let half = (t1 - t0) * 0.5;
                let steps = wall::BATTER.map(|(proud, high)| (half, m(proud), m(high)));
                self.stepped(line, t0 + half, &steps, 0.6, seed + 800);
            }
        }
        for (k, x) in wall::BUTTRESSES {
            let line = Line::of(&wall::RUNS[k]);
            let steps = wall::BUTTRESS.map(|(half, proud, high)| (m(half), m(proud), m(high)));
            self.stepped(
                line,
                line.t_at(x),
                &steps,
                1.4,
                7000 + (x.unsigned_abs() % 997),
            );
        }
        for (i, w) in wall::TOWERS.iter().enumerate() {
            let line = Line::of(&wall::RUNS[w.run]);
            let (t, half, proud, top) = (line.t_at(w.x), m(w.half), m(w.proud), m(w.top));
            let back = proud - 17.0;
            let seed = 9000 + 200 * i as u32;
            if w.kind == Kind::RoundTower {
                self.round_tower(line.at(t, proud - half, 0.0), half, top, seed);
                continue;
            }
            self.block(
                line,
                (t - half, t + half),
                (back, proud),
                (FOOT, top),
                col::WALL,
                seed,
            );
            if w.kind == Kind::BrokenTower {
                for (j, (off, half, high)) in wall::STUMPS.into_iter().enumerate() {
                    let at = t + m(off);
                    let span = (at - m(half), at + m(half));
                    let out = (back + 2.0, proud - 1.0);
                    let seed = seed + 90 + j as u32;
                    self.block(line, span, out, (top, m(high)), col::WALL, seed);
                }
                continue;
            }
            let front = Face {
                o: line.at(t - half, proud, 0.0),
                u: line.dir,
                n: line.out,
                long: 2.0 * half,
            };
            self.merlons(front, top, col::WALL);
            for (at, n) in [(t - half, -line.dir), (t + half, line.dir)] {
                let side = Face {
                    o: line.at(at, proud - 8.0, 0.0),
                    u: line.out,
                    n,
                    long: 8.0,
                };
                self.merlons(side, top, col::WALL);
            }
        }
    }

    /// The older tower: round, in another stone, its battlements round it.
    fn round_tower(&mut self, mid: Vec3, r: f32, top: f32, seed: u32) {
        const SIDES: usize = 20;
        let at = |i: usize| {
            let a = i as f32 * std::f32::consts::TAU / SIDES as f32;
            mid + Vec3::new(a.cos(), 0.0, a.sin()) * r
        };
        for i in 0..SIDES {
            let (a, b) = (at(i), at(i + 1));
            let n = ((a + b) * 0.5 - mid).normalize();
            let long = a.distance(b);
            let f = Face {
                o: a,
                u: (b - a) / long,
                n,
                long,
            };
            self.courses(f, (FOOT, top), col::OLD, seed + i as u32);
            if i % 2 == 0 {
                self.merlons(f, top, col::OLD);
            }
        }
        let cap = self.colour(col::OLD[1], 1.0);
        let ring: Vec<Vec3> = (0..SIDES).map(|i| at(i) + Vec3::Y * top).collect();
        self.k.poly(&ring, Vec3::Y, cap);
    }

    /// **The gate**: a round arch in the recess, its stones proud of the face,
    /// and two shut doors of dark timber with iron bands.
    fn gate(&mut self, line: Line, (g0, g1): (f32, f32)) {
        const STONES: usize = 17;
        let r = (g1 - g0) * 0.5;
        let mid = g0 + r;
        let high = m(wall::GATE_HEIGHT);
        let spring = high - r;
        let deep = -m(wall::RECESS);
        let arc = |i: usize, of: usize, r: f32, out: f32| {
            let a = std::f32::consts::PI * i as f32 / of as f32;
            line.at(mid - r * a.cos(), out, spring + r * a.sin())
        };
        let stone = self.colour(col::WALL[0], 1.0);
        let shade = self.colour(col::WALL[1], 0.85);
        let pale = self.colour(col::WALL_TOP, 1.0);
        for i in 0..STONES {
            let (p, q) = (arc(i, STONES, r, 0.0), arc(i + 1, STONES, r, 0.0));
            // The stone over the curve, out to the square the wall left.
            let up = |v: Vec3| Vec3::new(v.x, high, v.z);
            self.k.poly(&[p, q, up(q), up(p)], line.out, stone);
            // The curve's own underside, back to the doors.
            let back = line.out * deep;
            let under = line.at(mid, 0.0, spring) - (p + q) * 0.5;
            self.k.poly(&[p, q, q + back, p + back], under, shade);
            // Its ring of stones, standing off the face.
            let ring = [
                arc(i, STONES, r, 0.25),
                arc(i + 1, STONES, r, 0.25),
                arc(i + 1, STONES, r + 1.5, 0.25),
                arc(i, STONES, r + 1.5, 0.25),
            ];
            self.k
                .poly(&ring, line.out, if i % 2 == 0 { pale } else { stone });
        }
        for (at, n) in [(g0, line.dir), (g1, -line.dir)] {
            let jamb = Face {
                o: line.at(at, deep, 0.0),
                u: line.out,
                n,
                long: -deep,
            };
            self.courses(jamb, (0.0, spring), col::WALL, 6100);
        }
        // The doors: upright planks to the arch, a dark seam between them.
        const PLANKS: usize = 14;
        let each = 2.0 * r / PLANKS as f32;
        let crown = |a: f32| spring + (r * r - (a - mid).powi(2)).max(0.0).sqrt();
        for i in 0..PLANKS {
            let (a, b) = (g0 + i as f32 * each, g0 + (i + 1) as f32 * each);
            let gap = if i + 1 == PLANKS / 2 { 0.2 } else { 0.05 };
            let rgb = self.colour(col::DOOR, 0.85 + 0.3 * hash01(i as u32, 3, 221));
            let pts = [
                line.at(a, deep, 0.0),
                line.at(b - gap, deep, 0.0),
                line.at(b - gap, deep, crown(b - gap)),
                line.at(a, deep, crown(a)),
            ];
            self.k.poly(&pts, line.out, rgb);
        }
        let dark = self.colour(col::MOUTH, 1.0);
        let behind = [
            line.at(g0, deep - 0.05, 0.0),
            line.at(g1, deep - 0.05, 0.0),
            line.at(g1, deep - 0.05, high),
            line.at(g0, deep - 0.05, high),
        ];
        self.k.poly(&behind, line.out, dark);
        // The paving runs in to the doors.
        let flags = self.colour(col::PAVING[1], 1.0);
        let floor = [
            line.at(g0, deep, 0.04),
            line.at(g1, deep, 0.04),
            line.at(g1, 0.0, 0.04),
            line.at(g0, 0.0, 0.04),
        ];
        self.k.poly(&floor, Vec3::Y, flags);
        let iron = self.colour(col::IRON, 0.8);
        for y in [1.2, 4.2, 7.2, 10.4] {
            let over: f32 = (y + 0.45 - spring).max(0.0);
            let half = (r * r - over * over).max(0.0).sqrt() - 0.1;
            let band = [
                line.at(mid - half, deep + 0.1, y),
                line.at(mid + half, deep + 0.1, y),
                line.at(mid + half, deep + 0.1, y + 0.45),
                line.at(mid - half, deep + 0.1, y + 0.45),
            ];
            self.k.poly(&band, line.out, iron);
        }
    }

    /// **Plain still roofs behind the wall**, high enough that the hill over
    /// the gate goes behind them: two ranks of gabled houses.
    fn roofs(&mut self) {
        // (x, z, half its front, half its depth, eaves, ridge, tone)
        const HOUSES: [(f32, f32, f32, f32, f32, f32, usize); 17] = [
            (-116.0, -64.0, 7.0, 6.0, 34.0, 47.0, 1),
            (-99.0, -66.0, 6.0, 6.0, 37.0, 51.0, 0),
            (-84.0, -65.0, 7.0, 6.0, 39.0, 54.0, 2),
            (-68.0, -67.0, 6.5, 6.0, 36.0, 50.0, 1),
            (-52.0, -66.0, 7.5, 6.0, 40.0, 55.0, 0),
            (-33.0, -68.0, 8.0, 6.0, 39.0, 52.0, 2),
            (-15.0, -71.0, 7.0, 6.0, 41.0, 55.0, 1),
            (3.0, -73.0, 8.0, 6.0, 38.0, 51.0, 0),
            (22.0, -73.0, 7.0, 6.0, 36.0, 48.0, 2),
            (-107.0, -86.0, 9.0, 7.0, 48.0, 67.0, 2),
            (-88.0, -90.0, 8.0, 7.0, 52.0, 73.0, 1),
            (-72.0, -84.0, 7.0, 7.0, 54.0, 75.0, 0),
            (-56.0, -92.0, 9.0, 7.0, 58.0, 80.0, 2),
            (-38.0, -86.0, 8.0, 7.0, 53.0, 73.0, 1),
            (-20.0, -92.0, 9.0, 7.0, 54.0, 72.0, 0),
            (0.0, -94.0, 9.0, 7.0, 50.0, 68.0, 2),
            (-124.0, -88.0, 8.0, 7.0, 44.0, 62.0, 0),
        ];
        for (i, (x, z, half, deep, eaves, ridge, tone)) in HOUSES.into_iter().enumerate() {
            // One in three turns its gable to the camp.
            let turned = i % 3 == 1;
            let (u, v) = if turned {
                (Vec3::Z, Vec3::X)
            } else {
                (Vec3::X, Vec3::Z)
            };
            let (long, wide) = if turned { (deep, half) } else { (half, deep) };
            let mid = Vec3::new(x, 0.0, z);
            let p = |a: f32, b: f32, y: f32| mid + u * a + v * b + Vec3::Y * y;
            let plaster = self.colour(col::PLASTER, 0.92 + 0.16 * hash01(i as u32, 5, 223));
            let roof = self.colour(col::ROOF[tone], 1.0);
            for s in [-1.0f32, 1.0] {
                // Walls, from well under what the city's wall hides.
                let a = [p(-long, s * wide, 20.0), p(long, s * wide, 20.0)];
                let b = [p(long, s * wide, eaves), p(-long, s * wide, eaves)];
                self.k.poly(&[a[0], a[1], b[0], b[1]], v * s, plaster);
                let end = [
                    p(s * long, -wide, 20.0),
                    p(s * long, wide, 20.0),
                    p(s * long, wide, eaves),
                    p(s * long, 0.0, ridge),
                    p(s * long, -wide, eaves),
                ];
                self.k.poly(&end, u * s, plaster);
                let slope = [
                    p(-long - 0.6, s * (wide + 0.6), eaves - 0.4),
                    p(long + 0.6, s * (wide + 0.6), eaves - 0.4),
                    p(long + 0.6, 0.0, ridge + 0.1),
                    p(-long - 0.6, 0.0, ridge + 0.1),
                ];
                let up = v * s * (ridge - eaves) + Vec3::Y * wide;
                self.k.poly(&slope, up, roof);
            }
        }
    }

    /// **The forecourt's paving**: flags in rows, each its own width.
    pub fn paving(&mut self, lo: Vec3, hi: Vec3) {
        let mut z = lo.z;
        let mut row = 0;
        while z < hi.z - 0.01 {
            let deep = (1.6 + 0.8 * hash01(row, 1, 225)).min(hi.z - z);
            let f = |a: f32, b: f32| Vec3::new(a, hi.y, b);
            let mut x = lo.x;
            let mut i = 0;
            while x < hi.x - 0.01 {
                let wide = (1.5 + 1.8 * hash01(row, i, 227)).min(hi.x - x);
                let tone = col::PAVING[(hash01(row, i, 229) * 3.0) as usize % 3];
                let rgb = self.colour(tone, 1.0);
                let joint = self.colour(tone, 0.7);
                let (a, b) = ((x + JOINT).min(x + wide), (z + JOINT).min(z + deep));
                self.k.poly(
                    &[f(x, z), f(x + wide, z), f(x + wide, b), f(x, b)],
                    Vec3::Y,
                    joint,
                );
                self.k.poly(
                    &[f(x, b), f(a, b), f(a, z + deep), f(x, z + deep)],
                    Vec3::Y,
                    joint,
                );
                let flag = [
                    f(a, b),
                    f(x + wide, b),
                    f(x + wide, z + deep),
                    f(a, z + deep),
                ];
                self.k.poly(&flag, Vec3::Y, rgb);
                x += wide;
                i += 1;
            }
            z += deep;
            row += 1;
        }
    }

    /// A low wall or a pier before the gate, in the wall's stone, capped.
    pub fn dressed(&mut self, lo: Vec3, hi: Vec3) {
        let line = Line {
            from: Vec3::new(lo.x, 0.0, hi.z),
            dir: Vec3::X,
            out: Vec3::Z,
            long: hi.x - lo.x,
        };
        let out = (lo.z - hi.z, 0.0);
        self.block(line, (0.0, line.long), out, (lo.y, hi.y), col::WALL, 40);
        let back = Face {
            o: Vec3::new(lo.x, 0.0, lo.z),
            u: Vec3::X,
            n: -Vec3::Z,
            long: line.long,
        };
        self.courses(back, (lo.y, hi.y), col::WALL, 41);
    }
}

/// **The whole wall and what is behind it**, about `mid`.
pub fn build(p: &look::Palette, mid: Vec3) -> Mesh {
    let mut k = Kit::new();
    let mut mason = Mason::new(&mut k, p);
    mason.wall();
    mason.roofs();
    k.shift(-mid);
    k.build()
}
