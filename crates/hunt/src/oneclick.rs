//! **A class with only some of its clicks, against one small thing**
//! (`docs/world/first-hour/one-click.md`, `bin/oneclick.rs`).
//!
//! The plans and `class::Hands` are written for a whole kit and play one
//! button badly, so this is a plain plan that knows nothing about any class:
//!
//! 1. **What a click does is found by doing it** ([`learn`]): each given
//!    button, tapped and held, at a body standing still at each metre from
//!    one to twelve, aimed at its middle and at its feet. What hurt it, from
//!    how far, how much and how long the body was busy is a [`Pattern`].
//! 2. **In the fight** ([`Plan`]): come to the range of the best one; dodge
//!    aside as a blow it has seen is about to land; strike when nothing is
//!    coming for long enough; use the other click while one is not ready.
//!
//! It plays as late, as blind and as unsteady as a [`Level`] says
//! (`duel::Skill`): sees a reaction late, misses moves, times a dodge early
//! or late, aims a little off and lets openings go.

use sim::breed::world::{self, Live, MAX_BALLS};
use sim::class::Mechanic;
use sim::critter::{Critter, CritterField, is, stat_fx};
use sim::fixed::Fx;
use sim::math::{atan2_turns, wide_len};
use sim::salvage::Carry;
use sim::species::{SpeciesId, gnawers};
use sim::state::Phase;
use sim::{Class, Input, V3, World, aim};

use crate::bred::{Lapse, stood_up};
use crate::duel::Level;
use crate::{QUARTER, steer, turns_to_aim};

/// The three buttons, in the order the hand has them, with their set bits.
pub const BUTTONS: [(u16, u8, &str); 3] = [
    (Input::LEFT, sim::moves::CLICK_LEFT, "L"),
    (Input::MIDDLE, sim::moves::CLICK_MIDDLE, "M"),
    (Input::RIGHT, sim::moves::CLICK_RIGHT, "R"),
];

/// How long a press is held down: a tap, and two holds.
pub const HOLDS: [u16; 3] = [2, 30, 75];
/// What a fight is given before it counts as not won.
pub const LIMIT: u32 = 60 * 300;
/// The dodge goes this many frames before the hit.
const DODGE_LEAD: i32 = 3;
/// Frames of an opening kept back to leave in.
const EXIT: i32 = 6;
/// What a blow reaches past its own shape, metres.
const MARGIN: Fx = Fx::ratio(10, 10);

/// Which of the three a set is, written: `L`, `LR`.
pub fn set_name(set: u8) -> String {
    BUTTONS
        .iter()
        .filter(|b| set & b.1 != 0)
        .map(|b| b.2)
        .collect()
}

/// **One way of using a click that hurts**, as measured.
#[derive(Clone, Copy, Debug)]
pub struct Pattern {
    pub button: u16,
    pub hold: u16,
    /// Aimed at the body's feet, not its middle.
    pub low: bool,
    /// Metres of gap, body's edge to the fighter's middle, it hurts from.
    pub near: i32,
    pub far: i32,
    /// Damage a use, and frames to the first of it, and frames until the body
    /// is free again.
    pub damage: i32,
    pub hit_at: u32,
    pub busy: u32,
}

impl Pattern {
    fn score(&self) -> i64 {
        self.damage as i64 * 1000 / self.busy.max(20) as i64
    }
}

fn idle() -> [Input; 2] {
    [Input::default(); 2]
}

/// A flat world with one Big One frozen `gap` metres ahead of the fighter,
/// and where it stands.
fn range_world(class: Class, set: u8, gap: i32) -> World {
    let mut w = World::hunt_of([class; 2], SpeciesId::GNAWERS);
    w.players[1].health = 0;
    w.players[0].kit = Carry::graduate(set);
    let sp = w.critters.sp();
    for c in w.critters.iter_mut() {
        *c = Critter::EMPTY;
    }
    let lane = sim::critcheck::lane();
    let floor = |w: &World, at: V3| V3::new(at.x, w.arena().ground_under(at), at.z);
    let half = stat_fx(sp, gnawers::BIG_ONE, CritterField::Width).mul(Fx::ratio(1, 2));
    let to = lane.add(V3::new(Fx::from_int(gap).add(half), Fx::ZERO, Fx::ZERO));
    let mut c = Critter::new(sp, gnawers::BIG_ONE, floor(&w, to), 1 << 15);
    c.state = is::FLINCH;
    c.timer = u16::MAX;
    c.health = i16::MAX;
    w.critters[0] = c;
    let pack = w.pack.as_mut().expect("a pack");
    pack.grace = u16::MAX;
    pack.leader = u8::MAX;
    w.players[0].pos = floor(&w, lane);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    for _ in 0..3 {
        w.advance(idle());
    }
    w
}

fn look(w: &World, wire: u16, at: V3) -> i16 {
    let p = &w.players[0];
    aim::look_onto(p.pos, wire, p.aloft, p.clear, at)
}

/// One use of one button at one gap: (damage, frame of the first of it,
/// frames busy).
fn try_one(class: Class, set: u8, button: u16, hold: u16, low: bool, gap: i32) -> (i32, u32, u32) {
    let mut w = range_world(class, set, gap);
    let body = w.critters[0].body(w.critters.sp());
    let at = if low { body.foot } else { body.middle() };
    let wire = turns_to_aim(atan2_turns(
        at.z.sub(w.players[0].pos.z),
        at.x.sub(w.players[0].pos.x),
    ));
    let mut health = w.critters[0].health as i32;
    let (mut damage, mut hit_at, mut busy) = (0, 0, 0);
    for f in 0..240u32 {
        let bits = if f < hold as u32 { button } else { 0 };
        let pitch = look(&w, wire, at);
        w.advance([Input::looking_at(bits, wire, pitch), Input::default()]);
        let now = w.critters[0].health as i32;
        if now < health {
            damage += health - now;
            if hit_at == 0 {
                hit_at = f + 1;
            }
        }
        health = now;
        // Kept where it stood: what is asked is the reach from here.
        let c = &mut w.critters[0];
        c.health = c.health.max(i16::MAX / 2);
        health = health.max(i16::MAX as i32 / 2);
        if busy == 0 && f >= hold as u32 && w.players[0].action.actionable() {
            busy = f + 1;
        }
    }
    (damage, hit_at, busy.max(hold as u32 + 1))
}

/// **What the given clicks do**, found by doing them.
pub fn learn(class: Class, set: u8) -> Vec<Pattern> {
    let mut out: Vec<Pattern> = Vec::new();
    for (button, bit, _) in BUTTONS {
        if set & bit == 0 {
            continue;
        }
        for hold in HOLDS {
            for low in [false, true] {
                let mut best: Option<Pattern> = None;
                let mut run: Option<Pattern> = None;
                for gap in 1..=12 {
                    let (damage, hit_at, busy) = try_one(class, set, button, hold, low, gap);
                    if damage <= 0 {
                        run = None;
                        continue;
                    }
                    let p = run.get_or_insert(Pattern {
                        button,
                        hold,
                        low,
                        near: gap,
                        far: gap,
                        damage,
                        hit_at,
                        busy,
                    });
                    // The worst of the run: what can be counted on.
                    p.far = gap;
                    p.damage = p.damage.min(damage);
                    p.hit_at = p.hit_at.max(hit_at);
                    p.busy = p.busy.max(busy);
                    if best.is_none_or(|b| p.far - p.near > b.far - b.near) {
                        best = Some(*p);
                    }
                }
                let Some(b) = best else { continue };
                // The same button and hold aimed the other way: keep the one
                // that is worth more.
                match out
                    .iter_mut()
                    .find(|o| (o.button, o.hold) == (button, hold))
                {
                    Some(o) if (b.score(), b.far) > (o.score(), o.far) => *o = b,
                    Some(_) => {}
                    None => out.push(b),
                }
            }
        }
    }
    out
}

/// What is fought: a bred creature of the Underfall
/// (`sim::breed::bred::TABLE`), alone, with its health this many times over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Foe {
    pub kind: usize,
    pub health: i16,
}

/// **The squat plated flasher**: the Creature team's pick for the first small
/// hunt (`docs/world/creatures/first-hunt.md`).
pub const FLASHER: usize = 30;

impl Foe {
    pub fn name(self) -> String {
        match self.health {
            1 => format!("row {}", self.kind),
            n => format!("row {}, {n}x health", self.kind),
        }
    }
}

/// What the fighter is shown of the foe on one frame.
#[derive(Clone, Copy)]
struct Seen {
    here: bool,
    middle: V3,
    foot: V3,
    /// Half its breadth where it is nearest.
    edge: Fx,
    /// A blow under way: which, the frame it began, frames until it strikes,
    /// frames it strikes for, and how far.
    blow: Option<(usize, u32, i32, i32, Fx)>,
    recovering: bool,
}

const NOTHING: Seen = Seen {
    here: false,
    middle: V3::ZERO,
    foot: V3::ZERO,
    edge: Fx::ZERO,
    blow: None,
    recovering: false,
};

fn see(w: &World, foe: Foe, me: V3) -> Seen {
    let flat = |a: V3, b: V3| V3::new(a.x.sub(b.x), Fx::ZERO, a.z.sub(b.z)).flat_len();
    let kind = foe.kind;
    let Some(l): Option<Live> = w.bred.slot_of(kind).map(|s| w.bred.live[s]) else {
        // Not woken yet: where it sleeps, to be walked to.
        let at = world::home_in(kind, w.map_origin(), &w.terrain());
        return Seen {
            here: true,
            middle: at,
            foot: at,
            edge: flat(at, me),
            ..NOTHING
        };
    };
    if !l.alive() {
        return NOTHING;
    }
    let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
    let n = world::balls(&l, w.frame as i32, w.map_origin(), &mut balls);
    if n == 0 {
        return NOTHING;
    }
    let chest = V3::new(me.x, me.y.add(Fx::ratio(12, 10)), me.z);
    let (mut middle, mut reach_to) = (balls[0].0, Fx::from_int(10_000));
    let mut edge = Fx::from_int(10_000);
    for (c, r) in &balls[..n] {
        edge = edge.min(flat(*c, me).sub(*r));
        let d = wide_len(c.sub(chest)).sub(*r);
        if d < reach_to {
            reach_to = d;
            middle = *c;
        }
    }
    let mut out = Seen {
        here: true,
        middle,
        foot: V3::new(middle.x, l.pos().y, middle.z),
        edge: edge.max(Fx::ZERO),
        ..NOTHING
    };
    let (moves, count) = world::moves_of(kind);
    if l.act == 3
        && let Some(Some(spec)) = moves.get(l.index as usize).copied()
        && (l.index as usize) < count
    {
        let frame = l.act_a as i32;
        out.recovering = frame >= spec.startup + spec.active;
        if spec.damage > 0 {
            out.blow = Some((
                l.index as usize,
                w.frame.wrapping_sub(frame as u32),
                (spec.startup - frame).max(0),
                spec.active,
                spec.reach.add(MARGIN),
            ));
        }
    }
    out
}

const MEMORY: usize = 48;

struct Plan {
    foe: Foe,
    patterns: Vec<Pattern>,
    /// Frame each may next be tried.
    ready: Vec<u32>,
    memory: [Seen; MEMORY],
    at: usize,
    filled: usize,
    lapse: Lapse,
    wait: u32,
    dodge_left: u16,
    /// A press under way: which pattern, frames of hold left, and its aim.
    holding: Option<(usize, u16, u16)>,
    swings: u32,
}

impl Plan {
    fn act(&mut self, w: &World) -> Input {
        let me = w.players[0];
        self.memory[self.at] = see(w, self.foe, me.pos);
        self.at = (self.at + 1) % MEMORY;
        self.filled = (self.filled + 1).min(MEMORY);
        self.wait = self.wait.saturating_sub(1);
        self.dodge_left = self.dodge_left.saturating_sub(1);

        let behind = self.lapse.behind.min(self.filled - 1);
        let mut seen = self.memory[(self.at + MEMORY - 1 - behind) % MEMORY];
        if !seen.here {
            return Input::default();
        }
        let d = V3::new(
            seen.middle.x.sub(me.pos.x),
            Fx::ZERO,
            seen.middle.z.sub(me.pos.z),
        );
        let turns = atan2_turns(d.z, d.x);
        let dir = d.normalized();
        let wire = turns_to_aim(turns);

        // What is coming, in the present.
        let mut contact = i32::MAX;
        let mut active = 0;
        let mut reach = Fx::ZERO;
        if let Some((kind, began, into, frames, far)) = seen.blow {
            self.lapse.meets(kind, began);
            if self.lapse.saw {
                contact = into - behind as i32 + self.lapse.late;
                (active, reach) = (frames, far);
            } else {
                seen.recovering = false;
            }
        }
        let threatened = contact != i32::MAX && !seen.recovering && seen.edge.raw() <= reach.raw();

        if threatened
            && contact <= DODGE_LEAD
            && contact > -active
            && self.dodge_left == 0
            && (me.action.actionable() || self.holding.is_some())
        {
            self.holding = None;
            self.dodge_left = sim::tuning::dodge_frames();
            let side = V3::from_turns(turns.add(QUARTER));
            let off = if self.lapse.roll(2) == 0 {
                side
            } else {
                side.scale(Fx::ONE.neg())
            };
            return Input::aimed(steer(turns, off) | Input::SHIFT, wire);
        }

        // A press under way: hold it, the crosshair kept on the foe.
        if let Some((i, left, off)) = self.holding {
            let p = self.patterns[i];
            let at = if p.low { seen.foot } else { seen.middle };
            let wire = wire.wrapping_add(off);
            let pitch = look(w, wire, at);
            self.holding = (left > 0).then(|| (i, left - 1, off));
            let bits = if left > 0 { p.button } else { 0 };
            return Input::looking_at(bits, wire, pitch);
        }

        // Strike, with whichever click reaches, is ready and pays best.
        let gap = seen.edge;
        let near = |p: &Pattern| Fx::from_int(p.near).sub(Fx::ONE);
        let far = |p: &Pattern| Fx::from_int(p.far).add(Fx::ratio(1, 4));
        let best = (0..self.patterns.len())
            .filter(|&i| {
                let p = self.patterns[i];
                gap.raw() >= near(&p).raw()
                    && gap.raw() <= far(&p).raw()
                    && self.ready[i] <= w.frame
                    && (!threatened || contact > p.hit_at as i32 + EXIT)
            })
            .max_by_key(|&i| self.patterns[i].score());
        if let Some(i) = best
            && self.wait == 0
            && me.action.actionable()
        {
            let think = self
                .lapse
                .between(self.lapse.skill.think_min, self.lapse.skill.think_max);
            let p = self.patterns[i];
            if self.lapse.roll(100) < self.lapse.skill.punish {
                let off = self.lapse.off();
                self.swings += 1;
                self.holding = Some((i, p.hold - 1, off));
                // Its own lockout: the other click has the next turn.
                self.ready[i] = w.frame + p.busy + 45;
                self.wait = p.busy + think as u32;
                let at = if p.low { seen.foot } else { seen.middle };
                let wire = wire.wrapping_add(off);
                let pitch = look(w, wire, at);
                return Input::looking_at(p.button, wire, pitch);
            }
            self.wait = think as u32;
        }

        // Otherwise go where the best click is from, and out of the way of
        // what is coming.
        let Some(home) = self.patterns.iter().max_by_key(|p| p.score()).copied() else {
            return Input::aimed(steer(turns, dir), wire);
        };
        let pitch = look(w, wire, seen.middle);
        let walk = if threatened && contact > DODGE_LEAD && gap.raw() < far(&home).raw() {
            steer(turns, dir.scale(Fx::ONE.neg()))
        } else if gap.raw() > far(&home).sub(Fx::ratio(1, 2)).raw() {
            steer(turns, dir)
        } else if home.near > 1 && gap.raw() < near(&home).raw() {
            steer(turns, dir.scale(Fx::ONE.neg()))
        } else {
            0
        };
        Input::looking_at(walk, wire, pitch)
    }
}

/// How one fight went.
#[derive(Clone, Copy, Debug, Default)]
pub struct Run {
    pub won: bool,
    pub died: bool,
    pub frames: u32,
    /// Health lost, and the frames on which some was (runs of them count
    /// once).
    pub lost: i32,
    pub hits: u32,
    /// Of `lost`, what her own magic did (the Dual mage past a bar's break).
    pub own: i32,
    pub full: i32,
    pub swings: u32,
    pub its_left: i32,
}

/// The fight's world: the foe alone, the fighter 8, 16 or 24 m off.
fn fight_world(class: Class, set: u8, foe: Foe, seed: u32) -> World {
    let standoff = [8, 16, 24][(seed % 3) as usize];
    let mut w = World::bred_hunt([class; 2], foe.kind, standoff);
    w.players[1].health = 0;
    w.players[0].kit = Carry::graduate(set);
    w
}

/// **One fight.**
pub fn play(class: Class, set: u8, patterns: &[Pattern], foe: Foe, level: Level, seed: u32) -> Run {
    let mut w = fight_world(class, set, foe, seed);
    let mut plan = Plan {
        foe,
        patterns: patterns.to_vec(),
        ready: vec![0; patterns.len()],
        memory: [NOTHING; MEMORY],
        at: 0,
        filled: 0,
        lapse: Lapse::new(level.skill(), seed.wrapping_mul(977).wrapping_add(13)),
        wait: seed % 17,
        dodge_left: 0,
        holding: None,
        swings: 0,
    };
    let mut run = Run {
        full: w.players[0].health,
        ..Run::default()
    };
    let mut hurting = false;
    let mut its = 0;
    let mut woke = false;
    while w.frame < LIMIT && matches!(w.phase, Phase::Fighting) {
        let input = plan.act(&w);
        let before = w.players[0];
        w.advance([input, Input::default()]);
        run.frames = w.frame;
        let now = w.players[0];
        if stood_up(&before, &now) {
            run.lost += before.health;
            run.died = true;
            break;
        }
        let lost = (before.health - now.health).max(0);
        run.lost += lost;
        if lost > 0 && own_magic(&now, lost) {
            run.own += lost;
        } else if lost > 0 && !hurting {
            run.hits += 1;
        }
        hurting = lost > 3;
        if now.health <= 0 {
            run.died = true;
            break;
        }
        if let Some(slot) = w.bred.slot_of(foe.kind) {
            let l = &mut w.bred.live[slot];
            // As it wakes, the health asked for.
            if !woke && l.alive() {
                l.health = l.health.saturating_mul(foe.health);
                woke = true;
            }
            its = l.health as i32;
        }
        if woke && (its <= 0 || w.bred.slain & 1 << foe.kind != 0) {
            run.won = true;
            break;
        }
    }
    run.its_left = its.max(0);
    run.swings = plan.swings;
    run
}

/// Is what she just lost her own? A Dual mage with her bars further apart
/// than the band burns, a point or two a frame; a blow is far more than that.
fn own_magic(p: &sim::state::Player, lost: i32) -> bool {
    matches!(p.mechanic, Mechanic::Meter { .. })
        && lost <= 3
        && sim::dual::gap(p).raw() > Fx::from_int(sim::tuning::meter_band()).raw()
}
