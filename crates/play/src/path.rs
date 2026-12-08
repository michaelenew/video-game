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
//! The rehearsals are the play tool's cost, not the simulation's: they clone
//! a `World` and advance it, and a plan's list of candidates is a `Vec`. The
//! live frames allocate nothing here. See `docs/world/playbook/tools/play.md`.

use hunt::hand::Governor;
use sim::fixed::Fx;
use sim::{Input, V3, World};

use crate::{flat_gap, m};

/// Frames of rehearsal one plan may spend.
const BUDGET: u32 = 9_000;
/// How far a straight run is planned at once, metres.
const STRAIGHT: f32 = 24.0;
/// The rings round the fighter the next top is looked for on, metres.
const RINGS: [f32; 5] = [2.5, 4.0, 5.5, 7.0, 9.0];
/// A drop that costs nothing (`Oven::FallFree`), metres, with a margin.
const FREE_DROP: f32 = 8.5;
/// No progress for this long is "stuck": ten seconds.
const PATIENCE: u32 = 600;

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
    age: u16,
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
            age: 0,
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
        let aim = Leg::yaw(to.sub(me.pos));
        let ground = w.terrain();
        if self.jump && !self.jumped && me.grounded {
            // At the edge: the ground a stride on is under the feet.
            let dir = V3::from_turns(Fx::from_raw(aim as i32));
            let at = me.pos.add(dir.scale(Fx::ratio(45, 100)));
            let below = ground.ground_under(V3::new(at.x, me.pos.y.add(Fx::ratio(1, 10)), at.z));
            if m(me.pos.y.sub(below)) > 0.8 || self.age > 150 {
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
        if me.health <= 0 || self.age > 330 {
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

/// How a rehearsal ended.
struct Tried {
    ok: bool,
    lost: i32,
}

/// Play `leg` on a clone of the world, through a clone of the hand.
fn rehearse(w: &World, gov: &Governor, leg: Leg, budget: &mut u32) -> Tried {
    let mut w = w.clone();
    let mut gov = *gov;
    let mut leg = leg;
    let hp = w.players[0].health;
    loop {
        if *budget == 0 {
            return Tried { ok: false, lost: 0 };
        }
        *budget -= 1;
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
            };
        }
        if let Some(ok) = leg.status(&w) {
            return Tried { ok, lost };
        }
    }
}

/// A walk's state across frames: the leg in hand and how the goal is going.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Path {
    leg: Option<Leg>,
    best: f32,
    mark: u32,
    started: bool,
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
        let d = flat_gap(me.pos, goal);
        if !self.started {
            *self = Path {
                best: d,
                mark: w.frame,
                started: true,
                ..Path::default()
            };
        }
        if d <= arrive && me.grounded {
            return Err(Stop::Arrived(d));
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
        }
        let aim = Leg::yaw(goal.sub(me.pos));
        if !me.grounded {
            // Between legs in the air (a push, a fall): nothing to plan from.
            return Ok(Input::looking_at(0, aim, 0));
        }
        let mut leg = plan(w, gov, goal)?;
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

/// Choose the next leg, by rehearsal.
fn plan(w: &World, gov: &Governor, goal: V3) -> Result<Leg, Stop> {
    let me = &w.players[0];
    let o = w.map_origin();
    let ground = w.terrain();
    let here = flat_gap(me.pos, goal);
    let up = |p: V3, h: f32| V3::new(p.x, me.pos.y.add(Fx::ratio((h * 100.0) as i32, 100)), p.z);
    let mut budget = BUDGET;

    // 1. Straight on, as far as the ground stays level.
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
        last = g;
        reach = next;
    }
    let reach = if reach >= limit { limit } else { reach - 1.0 };
    if reach >= 1.5 {
        let p = along(me.pos, dir, reach);
        let to = V3::new(p.x, ground.ground_under(up(p, 0.6)), p.z).add(o);
        let tried = rehearse(w, gov, Leg::walk(to), &mut budget);
        if tried.ok && tried.lost == 0 {
            return Ok(Leg::walk(to));
        }
    }

    // 2. The next top: sample the rings for places to stand that are nearer
    // the goal, and rehearse a walk or a hop to each, best first.
    let mut spots: Vec<(f32, V3, bool)> = Vec::new();
    for r in RINGS {
        for k in 0..24 {
            let p = along(me.pos, ring(k, 24), r);
            let y = ground.ground_under(up(p, 2.0));
            let dy = m(y.sub(me.pos.y));
            if !(-13.0..=2.3).contains(&dy) {
                continue;
            }
            let there = V3::new(p.x, y, p.z);
            let left = flat_gap(there, goal);
            if left > here - 0.8 {
                continue;
            }
            if spots
                .iter()
                .any(|(_, s, _)| flat_gap(*s, there) < 2.0 && m(s.y.sub(y)).abs() < 0.5)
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
            let score = left + drop * 1.5 + dy.max(0.0);
            spots.push((score, there, gap));
        }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    spots.truncate(40);

    let mut hurt: Option<(i32, Leg)> = None;
    for (_, there, gap) in &spots {
        let to = there.add(o);
        let mut legs: Vec<Leg> = Vec::new();
        if *gap {
            let back = |far: f32| {
                let b = along(me.pos, toward(*there, me.pos), far);
                let level = ground.ground_under(up(b, 0.1)).sub(me.pos.y).abs();
                (level.raw() < Fx::ratio(1, 2).raw()).then(|| V3::new(b.x, me.pos.y, b.z).add(o))
            };
            legs.push(Leg::hop(to, false, None));
            legs.push(Leg::hop(to, true, None));
            if let Some(b) = back(3.0) {
                legs.push(Leg::hop(to, false, Some(b)));
                legs.push(Leg::hop(to, true, Some(b)));
            }
            if let Some(b) = back(6.0) {
                legs.push(Leg::hop(to, false, Some(b)));
            }
        } else {
            legs.push(Leg::walk(to));
        }
        for leg in legs {
            let tried = rehearse(w, gov, leg, &mut budget);
            if tried.ok && tried.lost == 0 {
                return Ok(leg);
            }
            if tried.ok && hurt.is_none_or(|(l, _)| tried.lost < l) {
                hurt = Some((tried.lost, leg));
            }
        }
        if budget == 0 {
            break;
        }
    }
    // A step that costs a little, if nothing is free and health can spare it.
    if let Some((lost, leg)) = hurt
        && lost <= 120
        && me.health - lost >= me.full_health() / 2
    {
        return Ok(leg);
    }
    Err(Stop::Stuck(format!(
        "no way on from here: {} tops nearer the goal within 9 m, none a walk or a jump reaches whole{}",
        spots.len(),
        if budget == 0 { " (out of search)" } else { "" }
    )))
}
