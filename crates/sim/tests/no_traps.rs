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
        // Up to speed, along +x, on the flat.
        let look = |keys: u16| Input::looking_at(keys, 0, 0);
        for _ in 0..40 {
            w.advance([look(Input::W), Input::default()]);
        }
        let p0 = w.players[0].pos;
        w.advance([look(Input::W), Input::default()]);
        speed = w.players[0].pos.x.sub(p0.x).div(DT);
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
                p.x.sub(start.x).raw(),
                p.z.sub(start.z).raw(),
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
    let floor = terr.relief_at(p.x, p.z);
    if !terr.on_land(p.x, p.z) || p.y.sub(floor).abs().raw() > Fx::ratio(3, 10).raw() {
        return true;
    }
    let e = Fx::ratio(1, 2);
    let h = |x: Fx, z: Fx| terr.relief_at(x, z);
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

/// Where a walk from node `from` toward each neighbour comes to rest, and
/// how many of the eight went nowhere (an edge of the footing).
fn walks_from(terr: &Terrain, from: V3, speed: Fx) -> (Vec<V3>, usize) {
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
        let ends = par(&frontier, |&id| {
            walks_from(terr, g.at[id as usize], speed).0
        });
        let mut next = Vec::new();
        for (&id, ends) in frontier.iter().zip(ends) {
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
    let dirs = bearings();
    let stuck = reach_goal(g, home);
    let mut frontier: Vec<u32> = (0..g.at.len() as u32)
        .filter(|&i| !stuck[i as usize])
        .collect();
    for &id in &frontier {
        g.jumped[id as usize] = true;
    }
    while !frontier.is_empty() {
        let ends = par(&frontier, |&id| {
            let from = g.at[id as usize];
            let (mut out, failed) = walks_from(terr, from, mover.speed);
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

fn all_traps() -> (Graph, Vec<Trap>) {
    let w = world(Class::Champion);
    let terr = w.terrain();
    let spawn = w.players[0].pos;
    let movers: Vec<Mover> = MOVERS.iter().map(|&c| measure(c)).collect();
    let slowest = movers.iter().map(|m| m.speed.raw()).min().unwrap();
    let t0 = std::time::Instant::now();
    let walked = flood_walk(&terr, spawn, Fx::from_raw(slowest));
    eprintln!(
        "walked: {} nodes in {:.1}s",
        walked.at.len(),
        t0.elapsed().as_secs_f32()
    );
    let mut all = Vec::new();
    for mover in &movers {
        let t = std::time::Instant::now();
        let (traps, n) = traps_for(&terr, spawn, &walked, mover);
        eprintln!(
            "{:?}: {} nodes, {} traps, {:.1}s",
            mover.class,
            n,
            traps.len(),
            t.elapsed().as_secs_f32()
        );
        all.extend(traps);
    }
    (walked, all)
}

/// What the flood is held to have seen, so that a flood that went nowhere
/// does not pass for a place with nothing wrong in it.
fn assert_it_went_where_players_go(g: &Graph) {
    let went = |f: &dyn Fn(V3) -> bool| g.at.iter().any(|&p| f(p));
    let flat = |p: V3| ((p.x.raw() >> 16), (p.z.raw() >> 16), (p.y.raw() >> 16));
    assert!(g.at.len() > 200_000, "the flood was {} nodes", g.at.len());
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
        went(&|p| flat(p).1 > 900),
        "the far plain under the Shelf is walked to"
    );
}

#[test]
fn nothing_traps() {
    let (walked, traps) = all_traps();
    assert_it_went_where_players_go(&walked);
    let report: Vec<String> = traps
        .iter()
        .map(|t| {
            format!(
                "{:?}: {} cells at x {:?} z {:?} y {:?} m",
                t.class, t.nodes, t.x, t.z, t.y
            )
        })
        .collect();
    assert!(
        traps.is_empty(),
        "places a walk gets a mover into and a walk and a jump do not get it out of:\n{}",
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

/// **PLACEHOLDER: the Novice's limits** (the Underfall lead's first numbers:
/// walks 7 m/s, "a plain held jump of about 4.0 m", one dodge of 3.5 m, no
/// wall-jump, no class abilities). The Novice is not a `Class`, so it cannot
/// be run through the sim the way `MOVERS` are; its jump is synthesised here
/// as a ballistic arc under the game's own gravity and replayed through the
/// same real collision (`jump`) as a recorded one. These numbers live in this
/// file only -- not in the Oven, not in shared code -- until the class exists.
///
/// **Which reading of "4.0 m"**: the test models reach as a *trajectory*
/// (rise and length both), so the figure could be how high or how far. The
/// movers measure (`measure`) as: Champion, the lowest, a full hold rises
/// 3.97 m (the fight-space doc's J = 3.9 m is a *height*); a tap 1.39 m. The
/// stricter reading is *length*: 4.0 m flown at 7 m/s is 0.571 s in the air,
/// and under gravity 42 m/s^2 that arc peaks at g*(t/2)^2/2 = 1.71 m. That is
/// both a shorter reach and a lower rise than the height reading (3.9 m up
/// and 6.0 m long), and it is physically consistent (no arc is invented: it is
/// the flat-ground arc of that length). The arc is plain gravity throughout,
/// not the hold's discounted gravity, which is the shorter-flying choice too.
/// So `NOVICE_JUMP_LEN` is the figure used and the rise follows from it.
/// The tap and the short hold are the Champion's shares of its full hold
/// (1.39/3.97 and 2.28/3.97 of the rise), scaled the same way.
///
/// The dodge (3.5 m) is not modelled: it is a grounded dash, which carries no
/// further across a gap than a walk does, and the walk and jump already
/// over-credit nothing; leaving it out is the stricter choice. No wall-jump.
const NOVICE_SPEED_MPS: i32 = 7;
/// How far a plain held jump flies on the flat, metres (the stricter reading).
const NOVICE_JUMP_LEN: (i32, i32) = (4, 1);
/// A tap and a short hold, as shares of the full rise (parts per 100).
const NOVICE_JUMP_SHARES: [i32; 3] = [35, 57, 100];

/// The Novice's jumps: arcs of the same flight time scaled by share; the
/// full one is `NOVICE_JUMP_LEN` long at the walk speed.
fn novice() -> Mover {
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
#[test]
fn nothing_traps_the_novice() {
    let w = world(Class::Champion);
    let terr = w.terrain();
    let spawn = w.players[0].pos;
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
        top < m(2).raw(),
        "the Novice's full hold rises {} raw, under 2 m",
        top
    );
    // The walk is the movers' own (a walk is a walk: 7 m/s for the Novice too).
    let walked = flood_walk(&terr, spawn, mover.speed);
    assert_it_went_where_players_go(&walked);
    let (traps, _n, g, bad_clumps) = novice_traps(&terr, spawn, &walked, &mover);
    for (t, c) in traps.iter().zip(&bad_clumps) {
        let (rim_lo, rim_hi) = rim_of(&terr, &g, c);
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
    assert!(
        traps.is_empty(),
        "{} pockets the Novice walks into and cannot get out of",
        traps.len()
    );
}
