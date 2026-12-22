//! The Brackenmaw's hunter: what a player who watched it feed does.
//!
//! **Get to its left, and hit the flank in the beat after it strikes.** It
//! strikes from its right and turns slowly to its left (`docs/world/creatures/
//! brackenmaw.md`, C8), so the scripted fighter waits off its left shoulder
//! outside what the left side's own moves reach (the Flank Snap and the
//! Haunch Swing), and goes in on a recovery long enough to arrive, swing and
//! leave -- at the flank under the withered leg, which is soft. When a tell it
//! has seen is going to arrive where it stands it dodges at the hit, out
//! to the side it is on.
//!
//! It sees the creature `REACTION` frames late, like every plan, and its
//! timing is a few frames off either way ([`SLOP_EARLY`], [`SLOP_LATE`]).

use sim::fixed::Fx;
use sim::math::{atan2_turns, wrap_turns};
use sim::monster;
use sim::species::SpeciesId;
use sim::state::Phase;
use sim::{Input, V3, World};

use crate::{Hands, Intent, Plan, QUARTER, REACTION, steer, turns_to_aim};

/// Wait off its left, out of reach of what the left covers.
pub const CIRCLE: Intent = Intent("Circle");
/// Go in on a recovery and hit the flank.
pub const PUNISH: Intent = Intent("Punish");
/// Get out of the way.
pub const EVADE: Intent = Intent("Evade");

const PROWL: u32 = 0;
const STARTUP: u32 = 1;
const ACTIVE: u32 = 2;

/// How far off its middle, to its left, the fighter waits: outside the Haunch
/// Swing's disc and the Flank Snap's (`species::brackenmaw` moves).
const STANDOFF: Fx = Fx::ratio(46, 10);
/// How far along the body from the hips the flank is, and how far out of the
/// middle: where the soft place is, eyeballed.
const FLANK_ALONG: Fx = Fx::ratio(9, 10);
const FLANK_OUT: Fx = Fx::ratio(3, 10);
/// How high it is, over the floor.
const FLANK_UP: Fx = Fx::ratio(10, 10);
/// A little past the poke's reach is still a hit on a flank this long.
const FLANK_HALF: Fx = Fx::ratio(6, 10);
/// Frames of an opening kept back to leave in.
const EXIT: i32 = 10;
/// How many frames early or late the dodge can be.
const SLOP_EARLY: i32 = 4;
const SLOP_LATE: i32 = 3;
/// The dodge goes this many frames before the hit.
const DODGE_LEAD: i32 = 3;
/// Past a move's reach by this much is out of it.
const ESCAPE_MARGIN: Fx = Fx::ratio(12, 10);
/// Frames between swings, so it does not mash.
const SWING_GAP: u16 = 24;

#[derive(Clone, Copy, Default)]
struct Seen {
    pos: V3,
    yaw: Fx,
    doing: u32,
    kind: u8,
    left: u16,
    open: bool,
    alive: bool,
}

pub struct Brackenmaw {
    who: usize,
    memory: [Seen; REACTION + 1],
    at: usize,
    filled: usize,
    intent: Intent,
    cooldown: u16,
    dodge_left: u16,
    slop: i32,
    rng: u32,
    stirred: bool,
    hands: Hands,
}

impl Brackenmaw {
    pub fn new(who: usize) -> Brackenmaw {
        Brackenmaw {
            who,
            memory: [Seen::default(); REACTION + 1],
            at: 0,
            filled: 0,
            intent: CIRCLE,
            cooldown: 0,
            dodge_left: 0,
            slop: 0,
            rng: 0x7F4A_7C15 ^ (who as u32).wrapping_mul(0x85EB_CA6B) | 1,
            stirred: false,
            hands: Hands::new(who, 0),
        }
    }

    pub fn seeded(mut self, seed: u32) -> Brackenmaw {
        self.rng ^= seed.wrapping_mul(0x27D4_EB2F);
        self.rng |= 1;
        self.hands = Hands::new(self.who, seed);
        self
    }

    fn recall(&self) -> Seen {
        let back = REACTION.min(self.filled.saturating_sub(1));
        let idx = (self.at + self.memory.len() - 1 - back) % self.memory.len();
        self.memory[idx]
    }
}

/// How far from the creature's middle a move's hit can reach.
fn reach_of(m: &monster::Attack) -> Fx {
    m.hit_x
        .abs()
        .max(m.hit_z.abs())
        .add(m.hit_radius)
        .add(sim::tuning::body_radius())
        .add(m.advance.mul(Fx::from_int(m.active as i32)).mul(sim::DT))
}

/// Frames until a move's hit arrives, in the present.
fn frames_to_contact(m: &monster::Attack, seen: &Seen) -> i32 {
    (if seen.doing == STARTUP {
        seen.left as i32 + 1
    } else {
        -((m.active as i32) - seen.left as i32)
    }) - REACTION as i32
}

/// Where its flank is, eyeballed from where it was and which way it faced.
fn flank_of(seen: &Seen) -> V3 {
    let along = V3::from_turns(seen.yaw);
    let left = V3::from_turns(seen.yaw.sub(QUARTER));
    seen.pos
        .add(along.scale(FLANK_ALONG))
        .add(left.scale(FLANK_OUT))
        .add(V3::new(Fx::ZERO, FLANK_UP, Fx::ZERO))
}

impl Plan for Brackenmaw {
    fn watch(&mut self, w: &World) {
        let seen = match w.monster() {
            Some(b) => Seen {
                pos: b.pos,
                yaw: b.yaw,
                doing: b.doing.tag(),
                kind: b.doing.attacking().unwrap_or(monster::NO_PART),
                left: b.doing.frames_left(),
                open: b.doing.open(),
                alive: b.alive(),
            },
            None => Seen::default(),
        };
        self.memory[self.at] = seen;
        self.at = (self.at + 1) % self.memory.len();
        self.filled = (self.filled + 1).min(self.memory.len());
    }

    fn act(&mut self, w: &World) -> Input {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.dodge_left = self.dodge_left.saturating_sub(1);
        let me = w.players[self.who];
        let (Some(beast), true) = (w.monster().copied(), me.health > 0) else {
            return Input::default();
        };
        if !matches!(w.phase, Phase::Fighting) {
            return Input::default();
        }
        let seen = self.recall();
        self.stirred |= seen.doing == STARTUP;
        let sp = SpeciesId::BRACKENMAW.get();
        let to_beast = V3::new(seen.pos.x.sub(me.pos.x), Fx::ZERO, seen.pos.z.sub(me.pos.z));
        let range = to_beast.flat_len();
        let toward = to_beast.normalized();
        let aim = atan2_turns(toward.z, toward.x);
        let wire = turns_to_aim(aim.sub(me.carry_yaw));
        if !seen.alive {
            return Input::default();
        }
        // Where the fighter is, as the creature sees it: positive on its right.
        let bearing = wrap_turns(atan2_turns(toward.z.neg(), toward.x.neg()).sub(seen.yaw));
        let on_right = bearing.raw() >= 0;

        // 1. Get out of the way, at the hit.
        let coming = (seen.doing == STARTUP || seen.doing == ACTIVE)
            .then_some(seen.kind)
            .filter(|k| *k != monster::NO_PART)
            .map(|k| sp.attack(k));
        let to_land = if seen.doing == STARTUP {
            seen.left as i32
        } else {
            0
        };
        let closing = me.vel.dot(toward).max(Fx::ZERO);
        let at_landing = range.sub(closing.mul(Fx::from_int(to_land)).mul(sim::DT));
        let threatened = coming.is_some_and(|m| {
            m.damage > 0 && at_landing.raw() < reach_of(&m).add(ESCAPE_MARGIN).raw()
        });
        if threatened && let Some(m) = coming {
            if seen.doing == STARTUP && seen.left == m.startup {
                self.rng ^= self.rng << 13;
                self.rng ^= self.rng >> 17;
                self.rng ^= self.rng << 5;
                let span = (SLOP_LATE + SLOP_EARLY + 1) as u32;
                self.slop = (self.rng % span) as i32 - SLOP_LATE;
            }
            let contact = frames_to_contact(&m, &seen) - self.slop;
            if contact <= DODGE_LEAD && self.dodge_left == 0 && me.action.actionable() {
                self.intent = EVADE;
                self.dodge_left = sim::tuning::dodge_frames();
                // Out to the side the fighter is on, its flank.
                let out =
                    V3::from_turns(seen.yaw.add(if on_right { QUARTER } else { QUARTER.neg() }));
                let dodge = Input::aimed(steer(aim, out) | Input::SHIFT, wire);
                return self.hands.leave(w, &me, out, dodge);
            }
        }
        let hit_due = coming.map_or(i32::MAX, |m| frames_to_contact(&m, &seen) - self.slop);

        // 2. Wait off its left; go in on a recovery long enough to arrive,
        //    swing and leave.
        let flank = flank_of(&seen);
        let to_flank = V3::new(flank.x.sub(me.pos.x), Fx::ZERO, flank.z.sub(me.pos.z));
        let flank_range = to_flank.flat_len();
        let flank_aim = atan2_turns(to_flank.z, to_flank.x);
        let flank_wire = turns_to_aim(flank_aim.sub(me.carry_yaw));
        let poke = sim::moves::get(me.class, sim::state::SLOT_POKE);
        let strike = self.hands.reach(&me).add(FLANK_HALF);
        let pause = if seen.doing == PROWL {
            0
        } else {
            beast.sp().think_frames() as i32
        };
        let window = seen.left as i32 + pause - REACTION as i32;
        let gap = flank_range.sub(strike).max(Fx::ZERO);
        let walk_frames = gap.div(sim::tuning::move_speed().mul(sim::DT)).to_int();
        let needed = walk_frames + (poke.startup + poke.active) as i32;
        let going_in = seen.open && window > needed + EXIT;
        self.intent = if going_in { PUNISH } else { CIRCLE };

        let left_of = V3::from_turns(seen.yaw.sub(QUARTER));
        let station = if going_in {
            flank
        } else {
            seen.pos.add(left_of.scale(STANDOFF))
        };
        let to_station = V3::new(station.x.sub(me.pos.x), Fx::ZERO, station.z.sub(me.pos.z));
        let walk = if going_in && flank_range.raw() < strike.raw() {
            0
        } else if to_station.flat_len().raw() > Fx::ratio(7, 10).raw() {
            steer(aim, to_station)
        } else {
            0
        };
        // Out before it closes.
        let close = range.raw() < Fx::from_int(4).raw();
        if close && seen.open && window <= EXIT && self.dodge_left == 0 && me.action.actionable() {
            self.intent = EVADE;
            self.dodge_left = sim::tuning::dodge_frames();
            let out = V3::from_turns(seen.yaw.sub(QUARTER));
            let dodge = Input::aimed(steer(aim, out) | Input::SHIFT, wire);
            return self.hands.leave(w, &me, out, dodge);
        }
        let swing = if self.cooldown == 0
            && me.action.actionable()
            && flank_range.raw() < strike.raw()
            && seen.open
            && window > (poke.startup + poke.active) as i32 + EXIT
            && hit_due > (poke.startup + poke.active + poke.recovery) as i32 + DODGE_LEAD
        {
            self.cooldown = SWING_GAP;
            Input::LEFT
        } else {
            0
        };
        let aimed = if swing != 0 || going_in {
            flank_wire
        } else {
            wire
        };
        let input = Input::aimed(walk | swing, aimed);
        if swing != 0 {
            let at = flank;
            return self.hands.hit(w, &me, at, input, Some(window));
        }
        input
    }

    fn intent(&self) -> Intent {
        self.intent
    }

    fn hands(&mut self) -> Option<&mut Hands> {
        Some(&mut self.hands)
    }

    fn hands_ref(&self) -> Option<&Hands> {
        Some(&self.hands)
    }
}

/// None of its moves throws a rider.
pub fn bucks(_: u8) -> bool {
    false
}

pub static CARD: crate::plans::Card = crate::plans::Card {
    species: SpeciesId::BRACKENMAW,
    plan: |who, seed, _hop| Box::new(Brackenmaw::new(who).seeded(seed)),
    bucks,
    words: crate::plans::Words {
        weak_hits: "soft-place hits",
        broken: "parts broken",
        into_breakables: "damage into the neck plate",
        into_breakables_why: "opening it up and quieting it",
        worst: "worst part",
        ride_for: "nothing to ride yet",
        toppled_pool: "off a pool under a fallen Brackenmaw",
    },
    tally: None,
    gamble: None,
};
