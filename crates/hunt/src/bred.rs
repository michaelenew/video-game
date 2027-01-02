//! **The hunter against a bred creature** (`sim::breed::world`): the first
//! fights with the Underfall's dozen.
//!
//! A bred creature is not a species: it has no `SpeciesId`, no table row and no
//! `Card`, so the shared report (which prints a species' moves and parts) does
//! not fit it. This is the same instrument, smaller: the plan sees the world as
//! it was [`REACTION`] frames ago and nothing about the creature's mind -- its
//! record, which is what a screen shows (where it stands, which way it faces,
//! which move it has begun and how far through it is) -- and the report says
//! how the fight went.
//!
//! **The plan** is a decent player's, no cleverer: walk at it; when a move it
//! has begun would reach where the fighter stands, step out of it at the hit
//! (a dodge, timed to land on the move's first active frame); when it is not
//! reaching, or is in the recovery of a move, close and swing; leave before
//! the next one lands.
//!
//! **The report** is [`Fight`]: outcome, frames, the health each side lost, and
//! for every move the creature began, whether it could be answered on sight
//! (its startup longer than the reaction), whether the fighter was in its way,
//! whether it landed and whether the fighter had dodged it. M2 of
//! `docs/design/monster-design.md` asks that none cannot be answered; this
//! counts them.

use sim::breed::world::{self, LIVE, Live, MAX_BALLS};
use sim::fixed::Fx;
use sim::math::{atan2_turns, wrap_turns};
use sim::state::{Action, ImpactRecovery, Phase};
use sim::{Class, Input, V3, World};

use crate::duel::Skill;
use crate::{Hands, Intent, QUARTER, REACTION, steer, turns_to_aim};

/// First-job practice for the player and the exchange rig. A fresh arrival
/// with a companion from the wreck and no meals or trophies. Rebuild via
/// the normal save path so the course targets are put away and the hunter
/// can actually be hurt, fall and retry.
pub fn harrowgate(class: Class) -> Option<sim::replay::Start> {
    use sim::{arena::ArenaId, input::Travel};

    // A graduate's start. The Recruit's are `sim::harrow::start`'s.
    if !sim::class::MOVERS.contains(&class) {
        return None;
    }
    // Starting a raw Yard would put on the first course's Champion kit
    // regardless of the job selected. Enter on the real road from the summit.
    let mut w = World::versus_in([class; 2], ArenaId::UNDERFALL).seated(1);
    w.players[0].kit = sim::salvage::Carry::GRADUATED;
    w.morphs[0] = sim::morph_seat::MorphSeat::unformed(0);
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    sim::replay::Camp::arrival(&w, &[]).filter(|start| start.classes[0] == class)
}

/// **The world at the first hunt's camp for `class`**, the hunter's start
/// included. A Recruit (the class that fights it in the story) is not a
/// camp arrival's class, so it is the Champion's arrival recast in place, in
/// bare hands as `World::recruited` leaves it.
pub fn harrow_world(class: Class) -> Option<World> {
    if class != Class::Recruit {
        return harrowgate(class).map(|start| start.world());
    }
    let mut w = harrowgate(Class::Champion)?.world();
    w.players[0].kit = sim::salvage::Carry::NONE;
    w.recruited(0);
    Some(w)
}

/// Walk at it.
pub const APPROACH: Intent = Intent("Approach");
/// In reach and not being struck at: swing.
pub const STRIKE: Intent = Intent("Strike");
/// Get out of the way.
pub const EVADE: Intent = Intent("Evade");
/// Wait for it to wake.
pub const WAIT: Intent = Intent("Wait");

/// How far past a move's reach counts as in its way, metres: the fighter's own
/// radius and a step.
const MARGIN: Fx = Fx::ratio(14, 10);
/// The dodge goes this many frames before the hit.
const DODGE_LEAD: i32 = 3;
/// Frames between swings, so it does not mash.
const SWING_GAP: u16 = 24;
/// Nearer its body than this the parts themselves strike, metres.
const BY_THE_BODY: Fx = Fx::ratio(1, 2);
/// Further than anything carries a fighter in a frame, metres.
const STOOD_UP: Fx = Fx::from_int(4);
/// Frames of an opening kept back to leave in.
const EXIT: i32 = 8;

#[derive(Clone, Copy)]
struct Seen {
    live: Live,
    frame: u32,
    here: bool,
}

/// The most frames behind the present anybody here sees ([`Skill::react_max`]).
const BEHIND: usize = 45;

/// **How a person falls short of the plan** ([`Skill`], the sparring bot's own
/// five): sees later, misses some of what begins, times a dodge early or late,
/// aims a little off, and lets openings go. It draws its own dice, so a hunt
/// with no [`Lapse`] is what it was.
pub(crate) struct Lapse {
    pub(crate) skill: Skill,
    rng: u32,
    pub(crate) behind: usize,
    /// The moves it is watching, by whose and the frame they began, and what
    /// it made of each: whether it saw it at all, and how early or late its
    /// dodge is.
    met: [(usize, u32, bool, i32); LIVE],
    next: usize,
    pub(crate) saw: bool,
    pub(crate) late: i32,
}

impl Lapse {
    pub(crate) fn new(skill: Skill, seed: u32) -> Lapse {
        Lapse {
            skill,
            rng: seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995,
            behind: skill.react_max as usize,
            met: [(usize::MAX, 0, false, 0); LIVE],
            next: 0,
            saw: false,
            late: 0,
        }
    }

    /// One of `0..n`.
    pub(crate) fn roll(&mut self, n: u32) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng % n.max(1)
    }

    pub(crate) fn between(&mut self, a: u16, b: u16) -> u16 {
        a + self.roll((b - a) as u32 + 1) as u16
    }

    /// A move that began on `frame` of the world: made up its mind once.
    pub(crate) fn meets(&mut self, kind: usize, frame: u32) {
        if let Some(m) = self.met.iter().find(|m| (m.0, m.1) == (kind, frame)) {
            (self.saw, self.late) = (m.2, m.3);
            return;
        }
        self.saw = self.roll(100) < self.skill.notice;
        self.late = self.roll(self.skill.slop as u32 * 2 + 1) as i32 - self.skill.slop;
        self.behind = self.between(self.skill.react_min, self.skill.react_max) as usize;
        self.met[self.next] = (kind, frame, self.saw, self.late);
        self.next = (self.next + 1) % LIVE;
    }

    /// Off by up to its error, in the wire's turns.
    pub(crate) fn off(&mut self) -> u16 {
        let e = self.skill.aim_error.raw().max(0);
        (self.roll(e as u32 * 2 + 1) as i32 - e) as u16
    }
}

/// One fighter's plan against one creature of the Underfall's dozen.
pub struct BredPlan {
    who: usize,
    kind: usize,
    memory: [[Seen; LIVE]; BEHIND + 1],
    /// It minds whichever is nearest or about to strike, not `kind` alone.
    pub crowd: bool,
    /// It never dodges: it walks aside, and jumps as the blow lands.
    pub walks: bool,
    /// Sidestep a marked charge on sight. Commit the attack after seeing
    /// recovery. A deliberately conservative comparison for the first hunt.
    pub counter: bool,
    /// **The window pilot** (the simplest thing the ground marks teach): while
    /// the animal is in the recovery of a move of its own, walk to reach and
    /// thrust; the moment it is not, leave it the room it needs to be dodged
    /// from, and wait.
    pub window: bool,
    /// **Stand off**: walk to this many metres from it (its edge) and stand
    /// there, never dodging or swinging: what a fighter who hangs back draws.
    pub hold: Option<i32>,
    /// Where it stands off, once chosen: a point, not a distance it keeps.
    held: Option<V3>,
    at: usize,
    filled: usize,
    intent: Intent,
    cooldown: u16,
    dodge_left: u16,
    hands: Hands,
    lapse: Option<Lapse>,
    /// It knows which moves are answered by being out of their range
    /// (`breed::strike::answer_for`), and walks out of those it has time for.
    pub knows: bool,
    /// Which of its moves burst round it, on the last frame they strike.
    bursts: [bool; sim::breed::build::MAX_MOVES],
    /// What it did, for the report.
    pub dodges: u32,
    pub swings: u32,
}

impl BredPlan {
    pub fn new(who: usize, kind: usize, seed: u32) -> BredPlan {
        BredPlan {
            who,
            kind,
            memory: [[Seen {
                live: Live::EMPTY,
                frame: 0,
                here: false,
            }; LIVE]; BEHIND + 1],
            crowd: false,
            walks: false,
            counter: false,
            window: false,
            hold: None,
            held: None,
            at: 0,
            filled: 0,
            intent: WAIT,
            cooldown: 0,
            dodge_left: 0,
            hands: Hands::new(who, seed),
            lapse: None,
            knows: false,
            bursts: bursts(kind),
            dodges: 0,
            swings: 0,
        }
    }

    /// Played by somebody this good, and no better.
    pub fn played_by(mut self, skill: Skill, seed: u32) -> BredPlan {
        self.lapse = Some(Lapse::new(skill, seed));
        self
    }

    fn behind(&self) -> usize {
        self.lapse.as_ref().map_or(REACTION, |l| l.behind)
    }

    pub fn watch(&mut self, w: &World) {
        self.memory[self.at] = std::array::from_fn(|k| Seen {
            live: w.bred.live[k],
            frame: w.frame,
            here: w.bred.live[k].alive()
                || w.bred.slot_of(self.kind) == Some(k)
                    && w.bred.live[k].kind as usize == self.kind,
        });
        self.at = (self.at + 1) % self.memory.len();
        self.filled = (self.filled + 1).min(self.memory.len());
    }

    /// What it saw, a reaction ago, of the one it minds.
    fn recall(&self) -> Seen {
        let back = self.behind().min(self.filled.saturating_sub(1));
        let then = &self.memory[(self.at + self.memory.len() - 1 - back) % self.memory.len()];
        then.iter()
            .find(|s| s.here && s.live.kind as usize == self.kind)
            .copied()
            .unwrap_or(Seen {
                live: Live::EMPTY,
                frame: then[0].frame,
                here: false,
            })
    }

    /// **Which of them it minds**: of those awake within thirty metres, one
    /// striking at it before one that is not, and then the nearest.
    fn look_round(&mut self, w: &World) {
        let me = w.players[self.who].pos;
        let back = self.behind().min(self.filled.saturating_sub(1));
        let then = self.memory[(self.at + self.memory.len() - 1 - back) % self.memory.len()];
        let next = then
            .iter()
            .filter(|s| s.here && s.live.alive())
            .map(|s| (s, s.live.pos().sub(me).flat_len()))
            .filter(|(_, d)| *d < Fx::from_int(30))
            .min_by_key(|(s, d)| {
                let kind = s.live.kind as usize;
                let near = d.sub(world::bound_at(&s.live));
                let strikes = s.live.act == 3
                    && world::moves_of(kind).0[s.live.index as usize].is_some_and(|m| {
                        m.damage > 0
                            && (s.live.act_a as i32) < m.startup + m.active
                            && near <= m.reach.add(MARGIN)
                    });
                (!strikes, near.raw())
            })
            .map(|(s, _)| s.live.kind as usize);
        if let Some(kind) = next
            && kind != self.kind
        {
            self.kind = kind;
            self.bursts = bursts(kind);
        }
    }

    /// One frame of input.
    pub fn act(&mut self, w: &World) -> Input {
        let input = self.decide(w);
        let me = w.players[self.who];
        self.hands.finish(w, &me, input)
    }

    fn decide(&mut self, w: &World) -> Input {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.dodge_left = self.dodge_left.saturating_sub(1);
        if self.crowd {
            self.look_round(w);
        }
        let me = w.players[self.who];
        if me.health <= 0 || !matches!(w.phase, Phase::Fighting) {
            return Input::default();
        }
        let origin = w.map_origin();
        let seen = self.recall();
        // Where the creature sleeps, for walking to it before it has woken.
        let home = {
            let t = w.terrain();
            world::home_in(self.kind, origin, &t)
        };
        let live = if seen.here { seen.live } else { Live::EMPTY };
        if seen.here && !live.alive() {
            self.intent = WAIT;
            return Input::default();
        }
        let toward = |p: V3| -> (V3, Fx, u16) {
            let d = V3::new(p.x.sub(me.pos.x), Fx::ZERO, p.z.sub(me.pos.z));
            let aim = atan2_turns(d.z, d.x);
            (d.normalized(), aim, turns_to_aim(aim.sub(me.carry_yaw)))
        };
        if !seen.here {
            // Not woken: go to where it sleeps, as far as its near line.
            let (dir, aim, wire) = toward(home);
            self.intent = APPROACH;
            let far = V3::new(home.x.sub(me.pos.x), Fx::ZERO, home.z.sub(me.pos.z)).flat_len();
            let walk = if far.raw() > Fx::from_int(4).raw() {
                steer(aim, dir)
            } else {
                0
            };
            return Input::aimed(walk, wire);
        }

        // The creature as the fighter last saw it: its body, in balls.
        let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
        let n = world::balls(&live, seen.frame as i32, origin, &mut balls);
        if n == 0 {
            return Input::default();
        }
        // The nearest part, flat, edge to centre.
        let flat = |a: V3, b: V3| V3::new(a.x.sub(b.x), Fx::ZERO, a.z.sub(b.z)).flat_len();
        let (mut near, mut edge) = (balls[0].0, Fx::from_int(10_000));
        for (c, r) in &balls[..n] {
            let d = flat(*c, me.pos).sub(*r);
            if d < edge {
                edge = d;
                near = *c;
            }
        }
        let edge = edge.max(Fx::ZERO);
        // And the part nearest the fighter's chest, in three dimensions: what
        // a swing is aimed at.
        let chest = V3::new(me.pos.x, me.pos.y.add(Fx::ratio(12, 10)), me.pos.z);
        let (mut aimed, mut reach_to) = (near, Fx::from_int(10_000));
        for (c, r) in &balls[..n] {
            let d = sim::math::wide_len(c.sub(chest)).sub(*r);
            if d < reach_to {
                reach_to = d;
                aimed = *c;
            }
        }
        let reach_to = reach_to.max(Fx::ZERO);
        let (dir, aim, wire) = toward(near);
        let (moves, count) = world::moves_of(self.kind);

        // What it has begun, and when it lands, in the present.
        let mut contact = i32::MAX;
        let mut coming = None;
        let mut recovering = false;
        if live.act == 3
            && let Some(Some(spec)) = moves
                .get(live.index as usize)
                .copied()
                .filter(|_| (live.index as usize) < count)
        {
            let frame = live.act_a as i32;
            let into = spec.startup - frame;
            // In the present, the view being a reaction old.
            contact = into - self.behind() as i32;
            // A burst lands on its last frame, unless the body itself is on
            // her as it swells: dodged at its first, she is caught by it as
            // the dodge ends (row 29's flash, twelve frames long).
            if self.bursts[live.index as usize] && edge > BY_THE_BODY {
                contact += spec.active - 1;
            }
            recovering = frame >= spec.startup + spec.active;
            coming = Some(spec);
            if let Some(l) = self.lapse.as_mut() {
                l.meets(self.kind, seen.frame.wrapping_sub(frame as u32));
                contact += l.late;
                if !l.saw {
                    // It went by unseen: neither dodged nor punished.
                    (contact, coming, recovering) = (i32::MAX, None, false);
                }
            }
        }
        let threatened = coming.is_some_and(|s| {
            s.damage > 0 && !recovering && edge.raw() <= s.reach.add(MARGIN).raw()
        });

        // Read the lane as it looked a reaction ago. The head can be
        // several metres behind the far end. Wait alongside its line
        // there so we can reach it as it skids to a stop.
        if self.counter
            && coming.is_some_and(|s| s.kind == sim::breed::build::MoveKind::Charge)
            && let Some(line) = world::stone_cue(&live, seen.frame as i32, origin, &w.terrain())
                .and_then(|cue| cue.line)
        {
            let side = V3::new(line.dir.z.neg(), Fx::ZERO, line.dir.x);
            let across = me.pos.sub(line.from).dot(side);
            let out = if across < Fx::ZERO {
                side.scale(Fx::ONE.neg())
            } else {
                side
            };
            let margin = line.half.add(sim::tuning::body_radius());
            let end = line.from.add(line.dir.scale(line.length));
            let toward_end = end.sub(me.pos).dot(line.dir);
            let walk = if across.abs() < margin {
                steer(aim, out)
            } else if toward_end.abs() > Fx::from_int(2) {
                steer(aim, line.dir.scale(toward_end))
            } else {
                0
            };
            self.intent = EVADE;
            return Input::aimed(walk, wire);
        }

        // 0. Out of its range, where that is the answer and there is time.
        if self.knows
            && threatened
            && contact > DODGE_LEAD
            && coming.is_some_and(|s| {
                let g = sim::breed::world::genome_of(self.kind);
                sim::breed::strike::answer_for(g, s.kind) == sim::breed::strike::Answer::BackOff
            })
        {
            self.intent = EVADE;
            return Input::aimed(steer(aim, dir.scale(Fx::ONE.neg())), wire);
        }

        // Nor does everybody dodge: aside on foot, and a jump as it lands.
        if self.walks && threatened && contact > -coming.map_or(0, |s| s.active) {
            self.intent = EVADE;
            let side = V3::from_turns(live.facing().add(QUARTER));
            let off = if side.dot(dir).raw() >= 0 {
                side.scale(Fx::ONE.neg())
            } else {
                side
            };
            let mut keys = steer(aim, off);
            if contact <= DODGE_LEAD && self.dodge_left == 0 {
                self.dodge_left = sim::tuning::dodge_frames();
                keys |= Input::SPACE;
            }
            return Input::aimed(keys, wire);
        }

        if let Some(metres) = self.hold {
            // A point `metres` off it, on the side the fighter came from, chosen
            // once: a fighter who hangs back stays where it is.
            let spot = *self.held.get_or_insert_with(|| {
                let from = V3::new(me.pos.x.sub(near.x), Fx::ZERO, me.pos.z.sub(near.z));
                near.add(
                    from.normalized()
                        .scale(Fx::from_int(metres).add(edge.min(Fx::from_int(3)))),
                )
            });
            let (dir, aim, wire) = toward(spot);
            let far = V3::new(spot.x.sub(me.pos.x), Fx::ZERO, spot.z.sub(me.pos.z)).flat_len();
            self.intent = APPROACH;
            let walk = if far > Fx::ratio(1, 2) {
                steer(aim, dir)
            } else {
                0
            };
            let (_, _, face) = toward(near);
            return Input::aimed(walk, if walk == 0 { face } else { wire });
        }
        // 1. Out of the way, at the hit.
        if threatened
            && contact <= DODGE_LEAD
            && contact > -coming.map_or(0, |s| s.active)
            && self.dodge_left == 0
            && me.action.actionable()
        {
            self.intent = EVADE;
            self.dodge_left = sim::tuning::dodge_frames();
            self.dodges += 1;
            // Out to the side, off the line from it to the fighter.
            let facing = live.facing();
            let side = V3::from_turns(facing.add(QUARTER));
            let off = if side.dot(dir).raw() >= 0 {
                side.scale(Fx::ONE.neg())
            } else {
                side
            };
            // To punish a short recovery, slip forward past the
            // shoulder. A retreat then a lateral roll often finished
            // five metres away by the time the frill dropped.
            let off = if self.counter {
                dir.add(V3::new(dir.z.neg(), Fx::ZERO, dir.x))
            } else {
                off
            };
            let dodge = Input::aimed(steer(aim, off) | Input::SHIFT, wire);
            return dodge;
        }

        // 2. Swing when in reach, and nothing is about to land.
        let poke = sim::moves::get(me.class, sim::state::SLOT_POKE);
        // At full casting range the caster's pillar burns empty ground after
        // a charge. Close to the edge of the recovery before planting it.
        // This is a choice of footing, not a change to the spell's range.
        let reach = self.hands.reach(&me);
        let reach = if me.class == Class::Elementalist && self.kind == sim::breed::homes::FIRST_HUNT
        {
            reach.min(Fx::from_int(4))
        } else {
            reach
        };
        let open =
            !threatened || recovering || contact > (poke.startup + poke.active) as i32 + EXIT;
        let mut go =
            reach_to.raw() <= reach.raw() && open && self.cooldown == 0 && me.action.actionable();
        // A pillar stays where it was planted. Commit it after seeing
        // the frill fall, instead of spending the opening on cooldown.
        if self.counter
            || self.window
            || (me.class == Class::Elementalist && self.kind == sim::breed::homes::FIRST_HUNT)
        {
            go &= recovering;
        }
        let (mut think, mut off) = (0, 0);
        if go && let Some(l) = self.lapse.as_mut() {
            (think, off) = (l.between(l.skill.think_min, l.skill.think_max), l.off());
            if l.roll(100) >= l.skill.punish {
                // It lets that one go, and looks again.
                (go, self.cooldown) = (false, think);
            }
        }
        if go {
            self.intent = STRIKE;
            self.cooldown = SWING_GAP + think;
            self.swings += 1;
            let (_, _, swing_wire) = toward(aimed);
            let swing_wire = swing_wire.wrapping_add(off);
            let pitch = sim::aim::look_onto(me.pos, swing_wire, me.aloft, me.clear, aimed);
            let input = Input::looking_at(Input::LEFT, swing_wire, pitch);
            // How long the opening has left, in the present: what a class
            // that plants something before it shoots plans by.
            let window = match coming {
                Some(spec) if recovering => {
                    spec.startup + spec.active + spec.recovery
                        - live.act_a as i32
                        - self.behind() as i32
                }
                Some(_) if threatened => (contact - EXIT).max(0),
                _ => 90,
            };
            return self.hands.hit(w, &me, aimed, input, Some(window.max(0)));
        }

        // 3. Otherwise walk at it; stay out of what is about to land.
        self.intent = APPROACH;
        if self.window && !recovering {
            // Not its window: keep the room a dodge needs, and wait.
            let room = Fx::from_int(5);
            // ...but a quarry that has gone home is walked up to: waiting
            // for an opening it cannot make is not a hunt.
            let walk = if edge < room {
                steer(aim, dir.scale(Fx::ONE.neg()))
            } else if edge > Fx::from_int(10) {
                steer(aim, dir)
            } else {
                0
            };
            return Input::aimed(walk, wire);
        }
        if !self.counter && threatened && contact > DODGE_LEAD && edge.raw() < reach.raw() {
            // Too close for what is coming: back off a step.
            return Input::aimed(steer(aim, dir.scale(Fx::ONE.neg())), wire);
        }
        // Her scythe's sweep is shorter than half her cast, and a creature that
        // stands still does not come to her: she closes to the sweep.
        let keep = if me.class == Class::BloodMage {
            sim::state::scythe_reach(&me).mul(Fx::ratio(7, 10))
        } else {
            reach.mul(Fx::ratio(7, 10))
        };
        let walk = if reach_to.raw() > keep.raw() {
            steer(aim, dir)
        } else {
            0
        };
        Input::aimed(walk, wire)
    }

    pub fn intent(&self) -> Intent {
        self.intent
    }
}

/// Which of a kind's moves are an area that lands at the end of its strike.
fn bursts(kind: usize) -> [bool; sim::breed::build::MAX_MOVES] {
    use sim::breed::strike::{Delivery, motion};
    let g = sim::breed::world::genome_of(kind);
    let q = sim::breed::posture::posture(g);
    let (moves, count) = world::moves_of(kind);
    std::array::from_fn(|i| {
        i < count
            && moves[i].is_some_and(|s| matches!(motion(g, &q, s.kind).delivery, Delivery::Area(_)))
    })
}

/// Who fights, and against how many.
#[derive(Clone, Copy, Debug, Default)]
pub struct How {
    /// A Recruit (`sim::salvage`), in bare hands.
    pub recruit: bool,
    /// Played as well as this person would; `None`: as well as the plan can.
    pub by: Option<Skill>,
    /// It backs out of what is answered by being out of its range.
    pub knows: bool,
    /// It never dodges.
    pub walks: bool,
    /// Every other kind of the place is alive too, where it lives.
    pub crowd: bool,
    pub window: bool,
    pub hold: Option<i32>,
}

/// **Did the fighter die this frame?** Beside a bred creature a death is never
/// seen at nought: the Underfall stands a dead fighter up where they came in,
/// whole, in the same frame (`World::stand_back`). So it is read off that:
/// whole again, and somewhere else.
pub fn stood_up(before: &sim::state::Player, after: &sim::state::Player) -> bool {
    after.health > before.health && after.pos.sub(before.pos).flat_len() > STOOD_UP
}

/// How one fight went.
#[derive(Clone, Debug, Default)]
pub struct Fight {
    pub kind: usize,
    pub class: &'static str,
    /// `Some(frame)` the creature died; `None` it did not.
    pub killed: Option<u32>,
    /// The fighter died, on this frame.
    pub died: Option<u32>,
    /// The first hunt's animal only: recoveries of its own moves in which a blow
    /// landed in full (`world::open`), and the frames it was guarded.
    pub openings: u32,
    /// Recoveries it offered, struck in or not.
    pub offered: u32,
    pub guarded_frames: u32,
    /// Health it lost while its frill was down (in an opening).
    pub open_damage: i32,
    /// Frames its frill was down, and the swings thrown in them.
    pub open_frames: u32,
    pub open_swings: u32,
    /// The longest run of frames with neither a warning to answer nor an opening.
    pub longest_dead: u32,
    pub frames: u32,
    /// Times the fighter was floored (`ImpactRecovery::None` to `Airborne`).
    pub downed: u32,
    /// Frames the fighter spent in any knockdown state.
    pub down_frames: u32,
    /// Health the creature began with and ended with.
    pub creature_health: (i32, i32),
    /// Health the fighter began with and ended with.
    pub fighter_health: (i32, i32),
    /// Frames until it woke at all, if it did.
    pub woke_at: Option<u32>,
    /// Every move it began.
    pub starts: u32,
    /// Of those, with a startup longer than the reaction (answerable on sight).
    pub reactable: u32,
    /// Of those, begun with the fighter in its way (within its reach).
    pub aimed_at_me: u32,
    /// Of those, that landed on the fighter.
    pub landed: u32,
    /// Of those in its way and reactable, that did not land.
    pub answered: u32,
    /// Moves by kit index: begun, landed.
    pub by_move: Vec<(u32, u32)>,
    /// The kit index of the first move it began: what it opened with.
    pub first: Option<usize>,
    pub dodges: u32,
    pub swings: u32,
    /// Of a crowd: the others it killed, and the most awake within thirty
    /// metres of it at once.
    pub others: u32,
    pub round_it: u32,
    /// Blows of the fighter's that landed on the creature.
    pub hits_dealt: u32,
    /// Every blow of its that landed: the kit index, the damage, the part
    /// whose box touched the fighter (the one deepest in), and how far off
    /// the creature's middle the fighter stood, metres, and what they were
    /// doing.
    pub blows: Vec<(usize, i32, &'static str, Fx, &'static str)>,
}

impl Fight {
    pub fn won(&self) -> bool {
        self.killed.is_some()
    }
}

/// **Play one hunt**: the fighter of `class` against creature `kind` of the
/// dozen, alone in the basin, for up to `limit` frames.
pub fn play(kind: usize, class: Class, seed: u32, limit: u32) -> Fight {
    play_as(kind, class, false, seed, limit)
}

/// [`play`], and `recruit`: the fighter is a **Recruit** (`sim::salvage`) --
/// bare hands, one slow swing, no armour -- so the report says how a creature
/// treats somebody who barely fights.
pub fn play_as(kind: usize, class: Class, recruit: bool, seed: u32, limit: u32) -> Fight {
    play_from(
        kind,
        class,
        How {
            recruit,
            ..How::default()
        },
        seed,
        limit,
        24,
    )
}

/// [`play_as`], the fighter starting `standoff` metres from its home, and
/// `by`: played by somebody that good (`None`: the plan itself, which misses
/// nothing).
pub fn play_from(
    kind: usize,
    class: Class,
    how: How,
    seed: u32,
    limit: u32,
    standoff: i32,
) -> Fight {
    let How { recruit, by, .. } = how;
    let mut w = World::bred_hunt([class; 2], kind, standoff);
    if how.crowd {
        w.bred.slain = 0;
    }
    if recruit {
        w.woken(0);
        // Armed, as the crossing's Recruit is by the time it fights: the spear
        // from the wreck (`HUNT_BARE=1` for bare hands, which the harness
        // fought with until 2027-01-02, and which lands 5 a blow, not 10).
        if std::env::var("HUNT_BARE").is_err() {
            let _ = w.players[0]
                .kit
                .take(sim::salvage::Piece::Weapon(sim::salvage::Weapon::Spear));
        }
    }
    for p in w.players.iter_mut().skip(1) {
        p.health = 0;
    }
    let (moves, count) = world::moves_of(kind);
    let mut plan = BredPlan::new(0, kind, seed);
    (plan.knows, plan.walks, plan.crowd, plan.window) =
        (how.knows, how.walks, how.crowd, how.window);
    plan.hold = how.hold;
    if let Some(skill) = by {
        plan = plan.played_by(skill, seed.wrapping_mul(1000).wrapping_add(standoff as u32));
    }
    let mut fight = Fight {
        kind,
        class: w.players[0].class.name(),
        creature_health: (world::health_of(kind), world::health_of(kind)),
        fighter_health: (w.players[0].health, w.players[0].health),
        by_move: vec![(0, 0); count],
        ..Fight::default()
    };
    // The strike in hand: which move, whether it was in the way, and the
    // fighter's health as it began.
    let mut open: Option<(usize, bool, i32, bool)> = None;
    let mut in_opening = false;
    let mut dead = 0u32;
    // The fight has begun at its first warning or opening; the walk in before
    // it is the approach, not a dead stretch.
    let mut begun = false;
    let mut was_open = false;
    while w.frame < limit && matches!(w.phase, Phase::Fighting) {
        plan.watch(&w);
        let swings_then = plan.swings;
        let input = plan.act(&w);
        if kind == sim::breed::homes::FIRST_HUNT
            && w.bred
                .slot_of(kind)
                .is_some_and(|sl| world::open(&w.bred.live[sl]))
        {
            fight.open_frames += 1;
            fight.open_swings += plan.swings - swings_then;
        }
        let before = w.clone();
        w.advance([input, Input::default()]);
        fight.frames = w.frame;
        if std::env::var("HUNT_TRACE").is_ok() && w.frame % 30 == 0 {
            for e in w.effects.iter().flatten().filter(|e| e.owner == 0) {
                eprintln!(
                    "   effect {:?} at ({:.1},{:.1},{:.1}) age {}",
                    e.kind,
                    e.pos.x.raw() as f32 / 65536.0,
                    e.pos.y.raw() as f32 / 65536.0,
                    e.pos.z.raw() as f32 / 65536.0,
                    e.age
                );
            }
            let l = w.bred.slot_of(kind).map(|s| w.bred.live[s]);
            eprintln!(
                "f{} {:?} me ({:.1},{:.1}) hp {} {} creature {:?}",
                w.frame,
                plan.intent(),
                w.players[0].pos.x.raw() as f32 / 65536.0,
                w.players[0].pos.z.raw() as f32 / 65536.0,
                w.players[0].health,
                doing(&w.players[0].action),
                l.map(|l| (
                    l.x as f32 / 65536.0,
                    l.z as f32 / 65536.0,
                    l.act,
                    l.index,
                    l.act_a,
                    l.health
                ))
            );
        }
        let (b, a) = (before.players[0], w.players[0]);
        let (r0, r1) = (b.impact_recovery(), a.impact_recovery());
        fight.downed +=
            (r0 == ImpactRecovery::None && matches!(r1, ImpactRecovery::Airborne { .. })) as u32;
        fight.down_frames += (r1 != ImpactRecovery::None) as u32;
        if how.crowd {
            let near = |l: &&Live| l.alive() && l.pos().sub(a.pos).flat_len() < Fx::from_int(30);
            fight.round_it = fight
                .round_it
                .max(w.bred.live.iter().filter(near).count() as u32);
            fight.others += (0..LIVE)
                .filter(|&k| {
                    let (was, now) = (before.bred.live[k], w.bred.live[k]);
                    was.alive()
                        && was.kind == now.kind
                        && now.health <= 0
                        && now.kind as usize != kind
                })
                .count() as u32;
        }
        if stood_up(&b, &a) {
            fight.died = Some(w.frame);
            fight.fighter_health.1 = 0;
            break;
        }
        if a.health < b.health && open.is_some() {
            if let Some(o) = open.as_mut() {
                o.3 = true;
                if let Some(s) = w.bred.slot_of(kind) {
                    let l = w.bred.live[s];
                    fight.blows.push((
                        l.index as usize,
                        b.health - a.health,
                        struck_with(&w, &l, &b),
                        l.pos().sub(b.pos).flat_len(),
                        doing(&b.action),
                    ));
                }
            }
        }
        // The creature.
        let was = before.bred.slot_of(kind).map(|s| before.bred.live[s]);
        let now = w.bred.slot_of(kind).map(|s| w.bred.live[s]);
        if fight.woke_at.is_none() && now.is_some() {
            fight.woke_at = Some(w.frame);
        }
        if let Some(l) = now
            && kind == sim::breed::homes::FIRST_HUNT
        {
            let open = world::open(&l);
            let hurt = was.is_some_and(|p| p.health > l.health);
            // Guarded means in the fighter's way: a step back out of reach
            // (six metres from its middle) is not a guard.
            let near = l.pos().sub(w.players[0].pos).flat_len() <= Fx::from_int(6);
            if !open && near {
                fight.guarded_frames += 1;
            }
            let warning = l.act == 3
                && world::moves_of(kind).0[l.index as usize]
                    .is_some_and(|m| i32::from(l.act_a) < m.startup);
            begun |= open || warning;
            dead = if open || warning || !begun {
                0
            } else {
                dead + 1
            };
            if dead == 240 && std::env::var("HUNT_GAPS").is_ok() {
                eprintln!(
                    "gap over 4 s ends after f{} act {} index {} me ({:.1},{:.1}) it ({:.1},{:.1})",
                    w.frame,
                    l.act,
                    l.index,
                    w.players[0].pos.x.raw() as f32 / 65536.0,
                    w.players[0].pos.z.raw() as f32 / 65536.0,
                    l.x as f32 / 65536.0,
                    l.z as f32 / 65536.0
                );
            }
            fight.longest_dead = fight.longest_dead.max(dead);
            if open && !was_open {
                fight.offered += 1;
            }
            if was.is_some_and(|p| world::open(&p)) {
                fight.open_damage += was.map_or(0, |p| i32::from(p.health - l.health)).max(0);
            }
            was_open = open;
            if open && hurt && !in_opening {
                fight.openings += 1;
            }
            in_opening = open && (in_opening || hurt);
        }
        if let Some(l) = now {
            fight.creature_health.1 = l.health as i32;
            let began =
                l.act == 3 && l.act_a <= 1 && was.is_none_or(|p| p.act != 3 || p.act_a > l.act_a);
            if began {
                if let Some((i, in_way, hp, hit)) = open.take() {
                    close(&mut fight, i, in_way, hp, hit, &moves);
                }
                let i = l.index as usize;
                let spec = moves[i].expect("a move of its kit");
                let edge = {
                    let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
                    let n = world::balls(&l, w.frame as i32, w.map_origin(), &mut balls);
                    balls[..n]
                        .iter()
                        .map(|(c, r)| {
                            V3::new(c.x.sub(a.pos.x), Fx::ZERO, c.z.sub(a.pos.z))
                                .flat_len()
                                .sub(*r)
                        })
                        .min()
                        .unwrap_or(Fx::from_int(1000))
                };
                let in_way = spec.damage > 0 && edge.raw() <= spec.reach.add(MARGIN).raw();
                open = Some((i, in_way, a.health, false));
                fight.starts += 1;
                fight.first.get_or_insert(i);
                fight.by_move[i].0 += 1;
                if spec.startup > REACTION as i32 {
                    fight.reactable += 1;
                }
            }
            if !l.alive() && fight.killed.is_none() {
                fight.killed = Some(w.frame);
            }
        }
        if let (Some(p), Some(n)) = (was, now)
            && n.health < p.health
        {
            fight.hits_dealt += 1;
        }
        if fight.killed.is_none() && w.bred.is_slain(kind) {
            // A kill credited with no carcass: the animal went over an edge
            // (`Pool::beaten`) and its record was freed, so `alive()` never
            // saw it die.
            fight.killed = Some(w.frame);
        }
        if a.health <= 0 && fight.died.is_none() {
            fight.died = Some(w.frame);
        }
        fight.fighter_health.1 = a.health;
        if fight.killed.is_some() || fight.died.is_some() {
            break;
        }
    }
    if let Some((i, in_way, hp, hit)) = open.take() {
        close(&mut fight, i, in_way, hp, hit, &moves);
    }
    fight.dodges = plan.dodges;
    fight.swings = plan.swings;
    fight
}

/// The part whose blow reached the fighter: the box the deepest of the
/// spheres that reach them was strung down.
fn struck_with(w: &World, l: &Live, me: &sim::state::Player) -> &'static str {
    let (now, map) = (w.frame as i32, w.map_origin());
    let hit = {
        let t = w.terrain();
        world::blow_out(l, now, map, &t)
    };
    let mut boxes = [world::PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    }; sim::beast::MAX_PARTS];
    let n = world::boxes(l, now, map, &mut boxes);
    let wide = sim::tuning::body_radius();
    let Some(s) = hit
        .iter()
        .filter(|s| world::reaches(s, me.pos, me.hurt_height(), wide))
        .min_by_key(|s| s.at.sub(me.pos).flat_len().sub(s.radius).raw())
    else {
        return "(not its body)";
    };
    boxes[..n]
        .iter()
        .filter(|b| (b.half.y.max(b.half.z).sub(s.radius)).abs() < Fx::ratio(1, 50))
        .min_by_key(|b| {
            // How far the sphere's middle is off the box's own axis.
            let d = s.at.sub(b.centre);
            let along = d.dot(b.axes[0]).clamp(b.half.x.neg(), b.half.x);
            d.sub(b.axes[0].scale(along)).len().raw()
        })
        .map_or("(an area)", |b| b.name)
}

fn close(
    f: &mut Fight,
    i: usize,
    in_way: bool,
    _hp: i32,
    hit: bool,
    moves: &[Option<world::MoveSpecOf>; sim::breed::build::MAX_MOVES],
) {
    let spec = moves[i].expect("a move of its kit");
    if in_way {
        f.aimed_at_me += 1;
    }
    if hit {
        f.landed += 1;
        f.by_move[i].1 += 1;
    } else if in_way && spec.startup > REACTION as i32 {
        f.answered += 1;
    }
}

/// Wrapped, for a caller that wants a bearing.
pub fn bearing(from: V3, to: V3, facing: Fx) -> Fx {
    wrap_turns(atan2_turns(to.z.sub(from.z), to.x.sub(from.x)).sub(facing))
}

/// Whether a move can be answered on sight.
pub fn reactable(startup: i32) -> bool {
    startup > REACTION as i32
}

/// The fighter's action, for a trace.
pub fn doing(a: &Action) -> &'static str {
    match a {
        Action::Free => "free",
        Action::Dodge { .. } => "dodge",
        Action::HitStun { .. } => "stunned",
        Action::Startup { .. } => "winding",
        Action::Active { .. } => "swinging",
        Action::Recovery { .. } => "recovering",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::duel::Level;

    /// A death stands the hunter up in the same frame. The report must
    /// stop there and record the loss. Fight the first quarry at its valley
    /// mark, where the Champion can lose even at full starting health.
    #[test]
    fn a_beginner_can_lose() {
        let how = How {
            by: Some(Level::Beginner.skill()),
            ..How::default()
        };
        let lost = (0..12).any(|seed| {
            let f = play_from(
                sim::breed::homes::FIRST_HUNT,
                Class::Champion,
                how,
                seed,
                60 * 90,
                12,
            );
            f.died == Some(f.frames)
                && f.killed.is_none()
                && f.fighter_health.1 == 0
                && f.landed > 0
        });
        assert!(lost, "no beginner loss recorded against the first quarry");
    }
}
