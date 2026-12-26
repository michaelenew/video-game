//! **Broken ground, as shapes** (`sim::heave`,
//! `docs/design/exploration/0046_ground_that_breaks.md`): the outlines of the
//! plates, the triangles that draw their tops and the earth down their sides,
//! and the height of every vertex on a frame.
//!
//! The simulation's plates are cells of a fixed jittered lattice joined into
//! bigger ones. A small cell's outline is the ground nearest its site, so it
//! is a square cut by the line halfway to each neighbour; a plate is the union
//! of its cells, and only an edge between two plates, or between a plate and
//! ground that never moves, gets a side.
//!
//! **Every height is the simulation's own** (`Moving::at`, at each vertex), so
//! what is drawn is what a foot stands on. What is here decides only where the
//! vertices are. Coordinates are the map's, in metres; heights are the lift
//! over the still ground.
//!
//! A [`Plan`] and its [`Sheet`]s are worked out once, when a line is first
//! seen. After that a frame only writes heights into buffers that already
//! exist.

use std::collections::{BTreeMap, HashMap, HashSet};

use sim::Fx;
use sim::heave::scenery::LOG_PIECES;
use sim::heave::{self, Dug, Heave, Moving};

/// How long a piece of an edge is at most, in metres, and how many rings a
/// cell's top has between its rim and its middle: coarse where a plate's top
/// is a plane, fine by a crossing, where it sags as it settles.
const COARSE: (f32, usize) = (1.25, 1);
const FINE: (f32, usize) = (0.6, 3);
/// How far along the line from its middle a plate's ground reaches: what of
/// a crossing's ease (where alone it sags) it may lie on.
const REACHES: f32 = 8.0;
/// How much of the line one mesh draws, in metres.
const STRETCH: f32 = 18.0;
/// How deep the dark topsoil goes down a side, and the earth under it.
const TOPSOIL: f32 = 0.35;
const EARTH: f32 = 1.5;
/// The rows of vertices down a side: each band has its own two, so its colour
/// does not run into the next.
pub const ROWS: usize = 6;

/// How far a side's normal leans up from level.
const LEAN: f32 = 0.45;

/// No plate: ground that never moves.
pub const STILL: u32 = u32::MAX;

fn metres(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v as f64 * 65536.0) as i32)
}

/// A small cell's outline, or a piece of one.
#[derive(Clone, Debug)]
pub struct Outline {
    /// Its corners in order, wound so a triangle of them faces up.
    pub ring: Vec<[f64; 2]>,
    /// The square across the edge from corner `i` to the next; none where the
    /// edge is a cut this asked for.
    pub across: Vec<Option<(i32, i32)>>,
}

impl Outline {
    /// Keep what has `a * x + b * z <= c`.
    fn cut(&mut self, a: f64, b: f64, c: f64, over: Option<(i32, i32)>) {
        let n = self.ring.len();
        if n == 0 {
            return;
        }
        let side = |p: [f64; 2]| a * p[0] + b * p[1] - c;
        if self.ring.iter().all(|&p| side(p) <= 0.0) {
            return;
        }
        let mut ring = Vec::with_capacity(n + 2);
        let mut across = Vec::with_capacity(n + 2);
        for i in 0..n {
            let (p, q) = (self.ring[i], self.ring[(i + 1) % n]);
            let (dp, dq) = (side(p), side(q));
            let meet = || {
                let k = dp / (dp - dq);
                [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k]
            };
            if dp <= 0.0 {
                ring.push(p);
                across.push(self.across[i]);
                if dq > 0.0 {
                    ring.push(meet());
                    across.push(over);
                }
            } else if dq <= 0.0 {
                ring.push(meet());
                across.push(self.across[i]);
            }
        }
        // Corners on top of each other make no edge.
        let mut i = 0;
        while ring.len() > 2 && i < ring.len() {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            if (p[0] - q[0]).abs() + (p[1] - q[1]).abs() < 1e-4 {
                ring.remove(i);
                across.remove(i);
            } else {
                i += 1;
            }
        }
        if ring.len() < 3 {
            ring.clear();
            across.clear();
        }
        self.ring = ring;
        self.across = across;
    }

    /// The part inside the rectangle `lo`..`hi`.
    pub fn within(mut self, lo: [f64; 2], hi: [f64; 2]) -> Outline {
        self.cut(-1.0, 0.0, -lo[0], None);
        self.cut(1.0, 0.0, hi[0], None);
        self.cut(0.0, -1.0, -lo[1], None);
        self.cut(0.0, 1.0, hi[1], None);
        self
    }

    fn middle(&self) -> [f64; 2] {
        let n = self.ring.len().max(1) as f64;
        let s = self
            .ring
            .iter()
            .fold([0.0; 2], |a, p| [a[0] + p[0], a[1] + p[1]]);
        [s[0] / n, s[1] / n]
    }
}

fn site(square: (i32, i32)) -> [f64; 2] {
    let (x, z) = heave::small_site(square.0, square.1);
    [metres(x), metres(z)]
}

/// The square a map point is in.
fn square_of(x: f64, z: f64) -> (i32, i32) {
    let s = metres(heave::small_side());
    ((x / s).floor() as i32, (z / s).floor() as i32)
}

/// **The ground nearest the site of one square.**
pub fn outline(square: (i32, i32)) -> Outline {
    let s = metres(heave::small_side());
    let c = site(square);
    let r = 2.0 * s;
    let mut o = Outline {
        // Clockwise in (x, z), which is anticlockwise seen from above.
        ring: vec![
            [c[0] - r, c[1] - r],
            [c[0] - r, c[1] + r],
            [c[0] + r, c[1] + r],
            [c[0] + r, c[1] - r],
        ],
        across: vec![None; 4],
    };
    for dz in -2..=2 {
        for dx in -2..=2 {
            if (dx, dz) == (0, 0) {
                continue;
            }
            let other = (square.0 + dx, square.1 + dz);
            let n = site(other);
            let (a, b) = (n[0] - c[0], n[1] - c[1]);
            let half = a * (n[0] + c[0]) / 2.0 + b * (n[1] + c[1]) / 2.0;
            o.cut(a, b, half, Some(other));
        }
    }
    o
}

/// One plate the line will move: a square of it, to ask the simulation by,
/// and how far along the line its middle is.
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    pub id: u32,
    pub square: (i32, i32),
    pub along: f32,
}

/// **What a line will move**, worked out once.
pub struct Plan {
    pub line: u8,
    pub plates: Vec<Plate>,
    /// The plate of each small cell that moves, by square.
    cells: HashMap<(i32, i32), u32>,
    /// Which plates a crossing bends.
    fine: Vec<bool>,
    /// The cells each mesh draws, west to east along the line.
    pub stretches: Vec<Vec<(i32, i32)>>,
}

impl Plan {
    pub fn new(line: u8) -> Plan {
        let ((lx, lz), (hx, hz)) = heave::extent(line);
        let (lo, hi) = (
            square_of(metres(lx), metres(lz)),
            square_of(metres(hx), metres(hz)),
        );
        let mut plates: Vec<Plate> = Vec::new();
        let mut of_id: HashMap<u32, u32> = HashMap::new();
        let mut cells = HashMap::new();
        let mut stretches: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
        for iz in lo.1..=hi.1 {
            for ix in lo.0..=hi.0 {
                let Some(cell) = heave::cell(line, ix, iz) else {
                    continue;
                };
                let along = metres(cell.along) as f32;
                let k = *of_id.entry(cell.plate).or_insert_with(|| {
                    plates.push(Plate {
                        id: cell.plate,
                        square: (ix, iz),
                        along,
                    });
                    plates.len() as u32 - 1
                });
                cells.insert((ix, iz), k);
                stretches
                    .entry((along / STRETCH).floor() as i32)
                    .or_default()
                    .push((ix, iz));
            }
        }
        let ease = metres(sim::tuning::heave_cross_ease()) as f32;
        let fine = plates
            .iter()
            .map(|p| {
                heave::crossings(line).iter().any(|c| {
                    let past = (p.along - c.at as f32 / 100.0).abs() - c.half as f32 / 100.0;
                    past > -REACHES && past < ease + REACHES
                })
            })
            .collect();
        Plan {
            line,
            plates,
            fine,
            cells,
            stretches: stretches.into_values().collect(),
        }
    }

    /// The plate of the cell in `square`, or [`STILL`].
    pub fn plate_at(&self, square: (i32, i32)) -> u32 {
        self.cells.get(&square).copied().unwrap_or(STILL)
    }

    /// The squares of side `tile` metres that any moving cell reaches into,
    /// by (column, row): those whose still ground has to be drawn cut.
    pub fn tiles(&self, tile: f64) -> HashSet<(i32, i32)> {
        let mut out = HashSet::new();
        for &square in self.cells.keys() {
            let o = outline(square);
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for p in &o.ring {
                for k in 0..2 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            for row in (lo[1] / tile).floor() as i32..=(hi[1] / tile).floor() as i32 {
                for col in (lo[0] / tile).floor() as i32..=(hi[0] / tile).floor() as i32 {
                    let at = [col as f64 * tile, row as f64 * tile];
                    let cut = o.clone().within(at, [at[0] + tile, at[1] + tile]);
                    if !cut.ring.is_empty() {
                        out.insert((col, row));
                    }
                }
            }
        }
        out
    }

    /// **The ground of one tile that never moves**: every cell of it that the
    /// line leaves alone, cut to the tile. Flat points (x, z) and triangles.
    /// With the sheets' tops it covers the tile exactly.
    pub fn still_ground(&self, tile: (i32, i32), side: f64) -> (Vec<[f32; 2]>, Vec<u32>) {
        let lo = [tile.0 as f64 * side, tile.1 as f64 * side];
        let hi = [lo[0] + side, lo[1] + side];
        let (a, b) = (square_of(lo[0], lo[1]), square_of(hi[0], hi[1]));
        let mut at = Vec::new();
        let mut indices = Vec::new();
        for iz in a.1 - 2..=b.1 + 2 {
            for ix in a.0 - 2..=b.0 + 2 {
                if self.plate_at((ix, iz)) != STILL {
                    continue;
                }
                let o = outline((ix, iz)).within(lo, hi);
                if !o.ring.is_empty() {
                    top(&o, COARSE, &mut at, &mut indices);
                }
            }
        }
        (at, indices)
    }
}

/// The points round an outline's edge, its corners and the cuts of each edge.
fn rim(o: &Outline, piece: f32) -> impl Iterator<Item = [f32; 2]> + '_ {
    let n = o.ring.len();
    (0..n).flat_map(move |i| {
        let (p, q) = (o.ring[i], o.ring[(i + 1) % n]);
        let pieces = pieces(p, q, piece);
        (0..pieces).map(move |k| between(p, q, k, pieces))
    })
}

fn pieces(p: [f64; 2], q: [f64; 2], piece: f32) -> usize {
    let long = (q[0] - p[0]).hypot(q[1] - p[1]) as f32;
    ((long / piece - 1e-3).ceil() as usize).max(1)
}

fn between(p: [f64; 2], q: [f64; 2], k: usize, of: usize) -> [f32; 2] {
    let t = k as f64 / of as f64;
    [
        (p[0] + (q[0] - p[0]) * t) as f32,
        (p[1] + (q[1] - p[1]) * t) as f32,
    ]
}

/// A cell's top: its rim, rings in from it, and its middle.
fn top(o: &Outline, fineness: (f32, usize), at: &mut Vec<[f32; 2]>, indices: &mut Vec<u32>) {
    let (piece, rings) = fineness;
    let m = o.middle();
    let m = [m[0] as f32, m[1] as f32];
    let first = at.len() as u32;
    at.extend(rim(o, piece));
    let n = at.len() as u32 - first;
    for ring in 1..=rings {
        let t = ring as f32 / (rings + 1) as f32;
        for i in 0..n {
            let p = at[(first + i) as usize];
            at.push([p[0] + (m[0] - p[0]) * t, p[1] + (m[1] - p[1]) * t]);
        }
    }
    at.push(m);
    let c = first + (rings as u32 + 1) * n;
    for i in 0..n {
        let j = (i + 1) % n;
        for ring in 0..rings as u32 {
            let (p, q) = (first + ring * n + i, first + ring * n + j);
            let (r, s) = (p + n, q + n);
            indices.extend_from_slice(&[p, q, r, r, q, s]);
        }
        let last = first + rings as u32 * n;
        indices.extend_from_slice(&[last + i, last + j, c]);
    }
}

/// What a vertex of a sheet is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// On the top of plate `own`.
    Top { own: u32 },
    /// Down the side of plate `own`, where `over` is across the edge
    /// ([`STILL`] for ground that never moves); `row` counts down from the lip.
    Side { own: u32, over: u32, row: u8 },
}

/// **One stretch of line as one mesh**: its vertices, fixed in number and in
/// (x, z), and the heights and normals a frame writes into them.
pub struct Sheet {
    pub flat: Vec<[f32; 2]>,
    pub parts: Vec<Part>,
    pub indices: Vec<u32>,
    /// Every plate whose movement changes this mesh, its neighbours' with it.
    pub plates: Vec<u32>,
}

impl Sheet {
    pub fn new(plan: &Plan, cells: &[(i32, i32)]) -> Sheet {
        let mut flat = Vec::new();
        let mut parts = Vec::new();
        let mut indices = Vec::new();
        let mut plates = Vec::new();
        for &square in cells {
            let own = plan.plate_at(square);
            plates.push(own);
            let o = outline(square);
            let fineness = if plan.fine[own as usize] {
                FINE
            } else {
                COARSE
            };
            top(&o, fineness, &mut flat, &mut indices);
            parts.resize(flat.len(), Part::Top { own });
            let n = o.ring.len();
            for i in 0..n {
                let Some(across) = o.across[i] else { continue };
                let over = plan.plate_at(across);
                if over == own {
                    continue;
                }
                if over != STILL {
                    plates.push(over);
                }
                let (p, q) = (o.ring[i], o.ring[(i + 1) % n]);
                let pieces = pieces(p, q, fineness.0);
                let first = flat.len() as u32;
                for k in 0..=pieces {
                    let point = between(p, q, k, pieces);
                    for row in 0..ROWS as u8 {
                        flat.push(point);
                        parts.push(Part::Side { own, over, row });
                    }
                }
                let rows = ROWS as u32;
                for k in 0..pieces as u32 {
                    for band in 0..rows / 2 {
                        let a = first + k * rows + band * 2;
                        let (b, c, d) = (a + 1, a + rows, a + rows + 1);
                        // Facing out of the plate.
                        indices.extend_from_slice(&[a, b, c, c, b, d]);
                    }
                }
            }
        }
        plates.sort_unstable();
        plates.dedup();
        Sheet {
            flat,
            parts,
            indices,
            plates,
        }
    }

    /// **The heights of a frame**, as lift over the still ground, `ground`
    /// under each vertex: positions relative to `corner`, and normals.
    pub fn raise(
        &self,
        lifts: &Lifts,
        corner: [f32; 3],
        ground: &[f32],
        dug: &mut Vec<Dug>,
        positions: &mut [[f32; 3]],
        normals: &mut [[f32; 3]],
    ) {
        let mut edge = (0.0f32, 0.0f32);
        // Written before, and nothing jumped since: only what is being dug
        // has changed.
        let known = dug.len() == self.flat.len() && !lifts.fresh;
        dug.resize(self.flat.len(), Dug::NONE);
        for (i, (&[x, z], &part)) in self.flat.iter().zip(&self.parts).enumerate() {
            let changing = lifts.digging([x, z], [x, z]);
            if changing || !known {
                dug[i] = lifts.hole(1, x, z);
            }
            let was = if changing {
                lifts.hole(0, x, z)
            } else {
                dug[i]
            };
            let hole = [was, dug[i]];
            let lift = match part {
                Part::Top { own } => lifts.at(own, x, z, hole),
                Part::Side { own, over, row } => {
                    if row == 0 {
                        let mine = lifts.at(own, x, z, hole);
                        edge = if over == STILL {
                            (mine.max(0.0), mine.min(0.0))
                        } else {
                            (mine, mine.min(lifts.at(over, x, z, hole)))
                        };
                    }
                    let (hi, lo) = edge;
                    let down = match row {
                        0 => 0.0,
                        1 | 2 => TOPSOIL,
                        3 | 4 => EARTH,
                        _ => f32::MAX,
                    };
                    (hi - down).max(lo)
                }
            };
            positions[i] = [x - corner[0], ground[i] + lift - corner[1], z - corner[2]];
            normals[i] = [0.0; 3];
        }
        for t in self.indices.chunks_exact(3) {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let (p, q, r) = (positions[a], positions[b], positions[c]);
            // A side's face stands on its edge whatever its height, so its
            // normal is the edge's; a top's is its own.
            let n = match self.parts[a] {
                Part::Top { .. } => {
                    let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                    let v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
                    [
                        u[1] * v[2] - u[2] * v[1],
                        u[2] * v[0] - u[0] * v[2],
                        u[0] * v[1] - u[1] * v[0],
                    ]
                }
                Part::Side { .. } => {
                    // The edge, from the two corners of the triangle that
                    // differ in (x, z).
                    let (d, e) = if (p[0], p[2]) == (q[0], q[2]) {
                        (p, r)
                    } else {
                        (q, r)
                    };
                    // Leant up, or a face turned from the sun is all the
                    // sky's blue and reads black.
                    let (x, z) = (-(e[2] - d[2]), e[0] - d[0]);
                    [x, LEAN * x.hypot(z), z]
                }
            };
            for i in [a, b, c] {
                for k in 0..3 {
                    normals[i][k] += n[k];
                }
            }
        }
        for n in normals.iter_mut() {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            *n = if l > 1e-9 {
                [n[0] / l, n[1] / l, n[2] / l]
            } else {
                [0.0, 1.0, 0.0]
            };
        }
    }
}

/// How one plate stands on a frame.
#[derive(Clone, Copy)]
enum Top {
    /// A plane, as every plate away from a crossing is: its height at its
    /// square's site and its rise a metre east and south.
    Flat { at: [f32; 3], x: f32, z: f32 },
    /// Sagging by a crossing: asked point by point.
    Sags(Moving),
}

impl Top {
    fn of(m: Moving, sags: bool, site: (Fx, Fx)) -> Top {
        if sags {
            return Top::Sags(m);
        }
        /// Far enough apart that the fixed point's last bit is nothing.
        const APART: i32 = 2;
        let (x, z) = site;
        let step = Fx::from_int(APART);
        let h = |x: Fx, z: Fx| m.at(x, z).raw() as f32 / 65536.0;
        let here = h(x, z);
        Top::Flat {
            at: [metres(x) as f32, here, metres(z) as f32],
            x: (h(x.add(step), z) - here) / APART as f32,
            z: (h(x, z.add(step)) - here) / APART as f32,
        }
    }

    fn at(&self, px: f32, pz: f32) -> f32 {
        match *self {
            Top::Flat {
                at: [sx, h, sz],
                x,
                z,
            } => h + (px - sx) * x + (pz - sz) * z,
            Top::Sags(m) => m.at(fx(px), fx(pz)).raw() as f32 / 65536.0,
        }
    }
}

/// **Where every plate is between two simulated frames.**
#[derive(Default)]
pub struct Lifts {
    then: Vec<Option<Top>>,
    now: Vec<Option<Top>>,
    settled: Vec<bool>,
    /// The two records and their frames, for the holes in them.
    of: Option<[(Heave, u32); 2]>,
    /// Where a hole's ground is not as it was a frame ago: what opens and
    /// what is dug, each a middle and how far round it.
    digs: [Option<[f32; 3]>; 2],
    /// The record last drawn, and whether this one is not what came of it: a
    /// new line, a round begun again, a scene gone back to.
    drawn: Option<Heave>,
    fresh: bool,
    /// How far from `then` to `now` the picture is.
    pub alpha: f32,
}

impl Lifts {
    /// Ask the simulation about every plate at the last two frames: the
    /// record and the frame number of each.
    pub fn ask(&mut self, plan: &Plan, then: (Heave, u32), now: (Heave, u32), alpha: f32) {
        self.alpha = alpha;
        self.of = (now.0.holes() > 0 && now.0.line == plan.line).then_some([then, now]);
        let round = |(x, z, reach)| [metres(x) as f32, metres(z) as f32, metres(reach) as f32];
        self.fresh = !self.drawn.is_some_and(|last| now.0.comes_of(&last));
        self.digs = match self.of {
            None => [None; 2],
            Some([(then, at), (now, to)]) => {
                let going = then.opening(at) || now.opening(to) || then.holes() != now.holes();
                // Since the last picture, if that was longer ago than a frame.
                let since = self
                    .drawn
                    .filter(|last| then.comes_of(last))
                    .unwrap_or(then);
                [
                    now.last_hole().filter(|_| going).map(round),
                    now.dug_since(&since).map(round),
                ]
            }
        };
        self.drawn = Some(now.0);
        self.then.clear();
        self.now.clear();
        self.settled.clear();
        for (k, p) in plan.plates.iter().enumerate() {
            let site = heave::small_site(p.square.0, p.square.1);
            let under = |(heave, frame): (Heave, u32)| {
                (heave.line == plan.line)
                    .then(|| heave.under(frame, site.0, site.1))
                    .flatten()
            };
            let (a, b) = (under(then), under(now));
            self.settled
                .push(a.is_some_and(|a| a.settled()) && b.is_some_and(|b| b.settled()));
            self.then.push(a.map(|m| Top::of(m, plan.fine[k], site)));
            self.now.push(b.map(|m| Top::of(m, plan.fine[k], site)));
        }
    }

    /// Has plate `k` begun to move?
    pub fn begun(&self, k: u32) -> bool {
        self.now[k as usize].is_some()
    }

    /// Is plate `k` anywhere else than it was, or about to be?
    pub fn moving(&self, k: u32) -> bool {
        let k = k as usize;
        (self.then[k].is_some() || self.now[k].is_some()) && !self.settled[k]
    }

    /// Is the ground in this box of the map to be worked out again: a hole
    /// opening (`Heave::open`) or a slot being dug in it, or all of it new?
    /// Every plate in it is moving then, one that has not begun as well.
    pub fn opening(&self, lo: [f32; 2], hi: [f32; 2]) -> bool {
        self.fresh || self.digging(lo, hi)
    }

    fn digging(&self, lo: [f32; 2], hi: [f32; 2]) -> bool {
        self.digs.iter().flatten().any(|&[x, z, reach]| {
            x + reach > lo[0] && x - reach < hi[0] && z + reach > lo[1] && z - reach < hi[1]
        })
    }

    /// What a hole does to a map point: a frame ago, or now.
    fn hole(&self, which: usize, x: f32, z: f32) -> Dug {
        self.of
            .and_then(|of| {
                let (heave, frame) = of[which];
                heave.hole_at(frame, fx(x), fx(z))
            })
            .unwrap_or(Dug::NONE)
    }

    /// How high plate `k` stands over the ground at a map point, with what a
    /// hole did there a frame ago and does now.
    fn at(&self, k: u32, x: f32, z: f32, [was, is]: [Dug; 2]) -> f32 {
        let k = k as usize;
        let at = |t: &Option<Top>, h: Dug| {
            t.map_or(0.0, |t| t.at(x, z)) * metres(h.keeps) as f32 + metres(h.by) as f32
        };
        let now = at(&self.now[k], is);
        if self.settled[k] && was == is {
            return now;
        }
        let then = at(&self.then[k], was);
        then + (now - then) * self.alpha
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::state::World;
    use sim::{Class, Input, V3};

    fn idle(w: &mut World) {
        w.advance([Input::new(0); 2]);
    }

    fn area(ring: &[[f64; 2]]) -> f64 {
        let n = ring.len();
        (0..n)
            .map(|i| {
                let (p, q) = (ring[i], ring[(i + 1) % n]);
                p[0] * q[1] - q[0] * p[1]
            })
            .sum::<f64>()
            .abs()
            / 2.0
    }

    #[test]
    fn the_cells_and_the_still_ground_cover_a_tile_exactly() {
        let w = World::heave_range([Class::Champion; 2]);
        let plan = Plan::new(w.heave.line);
        let tiles = plan.tiles(16.0);
        assert!(tiles.len() > 20, "{}", tiles.len());
        for &t in tiles.iter().take(12) {
            let lo = [t.0 as f64 * 16.0, t.1 as f64 * 16.0];
            let hi = [lo[0] + 16.0, lo[1] + 16.0];
            let a = square_of(lo[0], lo[1]);
            let mut sum = 0.0;
            for iz in a.1 - 3..a.1 + 11 {
                for ix in a.0 - 3..a.0 + 11 {
                    let o = outline((ix, iz)).within(lo, hi);
                    sum += area(&o.ring);
                }
            }
            assert!((sum - 256.0).abs() < 0.01, "tile {t:?} covered {sum}");
        }
    }

    #[test]
    fn what_is_drawn_is_what_is_stood_on() {
        let mut w = World::heave_range([Class::Champion; 2]);
        let plan = Plan::new(w.heave.line);
        let sheets: Vec<Sheet> = plan
            .stretches
            .iter()
            .map(|c| Sheet::new(&plan, c))
            .collect();
        let most = sheets.iter().map(|s| s.flat.len()).max().unwrap();
        println!(
            "{} plates, {} stretches, at most {most} vertices",
            plan.plates.len(),
            sheets.len()
        );
        let mut lifts = Lifts::default();
        let (mut asked, mut off, mut worst, mut high) = (0, 0, 0.0f64, 0.0f64);
        // Mid-rise, the crown opening, and long settled.
        for at in [500, 900, 1400, 2000, 2900] {
            while w.frame < at {
                idle(&mut w);
            }
            lifts.ask(&plan, (w.heave, w.frame), (w.heave, w.frame), 1.0);
            let terrain = w.terrain();
            let origin = w.map_origin();
            for s in &sheets {
                let ground = vec![0.0; s.flat.len()];
                let mut positions = vec![[0.0; 3]; s.flat.len()];
                let mut normals = positions.clone();
                let mut dug = Vec::new();
                s.raise(
                    &lifts,
                    [0.0; 3],
                    &ground,
                    &mut dug,
                    &mut positions,
                    &mut normals,
                );
                for t in s.indices.chunks_exact(3).step_by(3) {
                    let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
                    if !matches!(s.parts[a], Part::Top { .. }) {
                        continue;
                    }
                    let (p, q, r) = (positions[a], positions[b], positions[c]);
                    let mean = |k: usize| (p[k] + q[k] + r[k]) as f64 / 3.0;
                    // A sliver at a cell's edge is asked of the next cell.
                    let area =
                        ((q[0] - p[0]) * (r[2] - p[2]) - (q[2] - p[2]) * (r[0] - p[0])).abs();
                    if area < 0.02 {
                        continue;
                    }
                    let local = V3::new(
                        fx(mean(0) as f32).sub(origin.x),
                        Fx::from_int(50),
                        fx(mean(2) as f32).sub(origin.z),
                    );
                    let still = {
                        let mut still = w.clone();
                        still.heave = Heave::NONE;
                        metres(still.terrain().relief_at(local))
                    };
                    let stood = metres(terrain.relief_at(local)) - still;
                    let d = (stood - mean(1)).abs();
                    asked += 1;
                    high = high.max(stood);
                    worst = worst.max(d);
                    off += (d > 0.01) as usize;
                }
            }
        }
        println!("{asked} points, {off} over a centimetre, worst {worst:.3} m, highest {high:.2}");
        assert!(asked > 20_000);
        assert!(high > 3.0);
        assert!(off * 1000 <= asked, "{off} of {asked} off, worst {worst}");
    }

    /// **A hole and the slot dragged out of it too**, at every vertex, drawn
    /// as the game does: a stretch written again only where it is told it has
    /// to be, a picture of every frame or of one in seven; and gone back in
    /// time, all of it.
    #[test]
    fn a_slot_is_drawn_where_it_is() {
        let mut w = World::quarry_ride_on_the_line([Class::Champion; 2]);
        let plan = Plan::new(w.heave.line);
        let sheets: Vec<Sheet> = plan
            .stretches
            .iter()
            .map(|c| Sheet::new(&plan, c))
            .collect();
        let span = |s: &Sheet| {
            let mut b = ([f32::MAX; 2], [f32::MIN; 2]);
            for p in &s.flat {
                for k in 0..2 {
                    b.0[k] = b.0[k].min(p[k]);
                    b.1[k] = b.1[k].max(p[k]);
                }
            }
            b
        };
        let spans: Vec<_> = sheets.iter().map(span).collect();
        let mut at: Vec<_> = sheets
            .iter()
            .map(|s| vec![[0.0f32; 3]; s.flat.len()])
            .collect();
        let mut dug: Vec<Vec<Dug>> = vec![Vec::new(); sheets.len()];
        let mut lifts = Lifts::default();
        let (mut checked, mut spared) = (0, 0);
        let early = w.clone();
        for picture in 0..90 {
            if picture == 70 {
                w = early.clone();
            }
            let every = if picture < 40 { 1 } else { 7 };
            let mut then = w.clone();
            for _ in 0..every {
                then = w.clone();
                idle(&mut w);
            }
            lifts.ask(&plan, (then.heave, then.frame), (w.heave, w.frame), 1.0);
            for (k, s) in sheets.iter().enumerate() {
                let moves = s.plates.iter().any(|&p| lifts.moving(p));
                if !moves && !lifts.opening(spans[k].0, spans[k].1) && picture > 0 {
                    spared += 1;
                    continue;
                }
                let ground = vec![0.0; s.flat.len()];
                let mut normals = at[k].clone();
                s.raise(
                    &lifts,
                    [0.0; 3],
                    &ground,
                    &mut dug[k],
                    &mut at[k],
                    &mut normals,
                );
            }
            if picture % 10 != 9 {
                continue;
            }
            let (terrain, origin) = (w.terrain(), w.map_origin());
            for (p, part) in sheets
                .iter()
                .zip(&at)
                .flat_map(|(s, at)| at.iter().zip(&s.parts))
            {
                let Part::Top { own } = *part else { continue };
                let (x, z) = (fx(p[0]), fx(p[2]));
                if w.heave.hole_at(w.frame, x, z).is_none()
                    || plan.plate_at(heave::small_square(x, z)) != own
                {
                    continue;
                }
                let local = V3::new(x.sub(origin.x), Fx::from_int(50), z.sub(origin.z));
                let stood = metres(terrain.relief_at(local)) - metres(terrain.still_at(local));
                assert!(
                    (stood - p[1] as f64).abs() < 0.03,
                    "picture {picture}: {stood} drawn {} at {p:?}",
                    p[1]
                );
                checked += 1;
            }
        }
        println!("{checked} corners, {spared} stretches spared");
        assert!(checked > 5_000 && spared > 200);
    }

    #[test]
    fn a_hole_is_drawn_where_it_is() {
        let mut w = World::quarry_on_the_line([Class::Champion; 2]);
        while w.heave.holes() == 0 {
            idle(&mut w);
        }
        let plan = Plan::new(w.heave.line);
        let mut lifts = Lifts::default();
        let (mut deepest, mut bare) = (0.0f32, 0);
        for _ in 0..4 {
            lifts.ask(&plan, (w.heave, w.frame), (w.heave, w.frame), 1.0);
            let (terrain, origin) = (w.terrain(), w.map_origin());
            for s in plan.stretches.iter().map(|c| Sheet::new(&plan, c)) {
                let mut at = vec![[0.0; 3]; s.flat.len()];
                let mut normals = at.clone();
                let mut dug = Vec::new();
                s.raise(
                    &lifts,
                    [0.0; 3],
                    &vec![0.0; at.len()],
                    &mut dug,
                    &mut at,
                    &mut normals,
                );
                for ((p, part), dug) in at.iter().zip(&s.parts).zip(&dug) {
                    let Part::Top { own } = *part else { continue };
                    let local = V3::new(
                        fx(p[0]).sub(origin.x),
                        Fx::from_int(50),
                        fx(p[2]).sub(origin.z),
                    );
                    // On a crack the ground may be the next plate's.
                    let (x, z) = (fx(p[0]), fx(p[2]));
                    if plan.plate_at(heave::small_square(x, z)) != own {
                        continue;
                    }
                    let stood = metres(terrain.relief_at(local)) - metres(terrain.still_at(local));
                    assert!((stood - p[1] as f64).abs() < 0.03, "{stood} drawn {}", p[1]);
                    deepest = deepest.min(p[1]);
                    bare += (metres(dug.keeps) < 0.1) as u32;
                }
            }
            for _ in 0..12 {
                idle(&mut w);
            }
        }
        println!("drawn {deepest} deep, {bare} vertices bare");
        assert!(deepest < -3.0 && bare > 20);
    }

    /// What a frame of drawing costs: `-- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn cost_of_a_slot() {
        let mut w = World::quarry_ride_on_the_line([Class::Champion; 2]);
        let plan = Plan::new(w.heave.line);
        let sheets: Vec<Sheet> = plan
            .stretches
            .iter()
            .map(|c| Sheet::new(&plan, c))
            .collect();
        for _ in 0..300 {
            idle(&mut w);
        }
        let then = (w.heave, w.frame);
        idle(&mut w);
        let mut lifts = Lifts::default();
        lifts.ask(&plan, then, (w.heave, w.frame), 0.5);
        // Once more: the first is all of it, as a first picture is.
        lifts.ask(&plan, then, (w.heave, w.frame), 0.5);
        for s in &sheets {
            let ground = vec![0.0; s.flat.len()];
            let mut positions = vec![[0.0; 3]; s.flat.len()];
            let mut normals = positions.clone();
            let start = std::time::Instant::now();
            let mut dug = Vec::new();
            s.raise(
                &lifts,
                [0.0; 3],
                &ground,
                &mut dug,
                &mut positions,
                &mut normals,
            );
            for _ in 0..100 {
                s.raise(
                    &lifts,
                    [0.0; 3],
                    &ground,
                    &mut dug,
                    &mut positions,
                    &mut normals,
                );
            }
            println!("{} vertices: {:?}", s.flat.len(), start.elapsed() / 100);
        }
    }

    #[test]
    #[ignore]
    fn cost() {
        let mut w = World::heave_range([Class::Champion; 2]);
        let plan = Plan::new(w.heave.line);
        let sheets: Vec<Sheet> = plan
            .stretches
            .iter()
            .map(|c| Sheet::new(&plan, c))
            .collect();
        while w.frame < 900 {
            idle(&mut w);
        }
        let mut lifts = Lifts::default();
        let start = std::time::Instant::now();
        for _ in 0..200 {
            lifts.ask(&plan, (w.heave, w.frame - 1), (w.heave, w.frame), 0.5);
        }
        println!(
            "asking {} plates: {:?}",
            plan.plates.len(),
            start.elapsed() / 200
        );
        for s in &sheets {
            let ground = vec![0.0; s.flat.len()];
            let mut positions = vec![[0.0; 3]; s.flat.len()];
            let mut normals = positions.clone();
            let moving = s.plates.iter().filter(|&&k| lifts.moving(k)).count();
            let start = std::time::Instant::now();
            let mut dug = Vec::new();
            for _ in 0..200 {
                s.raise(
                    &lifts,
                    [0.0; 3],
                    &ground,
                    &mut dug,
                    &mut positions,
                    &mut normals,
                );
            }
            println!(
                "{} vertices, {} triangles, {moving} plates moving: {:?}",
                s.flat.len(),
                s.indices.len() / 3,
                start.elapsed() / 200
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Thrown earth and trees (`sim::heave::scenery`)
// ---------------------------------------------------------------------------

/// How long a clod too small to stand on takes to crumble away once down.
pub const CRUMBLES: f32 = 60.0;
/// Crumbs thrown with each clod, only drawn.
pub const CRUMBS: usize = 9;

fn mixed(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| mixed(a[k], b[k], t))
}

fn point(v: sim::V3) -> [f32; 3] {
    [v.x, v.y, v.z].map(|v| metres(v) as f32)
}

/// **A clod as drawn**: its middle (map x, height over the still ground, map
/// z), how big, and how far it has still to turn before it lies.
#[derive(Clone, Copy, Debug)]
pub struct ClodPose {
    pub at: [f32; 3],
    pub size: f32,
    /// Radians left to turn, about the flat axis `about`.
    pub turn: f32,
    pub about: [f32; 3],
    /// Frames since it left, and those it flies.
    pub age: f32,
    pub flight: f32,
    pub seed: u32,
}

/// Clod `k` between two simulated frames; none while it has not left, or once
/// a small one has crumbled.
pub fn clod(was: (Heave, u32), now: (Heave, u32), k: usize, alpha: f32) -> Option<ClodPose> {
    let b = now.0.clod(k, now.1)?;
    let a = was.0.clod(k, was.1).unwrap_or(b);
    let flight = b.flight as f32;
    let age = mixed(a.age.min(100_000) as f32, b.age.min(100_000) as f32, alpha);
    let mut size = metres(b.size) as f32;
    if !b.solid {
        let left = 1.0 - (age - flight).max(0.0) / CRUMBLES;
        if left <= 0.0 {
            return None;
        }
        size *= left;
    }
    let v = point(b.vel);
    let long = v[0].hypot(v[2]).max(0.001);
    let spin = 3.0 + (b.seed & 0xff) as f32 / 40.0;
    Some(ClodPose {
        at: mix3(point(a.at), point(b.at), alpha),
        size,
        turn: (flight - age).max(0.0) / sim::TICK_HZ as f32 * spin,
        about: [v[2] / long, 0.0, -v[0] / long],
        age,
        flight,
        seed: b.seed,
    })
}

/// **Crumb `j` of a clod**: a little earth that flies beside it, comes down
/// with it and is gone a second after. Its middle and size, `ground` being
/// the lift under the clod now.
pub fn crumb(p: &ClodPose, j: usize, ground: f32) -> Option<([f32; 3], f32)> {
    let bits = p
        .seed
        .rotate_left(j as u32 * 7 + 3)
        .wrapping_mul(0x2545_F491);
    let share = |at: u32| ((bits >> at) & 0xff) as f32 / 255.0;
    let left = 1.0 - (p.age - p.flight).max(0.0) / CRUMBLES;
    if left <= 0.0 {
        return None;
    }
    let secs = p.age.min(p.flight) / sim::TICK_HZ as f32;
    let t = p.age.min(p.flight) / p.flight.max(1.0);
    // Away from the clod as it goes, and up over it on the way.
    let out = [share(0) - 0.5, share(8) - 0.5];
    let size = (0.18 + 0.45 * share(16) * share(16)) * left;
    // Some go well over the clod, so the whole reads as one burst.
    let height = p.at[1] + (share(24) - 0.25) * 20.0 * t * (1.0 - t);
    let y = mixed(height, ground + size * 0.3, t * t * t);
    Some((
        [
            p.at[0] + out[0] * (1.0 + 5.0 * secs),
            y.max(ground + size * 0.3),
            p.at[2] + out[1] * (1.0 + 5.0 * secs),
        ],
        size,
    ))
}

/// **A tree as drawn**: the three lengths of its trunk, each from one end to
/// the other with its radius, and where its crown hangs from and to. Map x and
/// z, heights over the still ground.
#[derive(Clone, Copy, Debug)]
pub struct TreePose {
    pub trunk: [([f32; 3], [f32; 3], f32); LOG_PIECES],
    pub foot: [f32; 3],
    pub tip: [f32; 3],
    /// Nought standing to one lying.
    pub down: f32,
}

impl TreePose {
    /// **What still joins one length of a log to the next**, where the ground
    /// has stepped them apart: the splintered core from the end of length `i`
    /// to the start of the one after, once it lies. Only drawn.
    pub fn joint(&self, i: usize) -> Option<([f32; 3], [f32; 3], f32)> {
        (self.down >= 1.0).then(|| {
            let (a, b) = (self.trunk[i], self.trunk[i + 1]);
            // From a little inside each.
            (mix3(a.1, a.0, 0.2), mix3(b.0, b.1, 0.2), 0.9 * b.2)
        })
    }
}

fn pose_of(heave: &Heave, now: u32, k: usize) -> Option<TreePose> {
    let t = heave.tree(k, now)?;
    let (foot, tip) = (point(t.foot), point(t.tip));
    let thick = metres(t.thick) as f32;
    let down = if t.standing() {
        0.0
    } else {
        (t.age as f32 / t.falls_in as f32).min(1.0)
    };
    let trunk = std::array::from_fn(|i| {
        if t.lying() {
            // Exactly where the log is.
            let p = t.piece(i, heave, now);
            let (mid, half, r) = (
                point(p.middle),
                metres(p.half) as f32,
                metres(p.half_wide) as f32,
            );
            let way = point(t.way);
            let end = |s: f32| [mid[0] + way[0] * s, mid[1] - r, mid[2] + way[2] * s];
            (end(-half), end(half), r)
        } else {
            let at = |s: f32| mix3(foot, tip, s / LOG_PIECES as f32);
            let r = thick * (1.0 - 0.25 * (i as f32 + 0.5) / LOG_PIECES as f32);
            // Standing, it narrows into its crown.
            let r = r * [1.0, 0.8, 0.45][i];
            let end = if i == LOG_PIECES - 1 { 0.9 } else { 1.0 };
            (at(i as f32), at(i as f32 + end), r)
        }
    });
    Some(TreePose {
        trunk,
        foot,
        tip,
        down,
    })
}

/// Tree `k` between two simulated frames.
pub fn tree(was: (Heave, u32), now: (Heave, u32), k: usize, alpha: f32) -> Option<TreePose> {
    let b = pose_of(&now.0, now.1, k)?;
    let a = pose_of(&was.0, was.1, k).unwrap_or(b);
    Some(TreePose {
        trunk: std::array::from_fn(|i| {
            let (p, q) = (a.trunk[i], b.trunk[i]);
            (
                mix3(p.0, q.0, alpha),
                mix3(p.1, q.1, alpha),
                mixed(p.2, q.2, alpha),
            )
        }),
        foot: mix3(a.foot, b.foot, alpha),
        tip: mix3(a.tip, b.tip, alpha),
        down: mixed(a.down, b.down, alpha),
    })
}
