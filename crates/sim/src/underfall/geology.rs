//! **The roof's geology** (the owner, 2026-12-23: "crystals grow in clusters
//! and on places that it makes sense for minerals to be deposited. The roof
//! needs to have some more structure and interest"; `docs/world/roof21`): the
//! cracks, the folds and the roots of the pit's roof, as a table. The crystals
//! ([`super::crystals`]) stand on its cracks and nowhere else, and the Look
//! lead draws the rock, the cracks and the roots from it.
//!
//! **What happened to this roof.** Water found a way through it and widened a
//! leak: the fall's hole. The rock is cracked round that hole and round the
//! one the recruit fell through, and one long crack joins the two
//! ([`CRACKS`]`[0]`). Water brings mineral down the cracks, most where two
//! meet: there the great crystals are ([`GREAT`]), a run of small ones here
//! and there along a crack ([`Crack::runs`]), others strung out from the great
//! ones and thinning, and long dark stretches between. The one great trunk's roots push along cracks too ([`ROOTS`]).
//! The beds of the rock have slipped in places and hang ([`FOLDS`]): bare and
//! dark, steep on one side and long on the other.
//!
//! **The way out is the brightest line on the roof**: the long crack runs
//! from over the wake ledge to the fall's hole, with the greatest crystal
//! half way. Look up, follow the light, and you are looking at the fall.
//!
//! **Data and pure functions, integers only**; `x` and `z` are map
//! centimetres unless it says metres. The mountains come up through the roof
//! on both sides: until z 400 there is roof only within some 200 m of the
//! middle, and from z 640 on it is open to 560 and more. Nothing is in the snapshot and nothing
//! in the simulation stands on any of it: the roof a body or an eye meets is
//! `super::roof`'s flat boxes, and a fold hangs under them, drawn only.

use super::rent;
use crate::fixed::Fx;
use crate::math::V3;

/// What came down a crack, for the drawing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Wet and stained with mineral: crystals stand on it.
    Seam,
    /// A seam a root has got into.
    Rooted,
}

/// **A crack**: a line of points `(x, z, width)` in metres and centimetres of
/// width, tapering to nothing where it dies in the rock and open where it
/// runs into a hole.
#[derive(Clone, Copy, Debug)]
pub struct Crack {
    pub name: &'static str,
    pub kind: Kind,
    /// How deep it goes at its widest, centimetres.
    pub deep: i32,
    pub points: &'static [(i32, i32, i32)],
    /// Runs of small crystals: from how far along, how long (metres), how
    /// many.
    pub runs: &'static [(i32, i32, u32)],
}

/// **The cracks**, the long one first.
pub const CRACKS: [Crack; 7] = [
    Crack {
        name: "the long seam",
        kind: Kind::Seam,
        deep: 700,
        points: &[
            (-30, 87, 700),
            (-14, 120, 620),
            (-34, 170, 700),
            (-20, 225, 800),
            (12, 300, 1000),
            (2, 360, 800),
            (-22, 410, 700),
            (-14, 466, 850),
            (-10, 498, 1000),
        ],
        runs: &[(70, 28, 6), (345, 32, 8)],
    },
    Crack {
        name: "to the trunk",
        kind: Kind::Rooted,
        deep: 450,
        points: &[
            (-36, 520, 500),
            (-78, 540, 380),
            (-112, 585, 480),
            (-150, 600, 350),
            (-190, 618, 200),
        ],
        runs: &[(28, 15, 5)],
    },
    Crack {
        name: "past the trunk",
        kind: Kind::Rooted,
        deep: 350,
        points: &[
            (-318, 690, 300),
            (-372, 732, 420),
            (-440, 720, 340),
            (-500, 772, 250),
            (-556, 760, 0),
        ],
        runs: &[(80, 30, 7), (196, 22, 5)],
    },
    Crack {
        name: "east",
        kind: Kind::Seam,
        deep: 400,
        points: &[
            (30, 520, 500),
            (82, 505, 380),
            (140, 470, 460),
            (205, 500, 340),
            (292, 492, 300),
            (338, 470, 0),
        ],
        runs: &[(236, 34, 8)],
    },
    Crack {
        name: "the branch",
        kind: Kind::Seam,
        deep: 400,
        points: &[
            (12, 300, 500),
            (70, 282, 360),
            (118, 232, 420),
            (164, 206, 320),
            (152, 150, 420),
            (176, 96, 0),
        ],
        runs: &[(92, 30, 7)],
    },
    Crack {
        name: "the far one",
        kind: Kind::Rooted,
        deep: 400,
        points: &[
            (-262, 540, 300),
            (-242, 470, 380),
            (-262, 412, 320),
            (-206, 352, 480),
            (-214, 290, 300),
            (-168, 232, 0),
        ],
        runs: &[(60, 26, 6), (252, 22, 5)],
    },
    Crack {
        name: "behind the fall",
        kind: Kind::Seam,
        deep: 300,
        points: &[
            (2, 600, 400),
            (36, 660, 340),
            (24, 740, 300),
            (-44, 800, 220),
            (-30, 900, 0),
        ],
        runs: &[(56, 30, 7), (222, 24, 5)],
    },
];

/// **How a great crystal and what stands by it grew.**
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Habit {
    /// Out of one root, leaning every way: where cracks meet.
    Burst,
    /// One huge spar and a few splinters at its root.
    Spar,
    /// A comb: a row down the crack, longest in the middle.
    Comb,
    /// A curtain along the lip of a fold, where the water that came down the
    /// crack ran to the lowest edge and dripped: many, near one length. The
    /// way it hangs along.
    Curtain(i32, i32),
}

/// **A great crystal**: `(x, z)` metres, how long the longest shard is in
/// metres, how many lesser clusters stand by it, and how they grew.
#[derive(Clone, Copy, Debug)]
pub struct Great {
    pub at: (i32, i32),
    pub size: u8,
    pub round: u32,
    pub habit: Habit,
}

const fn great(at: (i32, i32), size: u8, round: u32, habit: Habit) -> Great {
    Great {
        at,
        size,
        round,
        habit,
    }
}

/// **The great crystals.** One is plainly the greatest, two are middling, the
/// rest small, and no two that are seen together grew alike.
pub const GREAT: [Great; 7] = [
    great((12, 300), 18, 34, Habit::Burst),
    great((-112, 585), 11, 26, Habit::Comb),
    great((-206, 352), 13, 7, Habit::Spar),
    great((-14, 466), 7, 14, Habit::Comb),
    great((152, 150), 8, 6, Habit::Spar),
    great((140, 470), 5, 9, Habit::Burst),
    great((284, 489), 6, 22, Habit::Curtain(8, 14)),
];

/// How far along a crack from a great crystal small ones are strung, metres:
/// this and so much for each metre of its size.
const STRUNG: (i32, i32) = (34, 5);
/// The steps between them, metres: by the great one, and where they give out.
const STRING: (i32, i32) = (4, 15);
/// The most a step is on the long seam, which is never let go dark: it is the
/// way out.
const LONG_SEAM: i32 = 9;

/// **A fold of the rock that hangs**: a line of points `(x, z, hang)`, metres
/// and centimetres, and how far it reaches to the left and to the right of
/// the way the line goes (metres): the short side is a face, the long one a
/// slope.
#[derive(Clone, Copy, Debug)]
pub struct Fold {
    pub points: &'static [(i32, i32, i32)],
    pub left: i32,
    pub right: i32,
}

/// **The folds**: two great ones with their steep faces to the middle of the
/// pit, two lesser.
pub const FOLDS: [Fold; 4] = [
    // West of the way (the recruit's right), face to the middle.
    Fold {
        points: &[
            (-170, 96, 0),
            (-150, 170, 900),
            (-112, 262, 1300),
            (-100, 350, 1000),
            (-150, 450, 0),
        ],
        left: 15,
        right: 84,
    },
    // East of it, face to the middle.
    Fold {
        points: &[
            (212, 270, 0),
            (232, 350, 1000),
            (258, 440, 1400),
            (330, 560, 1200),
            (346, 690, 700),
            (330, 800, 0),
        ],
        left: 90,
        right: 15,
    },
    // A small one close over the first of the lake.
    Fold {
        points: &[(86, 118, 0), (72, 190, 600), (96, 262, 0)],
        left: 34,
        right: 13,
    },
    // Across the back.
    Fold {
        points: &[
            (-400, 760, 0),
            (-280, 820, 700),
            (-110, 850, 800),
            (90, 860, 600),
            (300, 900, 0),
        ],
        left: 40,
        right: 60,
    },
];

/// **Hollows worn up into the rock**: middle, radius (metres), how far up
/// (centimetres).
pub const HOLLOWS: [((i32, i32), i32, i32); 3] = [
    ((130, 640), 85, 700),
    ((-316, 446), 50, 500),
    ((-66, 150), 42, 400),
];

/// **The one trunk a player sees**, where it meets the roof: its middle and
/// how far out its cracks are drawn round, metres. The crystals keep off the
/// head's own wood (`super::root::head_near`), not off this circle.
pub const TRUNK: (i32, i32, i32) = (-250, 640, 90);

/// How far off the trunk's head a crystal hangs at the least, centimetres.
const HEAD_AIR: i32 = 400;

/// **A root of the great trunk**, along the roof: `(x, z, thickness)`, metres
/// and centimetres, from the trunk to where it dies.
pub const ROOTS: [&[(i32, i32, i32)]; 6] = [
    // The first four start where the head's boughs go into the roof
    // (`super::root::BOUGHS`): wood runs on.
    &[(-144, 618, 700), (-112, 592, 260), (-74, 545, 60)],
    &[(-320, 691, 700), (-374, 734, 300), (-444, 722, 60)],
    &[
        (-260, 547, 650),
        (-240, 470, 340),
        (-260, 410, 200),
        (-214, 358, 50),
    ],
    &[(-195, 701, 650), (-120, 742, 200), (-60, 735, 50)],
    &[(-318, 694, 450), (-300, 800, 260), (-372, 850, 60)],
    &[(-148, 614, 400), (-168, 505, 170), (-184, 440, 50)],
];

fn hash(a: i32, b: i32, salt: u32) -> u32 {
    let mut h = 0x0601_2025 ^ salt.wrapping_mul(0x9E37_79B9);
    h = h.wrapping_add(a as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_add(b as u32).wrapping_mul(0xC2B2_AE35);
    h ^= h >> 13;
    h = h.wrapping_mul(0x27D4_EB2F);
    h ^ (h >> 16)
}

fn dist(dx: i32, dz: i32) -> i32 {
    ((dx as i64 * dx as i64 + dz as i64 * dz as i64) as u64).isqrt() as i32
}

/// How far apart a crack's own points are once it is jagged, centimetres.
const JAG_EVERY: i32 = 1800;
/// How far a jag stands off the line at the most, centimetres.
const JAG: i32 = 420;

/// **A crack as it runs**: `(x, z, width)` in centimetres, a jag every
/// eighteen metres or so. The table's own points are kept, so what is placed
/// on one stands on the crack.
pub fn line(k: usize) -> Vec<(i32, i32, i32)> {
    let c = &CRACKS[k];
    let mut out = Vec::new();
    for (i, w) in c.points.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = ((b.0 - a.0) * 100, (b.1 - a.1) * 100);
        let len = dist(dx, dz).max(1);
        let n = (len / JAG_EVERY).max(1);
        for j in 0..n {
            let off = if j == 0 {
                0
            } else {
                (hash(k as i32, i as i32 * 64 + j, 1) % (2 * JAG as u32 + 1)) as i32 - JAG
            };
            // Off the line, square to it.
            out.push((
                a.0 * 100 + dx * j / n - (dz as i64 * off as i64 / len as i64) as i32,
                a.1 * 100 + dz * j / n + (dx as i64 * off as i64 / len as i64) as i32,
                a.2 + (b.2 - a.2) * j / n,
            ));
        }
    }
    let e = c.points[c.points.len() - 1];
    out.push((e.0 * 100, e.1 * 100, e.2));
    out
}

/// A crack's point `along` it (centimetres), and the way it goes there as a
/// vector in centimetres; `None` past its end.
pub fn along(line: &[(i32, i32, i32)], along: i32) -> Option<((i32, i32), (i32, i32))> {
    let mut left = along;
    for w in line.windows(2) {
        let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let len = dist(dx, dz).max(1);
        if left <= len {
            let at = |a: i32, d: i32| a + (d as i64 * left as i64 / len as i64) as i32;
            return Some(((at(w[0].0, dx), at(w[0].1, dz)), (dx, dz)));
        }
        left -= len;
    }
    None
}

/// The way the crack nearest a point runs there.
pub fn way_at(x: i32, z: i32) -> (i32, i32) {
    let mut best = (i32::MAX, (1, 0));
    for c in &CRACKS {
        for w in c.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (a, b) = ((a.0 * 100, a.1 * 100), (b.0 * 100, b.1 * 100));
            let (d, ..) = to_segment((x, z), a, b);
            if d < best.0 {
                best = (d, (b.0 - a.0, b.1 - a.1));
            }
        }
    }
    best.1
}

/// A point against a segment: how far off, how far along (thousandths), and
/// is it on the left of the way the segment goes.
fn to_segment(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> (i32, i32, bool) {
    let (dx, dz) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    let (qx, qz) = ((p.0 - a.0) as i64, (p.1 - a.1) as i64);
    let len2 = (dx * dx + dz * dz).max(1);
    let t = ((qx * dx + qz * dz) * 1000 / len2).clamp(0, 1000);
    let (nx, nz) = (dx * t / 1000, dz * t / 1000);
    // With x to the left when z is ahead (the map's hand), left is where the
    // cross product is negative.
    (
        dist((qx - nx) as i32, (qz - nz) as i32),
        t as i32,
        qz * dx - qx * dz < 0,
    )
}

/// `1` at nothing, `0` at a thousand, flat at both ends; in thousandths.
fn ease(t: i32) -> i32 {
    let t = 1000 - t.clamp(0, 1000) as i64;
    (t * t * (3000 - 2 * t) / 1_000_000) as i32
}

/// How near a hole the rock is its plain self, and how far it takes to be:
/// centimetres.
const HOLE_FLAT: i32 = 1200;
const HOLE_FADE: i32 = 3000;

/// How far a point is from the nearest hole's edge, up to what matters.
fn from_a_hole(x: i32, z: i32) -> i32 {
    let mut d = HOLE_FLAT + HOLE_FADE;
    for hole in [rent::FALL_HOLE, rent::NEW_HOLE_BACK] {
        for (i, a) in hole.iter().enumerate() {
            let b = hole[(i + 1) % hole.len()];
            let cm = |p: (i32, i32)| (p.0 * 100, p.1 * 100);
            d = d.min(to_segment((x, z), cm(*a), cm(b)).0);
        }
    }
    d
}

/// **How far the rock of the roof is lifted at a point** from the flat
/// underside, centimetres: under nothing where a fold hangs, over it in a
/// hollow. Smooth, and nothing at the holes' edges.
pub fn lift(x: i32, z: i32) -> i32 {
    let mut hang = 0;
    for f in &FOLDS {
        let (mut near, mut here) = (i32::MAX, 0);
        for w in f.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (d, t, left) = to_segment((x, z), (a.0 * 100, a.1 * 100), (b.0 * 100, b.1 * 100));
            if d < near {
                near = d;
                let reach = 100 * if left { f.left } else { f.right };
                let deep = a.2 + (b.2 - a.2) * t / 1000;
                here = deep * ease(((d as i64) * 1000 / reach as i64).min(1000) as i32) / 1000;
            }
        }
        hang = hang.max(here);
    }
    let mut up = 0;
    for &((cx, cz), r, high) in &HOLLOWS {
        let d = dist(x - cx * 100, z - cz * 100);
        up = up.max(high * ease((d as i64 * 1000 / (r as i64 * 100)).min(1000) as i32) / 1000);
    }
    let edge = (from_a_hole(x, z) - HOLE_FLAT).max(0) * 1000 / HOLE_FADE;
    (up - hang) * (1000 - ease(edge)) / 1000
}

/// One standing: where, how long its longest shard, and which way it leans.
pub type Crystal = ((i32, i32), u8, (i32, i32));

/// **What stands on the cracks**: `(x, z)` centimetres, the longest shard in
/// metres, and which way it leans off straight down (hundredths of a metre
/// each metre, `x` and `z`): away from the great one it stands by.
pub fn crystals() -> Vec<Crystal> {
    let mut out = Vec::new();
    for (g, great) in GREAT.iter().enumerate() {
        let ((x, z), size) = (great.at, great.size);
        let (x, z) = (x * 100, z * 100);
        out.push(((x, z), size, (0, 0)));
        let (wx, wz) = match great.habit {
            Habit::Curtain(x, z) => (x, z),
            _ => way_at(x, z),
        };
        let len = dist(wx, wz).max(1) as i64;
        let many = great.round as i32;
        for i in 0..many {
            let h = |salt: u32| hash(g as i32, i, salt);
            let far = (h(3) % 1000) as i64;
            let some = (h(4) % 50) as i64;
            // How far along the way and across it, centimetres; and how long.
            let (a, b, long) = match great.habit {
                Habit::Burst | Habit::Spar => {
                    // Most stand close in; the spread is longer along the
                    // crack. A spar's splinters keep to its root.
                    let spar = great.habit == Habit::Spar;
                    let spread = if spar { 350 } else { 700 + 130 * size as i64 };
                    let d = V3::from_turns(Fx::ratio((h(2) % 1000) as i32, 1000));
                    let r = 180 + spread * far * far / 1_000_000;
                    let less = if spar {
                        240
                    } else {
                        620 - 520 * far * far / 1_000_000
                    };
                    (
                        (r * d.x.raw() as i64 * 16 / 10) >> 16,
                        (r * d.z.raw() as i64 * 7 / 10) >> 16,
                        size as i64 * less * (70 + some),
                    )
                }
                Habit::Comb | Habit::Curtain(..) => {
                    let comb = great.habit == Habit::Comb;
                    let half = if comb { 500 + 150 * size as i64 } else { 2600 };
                    let step = 2 * half / many as i64;
                    let a = -half + i as i64 * step + (h(2) % step as u32) as i64;
                    let less = if comb {
                        760 - 620 * a.abs() / half
                    } else {
                        760 - 260 * a.abs() / half
                    };
                    (
                        a,
                        (h(6) % 241) as i64 - 120,
                        size as i64 * less * (75 + some),
                    )
                }
            };
            let (dx, dz) = (
                (a * wx as i64 - b * wz as i64) / len,
                (a * wz as i64 + b * wx as i64) / len,
            );
            let r = dist(dx as i32, dz as i32).max(200) as i64;
            // A curtain hangs straight; the others lean away from the root.
            let most = match great.habit {
                Habit::Curtain(..) => 6,
                Habit::Comb => 18,
                _ => 34,
            };
            let lean = |v: i64| (v * most / r) as i32;
            out.push((
                (x + dx as i32, z + dz as i32),
                (long / 100_000).clamp(1, 9) as u8,
                (lean(dx), lean(dz)),
            ));
        }
    }
    string(&mut out);
    for (k, c) in CRACKS.iter().enumerate() {
        let line = line(k);
        for (n, &(from, over, many)) in c.runs.iter().enumerate() {
            for i in 0..many as i32 {
                let h = |salt: u32| hash(k as i32 * 16 + n as i32, i, salt);
                let step = over * 100 / many as i32;
                let s = from * 100 + i * step + (h(5) % step as u32) as i32;
                let Some(((x, z), _)) = along(&line, s) else {
                    continue;
                };
                let j = |salt: u32| (h(salt) % 361) as i32 - 180;
                // The middle of a run is its best.
                let mid = 1000 - ((2 * i + 1 - many as i32).abs() * 1000 / many as i32);
                let size = 1 + (mid * 2 + (h(8) % 900) as i32) / 1000;
                let lean = |salt: u32| (h(salt) % 41) as i32 - 20;
                out.push((
                    (x + j(6), z + j(7)),
                    size.clamp(1, 3) as u8,
                    (lean(9), lean(10)),
                ));
            }
        }
    }
    // None in the trunk or its boughs, which fill the roof there.
    out.retain(|&((x, z), ..)| !super::root::head_near(x, z, HEAD_AIR));
    out
}

/// **Small ones strung along the cracks**, thick by a great crystal and
/// thinning away from it, so that the eye can go down a crack from one light to
/// the next; and all the way down the long seam.
fn string(out: &mut Vec<Crystal>) {
    for k in 0..CRACKS.len() {
        let line = line(k);
        // Where along it the great ones stand.
        let mut great = Vec::new();
        let mut gone = 0;
        for w in line.windows(2) {
            let len = dist(w[1].0 - w[0].0, w[1].1 - w[0].1);
            for g in &GREAT {
                let at = (g.at.0 * 100, g.at.1 * 100);
                let (off, t, _) = to_segment(at, (w[0].0, w[0].1), (w[1].0, w[1].1));
                if off < 300 {
                    let reach = 100 * (STRUNG.0 + STRUNG.1 * g.size as i32);
                    great.push((gone + len * t / 1000, reach));
                }
            }
            gone += len;
        }
        let mut s = 300;
        let mut i = 0;
        while s < gone {
            i += 1;
            // How far out from the nearest great one, in thousandths of its
            // reach.
            let out_of = great
                .iter()
                .map(|&(at, reach)| ((s - at).abs() as i64 * 1000 / reach as i64) as i32)
                .min()
                .unwrap_or(i32::MAX);
            let long_seam = k == 0;
            if out_of > 1000 && !long_seam {
                s += 400;
                continue;
            }
            let near = 1000 - out_of.min(1000);
            let mut step = STRING.1 - (STRING.1 - STRING.0) * near / 1000;
            if long_seam {
                step = step.min(LONG_SEAM);
            }
            let h = |salt: u32| hash(1000 + k as i32, i, salt);
            if let Some(((x, z), _)) = along(&line, s) {
                let j = |salt: u32| (h(salt) % 201) as i32 - 100;
                let size = 1 + (near * 2 + (h(8) % 1000) as i32) / 1000;
                out.push((
                    (x + j(6), z + j(7)),
                    size.clamp(1, 3) as u8,
                    (j(9) / 6, j(10) / 6),
                ));
            }
            s += step * 60 + (h(5) % (step as u32 * 80)) as i32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No step in the rock: two points half a metre apart are never far off
    /// each other, and the holes' own edges are flat.
    #[test]
    fn the_rock_is_smooth_and_plain_at_the_holes() {
        let (mut low, mut high) = (0, 0);
        for z in (6000..95_000).step_by(1100) {
            for x in (-56_000..56_000).step_by(1100) {
                let l = lift(x, z);
                (low, high) = (low.min(l), high.max(l));
                for (dx, dz) in [(50, 0), (0, 50)] {
                    let step = (lift(x + dx, z + dz) - l).abs();
                    assert!(step < 120, "{step} cm at {x}, {z}");
                }
            }
        }
        assert!((-1400..-1100).contains(&low), "{low}");
        assert!((500..=700).contains(&high), "{high}");
        for &(x, z) in rent::FALL_HOLE.iter().chain(rent::NEW_HOLE_BACK) {
            assert_eq!(lift(x * 100, z * 100), 0, "at the hole, {x}, {z}");
        }
    }

    /// The long seam goes from the hole over the wake ledge to the fall's.
    #[test]
    fn the_long_seam_joins_the_holes() {
        let l = line(0);
        let (a, b) = (l[0], l[l.len() - 1]);
        assert!((rent::front_z(a.0 / 100) - a.1 / 100).abs() <= 3);
        assert!(rent::inside(
            b.0 as i64,
            b.1 as i64 + 300,
            100,
            rent::FALL_HOLE
        ));
        let most = GREAT.iter().max_by_key(|g| g.size).expect("one").at;
        assert!(CRACKS[0].points.iter().any(|p| (p.0, p.1) == most));
    }

    /// A great crystal stands on a crack.
    #[test]
    fn great_ones_stand_on_cracks() {
        for (x, z) in GREAT.map(|g| g.at) {
            let near = CRACKS
                .iter()
                .flat_map(|c| c.points.windows(2))
                .map(|w| {
                    let cm = |p: (i32, i32, i32)| (p.0 * 100, p.1 * 100);
                    to_segment((x * 100, z * 100), cm(w[0]), cm(w[1])).0
                })
                .min()
                .expect("a crack");
            assert!(near < 400, "({x}, {z}) is {near} cm off");
        }
    }
}
