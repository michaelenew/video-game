//! **The city's wall**: one face, bent where the ground turns it, from hill
//! to hill, with its towers, its batter, its buttresses and the shut gate --
//! and **the edge of the camp**, which runs just inside its face, so that
//! nobody stands on top of it or gets behind it. Centimetres.
//!
//! Merlons, hoardings, slits and the gate's arch are the renderer's: what is
//! here is what a body meets.

use std::sync::OnceLock;

use crate::arena::{Material, Shape, Solid};
use crate::edge::Stretch;
use crate::fixed::Fx;
use crate::harrow::Kind;
use crate::math::V3;

/// **A straight stretch of the wall**: its face (the side toward the camp,
/// +z) from the west end to the east, and how high it stands.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub top: i32,
}

const fn run(from: (i32, i32), to: (i32, i32), top: i32) -> Run {
    Run { from, to, top }
}

/// West to east. Both ends run deep into the ridges.
pub const RUNS: [Run; 7] = [
    run((-17000, -6800), (-13000, -4600), 2700),
    run((-13000, -4600), (-10000, -4000), 2700),
    // The gate's.
    run((-10000, -4000), (-3400, -4000), 2700),
    run((-3400, -4000), (1400, -5000), 3100),
    run((1400, -5000), (6200, -4800), 2400),
    run((6200, -4800), (10500, -5500), 2700),
    run((10500, -5500), (15000, -8000), 2700),
];
/// Which of [`RUNS`] the gate is in.
pub const GATE_RUN: usize = 2;
/// The gate and its towers, along x: no batter before them.
pub const GATE_FLANKS: (i32, i32) = (-8200, -4200);
/// The gate's opening, along x, its height, and how deep its doors are set.
pub const GATE: (i32, i32) = (-6900, -5500);
pub const GATE_HEIGHT: i32 = 1500;
pub const RECESS: i32 = 500;
/// How thick the wall is.
pub const THICK: i32 = 1000;
/// **The batter**: `(how far out, how high)`, widest at the foot.
pub const BATTER: [(i32, i32); 3] = [(400, 200), (270, 400), (140, 600)];

/// A tower: which run, where along x, half its width, how far it stands out
/// of the face, and how high.
#[derive(Clone, Copy, Debug)]
pub struct Tower {
    pub kind: Kind,
    pub run: usize,
    pub x: i32,
    pub half: i32,
    pub proud: i32,
    pub top: i32,
}

const fn tower(kind: Kind, run: usize, x: i32, half: i32, top: i32) -> Tower {
    Tower {
        kind,
        run,
        x,
        half,
        proud: 400,
        top,
    }
}

const fn gate_tower(x: i32) -> Tower {
    Tower {
        proud: 100,
        ..tower(Kind::Tower, 2, x, 650, 4000)
    }
}

/// West to east.
pub const TOWERS: [Tower; 8] = [
    tower(Kind::Tower, 0, -15000, 700, 3400),
    tower(Kind::Tower, 1, -11300, 700, 3400),
    // The gate's pair: nearly flush, so the doorway is not a slot.
    gate_tower(-7550),
    gate_tower(-4850),
    tower(Kind::Tower, 3, -900, 700, 3400),
    // Older than the rest, and round.
    tower(Kind::RoundTower, 4, 3600, 700, 3100),
    // Broken at the top.
    tower(Kind::BrokenTower, 5, 8000, 700, 2500),
    tower(Kind::Tower, 6, 12700, 700, 3400),
];
/// The broken tower's stumps: `(along from its middle, half, height)`.
pub const STUMPS: [(i32, i32, i32); 2] = [(-400, 280, 3100), (380, 220, 2800)];

/// **Buttresses**, between the towers, `(run, x)`: broad, stepped, leaning
/// back into the wall.
pub const BUTTRESSES: [(usize, i32); 10] = [
    (0, -13200),
    (2, -9400),
    (3, -2800),
    (3, 500),
    (4, 2100),
    (4, 5300),
    (5, 6600),
    (5, 9700),
    (6, 11000),
    (6, 14200),
];
/// A buttress's steps, `(half width, how far out, how high)`.
pub const BUTTRESS: [(i32, i32, i32); 3] = [(380, 520, 700), (350, 370, 1200), (320, 220, 1700)];

/// How far under the floor the masonry starts, so the land never shows a gap.
const FOOT: i32 = -300;

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A run, measured: its west end, its direction and its length.
struct Line {
    from: V3,
    dir: V3,
    long: Fx,
}

impl Line {
    fn of(r: &Run) -> Line {
        let from = V3::new(cm(r.from.0), Fx::ZERO, cm(r.from.1));
        let to = V3::new(cm(r.to.0), Fx::ZERO, cm(r.to.1));
        let way = to.sub(from);
        Line {
            from,
            dir: way.normalized(),
            long: way.flat_len(),
        }
    }

    /// The point `t` along the run and `out` from its face toward the camp.
    fn at(&self, t: Fx, out: Fx) -> (Fx, Fx) {
        (
            self.from.x.add(self.dir.x.mul(t)).sub(self.dir.z.mul(out)),
            self.from.z.add(self.dir.z.mul(t)).add(self.dir.x.mul(out)),
        )
    }

    /// How far along the run the face is at this x.
    fn t_at(&self, x: i32) -> Fx {
        cm(x).sub(self.from.x).div(self.dir.x)
    }

    /// A box lying along the run: from `t.0` to `t.1` along it, from `out.0`
    /// to `out.1` off its face, from `y.0` to `y.1`.
    fn solid(&self, t: (Fx, Fx), out: (i32, i32), y: (i32, i32), material: Material) -> Solid {
        let half = t.1.sub(t.0).mul(Fx::ratio(1, 2));
        let wide = cm(out.1 - out.0).mul(Fx::ratio(1, 2));
        let (x, z) = self.at(t.0.add(half), cm(out.0).add(wide));
        Solid::lying(
            x,
            z,
            cm(y.0),
            cm(y.1),
            half,
            wide,
            self.dir.x,
            self.dir.z,
            material,
        )
    }
}

/// How far a stretch is carried past its ends, so that no bend is left open.
const LAP: Fx = Fx::ONE;

/// The wall, raised.
pub(crate) fn put(out: &mut Vec<Solid>) {
    use Material::{Stone, Wood};
    for (k, r) in RUNS.iter().enumerate() {
        let line = Line::of(r);
        let (a, b) = (LAP.neg(), line.long.add(LAP));
        let body = (-THICK, 0);
        // The stretches of this run a body meets at ground level: all of it,
        // or the two sides of the gate.
        let sides = if k == GATE_RUN {
            let (g0, g1) = (line.t_at(GATE.0), line.t_at(GATE.1));
            out.push(line.solid((g0, g1), body, (GATE_HEIGHT, r.top), Stone));
            // Behind the doors, and the doors.
            out.push(line.solid(
                (g0, g1),
                (-THICK, -RECESS - 100),
                (FOOT, GATE_HEIGHT),
                Stone,
            ));
            out.push(line.solid(
                (g0, g1),
                (-RECESS - 100, -RECESS),
                (FOOT, GATE_HEIGHT),
                Wood,
            ));
            [Some((a, g0)), Some((g1, b))]
        } else {
            [Some((a, b)), None]
        };
        for t in sides.into_iter().flatten() {
            out.push(line.solid(t, body, (FOOT, r.top), Stone));
        }
        // **The batter**, along the whole foot but the gate and its towers.
        let spans = if k == GATE_RUN {
            let (g0, g1) = (line.t_at(GATE_FLANKS.0), line.t_at(GATE_FLANKS.1));
            [Some((Fx::ZERO, g0)), Some((g1, line.long))]
        } else {
            // Stopped short at a bend, where a lapped foot would stick out.
            [Some((Fx::ZERO, line.long)), None]
        };
        for t in spans.into_iter().flatten() {
            for (proud, high) in BATTER {
                out.push(line.solid(t, (0, proud), (FOOT, high), Stone));
            }
        }
    }
    for w in &TOWERS {
        let line = Line::of(&RUNS[w.run]);
        let t = line.t_at(w.x);
        let half = cm(w.half);
        let across = (t.sub(half), t.add(half));
        let back = w.proud - 1700;
        match w.kind {
            Kind::RoundTower => {
                let (x, z) = line.at(t, cm(w.proud - w.half));
                let r = half;
                out.push(Solid {
                    min: V3::new(x.sub(r), cm(FOOT), z.sub(r)),
                    max: V3::new(x.add(r), cm(w.top), z.add(r)),
                    material: Stone,
                    shape: Shape::Round {
                        bottom: r,
                        top: r,
                        hollow: Fx::ZERO,
                    },
                });
            }
            _ => out.push(line.solid(across, (back, w.proud), (FOOT, w.top), Stone)),
        }
        if w.kind == Kind::BrokenTower {
            for (off, half, top) in STUMPS {
                let m = t.add(cm(off));
                out.push(line.solid(
                    (m.sub(cm(half)), m.add(cm(half))),
                    (back + 200, w.proud - 100),
                    (w.top, top),
                    Stone,
                ));
            }
        }
    }
    for (k, x) in BUTTRESSES {
        let line = Line::of(&RUNS[k]);
        let t = line.t_at(x);
        for (half, proud, top) in BUTTRESS {
            let half = cm(half);
            out.push(line.solid((t.sub(half), t.add(half)), (0, proud), (FOOT, top), Stone));
        }
    }
}

// ---- the edge -------------------------------------------------------------

/// Where the edge lies in front of the face: nearer than a body's half width,
/// so nobody against the wall is past it, and anybody on top is.
const INSIDE: i32 = 30;
/// Where the edge leaves the wall, at its west and east, along x.
const LEAVES: (i32, i32) = (-14600, 11700);

/// **The edge over the ridges**, from where it leaves the wall in the west,
/// round to where it meets it in the east: past where the ground is too steep
/// to walk.
pub const RIDGES: [(i32, i32); 21] = [
    (-15800, -3000),
    (-18300, -2400),
    (-21700, -2900),
    (-26700, -3100),
    (-31600, 900),
    (-32200, 6700),
    (-33200, 12000),
    (-28400, 16700),
    (-23300, 15900),
    (-18800, 13500),
    (-15000, 11200),
    (-12000, 11000),
    (-7000, 10800),
    (-2000, 10800),
    (3000, 11400),
    (7000, 11200),
    (10000, 9500),
    (11800, 7000),
    (12200, 3000),
    (11800, 0),
    (12200, -3000),
];

/// **Where the edge sets a body down**: level dry ground, clear of trees.
pub const LANDINGS: [(i32, i32); 14] = [
    (-25100, 4600),
    (-23000, 8300),
    (-13000, -2000),
    (-13500, 2800),
    (-15000, 5500),
    (-12000, 5500),
    (-6000, 5000),
    (0, 4500),
    (5000, 4500),
    (8000, 2000),
    (7500, -2500),
    (3000, -3000),
    (-2000, -3000),
    (-9000, -2500),
];

/// A box well inside the edge: nothing in it is asked any further.
pub const WELL_INSIDE: (i32, i32, i32, i32) = (-13000, -2500, 8000, 9000);

/// The whole ring, worked out from the tables once, as the map is built.
pub fn ring() -> &'static [Stretch] {
    static RING: OnceLock<Vec<Stretch>> = OnceLock::new();
    crate::lazy::table(&RING, build_ring)
}

fn build_ring() -> Vec<Stretch> {
    let whole = |v: Fx| ((i64::from(v.raw()) * 100) >> 16) as i32;
    let mut points: Vec<(i32, i32)> = Vec::new();
    // Along the face, west to east.
    for (k, r) in RUNS.iter().enumerate() {
        let line = Line::of(r);
        let from = if k == 0 {
            line.t_at(LEAVES.0)
        } else {
            Fx::ZERO
        };
        let to = if k + 1 == RUNS.len() {
            None
        } else {
            Some(line.long)
        };
        // The last run is left where the edge goes back out, or before it
        // starts if the edge leaves earlier.
        let to = to.unwrap_or_else(|| line.t_at(LEAVES.1));
        let mut put = |t: Fx, out: i32| {
            let (x, z) = line.at(t, cm(out));
            points.push((whole(x), whole(z)));
        };
        put(from, INSIDE);
        let gate = (k == GATE_RUN).then(|| (line.t_at(GATE.0), line.t_at(GATE.1)));
        let mut recess_done = false;
        // Round the front of each tower, and into the gate's recess.
        for w in TOWERS.iter().filter(|w| w.run == k) {
            let t = line.t_at(w.x);
            let half = cm(w.half);
            if let Some((g0, g1)) = gate {
                if !recess_done && t.raw() > g1.raw() {
                    put(g0, INSIDE);
                    put(g0, INSIDE - RECESS);
                    put(g1, INSIDE - RECESS);
                    put(g1, INSIDE);
                    recess_done = true;
                }
            }
            if t.raw() < from.raw() || t.raw() > to.raw() {
                continue;
            }
            put(t.sub(half), INSIDE);
            put(t.sub(half), INSIDE + w.proud);
            put(t.add(half), INSIDE + w.proud);
            put(t.add(half), INSIDE);
        }
        put(to, INSIDE);
    }
    // And out round the ridges, east to west.
    points.extend(RIDGES.iter().rev().copied());
    let land = |a: (i32, i32), b: (i32, i32)| {
        let mid = (i64::from(a.0 + b.0) / 2, i64::from(a.1 + b.1) / 2);
        LANDINGS
            .iter()
            .copied()
            .min_by_key(|&(x, z)| (i64::from(x) - mid.0).pow(2) + (i64::from(z) - mid.1).pow(2))
            .unwrap_or((0, 0))
    };
    (0..points.len())
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            let (lx, lz) = land(a, b);
            (a.0, a.1, lx, lz)
        })
        .collect()
}

/// Is the map point past the edge? Then where to set it down. Past the ring,
/// or behind the wall's face higher than the gate: on the gate's lintel.
pub fn past_the_edge(at: V3) -> Option<(Fx, Fx)> {
    if let Some(found) = crate::edge::past(ring(), WELL_INSIDE, at) {
        return Some(found);
    }
    let on_the_gate = at.y.raw() > cm(GATE_HEIGHT).raw()
        && at.x.raw() > cm(GATE.0).raw()
        && at.x.raw() < cm(GATE.1).raw()
        && at.z.raw() < cm(RUNS[GATE_RUN].from.1 + INSIDE).raw();
    on_the_gate.then(|| {
        let (x, z) = LANDINGS[LANDINGS.len() - 1];
        (cm(x), cm(z))
    })
}
