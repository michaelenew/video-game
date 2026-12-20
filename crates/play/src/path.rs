//! **The path-taking reflex**: `do goto <x> <z>`, and `do approach` from far.
//!
//! A skilled player crossing a level does not walk at the goal. They walk to
//! the edge, look at what is below or across, and either step off (a drop of
//! nine metres or less is free) or run and jump at the next top. This does
//! the same, and asks the same things of the game:
//!
//! * **Where can I stand?** Only the terrain answers (`World::terrain()`,
//!   `Terrain::ground_under`): the tops round the fighter, sampled on rings.
//!   Nothing walks a table of boxes.
//! * **Will that work?** The simulation answers. A leg is *rehearsed* on a
//!   clone of the world with the same hand (`hunt::hand::Governor`) the real
//!   frames go through, and is taken only if the clone stands on the top, with
//!   no health lost. This is the recipe of `sim`'s `tests/pilot` (the stand-in
//!   the level checks walk their routes with: run at the middle of the top,
//!   jump at the edge and hold it, steer at the middle, brake once over it, or
//!   back off first for a run-up), grid of tries and all, as a closed loop a
//!   body can play from where it stands rather than from a teleport. `hunt`
//!   has no movement search of its own: its hunters fight on one floor.
//! * **No aiming.** Nothing here points an ability; the crosshair is only the
//!   direction of travel, level.
//!
//! **The way is searched, not guessed**: `plan` is a best-first search over
//! rehearsed landings (cost = frames + health, heuristic = distance and height
//! still to come down), so a fold-back or a switchback, which first goes away
//! from the goal, is found as readily as a straight way down.
//!
//! The rehearsals are the play tool's cost, not the simulation's: they clone
//! a `World` and advance it, and a plan's list of candidates is a `Vec`. The
//! live frames allocate nothing here. See `docs/world/playbook/tools/play.md`.

use hunt::hand::Governor;
use sim::fixed::Fx;
use sim::{Input, V3, World};

use crate::{flat_gap, m};

/// Frames of rehearsal one plan may spend, over the whole search.
const BUDGET: u32 = 90_000;
/// Nodes (rehearsed landings) one plan may expand.
const NODES: usize = 60;
/// Tops tried from one node: the best of each direction first, then the rest.
const FANOUT: usize = 14;
/// What a lost point of health is worth in frames of walking.
const HURT: f32 = 4.0;
/// What a metre of height still to come down is worth in frames: the way
/// down is not shorter for being straight, and a fold-back is not further
/// from it.
const PER_DROP: f32 = 6.0;
/// What a metre still to climb to the goal is worth in frames (round 11):
/// a stair is about 35 frames a metre of rise (a slab of 1.7 m in 60), so a
/// goal up a stair is not nearer from the foot of the face than from the
/// stair's first slab, and the search takes the stair rather than sitting
/// at the foot. Down is `PER_DROP`; this is the other way.
const PER_CLIMB: f32 = 30.0;
/// Frames of walking a metre of the straight distance is worth (the
/// heuristic: a run is about eight metres a second).
const PER_METRE: f32 = 7.5;
/// How far a straight run is planned at once, metres.
const STRAIGHT: f32 = 24.0;
/// The rings round the fighter the next top is looked for on, metres.
const RINGS: [f32; 5] = [2.5, 4.0, 5.5, 7.0, 9.0];
/// A drop that costs nothing (`Oven::FallFree`), metres, with a margin.
const FREE_DROP: f32 = 8.5;
/// How near a creature that can hurt a plan lands or runs, metres: the
/// planner keeps this much between a leg and any live monster, unless the
/// fighter or the goal is already inside it (then that one is not kept from).
const MARGIN: f32 = 14.0;
/// Within this of the goal a leg may land inside the margin: the goal itself
/// is where it is.
const CLOSE: f32 = 8.0;
/// How many metres of the way a metre of climb to the goal counts for.
const PROGRESS_PER_CLIMB: f32 = 3.0;
/// No progress for this long is "stuck": twenty-five seconds.
const PATIENCE: u32 = 1500;

/// One stretch of the way: a walk to a point, or a hop to a top.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leg {
    /// Where it ends, in the map's coordinates (the world's moves with a
    /// change of place; this does not).
    to: V3,
    /// Run and jump at the first edge on the line.
    jump: bool,
    /// Brake in the air once over the top.
    coast: bool,
    /// A point to walk back to first, for a run-up (map coordinates).
    back: Option<V3>,
    jumped: bool,
    aloft: bool,
    /// The way faced while the target was still ahead: held over it, so the
    /// look does not whip round when the body passes above the point.
    face: Option<u16>,
    age: u16,
    /// Frames after which the leg is given up.
    cap: u16,
}

impl Leg {
    fn walk(to: V3) -> Leg {
        Leg {
            to,
            jump: false,
            coast: false,
            back: None,
            jumped: false,
            aloft: false,
            face: None,
            age: 0,
            cap: 140,
        }
    }

    fn hop(to: V3, coast: bool, back: Option<V3>) -> Leg {
        Leg {
            jump: true,
            coast,
            back,
            ..Leg::walk(to)
        }
    }

    /// The turn that faces `v` (the wire's sixteen bits).
    fn yaw(v: V3) -> u16 {
        (sim::math::atan2_turns(v.z, v.x).raw() & 0xFFFF) as u16
    }

    /// What the leg wants this frame. A pure function of the leg and the
    /// world, so playing it live is what was rehearsed.
    fn step(&mut self, w: &World) -> Input {
        let me = &w.players[0];
        let o = w.map_origin();
        self.age = self.age.saturating_add(1);
        if !me.grounded {
            self.aloft = true;
        }
        if let Some(b) = self.back {
            let b = b.sub(o);
            if flat_gap(me.pos, b) > 0.6 && self.age < 90 {
                return Input::looking_at(Input::W, Leg::yaw(b.sub(me.pos)), 0);
            }
            self.back = None;
            self.age = 0;
        }
        let to = self.to.sub(o);
        let mut aim = Leg::yaw(to.sub(me.pos));
        if !me.grounded && flat_gap(me.pos, to) < 2.0 {
            aim = self.face.unwrap_or(aim);
        } else {
            self.face = Some(aim);
        }
        let ground = w.terrain();
        if self.jump && !self.jumped && me.grounded {
            // At the edge: the ground a stride on is under the feet.
            let dir = V3::from_turns(Fx::from_raw(aim as i32));
            let at = me.pos.add(dir.scale(Fx::ratio(45, 100)));
            let below = ground.ground_under(V3::new(at.x, me.pos.y.add(Fx::ratio(1, 10)), at.z));
            // A top above the feet is jumped for from the first stride: the
            // face it will meet is not always under the point a stride on.
            let up = m(to.y.sub(me.pos.y)) > 0.6;
            if m(me.pos.y.sub(below)) > 0.8 || up || self.age > 150 {
                self.jumped = true;
            }
        }
        let hanging = me.ledge.is_some();
        let mut bits = Input::W;
        if self.jumped && !hanging {
            bits |= Input::SPACE;
            // Over the top: let the run go.
            if self.coast {
                let over = ground.ground_under(me.pos).sub(to.y).abs();
                if over.raw() < Fx::ratio(4, 10).raw() && m(to.y.sub(me.pos.y)) < 0.5 {
                    bits = (bits & !Input::W) | Input::S;
                }
            }
        }
        Input::looking_at(bits, aim, 0)
    }

    /// `Some(true)` arrived, `Some(false)` it will not be, `None` going on.
    fn status(&self, w: &World) -> Option<bool> {
        let me = &w.players[0];
        if me.health <= 0 || self.age > self.cap {
            return Some(false);
        }
        if !me.grounded || self.back.is_some() {
            return None;
        }
        let to = self.to.sub(w.map_origin());
        let near = flat_gap(me.pos, to);
        let dy = m(me.pos.y.sub(to.y)).abs();
        let radius = if self.jump { 5.0 } else { 1.0 };
        if dy < 0.7 && near < radius && (self.aloft || near < 1.0) {
            return Some(true);
        }
        if self.aloft && self.age > 6 {
            // Down, and not on it.
            return Some(false);
        }
        None
    }
}

/// How a rehearsal ended, and where it left the body: the world and the hand
/// as they are the frame it finished, which is where the next leg starts.
struct Tried {
    ok: bool,
    lost: i32,
    frames: u32,
    end: Option<(Box<World>, Governor)>,
}

/// Play `leg` on a clone of the world, through a clone of the hand.
fn rehearse(w: &World, gov: &Governor, leg: Leg, budget: &mut u32) -> Tried {
    let mut w = Box::new(w.clone());
    let mut gov = *gov;
    let mut leg = leg;
    let mut frames = 0;
    let hp = w.players[0].health;
    loop {
        if *budget == 0 {
            return Tried {
                ok: false,
                lost: 0,
                frames,
                end: None,
            };
        }
        *budget -= 1;
        frames += 1;
        let want = leg.step(&w);
        let sent = gov.step(&w.players[0], want);
        let was = w.players[0].pos;
        w.advance([sent, Input::default()]);
        let me = &w.players[0];
        let lost = hp - me.health;
        // Put back (dead and stood up again) is a long step in one frame.
        if me.health > hp || flat_gap(me.pos, was) > 8.0 {
            return Tried {
                ok: false,
                lost: 1000,
                frames,
                end: None,
            };
        }
        if let Some(ok) = leg.status(&w) {
            return Tried {
                ok,
                lost,
                frames,
                end: ok.then_some((w, gov)),
            };
        }
    }
}

/// A walk's state across frames: the leg in hand and how the goal is going.
#[derive(Clone, Debug, Default)]
pub(crate) struct Path {
    leg: Option<Leg>,
    /// The rest of the planned way, in the order it is walked.
    queue: std::collections::VecDeque<Leg>,
    best: f32,
    mark: u32,
    started: bool,
    /// The goal's ground height (the world's), for the climb still to do.
    goal_y: f32,
}

/// Why a path stopped.
pub(crate) enum Stop {
    Arrived(f32),
    Stuck(String),
}

impl Path {
    pub(crate) fn active(&self) -> bool {
        self.started
    }

    /// The next frame toward `goal` (map coordinates, flat), or why not.
    pub(crate) fn frame(
        &mut self,
        w: &World,
        gov: &Governor,
        goal: V3,
        arrive: f32,
    ) -> Result<Input, Stop> {
        let me = &w.players[0];
        let goal = goal.sub(w.map_origin());
        let flat = flat_gap(me.pos, goal);
        if !self.started {
            let top =
                w.terrain()
                    .ground_under(V3::new(goal.x, me.pos.y.add(Fx::from_int(3)), goal.z));
            *self = Path {
                goal_y: m(top),
                started: true,
                ..Path::default()
            };
            self.best = flat + PROGRESS_PER_CLIMB * (self.goal_y - m(me.pos.y)).max(0.0);
            self.mark = w.frame;
        }
        // **Nearer, counting the climb** (round 11): a stair up to a goal
        // above the walker goes sideways along each face, away from the goal
        // on the flat, and is progress by the metre it rises: a metre to
        // climb counts as three metres of the way (`PROGRESS_PER_CLIMB`), so
        // a slab's rise outweighs its run.
        let d = flat + PROGRESS_PER_CLIMB * (self.goal_y - m(me.pos.y)).max(0.0);
        if flat <= arrive && me.grounded {
            return Err(Stop::Arrived(flat));
        }
        if d < self.best - 2.0 {
            self.best = d;
            self.mark = w.frame;
        } else if w.frame.saturating_sub(self.mark) > PATIENCE {
            return Err(Stop::Stuck(format!(
                "no nearer the goal for {}s (best {:.0} m off, now {:.0} m)",
                PATIENCE / 60,
                self.best,
                d
            )));
        }
        if let Some(mut leg) = self.leg {
            if leg.status(w).is_none() {
                let input = leg.step(w);
                self.leg = Some(leg);
                return Ok(input);
            }
            self.leg = None;
            if leg.status(w) == Some(false) {
                // It did not land as rehearsed: the rest of the way is void.
                self.queue.clear();
            }
        }
        if me.grounded
            && let Some(mut leg) = self.queue.pop_front()
        {
            let input = leg.step(w);
            self.leg = Some(leg);
            return Ok(input);
        }
        let aim = Leg::yaw(goal.sub(me.pos));
        if !me.grounded {
            // Between legs in the air (a push, a fall): nothing to plan from.
            return Ok(Input::looking_at(0, aim, 0));
        }
        let mut legs = plan(w, gov, goal)?;
        let mut leg = legs.remove(0);
        self.queue = legs.into();
        let input = leg.step(w);
        self.leg = Some(leg);
        Ok(input)
    }
}

/// The unit direction `k` of `n` round the circle.
fn ring(k: u32, n: u32) -> V3 {
    V3::from_turns(Fx::from_raw((65536 * k / n) as i32))
}

/// A point `d` metres from `from` along `dir` (flat), in `Fx`.
fn along(from: V3, dir: V3, d: f32) -> V3 {
    from.add(dir.scale(Fx::ratio((d * 100.0) as i32, 100)))
}

/// The unit flat direction from `a` toward `b`.
fn toward(a: V3, b: V3) -> V3 {
    let (dx, dz) = (f64::from(m(b.x.sub(a.x))), f64::from(m(b.z.sub(a.z))));
    let len = dx.hypot(dz);
    if len == 0.0 {
        return V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    }
    // Direct, not `normalized`: the difference can be hundreds of metres.
    V3::new(
        Fx::from_raw((dx / len * 65536.0) as i32),
        Fx::ZERO,
        Fx::from_raw((dz / len * 65536.0) as i32),
    )
}

/// Where a search has been: a body's landing, the way to it, and its cost.
struct Node {
    world: Box<World>,
    gov: Governor,
    parent: usize,
    leg: Option<Leg>,
    /// Frames spent and health priced in frames, from the start.
    g: f32,
    /// Straight distance to the goal, metres.
    left: f32,
    /// Height still to come down to the goal's ground, metres.
    high: f32,
    /// Height still to climb up to the goal's ground, metres.
    climb: f32,
}

impl Node {
    /// Cost so far plus the guess at what is left.
    fn cost(&self) -> f32 {
        self.g + self.left * PER_METRE + self.high * PER_DROP + self.climb * PER_CLIMB
    }
}

/// A cell of the map's top surfaces: where a body can have been.
fn cell(p: V3) -> (i32, i32, i32) {
    (
        (m(p.x) / 3.0).floor() as i32,
        (m(p.z) / 3.0).floor() as i32,
        (m(p.y) / 2.0).floor() as i32,
    )
}

/// The tops a body at `at` might go to next: on rings, each with whether a
/// void lies between, a direction at a time so the search has somewhere
/// away from the goal to go as well as toward it.
fn candidates(w: &World, goal: V3) -> Vec<(V3, bool)> {
    let me = &w.players[0];
    let keep = keep_from(w, goal);
    let ground = w.terrain();
    let swimming = deep_water(&ground, me.pos);
    let up = |p: V3, h: f32| V3::new(p.x, me.pos.y.add(Fx::ratio((h * 100.0) as i32, 100)), p.z);
    let mut spots: Vec<(f32, usize, V3, bool)> = Vec::new();
    for r in RINGS {
        for k in 0..24 {
            let p = along(me.pos, ring(k, 24), r);
            let y = ground.ground_under(up(p, 2.0));
            let dy = m(y.sub(me.pos.y));
            if !(-FALL_LIMIT..=2.3).contains(&dy) {
                continue;
            }
            let there = V3::new(p.x, y, p.z);
            if !swimming && deep_water(&ground, there) {
                continue;
            }
            if near_any(&keep, there) && flat_gap(there, goal) > CLOSE {
                continue;
            }
            if spots
                .iter()
                .any(|(_, _, s, _)| flat_gap(*s, there) < 2.0 && m(s.y.sub(y)).abs() < 0.5)
            {
                continue;
            }
            // Is there a void between? Samples along the way under both ends.
            let floor = me.pos.y.min(y).sub(Fx::ratio(1, 2));
            let mut gap = false;
            let steps = (r * 2.0) as u32;
            for i in 1..steps {
                let s = along(me.pos, toward(me.pos, there), i as f32 * 0.5);
                if ground.ground_under(up(s, 2.0)).raw() < floor.raw() {
                    gap = true;
                    break;
                }
            }
            let drop = (-dy - FREE_DROP).max(0.0);
            let score = flat_gap(there, goal) + drop * 1.5 + dy.max(0.0);
            spots.push((score, (k * 16 / 24) as usize % 16, there, gap));
        }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut taken = [false; 16];
    let mut out: Vec<(V3, bool)> = Vec::new();
    for (_, sector, there, gap) in &spots {
        if !taken[*sector] {
            taken[*sector] = true;
            out.push((*there, *gap));
        }
    }
    for (_, _, there, gap) in &spots {
        if out.len() >= FANOUT {
            break;
        }
        if !out.iter().any(|(t, _)| t.x == there.x && t.z == there.z) {
            out.push((*there, *gap));
        }
    }
    out.truncate(FANOUT);
    out
}

/// The legs that might reach `there` from `me`, cheapest first.
fn legs_to(w: &World, there: V3, gap: bool) -> Vec<Leg> {
    let me = &w.players[0];
    let o = w.map_origin();
    let ground = w.terrain();
    let to = there.add(o);
    if !gap {
        // A step up a person cannot walk is a hop, on a ragged edge as on a
        // ledge: try the walk first, the jump after.
        if m(there.y.sub(me.pos.y)) > 0.6 {
            return vec![Leg::walk(to), Leg::hop(to, false, None)];
        }
        return vec![Leg::walk(to)];
    }
    let back = |far: f32| {
        let b = along(me.pos, toward(there, me.pos), far);
        let p = V3::new(b.x, me.pos.y.add(Fx::ratio(1, 10)), b.z);
        let level = ground.ground_under(p).sub(me.pos.y).abs();
        (level.raw() < Fx::ratio(1, 2).raw()).then(|| V3::new(b.x, me.pos.y, b.z).add(o))
    };
    let mut legs = vec![Leg::hop(to, false, None), Leg::hop(to, true, None)];
    if let Some(b) = back(3.0) {
        legs.push(Leg::hop(to, false, Some(b)));
        legs.push(Leg::hop(to, true, Some(b)));
    }
    if let Some(b) = back(6.0) {
        legs.push(Leg::hop(to, false, Some(b)));
    }
    legs
}

/// The live monsters a leg keeps [`MARGIN`] from: every one the fighter and
/// is outside of. (A hunt fought on purpose is not planned round; a goal
/// beside the creature is still reached, by the last [`CLOSE`] metres.)
fn keep_from(w: &World, _goal: V3) -> Vec<V3> {
    let me = w.players[0].pos;
    w.monsters
        .iter()
        .flatten()
        .filter(|mon| mon.alive())
        .map(|mon| mon.pos)
        .filter(|p| flat_gap(*p, me) > MARGIN)
        .collect()
}

fn near_any(keep: &[V3], p: V3) -> bool {
    keep.iter().any(|k| flat_gap(*k, p) <= MARGIN)
}

/// Is there water over a head at this point (`sim::water`)? A goto's way
/// does not run through it: a body there swims, slowly, at the surface.
fn deep_water(ground: &sim::arena::Terrain, p: V3) -> bool {
    ground
        .water_depth_at(p.x, p.z)
        .is_some_and(|d| d.raw() >= sim::tuning::water_swim_from().raw())
}

/// The straight run toward the goal, as far as the ground stays level.
fn straight(w: &World, goal: V3) -> Option<V3> {
    let me = &w.players[0];
    let ground = w.terrain();
    // A body already in deep water may go on through it, to the bank.
    let swimming = deep_water(&ground, me.pos);
    let here = flat_gap(me.pos, goal);
    let up = |p: V3, h: f32| V3::new(p.x, me.pos.y.add(Fx::ratio((h * 100.0) as i32, 100)), p.z);
    let dir = toward(me.pos, goal);
    let mut reach = 0.0f32;
    let mut last = me.pos.y;
    let limit = STRAIGHT.min(here);
    while reach < limit {
        let next = reach + 1.0;
        let p = along(me.pos, dir, next);
        let g = ground.ground_under(up(p, 0.6));
        if m(g.sub(last)).abs() > 0.7 {
            break;
        }
        // Not into water over a head: it is swum, and a goto does not swim.
        if !swimming && deep_water(&ground, p) {
            break;
        }
        last = g;
        reach = next;
    }
    let reach = if reach >= limit { limit } else { reach - 1.0 };
    let keep = keep_from(w, goal);
    let clear = |d: f32| {
        let p = along(me.pos, dir, d);
        !near_any(&keep, p) || flat_gap(p, goal) <= CLOSE
    };
    let reach = if (1..=reach as u32).all(|i| clear(i as f32)) && clear(reach) {
        reach
    } else {
        0.0
    };
    (reach >= 1.5).then(|| {
        let p = along(me.pos, dir, reach);
        V3::new(p.x, ground.ground_under(up(p, 0.6)), p.z).add(w.map_origin())
    })
}

/// Choose the way on: a best-first search over rehearsed landings.
///
/// Each node is a body standing where a rehearsed leg left it (the world and
/// the hand as they were that frame). A node is expanded by trying the straight
/// run toward the goal and the tops round it in every direction -- not only
/// the nearer ones, which is what a fold-back needs -- and keeping those whose
/// rehearsal lands whole. Cost is frames walked plus health lost; the
/// heuristic is the straight distance at a run. Caps: `NODES` expansions and
/// `BUDGET` rehearsal frames per plan, `FANOUT` tops per node, a 2.5 m by
/// 1.5 m cell closed once reached. The whole chain of legs is returned, to be
/// walked as rehearsed and replanned when a leg fails.
fn plan(w: &World, gov: &Governor, goal: V3) -> Result<Vec<Leg>, Stop> {
    let me = &w.players[0];
    let start = flat_gap(me.pos, goal);
    let mut budget = BUDGET;
    let low = m(w
        .terrain()
        .ground_under(V3::new(goal.x, me.pos.y.add(Fx::from_int(3)), goal.z)));
    let mut nodes: Vec<Node> = vec![Node {
        world: Box::new(w.clone()),
        gov: *gov,
        parent: 0,
        leg: None,
        g: 0.0,
        left: start,
        high: (m(me.pos.y) - low).max(0.0),
        climb: (low - m(me.pos.y)).max(0.0),
    }];
    let mut open: Vec<usize> = vec![0];
    let mut closed: std::collections::HashMap<(i32, i32, i32), f32> = Default::default();
    closed.insert(cell(me.pos), 0.0);
    let mut expanded = 0;
    let mut goal_node = None;
    'search: while expanded < NODES && budget > 0 {
        // Lowest estimated total cost first.
        let Some(at) = (0..open.len()).min_by(|&a, &b| {
            let f = |i: usize| nodes[open[i]].cost();
            f(a).total_cmp(&f(b))
        }) else {
            break;
        };
        let id = open.swap_remove(at);
        expanded += 1;
        let (nw, ngov, ng) = {
            let n = &nodes[id];
            (n.world.clone(), n.gov, n.g)
        };
        let nme = &nw.players[0];
        let mut tries: Vec<Leg> = Vec::new();
        if let Some(to) = straight(&nw, goal) {
            tries.push(Leg {
                cap: 330,
                ..Leg::walk(to)
            });
        }
        for (there, gap) in candidates(&nw, goal) {
            if closed.contains_key(&cell(there)) {
                continue;
            }
            // One landing a top: the cheapest variant that comes down whole.
            let mut hurt: Option<(i32, Tried, Leg)> = None;
            let mut landed = false;
            for leg in legs_to(&nw, there, gap) {
                let t = rehearse(&nw, &ngov, leg, &mut budget);
                if t.ok && t.lost == 0 {
                    expand(
                        &mut nodes,
                        &mut open,
                        &mut closed,
                        id,
                        ng,
                        leg,
                        t,
                        goal,
                        low,
                    );
                    landed = true;
                    break;
                }
                if t.ok && hurt.as_ref().is_none_or(|(l, _, _)| t.lost < *l) {
                    hurt = Some((t.lost, t, leg));
                }
                if budget == 0 {
                    break;
                }
            }
            if !landed
                && let Some((lost, t, leg)) = hurt
                && lost <= HURT_LIMIT
                && nme.health - lost >= nme.full_health() / 2
            {
                expand(
                    &mut nodes,
                    &mut open,
                    &mut closed,
                    id,
                    ng,
                    leg,
                    t,
                    goal,
                    low,
                );
            }
            if budget == 0 {
                break;
            }
        }
        for leg in tries {
            let t = rehearse(&nw, &ngov, leg, &mut budget);
            if t.ok && t.lost == 0 {
                expand(
                    &mut nodes,
                    &mut open,
                    &mut closed,
                    id,
                    ng,
                    leg,
                    t,
                    goal,
                    low,
                );
            }
        }
        if let Some(n) = (1..nodes.len()).find(|&i| nodes[i].left <= ARRIVE_AT) {
            goal_node = Some(n);
            break 'search;
        }
    }
    // The goal; failing that the most promising landing still open (lowest
    // cost-so-far plus distance left), which the next plan carries on from;
    // and if nothing is open, the landing nearest the goal if that is nearer
    // than the start.
    let best = goal_node
        .or_else(|| {
            open.iter().copied().min_by(|&a, &b| {
                let f = |i: usize| nodes[i].cost();
                f(a).total_cmp(&f(b))
            })
        })
        .or_else(|| {
            (1..nodes.len())
                .min_by(|&a, &b| nodes[a].left.total_cmp(&nodes[b].left))
                .filter(|&i| nodes[i].left < start - 1.0)
        });
    let Some(mut i) = best else {
        return Err(Stop::Stuck(format!(
            "no way on from here: {} landings tried from {} places, no open landing left{}",
            nodes.len() - 1,
            expanded,
            if budget == 0 || expanded >= NODES {
                " (out of search)"
            } else {
                ""
            }
        )));
    };
    let mut legs = Vec::new();
    while i != 0 {
        legs.push(nodes[i].leg.expect("a landing has its leg"));
        i = nodes[i].parent;
    }
    legs.reverse();
    Ok(legs)
}

/// How near the goal a landing is the goal's, metres.
const ARRIVE_AT: f32 = 2.0;

/// Take a rehearsed landing into the search, if it is the cheapest to its cell.
#[allow(clippy::too_many_arguments)]
fn expand(
    nodes: &mut Vec<Node>,
    open: &mut Vec<usize>,
    closed: &mut std::collections::HashMap<(i32, i32, i32), f32>,
    parent: usize,
    g: f32,
    leg: Leg,
    t: Tried,
    goal: V3,
    low: f32,
) {
    let Some((world, gov)) = t.end else { return };
    let g = g + t.frames as f32 + t.lost as f32 * HURT;
    let pos = world.players[0].pos;
    let key = cell(pos);
    if closed.get(&key).is_some_and(|&c| c <= g) {
        return;
    }
    closed.insert(key, g);
    open.push(nodes.len());
    let left = flat_gap(pos, goal);
    let high = (m(pos.y) - low).max(0.0);
    let climb = (low - m(pos.y)).max(0.0);
    nodes.push(Node {
        world,
        gov,
        parent,
        leg: Some(leg),
        g,
        left,
        high,
        climb,
    });
}

/// The deepest fall `goto` plans: a longer drop is not taken by any intent.
pub(crate) const FALL_LIMIT: f32 = 13.0;
/// The most health a planned landing may cost.
pub(crate) const HURT_LIMIT: i32 = 120;

/// Would holding `input` carry the body off a drop the planner refuses (more
/// than [`FALL_LIMIT`] m, or more than [`HURT_LIMIT`] health)? Asked of the
/// terrain first -- the ground a few strides along the way -- and, only when it
/// drops past what is free, of a rehearsal of the same input.
pub(crate) fn walks_off(w: &World, gov: &Governor, input: Input) -> bool {
    let me = &w.players[0];
    if !me.grounded {
        return false;
    }
    let mut dir = V3::new(Fx::ZERO, Fx::ZERO, Fx::ZERO);
    let turn = |k: i32| V3::from_turns(Fx::from_raw((input.aim as i32 + k) & 0xFFFF));
    if input.bits & Input::W != 0 {
        dir = dir.add(turn(0));
    }
    if input.bits & Input::S != 0 {
        dir = dir.sub(turn(0));
    }
    if input.bits & Input::D != 0 {
        dir = dir.add(turn(0x4000));
    }
    if input.bits & Input::A != 0 {
        dir = dir.add(turn(-0x4000));
    }
    if dir.flat_len().raw() == 0 {
        return false;
    }
    let dir = dir.normalized();
    let ground = w.terrain();
    let mut deepest = 0.0f32;
    for i in 1..=8 {
        let p = along(me.pos, dir, i as f32 * 0.75);
        let y = ground.ground_under(V3::new(p.x, me.pos.y.add(Fx::from_int(2)), p.z));
        deepest = deepest.max(m(me.pos.y.sub(y)));
    }
    if deepest <= FREE_DROP {
        return false;
    }
    if deepest > FALL_LIMIT {
        return true;
    }
    let mut w = Box::new(w.clone());
    let mut gov = *gov;
    let hp = w.players[0].health;
    for _ in 0..120 {
        let sent = gov.step(&w.players[0], input);
        w.advance([sent, Input::default()]);
        let me = &w.players[0];
        if hp - me.health > HURT_LIMIT || me.health > hp {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The legs of a plan toward the herd's shore never land within the
    /// margin of a live creature the fighter is clear of (the blind walks
    /// steered into the hunter).
    #[test]
    fn a_plan_keeps_its_margin_from_the_hunter() {
        let mut s = crate::Session::new();
        s.run("start underfall champion");
        // Close enough that the hunter is on the way: eighteen metres short of it.
        let h = s.world().monsters[0].as_ref().expect("a hunter").pos;
        let o = s.world().map_origin();
        let (hx, hz) = (m(h.x.add(o.x)), m(h.z.add(o.z)));
        let y = m(s.world().terrain().ground_under(V3::new(
            h.x,
            h.y.add(Fx::from_int(60)),
            h.z.sub(Fx::from_int(18)),
        )));
        s.stand_at(hx, y, hz - 18.0);
        let w = s.world().clone();
        let me = w.players[0].pos;
        // A goal on the far side of the hunter: the straight way runs through it.
        let hunter = w.monsters[0].as_ref().expect("a hunter").pos;
        let to = hunter.sub(me);
        let len = to.flat_len();
        let goal = hunter.add(to.scale(Fx::from_int(30).div(len)));
        let keep = keep_from(&w, goal);
        assert!(!keep.is_empty(), "a creature to keep from: {me:?}");
        // Tops to land on are looked for round the fighter on rings out to 9 m,
        // so with the hunter 18 m off some of them are inside the margin.
        let spots = candidates(&w, goal);
        assert!(spots.len() > 3, "tops to try");
        for (at, _) in spots {
            assert!(
                flat_gap(at, hunter) > 13.0 || flat_gap(at, goal) <= CLOSE,
                "a landing at {at:?} is inside the margin"
            );
        }
    }
}
