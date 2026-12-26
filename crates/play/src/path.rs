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

use std::collections::VecDeque;
use std::rc::Rc;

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
const PER_CLIMB: f32 = 80.0;
/// Frames of walking a metre of the straight distance is worth (the
/// heuristic: a run is about eight metres a second).
const PER_METRE: f32 = 7.5;
/// How far a straight run is planned at once, metres.
const STRAIGHT: f32 = 24.0;
/// The rings round the fighter the next top is looked for on, metres.
const RINGS: [f32; 5] = [2.5, 4.0, 5.5, 7.0, 9.0];
/// The same, for a body that looks for tops a jump high (a stair's next stone
/// is a body's width and a gap away, not a stride).
const RINGS_FAR: [f32; 6] = [2.5, 4.0, 5.5, 7.0, 9.0, 11.5];
/// The furthest a landing is looked for from the feet, metres: further than any
/// class's run-jump (`tests/intents.rs` measures them).
pub const HOP_REACH: f32 = RINGS_FAR[5];
/// A drop that costs nothing (`Oven::FallFree`), metres, with a margin.
pub(crate) const FREE_DROP: f32 = 8.5;
/// How near a creature that can hurt a plan lands or runs, metres: the
/// planner keeps this much between a leg and any live monster, unless the
/// fighter or the goal is already inside it (then that one is not kept from).
const MARGIN: f32 = 14.0;
/// Within this of the goal a leg may land inside the margin: the goal itself
/// is where it is.
const CLOSE: f32 = 8.0;
/// How many metres of the way a metre of climb to the goal counts for.
const PROGRESS_PER_CLIMB: f32 = 3.0;
/// A climb has gone as high as asked when the height wanted is no more than this above the feet.
pub(crate) const TOP_NEAR: f32 = 6.0;
/// Within this of a place (metres) a body is on it: a walk that begins there has arrived.
pub(crate) const ON_IT: f32 = 2.5;
/// No progress for this long is "stuck": twenty-five seconds.
const PATIENCE: u32 = 1500;

/// **How a walk is planned**, beyond where it goes. `Opts::walk` is what `do goto` is; the
/// bot's intents (`crate::bot`) ask for more.
#[derive(Clone, Copy)]
pub(crate) struct Opts<'a> {
    /// Deep water may be swum (otherwise only from where the body already is).
    pub swim: bool,
    /// The highest top a landing is looked for above the feet, metres: the
    /// class's own full jump.
    pub rise: f32,
    /// What a frame spent wading (water over the ankles, short of a swim) adds
    /// to a leg's cost, in frames: a dry way is preferred, not required.
    pub wet: f32,
    /// A walk that has got no nearer for this many frames has stopped.
    pub patience: u32,
    /// A climb: the height wanted, metres in the world's frame. The goal is up.
    pub top: Option<f32>,
    /// The ground's height at the goal, where the terrain under a point above
    /// it is not it (the foot of a fall of water): metres, the world's frame.
    pub goal_y: Option<f32>,
    /// Has this map point (metres, map coordinates) been on the walker's
    /// screen? `None`: nothing is asked of where the way runs.
    pub seen: Option<&'a dyn Fn(V3) -> bool>,
    /// A goal that is a place with a height of its own (a landmark's foot: the world's `y`, and
    /// a band): arriving counts only within the band's metres of that height (or on the spot), so a landmark well above or below is not arrived at.
    pub level: Option<(f32, f32)>,
    /// Arrived only when no higher than this (the world's `y`): a way down is not finished
    /// from the ledge over it.
    pub under: Option<f32>,
    /// No landing that costs health is planned.
    pub unhurt: bool,
    /// A leg that misses its top but comes down whole on lower ground is a landing too: on a
    /// face of ledges the walk off one stops short of the next but one.
    pub drops: bool,
    /// Never jump: a walking way is preferred, and a leg that jumps stops
    /// the walk (the jumps are the tester's own).
    pub walk_only: bool,
}

impl Opts<'_> {
    /// A plain walk to `goal` (map coordinates). To a place that stands higher than a walker
    /// steps up, it looks for its steps as high as the class jumps: at 2 m and no more, as
    /// every other walk looks, it could not find the way back up the Underfall's heaps, whose
    /// treads rise 2.25 m (2026-12-24).
    pub(crate) fn walk(w: &World, goal: V3) -> Opts<'static> {
        const STEP: f32 = 2.0;
        let me = &w.players[0];
        let at = goal.sub(w.map_origin());
        let over = V3::new(at.x, me.pos.y.add(Fx::from_int(60)), at.z);
        let up = m(w.terrain().ground_under(over).sub(me.pos.y));
        Opts {
            walk_only: false,
            swim: false,
            rise: if up > STEP {
                crate::jump::landing_rise(me.class)
            } else {
                STEP
            },
            wet: 0.0,
            patience: PATIENCE,
            top: None,
            goal_y: None,
            seen: None,
            level: None,
            under: None,
            unhurt: false,
            drops: false,
        }
    }
}

/// Frames a wading body makes no way before it jumps.
const HELD_AFTER: u16 = 10;
/// Frames the jump is held, then let go, so a second try is a fresh press.
const HOLD: u16 = 45;

/// **A wader held by a low step jumps.** Walking never takes a body with its
/// feet in the water up a step that walking does not (`movement.step`); a
/// held jump does. So: wading, pushing and getting no further along the way it
/// pushes, the bot holds the jump. Asked of the live frames only; the planner's
/// own hops are rehearsed as they were.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Wade {
    /// Where the body was last frame, map coordinates.
    last: V3,
    held: u16,
}

impl Wade {
    /// Is the jump held this frame, pushing toward `aim`?
    pub(crate) fn hop(&mut self, w: &World, aim: u16) -> bool {
        let me = &w.players[0];
        let at = me.pos.add(w.map_origin());
        let way = V3::from_turns(Fx::from_raw(i32::from(aim)));
        let gone = at.sub(self.last);
        self.last = at;
        if self.held >= HELD_AFTER {
            self.held += 1;
            if self.held >= HELD_AFTER + HOLD {
                self.held = 0;
                return false;
            }
        } else if me.grounded
            && !me.ledge.is_some()
            && feet_water(&w.terrain(), me.pos) > 0.02
            && m(gone.x) * m(way.x) + m(gone.z) * m(way.z) < 0.02
        {
            self.held += 1;
        } else {
            self.held = 0;
        }
        self.held >= HELD_AFTER
    }
}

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
    /// Jump only at the edge, never from the first stride for a top above:
    /// a hop over a gap to a higher stone.
    edge: bool,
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
            edge: false,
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
        if !footed(w) {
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
        if !footed(w) && flat_gap(me.pos, to) < 2.0 {
            aim = self.face.unwrap_or(aim);
        } else {
            self.face = Some(aim);
        }
        // Hanging from a ledge (a hop that came up short grabs the lip): face the wall, so the
        // stick leans into it and the body pulls itself up, as a person does (round 12, ease:
        // it hung there for the rest of the run, facing along the plan's way).
        if me.ledge.is_some() {
            aim = Leg::yaw(me.facing);
        }
        let ground = w.terrain();
        if self.jump && !self.jumped && me.grounded {
            // At the edge: the ground a stride on is under the feet.
            let dir = V3::from_turns(Fx::from_raw(aim as i32));
            let at = me.pos.add(dir.scale(Fx::ratio(45, 100)));
            let below = ground.ground_under(V3::new(at.x, me.pos.y.add(Fx::ratio(1, 10)), at.z));
            // A top above the feet is jumped for from the first stride: the
            // face it will meet is not always under the point a stride on.
            let up = !self.edge && m(to.y.sub(me.pos.y)) > 0.6;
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
        if !footed(w) || self.back.is_some() {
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
    /// Frames spent wading.
    wet: u32,
    end: Option<(Box<World>, Governor)>,
}

/// A rehearsal that came down this far below where it began has gone down, metres.
const GONE_DOWN: f32 = 1.0;

impl Tried {
    /// Did it end on its feet, well under `y`?
    fn lower_than(&self, y: Fx) -> bool {
        self.end
            .as_ref()
            .is_some_and(|(w, _)| m(y.sub(w.players[0].pos.y)) > GONE_DOWN)
    }
}

/// A leg whose turn has not come, as far as it has been played beside the ones
/// before it: `frames` of it, to the world at `at`, and how it ended if those
/// were all of it.
#[allow(clippy::redundant_allocation)] // The last to stand there takes the box itself.
struct Waiting {
    /// As it was asked for: what is walked, if it is chosen.
    asked: Leg,
    leg: Leg,
    gov: Governor,
    frames: u32,
    wet: u32,
    at: Rc<Box<World>>,
    ended: Option<Ended>,
}

/// How a rehearsed leg ended: on its last frame it is, or is not, there; or it
/// was put back.
#[derive(Clone, Copy)]
enum Ended {
    There(bool),
    PutBack,
}

/// **The legs to one top, rehearsed from one place, one after another**, each
/// on a clone of the world through a clone of the hand.
///
/// They begin alike: a hop that brakes over the top and one that does not are
/// the same presses until they are over it, and so the same frames. A frame is
/// a function of the world and the presses, so it is played once: while a leg
/// is rehearsed, the ones still to come are asked what they would press, and
/// each is set aside, with the world as it stands, at the first frame it would
/// press something else. Its own turn carries on from there. How each goes, and
/// what it costs the budget, are what playing it from the start gives
/// (`tests::legs_rehearsed_together_go_as_they_go_alone`).
struct Rehearsals {
    legs: VecDeque<Waiting>,
    hp: i32,
    wets: bool,
}

impl Rehearsals {
    fn new(w: &World, gov: &Governor, legs: Vec<Leg>, wets: bool) -> Rehearsals {
        let at = Rc::new(Box::new(w.clone()));
        let waiting = |leg| Waiting {
            asked: leg,
            leg,
            gov: *gov,
            frames: 0,
            wet: 0,
            at: at.clone(),
            ended: None,
        };
        Rehearsals {
            legs: legs.into_iter().map(waiting).collect(),
            hp: w.players[0].health,
            wets,
        }
    }

    /// The next leg and how it went; none when there is no other.
    fn next(&mut self, budget: &mut u32) -> Option<(Leg, Tried)> {
        let Waiting {
            asked,
            mut leg,
            mut gov,
            mut frames,
            mut wet,
            at,
            ended,
        } = self.legs.pop_front()?;
        // The frames it shared are its own as much as anybody's.
        if *budget < frames {
            frames = std::mem::take(budget);
            return Some((asked, Tried::unfinished(frames, wet)));
        }
        *budget -= frames;
        // The legs still to come that stand where this one does.
        let mut beside: Vec<(usize, Leg, Governor)> = (self.legs.iter().enumerate())
            .filter(|(_, l)| l.ended.is_none() && Rc::ptr_eq(&l.at, &at))
            .map(|(i, l)| (i, l.leg, l.gov))
            .collect();
        let mut w = Rc::try_unwrap(at).unwrap_or_else(|at| (*at).clone());
        let hp = self.hp;
        if let Some(how) = ended {
            return Some((asked, Tried::ended(how, hp, frames, wet, w, gov)));
        }
        loop {
            if *budget == 0 {
                return Some((asked, Tried::unfinished(frames, wet)));
            }
            *budget -= 1;
            let want = leg.step(&w);
            let sent = gov.step(&w.players[0], want);
            // Where the world stands, for whoever is set aside there.
            let mut here: Option<Rc<Box<World>>> = None;
            beside.retain_mut(|(i, leg, gov)| {
                let (mut next, mut hand) = (*leg, *gov);
                let want = next.step(&w);
                if hand.step(&w.players[0], want) == sent {
                    (*leg, *gov) = (next, hand);
                    return true;
                }
                let at = here.get_or_insert_with(|| Rc::new(w.clone())).clone();
                self.legs[*i].part(*leg, *gov, frames, wet, at, None);
                false
            });
            frames += 1;
            let was = w.players[0].pos;
            w.advance([sent, Input::default()]);
            let me = &w.players[0];
            // Put back (dead and stood up again) is a long step in one frame.
            let put_back = me.health > hp || flat_gap(me.pos, was) > 8.0;
            if !put_back && self.wets && wading(&w) {
                wet += 1;
            }
            let how = |leg: &Leg| {
                if put_back {
                    Some(Ended::PutBack)
                } else {
                    leg.status(&w).map(Ended::There)
                }
            };
            let mine = how(&leg);
            let mut here: Option<Rc<Box<World>>> = None;
            beside.retain_mut(|(i, leg, gov)| {
                let theirs = how(leg);
                if theirs.is_none() && mine.is_none() {
                    return true;
                }
                let at = here.get_or_insert_with(|| Rc::new(w.clone())).clone();
                self.legs[*i].part(*leg, *gov, frames, wet, at, theirs);
                false
            });
            if let Some(how) = mine {
                return Some((asked, Tried::ended(how, hp, frames, wet, w, gov)));
            }
        }
    }
}

impl Waiting {
    /// Set aside from the leg it was played beside.
    #[allow(clippy::redundant_allocation)]
    fn part(
        &mut self,
        leg: Leg,
        gov: Governor,
        frames: u32,
        wet: u32,
        at: Rc<Box<World>>,
        ended: Option<Ended>,
    ) {
        *self = Waiting {
            asked: self.asked,
            leg,
            gov,
            frames,
            wet,
            at,
            ended,
        };
    }
}

impl Tried {
    /// The budget ran out on it.
    fn unfinished(frames: u32, wet: u32) -> Tried {
        Tried {
            ok: false,
            lost: 0,
            frames,
            wet,
            end: None,
        }
    }

    /// It ended, in this world.
    fn ended(how: Ended, hp: i32, frames: u32, wet: u32, w: Box<World>, gov: Governor) -> Tried {
        let (ok, lost, end) = match how {
            Ended::PutBack => (false, 1000, None),
            Ended::There(ok) => {
                let lost = hp - w.players[0].health;
                (ok, lost, (ok || footed(&w)).then_some((w, gov)))
            }
        };
        Tried {
            ok,
            lost,
            frames,
            wet,
            end,
        }
    }
}

/// Play one leg on a clone of the world, through a clone of the hand.
fn rehearse(w: &World, gov: &Governor, leg: Leg, budget: &mut u32, wets: bool) -> Tried {
    let mut one = Rehearsals::new(w, gov, vec![leg], wets);
    one.next(budget).expect("the one leg").1
}

/// A walk's state across frames: the leg in hand and how the goal is going.
#[derive(Clone, Debug, Default)]
pub(crate) struct Path {
    leg: Option<Leg>,
    /// The rest of the planned way, in the order it is walked.
    queue: VecDeque<Leg>,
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
    /// The way would run over ground that has not been on the screen.
    Unseen,
    /// A climb that goes no higher: the height it stands at (the world's).
    Top(f32),
    /// The next leg jumps, and this walk does not.
    Jump,
}

impl Path {
    pub(crate) fn active(&self) -> bool {
        self.started
    }

    /// The height (the world's) the leg in hand lands at: a drop to it is the plan's.
    pub(crate) fn planned_y(&self, w: &World) -> Option<f32> {
        self.leg.map(|l| m(l.to.sub(w.map_origin()).y))
    }

    /// Where the leg in hand ends, map metres.
    pub(crate) fn planned_to(&self) -> Option<[f32; 3]> {
        self.leg.map(|l| [m(l.to.x), m(l.to.y), m(l.to.z)])
    }

    /// The next frame toward `goal` (map coordinates, flat), or why not.
    pub(crate) fn frame(
        &mut self,
        w: &World,
        gov: &Governor,
        goal: V3,
        arrive: f32,
        o: &Opts,
    ) -> Result<Input, Stop> {
        let me = &w.players[0];
        let goal = goal.sub(w.map_origin());
        let flat = flat_gap(me.pos, goal);
        if !self.started {
            let top =
                w.terrain()
                    .ground_under(V3::new(goal.x, me.pos.y.add(Fx::from_int(3)), goal.z));
            *self = Path {
                goal_y: o.top.or(o.goal_y).unwrap_or(m(top)),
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
        // A climb has arrived when it stands over the place, at the height the
        // ground there is (not the height it was drawn to).
        // ... and not far under what was asked for: a hole in a roof is not stood on from the floor.
        let high_enough = o.top.is_none_or(|t| t - m(me.pos.y) <= TOP_NEAR)
            && (o.top.is_none() || o.goal_y.is_none_or(|y| m(me.pos.y) + 1.0 >= y));
        let level_ok = o
            .level
            .is_none_or(|(y, band)| flat <= ON_IT || (m(me.pos.y) - y).abs() <= band);
        let low_enough = o.under.is_none_or(|y| m(me.pos.y) <= y);
        if flat <= arrive && footed(w) && high_enough && level_ok && low_enough {
            return Err(Stop::Arrived(flat));
        }
        let late = w.frame.saturating_sub(self.mark);
        // Afloat, twice as long: a stroke makes half the way a stride does, and
        // round a rock is as far.
        let patience = if sim::water::afloat(me, &w.terrain()) {
            o.patience.saturating_mul(2)
        } else {
            o.patience
        };
        if d < self.best - 2.0 {
            self.best = d;
            self.mark = w.frame;
        } else if late > patience
            // Not mid-leap: letting go there drops the body short (a blind walker, 106 hp).
            && (footed(w) || late > patience + LAND_FRAMES)
        {
            return Err(Stop::Stuck(format!(
                "no nearer the goal for {}s (best {:.0} m off, now {:.0} m)",
                patience / 60,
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
        if footed(w)
            && let Some(mut leg) = self.queue.pop_front()
        {
            if o.walk_only && leg.jump {
                return Err(Stop::Jump);
            }
            let input = leg.step(w);
            self.leg = Some(leg);
            return Ok(input);
        }
        let aim = Leg::yaw(goal.sub(me.pos));
        if me.ledge.is_some() {
            // Still hanging once the leg is spent: pull up (the wall is the way faced).
            return Ok(Input::looking_at(Input::W, Leg::yaw(me.facing), 0));
        }
        if !footed(w) {
            // Between legs in the air (a push, a fall): nothing to plan from.
            return Ok(Input::looking_at(0, aim, 0));
        }
        let found = match plan(w, gov, goal, o) {
            // **A blow that lands wherever it goes is waited for.** Every leg
            // rehearsed costs health, so none is taken; with no frame passing
            // the blow never lands, and every ask would answer the same, as a
            // jump that lands nowhere. Stood still, it comes and is told.
            Err(Stop::Stuck(_)) if struck_standing(w, gov, aim) => {
                return Ok(Input::looking_at(0, aim, 0));
            }
            found => found?,
        };
        // **The way runs over ground nobody has looked at**: said before a step.
        if let Some(seen) = o.seen {
            let mo = w.map_origin();
            let mut from = me.pos;
            for to in found.ends.iter() {
                let len = flat_gap(from, *to);
                let n = (len / 4.0).ceil().max(1.0) as u32;
                for i in 1..=n {
                    let p = from.add(to.sub(from).scale(Fx::ratio(i as i32, n as i32)));
                    if !seen(p.add(mo)) {
                        return Err(Stop::Unseen);
                    }
                }
                from = *to;
            }
        }
        if o.top.is_some() && found.legs.is_empty() {
            // Nothing a rehearsal reached is higher than where it stands.
            return Err(Stop::Top(m(me.pos.y)));
        }
        let mut legs = found.legs;
        let mut leg = legs.remove(0);
        if o.walk_only && leg.jump {
            return Err(Stop::Jump);
        }
        self.queue = legs.into();
        let input = leg.step(w);
        self.leg = Some(leg);
        Ok(input)
    }
}

/// Frames ahead a blow on a body standing still is looked for.
const STRUCK_SOON: u32 = 90;

/// Would it lose health within [`STRUCK_SOON`] frames doing nothing at all?
fn struck_standing(w: &World, gov: &Governor, aim: u16) -> bool {
    let mut w = Box::new(w.clone());
    let mut gov = *gov;
    let hp = w.players[0].health;
    (0..STRUCK_SOON).any(|_| {
        let sent = gov.step(&w.players[0], Input::looking_at(0, aim, 0));
        w.advance([sent, Input::default()]);
        w.players[0].health < hp
    })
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
    /// How much of the flat distance counts: a climb cares for height.
    flat: f32,
}

impl Node {
    /// Cost so far plus the guess at what is left.
    fn cost(&self) -> f32 {
        self.g + self.left * PER_METRE * self.flat + self.high * PER_DROP + self.climb * PER_CLIMB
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
///
/// A walk is offered none over ground that has not been on the screen: `dark`
/// is then how near the goal the nearest of those is, metres.
fn candidates(w: &World, goal: V3, o: &Opts, dark: &mut f32) -> Vec<(V3, bool)> {
    let me = &w.players[0];
    let keep = keep_from(w, goal);
    let ground = w.terrain();
    let swimming = o.swim || deep_water(&ground, me.pos);
    let high_probe = o.rise > 2.0;
    let rise_cap = o.rise.max(2.0) + 0.3;
    let up = |p: V3, h: f32| V3::new(p.x, me.pos.y.add(Fx::ratio((h * 100.0) as i32, 100)), p.z);
    let mut spots: Vec<(f32, usize, V3, bool)> = Vec::new();
    let rings: &[f32] = if high_probe { &RINGS_FAR } else { &RINGS };
    for &r in rings {
        for k in 0..24 {
            let p = along(me.pos, ring(k, 24), r);
            // The floor a body meets there, and (for a body that jumps higher
            // than a stride's rise) the top a jump could be made at.
            let mut ys = vec![ground.ground_under(up(p, 2.0))];
            if high_probe {
                let hi = ground.ground_under(up(p, o.rise));
                if m(hi.sub(ys[0])) > 0.6 {
                    ys.push(hi);
                }
            }
            for y in ys {
                let y = height_at(&ground, V3::new(p.x, y, p.z), swimming);
                let dy = m(y.sub(me.pos.y));
                if !(-FALL_LIMIT..=rise_cap).contains(&dy) {
                    continue;
                }
                let there = V3::new(p.x, y, p.z);
                if !swimming && deep_water(&ground, there) {
                    continue;
                }
                if near_any(&keep, there) && flat_gap(there, goal) > CLOSE {
                    continue;
                }
                if !lit(w, me.pos, there, o) {
                    *dark = dark.min(flat_gap(there, goal));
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
                // A swimmer strokes across: no void under water to leap.
                let steps = if sim::water::afloat(me, &ground)
                    || (swimming && over_a_head(&ground, there))
                {
                    0
                } else {
                    (r * 2.0) as u32
                };
                for i in 1..steps {
                    let s = along(me.pos, toward(me.pos, there), i as f32 * 0.5);
                    if ground.ground_under(up(s, 2.0)).raw() < floor.raw() {
                        gap = true;
                        break;
                    }
                }
                let drop = (-dy - FREE_DROP).max(0.0);
                let score = if o.top.is_some() {
                    flat_gap(there, goal) * 0.4 + drop * 1.5 - dy * 3.0
                } else {
                    flat_gap(there, goal) + drop * 1.5 + dy.max(0.0)
                };
                spots.push((score, (k * 16 / 24) as usize % 16, there, gap));
            }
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
fn legs_to(w: &World, there: V3, gap: bool, edge_first: bool) -> Vec<Leg> {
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
        // A stroke across water is slower than a run: given its time.
        let cap = if over_a_head(&ground, there) {
            330
        } else {
            140
        };
        return vec![Leg {
            cap,
            ..Leg::walk(to)
        }];
    }
    // **A run-up**: a place on the same top (a stand's whole width, if it has
    // it) from which the run to the target is longest before the edge, found
    // by looking round the body -- not only straight back from the target, which
    // is off the stand where the stand is long the other way.
    let level = |p: V3| {
        let q = V3::new(p.x, me.pos.y.add(Fx::ratio(1, 10)), p.z);
        ground.ground_under(q).sub(me.pos.y).abs().raw() < Fx::ratio(1, 2).raw()
    };
    let run_from = |p: V3| {
        let dir = toward(p, there);
        let mut run = 0.0;
        while run < 12.0 && level(along(p, dir, run + 0.5)) {
            run += 0.5;
        }
        run
    };
    let own = run_from(me.pos);
    let mut spots: Vec<(f32, V3)> = Vec::new();
    for k in 0..12 {
        for r in [2.5f32, 4.5, 6.5] {
            let p = along(me.pos, ring(k, 12), r);
            let walkable = (1..=(r as u32)).all(|i| level(along(me.pos, ring(k, 12), i as f32)));
            if level(p) && walkable {
                let run = run_from(p);
                if run >= own + 1.5 {
                    spots.push((run, p));
                }
            }
        }
    }
    spots.sort_by(|a, b| b.0.total_cmp(&a.0));
    let hop = |coast: bool, back: Option<V3>, edge: bool| Leg {
        edge,
        ..Leg::hop(to, coast, back)
    };
    let mut legs = Vec::new();
    // The run to the edge first, for a body that hops up over a gap.
    let edge_first = edge_first && m(there.y.sub(me.pos.y)) > 0.6;
    if edge_first {
        legs.push(hop(false, None, true));
    }
    legs.push(hop(false, None, false));
    legs.push(hop(true, None, edge_first));
    let mut told: Vec<V3> = Vec::new();
    for (_, p) in spots {
        if told.iter().any(|t| flat_gap(*t, p) < 2.0) || told.len() >= 3 {
            continue;
        }
        told.push(p);
        let b = V3::new(p.x, me.pos.y, p.z).add(o);
        if edge_first {
            legs.push(hop(false, Some(b), true));
        }
        legs.push(hop(false, Some(b), false));
        legs.push(hop(true, Some(b), edge_first));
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

/// **Water over the feet at `p`**, metres: `sim::water::wet`, the game's own
/// answer (the lake's surface less the feet, no more than the water is deep
/// over the highest thing there). A stone stood on in a lake has none, however
/// deep the lake under it.
pub(crate) fn feet_water(ground: &sim::arena::Terrain, p: V3) -> f32 {
    sim::water::wet(ground, p).map_or(0.0, |w| m(w.surface.sub(p.y).clamp(Fx::ZERO, w.depth)))
}

/// The longest a walk that is giving up goes on to come down from a jump (frames).
pub(crate) const LAND_FRAMES: u32 = 180;

/// On its feet, or afloat: a swimmer is never footed (`sim::water::buoy`) and
/// is as much on its way as one who is.
pub(crate) fn footed(w: &World) -> bool {
    let me = &w.players[0];
    me.grounded || sim::water::afloat(me, &w.terrain())
}

/// The height a body at `p`'s ground stands at: the ground, or for one swimming over
/// deep water the line it floats at (a swimmer never reaches the bed).
fn height_at(ground: &sim::arena::Terrain, p: V3, swimming: bool) -> Fx {
    if swimming
        && deep_water(ground, p)
        && let Some(w) = sim::water::wet(ground, p)
    {
        return w.surface.sub(sim::tuning::water_float()).max(w.floor);
    }
    p.y
}

/// Is the water here over a head from its bed, however high `p` is in it?
fn over_a_head(ground: &sim::arena::Terrain, p: V3) -> bool {
    sim::water::wet(ground, p).is_some_and(|w| w.depth >= sim::tuning::water_swim_from())
}

/// Is there water over a head at this point (`sim::water`)? A goto's way
/// does not run through it: a body there swims, slowly, at the surface.
fn deep_water(ground: &sim::arena::Terrain, p: V3) -> bool {
    feet_water(ground, p) >= m(sim::tuning::water_swim_from())
}

/// Has the ground from `a` to `b` been on the screen? A climb is not asked here:
/// what it chose is asked after ([`Path::frame`]).
fn lit(w: &World, a: V3, b: V3, o: &Opts) -> bool {
    let Some(seen) = o.seen.filter(|_| o.top.is_none()) else {
        return true;
    };
    let mo = w.map_origin();
    let n = (flat_gap(a, b) / 4.0).ceil().max(1.0) as i32;
    (1..=n).all(|i| seen(a.add(b.sub(a).scale(Fx::ratio(i, n))).add(mo)))
}

/// The straight run toward the goal, as far as the ground stays level.
fn straight(w: &World, goal: V3, o: &Opts) -> Option<V3> {
    let me = &w.players[0];
    let ground = w.terrain();
    // A body already in deep water may go on through it, to the bank.
    let swimming = o.swim || deep_water(&ground, me.pos);
    let here = flat_gap(me.pos, goal);
    let up = |p: V3, h: f32| V3::new(p.x, me.pos.y.add(Fx::ratio((h * 100.0) as i32, 100)), p.z);
    let dir = toward(me.pos, goal);
    let mut reach = 0.0f32;
    let mut last = me.pos.y;
    let limit = STRAIGHT.min(here);
    while reach < limit {
        let next = reach + 1.0;
        let p = along(me.pos, dir, next);
        if !lit(w, p, p, o) {
            break;
        }
        let g = ground.ground_under(up(p, 0.6));
        let g = height_at(&ground, V3::new(p.x, g, p.z), swimming);
        if m(g.sub(last)).abs() > 0.7 {
            break;
        }
        // Not into water over a head: it is swum, and a goto does not swim.
        if !swimming && deep_water(&ground, V3::new(p.x, g, p.z)) {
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
        let g = ground.ground_under(up(p, 0.6));
        let g = height_at(&ground, V3::new(p.x, g, p.z), swimming);
        V3::new(p.x, g, p.z).add(w.map_origin())
    })
}

thread_local! {
    /// Frames rehearsed on cloned worlds by every plan this thread has made: the
    /// cost of a walk, for the tool's documentation and its tests.
    static REHEARSED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Rehearsal frames spent so far on this thread (`play.md` quotes them).
#[doc(hidden)]
pub fn rehearsed_frames() -> u64 {
    REHEARSED.with(|c| c.get())
}

/// A plan: the legs, where each ends (the world's frame).
pub(crate) struct Found {
    pub legs: Vec<Leg>,
    pub ends: Vec<V3>,
}

/// Is the body wading: water over the ankles, short of a swim?
pub(crate) fn wading(w: &World) -> bool {
    let d = feet_water(&w.terrain(), w.players[0].pos);
    d > WADE && d < m(sim::tuning::water_swim_from())
}

/// Water this deep (metres) is waded, not walked.
pub(crate) const WADE: f32 = 0.35;

/// How far off a creature is left out of a rehearsal, metres.
const APART: f32 = 60.0;

/// **The world a way is rehearsed in**: this one, without the creatures too far
/// off to touch the walk. A herd ninety metres away was stepped in every frame
/// of every rehearsal, a fifth of what a plan cost, and changed nothing.
fn quiet(w: &World) -> World {
    let mut w = w.clone();
    let me = w.players[0].pos;
    let near = |at: V3| flat_gap(at, me) < APART;
    for m in w.monsters.iter_mut() {
        if m.as_ref().is_some_and(|m| !near(m.pos)) {
            *m = None;
        }
    }
    if !w.critters.iter().any(|c| c.alive() && near(c.pos)) {
        w.critters = sim::critter::Critters::NONE;
        w.pack = None;
    }
    if !(w.bred.live.iter()).any(|l| l.here() && near(l.pos())) {
        w.bred.on = false;
    }
    w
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
fn plan(w: &World, gov: &Governor, goal: V3, o: &Opts) -> Result<Found, Stop> {
    let me = &w.players[0];
    let start = flat_gap(me.pos, goal);
    let mut budget = BUDGET;
    let low = o.top.or(o.goal_y).unwrap_or_else(|| {
        m(w.terrain()
            .ground_under(V3::new(goal.x, me.pos.y.add(Fx::from_int(3)), goal.z)))
    });
    let flat = 1.0;
    let mut nodes: Vec<Node> = vec![Node {
        world: Box::new(quiet(w)),
        gov: *gov,
        parent: 0,
        leg: None,
        g: 0.0,
        left: start,
        high: (m(me.pos.y) - low).max(0.0),
        climb: (low - m(me.pos.y)).max(0.0),
        flat,
    }];
    let mut open: Vec<usize> = vec![0];
    let mut closed: std::collections::HashMap<(i32, i32, i32), f32> = Default::default();
    closed.insert(cell(me.pos), 0.0);
    let mut expanded = 0;
    let mut goal_node = None;
    let mut dark = f32::INFINITY;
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
        if let Some(to) = straight(&nw, goal, o) {
            tries.push(Leg {
                cap: 330,
                ..Leg::walk(to)
            });
        }
        for (there, gap) in candidates(&nw, goal, o, &mut dark) {
            if closed.contains_key(&cell(there)) {
                continue;
            }
            // One landing a top: the cheapest variant that comes down whole.
            let mut hurt: Option<(i32, Tried, Leg)> = None;
            let mut landed = false;
            let legs = legs_to(&nw, there, gap, o.rise > 2.0);
            let mut rehearsals = Rehearsals::new(&nw, &ngov, legs, o.wet > 0.0);
            while let Some((leg, t)) = rehearsals.next(&mut budget) {
                if t.ok && t.lost == 0 {
                    expand(
                        &mut nodes,
                        &mut open,
                        &mut closed,
                        id,
                        ng,
                        leg,
                        t,
                        (goal, low, flat, o),
                        &mut dark,
                    );
                    landed = true;
                    break;
                }
                if o.drops && !t.ok && t.lost == 0 && t.lower_than(nme.pos.y) {
                    expand(
                        &mut nodes,
                        &mut open,
                        &mut closed,
                        id,
                        ng,
                        leg,
                        t,
                        (goal, low, flat, o),
                        &mut dark,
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
                && !o.unhurt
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
                    (goal, low, flat, o),
                    &mut dark,
                );
            }
            if budget == 0 {
                break;
            }
        }
        for leg in tries {
            let t = rehearse(&nw, &ngov, leg, &mut budget, o.wet > 0.0);
            if t.ok && t.lost == 0 {
                expand(
                    &mut nodes,
                    &mut open,
                    &mut closed,
                    id,
                    ng,
                    leg,
                    t,
                    (goal, low, flat, o),
                    &mut dark,
                );
            }
        }
        if let Some(n) = (1..nodes.len()).find(|&i| {
            nodes[i].left <= ARRIVE_AT && (o.top.is_none() || nodes[i].climb <= TOP_NEAR)
        }) {
            goal_node = Some(n);
            break 'search;
        }
    }
    // The goal; failing that the most promising landing still open (lowest
    // cost-so-far plus distance left), which the next plan carries on from;
    // and if nothing is open, the landing nearest the goal if that is nearer
    // than the start.
    REHEARSED.with(|c| c.set(c.get() + u64::from(BUDGET - budget)));
    let best = if o.top.is_some() {
        // A climb takes the highest place any rehearsal reached (the nearest to
        // the goal's flat, at a height): the open landings left over after the
        // search are not where it got to. Nothing higher than where the body
        // stands: no leg at all.
        let reach =
            |i: usize| nodes[i].climb * PER_CLIMB + nodes[i].left * PER_METRE + nodes[i].g * 0.01;
        let top = (1..nodes.len())
            .min_by(|&a, &b| reach(a).total_cmp(&reach(b)))
            .filter(|&i| nodes[i].climb < nodes[0].climb - 0.25);
        let Some(i) = goal_node.or(top) else {
            return Ok(Found {
                legs: Vec::new(),
                ends: Vec::new(),
            });
        };
        Some(i)
    } else {
        goal_node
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
            })
    };
    // **Nothing seen goes nearer, and ground nobody has looked at might**: said, and no
    // walk sideways along the edge of what was seen. Down a drop toward the goal's height
    // is nearer: what lies under a ledge is seen from its foot.
    let nearer = |i: usize| nodes[i].left < start - 1.0 || nodes[i].high < nodes[0].high - 2.0;
    if goal_node.is_none()
        && dark.is_finite()
        && best.is_none_or(|i| !nearer(i) && dark < nodes[i].left - 1.0)
    {
        return Err(Stop::Unseen);
    }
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
    let mut ends = Vec::new();
    while i != 0 {
        legs.push(nodes[i].leg.expect("a landing has its leg"));
        ends.push(nodes[i].world.players[0].pos);
        i = nodes[i].parent;
    }
    legs.reverse();
    ends.reverse();
    Ok(Found { legs, ends })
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
    (goal, low, flat, o): (V3, f32, f32, &Opts),
    dark: &mut f32,
) {
    let Some((world, gov)) = t.end else { return };
    let jumping = if o.walk_only && leg.jump {
        // Any walk round is cheaper.
        3600.0
    } else {
        0.0
    };
    let g = g + t.frames as f32 + t.lost as f32 * HURT + t.wet as f32 * o.wet + jumping;
    let pos = world.players[0].pos;
    // It may come down past where it was sent: that ground must have been seen too.
    if !lit(&world, nodes[parent].world.players[0].pos, pos, o) {
        *dark = dark.min(flat_gap(pos, goal));
        return;
    }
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
        flat,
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

    /// A walk that has come no nearer for its patience says so standing, never mid-leap (the
    /// stick let go there drops the body short of the stone it was jumping for).
    #[test]
    fn a_walk_never_gives_up_in_the_air() {
        let mut s = crate::Session::new();
        s.run("start underfall novice");
        s.run("step 60");
        let mut w = Box::new(s.world().clone());
        let me = w.players[0].pos;
        let goal = me.add(V3::new(Fx::from_int(30), Fx::ZERO, Fx::ZERO));
        let gov = Governor::new();
        let gives_up = |w: &World, late: u32| {
            let mut path = Path {
                started: true,
                mark: w.frame.wrapping_sub(late),
                ..Path::default()
            };
            matches!(
                path.frame(w, &gov, goal.add(w.map_origin()), 1.0, &Opts::walk(w, goal.add(w.map_origin()))),
                Err(Stop::Stuck(why)) if why.starts_with("no nearer the goal")
            )
        };
        w.frame += 10_000;
        assert!(footed(&w) && gives_up(&w, PATIENCE + 1));
        w.players[0].pos.y = me.y.add(Fx::from_int(3));
        w.players[0].grounded = false;
        assert!(!gives_up(&w, PATIENCE + 1), "gave up in the air");
        // Not for ever: a body that never comes down is let go of.
        assert!(gives_up(&w, PATIENCE + LAND_FRAMES + 1));
    }

    /// Walking into a low step out of the water (0.7 m deep over the
    /// feet, the step 1.3 m over them) never gets up it; walking with
    /// the wader's jump does. A flat stone in the Underfall's shallows (it was
    /// a boulder at the climb's foot until the fall's pool was dug there).
    #[test]
    fn a_wading_walk_stopped_by_a_low_step_jumps_it() {
        let mut s = crate::Session::new();
        s.run("start underfall novice");
        s.world_mut().bred.on = false;
        let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        {
            let (x, y, z, tx, tz) = (174.5, -0.65, 702.3, 183.0, 702.3);
            s.stand_at(x, y + 0.02, z);
            s.run("step 5");
            let gains = |jumps: bool| {
                let mut w = Box::new(s.world().clone());
                let o = w.map_origin();
                let me = w.players[0].pos;
                assert!(feet_water(&w.terrain(), me) > 0.1, "wading at {x},{z}");
                let to = V3::new(fx(tx).sub(o.x), me.y, fx(tz).sub(o.z));
                let mut wade = Wade::default();
                let mut gov = Governor::new();
                let mut high = 0.0f32;
                for _ in 0..180 {
                    let aim = Leg::yaw(to.sub(w.players[0].pos));
                    let jump = if wade.hop(&w, aim) && jumps {
                        Input::SPACE
                    } else {
                        0
                    };
                    let want = Input::looking_at(Input::W | jump, aim, 0);
                    let sent = gov.step(&w.players[0], want);
                    w.advance([sent, Input::default()]);
                    if w.players[0].grounded {
                        high = high.max(m(w.players[0].pos.y.sub(me.y)));
                    }
                }
                high
            };
            assert!(gains(false) < 0.5, "walking is held at {x},{z}");
            assert!(
                gains(true) > 0.7,
                "the jump gets out at {x},{z}: {}",
                gains(true)
            );
        }
    }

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
        let spots = candidates(
            &w,
            goal,
            &Opts::walk(&w, goal.add(w.map_origin())),
            &mut f32::INFINITY,
        );
        assert!(spots.len() > 3, "tops to try");
        for (at, _) in spots {
            assert!(
                flat_gap(at, hunter) > 13.0 || flat_gap(at, goal) <= CLOSE,
                "a landing at {at:?} is inside the margin"
            );
        }
    }

    /// One leg played from the start on its own, with nothing shared: what
    /// [`Rehearsals`] must give.
    fn alone(w: &World, gov: &Governor, leg: Leg, budget: &mut u32, wets: bool) -> Tried {
        let mut w = Box::new(w.clone());
        let (mut gov, mut leg) = (*gov, leg);
        let (mut frames, mut wet) = (0, 0);
        let hp = w.players[0].health;
        loop {
            if *budget == 0 {
                return Tried::unfinished(frames, wet);
            }
            *budget -= 1;
            frames += 1;
            let want = leg.step(&w);
            let sent = gov.step(&w.players[0], want);
            let was = w.players[0].pos;
            w.advance([sent, Input::default()]);
            let me = &w.players[0];
            let lost = hp - me.health;
            if me.health > hp || flat_gap(me.pos, was) > 8.0 {
                return Tried {
                    lost: 1000,
                    ..Tried::unfinished(frames, wet)
                };
            }
            if wets && wading(&w) {
                wet += 1;
            }
            if let Some(ok) = leg.status(&w) {
                return Tried {
                    ok,
                    lost,
                    frames,
                    wet,
                    end: (ok || footed(&w)).then_some((w, gov)),
                };
            }
        }
    }

    /// **Playing the frames two legs share once changes nothing**: every leg
    /// to every top round four places goes, costs and ends as it does played
    /// from the start on its own -- and so it does where the budget runs out
    /// part of the way.
    #[test]
    fn legs_rehearsed_together_go_as_they_go_alone() {
        let (mut legs_seen, mut landed, mut cut) = (0, 0, 0);
        for (start, walked) in [
            ("start underfall novice", 0),
            ("start underfall reaver", 90),
            ("start valley dual", 40),
            ("start valley champion", 0),
        ] {
            let mut s = crate::Session::new();
            s.run(start);
            s.run("step 60");
            for _ in 0..walked {
                let look = Input::looking_at(Input::W, Leg::yaw(s.world().players[0].facing), 0);
                s.world_mut().advance([look, Input::default()]);
            }
            s.run("step 60");
            let (w, gov) = (Box::new(s.world().clone()), Governor::new());
            let goal = w.players[0]
                .pos
                .add(V3::from_turns(Fx::ZERO).scale(Fx::from_int(40)));
            let mut o = Opts::walk(&w, goal.add(w.map_origin()));
            for rise in [o.rise, 4.0] {
                o.rise = rise;
                for (there, gap) in candidates(&w, goal, &o, &mut f32::INFINITY) {
                    let legs = legs_to(&w, there, gap, rise > 2.0);
                    for full in [100_000, 260, 90, 35] {
                        let (mut one, mut all) = (full, full);
                        let mut together = Rehearsals::new(&w, &gov, legs.clone(), true);
                        for &leg in &legs {
                            let a = alone(&w, &gov, leg, &mut one, true);
                            let (asked, b) = together.next(&mut all).expect("a leg each");
                            assert_eq!(format!("{asked:?}"), format!("{leg:?}"));
                            assert_eq!((a.ok, a.lost, one), (b.ok, b.lost, all), "{leg:?}");
                            assert_eq!((a.frames, a.end.is_some()), (b.frames, b.end.is_some()));
                            if let (Some((aw, ag)), Some((bw, bg))) = (&a.end, &b.end) {
                                assert_eq!(a.wet, b.wet);
                                assert!(aw == bw && ag == bg, "{leg:?}");
                                landed += 1;
                            }
                            legs_seen += 1;
                            if one == 0 {
                                cut += 1;
                                break;
                            }
                        }
                    }
                }
            }
        }
        assert!(
            legs_seen > 200 && landed > 100 && cut > 5,
            "{legs_seen} legs, {landed} landed, {cut} cut short"
        );
    }
}
