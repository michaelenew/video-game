//! **Ground that breaks** (`docs/design/exploration/0046_ground_that_breaks.md`,
//! step 1). A burrower goes along a [`Line`], a table of map points with the
//! bow's height and half-width at each. The ground near it is made of plates
//! in a pattern fixed to the map; as the head passes a plate it lifts, tilts
//! and settles.
//!
//! **The snapshot keeps only [`Heave`]**: which line, how far the head has
//! come, and when it passed the last sixteen 6 m steps. Everything else is
//! worked out from those, the frame number and the place on the map, so it
//! holds no position and nothing of it is in `World::shift`.
//!
//! **A plate's standing to the line never changes** -- how far off it, which
//! side, how far along the line it is passed -- because the line is a table.
//! It is remembered ([`plate_under`]), and a memory only saves time.
//!
//! **The ground breaks one step behind the head.** A plate in the step that
//! ends at `6k` metres begins once the head has reached `6k`, replaying the
//! pace of that step. So what a plate does is fixed on the frame it begins,
//! whatever the burrower does next, and one that stops leaves the plates
//! already begun going on to settle by the clock.
//!
//! **What stands on a plate goes with it** ([`ride`], the one rule), a plate
//! that brakes hard under a fighter throws them ([`thrown`]), and a plate's
//! edge is a ledge (`Terrain::ledge_near`).

mod pit;
pub mod scenery;

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use crate::arena::Terrain;
use crate::breed::quarry;
use crate::class::{Ghost, Mechanic, Shield};
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::{Grip, MAX_PLAYERS, Player, World};
use crate::tuning as t;
use crate::{critter, hazard, stones};

const ONE: i64 = 1 << 16;

fn mul(a: i64, b: i64) -> i64 {
    (a * b) >> 16
}

/// Centimetres as 16.16.
fn cm(v: i32) -> i64 {
    v as i64 * ONE / 100
}

/// `k` eased from nought to one.
fn eased(k: i64) -> i64 {
    let k = k.clamp(0, ONE);
    mul(mul(k, k), 3 * ONE - 2 * k)
}

/// The whole of the randomness: a hash of a cell's place in the map.
fn hash(a: i64, b: i64, salt: i64) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ (salt as u32).wrapping_mul(0xC2B2_AE35);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 13)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 16)
}

// ---------------------------------------------------------------------------
// The lines
// ---------------------------------------------------------------------------

/// A point of a line: map x and z, and the bow's height and half-width there,
/// all in centimetres, linear between.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub x: i32,
    pub z: i32,
    pub high: i32,
    pub wide: i32,
}

/// **A way across**: this far along the line, the plates within `half` of it
/// settle to nearly flat and level. Centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub at: i32,
    pub half: i32,
}

/// **Where a burrower goes**, as level data.
pub struct Line {
    points: &'static [Knot],
    /// Whether it breaks the map's upper land (`atlas::Upper`) or the lower.
    pub upper: bool,
    /// The head's speed, centimetres a second.
    speed: i32,
    /// How far short of the line's start the head begins, centimetres: the
    /// wait before anything moves.
    lead: i32,
    pub crossings: &'static [Crossing],
    /// The trees that stand by it (`scenery`).
    pub trees: &'static [scenery::Tree],
    laid: OnceLock<Laid>,
}

/// A point written from the High Plane's own middle
/// (`arena::heights::PLANE_AT`).
const fn point(x: i32, z: i32, high: i32, wide: i32) -> Knot {
    Knot {
        x: crate::arena::heights::PLANE_AT[0] + x,
        z: crate::arena::heights::PLANE_AT[2] + z,
        high,
        wide,
    }
}

/// The High Plane's trial line, west to east across its south half, clear of
/// its standing stones and of its three creatures' ranges
/// (`valley::ranges`), which a fighter trying the ground would wake.
static RANGE_POINTS: [Knot; 11] = [
    point(-11000, -3200, 0, 1100),
    point(-9800, -2700, 400, 1100),
    point(-7500, -2200, 400, 1100),
    point(-4800, -3000, 400, 1100),
    point(-2200, -4700, 400, 1100),
    point(0, -6100, 400, 1100),
    point(2200, -7000, 400, 1100),
    point(4600, -7600, 400, 1100),
    point(7000, -7500, 400, 1100),
    point(8800, -6900, 400, 1100),
    point(9900, -6300, 0, 1100),
];

static RANGE_CROSSINGS: [Crossing; 3] = [
    Crossing {
        at: 6000,
        half: 800,
    },
    Crossing {
        at: 12000,
        half: 800,
    },
    Crossing {
        at: 18000,
        half: 800,
    },
];

/// A tree written as the knots are, from the High Plane's middle.
const fn tree(x: i32, z: i32, high: i32, thick: i32) -> scenery::Tree {
    let at = point(x, z, 0, 0);
    scenery::Tree {
        x: at.x,
        z: at.z,
        high,
        thick,
    }
}

/// The trees of the trial line: a dozen on the bow's flanks, some at its
/// edge, and some well out that it never reaches. None on a crossing or by a
/// starting spot.
static RANGE_TREES: [scenery::Tree; 25] = [
    // 14 m along, +4.5 across
    tree(-9807, -2253, 700, 50),
    // 24 m along, -5.2 across
    tree(-8613, -2974, 775, 50),
    // 33 m along, +3.4 across
    tree(-7917, -1943, 500, 42),
    // 41 m along, -4.0 across
    tree(-7164, -2721, 675, 48),
    // 45 m along, +5.8 across
    tree(-6517, -1886, 525, 32),
    // 73 m along, -3.6 across
    tree(-4292, -3762, 575, 38),
    // 78 m along, +4.2 across
    tree(-3447, -3383, 875, 34),
    // 92 m along, +5.5 across
    tree(-2204, -4040, 800, 44),
    // 101 m along, -4.8 across
    tree(-2006, -5393, 575, 46),
    // 137 m along, +3.8 across
    tree(1560, -6328, 675, 28),
    // 150 m along, -5.4 across
    tree(2510, -7634, 650, 40),
    // 160 m along, +4.6 across
    tree(3722, -6906, 700, 32),
    // 38 m along, -8.5 across
    tree(-7564, -3084, 800, 32),
    // 86 m along, +8.8 across
    tree(-2525, -3436, 550, 32),
    // 108 m along, +7.5 across
    tree(-755, -4731, 850, 32),
    // 144 m along, -9.0 across
    tree(1815, -7809, 600, 28),
    // 196 m along, +8.0 across
    tree(6998, -6641, 500, 34),
    // 20 m along, -17.0 across
    tree(-8753, -4212, 650, 32),
    // 48 m along, +16.0 across
    tree(-5939, -994, 625, 36),
    // 76 m along, +22.0 across
    tree(-2640, -1784, 750, 34),
    // 95 m along, -14.0 across
    tree(-3019, -5837, 650, 32),
    // 133 m along, -21.0 across
    tree(251, -8472, 650, 40),
    // 163 m along, +15.0 across
    tree(4266, -5970, 725, 28),
    // 192 m along, -24.0 across
    tree(7313, -9850, 775, 40),
    // 70 m along, -13.0 across
    tree(-5057, -4385, 625, 32),
];

/// Where the seats stand on the trial line: centimetres along it, and to one
/// side or the other of it.
static RANGE_SPOTS: [(i32, i32); MAX_PLAYERS] = [
    (8200, -600),
    (8200, 600),
    (8600, -600),
    (8600, 300),
    (9000, -600),
    (8200, 1000),
    (9400, -600),
    (8200, -1000),
];

/// Where seat `seat` stands to try the trial line, on the map.
pub(crate) fn range_spot(seat: usize) -> V3 {
    let (s, off) = RANGE_SPOTS[seat];
    let (at, way) = along(RANGE_LINE, Fx::ratio(s, 100));
    let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
    at.add(across.scale(Fx::ratio(off, 100)))
}

/// The lines there are. [`Heave::line`] is one more than the index.
static LINES: [Line; 4] = [
    Line {
        points: &RANGE_POINTS,
        upper: false,
        speed: 1000,
        lead: 2000,
        crossings: &RANGE_CROSSINGS,
        trees: &RANGE_TREES,
        laid: OnceLock::new(),
    },
    Line {
        points: &BOWL_POINTS,
        upper: true,
        speed: 1000,
        lead: 0,
        crossings: &[],
        trees: &[],
        laid: OnceLock::new(),
    },
    Line {
        points: &BODY_POINTS,
        upper: true,
        speed: 5000,
        lead: 0,
        crossings: &[],
        trees: &crate::underfall::bowl::COPSE,
        laid: OnceLock::new(),
    },
    Line {
        points: &pit::BANK,
        upper: false,
        speed: pit::SPEED,
        lead: pit::LEAD,
        crossings: &[
            Crossing {
                at: 1650,
                half: 460,
            },
            Crossing {
                at: 9600,
                half: 650,
            },
        ],
        trees: &[],
        laid: OnceLock::new(),
    },
];

/// The lower bank during ordinary play after the cart falls.
pub const PIT_LINE: u8 = 4;

/// The rising back, starting under the broken roof.
pub const BODY_LINE: u8 = 3;
const BODY_POINTS: [Knot; crate::underfall::bowl::BODY.len()] = {
    let mut points = [Knot {
        x: 0,
        z: 0,
        high: 1200,
        wide: 2400,
    }; crate::underfall::bowl::BODY.len()];
    let mut i = 0;
    while i < points.len() {
        (points[i].x, points[i].z) = crate::underfall::bowl::BODY[i];
        i += 1;
    }
    points
};

/// The tail's escape line over the Underfall.
pub const BOWL_LINE: u8 = 2;
const BOWL_POINTS: [Knot; crate::underfall::bowl::RUN.len()] = {
    let mut points = [Knot {
        x: 0,
        z: 0,
        high: 0,
        wide: 1100,
    }; crate::underfall::bowl::RUN.len()];
    let mut i = 0;
    while i < points.len() {
        (points[i].x, points[i].z) = crate::underfall::bowl::RUN[i];
        i += 1;
    }
    points
};

/// The High Plane's trial line ([`World::heave_range`]).
pub const RANGE_LINE: u8 = 1;

/// Metres of line to a step.
const STEP: i64 = 6 * ONE;
/// Steps the record remembers the passing of.
const RING: usize = 16;
/// Steps to a box, for quick refusal.
const PER_BOX: usize = 8;

/// A knot of the laid line: the end of one 6 m step and the start of the next.
struct Step {
    x: i64,
    z: i64,
    high: i64,
    wide: i64,
}

/// A line worked out once: its 6 m steps and a box round each eight.
struct Laid {
    steps: Vec<Step>,
    widest: i64,
    boxes: Vec<(i64, i64, i64, i64)>,
}

/// How far from the line a big plate's middle can be, with a piece of it in
/// the bow.
const FAMILY: i64 = ONE * 58;
/// How far past the bow's half-width a point can be on a plate that moves.
const PAST: i64 = ONE * 36;

impl Line {
    fn laid(&'static self) -> &'static Laid {
        crate::lazy::table(&self.laid, || self.lay())
    }

    /// Walk the points a centimetre at a time and drop a knot each time the
    /// walk is 6 m, in a straight line, from the last.
    fn lay(&self) -> Laid {
        let first = self.points[0];
        let knot = |x: i64, z: i64, high: i64, wide: i64| Step { x, z, high, wide };
        let mut steps = vec![knot(
            cm(first.x),
            cm(first.z),
            cm(first.high),
            cm(first.wide),
        )];
        for pair in self.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dz) = (cm(b.x) - cm(a.x), cm(b.z) - cm(a.z));
            let long = (dx * dx + dz * dz).isqrt();
            let pieces = (long / cm(1)).max(1);
            for i in 1..=pieces {
                let x = cm(a.x) + dx * i / pieces;
                let z = cm(a.z) + dz * i / pieces;
                let last = &steps[steps.len() - 1];
                let (px, pz) = (x - last.x, z - last.z);
                let d = (px * px + pz * pz).isqrt();
                if d >= STEP {
                    let (x, z) = (last.x + px * STEP / d, last.z + pz * STEP / d);
                    let high = cm(a.high) + (cm(b.high) - cm(a.high)) * i / pieces;
                    let wide = cm(a.wide) + (cm(b.wide) - cm(a.wide)) * i / pieces;
                    steps.push(knot(x, z, high, wide));
                }
            }
        }
        let widest = steps.iter().map(|s| s.wide).max().unwrap_or(0);
        let past = widest + PAST;
        let last = steps.len() - 1;
        let boxes = (0..last.div_ceil(PER_BOX))
            .map(|k| {
                let on = &steps[k * PER_BOX..=(k * PER_BOX + PER_BOX).min(last)];
                on.iter()
                    .fold((i64::MAX, i64::MIN, i64::MAX, i64::MIN), |b, s| {
                        (
                            b.0.min(s.x - past),
                            b.1.max(s.x + past),
                            b.2.min(s.z - past),
                            b.3.max(s.z + past),
                        )
                    })
            })
            .collect();
        Laid {
            steps,
            widest,
            boxes,
        }
    }
}

impl Laid {
    fn count(&self) -> usize {
        self.steps.len() - 1
    }

    fn near(&self, x: i64, z: i64) -> bool {
        self.boxes
            .iter()
            .any(|b| x > b.0 && x < b.1 && z > b.2 && z < b.3)
    }

    /// Where a point stands to the line.
    ///
    /// **The first place along it where it stops coming nearer**, not the
    /// nearest of the whole line, so a line that comes back past a plate does
    /// not move it. None past `reach`, or past the line's end.
    fn off(&self, x: i64, z: i64, reach: i64) -> Option<Off> {
        self.off_in(x, z, reach, 0..self.count())
    }

    /// [`Laid::off`], asked of the line from one place along it to another.
    fn between(&self, x: i64, z: i64, reach: i64, (from, to): (i64, i64)) -> Option<Off> {
        let step = |s: i64| (s.div_euclid(STEP).max(0) as usize).min(self.count() - 1);
        self.off_in(x, z, reach, step(from)..step(to) + 1)
            .filter(|at| at.s > from && at.s < to)
    }

    fn off_in(&self, x: i64, z: i64, reach: i64, steps: std::ops::Range<usize>) -> Option<Off> {
        let mut before = false;
        let (mut next, end) = (steps.start, steps.end);
        while next < end {
            let i = next;
            next += 1;
            let (a, b) = (&self.steps[i], &self.steps[i + 1]);
            let (px, pz) = (x - a.x, z - a.z);
            // Too far to matter: no root, no product.
            let over = px.abs().max(pz.abs()) - reach - STEP;
            if over > 0 {
                before = false;
                // A step is no longer than a step, so it takes this many more
                // to come near.
                next += (over / STEP) as usize;
                continue;
            }
            let (dx, dz) = ((b.x - a.x) / 6, (b.z - a.z) / 6);
            let along = mul(px, dx) + mul(pz, dz);
            if along >= STEP {
                // Still coming nearer at this step's end.
                before = true;
                continue;
            }
            // Behind this step's start: level with the corner, if the step
            // before was still coming; else long passed.
            if along < 0 && !before && i > 0 {
                continue;
            }
            before = false;
            let at = along.max(0);
            let (ox, oz) = (px - mul(dx, at), pz - mul(dz, at));
            let d = (ox * ox + oz * oz).isqrt();
            if d >= reach {
                continue;
            }
            return Some(Off {
                d,
                side: if mul(dx, pz) - mul(dz, px) < 0 { -1 } else { 1 },
                across: (-dz, dx),
                s: STEP * i as i64 + at,
                high: a.high + (b.high - a.high) * at / STEP,
                wide: a.wide + (b.wide - a.wide) * at / STEP,
            });
        }
        None
    }
}

/// A point's standing to a line: how far off, which side, the unit vector
/// across it (to the side `side` is 1 on), how far along, and the bow there.
#[derive(Clone, Copy)]
struct Off {
    d: i64,
    side: i64,
    across: (i64, i64),
    s: i64,
    high: i64,
    wide: i64,
}

// ---------------------------------------------------------------------------
// The plates
// ---------------------------------------------------------------------------

/// **The cracks that are already there**: four sizes of plate. A site to a
/// square of a lattice, moved about in it by a hash; a small plate belongs to
/// the big one its site is in, so a big plate's edge runs along small ones'.
const SIZES: [i64; 4] = [ONE * 5 / 2, ONE * 5, ONE * 11, ONE * 24];

fn site(ix: i64, iz: i64, level: usize) -> (i64, i64) {
    let s = SIZES[level];
    let h = hash(ix, iz, level as i64);
    let (jx, jz) = ((h & 0xffff) as i64, (h >> 16) as i64);
    (ix * s + mul(s, jx), iz * s + mul(s, jz))
}

fn nearest(x: i64, z: i64, level: usize) -> ((i64, i64), (i64, i64)) {
    let s = SIZES[level];
    let (cx, cz) = (x.div_euclid(s), z.div_euclid(s));
    let mut best = (i64::MAX, (0, 0), (0, 0));
    for iz in cz - 1..=cz + 1 {
        for ix in cx - 1..=cx + 1 {
            let c = site(ix, iz, level);
            let (dx, dz) = (x - c.0, z - c.1);
            let d = dx * dx + dz * dz;
            if d < best.0 {
                best = (d, (ix, iz), c);
            }
        }
    }
    (best.1, best.2)
}

/// **A plate, settled**: which it is, where its middle is, and how it stands
/// to the line, if it moves at all.
#[derive(Clone, Copy)]
struct Plate {
    c: (i64, i64),
    id: u32,
    stands: Option<Stand>,
}

#[derive(Clone, Copy)]
struct Stand {
    /// How the middle stands: the bow's shape is taken from here.
    at: Off,
    /// How far along the line the head is when the plate begins: its own
    /// middle, or later, where the whole plate it is a piece of waited.
    from: i64,
}

/// The bow's slope across it, at `x` of its half-width.
fn slope(x: i64, high: i64, wide: i64) -> i64 {
    let x = x.clamp(-ONE, ONE);
    -4 * mul(mul(x, ONE - mul(x, x)), high * ONE / wide)
}

/// **The breakage rule**: does a plate this big, its middle `r` off the line,
/// hold? Only if the bow asks it to bend by no more than it can.
fn holds(r: i64, size: i64, at: &Off, bends: i64) -> bool {
    let half = size / 2;
    let s = |r: i64| slope(r * ONE / at.wide, at.high, at.wide);
    let (a, b) = (s(r - half), s(r + half));
    // And the crown of a bow within it bends it most of all.
    let mid = s(r);
    let most = (a - b)
        .abs()
        .max((a - mid).abs() * 2)
        .max((mid - b).abs() * 2);
    most <= bends * 2
}

fn plate_of(laid: &Laid, here: (i64, i64), at_here: (i64, i64), bends: i64) -> Plate {
    let (second, at_second) = nearest(at_here.0, at_here.1, 1);
    let (third, at_third) = nearest(at_second.0, at_second.1, 2);
    let (fourth, at_fourth) = nearest(at_third.0, at_third.1, 3);
    let small = Plate {
        c: at_here,
        id: hash(here.0, here.1, 100),
        stands: None,
    };
    // The biggest that holds. **A piece waits for the whole it is a piece of**:
    // until the head has drawn level with the big one's middle nobody can say
    // whether it holds, so nothing of it moves, and what breaks off it starts
    // no sooner than that.
    let mut from = 0;
    for (id, c, level) in [
        (fourth, at_fourth, 3),
        (third, at_third, 2),
        (second, at_second, 1),
    ] {
        // A bow narrower than a plate never lifts it whole.
        if SIZES[level] > laid.widest {
            continue;
        }
        let Some(at) = laid.off(c.0, c.1, laid.widest + FAMILY) else {
            return small;
        };
        if SIZES[level] > at.wide {
            continue;
        }
        from = from.max(at.s);
        if at.d < at.wide && holds(at.d, SIZES[level], &at, bends) {
            return Plate {
                c,
                id: hash(id.0, id.1, 100 + level as i64),
                stands: Some(Stand { at, from }),
            };
        }
    }
    let stands = laid
        .off(at_here.0, at_here.1, laid.widest)
        .filter(|at| at.d < at.wide)
        .map(|at| Stand {
            at,
            from: at.s.max(from),
        });
    Plate { stands, ..small }
}

/// What is remembered: the smallest plates asked about, each with the whole
/// plate it is a piece of. Kept by its square, the line and the bend the soil
/// allows.
const KEPT: usize = 1024;
type Kept = Option<(u8, i32, i64, i64, Plate)>;

thread_local! {
    static MEMORY: RefCell<[Kept; KEPT]> = const { RefCell::new([None; KEPT]) };
    static REMEMBER: Cell<bool> = const { Cell::new(true) };
}

/// Turn this thread's memory of plates off and on, for a test that asks
/// whether it changes anything.
#[doc(hidden)]
pub fn remember(on: bool) {
    REMEMBER.set(on);
    MEMORY.with_borrow_mut(|m| m.fill(None));
}

/// The plate at a map point near the line `line`.
fn plate_under(line: u8, laid: &Laid, x: i64, z: i64) -> Plate {
    let (square, middle) = nearest(x, z, 0);
    let bends = t::heave_bend().raw();
    let slot = (hash(square.0, square.1, 55) >> (32 - KEPT.trailing_zeros())) as usize;
    let remember = REMEMBER.get();
    if remember {
        let kept = MEMORY.with_borrow(|m| m[slot]);
        if let Some((l, b, ix, iz, plate)) = kept
            && (l, b, ix, iz) == (line, bends, square.0, square.1)
        {
            return plate;
        }
    }
    let plate = plate_of(laid, square, middle, bends as i64);
    if remember {
        MEMORY.with_borrow_mut(|m| m[slot] = Some((line, bends, square.0, square.1, plate)));
    }
    plate
}

/// **The cracks round a map point**, no further off than `reach`: the straight
/// lines between the smallest cell it is in and the cells next to it. For
/// each, the point of it nearest, the flat way across it into this point's own
/// cell, and how far off it is.
pub(crate) fn cracks(x: Fx, z: Fx, reach: Fx, mut each: impl FnMut(V3, V3, Fx)) {
    let (px, pz) = (x.raw() as i64, z.raw() as i64);
    let ((ix, iz), a) = nearest(px, pz, 0);
    for jz in iz - 2..=iz + 2 {
        for jx in ix - 2..=ix + 2 {
            if (jx, jz) == (ix, iz) {
                continue;
            }
            let b = site(jx, jz, 0);
            let (ex, ez) = (a.0 - b.0, a.1 - b.1);
            let long = (ex * ex + ez * ez).isqrt();
            if long == 0 {
                continue;
            }
            let (nx, nz) = (ex * ONE / long, ez * ONE / long);
            let off = mul(px - (a.0 + b.0) / 2, nx) + mul(pz - (a.1 + b.1) / 2, nz);
            if off > reach.raw() as i64 {
                continue;
            }
            let (qx, qz) = (px - mul(nx, off), pz - mul(nz, off));
            // Only where that line is a crack: the two cells do meet there.
            let step = ONE / 16;
            let (ux, uz) = (mul(nx, step), mul(nz, step));
            if nearest(qx + ux, qz + uz, 0).0 != (ix, iz)
                || nearest(qx - ux, qz - uz, 0).0 != (jx, jz)
            {
                continue;
            }
            let fx = |v: i64| Fx::from_raw(v as i32);
            each(
                V3::new(fx(qx), Fx::ZERO, fx(qz)),
                V3::new(fx(nx), Fx::ZERO, fx(nz)),
                fx(off.max(0)),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The record
// ---------------------------------------------------------------------------

/// **What the snapshot keeps**: which line, how far the head has come along
/// it, and when it passed the last sixteen steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heave {
    /// One more than the line's index; nought is no line.
    pub line: u8,
    /// The head is stopped where it is. What has begun goes on by the clock.
    pub held: bool,
    /// How far along the line the head is, 16.16 metres; less than nothing
    /// before it reaches the start.
    head: i32,
    /// The frame it passed the last step it has passed.
    passed: u32,
    /// The frames each of the last sixteen steps took, by the step's number
    /// modulo sixteen, 255 and over as 255.
    gaps: [u8; RING],
    /// **Where what it is under has broken out** ([`Heave::open`]): how far
    /// along the line, in [`HOLE_UNIT`]ths of a metre and one, in the order
    /// they came; nought is none. The ground there stays open.
    holes: [u16; HOLES],
    /// **How far along each has been dragged** ([`Heave::open`]), kept as
    /// `holes` is: from the one to the other the ground is a slot.
    ends: [u16; HOLES],
    /// The frame the last of them opened.
    opened: u32,
    /// What opened the last of them is still out of it.
    out: bool,
}

/// How many holes a line may have. Past that it comes up without one.
const HOLES: usize = 5;
/// A hole's place is kept to an eighth of a metre.
const HOLE_UNIT: i64 = 8;

impl Heave {
    /// No line.
    pub const NONE: Heave = Heave {
        line: 0,
        held: false,
        head: 0,
        passed: 0,
        gaps: [0; RING],
        holes: [0; HOLES],
        ends: [0; HOLES],
        opened: 0,
        out: false,
    };

    /// A head about to set out along line `line`, on frame `frame`. Lays the
    /// line's table, so no frame has to.
    pub fn begin(line: u8, frame: u32) -> Heave {
        let l = &LINES[line as usize - 1];
        l.laid();
        scenery::warm(line);
        Heave {
            line,
            head: -cm(l.lead) as i32,
            passed: frame,
            ..Heave::NONE
        }
    }

    /// A head that has been `at` metres along for so long on `frame` that all
    /// it broke is still. For a scene that begins there.
    pub(crate) fn long_come(line: u8, at: Fx, frame: u32) -> Heave {
        let ago = frame.wrapping_sub(1 << 12);
        let mut h = Heave::begin(line, ago);
        h.advance(ago, Some(at));
        h
    }

    fn the_line(&self) -> Option<&'static Line> {
        (self.line as usize)
            .checked_sub(1)
            .and_then(|k| LINES.get(k))
    }

    /// The frame a beating plate first broke the span. The moving back can
    /// surface without ever landing this blow.
    pub fn breach(&self) -> Option<u32> {
        (self.line == BODY_LINE && self.opened != 0 && self.holes[0] == 0).then_some(self.opened)
    }

    /// Map coordinates of that contact at bowl datum. The back never digs
    /// tail slots, so its snapshot can carry a full precision point in the
    /// unused slot ends without enlarging every rollback frame.
    pub fn impact(&self) -> Option<V3> {
        self.breach()?;
        let axis = |i: usize| Fx::from_raw(self.ends[i] as i32 | (self.ends[i + 1] as i32) << 16);
        Some(V3::new(
            axis(0),
            Fx::ratio(crate::underfall::bowl::DATUM, 100),
            axis(2),
        ))
    }

    fn breach_at(&mut self, at: V3, frame: u32) {
        self.opened = frame;
        for (i, x) in [at.x, at.z].into_iter().enumerate() {
            self.ends[i * 2] = x.raw() as u16;
            self.ends[i * 2 + 1] = (x.raw() >> 16) as u16;
        }
    }

    /// Everything it keeps, a word at a time, for the snapshot's hash.
    pub(crate) fn hash_into(&self, mut word: impl FnMut(u32)) {
        word(self.line as u32 | (self.held as u32) << 8);
        word(self.head as u32);
        word(self.passed);
        for g in self.gaps.chunks(4) {
            word(g.iter().fold(0, |w, &b| w << 8 | b as u32));
        }
        // Only where there is one, so a line without hashes as it did.
        if self.holes[0] != 0 || self.breach().is_some() {
            word(self.opened);
            for (h, e) in self.holes.into_iter().zip(self.ends) {
                word(h as u32 | (e as u32) << 16);
            }
            word(self.out as u32);
        }
    }

    /// How far along its line the head is, in metres.
    pub fn head(&self) -> Fx {
        Fx::from_raw(self.head)
    }

    /// Does it break the map's upper land or the lower?
    pub fn upper(&self) -> bool {
        self.the_line().is_some_and(|l| l.upper)
    }

    /// The last step's number the head has passed, or -1.
    fn steps(&self) -> i64 {
        (self.head as i64).div_euclid(STEP)
    }

    /// The head a frame on: `frame` is the frame being made. **It is where
    /// `led` is**, if something is under the ground to lead it, and else goes
    /// at the line's own pace. Never back: ground is broken once.
    pub fn advance(&mut self, frame: u32, led: Option<Fx>) {
        let Some(line) = self.the_line() else {
            return;
        };
        if self.held {
            return;
        }
        let end = STEP * line.laid().count() as i64;
        let was = self.steps();
        let on = cm(line.speed) * crate::DT.raw() as i64 / ONE;
        let to = match led {
            Some(at) => (at.raw() as i64).max(self.head as i64),
            None => self.head as i64 + on,
        };
        self.head = to.min(end) as i32;
        for k in (was + 1).max(0)..=self.steps() {
            self.gaps[k as usize % RING] = frame.wrapping_sub(self.passed).min(255) as u8;
            self.passed = frame;
        }
    }

    /// **What it is under is out of the ground** `at` metres along, on
    /// `frame`. The first frame of that is a hole there, for good, once for
    /// one place; and every frame after, till it goes under ([`Heave::shut`]),
    /// the hole is dragged along to wherever it has got to.
    pub fn open(&mut self, at: Fx, frame: u32) {
        let kept = (at.raw() as i64 * HOLE_UNIT / ONE + 1).clamp(1, u16::MAX as i64) as u16;
        let n = self.holes.iter().take_while(|&&h| h != 0).count();
        if self.out && n > 0 {
            self.ends[n - 1] = self.ends[n - 1].max(kept);
            return;
        }
        // One that comes up beside its last comes up out of the ground that is
        // open already.
        let apart = (2 * t::heave_hole_wide().raw() as i64 * HOLE_UNIT / ONE) as u16;
        if n == HOLES || n > 0 && kept.abs_diff(self.ends[n - 1]) < apart {
            return;
        }
        self.holes[n] = kept;
        self.ends[n] = kept;
        self.opened = frame;
        self.out = true;
    }

    /// It is under the ground again: where it comes up next is a new hole.
    pub fn shut(&mut self) {
        self.out = false;
    }

    /// Could this be `before`, later on: the same line, with every hole it had
    /// where it was and dragged no less far?
    pub fn comes_of(&self, before: &Heave) -> bool {
        let had = before.holes();
        self.line == before.line
            && (before.breach().is_none()
                || (before.breach() == self.breach() && before.ends == self.ends))
            && (self.holes() == had || self.holes() == had + 1)
            && self.holes[..had] == before.holes[..had]
            && (0..had).all(|i| self.ends[i] >= before.ends[i])
            && (0..had.saturating_sub(1)).all(|i| self.ends[i] == before.ends[i])
    }

    /// **The end of the slot that was dug since `before`**, if one was: its
    /// middle on the map, and how far round it the ground has changed.
    pub fn dug_since(&self, before: &Heave) -> Option<(Fx, Fx, Fx)> {
        let n = self.holes().checked_sub(1)?;
        let from = match before.ends[n] {
            0 => self.holes[n],
            e => e,
        };
        if self.ends[n] == from {
            return None;
        }
        // It changes from its new end back over the ramp the old one had, no
        // further back than the hole.
        let first = (place_of(from) - knob(t::heave_slot_ramp())).max(place_of(self.holes[n]));
        let half = (place_of(self.ends[n]) - first) / 2;
        let (x, z) = point_at(self.the_line()?.laid(), first + half);
        let reach = half + knob(t::heave_slot_wide()) + RIM;
        let fx = |v: i64| Fx::from_raw(v as i32);
        Some((fx(x), fx(z), fx(reach)))
    }

    /// **The slot from a hole to where it was dragged to**, at a map point.
    /// Its floor comes up to the ground over a ramp at its end, which is
    /// where what drags it is: so it is dug behind it, by nothing but how far
    /// it has come, and wherever it is left it is walked out of. At the hole
    /// it comes down out of the hole's own side.
    fn slot(&self, laid: &Laid, i: usize, px: i64, pz: i64) -> Bowl {
        let (from, to) = (place_of(self.holes[i]), place_of(self.ends[i]));
        let wide = knob(t::heave_slot_wide()).max(ONE);
        if to <= from {
            return Bowl::NONE;
        }
        let Some(at) = laid.between(px, pz, wide + RIM, (from, to)) else {
            return Bowl::NONE;
        };
        let ramp = knob(t::heave_slot_ramp()).max(ONE);
        let share = mul(
            eased((to - at.s) * ONE / ramp),
            eased((at.s - from) * ONE / ramp),
        );
        Bowl::round(at.d, wide, knob(t::heave_slot_deep())).by(share)
    }

    /// Is a hole still opening on frame `now`?
    pub fn opening(&self, now: u32) -> bool {
        self.holes[0] != 0 && now.wrapping_sub(self.opened) <= t::heave_hole_frames().max(1) as u32
    }

    /// A frame by which every hole there is has long been open.
    pub fn long_after(&self) -> u32 {
        self.opened.wrapping_add(1 << 16)
    }

    /// How many holes there are.
    pub fn holes(&self) -> usize {
        self.holes.iter().take_while(|&&h| h != 0).count()
    }

    /// The last hole that opened: its middle on the map, and how far out it
    /// changes the ground.
    pub fn last_hole(&self) -> Option<(Fx, Fx, Fx)> {
        let kept = self.holes[self.holes().checked_sub(1)?];
        let (x, z) = hole_middle(self.the_line()?.laid(), kept);
        let fx = |v: i64| Fx::from_raw(v as i32);
        Some((fx(x), fx(z), t::heave_hole_wide().add(fx(RIM))))
    }

    /// **How a hole changes the ground at a map point**, if one is near: how
    /// much of a plate's own lift is left there, and how far up or down the
    /// hole itself puts it. A bowl with sides that are walked, the earth of
    /// it heaped in a low rim.
    pub fn hole_at(&self, now: u32, x: Fx, z: Fx) -> Option<Dug> {
        if self.holes[0] == 0 {
            return None;
        }
        let laid = self.the_line()?.laid();
        let (px, pz) = (x.raw() as i64, z.raw() as i64);
        let wide = knob(t::heave_hole_wide()).max(ONE);
        let n = self.holes();
        (0..n)
            .map(|i| {
                let (cx, cz) = hole_middle(laid, self.holes[i]);
                let (dx, dz) = (px - cx, pz - cz);
                let hole = if dx.abs().max(dz.abs()) >= wide + RIM {
                    Bowl::NONE
                } else {
                    let share = if i + 1 < n {
                        ONE
                    } else {
                        let over = (t::heave_hole_frames() as i64).max(1);
                        eased((now.wrapping_sub(self.opened) as i64).min(over) * ONE / over)
                    };
                    let d = (dx * dx + dz * dz).isqrt();
                    Bowl::round(d, wide, knob(t::heave_hole_deep())).by(share)
                };
                hole.and(self.slot(laid, i, px, pz))
            })
            .find(|b| *b != Bowl::NONE)
            .map(|b| Dug {
                keeps: Fx::from_raw((ONE - b.gone) as i32),
                by: Fx::from_raw((mul(b.rim, knob(t::heave_hole_rim())) - b.deep) as i32),
            })
    }

    /// **Frames since a plate that begins at `s` along the line began**, on
    /// frame `now`; none if it has not.
    fn since(&self, s: i64, now: u32) -> Option<i64> {
        let n = self.steps();
        // The step `s` is in: it ends at `6k`.
        let k = ((s + STEP - 1) / STEP).max(1);
        if k > n {
            return None;
        }
        if n - k >= RING as i64 {
            // Longer ago than is kept: long settled.
            return Some(i32::MAX as i64);
        }
        let ago: i64 = (k + 1..=n)
            .map(|j| self.gaps[j as usize % RING] as i64)
            .sum();
        // The pace of its own step, played again: a step that took longer
        // than a rise (the head had stopped in it) is played at a rise's.
        let took = (self.gaps[k as usize % RING] as i64).min(t::heave_rise_frames() as i64);
        let into = (s - STEP * (k - 1)).clamp(0, STEP);
        // Signed: asked about a frame before the last step was passed, as
        // "a frame ago" is, it is less than nothing and not an age.
        let since = now.wrapping_sub(self.passed) as i32 as i64 + ago - took * into / STEP;
        (since >= 0).then_some(since)
    }
}

// ---------------------------------------------------------------------------
// The motion
// ---------------------------------------------------------------------------

/// The share of a plate's lift that is left `s` along the line: one, but at a
/// crossing nearly nothing, eased back beyond it.
fn level_at(line: &Line, s: i64) -> i64 {
    let flat = t::heave_cross_flat().raw() as i64;
    let ease = (t::heave_cross_ease().raw() as i64).max(1);
    let out = line
        .crossings
        .iter()
        .map(|c| ((s - cm(c.at)).abs() - cm(c.half)) * ONE / ease)
        .min()
        .unwrap_or(ONE);
    flat + mul(ONE - flat, eased(out))
}

/// **A plate that has begun to move**, as the frame finds it. Its ground is a
/// function of (x, z) over the whole plane, so a slope can be asked of the
/// plate under a body past the plate's own edge.
#[derive(Clone, Copy)]
pub struct Moving {
    pulse: bool,
    line: &'static Line,
    c: (i64, i64),
    id: u32,
    at: Off,
    since: i64,
}

impl Moving {
    /// Has it come to rest for good: risen, settled and its crown opened?
    pub fn settled(&self) -> bool {
        if self.pulse {
            return false;
        }
        let rest = (t::heave_rise_frames() as i64 + t::heave_settle_frames() as i64)
            .max(t::heave_open_after() as i64 + t::heave_open_frames() as i64);
        self.since >= rest
    }

    /// Which plate: two points with one id are on one rigid piece.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// How high this plate's plane stands over the ground at a map point.
    pub fn at(&self, x: Fx, z: Fx) -> Fx {
        let (x, z) = (x.raw() as i64, z.raw() as i64);
        let knob = |v: Fx| v.raw() as i64;
        let at = &self.at;
        let frames = |f: u16| (f as i64).max(1);
        // Up as the head comes, over a little, and down to what stays.
        let rise_frames = frames(t::heave_rise_frames());
        let rise = eased(self.since.min(rise_frames) * ONE / rise_frames);
        let settle = frames(t::heave_settle_frames());
        let sinks = ((self.since - rise_frames).clamp(0, settle)) * ONE / settle;
        let share = rise - mul(mul(sinks, ONE - knob(t::heave_stays())), rise);
        // One rigid plate: raised by the bow at its middle, tilted as the bow
        // is there, and knocked about a little by itself once it has broken.
        let k = at.d * ONE / at.wide;
        let bump = {
            let q = ONE - mul(k, k);
            mul(q, q)
        };
        let mut up = mul(share, mul(at.high, bump));
        let mut tilt = mul(share, slope(k, at.high, at.wide));
        // The back's first pass rolls the bank without breaking the crown.
        // The plate rises and comes fully to rest before the second pass.
        if self.pulse {
            let half = pit::PULSE_FRAMES / 2;
            let rise = eased((half - (self.since - half).abs()).clamp(0, half) * ONE / half);
            let across = mul(x - self.c.0, at.across.0) + mul(z - self.c.1, at.across.1);
            let y = mul(at.high, bump) + mul(slope(k, at.high, at.wide), across * at.side);
            return Fx::from_raw((mul(rise, y) / 4) as i32);
        }
        // **Split along the crown**: once it has stood, the bow opens like a
        // pair of doors. A plate by the crown is stood on its outer edge, its
        // inner one up; on the crown itself there is nothing left to stand on
        // and it drops in.
        let open = {
            let after = self.since.min(u16::MAX as i64) - t::heave_open_after() as i64;
            let over = frames(t::heave_open_frames());
            eased(after.clamp(0, over) * ONE / over)
        };
        let gap = knob(t::heave_crown_gap());
        let door = knob(t::heave_door_reach()).max(gap + 1);
        if k < gap {
            up -= mul(open, mul(at.high, knob(t::heave_crown_drop())));
            tilt -= mul(open, tilt);
        } else if k < door {
            let near = ONE - (k - gap) * ONE / (door - gap);
            tilt = mul(tilt, ONE + mul(open, knob(t::heave_door_steepen())));
            tilt -= mul(mul(open, near), knob(t::heave_door_tilt()));
            up += mul(mul(open, near), knob(t::heave_door_lift()));
        }
        // Outward from the line, so both halves tilt as the bow does.
        let (ox, oz) = (x - self.c.0, z - self.c.1);
        let far = (mul(ox, at.across.0) + mul(oz, at.across.1)) * at.side;
        up += mul(tilt, far);
        let knock = |bits: u32| (bits & 0xff) as i64 * 257 - ONE / 2;
        up += mul(share, mul(knock(self.id), knob(t::heave_knock())));
        let lean = knob(t::heave_tilt());
        up += mul(share, mul(mul(knock(self.id >> 8), lean), ox));
        up += mul(share, mul(mul(knock(self.id >> 16), lean), oz));
        // As it settles, a crossing goes flat. How far along the line this
        // point is: the middle's, and on along the line's way here.
        let along = at.s + mul(ox, at.across.1) - mul(oz, at.across.0);
        up -= mul(up, mul(sinks, ONE - level_at(self.line, along)));
        Fx::from_raw(up as i32)
    }
}

impl Heave {
    /// Is a map point anywhere the line can move?
    pub fn near(&self, x: Fx, z: Fx) -> bool {
        self.the_line()
            .is_some_and(|l| l.laid().near(x.raw() as i64, z.raw() as i64))
    }

    /// **The plate under a map point, if it has begun to move** by frame
    /// `now`.
    pub fn under(&self, now: u32, x: Fx, z: Fx) -> Option<Moving> {
        let line = self.the_line()?;
        let laid = line.laid();
        let (px, pz) = (x.raw() as i64, z.raw() as i64);
        if !laid.near(px, pz) || (self.line == BODY_LINE && crate::atlas::underfall().in_hole(x, z))
        {
            return None;
        }
        let plate = plate_under(self.line, laid, px, pz);
        let stand = plate.stands?;
        let pulse = self.line == PIT_LINE && self.head < 0;
        Some(Moving {
            pulse,
            line,
            c: plate.c,
            id: plate.id,
            at: stand.at,
            since: if pulse {
                self.pulse_age(stand.from)?
            } else {
                self.since(stand.from, now)?
            },
        })
    }

    /// How high the broken ground stands at a map point.
    pub fn lift(&self, now: u32, x: Fx, z: Fx) -> Fx {
        let lift = self.under(now, x, z).map_or(Fx::ZERO, |m| m.at(x, z));
        self.hole_at(now, x, z).map_or(lift, |hole| hole.over(lift))
    }
}

// ---------------------------------------------------------------------------
// What a drawing asks
// ---------------------------------------------------------------------------

/// The side of a small cell's square, on the map. A cell is the ground nearest
/// the site in its square, and a plate is a union of cells.
pub fn small_side() -> Fx {
    Fx::from_raw(SIZES[0] as i32)
}

/// Where the site of small cell (`ix`, `iz`) is, on the map: (x, z).
pub fn small_site(ix: i32, iz: i32) -> (Fx, Fx) {
    let (x, z) = site(ix as i64, iz as i64, 0);
    (Fx::from_raw(x as i32), Fx::from_raw(z as i32))
}

/// Which small cell a map point is in.
pub fn small_square(x: Fx, z: Fx) -> (i32, i32) {
    let ((ix, iz), _) = nearest(x.raw() as i64, z.raw() as i64, 0);
    (ix as i32, iz as i32)
}

/// **A small cell the line will move**: the plate it is part of
/// ([`Moving::id`]) and how far along the line that plate's middle is.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub plate: u32,
    pub along: Fx,
}

/// Small cell (`ix`, `iz`)'s part in line `line`: none if it never moves.
pub fn cell(line: u8, ix: i32, iz: i32) -> Option<Piece> {
    let laid = LINES[line as usize - 1].laid();
    let (x, z) = site(ix as i64, iz as i64, 0);
    if !laid.near(x, z) {
        return None;
    }
    let plate = plate_under(line, laid, x, z);
    plate.stands.map(|s| Piece {
        plate: plate.id,
        along: Fx::from_raw(s.at.s as i32),
    })
}

/// A box on the map round everything line `line` can move: lowest x and z,
/// highest x and z.
pub fn extent(line: u8) -> ((Fx, Fx), (Fx, Fx)) {
    let laid = LINES[line as usize - 1].laid();
    let fx = |v: i64| Fx::from_raw(v as i32);
    let b = laid
        .boxes
        .iter()
        .fold((i64::MAX, i64::MIN, i64::MAX, i64::MIN), |a, b| {
            (a.0.min(b.0), a.1.max(b.1), a.2.min(b.2), a.3.max(b.3))
        });
    ((fx(b.0), fx(b.2)), (fx(b.1), fx(b.3)))
}

/// A knob in the wide numbers this is worked out in.
fn knob(v: Fx) -> i64 {
    v.raw() as i64
}

/// How far along the line a hole's kept place is.
fn place_of(kept: u16) -> i64 {
    (kept as i64 - 1) * ONE / HOLE_UNIT
}

/// **What is dug at a point**: how deep, how much of a rim there is, and how
/// much of a plate's lift is gone.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Bowl {
    deep: i64,
    rim: i64,
    gone: i64,
}

impl Bowl {
    const NONE: Bowl = Bowl {
        deep: 0,
        rim: 0,
        gone: 0,
    };

    /// `d` from the middle of one `wide` across its half and `deep`: sides
    /// that are walked, the earth of it heaped in a low rim.
    fn round(d: i64, wide: i64, deep: i64) -> Bowl {
        let out = wide + RIM;
        if d >= out {
            return Bowl::NONE;
        }
        // Nought at the bowl's edge, one half way out over the rim, and
        // nought again.
        let r = ((d - wide / 2) * ONE / (out - wide / 2)).clamp(0, ONE);
        Bowl {
            deep: mul(eased((wide - d) * ONE / wide), deep),
            rim: 4 * mul(r, ONE - r),
            gone: eased((wide + WIPES - d) * ONE / (2 * WIPES)),
        }
    }

    /// So much of it.
    fn by(self, share: i64) -> Bowl {
        Bowl {
            deep: mul(self.deep, share),
            rim: mul(self.rim, share),
            gone: mul(self.gone, share),
        }
    }

    /// Two that run into each other: the deeper, and no rim of the one across
    /// the other.
    fn and(self, other: Bowl) -> Bowl {
        Bowl {
            deep: self.deep.max(other.deep),
            rim: mul(self.rim, ONE - other.gone).max(mul(other.rim, ONE - self.gone)),
            gone: self.gone.max(other.gone),
        }
    }
}

/// Where a hole's middle is, on the map, from its place as it is kept.
fn hole_middle(laid: &Laid, kept: u16) -> (i64, i64) {
    point_at(laid, place_of(kept))
}

/// The line's point `s` along it, on the map.
fn point_at(laid: &Laid, s: i64) -> (i64, i64) {
    let k = ((s / STEP) as usize).min(laid.count() - 1);
    let (a, b) = (&laid.steps[k], &laid.steps[k + 1]);
    let along = s - STEP * k as i64;
    (
        a.x + (b.x - a.x) * along / STEP,
        a.z + (b.z - a.z) * along / STEP,
    )
}

/// How far out past a hole its rim reaches, and either side of its edge how
/// far a plate's lift takes to be gone.
const RIM: i64 = ONE * 7 / 2;
const WIPES: i64 = ONE * 3 / 2;

/// What a hole does to the ground at a point ([`Heave::hole_at`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dug {
    /// The share of a plate's lift that is left.
    pub keeps: Fx,
    /// Up or down from there, metres.
    pub by: Fx,
}

impl Dug {
    /// No hole there.
    pub const NONE: Dug = Dug {
        keeps: Fx::ONE,
        by: Fx::ZERO,
    };

    /// The ground's lift, where a plate would have it at `lift`.
    pub fn over(self, lift: Fx) -> Fx {
        lift.mul(self.keeps).add(self.by)
    }
}

/// How long a line is, in metres, as laid.
pub fn length(line: u8) -> Fx {
    Fx::from_raw((STEP * LINES[line as usize - 1].laid().count() as i64) as i32)
}

/// Where a line's crossings are, in centimetres along it.
pub fn crossings(line: u8) -> &'static [Crossing] {
    LINES[line as usize - 1].crossings
}

/// **A line's point `s` metres along it**, on the map, and the unit vector
/// along it there.
pub fn along(line: u8, s: Fx) -> (V3, V3) {
    let laid = LINES[line as usize - 1].laid();
    let s = (s.raw() as i64).clamp(0, STEP * laid.count() as i64 - 1);
    let (i, at) = ((s / STEP) as usize, s % STEP);
    let (a, b) = (&laid.steps[i], &laid.steps[i + 1]);
    let fx = |v: i64| Fx::from_raw(v as i32);
    let (dx, dz) = ((b.x - a.x) / 6, (b.z - a.z) / 6);
    (
        V3::new(fx(a.x + mul(dx, at)), Fx::ZERO, fx(a.z + mul(dz, at))),
        V3::new(fx(dx), Fx::ZERO, fx(dz)),
    )
}

// ---------------------------------------------------------------------------
// In the world
// ---------------------------------------------------------------------------

/// **Does a thing on the ground go with it** (the one rule): a thing whose
/// height is within `tol` of the floor a frame ago is moved by what that floor
/// has moved since. Nothing that does not stand on a plate is touched.
fn ride(was: &Terrain, now: &Terrain, at: &mut V3, tol: Fx) -> Option<Fx> {
    if !now.breaks_at(*at) {
        return None;
    }
    let under = was.relief_at(*at);
    if at.y.sub(under).abs().raw() > tol.raw() {
        return None;
    }
    let rose = now.relief_at(*at).sub(under);
    at.y = at.y.add(rose);
    Some(rose)
}

/// **The speed a rider leaves a plate with**, where the plate under `at` has
/// begun to stop rising harder than `tuning::heave_throw_brake` on this
/// frame: `tuning::heave_throw_share` of the speed it had, and no more than
/// `tuning::heave_throw_most`.
///
/// **On the one frame the braking crosses the knob**, so once a rise, with
/// nothing kept: a plate's rise slows harder the later it is. Settling is
/// downward, and throws nobody. The frames before are the plate's own motion
/// asked for again, never an older record read at an older frame.
fn thrown(now: &Terrain, at: V3) -> Option<Fx> {
    let plate = now.plate_at(at)?;
    let origin = now.origin();
    let (x, z) = (at.x.add(origin.x), at.z.add(origin.z));
    let lift = |back: i64| {
        if plate.since < back {
            return 0;
        }
        let then = Moving {
            since: plate.since - back,
            ..plate
        };
        then.at(x, z).raw() as i64
    };
    let knob = t::heave_throw_brake().raw() as i64;
    // Metres a second every second, from how a frame's rise falls short of
    // the one before.
    let hz = crate::TICK_HZ as i64;
    let braking = |before: i64, after: i64| (before - after) * hz * hz;
    let (here, one, two) = (lift(0), lift(1), lift(2));
    let before = one - two;
    if before <= 0 || braking(before, here - one) <= knob {
        return None;
    }
    if braking(two - lift(3), before) > knob {
        return None;
    }
    let speed = mul(before * hz, t::heave_throw_share().raw() as i64)
        .min(t::heave_throw_most().raw() as i64);
    (speed > 0).then(|| Fx::from_raw(speed as i32))
}

impl World {
    /// **The head a frame on, and everything standing on a plate with it**:
    /// before anybody steps, so a body's own step starts on the ground where
    /// the frame has it. A body so carried is never off the ground, so it
    /// neither falls nor lands -- until the plate brakes under it and throws
    /// it ([`thrown`]).
    pub(crate) fn step_the_heave(&mut self) {
        let hit = self.roof_strike();
        if self.heave.line == 0 {
            if hit.is_some() || self.back_rises() {
                self.heave = Heave::begin(BODY_LINE, self.frame);
            } else if self.arena == crate::underfall::START
                && !self.cart.there
                && self.players[0].class == crate::Class::Recruit
            {
                self.heave = Heave::begin(PIT_LINE, self.frame);
            } else {
                return;
            }
        }
        if let Some(at) = hit {
            self.heave.breach_at(at, self.frame);
        }
        if self.heave.pit_quiet() {
            self.heave.advance(self.frame, None);
            return;
        }
        let was = self.terrain_on(self.frame.wrapping_sub(1));
        // The quarry's tail, if it is on this line, leads the ground over it,
        // and opens it where it breaks out.
        let tail = self
            .bred
            .live
            .iter()
            .find(|l| quarry::on_the_line(l).is_some_and(|(line, _)| line == self.heave.line));
        let led = tail.and_then(quarry::on_the_line).map(|(_, at)| at);
        self.heave.advance(self.frame, led);
        if let (Some(tail), Some(at)) = (tail, led)
            && quarry::breaks_out(tail)
        {
            self.heave.open(at, self.frame);
        } else {
            self.heave.shut();
        }
        let now = self.terrain();
        // The fighters first: one on a stone is found where the stone was.
        self.carry_the_fighters(&was, &now);
        self.carry_what_stands(&was, &now);
    }

    fn carry_the_fighters(&mut self, was: &Terrain, now: &Terrain) {
        let stones = stones::gather(&self.players);
        let skin = crate::arena::SKIN;
        for p in self.players.iter_mut().take(MAX_PLAYERS) {
            if p.ledge.is_some() {
                carry_the_hold(p, was, now);
                continue;
            }
            if !p.grounded || p.aboard() {
                continue;
            }
            // What carries them: the floor under their feet, or under a
            // stone they stand on.
            let mut base = p.pos;
            let on_stone = stones.iter().flatten().find(|s| {
                !s.aloft
                    && p.pos.y.sub(s.top()).abs().raw() <= skin.raw()
                    && V3::new(p.pos.x.sub(s.at.x), Fx::ZERO, p.pos.z.sub(s.at.z))
                        .flat_len()
                        .raw()
                        <= s.radius().add(t::body_radius()).raw()
            });
            if let Some(stone) = on_stone {
                base = stone.at;
            }
            // A clod, a log or a stump carries as the ground under its
            // middle does.
            let on_earth = was.scenery().iter().find(|s| {
                p.pos.y.sub(s.max.y).abs().raw() <= skin.raw()
                    && s.over(p.pos.x, p.pos.z, t::body_radius())
            });
            if let Some(s) = on_earth {
                let (x, z) = s.middle();
                let at = V3::new(x, s.max.y, z);
                base = V3::new(x, was.relief_at(at), z);
            }
            let from = base;
            let Some(rose) = ride(was, now, &mut base, skin) else {
                continue;
            };
            p.pos.y = p.pos.y.add(rose);
            p.fall_over = p.fall_over.add(rose);
            if p.health > 0
                && let Some(speed) = thrown(now, from)
            {
                // A launch like any other: the speed is set, and the feet
                // are off the floor.
                p.vel.y = speed;
                p.grounded = false;
                p.crouching = false;
            }
        }
    }

    /// **All that stands on the ground and is not a fighter.** What finds its
    /// own floor again each frame is carried too, so that none lags a frame
    /// or is left inside a plate that rose faster than it climbs.
    fn carry_what_stands(&mut self, was: &Terrain, now: &Terrain) {
        let skin = crate::arena::SKIN;
        let go = |at: &mut V3| {
            ride(was, now, at, skin);
        };
        for p in self.players.iter_mut() {
            match &mut p.mechanic {
                // Planted upright, however the ground under it tilts.
                Mechanic::Structures(slots) => {
                    for s in slots.iter_mut().flatten().filter(|s| !s.aloft) {
                        go(&mut s.at);
                    }
                }
                Mechanic::Blood(garden) => {
                    for s in garden.plants.iter_mut().flatten() {
                        go(&mut s.at);
                    }
                }
                Mechanic::Shield(Shield::Planted { pos, .. }) => go(pos),
                Mechanic::Shadow(shadow) => {
                    go(&mut shadow.pos);
                    if let Ghost::Casting { from, to, .. } = &mut shadow.doing {
                        go(from);
                        go(to);
                    }
                }
                Mechanic::Meter {
                    storm_at,
                    strike_at,
                    ..
                } => {
                    go(storm_at);
                    go(strike_at);
                }
                Mechanic::Shield(_) | Mechanic::Forms { .. } => {}
            }
        }
        for e in self.effects.iter_mut().flatten() {
            go(&mut e.pos);
            go(&mut e.home);
        }
        for patch in self.ground.iter_mut().filter(|p| p.live()) {
            go(&mut patch.at);
        }
        for lying in self.loose.iter_mut().flatten() {
            go(&mut lying.at);
        }
        for beast in self.monsters.iter_mut().flatten() {
            go(&mut beast.pos);
        }
        for c in self.critters.all.iter_mut() {
            if c.present() && !c.mounted() && !c.has(critter::flag::AIRBORNE) {
                go(&mut c.pos);
            }
        }
        let origin = self.map_origin();
        self.bred.ride(origin, |at, tol| {
            ride(was, now, at, tol);
        });
        hazard::ride(&mut self.lore, |at, tol| {
            ride(was, now, at, tol);
        });
    }
}

/// **A hold on a plate's edge goes with the plate**, up and down, and is let
/// go of, on to the ground if that has come up to meet the feet, when the edge
/// stops being one.
fn carry_the_hold(p: &mut Player, was: &Terrain, now: &Terrain) {
    let edge = p.ledge.edge;
    if !edge.of_a_plate() {
        return;
    }
    let rose = now.plate_rim(edge).sub(was.plate_rim(edge));
    let up = V3::new(Fx::ZERO, rose, Fx::ZERO);
    p.ledge.edge.at = edge.at.add(up);
    p.ledge.from = p.ledge.from.add(up);
    p.pos = p.pos.add(up);
    p.fall_over = p.fall_over.add(rose);
    // One climbing is committed to the top, wherever it goes.
    if p.ledge.grip != Grip::Climb && !now.plate_edge_holds(p.ledge.edge, t::ledge_depth()) {
        crate::state::let_go_of_the_ledge(p, false, now);
        let floor = now.relief_at(p.pos);
        if p.pos.y.raw() <= floor.raw() {
            p.pos.y = floor;
            p.vel = V3::ZERO;
            p.grounded = true;
        }
    }
}
