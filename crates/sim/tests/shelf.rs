//! **The Shelf's top traps nobody and breaks nothing** (round 1,
//! `docs/world/shelf-r1/`): every mover in `MOVERS` walks and jumps out from
//! the climb-out across the lid, and
//!
//! - reaches the foot of every lure (forward from the exit),
//! - and every place on the lid it reaches can get back to the exit (nothing
//!   traps: a drop onto the lid is one way only into the pit, which is the
//!   Underfall's, and is not asked here);
//! - no drift crushes or strands a rider: each drift's whole sweep keeps clear
//!   of every fixed solid (but its own ledge, where it is meant to meet one);
//! - nothing stands east of x -36 (the Underfall's) or over the hole, and the
//!   spur tip's sight into the pit is untouched.
//!
//! The flood is `tests/no_traps.rs`'s, bounded to the Shelf's part of the lid.

#![allow(dead_code, unused_imports)]
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use sim::arena::{ArenaId, Terrain};
use sim::class::MOVERS;
use sim::underfall;
use sim::{Class, DT, Fx, Input, V3, World, valley};

/// The grid the flood is sampled on, in metres: a body is stood at the
/// middle of each cell, and walked to the middle of the next.
const CELL: i32 = 1;
/// A sane cap on what is flooded: the reachable ground is a few hundred
/// thousand cells; more than this and something is leaking out of the map.
const MAX_NODES: usize = 900_000;

/// The part of the lid that is flooded, whole metres: nodes outside it (or
/// below the lid, in the pit) are recorded but not walked on from.
const LO: (i32, i32) = (-450, 500);
const HI: (i32, i32) = (-30, 800);
/// What is asked of: a margin inside the flooded box.
const ASK_LO: (i32, i32) = (-420, 520);
const ASK_HI: (i32, i32) = (-36, 770);

fn at_m(p: V3) -> (i32, i32, i32) {
    (p.x.raw() >> 16, p.y.raw() >> 16, p.z.raw() >> 16)
}

fn in_region(p: V3) -> bool {
    let (x, y, z) = at_m(p);
    y >= 180 && x >= LO.0 && x <= HI.0 && z >= LO.1 && z <= HI.1
}

fn in_ask(p: V3) -> bool {
    let (x, y, z) = at_m(p);
    y >= 180 && x >= ASK_LO.0 && x <= ASK_HI.0 && z >= ASK_LO.1 && z <= ASK_HI.1
}
/// How near a node's height a landing is that it is the same footing.
const SAME_FOOTING: Fx = Fx::ratio(7, 20);

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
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
    /// The state that carries into the next step on this frozen terrain.
    /// The probe supplies both components of flat velocity afresh.
    fn state(&self) -> (V3, Fx, bool) {
        (self.pos, self.vel.y, self.grounded)
    }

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
        let before = b.state();
        if !b.step(want, None) {
            return None;
        }
        // At most a metre away the distance guard below cannot fire.
        // Steering from the very same state repeats this step to the cap.
        if b.state() == before && dist <= m(1) {
            break;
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
    const STILL_FRAMES: usize = 5;
    let mut still = 0;
    for left in (1..=600).rev() {
        let before = b.state();
        if !b.step((Fx::ZERO, Fx::ZERO), None) {
            return None;
        }
        // Identical state under identical input means every remaining
        // frame is still. The five frames must still fit before the cap.
        if left >= STILL_FRAMES && b.state() == before {
            return b.grounded.then_some(b.pos);
        }
        let moved = sim::math::wide_len(b.pos.sub(before.0));
        if b.grounded && moved.raw() < Fx::ratio(1, 200).raw() {
            still += 1;
            if still >= STILL_FRAMES {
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
            // Landed: on steep ground that is a slide, to wherever it ends.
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
/// of the ground, so the order they finish in changes nothing, and the
/// answers come back in the items' own order. **Each core takes the next few
/// as it comes free**, never a fixed share: the flood lists its nodes
/// nearest first, so the costly ones (the edges up on the ridges) sit
/// together at the far end, and one share a core left three cores idle.
fn par<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    const AT_A_TIME: usize = 4;
    let n = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(8);
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, Vec<R>)> = std::thread::scope(|s| {
        let (f, next) = (&f, &next);
        let hands: Vec<_> = (0..n.min(items.len().div_ceil(AT_A_TIME)))
            .map(|_| {
                s.spawn(move || {
                    let mut mine = Vec::new();
                    loop {
                        let from = next.fetch_add(AT_A_TIME, Ordering::Relaxed);
                        if from >= items.len() {
                            return mine;
                        }
                        let to = items.len().min(from + AT_A_TIME);
                        mine.push((from, items[from..to].iter().map(f).collect()));
                    }
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|h| h.join().expect("a probe panicked"))
            .collect()
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().flat_map(|d| d.1).collect()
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

/// Where a walk from node `from` toward each neighbour comes to rest, and
/// how many of the eight went nowhere (an edge of the footing).
fn walks_from(terr: &Terrain, from: V3, speed: Fx) -> (Vec<V3>, usize) {
    if !in_region(from) {
        return (Vec::new(), 0);
    }
    let c = cell_of(from);
    let all: Vec<Option<V3>> = WALKS
        .iter()
        .map(|&(dx, dz)| {
            let to = middle((c.0 + dx, c.1 + dz));
            let end = walk_to(terr, from, to, speed)?;
            (climbable(from, end) && steady_ground(terr, end)).then_some(end)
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
///
/// **A bearing is flown only while it can still count**: one that lands
/// nowhere rules out itself and both its neighbours, so a neighbour of a
/// ruled-out bearing that nothing else asks about is never flown. The answer
/// is the one flying all of them gives.
fn steady(n: usize, mut fly: impl FnMut(usize) -> Option<V3>) -> Vec<V3> {
    let mut flown: Vec<Option<Option<V3>>> = vec![None; n];
    let near = |a: V3, b: V3| {
        let (ca, cb) = (cell_of(a), cell_of(b));
        (ca.0 - cb.0).abs() <= 1 && (ca.1 - cb.1).abs() <= 1
    };
    let mut out = Vec::new();
    for i in 0..n {
        let three = [i, (i + n - 1) % n, (i + 1) % n];
        if three.iter().any(|&k| flown[k] == Some(None)) {
            continue;
        }
        let here = *flown[i].get_or_insert_with(|| fly(i));
        let Some(here) = here else {
            continue;
        };
        if three[1..].iter().all(|&k| {
            let side = *flown[k].get_or_insert_with(|| fly(k));
            side.is_some_and(|p| near(here, p))
        }) {
            out.push(here);
        }
    }
    out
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
                    out.extend(steady(dirs.len(), |k| {
                        jump(terr, from, dirs[k], j, mover.speed)
                    }));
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

use sim::shelf;
use sim::shelf::kit::{TOP, polar};

/// **A top a body simply walks off is not a trap.** The flood walks a cell at
/// a time and its jumps are flown for as long as a level jump, so a drop of
/// seven metres off a domed rock (the Underfall's, at -46 585) is a way down
/// neither sees. Walk one way for four seconds instead: down on the lid, west
/// of the hole's ground, is out.
fn walks_off(terr: &Terrain, from: V3, speed: Fx) -> bool {
    if from.y.raw() < m(191).raw() {
        return false;
    }
    WALKS.iter().any(|&(dx, dz)| {
        let mut b = Body {
            terr,
            pos: from,
            vel: V3::ZERO,
            grounded: true,
        };
        let len = sim::math::wide_len(V3::new(m(dx), Fx::ZERO, m(dz)));
        let v = (m(dx).div(len).mul(speed), m(dz).div(len).mul(speed));
        (0..240).all(|_| b.step(v, None))
            && b.grounded
            && b.pos.y.raw() < Fx::ratio(381, 2).raw()
            && b.pos.x.raw() < m(-36).raw()
    })
}

/// The feet of the lures, map centimetres: a place on the lid beside each.
fn feet() -> Vec<(&'static str, (i32, i32))> {
    use sim::shelf::peg;
    vec![
        ("A1 tumble, east end", (-5000, 55000)),
        ("A1 tumble, crow rock", (-9800, 54400)),
        ("mountain stair, foot", (-33250, 59050)),
        ("S2 mat, middle", (-7200, 60500)),
        ("S3 peg, foot", polar(peg::PEG, 600, peg::R_FOOT + 700)),
        ("S3 peg, foot of the flight", (-10100, 61200)),
    ]
}

/// Where a climb's next footing is: a point, map centimetres, and its height
/// over the lid. A footing to be walked to on the flat has its own height.
type Footing = ((i32, i32), i32);

/// The yaw that looks from the body toward a point of the map.
fn toward(w: &World, to: (i32, i32)) -> (u16, Fx) {
    let at = w.players[0].pos.add(w.map_origin());
    let d = V3::new(
        Fx::ratio(to.0, 100).sub(at.x),
        Fx::ZERO,
        Fx::ratio(to.1, 100).sub(at.z),
    );
    (
        (sim::math::atan2_turns(d.z, d.x).raw() & 0xFFFF) as u16,
        sim::math::wide_flat_len(d),
    )
}

fn stands_at(w: &World, top: i32) -> bool {
    let p = w.players[0];
    let y = p.pos.add(w.map_origin()).y;
    p.grounded && y.sub(Fx::ratio(TOP + top, 100)).abs().raw() < SAME_FOOTING.raw()
}

/// Walk forward to a point of the lid, pressing nothing else.
fn walks_to(w: &mut World, to: (i32, i32)) -> bool {
    for _ in 0..3600 {
        let (yaw, left) = toward(w, to);
        if left.raw() < Fx::ratio(3, 4).raw() {
            return true;
        }
        w.advance([Input::looking_at(Input::W, yaw, 0), Input::default()]);
    }
    false
}

/// **One jump up onto the next footing**, on real input: forward at it, the
/// jump pressed at once or after a short run and held for a while or all the
/// way, the stick let go once over it. The world is left standing there.
fn hops_to(w: &mut World, (to, top): Footing) -> bool {
    // Aimed at its middle, and failing that a stride or two out from the
    // peg's trunk, which a straight jump from ledge to ledge clips.
    let out = |by: i32| {
        let p = sim::shelf::peg::PEG;
        let (dx, dz) = (to.0 - p.0, to.1 - p.1);
        let d = sim::shelf::kit::dist(to, p).max(1);
        (to.0 + dx * by / d, to.1 + dz * by / d)
    };
    let aims = if sim::shelf::kit::dist(to, sim::shelf::peg::PEG) < 1700 {
        vec![to, out(150), out(260)]
    } else {
        vec![to]
    };
    for (to, run) in aims
        .into_iter()
        .flat_map(|a| [0u32, 6, 12, 20, 30, 45].map(|r| (a, r)))
    {
        for hold in [8u32, 20, 90] {
            for near in [60, 160] {
                let mut t = w.clone();
                for f in 0..200u32 {
                    // Down and still on it.
                    if stands_at(&t, top) && toward(&t, to).1.raw() < m(4).raw() {
                        for _ in 0..20 {
                            t.advance([Input::default(), Input::default()]);
                        }
                        if stands_at(&t, top) {
                            *w = t;
                            return true;
                        }
                        break;
                    }
                    let (yaw, left) = toward(&t, to);
                    let mut keys = 0;
                    if left.raw() > Fx::ratio(near, 100).raw() {
                        keys |= Input::W;
                    }
                    if f >= run && f < run + hold {
                        keys |= Input::SPACE;
                    }
                    t.advance([Input::looking_at(keys, yaw, 0), Input::default()]);
                }
            }
        }
    }
    false
}

/// The mountain's stair from the ground, footing by footing: the blocks to the
/// terrace, the blocks up the face to the rest shelf, and the first slab past
/// the break.
fn mountain_climb() -> Vec<Footing> {
    use sim::shelf::peak;
    let mut up: Vec<Footing> = peak::FOOT
        .iter()
        .chain(&peak::HUNG)
        .chain([&peak::SHELF])
        .map(|&(x, z, top, ..)| ((x, z), top))
        .collect();
    let (at, y) = peak::slab_places()[0];
    up.push((at, y - TOP));
    up
}

/// The peg's flight and its first ledges.
fn peg_climb() -> Vec<Footing> {
    use sim::shelf::peg;
    let mut up: Vec<Footing> = peg::start().to_vec();
    up.extend(
        peg::ledges()
            .into_iter()
            .zip(peg::TOPS)
            .map(|((at, _), top)| (at, top)),
    );
    up
}

/// Who climbs: every mover, and the Novice (the Champion's body, a plain jump
/// and one dash).
fn climbers() -> Vec<(String, World)> {
    let mut out: Vec<(String, World)> = MOVERS
        .iter()
        .map(|&c| (format!("{c:?}"), world(c)))
        .collect();
    let mut recruit = world(Class::Champion);
    recruit.recruited(0);
    out.push((Class::Recruit.name().into(), recruit));
    // The Brackenmaw works its loop in the pit, two hundred metres under all of
    // this, and was a sixth of every frame.
    for (_, w) in &mut out {
        w.monsters = [None; sim::monster::MAX_MONSTERS];
    }
    out
}

/// Stood where `start shelf` stands a fighter: the climb-out.
fn at_the_exit(mut w: World) -> World {
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new(m(-24), m(190), m(574)).sub(o);
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = p.pos.y;
    w
}

/// **Both climbs can be started**: from the climb-out every mover and the
/// Novice walk the worn way to each foot, on real input, and jump up the first
/// three footings -- and on until one will not go, which is printed.
#[test]
fn everyone_walks_the_way_and_starts_up_both_climbs() {
    use sim::shelf::way;
    let routes = [
        (
            "peg",
            vec![&way::FIRST_LEG[..], &way::TO_PEG[..]],
            peg_climb(),
        ),
        (
            "mountain",
            vec![&way::FIRST_LEG[..], &way::TO_MOUNTAIN[..]],
            mountain_climb(),
        ),
    ];
    let mut bad = Vec::new();
    for (who, w) in climbers() {
        for (name, legs, climb) in &routes {
            let mut w = at_the_exit(w.clone());
            if let Some(p) = legs
                .iter()
                .flat_map(|l| l.iter())
                .find(|&&p| !walks_to(&mut w, p))
            {
                bad.push(format!(
                    "{who}: the walk to the {name} stops short of {p:?}"
                ));
                continue;
            }
            let mut got = 0;
            for &f in climb {
                if !hops_to(&mut w, f) {
                    break;
                }
                got += 1;
            }
            let high = w.players[0].pos.add(w.map_origin()).y.sub(m(190));
            eprintln!(
                "{who}: {name}: {got} of {} footings, {:.1} m up",
                climb.len(),
                high.to_f32_for_render()
            );
            // Up the mountain, everything to the shelf and no further.
            let want = if *name == "mountain" {
                climb.len() - 1
            } else {
                5
            };
            if got < want || (*name == "mountain" && got > want) {
                bad.push(format!("{who}: only {got} footings up the {name}"));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// One unaimed forward jump: stood at `from`, `w` held, the jump pressed and
/// held for `hold` frames, along `yaw`. Down (or hauled up) at `top` or over?
fn clumsy(w: &World, from: ((Fx, Fx), i32), yaw: u16, hold: u32, top: i32) -> bool {
    let mut w = w.clone();
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new((from.0).0, Fx::ratio(TOP + from.1, 100), (from.0).1).sub(o);
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = p.pos.y;
    let floor = Fx::ratio(TOP + top, 100).sub(Fx::ratio(7, 20));
    let mut left = false;
    for f in 0..240u32 {
        let mut keys = Input::W;
        if f >= 3 && f < 3 + hold {
            keys |= Input::SPACE;
        }
        w.advance([Input::looking_at(keys, yaw, 0), Input::default()]);
        let p = w.players[0];
        left |= !p.grounded;
        if left && p.grounded {
            return p.pos.add(w.map_origin()).y.raw() >= floor.raw();
        }
    }
    false
}

/// The spots a fighter might stand on a footing (its middle, a metre along it
/// either way, a metre and a half either side), each as a point and a height.
fn spots(at: (i32, i32), top: i32, turn: i32) -> Vec<((Fx, Fx), i32)> {
    [(0, 0), (100, 0), (-100, 0), (0, 150), (0, -150)]
        .iter()
        .map(|&(along, across)| {
            let p = polar(polar(at, turn, along), turn + 250, across);
            ((Fx::ratio(p.0, 100), Fx::ratio(p.1, 100)), top)
        })
        .collect()
}

/// How far over the shelf a fighter may stand: on a thing they made there.
const ON_A_STONE: i32 = 450;

/// Of a hundred clumsy jumps from a footing to the next, how many must land.
const CLUMSY_SHARE: u32 = 85;

/// **The first flights forgive a clumsy hand**: from five spots on each
/// footing (and from the ground before the first), facing up the flight and 15
/// degrees off either way, the jump tapped, held a while or held all the way,
/// every mover and the Novice lands on the next footing or higher at least
/// [`CLUMSY_SHARE`] times in a hundred.
#[test]
fn a_clumsy_hand_climbs_the_first_flights() {
    use sim::shelf::{kit::heading, peg};
    let mut mountain: Vec<Footing> = mountain_climb();
    mountain.pop();
    let mut tower: Vec<Footing> = peg::start().to_vec();
    tower.push((peg::ledges()[0].0, peg::TOPS[0]));
    let mut bad = Vec::new();
    for (name, flight) in [("mountain", mountain), ("tower", tower)] {
        // Where the ground is stood on before the first: two and a half to
        // four metres short of it.
        let (a, b) = (flight[0].0, flight[1].0);
        let turn = heading(b.0 - a.0, b.1 - a.1);
        let mut from = vec![((polar(a, turn, -450), 0), turn)];
        for w in flight.windows(2) {
            let turn = heading(w[1].0.0 - w[0].0.0, w[1].0.1 - w[0].0.1);
            from.push((w[0], turn));
        }
        for (who, w) in climbers() {
            let mut worst = 100;
            for (k, (&(footing, turn), &(_, top))) in from.iter().zip(&flight).enumerate() {
                let (mut made, mut tried) = (0u32, 0u32);
                for spot in spots(footing.0, footing.1, turn) {
                    for off in [-42, 0, 42] {
                        let yaw = (((turn + off) as i64 * 65536 / 1000) & 0xFFFF) as u16;
                        for hold in [4u32, 14, 90] {
                            tried += 1;
                            made += u32::from(clumsy(&w, spot, yaw, hold, top));
                        }
                    }
                }
                let share = made * 100 / tried;
                worst = worst.min(share);
                if share < CLUMSY_SHARE {
                    bad.push(format!("{who}: {name} step {k}: {made} of {tried}"));
                }
            }
            eprintln!("{who}: {name}: worst step {worst}%");
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// **Nobody gets above the rest shelf**: from all over it, every way, with the
/// jump held or pressed again in the air, a dodge in the air, and the left
/// button first (the Elementalist's stone, jumped on and off again), no one
/// stands or hangs more than [`ON_A_STONE`] over it. Her own raised stone
/// lifts her two metres; the next of the mountain's footings is eight over the
/// shelf.
#[test]
fn nobody_gets_above_the_mountains_rest_shelf() {
    use sim::shelf::peak;
    let (x, z, top, half, wide, turn) = peak::SHELF;
    let limit = Fx::ratio(TOP + top + ON_A_STONE, 100);
    let mut bad = Vec::new();
    for (who, w) in climbers() {
        let mut high = Fx::ZERO;
        for (along, across) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let p = polar(
                polar((x, z), turn, along * (half - 80)),
                turn + 250,
                across * (wide - 80),
            );
            for k in 0..16u32 {
                let yaw = (k * 4096) as u16;
                for plan in 0..4u32 {
                    let mut w = w.clone();
                    let o = w.map_origin();
                    let b = &mut w.players[0];
                    b.pos = V3::new(
                        Fx::ratio(p.0, 100),
                        Fx::ratio(TOP + top, 100),
                        Fx::ratio(p.1, 100),
                    )
                    .sub(o);
                    b.vel = V3::ZERO;
                    b.grounded = true;
                    b.fall_over = b.pos.y;
                    let jump = if plan == 3 { 50 } else { 0 };
                    for f in 0..220u32 {
                        let mut keys = 0;
                        if plan == 3 && f < 3 {
                            keys |= Input::LEFT;
                        }
                        if f >= jump {
                            keys |= Input::W;
                            if f < jump + 40 {
                                keys |= Input::SPACE;
                            }
                        }
                        // Off the stone again.
                        if plan == 3 && (110..150).contains(&f) {
                            keys |= Input::SPACE;
                        }
                        if plan == 3 && (100..110).contains(&f) {
                            keys &= !Input::SPACE;
                        }
                        // Let go and press again near the top, or dodge there.
                        if plan == 1 && (f == 16 || f == 17) {
                            keys &= !Input::SPACE;
                        }
                        if plan == 2 && f == 24 {
                            keys |= Input::SHIFT;
                        }
                        let pitch = if plan == 3 && f < 3 { -9000 } else { 0 };
                        w.advance([Input::looking_at(keys, yaw, pitch), Input::default()]);
                        let b = w.players[0];
                        let y = b.pos.add(w.map_origin()).y;
                        if b.grounded || b.ledge != sim::state::Ledge::NONE {
                            high = high.max(y);
                        }
                    }
                }
            }
        }
        eprintln!(
            "{who}: highest from the shelf {:.1} m",
            high.sub(m(190)).to_f32_for_render()
        );
        if high.raw() > limit.raw() {
            bad.push(format!(
                "{who} gets to {:.1} m",
                high.sub(m(190)).to_f32_for_render()
            ));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// **Every mover walks from the exit to the foot of every lure and back, and
/// nothing on the Shelf's top traps one.**
#[test]
fn every_mover_walks_to_every_lure_and_back_and_nothing_traps() {
    let w = world(Class::Champion);
    let terr = w.terrain();
    let spawn = {
        // Clear of the Underfall's rocks: the cell's middle is what is
        // walked to, so it has to be open ground.
        let at = V3::new(m(-40), Fx::from_int(1000), m(574));
        let y = terr.ground_under(at);
        V3::new(m(-40), y, m(574))
    };
    eprintln!("spawn at y {:?}", spawn.y.to_f32_for_render());
    let movers: Vec<Mover> = MOVERS.iter().map(|&c| measure(c)).collect();
    let slowest = Fx::from_raw(movers.iter().map(|m| m.speed.raw()).min().unwrap());
    let t0 = std::time::Instant::now();
    let walked = flood_walk(&terr, spawn, slowest);
    eprintln!(
        "walked {} nodes in {:.1}s",
        walked.at.len(),
        t0.elapsed().as_secs_f32()
    );
    let mut bad_all = Vec::new();
    for mover in &movers {
        let mut g = walked.clone();
        let t1 = std::time::Instant::now();
        let all: Vec<u32> = (0..g.at.len() as u32).collect();
        add_jumps_from(&terr, &mut g, mover, all);
        let home = g.cells[&cell_of(spawn)][0];
        let back = reach_goal(&g, home);
        // Forward from the spawn.
        let mut fwd = vec![false; g.at.len()];
        let mut stack = vec![home];
        fwd[home as usize] = true;
        while let Some(v) = stack.pop() {
            for &u in &g.out[v as usize] {
                if !fwd[u as usize] {
                    fwd[u as usize] = true;
                    stack.push(u);
                }
            }
        }
        let high = (0..g.at.len())
            .filter(|&i| fwd[i] && g.at[i].y.raw() >> 16 >= 195)
            .count();
        let max_y = (0..g.at.len())
            .filter(|&i| fwd[i])
            .map(|i| g.at[i].y.raw() >> 16)
            .max()
            .unwrap_or(0);
        eprintln!(
            "{:?}: {} nodes, {} reached above 195 m (top {} m), {:.1}s",
            mover.class,
            g.at.len(),
            high,
            max_y,
            t1.elapsed().as_secs_f32()
        );
        for (name, (fx, fz)) in feet() {
            let found = (0..g.at.len()).find(|&i| {
                let (x, y, z) = (
                    g.at[i].x.raw() >> 16,
                    g.at[i].y.raw() >> 16,
                    g.at[i].z.raw() >> 16,
                );
                (x * 100 - fx).abs() < 300 && (z * 100 - fz).abs() < 300 && (y - 190).abs() <= 1
            });
            match found {
                None => bad_all.push(format!(
                    "{:?}: no footing near the foot of {name} {:?}",
                    mover.class,
                    (fx, fz)
                )),
                Some(i) => {
                    if !fwd[i] {
                        bad_all.push(format!(
                            "{:?}: the foot of {name} is not walked to",
                            mover.class
                        ));
                    }
                    if !back[i] {
                        bad_all.push(format!(
                            "{:?}: the foot of {name} cannot get back to the exit",
                            mover.class
                        ));
                    }
                }
            }
        }
        let bad: Vec<u32> = (0..g.at.len() as u32)
            .filter(|&i| in_ask(g.at[i as usize]) && !back[i as usize] && fwd[i as usize])
            .collect();
        if std::env::var("SHELF_DEBUG").is_ok() {
            for &i in bad.iter().take(12) {
                let p = g.at[i as usize];
                eprintln!(
                    "{:?} bad node {:?} out {:?} walked {:?}",
                    mover.class,
                    (
                        p.x.to_f32_for_render(),
                        p.y.to_f32_for_render(),
                        p.z.to_f32_for_render()
                    ),
                    g.out[i as usize]
                        .iter()
                        .map(|&o| {
                            let q = g.at[o as usize];
                            (
                                q.x.to_f32_for_render(),
                                q.y.to_f32_for_render(),
                                q.z.to_f32_for_render(),
                            )
                        })
                        .collect::<Vec<_>>(),
                    g.walked[i as usize].map(|w| w.1)
                );
            }
        }
        for c in clumps(&g, &bad) {
            if walks_off(&terr, g.at[c[0] as usize], mover.speed) {
                continue;
            }
            let r = |f: fn(&V3) -> i32| {
                let v: Vec<i32> = c.iter().map(|&i| f(&g.at[i as usize])).collect();
                (*v.iter().min().unwrap(), *v.iter().max().unwrap())
            };
            bad_all.push(format!(
                "{:?}: {} cells cannot get back: x {:?} z {:?} y {:?}",
                mover.class,
                c.len(),
                r(|p| p.x.raw() >> 16),
                r(|p| p.z.raw() >> 16),
                r(|p| p.y.raw() >> 16)
            ));
        }
    }
    assert!(bad_all.is_empty(), "\n{}", bad_all.join("\n"));
}

/// Nothing is east of x -36 (the Underfall's), over the hole, or off the lid.
#[test]
fn the_shelf_keeps_off_the_undefalls_ground() {
    for (name, part) in shelf::parts() {
        let mut boxes: Vec<(String, sim::arena::Solid)> =
            part.solids.iter().map(|s| (name.to_string(), *s)).collect();
        for d in &part.drifts {
            let sw = d.swept();
            boxes.push((format!("{name} (drift)"), sw));
        }
        for (what, b) in boxes {
            let (x1, x0) = (b.max.x.raw() >> 16, b.min.x.raw() >> 16);
            let (z0, z1) = (b.min.z.raw() >> 16, b.max.z.raw() >> 16);
            assert!(x1 <= -36, "{what} reaches x {x1} m");
            for (x, z) in [
                (x0, z0),
                (x0, z1),
                (x1, z0),
                (x1, z1),
                ((x0 + x1) / 2, (z0 + z1) / 2),
            ] {
                assert!(
                    !sim::underfall::rent::open_to_sky(x, z),
                    "{what} stands over the hole at ({x}, {z})"
                );
            }
            assert!(b.min.y.raw() >> 16 >= 185, "{what} is below the lid");
        }
    }
}

/// No drift, at any point of its cycle, comes within half a metre of a fixed
/// solid of the Shelf (a squeeze or a strand), asked of the real shapes.
#[test]
fn no_drift_crushes_or_strands_a_rider() {
    let parts = shelf::parts();
    let fixed: Vec<(&str, sim::arena::Solid)> = parts
        .iter()
        .flat_map(|(n, p)| p.solids.iter().map(move |s| (*n, *s)))
        .collect();
    let pad = Fx::ratio(1, 2);
    let step = Fx::ratio(2, 5);
    let mut bad = Vec::new();
    for (name, part) in &parts {
        for (di, d) in part.drifts.iter().enumerate() {
            let period = d.period();
            for k in 0..16 {
                let s = d.at(k * period / 16);
                let near: Vec<&(&str, sim::arena::Solid)> = fixed
                    .iter()
                    .filter(|(_, f)| {
                        f.min.x.sub(pad).raw() < s.max.x.raw()
                            && f.max.x.add(pad).raw() > s.min.x.raw()
                            && f.min.z.sub(pad).raw() < s.max.z.raw()
                            && f.max.z.add(pad).raw() > s.min.z.raw()
                            && f.min.y.raw() < s.max.y.raw()
                            && f.max.y.raw() > s.min.y.raw()
                    })
                    .collect();
                if near.is_empty() {
                    continue;
                }
                let mut y = s.min.y;
                'scan: while y.raw() <= s.max.y.raw() {
                    let mut z = s.min.z;
                    while z.raw() <= s.max.z.raw() {
                        let mut x = s.min.x;
                        while x.raw() <= s.max.x.raw() {
                            if s.covers_at(x, z, y, Fx::ZERO) {
                                for (other, f) in &near {
                                    if f.covers_at(x, z, y, pad) {
                                        bad.push(format!(
                                            "{name} drift {di} (frame {}) at ({:.1}, {:.1}, {:.1}) is within half a metre of a solid of {other}",
                                            k * period / 16,
                                            x.to_f32_for_render(),
                                            y.to_f32_for_render(),
                                            z.to_f32_for_render()
                                        ));
                                        break 'scan;
                                    }
                                }
                            }
                            x = x.add(step);
                        }
                        z = z.add(step);
                    }
                    y = y.add(step);
                }
            }
        }
    }
    bad.dedup();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// How many solids and drifts: printed for the report, held to a ceiling.
#[test]
fn the_cost_is_counted() {
    let mut solids = 0;
    let mut drifts = 0;
    for (name, part) in shelf::parts() {
        eprintln!(
            "{name}: {} solids, {} drifts",
            part.solids.len(),
            part.drifts.len()
        );
        solids += part.solids.len();
        drifts += part.drifts.len();
    }
    eprintln!("total: {solids} solids, {drifts} drifts");
    assert!(solids < 1500 && drifts < 40);
}

#[test]
fn zz_dump_near() {
    let at = std::env::var("DUMP").unwrap_or_default();
    let v: Vec<i32> = at.split(',').filter_map(|t| t.parse().ok()).collect();
    if v.len() < 2 {
        return;
    }
    for (name, part) in shelf::parts() {
        for s in &part.solids {
            let (x0, x1, z0, z1) = (
                s.min.x.raw() >> 16,
                s.max.x.raw() >> 16,
                s.min.z.raw() >> 16,
                s.max.z.raw() >> 16,
            );
            if (x0 + x1) / 2 - v[0] > -9
                && (x0 + x1) / 2 - v[0] < 9
                && (z0 + z1) / 2 - v[1] > -9
                && (z0 + z1) / 2 - v[1] < 9
            {
                eprintln!(
                    "{name}: x {x0}..{x1} z {z0}..{z1} y {:.1}..{:.1} {:?}",
                    s.min.y.to_f32_for_render(),
                    s.max.y.to_f32_for_render(),
                    s.shape
                );
            }
        }
    }
}

#[test]
fn zz_map() {
    let at = std::env::var("MAP").unwrap_or_default();
    let v: Vec<i32> = at.split(',').filter_map(|t| t.parse().ok()).collect();
    if v.len() < 2 {
        return;
    }
    let w = world(Class::Champion);
    let terr = w.terrain();
    for dz in (-12..=12).rev() {
        let mut line = String::new();
        for dx in -16..=16 {
            let x = Fx::ratio(v[0] * 4 + dx, 4);
            let z = Fx::ratio(v[1] * 4 + dz, 4);
            let y = terr
                .ground_under(V3::new(x, Fx::from_int(1000), z))
                .to_f32_for_render();
            let c = if y < 190.3 {
                '.'
            } else if y < 192.0 {
                '-'
            } else if y < 194.0 {
                '+'
            } else if y < 197.0 {
                '#'
            } else {
                '@'
            };
            line.push(c);
        }
        eprintln!("{line}");
    }
}

#[test]
fn zz_probe() {
    let at = std::env::var("PROBE").unwrap_or_default();
    let v: Vec<f32> = at.split(',').filter_map(|t| t.parse().ok()).collect();
    if v.len() < 2 {
        return;
    }
    let w = world(Class::Champion);
    let terr = w.terrain();
    let from = V3::new(
        Fx::from_raw((v[0] * 65536.0) as i32),
        Fx::from_int(190),
        Fx::from_raw((v[1] * 65536.0) as i32),
    );
    let speed = measure(Class::Champion).speed;
    let c = cell_of(from);
    for &(dx, dz) in WALKS.iter() {
        let to = middle((c.0 + dx, c.1 + dz));
        let end = walk_to(&terr, from, to, speed);
        eprintln!(
            "walk {:?} -> to ({:.2},{:.2}) end {:?} climbable {:?} steady {:?}",
            (dx, dz),
            to.0.to_f32_for_render(),
            to.1.to_f32_for_render(),
            end.map(|e| (
                e.x.to_f32_for_render(),
                e.y.to_f32_for_render(),
                e.z.to_f32_for_render()
            )),
            end.map(|e| climbable(from, e)),
            end.map(|e| steady_ground(&terr, e))
        );
    }
}

/// **One mountain**: every course of it is on the place exactly once, with
/// the Underfall's copy of the table still where it is.
#[test]
fn the_mountain_stands_once() {
    let plan = underfall::plan();
    for s in shelf::peak::mountain().solids {
        assert_eq!(plan.extras.iter().filter(|&&o| o == s).count(), 1);
    }
}

// ---- the tight places -----------------------------------------------------
//
// The flood above could not see the trap a blind walker found on the mountain
// (2026-12-23): it counts a jump as a way out, it drops a lone cell, and its
// body never raises anything. This asks the narrower question of the places
// where two of our rocks cross, found from the solids: a body walked into the
// corner gets out again **by walking**, back the way it came or along the open
// side -- and still does with an Elementalist's own stone raised in the corner
// with it, which is what held them.

/// Where a body rests in the corner two rocks make, and which way is out.
#[derive(Clone, Copy)]
struct Corner {
    at: (Fx, Fx),
    out: (Fx, Fx),
    of: (&'static str, &'static str),
}

/// The push a standing body at `(x, z)` on the lid gets out of `s`, as a
/// direction.
fn pushed(s: &sim::arena::Solid, x: Fx, z: Fx) -> Option<V3> {
    let feet = Fx::from_int(TOP / 100);
    let body = (
        sim::tuning::body_radius(),
        feet.add(sim::tuning::body_height()),
    );
    s.side_push(x, z, body.0, feet, body.1)
        .map(|p| V3::new(p.push.0, Fx::ZERO, p.push.1).normalized())
}

/// **Every corner between two fixed solids of ours that stand over the lid**:
/// each one's outline, grown by a body, walked round; where it goes into
/// another, and no third covers the spot, and the two faces turn more than 25
/// degrees from each other, a body can stand in a corner.
fn corners() -> Vec<Corner> {
    let lid = Fx::from_int(TOP / 100);
    let over = lid.add(sim::tuning::step_over());
    let head = lid.add(sim::tuning::body_height());
    let all: Vec<(&'static str, sim::arena::Solid)> = shelf::parts()
        .into_iter()
        .flat_map(|(n, p)| p.solids.into_iter().map(move |s| (n, s)))
        .filter(|(_, s)| s.max.y.raw() > over.raw() && s.min.y.raw() < head.raw())
        .collect();
    let pad = m(1);
    let mut out: Vec<Corner> = Vec::new();
    for (i, (an, a)) in all.iter().enumerate() {
        let near: Vec<usize> = (0..all.len())
            .filter(|&j| {
                let b = &all[j].1;
                j != i
                    && b.min.x.raw() < a.max.x.add(pad).raw()
                    && b.max.x.raw() > a.min.x.sub(pad).raw()
                    && b.min.z.raw() < a.max.z.add(pad).raw()
                    && b.max.z.raw() > a.min.z.sub(pad).raw()
            })
            .collect();
        if near.is_empty() {
            continue;
        }
        let (mx, mz) = a.middle();
        let far = a.max.x.sub(a.min.x).max(a.max.z.sub(a.min.z)).add(m(2));
        // About one point every ten centimetres of the outline.
        let n = (((far.raw() >> 16) * 32) as usize).max(360);
        let edge: Vec<((Fx, Fx), V3)> = (0..n)
            .map(|k| {
                let d = V3::from_turns(Fx::from_raw((k as i64 * 65536 / n as i64) as i32));
                let at = |r: Fx| (mx.add(d.x.mul(r)), mz.add(d.z.mul(r)));
                let (mut lo, mut hi) = (Fx::ZERO, far);
                while hi.sub(lo).raw() > 8 {
                    let mid = Fx::from_raw((lo.raw() + hi.raw()) / 2);
                    let (x, z) = at(mid);
                    if pushed(a, x, z).is_some() {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let (x, z) = at(hi.sub(Fx::ratio(1, 50)));
                (at(hi), pushed(a, x, z).unwrap_or(d))
            })
            .collect();
        for &j in &near {
            let (bn, b) = &all[j];
            for k in 0..n {
                let ((p, na), (q, _)) = (edge[k], edge[(k + 1) % n]);
                let (in_p, in_q) = (pushed(b, p.0, p.1), pushed(b, q.0, q.1));
                let (free, nb) = match (in_p, in_q) {
                    (Some(nb), None) => (q, nb),
                    (None, Some(nb)) => (p, nb),
                    _ => continue,
                };
                let covered = near
                    .iter()
                    .any(|&c| c != j && pushed(&all[c].1, free.0, free.1).is_some());
                let seen = out.iter().any(|c| {
                    c.at.0.sub(free.0).abs().raw() < Fx::ratio(2, 5).raw()
                        && c.at.1.sub(free.1).abs().raw() < Fx::ratio(2, 5).raw()
                });
                // cos 25 degrees.
                let turn = na.x.mul(nb.x).add(na.z.mul(nb.z));
                if covered || seen || turn.raw() > Fx::ratio(906, 1000).raw() {
                    continue;
                }
                let way = na.add(nb).normalized();
                out.push(Corner {
                    at: free,
                    out: (way.x, way.z),
                    of: (an, bn),
                });
            }
        }
    }
    out
}

/// The aim that walks along `(x, z)`.
fn yaw_of(x: Fx, z: Fx) -> u16 {
    (sim::math::atan2_turns(z, x).raw() & 0xFFFF) as u16
}

/// Walking from here, does the body get three metres off within two seconds:
/// back the way it came, or to either side of that?
fn walks_out(w: &World, out: (Fx, Fx)) -> bool {
    let start = w.players[0].pos;
    // Nought, an eighth and a quarter of a turn each way.
    [0i32, 0x2000, -0x2000, 0x4000, -0x4000]
        .iter()
        .any(|&turn| {
            let yaw = yaw_of(out.0, out.1).wrapping_add(turn as u16);
            let mut w = w.clone();
            (0..120).any(|_| {
                w.advance([Input::looking_at(Input::W, yaw, 0), Input::default()]);
                flat_between(start, w.players[0].pos).raw() > m(3).raw()
            })
        })
}

/// What holds a body in one corner: nothing, the rocks alone, or the rocks and
/// a stone of its own.
fn held_at(c: &Corner) -> Option<&'static str> {
    let mut w = world(Class::Elementalist);
    let o = w.map_origin();
    let into = yaw_of(c.out.0.neg(), c.out.1.neg());
    let p = &mut w.players[0];
    p.pos = V3::new(c.at.0, Fx::from_int(TOP / 100), c.at.1).sub(o);
    p.vel = V3::ZERO;
    p.grounded = true;
    for _ in 0..30 {
        w.advance([Input::looking_at(Input::W, into, 0), Input::default()]);
    }
    if !walks_out(&w, c.out) {
        return Some("the rocks alone");
    }
    // Looking into the corner and down, one press of the left button.
    for pitch in [-8000, -3000] {
        let mut w = w.clone();
        for f in 0..40 {
            let keys = if f < 2 { Input::LEFT } else { 0 };
            w.advance([Input::looking_at(keys, into, pitch), Input::default()]);
        }
        if !walks_out(&w, c.out) {
            return Some("the rocks and a raised stone");
        }
    }
    None
}

/// **No corner between our rocks holds a walking body.**
#[test]
fn a_body_walks_out_of_every_corner_between_our_rocks() {
    let found = corners();
    assert!(found.len() > 100, "only {} corners found", found.len());
    let notches = found.iter().filter(|c| c.of.0 == "mountain").count();
    assert!(notches >= 2, "the mountain's two feet cross: {notches}");
    let held = par(&found, held_at);
    let bad: Vec<String> = found
        .iter()
        .zip(held)
        .filter_map(|(c, h)| {
            h.map(|h| {
                format!(
                    "held by {h} at ({:.2}, {:.2}): {} and {}",
                    c.at.0.to_f32_for_render(),
                    c.at.1.to_f32_for_render(),
                    c.of.0,
                    c.of.1
                )
            })
        })
        .collect();
    eprintln!("{} corners, {} hold a body", found.len(), bad.len());
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// **Each animal of the open ground** stands on the lid, wakes when a fighter
/// comes, moves, and in a minute neither falls through it nor comes near the
/// drop. The fighter stands 30 m east of each home and takes no harm.
#[test]
fn every_animal_of_the_open_ground_wakes_stands_moves_and_keeps_off_the_drop() {
    use sim::shelf::open::fauna::HOMES;
    let top = m(underfall::layout::SHELF_TOP);
    let mut wrong = Vec::new();
    for h in HOMES {
        let mut w = world(Class::Champion);
        let spot = V3::new(m(h.x + 25), top, m(h.z));
        let mut first = None;
        let mut moved = Fx::ZERO;
        // The least it was over the land, asked from above: under its own
        // height one that has fallen through would find the cave's floor.
        let mut low = m(100);
        for _ in 0..60 * 60 {
            w.players[0].pos = spot;
            w.players[0].vel = V3::ZERO;
            w.players[0].health = 1000;
            w.players[1].pos = spot;
            w.advance([Input::default(), Input::default()]);
            let Some(slot) = w.bred.slot_of(h.kind) else {
                assert!(first.is_none(), "{} went back to rest", h.name);
                continue;
            };
            let p = w.bred.live[slot].pos();
            // Where it stands, not its record's place: in a rush that is where
            // the rush began, with the height of the ground it is over now.
            let on = sim::breed::world::stands(&w.bred.live[slot]);
            let land = w.terrain().relief_at(V3::new(on.x, top.add(m(100)), on.z));
            low = low.min(on.y.sub(land));
            assert!(
                !underfall::rent::open_to_sky(at_m(on).0, at_m(on).2),
                "{} is over the drop at {:?}",
                h.name,
                at_m(on)
            );
            let from = *first.get_or_insert(p);
            moved = moved.max(sim::math::wide_flat_dist(p, from));
        }
        let from = first.unwrap_or_else(|| panic!("{} never woke", h.name));
        eprintln!(
            "{}: woke at {:?}, went {:.1} m, least over the land {:.2}",
            h.name,
            at_m(from),
            moved.to_f32_for_render(),
            low.to_f32_for_render()
        );
        if low < Fx::ratio(-1, 100) {
            wrong.push(format!("{} fell through", h.name));
        }
        if moved <= m(2) {
            wrong.push(format!("{} never moved", h.name));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Walk toward a point, jumping when the walk stops getting anywhere: what a
/// player does at a low rock or a fallen trunk.
fn walks_and_hops(w: &mut World, to: (i32, i32)) -> bool {
    let (mut best, mut stuck) = (Fx::from_int(10_000), 0);
    for _ in 0..3600 {
        let (yaw, left) = toward(w, to);
        if left.raw() < m(2).raw() {
            return true;
        }
        if left.raw() < best.sub(Fx::ratio(1, 4)).raw() {
            (best, stuck) = (left, 0);
        } else {
            stuck += 1;
        }
        let mut keys = Input::W;
        if stuck % 40 > 20 {
            keys |= Input::SPACE;
        }
        w.advance([Input::looking_at(keys, yaw, 0), Input::default()]);
    }
    false
}

/// **Every mover and the Novice walk from the climb-out to each lure** of the
/// open ground, on real input. The animals are put away (the pool off): this
/// is about the ground.
#[test]
fn everyone_walks_from_the_exit_to_every_open_lure() {
    use sim::shelf::way;
    let m_of = |line: &[(i32, i32)]| line.to_vec();
    let out = vec![(-4400, 55900), (-5600, 53600), (-7600, 52800)];
    let routes: Vec<(&str, Vec<(i32, i32)>)> = vec![
        (
            "the seep",
            [out, vec![(-9800, 49000), (-11000, 46400)]].concat(),
        ),
        (
            "the great bones",
            [
                m_of(&way::FIRST_LEG),
                way::TO_MOUNTAIN[..4].to_vec(),
                vec![(-19600, 56200)],
            ]
            .concat(),
        ),
        (
            "the ring",
            [
                m_of(&way::FIRST_LEG),
                way::TO_PEG[..3].to_vec(),
                vec![(-10000, 63800), (-12500, 64800), (-14900, 63900)],
            ]
            .concat(),
        ),
        (
            "the thicket",
            [
                m_of(&way::FIRST_LEG),
                way::TO_MOUNTAIN[..4].to_vec(),
                vec![(-18700, 59800)],
            ]
            .concat(),
        ),
        // Down the crossing's two lines.
        (
            "the bones by the hole, from the climb-out",
            vec![
                (-4100, 55800),
                (-4000, 53700),
                (-4000, 42200),
                (-4000, 35400),
                (-4000, 26200),
                (-4000, 17200),
                (-4500, 10500),
                (-11200, 9000),
                (-11000, 3000),
            ],
        ),
    ];
    let mut bad = Vec::new();
    for (who, mut w) in climbers() {
        w.bred.on = false;
        for (name, route) in &routes {
            let mut w = at_the_exit(w.clone());
            for &p in route {
                if !walks_and_hops(&mut w, p) {
                    let at = w.players[0].pos.add(w.map_origin());
                    bad.push(format!(
                        "{who}: {name} stops short of {p:?} at {:?}",
                        at_m(at)
                    ));
                    break;
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A world with both seats played.
fn pair() -> World {
    let w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        2,
    );
    assert_eq!(w.present(), 2);
    w
}

/// Stand the two fighters at two points and step `frames`.
fn two_stand(w: &mut World, a: V3, b: V3, frames: u32) {
    for _ in 0..frames {
        for (p, at) in w.players.iter_mut().zip([a, b]) {
            p.pos = at;
            p.vel = V3::ZERO;
            p.health = 1000;
        }
        w.advance([Input::default(), Input::default()]);
    }
}

/// The two places a kind of the open ground lives: a spot 8 m from its home
/// on the lid, and one a metre from its home in the basin (four slots go to
/// the nearest); and a spot out of sight of both (one put back to rest is put back
/// unseen, `world::SEEN_FROM`).
fn both_homes(w: &World, kind: usize) -> (V3, V3, V3) {
    let (x, z) = sim::shelf::open::fauna::home(kind).unwrap();
    let lid = V3::new(m(x + 8), m(underfall::layout::SHELF_TOP), m(z));
    let (x, z) = sim::breed::homes::home(kind);
    let (x, z) = (m(x + 1), m(z));
    let basin = V3::new(x, w.terrain().relief_at(sim::atlas::lower_land(x, z)), z);
    (lid, basin, V3::new(m(-1400), m(190), m(1700)))
}

fn on_lid(p: V3) -> bool {
    p.y >= m(underfall::layout::SHELF_TOP - 1)
}

/// **One record, two homes**: woken on the lid, a kind stays there while a
/// second fighter stands at its basin home; with the roof's fighter gone it
/// is the basin's again; and woken below, the roof's fighter does not pull it
/// up.
#[test]
fn a_kind_awake_at_one_home_stays_while_a_fighter_is_at_the_other() {
    for h in sim::shelf::open::fauna::HOMES {
        let mut w = pair();
        let (lid, basin, far) = both_homes(&w, h.kind);
        two_stand(&mut w, lid, far, 60);
        let at = |w: &World| w.bred.slot_of(h.kind).map(|s| on_lid(w.bred.live[s].pos()));
        assert_eq!(at(&w), Some(true), "{}: not on the lid", h.name);
        for _ in 0..600 {
            two_stand(&mut w, lid, basin, 1);
            assert_eq!(at(&w), Some(true), "{}: it left the lid", h.name);
        }
        two_stand(&mut w, far, basin, 5);
        assert_eq!(at(&w), Some(false), "{}: not back below", h.name);
        for _ in 0..120 {
            two_stand(&mut w, lid, basin, 1);
            // It may roam below; it does not go up.
            assert_ne!(at(&w), Some(true), "{}: pulled up", h.name);
        }
    }
}

/// **Dead is dead, at both homes**: the pool keeps a slain kind by kind, so
/// one killed on the lid never wakes in the basin, and one killed below never
/// wakes on the lid.
#[test]
fn a_kind_killed_at_one_home_is_dead_at_the_other() {
    for h in sim::shelf::open::fauna::HOMES {
        for up_first in [true, false] {
            let mut w = pair();
            let (lid, basin, far) = both_homes(&w, h.kind);
            let (first, then) = if up_first { (lid, basin) } else { (basin, lid) };
            two_stand(&mut w, first, far, 60);
            let slot = w.bred.slot_of(h.kind).expect("awake");
            w.bred.hurt(slot, 1_000_000);
            two_stand(&mut w, far, far, 60);
            two_stand(&mut w, then, far, 120);
            assert!(
                w.bred
                    .slot_of(h.kind)
                    .is_none_or(|s| !w.bred.live[s].alive()),
                "{}: up again (killed on the lid: {up_first})",
                h.name
            );
        }
    }
}

/// **Room kept for the Creature lead's herd, its hunter and its prey**:
/// nothing of the open ground stands in these three boxes (x0, x1, z0, z1,
/// metres).
#[test]
fn the_open_ground_keeps_out_of_the_herds_boxes() {
    const KEPT: [(i32, i32, i32, i32); 3] = [
        (-320, -225, 480, 560),
        (-300, -210, 605, 680),
        (-330, -190, 390, 470),
    ];
    let inside = |x: i32, z: i32| {
        KEPT.iter()
            .any(|&(a, b, c, d)| x >= a && x <= b && z >= c && z <= d)
    };
    for s in sim::shelf::open::part().solids {
        for (x, z) in [
            (s.min.x, s.min.z),
            (s.min.x, s.max.z),
            (s.max.x, s.min.z),
            (s.max.x, s.max.z),
        ] {
            assert!(
                !inside(x.raw() >> 16, z.raw() >> 16),
                "a solid at {x:?} {z:?}"
            );
        }
    }
    for p in sim::shelf::open::plants() {
        assert!(!inside(p.x / 100, p.z / 100), "a plant at {} {}", p.x, p.z);
    }
    for h in sim::shelf::open::fauna::HOMES {
        assert!(!inside(h.x, h.z), "{}", h.name);
    }
}

/// **The first animal met answers a left click**: from where it is met on the
/// lid, every mover's left button and the Novice's punch take health off the
/// near grazer on real input, and in ten seconds of being hit it does not put
/// anyone near death. The Elementalist's is **held**: her tapped click is
/// Bolt, which goes through every body by design (`sim::bolt`).
#[test]
fn every_left_click_hits_the_near_grazer() {
    use sim::shelf::open::fauna;
    let h = fauna::HOMES[0];
    assert_eq!(h.name, "the near grazer");
    let mut wrong = Vec::new();
    for (who, w0) in climbers() {
        let held = who == "Elementalist";
        let mut best = (0, 0);
        for d in [20, 30, 50] {
            let mut w = w0.clone();
            w.players[0].pos = V3::new(m(h.x + 20), m(underfall::layout::SHELF_TOP), m(h.z));
            for _ in 0..30 {
                w.advance([Input::default(), Input::default()]);
            }
            let s = w.bred.slot_of(h.kind).expect("awake");
            let at = w.bred.live[s].pos();
            w.players[0].pos = V3::new(at.x.add(Fx::ratio(d, 10)), at.y, at.z);
            let (full, mine) = (w.bred.live[s].health, w.players[0].health);
            for f in 0..600u32 {
                let at = w.bred.live[s].pos();
                let me = w.players[0];
                let dv = at.sub(me.pos);
                let yaw = (sim::math::atan2_turns(dv.z, dv.x).raw() & 0xFFFF) as u16;
                let middle = V3::new(at.x, at.y.add(Fx::ONE), at.z);
                let pitch = sim::aim::look_onto_closely(me.pos, yaw, me.aloft, me.clear, middle);
                let press = f % 45 < if held { 25 } else { 4 };
                let keys = if press { Input::LEFT } else { 0 };
                w.advance([Input::looking_at(keys, yaw, pitch), Input::default()]);
            }
            let dealt = full - w.bred.live[s].health;
            let taken = mine - w.players[0].health;
            eprintln!(
                "{who} from {:.1} m: dealt {dealt} of {full}, took {taken} of {mine}",
                d as f32 / 10.0
            );
            if dealt as i32 > best.0 {
                best = (dealt as i32, taken);
            }
        }
        if best.0 == 0 {
            wrong.push(format!("{who} never hits it"));
        }
        if best.1 > w0.players[0].health / 2 {
            wrong.push(format!("{who} loses {} to it", best.1));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// **What is met first does no harm, and what bites is away from the
/// climb-out**: a fighter standing by the near grazer for twenty seconds, or
/// walking and running round it close by, loses nothing and is not gone at; and every other animal's ring keeps over sixty metres from
/// where a walker comes out. All of them keep west of x -40 and off the holes.
#[test]
fn the_first_animal_met_leaves_you_be_and_the_rest_keep_their_distance() {
    use sim::shelf::open::fauna::HOMES;
    let h = HOMES[0];
    let mut w = world(Class::Champion);
    let at = V3::new(m(h.x + 3), m(underfall::layout::SHELF_TOP), m(h.z));
    for _ in 0..1200 {
        w.players[0].pos = at;
        w.advance([Input::default(), Input::default()]);
    }
    assert_eq!(
        w.players[0].health,
        world(Class::Champion).players[0].health
    );
    // Its eyes see what moves, so moving is what it would answer.
    for keys in [Input::W, Input::W | Input::SHIFT] {
        let mut w = world(Class::Champion);
        w.players[0].pos = V3::new(m(h.x + 12), m(underfall::layout::SHELF_TOP), m(h.z));
        let full = w.players[0].health;
        let mut rushed = 0;
        for f in 0..1800u32 {
            let yaw = (f * 65536 / 600) as u16;
            w.advance([Input::looking_at(keys, yaw, 0), Input::default()]);
            if let Some(s) = w.bred.slot_of(h.kind) {
                rushed += (w.bred.live[s].act == 3) as u32;
            }
        }
        assert!(w.bred.slot_of(h.kind).is_some(), "it was awake");
        assert_eq!(w.players[0].health, full, "hurt by it, keys {keys}");
        assert_eq!(rushed, 0, "it wound up {rushed} frames, keys {keys}");
    }
    for h in &HOMES {
        assert!(h.x + h.beat <= -40, "{} comes east of x -40", h.name);
        assert!(!underfall::rent::open_to_sky(h.x, h.z), "{}", h.name);
    }
    for h in &HOMES[1..] {
        let (dx, dz) = ((h.x + 27) as f32, (h.z - 565) as f32);
        let near = dx.hypot(dz) - h.beat as f32;
        assert!(near > 60.0, "{} comes within {near:.0} m", h.name);
    }
}

/// **What walks its ring walks**: with nobody near, none of the wanderers stops
/// and sets off again every few frames, its legs starting over each time (a blind
/// walk of 2026-12-24 saw the near grazer do it every other frame).
#[test]
fn a_wanderer_keeps_walking_its_ring() {
    let mut wrong = Vec::new();
    for h in sim::shelf::open::fauna::HOMES {
        let mut w = world(Class::Champion);
        // Near enough to wake it, too far to stop it walking.
        let off = h.beat + 25;
        let at = V3::new(m(h.x + off), m(underfall::layout::SHELF_TOP), m(h.z));
        let (mut stops, mut walked, mut awake, mut was) = (0, 0, 0, 0u8);
        for f in 0..1500 {
            w.players[0].pos = at;
            w.players[0].health = 1000;
            w.advance([Input::default(), Input::default()]);
            let Some(s) = w.bred.slot_of(h.kind) else {
                continue;
            };
            let act = w.bred.live[s].act;
            if f > 300 {
                awake += 1;
                walked += (act == 1) as u32;
                stops += (was == 1 && act == 0) as u32;
            }
            was = act;
        }
        println!("{}: awake {awake}, walking {walked}, stops {stops}", h.name);
        if stops > 12 {
            wrong.push((h.name, stops));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
