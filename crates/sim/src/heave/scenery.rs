//! **Thrown earth and trees that go over** (step 3 of
//! `docs/design/exploration/0046_ground_that_breaks.md`).
//!
//! Nothing here is in the snapshot. Where a clod flies, where it lies and when
//! a tree goes over are functions of the line, the knobs and a hash of the
//! place, worked out once into a table a thread; *when* is read from the
//! record ([`Heave`]), as a plate's is. So a clod's flight never changes once
//! it has left, whatever the burrower does next.
//!
//! **Heights here are over the still ground** at the same (x, z), as
//! [`Heave::lift`]'s are, and x and z are the map's.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use super::{Heave, LINES, ONE, STEP, cm, hash, mul, plate_under};
use crate::arena::{MAX_RAISED, Material, Solid, Terrain};
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::{Hit, MAX_PLAYERS, QUARRY, World};
use crate::tuning as t;

/// Clods to a step of line.
const PER_STEP: usize = 3;
/// The most clods and trees a line has.
pub const MAX_CLODS: usize = 192;
pub const MAX_TREES: usize = 32;
/// The most landed clods raised as solids at once.
pub const MAX_SOLID_CLODS: usize = 12;
/// How far from a living fighter earth and trees are raised.
const NEAR: i64 = 32 * ONE;
/// Map heights for the copse on the roof, clear of the pit below it.
const COPSE_MIN_Y: Fx = Fx::from_int(150);
const COPSE_PROBE_Y: Fx = Fx::from_int(500);
/// The pieces a log is made of.
pub const LOG_PIECES: usize = 3;
/// How far under the ground a clod's or a log's box goes: deeper than any
/// step between plates and a body, so nobody is ever pushed out underneath.
const ROOT: i64 = 5 * ONE;

/// **A tree of a line's**: map x and z, its height and its trunk's radius,
/// all in centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub x: i32,
    pub z: i32,
    pub high: i32,
    pub thick: i32,
}

/// A clod as the table keeps it. Metres in 16.16; `delay` and `flight` frames.
#[derive(Clone, Copy)]
struct Clod {
    /// How far along the line it is thrown from.
    s: i64,
    delay: i64,
    from: (i64, i64),
    vel: (i64, i64),
    /// Its middle as it leaves, over the still ground.
    y0: i64,
    up: i64,
    /// Across it, metres.
    size: i64,
    flight: i64,
    lies: (i64, i64),
    seed: u32,
}

#[derive(Clone, Copy)]
struct Stands {
    x: i64,
    z: i64,
    high: i64,
    thick: i64,
    /// How far along the line the plate it stands on begins, the frames after
    /// that it goes over, and the flat way it falls. None if it never does.
    falls: Option<(i64, i64, (i64, i64))>,
}

const NO_CLOD: Clod = Clod {
    s: 0,
    delay: 0,
    from: (0, 0),
    vel: (0, 0),
    y0: 0,
    up: 0,
    size: 0,
    flight: 0,
    lies: (0, 0),
    seed: 0,
};

const NO_TREE: Stands = Stands {
    x: 0,
    z: 0,
    high: 0,
    thick: 0,
    falls: None,
};

struct Table {
    /// The line, the Oven's edit count and whether it was made bare.
    of: Option<(u8, u32, bool)>,
    clods: usize,
    trees: usize,
    clod: [Clod; MAX_CLODS],
    tree: [Stands; MAX_TREES],
}

/// What the solids kept were made from: all they are a function of.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    heave: Heave,
    now: u32,
    edits: u32,
    bare: bool,
    origin: V3,
    atlas: usize,
}

const UNMADE: u8 = u8::MAX;

/// **The solids already worked out on a frame**: the ground is asked for many
/// times a frame, and where a clod is does not change between them. Only a
/// memory: which are raised is chosen afresh each time.
struct Made {
    key: Option<Key>,
    count: [u8; MAX_TREES + MAX_CLODS],
    solid: [[Solid; LOG_PIECES]; MAX_TREES + MAX_CLODS],
    /// Where the fighters were when the list below was last chosen.
    seats: Option<Seats>,
    wanted: usize,
    list: [Want; MAX_CLODS + MAX_TREES],
}

// Only ever written into a thread's memory, which is where its size is.
#[allow(clippy::large_const_arrays)]
const NOT_MADE: Made = Made {
    key: None,
    count: [UNMADE; MAX_TREES + MAX_CLODS],
    solid: [[Solid::new(V3::ZERO, V3::ZERO); LOG_PIECES]; MAX_TREES + MAX_CLODS],
    seats: None,
    wanted: 0,
    list: [(0, 0, false); MAX_CLODS + MAX_TREES],
};

#[allow(clippy::large_const_arrays)]
const NO_TABLE: Table = Table {
    of: None,
    clods: 0,
    trees: 0,
    clod: [NO_CLOD; MAX_CLODS],
    tree: [NO_TREE; MAX_TREES],
};

thread_local! {
    static MADE: RefCell<[Made; 2]> = const { RefCell::new([NOT_MADE, NOT_MADE]) };
    static BARE: Cell<bool> = const { Cell::new(false) };
    static TABLE: RefCell<Table> = const { RefCell::new(NO_TABLE) };
}

/// The table of each line as it was first loaded, for every thread.
static LOADED: [OnceLock<Table>; LINES.len()] = [const { OnceLock::new() }; LINES.len()];

/// Read the table of line `line`: the one loaded, unless the Oven has moved
/// since or the ground is asked for bare, and then this thread's own, made
/// again if it is not of these.
fn with<R>(line: u8, read: impl FnOnce(&Table) -> R) -> R {
    let of = (line, crate::oven::edits(), BARE.get());
    if let Some(table) = LOADED[line as usize - 1].get()
        && table.of == Some(of)
    {
        return read(table);
    }
    TABLE.with(|cell| {
        if cell.borrow().of != Some(of) {
            crate::lazy::note();
            make(&mut cell.borrow_mut(), line);
            cell.borrow_mut().of = Some(of);
        }
        read(&cell.borrow())
    })
}

/// **The ground alone**, on this thread: nothing thrown and no trees. For a
/// test of the plates themselves.
#[doc(hidden)]
pub fn bare(on: bool) {
    BARE.set(on);
}

/// Make the table now, so that no frame has to.
pub(crate) fn warm(line: u8) {
    crate::lazy::table(&LOADED[line as usize - 1], || {
        let mut table = NO_TABLE;
        make(&mut table, line);
        table.of = Some((line, crate::oven::edits(), BARE.get()));
        table
    });
}

/// Metres a second of the line's head.
fn pace(line: u8) -> i64 {
    cm(LINES[line as usize - 1].speed).max(ONE)
}

/// The frames the head takes over `metres` of line.
fn frames_over(line: u8, metres: i64) -> i64 {
    metres * crate::TICK_HZ as i64 / pace(line)
}

/// A share of nought to one from the eight bits of `h` at `at`.
fn share(h: u32, at: u32) -> i64 {
    ((h >> at) & 0xff) as i64 * 257
}

/// The height of the plate under (x, z), `since` frames after it began.
fn lift_at(line: u8, x: i64, z: i64, since: i64) -> i64 {
    let l = &LINES[line as usize - 1];
    let plate = plate_under(line, l.laid(), x, z);
    let Some(stand) = plate.stands else {
        return 0;
    };
    if since < 0 {
        return 0;
    }
    let m = super::Moving {
        pulse: false,
        line: l,
        c: plate.c,
        id: plate.id,
        at: stand.at,
        since,
    };
    m.at(Fx::from_raw(x as i32), Fx::from_raw(z as i32)).raw() as i64
}

/// How far along the line the plate under (x, z) begins, if it moves.
fn begins(line: u8, x: i64, z: i64) -> Option<i64> {
    let l = &LINES[line as usize - 1];
    plate_under(line, l.laid(), x, z).stands.map(|s| s.from)
}

fn root(v: i64) -> i64 {
    (v.max(0) << 16).isqrt()
}

fn make(table: &mut Table, line: u8) {
    let l = &LINES[line as usize - 1];
    let laid = l.laid();
    table.trees = 0;
    table.clods = 0;
    if BARE.get() {
        return;
    }
    for tree in l.trees.iter().take(MAX_TREES) {
        table.tree[table.trees] = stand_tree(line, tree);
        table.trees += 1;
    }
    let hz = crate::TICK_HZ as i64;
    let knob = |v: Fx| v.raw() as i64;
    let (most_up, most_out, most_back) = (
        knob(t::heave_clod_up()),
        knob(t::heave_clod_out()),
        knob(t::heave_clod_back()),
    );
    let gravity = knob(t::heave_clod_gravity()).max(ONE);
    let (small, big) = (knob(t::heave_clod_small()), knob(t::heave_clod_big()));
    let sink = knob(t::heave_clod_sink());
    for k in 0..laid.count() {
        for j in 0..PER_STEP {
            if table.clods == MAX_CLODS {
                return;
            }
            let h = hash(k as i64, j as i64, 7);
            let h2 = hash(k as i64, j as i64, 8);
            let s = STEP * k as i64 + mul(STEP, share(h, 0));
            if in_a_crossing(line, s, ONE) {
                continue;
            }
            let (at, way) = super::along(line, Fx::from_raw(s as i32));
            let (dx, dz) = (way.x.raw() as i64, way.z.raw() as i64);
            let side = if h >> 31 == 0 { 1 } else { -1 };
            // From the crown, a little to the side it is thrown to.
            let off = ONE + share(h, 8);
            let from = (
                at.x.raw() as i64 - mul(dz, off) * side,
                at.z.raw() as i64 + mul(dx, off) * side,
            );
            let up = most_up / 2 + mul(most_up / 2, share(h, 16));
            let out = (most_out / 2 + mul(most_out / 2, share(h2, 0))) * side;
            let back = -mul(most_back, share(h2, 8));
            let vel = (mul(-dz, out) + mul(dx, back), mul(dx, out) + mul(dz, back));
            // Small ones more often than great ones.
            let q = share(h2, 16);
            let size = small + mul((big - small).max(0), mul(q, q) / 2 + q / 2);
            let delay = t::heave_open_after() as i64 + (h2 >> 24) as i64 % 24;
            // Up with the crown as the plate there stands when it leaves.
            let here = begins(line, from.0, from.1).unwrap_or(s);
            let then = delay + frames_over(line, s - here);
            let y0 = lift_at(line, from.0, from.1, then) + size / 2;
            // Down on the ground as it will be, in two goes.
            let (mut lies, mut down, mut flight) = (from, 0, 0);
            for _ in 0..2 {
                let rest = down + size / 2 - mul(size, sink);
                let drop = (y0 - rest).max(0);
                let air = (up + root(mul(up, up) + 2 * mul(gravity, drop))) * ONE / gravity;
                flight = (air * hz) >> 16;
                lies = (from.0 + mul(vel.0, air), from.1 + mul(vel.1, air));
                let there = begins(line, lies.0, lies.1).unwrap_or(s);
                down = lift_at(
                    line,
                    lies.0,
                    lies.1,
                    delay + flight + frames_over(line, s - there),
                );
            }
            // Never on a way across.
            let across = laid
                .off(lies.0, lies.1, laid.widest + super::FAMILY)
                .is_some_and(|o| in_a_crossing(line, o.s, size + ONE / 2));
            if across {
                continue;
            }
            // Nor into a tree.
            let treed = table.tree[..table.trees]
                .iter()
                .any(|tr| (tr.x - lies.0).abs() < size + ONE && (tr.z - lies.1).abs() < size + ONE);
            if treed {
                continue;
            }
            table.clod[table.clods] = Clod {
                s,
                delay,
                from,
                vel,
                y0,
                up,
                size,
                flight: flight.max(1),
                lies,
                seed: hash(k as i64, j as i64, 9),
            };
            table.clods += 1;
        }
    }
}

/// Is `s` metres along within a crossing, grown by `pad`?
fn in_a_crossing(line: u8, s: i64, pad: i64) -> bool {
    LINES[line as usize - 1]
        .crossings
        .iter()
        .any(|c| (s - cm(c.at)).abs() < cm(c.half) + pad)
}

/// A tree on its plate, and the frame the plate first leans past the knob.
fn stand_tree(line: u8, tree: &Tree) -> Stands {
    let (x, z) = (cm(tree.x), cm(tree.z));
    let mut out = Stands {
        x,
        z,
        high: cm(tree.high),
        thick: cm(tree.thick),
        falls: None,
    };
    let Some(from) = begins(line, x, z) else {
        return out;
    };
    let rest = (t::heave_rise_frames() as i64 + t::heave_settle_frames() as i64)
        .max(t::heave_open_after() as i64 + t::heave_open_frames() as i64);
    let most = t::heave_tree_tilt().raw() as i64;
    let half = ONE / 2;
    for since in 0..=rest {
        // The same plate either side of the foot: its own plane's slope.
        let l = &LINES[line as usize - 1];
        let plate = plate_under(line, l.laid(), x, z);
        let Some(stand) = plate.stands else {
            break;
        };
        let m = super::Moving {
            pulse: false,
            line: l,
            c: plate.c,
            id: plate.id,
            at: stand.at,
            since,
        };
        let h = |dx: i64, dz: i64| {
            m.at(Fx::from_raw((x + dx) as i32), Fx::from_raw((z + dz) as i32))
                .raw() as i64
        };
        let (gx, gz) = (h(half, 0) - h(-half, 0), h(0, half) - h(0, -half));
        let steep = (gx * gx + gz * gz).isqrt();
        if steep > most {
            // The way the plate leans: down it.
            out.falls = Some((from, since, (-gx * ONE / steep, -gz * ONE / steep)));
            break;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// On a frame
// ---------------------------------------------------------------------------

/// **A clod on a frame.** `at` is its middle: map x, height over the still
/// ground, map z.
#[derive(Clone, Copy, Debug)]
pub struct Lump {
    pub at: V3,
    /// Across it.
    pub size: Fx,
    /// Great enough to be a thing to stand on once it is down.
    pub solid: bool,
    /// Frames since it left.
    pub age: i32,
    /// Frames it flies.
    pub flight: i32,
    /// The flat speed it left with, metres a second.
    pub vel: V3,
    pub seed: u32,
}

impl Lump {
    pub fn landed(&self) -> bool {
        self.age >= self.flight
    }
}

fn fx(v: i64) -> Fx {
    Fx::from_raw(v.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}

impl Heave {
    /// Frames since a thing that leaves `delay` after the plate `s` along the
    /// line begins left, if it has.
    fn gone(&self, s: i64, delay: i64, now: u32) -> Option<i64> {
        let age = self.since(s, now)? - delay;
        (age >= 0).then_some(age)
    }

    fn lump(&self, c: &Clod, now: u32) -> Option<Lump> {
        let age = self.gone(c.s, c.delay, now)?;
        let ground = |x: i64, z: i64| self.lift(now, fx(x), fx(z)).raw() as i64;
        let seated = |x: i64, z: i64| {
            ground(x, z) + c.size / 2 - mul(c.size, t::heave_clod_sink().raw() as i64)
        };
        let (x, z, y) = if age >= c.flight {
            (c.lies.0, c.lies.1, seated(c.lies.0, c.lies.1))
        } else {
            let secs = age * ONE / crate::TICK_HZ as i64;
            let (x, z) = (c.from.0 + mul(c.vel.0, secs), c.from.1 + mul(c.vel.1, secs));
            let g = t::heave_clod_gravity().raw() as i64;
            let y = c.y0 + mul(c.up, secs) - mul(g, mul(secs, secs)) / 2;
            (x, z, y.max(seated(x, z)))
        };
        Some(Lump {
            at: V3::new(fx(x), fx(y), fx(z)),
            size: fx(c.size),
            solid: c.size >= t::heave_clod_solid().raw() as i64,
            age: age.min(i32::MAX as i64) as i32,
            flight: c.flight as i32,
            vel: V3::new(fx(c.vel.0), Fx::ZERO, fx(c.vel.1)),
            seed: c.seed,
        })
    }

    /// How many clods the line has to throw.
    pub fn clods(&self) -> usize {
        if self.line == 0 {
            return 0;
        }
        with(self.line, |tb| tb.clods)
    }

    /// Clod `k` on frame `now`, if it has left.
    pub fn clod(&self, k: usize, now: u32) -> Option<Lump> {
        if self.line == 0 {
            return None;
        }
        with(self.line, |tb| {
            (k < tb.clods)
                .then(|| self.lump(&tb.clod[k], now))
                .flatten()
        })
    }

    /// How many trees the line has.
    pub fn trees(&self) -> usize {
        if self.line == 0 {
            return 0;
        }
        with(self.line, |tb| tb.trees)
    }

    /// Tree `k` on frame `now`.
    pub fn tree(&self, k: usize, now: u32) -> Option<Trunk> {
        if self.line == 0 {
            return None;
        }
        with(self.line, |tb| {
            (k < tb.trees).then(|| self.trunk(&tb.tree[k], now))
        })
    }

    /// Is clod `k` in the air, or landing, on frame `now`?
    fn flying(&self, k: usize, now: u32) -> bool {
        with(self.line, |tb| {
            let c = &tb.clod[k];
            self.gone(c.s, c.delay, now).is_some_and(|a| a <= c.flight)
        })
    }

    /// Is tree `k` going over on frame `now`?
    fn falling(&self, k: usize, now: u32) -> bool {
        let over = t::heave_tree_fall().max(1) as i64;
        with(self.line, |tb| {
            tb.tree[k]
                .falls
                .is_some_and(|(s, after, _)| self.gone(s, after, now).is_some_and(|a| a <= over))
        })
    }

    fn trunk(&self, tr: &Stands, now: u32) -> Trunk {
        let age = tr
            .falls
            .and_then(|(s, after, way)| self.gone(s, after, now).map(|a| (a, way)));
        self.pose(tr, now, age)
    }

    fn pose(&self, tr: &Stands, now: u32, age: Option<(i64, (i64, i64))>) -> Trunk {
        let lift = |x: i64, z: i64| self.lift(now, fx(x), fx(z)).raw() as i64;
        let foot_y = lift(tr.x, tr.z);
        let mut out = Trunk {
            foot: V3::new(fx(tr.x), fx(foot_y), fx(tr.z)),
            tip: V3::new(fx(tr.x), fx(foot_y + tr.high), fx(tr.z)),
            way: V3::ZERO,
            high: fx(tr.high),
            thick: fx(tr.thick),
            age: -1,
            falls_in: t::heave_tree_fall().max(1) as i32,
        };
        let Some((age, way)) = age else {
            return out;
        };
        out.age = age.min(i32::MAX as i64) as i32;
        out.way = V3::new(fx(way.0), Fx::ZERO, fx(way.1));
        let over = out.falls_in as i64;
        let k = age.min(over) * ONE / over;
        // As a falling thing does: slowly at first.
        let turn = mul(k, k) / 4;
        let (cos, sin) = (
            crate::fixed::cos_turns(fx(turn)).raw() as i64,
            crate::fixed::sin_turns(fx(turn)).raw() as i64,
        );
        let reach = mul(tr.high, sin);
        let (x, z) = (tr.x + mul(way.0, reach), tr.z + mul(way.1, reach));
        // Its end comes down to the ground that is there.
        let (ex, ez) = (tr.x + mul(way.0, tr.high), tr.z + mul(way.1, tr.high));
        let end = lift(ex, ez) + tr.thick - foot_y;
        let y = foot_y + mul(tr.high, cos) + mul(end, mul(sin, sin));
        out.tip = V3::new(fx(x), fx(y), fx(z));
        out
    }
}

/// **A tree on a frame**: its foot and its top, map x and z and heights over
/// the still ground.
#[derive(Clone, Copy, Debug)]
pub struct Trunk {
    pub foot: V3,
    pub tip: V3,
    /// The flat way it goes over.
    pub way: V3,
    pub high: Fx,
    pub thick: Fx,
    /// Frames since it began to go over; less than nothing while it stands.
    pub age: i32,
    /// Frames it takes.
    pub falls_in: i32,
}

/// A piece of a log: its middle (height over the still ground is its top's),
/// half its length and half its width.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub middle: V3,
    pub half: Fx,
    pub half_wide: Fx,
}

impl Trunk {
    pub fn standing(&self) -> bool {
        self.age < 0
    }

    pub fn lying(&self) -> bool {
        self.age >= self.falls_in
    }

    /// Piece `i` of it as a log, on the ground of `heave` on frame `now`.
    pub fn piece(&self, i: usize, heave: &Heave, now: u32) -> Piece {
        let long = Fx::from_raw(self.high.raw() / LOG_PIECES as i32);
        let at = Fx::from_raw(long.raw() * i as i32 + long.raw() / 2);
        let (x, z) = (
            self.foot.x.add(self.way.x.mul(at)),
            self.foot.z.add(self.way.z.mul(at)),
        );
        // A little thinner toward the top.
        let half_wide = Fx::from_raw(self.thick.raw() - self.thick.raw() * i as i32 / 12);
        let top = heave
            .lift(now, x, z)
            .add(half_wide.mul(t::heave_log_high()));
        Piece {
            middle: V3::new(x, top, z),
            half: Fx::from_raw(long.raw() / 2),
            half_wide,
        }
    }
}

// ---------------------------------------------------------------------------
// The solids
// ---------------------------------------------------------------------------

/// A standing tree as a solid, `up` the still ground's height under it, in
/// the place's coordinates (`o` its origin on the map).
fn standing(tr: &Trunk, o: V3, up: Fx) -> Solid {
    let foot = tr.foot.y.add(up);
    Solid::round(
        tr.foot.x.sub(o.x),
        tr.foot.z.sub(o.z),
        foot.sub(Fx::ONE),
        foot.add(tr.high),
        tr.thick,
        Fx::from_raw(tr.thick.raw() * 3 / 4),
        Material::Wood,
    )
}

fn log_piece(p: &Piece, way: V3, o: V3, up: Fx) -> Solid {
    let top = p.middle.y.add(up);
    Solid::lying(
        p.middle.x.sub(o.x),
        p.middle.z.sub(o.z),
        top.sub(fx(ROOT)),
        top,
        p.half,
        p.half_wide,
        way.x,
        way.z,
        Material::Wood,
    )
}

fn boulder(l: &Lump, o: V3, up: Fx) -> Solid {
    let half = Fx::from_raw(l.size.raw() / 2);
    let top = l.at.y.add(up).add(half);
    Solid::round(
        l.at.x.sub(o.x),
        l.at.z.sub(o.z),
        top.sub(fx(ROOT)),
        top,
        half,
        Fx::from_raw(half.raw() * 4 / 5),
        Material::Ground,
    )
}

/// The living fighters' places on the map, and how many.
type Seats = ([(i64, i64); MAX_PLAYERS], usize);

/// What may be raised: how far off the nearest fighter it is (squared), its
/// number, and whether it is a tree.
type Want = (i64, u16, bool);

impl World {
    /// A tree rooted on the back's line. Before it moves, show and collide
    /// with the standing tree. Ordinary play starts after the fall, so use
    /// the same direction of fall on settled ground there. A live back can
    /// stop short and leave any number of them standing.
    pub fn copse_tree(&self, k: usize) -> Option<Trunk> {
        if self.arena != crate::underfall::START {
            return None;
        }
        if self.heave.line == super::BODY_LINE {
            return self.heave.tree(k, self.frame);
        }
        with(super::BODY_LINE, |tb| {
            let tr = tb.tree[..tb.trees].get(k)?;
            let fallen = tr
                .falls
                .filter(|_| !self.roof_intact())
                .map(|(_, _, way)| (i32::MAX as i64, way));
            Some(Heave::NONE.pose(tr, self.frame, fallen))
        })
    }

    // The active line already supplies these solids through wanted().
    // Outside the encounter there may be a different heave below them.
    fn resting_copse(&self, ground: &mut Terrain) {
        if self.arena != crate::underfall::START || self.heave.line == super::BODY_LINE {
            return;
        }
        let o = ground.origin();
        let above = |p: &crate::state::Player| p.pos.y.add(o.y) > COPSE_MIN_Y;
        if !self.players.iter().any(above) {
            return;
        }
        for (k, tree) in crate::underfall::bowl::COPSE.iter().enumerate() {
            let reach = NEAR + cm(tree.high);
            if !self.players.iter().enumerate().any(|(i, p)| {
                self.is_present(i)
                    && p.health > 0
                    && above(p)
                    && (p.pos.x.add(o.x).raw() as i64 - cm(tree.x)).abs() < reach
                    && (p.pos.z.add(o.z).raw() as i64 - cm(tree.z)).abs() < reach
            }) {
                continue;
            }
            let Some(tr) = self.copse_tree(k) else {
                continue;
            };
            let up = |p: V3| V3::new(p.x, COPSE_PROBE_Y, p.z).sub(o);
            if tr.standing() {
                let y = ground.still_at(up(tr.foot));
                ground.raise(standing(&tr, o, y));
            } else {
                for i in 0..LOG_PIECES {
                    let p = tr.piece(i, &Heave::NONE, self.frame);
                    let y = ground.still_at(up(p.middle));
                    ground.raise(log_piece(&p, tr.way, o, y));
                }
            }
        }
    }

    /// The living fighters' places on the map.
    fn earth_seats(&self) -> Seats {
        let o = self.map_origin();
        let mut at = [(0, 0); MAX_PLAYERS];
        let mut n = 0;
        for (i, p) in self.players.iter().enumerate() {
            if self.is_present(i) && p.health > 0 {
                at[n] = (
                    p.pos.x.raw() as i64 + o.x.raw() as i64,
                    p.pos.z.raw() as i64 + o.z.raw() as i64,
                );
                n += 1;
            }
        }
        (at, n)
    }

    /// Every standing tree, log and landed clod near a fighter, nearest
    /// first: how many there are, and the list.
    fn wanted(&self, now: u32, at: Seats, list: &mut [Want; MAX_CLODS + MAX_TREES]) -> usize {
        let mut n = 0;
        let (seats, seated) = at;
        let nearest = |x: i64, z: i64| {
            seats[..seated]
                .iter()
                .filter(|p| (p.0 - x).abs() < NEAR && (p.1 - z).abs() < NEAR)
                .map(|p| (p.0 - x) * (p.0 - x) + (p.1 - z) * (p.1 - z))
                .min()
        };
        let solid_from = t::heave_clod_solid().raw() as i64;
        let heave = &self.heave;
        with(heave.line, |tb| {
            for (k, tr) in tb.tree[..tb.trees].iter().enumerate() {
                // Where it is, or along where it would lie.
                let way = tr.falls.map(|f| f.2).unwrap_or((0, 0));
                let near = (0..=2)
                    .filter_map(|i| {
                        let at = tr.high * i / 2;
                        nearest(tr.x + mul(way.0, at), tr.z + mul(way.1, at))
                    })
                    .min();
                if let Some(d) = near {
                    list[n] = (d, k as u16, true);
                    n += 1;
                }
            }
            for (k, c) in tb.clod[..tb.clods].iter().enumerate() {
                if c.size < solid_from {
                    continue;
                }
                let Some(d) = nearest(c.lies.0, c.lies.1) else {
                    continue;
                };
                if heave.gone(c.s, c.delay, now).is_some_and(|a| a >= c.flight) {
                    list[n] = (d, k as u16, false);
                    n += 1;
                }
            }
        });
        // Ties by number: trees' before clods'.
        list[..n].sort_unstable_by_key(|w| (w.0, !w.2, w.1));
        n
    }

    /// **Raise the earth and the trees near a fighter** on to `ground`, after
    /// everything else: nearest first, as many as there is room for. Returns
    /// how far off the nearest left out was, squared, if any was.
    pub(crate) fn raise_scenery(&self, ground: &mut Terrain, now: u32) -> Option<i64> {
        self.resting_copse(ground);
        if self.heave.line == 0 || self.heave.pit_quiet() {
            return None;
        }
        ground.scenery_begins();
        let at = self.earth_seats();
        let mut clods = 0;
        let mut left = None;
        let key = Key {
            heave: self.heave,
            now,
            edits: crate::oven::edits(),
            bare: BARE.get(),
            origin: ground.origin(),
            atlas: ground.atlas().map_or(0, |a| a as *const _ as usize),
        };
        MADE.with_borrow_mut(|made| {
            // The frame being made and the one before it are both asked for.
            let made = &mut made[(now & 1) as usize];
            if made.key != Some(key) {
                made.key = Some(key);
                made.count = [UNMADE; MAX_TREES + MAX_CLODS];
                made.seats = None;
            }
            if made.seats != Some(at) {
                made.seats = Some(at);
                made.wanted = self.wanted(now, at, &mut made.list);
            }
            for j in 0..made.wanted {
                let (d, k, tree) = made.list[j];
                let item = if tree {
                    k as usize
                } else {
                    MAX_TREES + k as usize
                };
                let room = MAX_RAISED - ground.raised().len();
                if !tree && clods == MAX_SOLID_CLODS {
                    left = left.or(Some(d));
                    continue;
                }
                if made.count[item] == UNMADE {
                    made.count[item] = self.build(ground, now, k, tree, &mut made.solid[item]);
                }
                let count = made.count[item] as usize;
                if count > room {
                    left = left.or(Some(d));
                    continue;
                }
                for s in &made.solid[item][..count] {
                    ground.raise(*s);
                }
                clods += (!tree && count > 0) as usize;
            }
        });
        left
    }

    /// The solids of one tree or clod on frame `now`, and how many there are.
    fn build(
        &self,
        ground: &Terrain,
        now: u32,
        k: u16,
        tree: bool,
        out: &mut [Solid; LOG_PIECES],
    ) -> u8 {
        let o = ground.origin();
        let up = |at: V3| still(ground, at.x.sub(o.x), at.z.sub(o.z), tree);
        if !tree {
            let Some(l) = self.heave.clod(k as usize, now) else {
                return 0;
            };
            out[0] = boulder(&l, o, up(l.at));
            return 1;
        }
        let Some(tr) = self.heave.tree(k as usize, now) else {
            return 0;
        };
        if tr.standing() {
            out[0] = standing(&tr, o, up(tr.foot));
            1
        } else if tr.lying() {
            for (i, slot) in out.iter_mut().enumerate() {
                let p = tr.piece(i, &self.heave, now);
                *slot = log_piece(&p, tr.way, o, up(p.middle));
            }
            LOG_PIECES as u8
        } else {
            0
        }
    }

    /// How far off, in metres, the nearest earth or tree the list had no room
    /// for is from a fighter: for a test.
    #[doc(hidden)]
    pub fn heave_left_out(&self) -> Option<Fx> {
        let mut ground = self.terrain_without_scenery();
        self.raise_scenery(&mut ground, self.frame)
            .map(|d| Fx::from_raw(d.isqrt() as i32))
    }

    /// **Flying clods and falling trees strike** whom they meet: once each,
    /// with nothing kept -- touching now, and not touching where the two of
    /// them were a frame ago. A clod is a ball; a trunk is a thick line, and
    /// puts whom it strikes off to the side he is on, out of its way. Nobody's
    /// blow for now (`QUARRY`'s, so that it can be the burrower's).
    pub(crate) fn strike_with_earth(&mut self) {
        if self.heave.line == 0 || self.heave.pit_quiet() {
            return;
        }
        let (now, was) = (self.frame, self.frame.wrapping_sub(1));
        for k in 0..self.heave.clods() {
            // Only one in the air: asked before anything is placed.
            if !self.heave.flying(k, now) {
                continue;
            }
            let Some(l) = self.heave.clod(k, now) else {
                continue;
            };
            let shape = |l: Lump| Met {
                a: l.at,
                b: l.at,
                r: Fx::from_raw(l.size.raw() / 2),
            };
            let blow = Blow {
                damage: t::heave_clod_damage(),
                stun: t::heave_clod_stun(),
                push: t::heave_clod_push(),
                way: V3::new(l.vel.x, Fx::ZERO, l.vel.z).normalized(),
            };
            self.strike_with_scenery(shape(l), self.heave.clod(k, was).map(shape), blow, false);
        }
        for k in 0..self.heave.trees() {
            if !self.heave.falling(k, now) {
                continue;
            }
            let Some(tr) = self.heave.tree(k, now) else {
                continue;
            };
            let shape = |tr: Trunk| Met {
                a: tr.foot,
                b: tr.tip,
                r: tr.thick,
            };
            let blow = Blow {
                damage: t::heave_tree_damage(),
                stun: t::heave_tree_stun(),
                push: t::heave_tree_push(),
                way: tr.way,
            };
            self.strike_with_scenery(shape(tr), self.heave.tree(k, was).map(shape), blow, true);
        }
    }

    fn strike_with_scenery(&mut self, now: Met, was: Option<Met>, b: Blow, tree: bool) {
        let o = self.map_origin();
        let here = self.terrain_without_scenery();
        // Into the place's coordinates, heights and all.
        let placed = |m: Met| {
            let at = |p: V3| {
                let (x, z) = (p.x.sub(o.x), p.z.sub(o.z));
                V3::new(x, p.y.add(still(&here, x, z, tree)), z)
            };
            Met {
                a: at(m.a),
                b: at(m.b),
                r: m.r,
            }
        };
        let mut shapes = None;
        for i in 0..MAX_PLAYERS {
            if !self.is_present(i) {
                continue;
            }
            let p = self.players[i];
            // Nowhere near, on the flat: nothing more to work out.
            let far = |v: Fx, a: Fx, c: Fx| {
                v.raw() < a.min(c).raw() - 2 * ONE as i32
                    || v.raw() > a.max(c).raw() + 2 * ONE as i32
            };
            let feet = p.pos.add(V3::new(o.x, Fx::ZERO, o.z));
            if p.health <= 0
                || p.untouchable()
                || far(feet.x, now.a.x, now.b.x)
                || far(feet.z, now.a.z, now.b.z)
            {
                continue;
            }
            let (met, before) = *shapes.get_or_insert_with(|| (placed(now), was.map(placed)));
            if met.near(p.pos).is_none() {
                continue;
            }
            let back = p.pos.sub(p.vel.scale(crate::DT));
            if before.is_some_and(|w| w.near(back).is_some() || w.near(p.pos).is_some()) {
                continue;
            }
            // Off to the side he is on, out of what strikes him.
            let side = V3::new(b.way.z.neg(), Fx::ZERO, b.way.x);
            let off = V3::new(p.pos.x.sub(met.a.x), Fx::ZERO, p.pos.z.sub(met.a.z));
            let way = if off.x.mul(side.x).add(off.z.mul(side.z)).raw() < 0 {
                V3::ZERO.sub(side)
            } else {
                side
            };
            let (guarding, parried) = crate::state::guard_against(&p, p.pos.sub(b.way), false);
            crate::state::apply_hit(
                &mut self.players[i],
                Hit {
                    damage: if self.heave.line == super::PIT_LINE {
                        b.damage.min((p.health - 1).max(0))
                    } else {
                        b.damage
                    },
                    hitstun: b.stun,
                    blockstun: b.stun / 2,
                    knockback: b.push,
                    launch: Fx::ZERO,
                    grabs: 0,
                    by: QUARRY,
                    dir: way,
                    blocked: guarding,
                    parried,
                    interrupts: true,
                    floors: true,
                },
            );
        }
    }
}

/// What may strike: a line with a thickness, a ball where its ends are one.
#[derive(Clone, Copy)]
struct Met {
    a: V3,
    b: V3,
    r: Fx,
}

impl Met {
    /// Does it touch an upright body with its feet at `feet`?
    fn near(&self, feet: V3) -> Option<()> {
        let low = feet.y.add(t::body_radius());
        let high = feet.y.add(t::body_height()).sub(t::body_radius()).max(low);
        let mid = V3::new(feet.x, crate::math::midpoint(low, high), feet.z);
        // The point of its line nearest the body's middle, and of the body's
        // axis nearest that.
        let along = self.b.sub(self.a);
        let long = along.dot(along);
        let k = if long.raw() <= 0 {
            Fx::ZERO
        } else {
            mid.sub(self.a)
                .dot(along)
                .div(long)
                .clamp(Fx::ZERO, Fx::ONE)
        };
        let at = self.a.add(along.scale(k));
        let reach = self.r.add(t::body_radius()).raw() as i64;
        let d2: i64 = [
            at.x.sub(feet.x),
            at.y.sub(at.y.clamp(low, high)),
            at.z.sub(feet.z),
        ]
        .iter()
        .map(|v| v.raw() as i64 * v.raw() as i64)
        .sum();
        (d2 < reach * reach).then_some(())
    }
}

#[derive(Clone, Copy)]
struct Blow {
    damage: i32,
    stun: u16,
    push: Fx,
    /// The way what strikes is going.
    way: V3,
}

/// The still ground's height under a point of the place's: the floor less
/// what the plate there has risen.
fn still(ground: &Terrain, x: Fx, z: Fx, tree: bool) -> Fx {
    // The copse is rooted on the upper land. Clods use the lower land stream.
    if tree && ground.heave.upper() {
        return ground.still_at(V3::new(x, COPSE_PROBE_Y.sub(ground.origin().y), z));
    }
    let at = crate::atlas::lower_land(x, z);
    let o = ground.origin();
    ground
        .relief_at(at)
        .sub(ground.heave.lift(ground.now, x.add(o.x), z.add(o.z)))
}
