//! **Nothing traps** (the owner, 2026-12-12: stuck in the treed basin by the
//! falls "until switching to the Reaver"): anywhere a walk gets a mover into,
//! a walk and a jump get that mover out of.
//!
//! **The property**, asked of the Underfall's whole reachable ground for
//! every class in `MOVERS` (never the Bulwark): flood out from the spawn by
//! walking and jumping, and every place reached must have a way on toward the
//! plain at the foot of the way down -- the place the way leads to, the shore
//! and the herd's water. The Lip is where the spawn is and is not walked back
//! up (a drop is one way, by design: the chimney is a wall-jump), so the test
//! is not "back to the spawn" but "back to the plain's ground": a node that
//! cannot reach the plain again is a pit, and a pit is a trap. A one-way drop
//! is fine, when what it lands on can walk on.
//!
//! **How**, in the game's own collision and the classes' own numbers: ground
//! is sampled on a [`CELL`]-metre grid as the flood meets it; from a point a
//! body is *walked* (the real `Terrain::resolve`, gravity, the walk speed)
//! toward each of eight neighbours, and each walk lands where the real
//! resolve puts it (up a step, down a drop, round a trunk, stopped by ground
//! too steep to climb). Where a place cannot walk on, a jump is tried from
//! it: the class's own held and tapped jump, recorded from a real world on
//! flat ground, replayed in sixteen directions through the same resolve. The
//! graph of where each walk and jump lands is then asked, by a reverse search
//! from the plain, which places cannot get back to it.
//!
//! **Two slope rules, stricter than the land's own**, because the land's is
//! not one a person can use. `Terrain::downhill` reads the slope along each
//! axis alone, so ground whose fall line runs diagonally is walked up at 1.4
//! times the limit by a body going exactly diagonally and by nobody pointing
//! at where they want to be: the plunge pool's bank was a wall all round
//! with that one wedge in it (and the engine lead has the rule itself). So a
//! node is only ground a body stands on if its slope *as a vector* is within
//! the limit ([`steady_ground`]), a walk's rise is held to the same
//! ([`climbable`]), and a jump counts only if the bearings either side of it
//! land where it does ([`steady`]). `TRAP_WALK=1` prints, for each class,
//! what cannot get home on foot alone and so is saved by a jump.
//!
//! **The graph answers to the real sim**: `a_player_in_the_pool_can_get_out_of_it`
//! stands every mover on the pool's floor with a player's inputs and no
//! knowledge of the ground (walk at the wanted place, jump now and then,
//! follow what is in the way), and the first flood's one finding, the
//! pool, is what it could not do for minutes (or ever) before the chute
//! was cut in its bank.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, AtomicU8, Ordering::Relaxed};

use sim::arena::{ArenaId, Terrain};
use sim::class::MOVERS;
use sim::underfall;
use sim::{Class, DT, Fx, Input, V3, World, valley};

/// The grid the flood is sampled on, in metres: a body is stood at the
/// middle of each cell, and walked to the middle of the next.
const CELL: i32 = 2;
/// A sane cap on what is flooded: the reachable ground is a few hundred
/// thousand cells; more than this and something is leaking out of the map.
const MAX_NODES: usize = 900_000;
/// How near a node's height a landing is that it is the same footing.
const SAME_FOOTING: Fx = Fx::ratio(7, 20);

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    // Nobody else in it: the Brackenmaw on its loop is a third of a frame and
    // no part of the question.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

type Cell = (i32, i32);

fn cell_of(p: V3) -> Cell {
    (
        (p.x.raw() >> 16).div_euclid(CELL),
        (p.z.raw() >> 16).div_euclid(CELL),
    )
}

/// The middle of a cell, flat.
fn middle(c: Cell) -> (Fx, Fx) {
    let half = Fx::ratio(CELL, 2);
    (m(c.0 * CELL).add(half), m(c.1 * CELL).add(half))
}

/// One jump of a class, recorded off a real world: where the body is at each
/// frame, relative to where the jump was pressed, flying along `+x`.
#[derive(Clone)]
struct Jump {
    at: Vec<(i32, i32, i32)>,
}

/// What a class can do, measured: its walk speed and the jumps it can make
/// (a tap, a short hold and the full hold).
struct Mover {
    class: Class,
    speed: Fx,
    jumps: Vec<Jump>,
}

fn measure(class: Class) -> Mover {
    let mut jumps = Vec::new();
    let mut speed = Fx::ZERO;
    for hold in [3u32, 8, 60] {
        let mut w = World::with_classes([class, class]);
        // **Along +z, from the south wall.** The proving ground is 28 m
        // square with a 1.5 m platform 5 m east of the spawn: run along +x
        // from the spawn and every hold of every class was cut off at
        // 2.83 m (measured 2026-12-16), the jump's length being the room
        // the platform left, not the jump. Along +z from the wall there are
        // 26 m clear, which is a run-up and the longest jump. Recorded
        // forward along the run and sideways to its right, as flown along +x.
        w.players[0].pos = V3::new(Fx::ZERO, Fx::ZERO, m(-13));
        w.players[1].pos = V3::new(m(10), Fx::ZERO, m(10));
        let yaw = 0x4000;
        let look = |keys: u16| Input::looking_at(keys, yaw, 0);
        // Up to speed, on the flat.
        for _ in 0..40 {
            w.advance([look(Input::W), Input::default()]);
        }
        let p0 = w.players[0].pos;
        w.advance([look(Input::W), Input::default()]);
        speed = w.players[0].pos.z.sub(p0.z).div(DT);
        let start = w.players[0].pos;
        let mut at = vec![(0, 0, 0)];
        let mut left = false;
        for i in 0..400u32 {
            let keys = if i < hold {
                Input::W | Input::SPACE
            } else {
                Input::W
            };
            w.advance([look(keys), Input::default()]);
            let p = w.players[0].pos;
            at.push((
                p.z.sub(start.z).raw(),
                start.x.sub(p.x).raw(),
                p.y.sub(start.y).raw(),
            ));
            if !w.players[0].grounded {
                left = true;
            }
            if left && w.players[0].grounded {
                break;
            }
        }
        jumps.push(Jump { at });
    }
    Mover {
        class,
        speed,
        jumps,
    }
}

/// The sixteen directions a jump is sent along, as unit vectors `(x, z)`.
fn bearings() -> Vec<(Fx, Fx)> {
    (0..16)
        .map(|k| {
            let d = V3::from_turns(Fx::from_raw(k * 4096));
            (d.x, d.z)
        })
        .collect()
}

/// A body being moved by a probe through the real collision, frame by frame.
struct Body<'a> {
    terr: &'a Terrain,
    pos: V3,
    vel: V3,
    grounded: bool,
}

impl Body<'_> {
    /// One frame: the flat velocity wished (and the vertical, if the probe
    /// sets it), gravity otherwise, and the ground's say. `false` when the
    /// body has left the map.
    fn step(&mut self, flat: (Fx, Fx), vy: Option<Fx>) -> bool {
        self.vel.x = flat.0;
        self.vel.z = flat.1;
        self.vel.y = match vy {
            Some(v) => v,
            None => self.vel.y.add(sim::tuning::gravity().mul(DT)),
        };
        let next = self.pos.add(self.vel.scale(DT));
        if !self.terr.inside(next) {
            return false;
        }
        // In the open air there is nothing for the collision to say.
        if vy.is_some() && Plain::here().air(self.terr, next) {
            self.pos = next;
            self.grounded = false;
            return true;
        }
        let r = self.terr.resolve(next, self.vel, self.grounded);
        self.pos = r.pos;
        self.vel = r.vel;
        self.grounded = r.grounded;
        if self.grounded && self.vel.y.raw() < 0 {
            self.vel.y = Fx::ZERO;
        }
        true
    }
}

fn flat_between(a: V3, b: V3) -> Fx {
    sim::math::wide_flat_len(V3::new(b.x.sub(a.x), Fx::ZERO, b.z.sub(a.z)))
}

/// **Is a walk's rise one a person walks**: a step (`step_over`), or ground
/// no steeper than the land allows, *measured along the way walked*. The
/// land's own rule reads the slope along each axis (`Terrain::downhill`), so
/// ground that is 40% too steep for the limit when it runs diagonally to
/// them is climbed by a body that goes exactly diagonally, and by nobody who
/// is pointing at where they want to be. A way out that only that body finds
/// is not a way out (see the report: this is what the pool's one exit is).
fn climbable(from: V3, to: V3) -> bool {
    let rise = to.y.sub(from.y);
    rise.raw() <= sim::tuning::step_over().raw()
        || rise.raw()
            <= sim::tuning::terrain_steepest()
                .mul(flat_between(from, to))
                .add(Fx::ratio(1, 10))
                .raw()
}

/// **Is this ground a body stands on, whatever way it faces**: on the land,
/// the slope *as a vector* is no steeper than the limit (`Terrain::downhill`
/// asks each axis alone, so ground that is a 40% too steep along its fall
/// line still holds a body standing, and lets it walk only a wedge of
/// headings round the diagonal). On a box's top, or anywhere the floor under
/// the feet is not the land, it is flat.
fn steady_ground(terr: &Terrain, p: V3) -> bool {
    let floor = terr.relief_at(sim::atlas::lower_land(p.x, p.z));
    if !terr.on_land(sim::atlas::lower_land(p.x, p.z))
        || p.y.sub(floor).abs().raw() > Fx::ratio(3, 10).raw()
    {
        return true;
    }
    let e = Fx::ratio(1, 2);
    let h = |x: Fx, z: Fx| terr.relief_at(sim::atlas::lower_land(x, z));
    let gx = h(p.x.add(e), p.z).sub(h(p.x.sub(e), p.z));
    let gz = h(p.x, p.z.add(e)).sub(h(p.x, p.z.sub(e)));
    sim::math::wide_flat_len(V3::new(gx, Fx::ZERO, gz)).raw()
        <= sim::tuning::terrain_steepest().add(Fx::ratio(1, 20)).raw()
}

/// Walk `from` to the middle of `to`, steering at it, through the real
/// collision: where the body is at rest there, if it gets so far.
fn walk_to(terr: &Terrain, from: V3, to: (Fx, Fx), speed: Fx) -> Option<V3> {
    let mut b = Body {
        terr,
        pos: from,
        vel: V3::ZERO,
        grounded: true,
    };
    let near = Fx::ratio(1, 6);
    let mut mark = from;
    for i in 0..150u32 {
        let (dx, dz) = (to.0.sub(b.pos.x), to.1.sub(b.pos.z));
        let dist = sim::math::wide_len(V3::new(dx, Fx::ZERO, dz));
        if b.grounded && dist.raw() < near.raw() {
            return Some(b.pos);
        }
        // Steer, and do not overshoot.
        let v = speed.min(dist.div(DT));
        let want = if dist.raw() == 0 {
            (Fx::ZERO, Fx::ZERO)
        } else {
            (dx.div(dist).mul(v), dz.div(dist).mul(v))
        };
        if !b.step(want, None) {
            return None;
        }
        // Against something: half a second and not a metre on.
        if i % 30 == 29 {
            let moved = flat_between(mark, b.pos);
            if b.grounded && moved.raw() < m(1).raw() && dist.raw() > m(1).raw() {
                return None;
            }
            mark = b.pos;
        }
    }
    // Not there: but a body that has gone down something it cannot stand on
    // has gone down it. That is a slide, and a way down: it comes to rest
    // at the foot (a wall is not: it stays where it was).
    let foot = rest(terr, b.pos)?;
    (foot.y.raw() <= from.y.sub(m(1)).raw()).then_some(foot)
}

/// Where a body put down at `at` comes to rest with nothing pressed: where
/// it stands, or the foot of whatever it slides down.
fn rest(terr: &Terrain, at: V3) -> Option<V3> {
    let mut b = Body {
        terr,
        pos: at,
        vel: V3::ZERO,
        grounded: true,
    };
    let mut still = 0;
    for _ in 0..600 {
        let before = b.pos;
        if !b.step((Fx::ZERO, Fx::ZERO), None) {
            return None;
        }
        let moved = sim::math::wide_len(b.pos.sub(before));
        if b.grounded && moved.raw() < Fx::ratio(1, 200).raw() {
            still += 1;
            if still >= 5 {
                return Some(b.pos);
            }
        } else {
            still = 0;
        }
    }
    None
}

/// A jump of the class's, recorded, flown from `from` along `dir` through
/// the real collision until it is down again; then walked to the middle of
/// the cell it came down in.
fn jump(terr: &Terrain, from: V3, dir: (Fx, Fx), j: &Jump, speed: Fx) -> Option<V3> {
    let rot = |a: (i32, i32, i32)| {
        let (x, z) = (Fx::from_raw(a.0), Fx::from_raw(a.1));
        (
            x.mul(dir.0).sub(z.mul(dir.1)),
            x.mul(dir.1).add(z.mul(dir.0)),
            Fx::from_raw(a.2),
        )
    };
    let mut b = Body {
        terr,
        pos: from,
        vel: V3::ZERO,
        grounded: true,
    };
    let mut last = rot(j.at[0]);
    let mut delta = (Fx::ZERO, Fx::ZERO, Fx::ZERO);
    let g = sim::tuning::gravity().mul(DT).mul(DT);
    for i in 1..j.at.len() + 400 {
        if i < j.at.len() {
            let now = rot(j.at[i]);
            delta = (now.0.sub(last.0), now.1.sub(last.1), now.2.sub(last.2));
            last = now;
        } else {
            // Past the recorded flight: on as it was going, falling.
            delta.2 = delta.2.add(g);
        }
        let v = (delta.0.div(DT), delta.1.div(DT), delta.2.div(DT));
        if !b.step((v.0, v.1), Some(v.2)) {
            return None;
        }
        if i > 2 && b.grounded && delta.2.raw() <= 0 {
            // Landed: on plain ground, a step to the middle of the cell.
            let c = cell_of(b.pos);
            if let Some(end) = Plain::here().landed(terr, b.pos, c) {
                return Some(end);
            }
            // On steep ground that is a slide, to wherever it ends.
            let down = rest(terr, b.pos)?;
            let end = walk_to(terr, down, middle(cell_of(down)), speed)?;
            return steady_ground(terr, end).then_some(end);
        }
    }
    None
}

/// The flooded ground: a node at the middle of each cell a body can stand in
/// (one for each footing there), and where a walk or a jump from each lands.
#[derive(Clone, Default)]
struct Graph {
    at: Vec<V3>,
    cells: HashMap<Cell, Vec<u32>>,
    out: Vec<Vec<u32>>,
    /// Which nodes' jumps have been tried.
    jumped: Vec<bool>,
    /// The speed each node has been walked from at, and how many of its eight
    /// ways went nowhere: its walks are in `out` and are not walked twice.
    walked: Vec<Option<(Fx, usize)>>,
}

impl Graph {
    /// The node a body that came down at `p` is at, made if it is new.
    fn node(&mut self, p: V3) -> (u32, bool) {
        let c = cell_of(p);
        if let Some(ids) = self.cells.get(&c) {
            for &id in ids {
                if self.at[id as usize].y.sub(p.y).abs().raw() <= SAME_FOOTING.raw() {
                    return (id, false);
                }
            }
        }
        let id = self.at.len() as u32;
        self.at.push(p);
        self.cells.entry(c).or_default().push(id);
        self.out.push(Vec::new());
        self.jumped.push(false);
        self.walked.push(None);
        (id, true)
    }
}

/// Map `f` over `items` on every core there is: a probe is a pure function
/// of the ground, so the order they finish in changes nothing.
fn par<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let n = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(8);
    let size = items.len().div_ceil(n).max(1);
    std::thread::scope(|s| {
        let f = &f;
        let hands: Vec<_> = items
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().map(f).collect::<Vec<R>>()))
            .collect();
        hands
            .into_iter()
            .flat_map(|h| h.join().expect("a probe panicked"))
            .collect()
    })
}

/// Nodes that can reach `goal` along the graph's edges: a search backward
/// from it.
fn reach_goal(g: &Graph, goal: u32) -> Vec<bool> {
    let n = g.at.len();
    let mut back: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (a, outs) in g.out.iter().enumerate() {
        for &b in outs {
            back[b as usize].push(a as u32);
        }
    }
    let mut seen = vec![false; n];
    let mut stack = vec![goal];
    seen[goal as usize] = true;
    while let Some(v) = stack.pop() {
        for &u in &back[v as usize] {
            if !seen[u as usize] {
                seen[u as usize] = true;
                stack.push(u);
            }
        }
    }
    seen
}

/// The eight neighbours a walk is tried toward.
const WALKS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// **Ground nobody needs to walk to know**: which cells are plain open land,
/// found out once each and kept for the whole program.
///
/// Nine walks in ten here cross a gentle bank with nothing on it, and walking
/// it through the collision -- seventeen frames, each asking the land's height
/// half a dozen times at a point never asked before -- was nearly all of what
/// this file cost (190 processor-seconds, 2026-12-23). So the land is read on
/// a half-metre lattice, each point once, and a walk between two plain cells
/// ends at the middle of the second. Everything else -- a box anywhere near, a
/// slope past three quarters of the steepest -- is walked as before, and one
/// plain walk in [`CHECKED`] is walked too and must agree.
struct Plain {
    /// Heights on the lattice, raw; [`UNREAD`] where not read yet.
    height: Vec<AtomicI32>,
    /// Per cell: 0 not looked at, 1 plain, 2 not.
    cell: Vec<AtomicU8>,
}

/// `TRAP_CHECK=1` walks every one of them.
fn checked() -> i32 {
    static EVERY: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *EVERY.get_or_init(|| {
        std::env::var("TRAP_CHECK")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(CHECKED)
    })
}

/// Cells across the square kept, its middle at the map's own.
const ACROSS: i32 = 1024;
/// Lattice points to a cell's side.
const PER_CELL: i32 = 4;
const UNREAD: i32 = i32::MIN;
/// One plain walk in this many is walked as well.
const CHECKED: i32 = 61;

impl Plain {
    fn here() -> &'static Plain {
        static PLAIN: std::sync::OnceLock<Plain> = std::sync::OnceLock::new();
        PLAIN.get_or_init(|| {
            let side = (ACROSS * PER_CELL) as usize;
            Plain {
                height: (0..side * side).map(|_| AtomicI32::new(UNREAD)).collect(),
                cell: (0..ACROSS * ACROSS).map(|_| AtomicU8::new(0)).collect(),
            }
        })
    }

    /// The land's height at a lattice point (half metres).
    fn at(&self, terr: &Terrain, i: i32, k: i32) -> Fx {
        let side = ACROSS * PER_CELL;
        let (a, b) = (i + side / 2, k + side / 2);
        let kept = &self.height[(b * side + a) as usize];
        let h = kept.load(Relaxed);
        if h != UNREAD {
            return Fx::from_raw(h);
        }
        let h = terr.relief_at(sim::atlas::lower_land(Fx::ratio(i, 2), Fx::ratio(k, 2)));
        kept.store(h.raw(), Relaxed);
        h
    }

    /// Is a cell plain: no box within a metre and a half of its middle, from
    /// under its floor to over a head, and no slope near the limit?
    fn is(&self, terr: &Terrain, c: Cell) -> bool {
        let (a, b) = (c.0 + ACROSS / 2, c.1 + ACROSS / 2);
        if !(2..ACROSS - 2).contains(&a) || !(2..ACROSS - 2).contains(&b) {
            return false;
        }
        let kept = &self.cell[(b * ACROSS + a) as usize];
        match kept.load(Relaxed) {
            1 => return true,
            2 => return false,
            _ => {}
        }
        let plain = self.look(terr, c);
        kept.store(if plain { 1 } else { 2 }, Relaxed);
        plain
    }

    fn look(&self, terr: &Terrain, c: Cell) -> bool {
        let (x, z) = middle(c);
        let floor = terr.relief_at(sim::atlas::lower_land(x, z));
        let r = Fx::ratio(3, 2);
        let (lo, hi) = (
            V3::new(x.sub(r), floor.sub(m(3)), z.sub(r)),
            V3::new(x.add(r), floor.add(m(5)), z.add(r)),
        );
        if !terr.inside(lo) || !terr.inside(hi) {
            return false;
        }
        let touches = |s: &sim::arena::Solid| {
            s.min.x.raw() <= hi.x.raw()
                && s.max.x.raw() >= lo.x.raw()
                && s.min.z.raw() <= hi.z.raw()
                && s.max.z.raw() >= lo.z.raw()
                && s.min.y.raw() <= hi.y.raw()
                && s.max.y.raw() >= lo.y.raw()
        };
        if terr.near_between(lo, hi).any(|s| touches(&s)) {
            return false;
        }
        let gentle = sim::tuning::terrain_steepest().mul(Fx::ratio(3, 4));
        // The middle on the lattice.
        let (i, k) = (x.raw() >> 15, z.raw() >> 15);
        (-2..=2).all(|di| {
            (-2..=2).all(|dk| {
                let h = |a: i32, b: i32| self.at(terr, i + di + a, k + dk + b);
                let (gx, gz) = (h(1, 0).sub(h(-1, 0)), h(0, 1).sub(h(0, -1)));
                // And no sharp little edge between two points of the lattice.
                let edge = |a, b| h(a, b).sub(h(0, 0)).abs().raw() * 2 <= gentle.raw();
                edge(1, 0)
                    && edge(-1, 0)
                    && edge(0, 1)
                    && edge(0, -1)
                    && sim::math::wide_flat_len(V3::new(gx, Fx::ZERO, gz)).raw() <= gentle.raw()
            })
        })
    }

    /// Is a body at `p` in the open air over a plain cell: clear of its floor,
    /// and its head under what was looked through?
    fn air(&self, terr: &Terrain, p: V3) -> bool {
        let c = cell_of(p);
        if !self.is(terr, c) {
            return false;
        }
        let up = p.y.sub(self.floor(terr, c).y);
        up.raw() >= Fx::ratio(3, 2).raw() && up.add(sim::tuning::body_height()).raw() <= m(5).raw()
    }

    /// Where a body that landed at `p` in `c` ends up when it steps to the
    /// middle, if the cell is plain and it came down on the land.
    fn landed(&self, terr: &Terrain, p: V3, c: Cell) -> Option<V3> {
        (self.is(terr, c)
            && p.y
                .sub(terr.relief_at(sim::atlas::lower_land(p.x, p.z)))
                .abs()
                .raw()
                <= m(1).raw() / 10)
            .then(|| self.floor(terr, c))
    }

    /// The middle of a cell, on the land.
    fn floor(&self, terr: &Terrain, c: Cell) -> V3 {
        let (x, z) = middle(c);
        V3::new(x, self.at(terr, x.raw() >> 15, z.raw() >> 15), z)
    }

    /// Where a walk from a body's place in `c` to the middle of `to` ends, if
    /// both are plain and it is standing on the land.
    fn walk(&self, terr: &Terrain, from: V3, c: Cell, to: Cell) -> Option<V3> {
        if !self.is(terr, c) || !self.is(terr, to) {
            return None;
        }
        let at = self.floor(terr, c);
        // Off the middle by more than a walk's end is: not this cell's floor.
        (flat_between(from, at).raw() <= Fx::ratio(1, 5).raw()
            && from.y.sub(at.y).abs().raw() <= SAME_FOOTING.raw())
        .then(|| self.floor(terr, to))
    }
}

/// Where a walk from node `from` toward each neighbour comes to rest, and
/// how many of the eight went nowhere (an edge of the footing).
fn walks_from(terr: &Terrain, from: V3, speed: Fx) -> (Vec<V3>, usize) {
    let c = cell_of(from);
    let all: Vec<Option<V3>> = WALKS
        .iter()
        .map(|&(dx, dz)| {
            let next = (c.0 + dx, c.1 + dz);
            let walk = || {
                let end = walk_to(terr, from, middle(next), speed)?;
                (climbable(from, end) && steady_ground(terr, end)).then_some(end)
            };
            let Some(end) = Plain::here().walk(terr, from, c, next) else {
                return walk();
            };
            if (c.0 * 31 + c.1 * 17 + dx * 3 + dz).rem_euclid(checked()) == 0 {
                let walked = walk();
                assert!(
                    walked
                        .is_some_and(|w| cell_of(w) == next
                            && w.y.sub(end.y).abs().raw() <= SAME_FOOTING.raw()),
                    "plain ground that is not: from {from:?} to {end:?}, walked to {walked:?}"
                );
            }
            Some(end)
        })
        .collect();
    let failed = all.iter().filter(|e| e.is_none()).count();
    (all.into_iter().flatten().collect(), failed)
}

/// Flood from the spawn by walking: every cell the ground lets a body walk
/// or fall to.
fn flood_walk(terr: &Terrain, spawn: V3, speed: Fx) -> Graph {
    let mut g = Graph::default();
    let (s, _) = g.node(spawn);
    let mut frontier = vec![s];
    while !frontier.is_empty() {
        let ends = par(&frontier, |&id| walks_from(terr, g.at[id as usize], speed));
        let mut next = Vec::new();
        for (&id, (ends, failed)) in frontier.iter().zip(ends) {
            g.walked[id as usize] = Some((speed, failed));
            for p in ends {
                let (to, fresh) = g.node(p);
                if to != id {
                    g.out[id as usize].push(to);
                }
                if fresh {
                    next.push(to);
                }
            }
        }
        assert!(
            g.at.len() < MAX_NODES,
            "the flood is leaking: {} nodes",
            g.at.len()
        );
        frontier = next;
    }
    g
}

/// [`flood_walk`] from the Underfall's spawn, made once for the tests here
/// that ask it: they start in one place and walk at one speed.
fn the_walk(terr: &Terrain, spawn: V3, speed: Fx) -> &'static Graph {
    static WALK: std::sync::OnceLock<(V3, Fx, Graph)> = std::sync::OnceLock::new();
    let (at, pace, g) = WALK.get_or_init(|| (spawn, speed, flood_walk(terr, spawn, speed)));
    assert!(*at == spawn && *pace == speed, "one walk, from one place");
    g
}

/// **A jump that is a way out, not a knife edge**: one that lands where the
/// jumps either side of its bearing (a sixteenth of a turn off each way) land
/// within a cell of it. A wall that gives way only along one exact bearing --
/// ground the land's per-axis slope rule lets a body climb on the diagonal and
/// nowhere else -- is climbed by a body that goes that way and by nobody
/// pointing at where they want to be. A sheer lip, jumped from anywhere along
/// it, is a way out; so is a gap between trunks that the jumps either side
/// of the gap's own bearing also clear.
fn steady(lands: &[Option<V3>]) -> Vec<V3> {
    let n = lands.len();
    let near = |a: V3, b: V3| {
        let (ca, cb) = (cell_of(a), cell_of(b));
        (ca.0 - cb.0).abs() <= 1 && (ca.1 - cb.1).abs() <= 1
    };
    (0..n)
        .filter_map(|i| {
            let here = lands[i]?;
            let (a, b) = (lands[(i + n - 1) % n]?, lands[(i + 1) % n]?);
            (near(here, a) && near(here, b)).then_some(here)
        })
        .collect()
}

/// Add a mover's jumps, from every node that cannot get home without them
/// (and from everything they reach): a jump may land somewhere new, which is
/// walked on from like any other.
fn add_jumps(terr: &Terrain, g: &mut Graph, mover: &Mover, home: u32) {
    let stuck = reach_goal(g, home);
    let frontier: Vec<u32> = (0..g.at.len() as u32)
        .filter(|&i| !stuck[i as usize])
        .collect();
    add_jumps_from(terr, g, mover, frontier);
}

/// `add_jumps`, from the nodes given (and everything they reach).
fn add_jumps_from(terr: &Terrain, g: &mut Graph, mover: &Mover, mut frontier: Vec<u32>) {
    let dirs = bearings();
    for &id in &frontier {
        g.jumped[id as usize] = true;
    }
    while !frontier.is_empty() {
        let ends = par(&frontier, |&id| {
            let from = g.at[id as usize];
            let (mut out, failed) = match g.walked[id as usize] {
                Some((speed, failed)) if speed == mover.speed => (Vec::new(), failed),
                _ => walks_from(terr, from, mover.speed),
            };
            // A jump from the middle of open ground lands on open ground:
            // only from where the footing runs out.
            if failed > 0 {
                for j in &mover.jumps {
                    let lands: Vec<Option<V3>> = dirs
                        .iter()
                        .map(|&d| jump(terr, from, d, j, mover.speed))
                        .collect();
                    out.extend(steady(&lands));
                }
            }
            out
        });
        let mut next = Vec::new();
        for (&id, ends) in frontier.iter().zip(ends) {
            for p in ends {
                let (to, fresh) = g.node(p);
                if to != id {
                    g.out[id as usize].push(to);
                }
                if fresh {
                    g.jumped[to as usize] = true;
                    next.push(to);
                }
            }
        }
        assert!(g.at.len() < MAX_NODES, "the flood is leaking");
        frontier = next;
    }
}

/// One trap found: the cells that cannot get out, boxed (whole metres).
#[derive(Debug)]
struct Trap {
    class: Class,
    nodes: usize,
    x: (i32, i32),
    z: (i32, i32),
    y: (i32, i32),
}

/// Group a set of nodes into clumps of neighbouring cells on one level.
fn clumps(g: &Graph, bad: &[u32]) -> Vec<Vec<u32>> {
    let mut seen: HashMap<u32, ()> = HashMap::new();
    let bad_set: HashMap<u32, ()> = bad.iter().map(|&b| (b, ())).collect();
    let mut out = Vec::new();
    for &b in bad {
        if seen.contains_key(&b) {
            continue;
        }
        let mut clump = vec![];
        let mut stack = vec![b];
        seen.insert(b, ());
        while let Some(v) = stack.pop() {
            clump.push(v);
            let p = g.at[v as usize];
            let c = cell_of(p);
            for dx in -1..=1 {
                for dz in -1..=1 {
                    for &n in g.cells.get(&(c.0 + dx, c.1 + dz)).into_iter().flatten() {
                        if bad_set.contains_key(&n)
                            && !seen.contains_key(&n)
                            && g.at[n as usize].y.sub(p.y).abs().raw() <= m(3).raw()
                        {
                            seen.insert(n, ());
                            stack.push(n);
                        }
                    }
                }
            }
        }
        out.push(clump);
    }
    out
}

fn traps_for(terr: &Terrain, spawn: V3, walked: &Graph, mover: &Mover) -> (Vec<Trap>, usize) {
    let (traps, n, _, _) = novice_traps(terr, spawn, walked, mover);
    (traps, n)
}

/// `traps_for`, keeping the graph and the pockets' nodes for a report.
fn novice_traps(
    terr: &Terrain,
    spawn: V3,
    walked: &Graph,
    mover: &Mover,
) -> (Vec<Trap>, usize, Graph, Vec<Vec<u32>>) {
    // Home: the plain's water, where the herd stands.
    let (hx, hz) = underfall::HERD_HOME;
    let mut g = walked.clone();
    for j in g.jumped.iter_mut() {
        *j = false;
    }
    let home = (0..g.at.len() as u32)
        .min_by_key(|&i| {
            let p = g.at[i as usize];
            let dx = (p.x.raw() >> 16) - hx;
            let dz = (p.z.raw() >> 16) - hz;
            (dx * dx + dz * dz, (p.y.raw() >> 16).abs())
        })
        .expect("a flood");
    assert!(
        reach_goal(&g, home)[g.cells[&cell_of(spawn)][0] as usize],
        "{:?}: the spawn walks down to the herd's water",
        mover.class
    );
    if std::env::var("TRAP_WALK").is_ok() {
        let walk_ok = reach_goal(&g, home);
        let bad: Vec<u32> = (0..g.at.len() as u32)
            .filter(|&i| !walk_ok[i as usize])
            .collect();
        eprintln!("{:?}: {} nodes cannot walk home", mover.class, bad.len());
        for c in clumps(&g, &bad) {
            let r = |f: fn(&V3) -> Fx| {
                let v: Vec<i32> = c
                    .iter()
                    .map(|&i| f(&g.at[i as usize]).raw() >> 16)
                    .collect();
                (*v.iter().min().unwrap(), *v.iter().max().unwrap())
            };
            if c.len() > 3 {
                eprintln!(
                    "   {} nodes x {:?} z {:?} y {:?}",
                    c.len(),
                    r(|p| p.x),
                    r(|p| p.z),
                    r(|p| p.y)
                );
            }
        }
    }
    add_jumps(terr, &mut g, mover, home);
    let ok = reach_goal(&g, home);
    let bad: Vec<u32> = (0..g.at.len() as u32)
        .filter(|&i| !ok[i as usize])
        .collect();
    let mut traps = Vec::new();
    let pockets = clumps(&g, &bad);
    for c in &pockets {
        let r = |f: fn(&V3) -> Fx| {
            let v: Vec<i32> = c
                .iter()
                .map(|&i| f(&g.at[i as usize]).raw() >> 16)
                .collect();
            (*v.iter().min().unwrap(), *v.iter().max().unwrap())
        };
        traps.push(Trap {
            class: mover.class,
            nodes: c.len(),
            x: r(|p| p.x),
            z: r(|p| p.z),
            y: r(|p| p.y),
        });
    }
    let n = g.at.len();
    (traps, n, g, pockets)
}

/// Every mover's traps, on the flood `walked` (made at `speed`, the slowest
/// mover's walk).
fn all_traps(terr: &Terrain, spawn: V3, walked: &Graph, movers: &[Mover]) -> Vec<Trap> {
    let mut all = Vec::new();
    for mover in movers {
        let t = std::time::Instant::now();
        let (traps, n) = traps_for(terr, spawn, walked, mover);
        eprintln!(
            "{:?}: {} nodes, {} traps, {:.1}s",
            mover.class,
            n,
            traps.len(),
            t.elapsed().as_secs_f32()
        );
        all.extend(traps);
    }
    all
}

/// What the flood is held to have seen, so that a flood that went nowhere
/// does not pass for a place with nothing wrong in it.
fn assert_it_went_where_players_go(g: &Graph) {
    let went = |f: &dyn Fn(V3) -> bool| g.at.iter().any(|&p| f(p));
    let flat = |p: V3| ((p.x.raw() >> 16), (p.z.raw() >> 16), (p.y.raw() >> 16));
    // Sized with the back wall (`roof::WALL_Z`, z 960): the flood is 152 358
    // nodes with the pit shut there (214 124 when the wall stood at z 1150,
    // each metre of wall about 330). The guard sits well under that, so it
    // fails when the flood is cut short by a bug and not when the wall moves
    // a few metres; and the reach below is just short of the wall's nearest
    // face, so the flood must run the whole length of the pit.
    assert!(g.at.len() > 130_000, "the flood was {} nodes", g.at.len());
    assert!(
        went(&|p| flat(p).2 > 40 && flat(p).1 < 30),
        "the Lip is the flood's start"
    );
    assert!(
        went(&|p| {
            let (x, z, y) = flat(p);
            x.abs() < 10 && (z - underfall::HERD_HOME.1).abs() < 10 && y <= 0
        }),
        "the herd's water is walked to"
    );
    assert!(
        went(&|p| flat(p).2 <= -25 && flat(p).1 > 650),
        "the plunge pool's floor, the one place the first flood found a pit, is walked into"
    );
    assert!(
        went(&|p| flat(p).1 > 940),
        "the far plain under the Shelf is walked to, up to the back wall"
    );
}

/// `nothing_traps` and `nothing_traps_the_novice` in one: both ask their
/// question of the same flood on foot, which is most of what either costs.
#[test]
fn nothing_traps_the_movers_or_the_novice() {
    let w = world(Class::Champion);
    let terr = w.terrain();
    let spawn = w.players[0].pos;
    let movers: Vec<Mover> = MOVERS.iter().map(|&c| measure(c)).collect();
    let slowest = Fx::from_raw(movers.iter().map(|m| m.speed.raw()).min().unwrap());
    let t0 = std::time::Instant::now();
    let walked = the_walk(&terr, spawn, slowest);
    eprintln!(
        "walked: {} nodes in {:.1}s",
        walked.at.len(),
        t0.elapsed().as_secs_f32()
    );
    assert_it_went_where_players_go(walked);
    // Nothing of the pit leads up into the bowl over it: the roof is at 135.
    let top = walked.at.iter().map(|p| p.y.raw()).max().unwrap_or(0);
    let top = Fx::from_raw(top);
    eprintln!(
        "the highest the flood stood: {:.1} m",
        top.to_f32_for_render()
    );
    assert!(top < m(135), "the flood reached {top:?}");

    // nothing_traps: every mover.
    let report: Vec<String> = all_traps(&terr, spawn, walked, &movers)
        .iter()
        .map(|t| {
            format!(
                "{:?}: {} cells at x {:?} z {:?} y {:?} m",
                t.class, t.nodes, t.x, t.z, t.y
            )
        })
        .collect();

    // nothing_traps_the_novice. The walk is the movers' own (a walk is a
    // walk: 7 m/s for the Novice too).
    assert_eq!(
        novice().speed,
        slowest,
        "nothing_traps_the_novice: the Novice walks as the slowest mover does, so the flood is its own"
    );
    let pockets = novice_pockets(&terr, spawn, walked);

    assert!(
        report.is_empty() && pockets == 0,
        "nothing_traps: places a walk gets a mover into and a walk and a jump do not get it out of:\n{}\n\
         nothing_traps_the_novice: {pockets} pockets the Novice walks into and cannot get out of",
        report.join("\n")
    );
}

// ---------------------------------------------------------------------------
// The real sim: somebody in the pool, with the inputs a player has
// ---------------------------------------------------------------------------

/// The floor of the plunge pool under the great fall, where the owner could
/// not get out of: `x`, `z` in metres.
const POOL: (i32, i32) = (0, 730);
/// Where a player in it is trying to get to: the herd's water, which the way
/// down led to.
const WANTED: (i32, i32) = underfall::HERD_HOME;

/// **A player who is stuck at the bottom of something**: walks at where they
/// want to be, jumping now and again; when that gets them nowhere for half a
/// second they turn a quarter and follow what is in the way for three
/// seconds, then try for it again. No knowledge of the ground, none of where
/// a way might be -- that is what the test of the graph is for, and this
/// is what makes the graph answer to something. Returns the frame it was out
/// (standing 4 m or less under the lake's shelf, 26 m up from the floor), or
/// where it ended up.
fn climb_out(class: Class, from: (i32, i32), frames: u32) -> Result<u32, (i32, i32, i32)> {
    let mut w = world(class);
    let t = w.terrain();
    let (x, z) = (m(from.0), m(from.1));
    let floor = t.ground_under(V3::new(x, m(-20), z));
    w.players[0].pos = V3::new(x, floor, z);
    w.players[0].vel = V3::ZERO;
    w.players[0].grounded = true;
    let want = (m(WANTED.0), m(WANTED.1));
    let (mut mark, mut follow, mut turns) = (w.players[0].pos, 0u32, 0u32);
    for f in 0..frames {
        let p = w.players[0].pos;
        if p.y.raw() > Fx::ratio(-9, 2).raw() {
            return Ok(f);
        }
        if f % 30 == 29 {
            let moved = flat_between(mark, p);
            mark = p;
            if follow == 0 && moved.raw() < m(2).raw() {
                follow = 180;
                turns += 1;
            }
        }
        let to = atan(want.1.sub(p.z), want.0.sub(p.x));
        let aim = if follow > 0 {
            follow -= 1;
            // Along it one way, and the other when that came to nothing.
            if turns % 3 == 2 {
                to.wrapping_sub(0x4000)
            } else {
                to.wrapping_add(0x4000)
            }
        } else {
            to
        };
        let keys = if f % 70 < 10 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, aim, -1500), Input::new(0)]);
    }
    let p = w.players[0].pos;
    Err((p.x.raw() >> 16, p.z.raw() >> 16, p.y.raw() >> 16))
}

fn atan(dz: Fx, dx: Fx) -> u16 {
    sim::math::atan2_turns(dz, dx).raw() as u16
}

#[test]
fn a_player_in_the_pool_can_get_out_of_it() {
    // Five minutes: the pool is 70 m across and its bank 440 m round, which
    // is a minute of following it at a walk.
    let mut failed = Vec::new();
    for &class in MOVERS.iter() {
        for from in [POOL, (-45, 700), (50, 770), (0, 800)] {
            match climb_out(class, from, 30_000) {
                Ok(f) => eprintln!(
                    "{class:?} from {from:?}: out after {:.0} s",
                    f as f32 / 60.0
                ),
                Err(at) => {
                    eprintln!("{class:?} from {from:?}: still in at {at:?}");
                    failed.push((class, from, at));
                }
            }
        }
    }
    assert!(failed.is_empty(), "stuck in the pool: {failed:?}");
}

/// **The whole bank, not one way up it** (a blind tester, round 2: five
/// minutes in the pool, `goto` east and west, `w+jump` up the west bank,
/// never the north chute). Somebody who picks a direction and walks it must
/// get out. Every mover is stood at nine places on the pool's floor and
/// walks straight at each of the eight compass bearings, holding forward and
/// tapping jump, for forty seconds: out is above -5 m or 120 m from the
/// pool's middle.
///
/// **Why six of eight**: a bank is allowed its cliffs (it is a pool), and
/// with breaks round it a bearing that meets a stretch between two of them
/// goes nowhere, however it jumps. What must not be true is that the way out
/// is a place somebody has to know of: at least three bearings in four
/// leave from every start, so that of any two directions a player tries, one
/// at least gets out.
const BEARINGS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

fn walk_straight(class: Class, from: (i32, i32), way: (i32, i32)) -> bool {
    let mut w = world(class);
    let t = w.terrain();
    let (x, z) = (m(from.0), m(from.1));
    let floor = t.ground_under(V3::new(x, m(-20), z));
    w.players[0].pos = V3::new(x, floor, z);
    w.players[0].vel = V3::ZERO;
    w.players[0].grounded = true;
    let aim = atan(m(way.1), m(way.0));
    for f in 0..2400u32 {
        let p = w.players[0].pos;
        let (dx, dz) = (p.x.raw() >> 16, p.z.raw() >> 16);
        let far = (dx * dx + (dz - POOL.1) * (dz - POOL.1)) > 120 * 120;
        if p.y.raw() > m(-5).raw() || far {
            return true;
        }
        let keys = if f % 70 < 10 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, aim, -1500), Input::new(0)]);
    }
    false
}

#[test]
fn a_player_who_walks_out_of_the_pool_in_any_direction_gets_out() {
    let starts: [(i32, i32); 9] = [
        POOL,
        (-40, 730),
        (40, 730),
        (0, 690),
        (0, 770),
        (-28, 702),
        (28, 702),
        (-28, 758),
        (28, 758),
    ];
    let jobs: Vec<(Class, (i32, i32))> = MOVERS
        .iter()
        .flat_map(|&c| starts.iter().map(move |&s| (c, s)))
        .collect();
    let results = par(&jobs, |&(class, from)| {
        let out: Vec<bool> = BEARINGS
            .iter()
            .map(|&b| walk_straight(class, from, b))
            .collect();
        (class, from, out)
    });
    let mut short = Vec::new();
    for (class, from, out) in &results {
        let n = out.iter().filter(|&&o| o).count();
        let marks: String = out.iter().map(|&o| if o { 'o' } else { '.' }).collect();
        eprintln!("{class:?} from {from:?}: {n}/8 out  [{marks}]");
        if n < 6 {
            short.push((*class, *from, n));
        }
    }
    assert!(short.is_empty(), "fewer than six bearings leave: {short:?}");
}

/// **Nothing on the Underfall is a post to hang from** (the blind playtest,
/// 2026-12-12: a blood mage caught the top of a reed stalk, 1.9 m up and a
/// hand wide, and `w`, `w+jump` and a goto held it there for 324 frames: into
/// the wall climbs only a top with room on it, and only away from the wall or
/// crouch lets go). A catch on a ledge is by design; one with no top to climb
/// onto, in the open, is a trap for anyone who does not know the way off. So
/// no solid of the place rises past a hand's reach from the floor under it
/// with a top narrower than a body each way and under four metres tall, if it is grass (stone's thin
/// risers are stairs, climbed from the piece above).
#[test]
fn no_solid_on_the_underfall_is_a_post_a_body_can_hang_from() {
    let w = world(Class::BloodMage);
    let terr = w.terrain();
    let width = sim::tuning::body_radius().add(sim::tuning::body_radius());
    let mut posts = Vec::new();
    for s in terr.solids() {
        let (ex, ez) = (s.max.x.sub(s.min.x), s.max.z.sub(s.min.z));
        // A plant: stone's thin risers are stairs, climbed by the
        // piece above.
        if !matches!(s.material, sim::arena::Material::Grass)
            || ex.max(ez).raw() >= width.raw()
            || s.max.y.sub(s.min.y).raw() > Fx::from_int(4).raw()
        {
            continue;
        }
        let under = terr.floor_below(V3::new(
            s.min.x.add(ex.div(Fx::from_int(2))),
            s.min.y,
            s.min.z.add(ez.div(Fx::from_int(2))),
        ));
        if s.max.y.sub(under).raw() > sim::tuning::ledge_reach_low().raw() {
            posts.push((s.material, s.min, s.max));
        }
    }
    assert!(
        posts.is_empty(),
        "{} posts, first {:?}",
        posts.len(),
        &posts[..posts.len().min(5)]
    );
}

// ---------------------------------------------------------------------------
// The Novice: a weak body that is not in the simulation yet
// ---------------------------------------------------------------------------

/// **The Novice's limits** (the Systems lead, 2026-12-16, measured once each
/// on the flat Lip; the Novice is the Champion's body): walks 7 m/s; a full
/// held jump **rises 4.0 m** (its "4.0 m" is a *height*) in about 54 frames
/// in the air and flies about 6.4 m running from a walk; one plain dodge
/// covers 3.7 m in 27 frames (about 6 to start, 21 of dodge); no wall-jump,
/// no class abilities. The Novice is not a `Class`, so it is built here from
/// the Champion's own measured arcs ([`measure`], a tap, a short hold and the
/// full hold, flown through the same real collision as any class's), the
/// rise scaled to exactly 4.0 m ([`NOVICE_RISE`]; the Champion's is 3.97) and
/// the length left as measured (6.3 m, the lead's "about 6.4"). These numbers
/// live in this file only -- not in the Oven, not in shared code -- until the
/// class exists.
///
/// The dodge is not modelled: a grounded dash carries no further across a gap
/// than a walk does, so leaving it out is the stricter choice.
///
/// **The older reading**, kept as a side figure ([`novice_length`]): "4.0 m" as
/// the jump's *length*: 4.0 m flown at 7 m/s is 0.571 s in the air and, under
/// gravity 42 m/s^2, an arc that peaks at 1.71 m. The Systems lead settled on
/// height; this reading is reported, never gates anything.
const NOVICE_SPEED_MPS: i32 = 7;
/// How high a full held jump rises, metres (the Systems lead, 12-16).
const NOVICE_RISE: i32 = 4;
/// How far a plain held jump flies on the flat on the length reading, metres.
const NOVICE_JUMP_LEN: (i32, i32) = (4, 1);
/// A tap and a short hold, as shares of the full rise (parts per 100), on the
/// length reading.
const NOVICE_JUMP_SHARES: [i32; 3] = [35, 57, 100];

/// **The Novice**, height reading: the Champion's measured jumps with the rise
/// scaled to [`NOVICE_RISE`].
fn novice() -> Mover {
    let mut mover = measure(Class::Champion);
    let full_rise = mover
        .jumps
        .last()
        .unwrap()
        .at
        .iter()
        .map(|a| a.2)
        .max()
        .unwrap() as i64;
    let want = (NOVICE_RISE as i64) << 16;
    for j in &mut mover.jumps {
        for a in &mut j.at {
            a.2 = (a.2 as i64 * want / full_rise) as i32;
        }
    }
    mover.speed = m(NOVICE_SPEED_MPS);
    mover
}

/// **The Novice**, length reading: arcs of the same flight time scaled by
/// share; the full one is `NOVICE_JUMP_LEN` long at the walk speed.
fn novice_length() -> Mover {
    let speed = m(NOVICE_SPEED_MPS);
    let g = sim::tuning::gravity().abs();
    // Full flight time t = len / speed; rise = g (t/2)^2 / 2.
    let t = Fx::ratio(NOVICE_JUMP_LEN.0, NOVICE_JUMP_LEN.1).div(speed);
    let half = t.div(m(2));
    let full_rise = g.mul(half).mul(half).div(m(2));
    let mut jumps = Vec::new();
    for share in NOVICE_JUMP_SHARES {
        let rise = full_rise.mul(Fx::ratio(share, 100));
        // v0 = sqrt(2 g h) via the time to the top: t_up = sqrt(2h/g).
        let up = sim::math::sqrt(rise.mul(m(2)).div(g));
        let v0 = g.mul(up);
        let mut at = vec![(0, 0, 0)];
        let (mut x, mut y) = (Fx::ZERO, Fx::ZERO);
        let mut vy = v0;
        for _ in 0..400 {
            vy = vy.sub(g.mul(DT));
            x = x.add(speed.mul(DT));
            y = y.add(vy.mul(DT));
            at.push((x.raw(), 0, y.raw()));
            if y.raw() <= 0 {
                break;
            }
        }
        jumps.push(Jump { at });
    }
    Mover {
        class: Class::Champion, // a label only: the Novice has no class yet
        speed,
        jumps,
    }
}

/// The height of the highest floor in the eight cells round a node that are
/// not themselves in the pocket, relative to the node: `(lowest, highest)`.
fn rim_of(terr: &Terrain, g: &Graph, clump: &[u32]) -> (i32, i32) {
    let inside: std::collections::HashSet<Cell> =
        clump.iter().map(|&i| cell_of(g.at[i as usize])).collect();
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for &i in clump {
        let p = g.at[i as usize];
        let c = cell_of(p);
        for (dx, dz) in WALKS {
            let n = (c.0 + dx, c.1 + dz);
            if inside.contains(&n) {
                continue;
            }
            let (x, z) = middle(n);
            let floor = terr.floor_below(V3::new(x, p.y.add(m(30)), z));
            let up = floor.sub(p.y).raw() >> 16;
            if up > 0 {
                lo = lo.min(up);
                hi = hi.max(up);
            }
        }
    }
    (if lo == i32::MAX { 0 } else { lo }, hi.max(0))
}

/// **Nothing traps the Novice**: the same flood and reverse search as
/// `nothing_traps`, with the Novice's limits. Pockets, if any, are printed one
/// `POCKET` line each (map x, z, floor y, the lowest and highest wall round
/// it, the drop into it).
///
/// Finding when this was written: on the 2 m lattice, with `TRAP_WALK=1`,
/// *every* node the walk reaches can walk home (0 nodes cannot), so the jump
/// is never consulted and any jump limit passes. This test cannot see a pocket
/// that is only a pocket to a body of the Novice's size or that is entered
/// below the lattice's grain, nor fall damage from a 6-9 m drop.
fn novice_pockets(terr: &Terrain, spawn: V3, walked: &Graph) -> usize {
    let mover = novice();
    let top = mover
        .jumps
        .last()
        .unwrap()
        .at
        .iter()
        .map(|a| a.2)
        .max()
        .unwrap();
    assert!(
        (top - m(NOVICE_RISE).raw()).abs() < Fx::ratio(1, 20).raw(),
        "the Novice's full hold rises {} raw, 4.0 m",
        top
    );
    let (traps, _n, g, bad_clumps) = novice_traps(terr, spawn, walked, &mover);
    for (t, c) in traps.iter().zip(&bad_clumps) {
        let (rim_lo, rim_hi) = rim_of(terr, &g, c);
        // How far down the way in drops: the highest node outside the pocket
        // with an edge into it, over the pocket's own highest floor.
        let set: std::collections::HashSet<u32> = c.iter().copied().collect();
        let mut drop = 0;
        for (a, outs) in g.out.iter().enumerate() {
            if set.contains(&(a as u32)) {
                continue;
            }
            for &b in outs {
                if set.contains(&b) {
                    drop = drop.max((g.at[a].y.sub(g.at[b as usize].y).raw()) >> 16);
                }
            }
        }
        eprintln!(
            "POCKET x {:?} z {:?} floor y {:?} cells {} rim {}..{} m drop-in {} m",
            t.x, t.z, t.y, t.nodes, rim_lo, rim_hi, drop
        );
    }
    eprintln!("NOVICE: {} pockets", traps.len());
    traps.len()
}

// ---------------------------------------------------------------------------
// The way back: everywhere the Novice can get to, it can get back from
// ---------------------------------------------------------------------------

/// Nodes that can reach any of `goals`, by a search backward from them.
fn reach_any(g: &Graph, goals: &[u32]) -> Vec<bool> {
    let n = g.at.len();
    let mut back: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (a, outs) in g.out.iter().enumerate() {
        for &b in outs {
            back[b as usize].push(a as u32);
        }
    }
    let mut seen = vec![false; n];
    let mut stack: Vec<u32> = Vec::new();
    for &gl in goals {
        if !seen[gl as usize] {
            seen[gl as usize] = true;
            stack.push(gl);
        }
    }
    while let Some(v) = stack.pop() {
        for &u in &back[v as usize] {
            if !seen[u as usize] {
                seen[u as usize] = true;
                stack.push(u);
            }
        }
    }
    seen
}

/// Strongly connected components (Kosaraju, iterative): `comp[i]` for each node.
fn components(g: &Graph) -> Vec<u32> {
    let n = g.at.len();
    let mut back: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (a, outs) in g.out.iter().enumerate() {
        for &b in outs {
            back[b as usize].push(a as u32);
        }
    }
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for r in 0..n {
        if seen[r] {
            continue;
        }
        seen[r] = true;
        let mut stack = vec![(r as u32, 0usize)];
        while let Some(&mut (v, ref mut k)) = stack.last_mut() {
            if let Some(&w) = g.out[v as usize].get(*k) {
                *k += 1;
                if !seen[w as usize] {
                    seen[w as usize] = true;
                    stack.push((w, 0));
                }
            } else {
                order.push(v);
                stack.pop();
            }
        }
    }
    let mut comp = vec![u32::MAX; n];
    let mut c = 0;
    for &r in order.iter().rev() {
        if comp[r as usize] != u32::MAX {
            continue;
        }
        comp[r as usize] = c;
        let mut stack = vec![r];
        while let Some(v) = stack.pop() {
            for &u in &back[v as usize] {
                if comp[u as usize] == u32::MAX {
                    comp[u as usize] = c;
                    stack.push(u);
                }
            }
        }
        c += 1;
    }
    comp
}

/// One-way drops, grouped by the ground left and the ground landed on (a
/// strongly connected component each: ground the Novice can walk and jump
/// about on and come back to): the boxes of both, in whole metres, the most
/// the drop falls, and how many lattice nodes the landing ground holds (what
/// the drop strands, before it drops again).
struct Drop {
    left: ((i32, i32), (i32, i32), (i32, i32)),
    landed: ((i32, i32), (i32, i32), (i32, i32)),
    climb: i32,
    strands: usize,
    edges: usize,
}

/// What a return search found: the nodes that cannot get back, and the
/// one-way drops that strand them.
struct Way {
    reached: usize,
    goal_nodes: usize,
    stranded: usize,
    drops: Vec<Drop>,
}

type Boxed = ((i32, i32), (i32, i32), (i32, i32));

fn grow(b: &mut Option<Boxed>, p: V3) {
    let (x, z, y) = (p.x.raw() >> 16, p.z.raw() >> 16, p.y.raw() >> 16);
    *b = Some(match *b {
        None => ((x, x), (z, z), (y, y)),
        Some((bx, bz, by)) => (
            (bx.0.min(x), bx.1.max(x)),
            (bz.0.min(z), bz.1.max(z)),
            (by.0.min(y), by.1.max(y)),
        ),
    });
}

/// Flood the mover from the spawn, jumping from every footing's edge, and ask
/// which of what it reached cannot get back to `goal` (the nodes it counts as
/// being there). The drops that strand it are the edges that leave a
/// component for a stranded one that cannot return, grouped by the two
/// components.
fn way_back(g: &Graph, goal: &dyn Fn(V3) -> bool) -> Way {
    let goals: Vec<u32> = (0..g.at.len() as u32)
        .filter(|&i| goal(g.at[i as usize]))
        .collect();
    let ok = reach_any(g, &goals);
    let n = g.at.len();
    let bad: Vec<bool> = ok.iter().map(|&o| !o).collect();
    let comp = components(g);
    let mut size: HashMap<u32, usize> = HashMap::new();
    for &c in &comp {
        *size.entry(c).or_default() += 1;
    }
    type Acc = (Option<Boxed>, Option<Boxed>, i32, usize);
    let mut groups: HashMap<(u32, u32), Acc> = HashMap::new();
    for a in 0..n {
        for &b in &g.out[a] {
            if bad[b as usize] && comp[a] != comp[b as usize] {
                let climb = (g.at[a].y.sub(g.at[b as usize].y).raw() + 0x8000) >> 16;
                if climb < 2 {
                    continue;
                }
                let e = groups
                    .entry((comp[a], comp[b as usize]))
                    .or_insert((None, None, 0, 0));
                grow(&mut e.0, g.at[a]);
                grow(&mut e.1, g.at[b as usize]);
                e.2 = e.2.max(climb);
                e.3 += 1;
            }
        }
    }
    let mut drops: Vec<Drop> = groups
        .into_iter()
        .map(|((_, cb), (l, d, climb, edges))| Drop {
            left: l.unwrap(),
            landed: d.unwrap(),
            climb,
            strands: size[&cb],
            edges,
        })
        .collect();
    drops.sort_by_key(|d| (std::cmp::Reverse(d.strands), d.left, d.landed));
    Way {
        reached: n,
        goal_nodes: goals.len(),
        stranded: bad.iter().filter(|&&b| b).count(),
        drops,
    }
}

fn print_way(name: &str, w: &Way) {
    eprintln!(
        "RETURN {name}: reached {} nodes, goal {} nodes, {} cannot get back, {} one-way drops",
        w.reached,
        w.goal_nodes,
        w.stranded,
        w.drops.len()
    );
    for d in w.drops.iter().take(25) {
        eprintln!(
            "  DROP left x {:?} z {:?} floor y {:?} -> landed x {:?} z {:?} y {:?}; climb back {} m; strands {} nodes ({} edges)",
            d.left.0,
            d.left.1,
            d.left.2,
            d.landed.0,
            d.landed.1,
            d.landed.2,
            d.climb,
            d.strands,
            d.edges
        );
    }
}

/// **The way back to the start exists** (the blind walks: a Novice dropped off
/// a 6-9 m terrace of the Lip and could never get back up to the wagon and
/// loot near where it began). Every node the Novice can reach -- walking,
/// dropping, and jumping from every footing's edge -- must be able to get back
/// to the spawn's region, and separately to the round-3 hulk's stop
/// (`underfall::wreck::HULK`, the cue "the hulk's roof"). Run on the height
/// reading of "4.0 m" (gates) and, with
/// `TRAP_LENGTH=1`, on the length reading (reported only).
///
/// The goal is a region on the 2 m lattice: nodes within 6 m of the spawn
/// across and 2 m of its floor, and nodes within the cue's reach of the hulk's
/// roof and 1.5 m of its height.
#[test]
fn the_novice_can_get_back_to_where_it_came_to() {
    let w = world(Class::Champion);
    let terr = w.terrain();
    let spawn = w.players[0].pos;
    let hulk = underfall::lures::cues()
        .iter()
        .find(|c| c.name == "the hulk's roof")
        .expect("the hulk's cue");
    let near = |p: V3, at: V3, reach: Fx, up: Fx| {
        flat_between(p, at).raw() <= reach.raw() && p.y.sub(at.y).abs().raw() <= up.raw()
    };
    let at_spawn = |p: V3| near(p, spawn, m(6), m(2));
    let at_hulk = |p: V3| near(p, hulk.at, hulk.reach, Fx::ratio(3, 2));
    eprintln!("spawn {:?}, hulk cue {:?}", spawn, hulk.at);

    let mut failures = Vec::new();
    for (reading, mover, gates) in [
        ("height", novice(), true),
        ("length", novice_length(), false),
    ] {
        // The reading that gates nothing is worked out when it is asked for.
        if !gates && std::env::var("TRAP_LENGTH").is_err() {
            continue;
        }
        // Every node jumped from, once: the graph is the same whichever
        // goal is asked of it.
        let t0 = std::time::Instant::now();
        let mut graph = the_walk(&terr, spawn, mover.speed).clone();
        eprintln!("walk {:.1}s", t0.elapsed().as_secs_f32());
        let all: Vec<u32> = (0..graph.at.len() as u32).collect();
        add_jumps_from(&terr, &mut graph, &mover, all);
        eprintln!("and jumps {:.1}s", t0.elapsed().as_secs_f32());
        for (goal_name, goal) in [
            ("spawn", &at_spawn as &dyn Fn(V3) -> bool),
            ("hulk", &at_hulk as &dyn Fn(V3) -> bool),
        ] {
            let t = std::time::Instant::now();
            let way = way_back(&graph, goal);
            print_way(&format!("{reading} -> {goal_name}"), &way);
            eprintln!("  ({:.0}s)", t.elapsed().as_secs_f32());
            assert!(
                way.goal_nodes > 0,
                "no node of the flood is at the {goal_name}"
            );
            if gates && way.stranded > 0 {
                failures.push(format!(
                    "{reading} -> {goal_name}: {} of {} nodes cannot get back",
                    way.stranded, way.reached
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the Novice gets to places it cannot get back from:\n{}",
        failures.join("\n")
    );
}
