//! **The hunter against the quarry's tail** (`sim::breed::quarry`).
//!
//! The tail is a record of the pool like any bred creature, but it has no
//! kit: what it does is one of a handful of curves. So it gets a plan of its
//! own, built as [`crate::bred::BredPlan`] is: it sees the record as it was a
//! reaction ago, which is what a screen shows (the pose, where it is aimed,
//! how far through the move it is, which plates are gone), and nothing of the
//! tail's luck.
//!
//! **The plan** is a decent player's: stand off and wait while it is up; step
//! off the line as it rears, jump the shake of the ground where it lands, and
//! dodge the body itself; jump a sweep where the part coming at it is low and
//! dodge through it where it is not; walk to where it lies and hit the nearest
//! plate; swing at anything else in reach when nothing is coming.

use sim::breed::quarry::{self, Doing, PLATES, Plate, ROLLS, STRIKES, SWINGS, Tail};
use sim::breed::strike::SHOCK_HEIGHT;
use sim::breed::world::{Live, MAX_BALLS};
use sim::fixed::Fx;
use sim::math::{atan2_turns, wide_flat_dist, wide_len};
use sim::state::{ImpactRecovery, Phase};
use sim::{Class, Input, V3, World, tuning as t};

use crate::bred::Lapse;
use crate::duel::Skill;
use crate::{Hands, REACTION, steer, turns_to_aim};

/// The dodge goes this many frames before the hit.
const DODGE_LEAD: i32 = 3;
/// Frames of a held jump it knows the height of, and how far over what comes
/// it wants its feet, metres.
const RISE: usize = 40;
const OVER: Fx = Fx::ratio(2, 10);
/// Frames of peace the Dual mage wants before she begins a long hold.
const HOLDS_FOR: i32 = 50;
/// Frames between swings, so it does not mash.
const SWING_GAP: u16 = 24;
/// Room left beyond what would touch, stepping out of the way, metres.
const CLEAR: Fx = Fx::ratio(8, 10);
/// Where it waits for the tail to come down, metres from the root: further
/// than the sweep-only ring by the root, nearer than the furthest slam.
const WAITS: i32 = 18;
/// How high a fighter stands, for asking whether a sweep passes over.
const TALL: Fx = Fx::ratio(18, 10);
const BEHIND: usize = 45;

/// The tail's record, if this world has one.
pub fn of(w: &World) -> Option<Live> {
    if !w.bred.on {
        return None;
    }
    w.bred.live.iter().copied().find(quarry::is)
}

/// What of it would reach a fighter standing at `at`.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    /// Frames from the record looked at to the first frame it does.
    pub in_frames: i32,
    /// The body itself, and not only the ground it shakes.
    pub body: bool,
    /// The height the feet must be over, above where they are, for none of
    /// it to touch.
    pub top: Fx,
    /// How many frames it goes on touching.
    pub lasts: i32,
}

/// **Would what it is doing reach somebody standing at `at`**, and when? Read
/// off the pose: the same curve played forward, on the aim it shows.
///
/// `stands` is the height of the ground he is on: on a ridge the tail comes
/// down over that, whatever it is over while it is still up.
/// Where the two would have it differently, he takes it as coming.
pub fn touch(l: &Live, at: V3, stands: Fx) -> Option<Touch> {
    let as_it_is = meets(l, at);
    let lift = stands.sub(l.pos().y);
    if lift < Fx::ratio(1, 4) {
        return as_it_is;
    }
    match (as_it_is, meets(&quarry::laid_over(l, lift), at)) {
        (Some(a), Some(b)) => {
            let ends = (a.in_frames + a.lasts).max(b.in_frames + b.lasts);
            let in_frames = a.in_frames.min(b.in_frames);
            Some(Touch {
                in_frames,
                body: a.body || b.body,
                top: a.top.max(b.top),
                lasts: ends - in_frames,
            })
        }
        (a, b) => a.or(b),
    }
}

/// [`touch`], with it over the ground it is over now.
fn meets(l: &Live, at: V3) -> Option<Touch> {
    let tail = Tail::of(l);
    // The body comes down and lands, and then the ground shakes.
    let land = quarry::lands_at();
    let (from, to) = match tail.doing() {
        Doing::Slam => (land - 3, land + 4),
        Doing::Sweep => (t::quarry_cocks() + 3, t::quarry_cocks() + SWINGS - 3),
        Doing::Burst => (t::quarry_warns(), t::quarry_warns() + 8),
        Doing::RollBack | Doing::RollOn => (
            t::quarry_roll_warns() + 3,
            t::quarry_roll_warns() + ROLLS - 2,
        ),
        _ => return None,
    };
    let wide = t::body_radius();
    let now = tail.frame();
    let mut found: Option<Touch> = None;
    for f in from.max(now)..to {
        if tail.doing() == Doing::Burst {
            let r = t::quarry_thick().mul(Fx::ratio(3, 2)).add(wide);
            return (wide_flat_dist(l.pos(), at) < r).then_some(Touch {
                in_frames: f - now,
                body: true,
                top: Fx::from_int(4),
                lasts: to - f,
            });
        }
        let mut then = *l;
        then.act_a = f as i16;
        let pieces = quarry::pieces(&then);
        let (mut body, mut top) = (false, Fx::ZERO);
        let falling = tail.doing() != Doing::Slam || f <= land;
        for p in pieces[PLATES / 3..].iter().filter(|_| falling) {
            let r = p.girth.max(p.long);
            // The nearest of the fighter's column to the sphere.
            let y = p.at.y.clamp(at.y, at.y.add(TALL));
            if wide_len(p.at.sub(V3::new(at.x, y, at.z))) < r.add(wide) {
                body = true;
                top = top.max(p.at.y.add(r).add(wide).sub(at.y));
            }
        }
        let tip = pieces[PLATES - 1].at;
        let shaken = tail.doing() == Doing::Slam
            && f > land
            && wide_flat_dist(tip, at) < t::quarry_shock().add(wide)
            // On broken ground it shakes whatever height he stands at.
            && (at.y.sub(l.pos().y) < SHOCK_HEIGHT || quarry::on_the_line(l).is_some());
        if body || shaken {
            let top = if body { top } else { SHOCK_HEIGHT };
            let t = found.get_or_insert(Touch {
                in_frames: f - now,
                body,
                top,
                lasts: 0,
            });
            (t.body, t.top) = (t.body || body, t.top.max(top));
            t.lasts = f - now - t.in_frames + 1;
        }
    }
    found
}

/// Where a held jump has a class's feet, each frame from the press.
fn rise(class: Class) -> [Fx; RISE] {
    let mut w = World::with_classes([class; 2]);
    for _ in 0..40 {
        w.advance([Input::default(); 2]);
    }
    let floor = w.players[0].pos.y;
    let held = Input::default().with(Input::SPACE);
    std::array::from_fn(|_| {
        w.advance([held, Input::default()]);
        w.players[0].pos.y.sub(floor)
    })
}

/// Frames of walking into something before he jumps it.
const STUCK: u16 = 6;

/// One fighter's plan against the tail.
pub struct QuarryPlan {
    who: usize,
    memory: [(Live, u32); BEHIND + 1],
    at: usize,
    filled: usize,
    cooldown: u16,
    dodge_left: u16,
    /// Frames the jump key stays held.
    jumping: u16,
    /// The Dual mage's long hold in hand: the click, frames left, and where
    /// she looks.
    holding: (u16, u16, Input),
    hands: Hands,
    lapse: Option<Lapse>,
    /// It takes no notice of what is coming: never dodges, jumps or steps
    /// aside.
    pub heedless: bool,
    /// The height of the ground he last stood on.
    stands: Fx,
    /// Where he was, and how many frames he has walked and got nowhere.
    was: V3,
    stuck: u16,
    /// Frames he has walked freely since; how often he has tried to get by;
    /// and frames left of a jump over, or of a walk round.
    free: u16,
    tries: u8,
    hop: u16,
    round: u16,
    /// He has seen a blow begin, or it rearing for one.
    minds: bool,
    /// How high its held jump has taken its feet, a frame at a time.
    rise: [Fx; RISE],
    pub dodges: u32,
    pub jumps: u32,
    pub swings: u32,
}

impl QuarryPlan {
    pub fn new(who: usize, class: Class, seed: u32) -> QuarryPlan {
        QuarryPlan {
            who,
            memory: [(Live::EMPTY, 0); BEHIND + 1],
            at: 0,
            filled: 0,
            cooldown: 0,
            dodge_left: 0,
            jumping: 0,
            holding: (0, 0, Input::default()),
            hands: Hands::new(who, seed),
            lapse: None,
            heedless: false,
            stands: Fx::ZERO,
            was: V3::ZERO,
            stuck: 0,
            free: 0,
            tries: 0,
            hop: 0,
            round: 0,
            minds: false,
            rise: rise(class),
            dodges: 0,
            jumps: 0,
            swings: 0,
        }
    }

    /// Played by somebody this good, and no better.
    pub fn played_by(mut self, skill: Skill, seed: u32) -> QuarryPlan {
        self.lapse = Some(Lapse::new(skill, seed));
        self
    }

    fn behind(&self) -> usize {
        self.lapse.as_ref().map_or(REACTION, |l| l.behind)
    }

    pub fn watch(&mut self, w: &World) {
        self.memory[self.at] = (of(w).unwrap_or(Live::EMPTY), w.frame);
        self.at = (self.at + 1) % self.memory.len();
        self.filled = (self.filled + 1).min(self.memory.len());
    }

    fn recall(&self) -> (Live, u32) {
        let back = self.behind().min(self.filled.saturating_sub(1));
        self.memory[(self.at + self.memory.len() - 1 - back) % self.memory.len()]
    }

    /// One frame of input.
    pub fn act(&mut self, w: &World) -> Input {
        let input = self.decide(w);
        let me = w.players[self.who];
        let input = self.over_a_step(&me, input);
        let (click, left, look) = self.holding;
        if left > 0 {
            // Held as she chose it: the hands would swap it for an auto.
            self.holding.1 = left - 1;
            return Input {
                bits: click,
                ..look
            };
        }
        self.hands.finish(w, &me, input)
    }

    /// **Walked into the side of a slab, he jumps it**, holding the jump, as
    /// anybody would; and if that has not got him up it, he goes round, one way
    /// and the next time the other. Broken ground is full of steps too high to
    /// walk up.
    fn over_a_step(&mut self, me: &sim::state::Player, input: Input) -> Input {
        let keys = Input::W | Input::A | Input::S | Input::D;
        let walks = input.bits & keys != 0;
        if self.minds {
            // Not with a blow on its way: getting clear of that comes first.
            (self.stuck, self.hop, self.round) = (0, 0, 0);
            self.was = me.pos;
            return input;
        }
        if self.round > 0 {
            self.round -= 1;
            if walks && self.jumping == 0 {
                let side = if self.tries % 4 < 2 {
                    Input::A
                } else {
                    Input::D
                };
                return Input {
                    bits: input.bits & !keys | side,
                    ..input
                };
            }
        }
        if self.hop > 0 {
            self.hop -= 1;
            return Input {
                bits: input.bits | Input::SPACE,
                ..input
            };
        }
        let moved = wide_flat_dist(me.pos, self.was) > Fx::ratio(3, 100);
        self.was = me.pos;
        if !walks || !me.grounded || !me.action.actionable() {
            return input;
        }
        if moved {
            self.stuck = 0;
            self.free = self.free.saturating_add(1);
            if self.free > 30 {
                self.tries = 0;
            }
            return input;
        }
        self.free = 0;
        self.stuck += 1;
        if self.stuck >= STUCK {
            self.stuck = 0;
            self.tries = self.tries.wrapping_add(1);
            if self.tries % 2 == 1 {
                self.hop = 20;
            } else {
                self.round = 25;
            }
        }
        input
    }

    fn decide(&mut self, w: &World) -> Input {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.dodge_left = self.dodge_left.saturating_sub(1);
        self.jumping = self.jumping.saturating_sub(1);
        let me = w.players[self.who];
        if me.grounded {
            self.stands = me.pos.y;
        }
        let (l, frame) = self.recall();
        if me.health <= 0 || !matches!(w.phase, Phase::Fighting) || !quarry::is(&l) || l.health <= 0
        {
            return Input::default();
        }
        let toward = |p: V3| -> (V3, Fx, u16) {
            let d = V3::new(p.x.sub(me.pos.x), Fx::ZERO, p.z.sub(me.pos.z));
            let aim = atan2_turns(d.z, d.x);
            (d.normalized(), aim, turns_to_aim(aim.sub(me.carry_yaw)))
        };
        let tail = Tail::of(&l);
        let root = l.pos();
        let behind = self.behind() as i32;

        // What is coming, and when, in the present.
        let mut coming = if self.heedless {
            None
        } else {
            touch(&l, me.pos, self.stands)
        };
        let mut contact = coming.map_or(i32::MAX, |c| c.in_frames - behind);
        if let Some(lapse) = self.lapse.as_mut()
            && (matches!(tail.doing(), Doing::Slam | Doing::Sweep | Doing::Burst)
                || tail.doing().rolls().is_some())
        {
            lapse.meets(
                tail.doing() as usize,
                frame.wrapping_sub(tail.frame() as u32),
            );
            contact = contact.saturating_add(lapse.late);
            if !lapse.saw {
                (coming, contact) = (None, i32::MAX);
            }
        }

        self.minds = !self.heedless
            && self.lapse.as_ref().is_none_or(|x| x.saw)
            && match tail.doing() {
                Doing::Slam => tail.frame() + behind < quarry::lands_at() + 4,
                Doing::Sweep | Doing::Burst => true,
                d => d.rolls().is_some(),
            };

        // The way off its line: square to where it is aimed, on her side.
        let ahead = V3::from_turns(Fx::from_raw(l.act_b as i32));
        let out = V3::new(me.pos.x.sub(root.x), Fx::ZERO, me.pos.z.sub(root.z));
        let square = V3::new(ahead.z.neg(), Fx::ZERO, ahead.x);
        let off_line = if square.dot(out).raw() >= 0 {
            square
        } else {
            square.scale(Fx::ONE.neg())
        };
        // Looking at the root, unless something better asks for the look.
        let (root_dir, root_aim, root_wire) = toward(root);

        // **On a line, he lets it come.** It passes under him and breaks out
        // behind: he stands where he is, on what it breaks, until it is up.
        if tail.doing() == Doing::Under && quarry::on_the_line(&l).is_some() {
            return Input::aimed(0, root_wire);
        }

        if let Some(c) = coming
            && contact > -8
        {
            // A sweep comes from the side it was drawn back to, so through it
            // is that way round.
            let away = match tail.doing() {
                Doing::Sweep => V3::new(out.z.neg(), Fx::ZERO, out.x).normalized(),
                Doing::Burst => out.normalized(),
                // Off the side it is not rolling to.
                d => d.rolls().map_or(off_line, |side| {
                    V3::new(ahead.z, Fx::ZERO, ahead.x.neg()).scale(side)
                }),
            };
            // A roll coming across cannot be walked from, only the side it
            // leaves.
            let rolled_at = tail
                .doing()
                .rolls()
                .is_some_and(|side| square.scale(side).dot(out).raw() > 0);
            // How long before it arrives the feet must leave the floor to be
            // over it, if they can be.
            let lead = self.rise.iter().position(|h| *h > c.top.add(OVER));
            let jumps = lead.filter(|_| {
                !c.body || tail.doing() == Doing::Sweep || tail.doing().rolls().is_some()
            });
            if let Some(lead) = jumps {
                if contact <= lead as i32 + 2 && me.grounded && me.action.actionable() {
                    self.jumping = (lead as i32 + c.lasts + 4) as u16;
                    self.jumps += 1;
                }
            } else if contact <= DODGE_LEAD && self.dodge_left == 0 && me.action.actionable() {
                self.dodge_left = t::dodge_frames();
                self.dodges += 1;
                return Input::aimed(steer(root_aim, away) | Input::SHIFT, root_wire);
            }
            let held = if self.jumping > 0 { Input::SPACE } else { 0 };
            // Walking out of it while there is time: off a slam's line, away
            // from a burst. A sweep covers too much to be walked from.
            if tail.doing() != Doing::Sweep && !rolled_at && contact > DODGE_LEAD {
                return Input::aimed(steer(root_aim, away) | held, root_wire);
            }
            if held != 0 {
                return Input::aimed(held, root_wire);
            }
        }
        let held = if self.jumping > 0 { Input::SPACE } else { 0 };
        // **The Dual mage stands to her strikes.** Her autos hop her the way
        // she is walking, and a player at a thing lying in front of her lets
        // go of the keys: walking on, she flies over it.
        let striking = me.class == Class::DualMage
            && me
                .action
                .attack_kind()
                .is_some_and(sim::moves::dual::is_an_auto);
        let stood = |walk: u16| if striking { 0 } else { walk };

        // The rearing tail is aimed at her or by her: step off the line before
        // it is coming down, not only once it would touch.
        if !self.heedless
            && tail.doing() == Doing::Slam
            && tail.frame() + behind < t::quarry_rear() + STRIKES
            && self.lapse.as_ref().is_none_or(|x| x.saw)
        {
            let off = out.dot(off_line);
            if off < quarry::girth(crate::HALF).add(t::body_radius()).add(CLEAR) {
                return Input::aimed(steer(root_aim, off_line) | held, root_wire);
            }
        }

        // What there is of it to hit: the plate it is working on if it lies
        // there, and otherwise whatever is nearest her chest.
        let chest = V3::new(me.pos.x, me.pos.y.add(Fx::ratio(12, 10)), me.pos.z);
        let pieces = quarry::pieces(&l);
        let plate = quarry::workable(&l, me.pos);
        let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
        let n = quarry::balls(&l, &mut balls);
        let gap = |b: &(V3, Fx)| wide_len(b.0.sub(chest)).sub(b.1);
        let of_plate = plate.and_then(|i| {
            balls[..n]
                .iter()
                .filter(|b| quarry::piece_at(&l, b.0) == i)
                .min_by_key(|b| gap(b).raw())
                .copied()
        });
        let nearest = balls[..n].iter().min_by_key(|b| gap(b).raw()).copied();
        let reach = self.hands.reach(&me);
        // Her scythe's sweep is shorter than half her cast, and nothing here
        // comes to her: she closes to the sweep before she swings.
        let keep = if me.class == Class::BloodMage {
            sim::state::scythe_reach(&me)
        } else {
            reach
        };
        let aimed = match (of_plate, nearest) {
            (Some(p), _) if gap(&p) <= reach => Some(p),
            (_, near) => near.filter(|b| gap(b) <= reach),
        };
        // Nothing is begun that would still be going when a blow lands.
        let poke = sim::moves::get(me.class, sim::state::SLOT_POKE);
        let open = contact > (poke.startup + poke.active) as i32 + 8;
        // **Her long holds**, on a tail that lies there long enough for one:
        // the lance from the light bar or the storm from the dark, whichever
        // she has more of, which also keeps them level.
        if me.class == Class::DualMage
            && let Some((at, _)) = aimed
            && tail.down()
            && contact > HOLDS_FOR
            && self.cooldown == 0
            && me.action.actionable()
            && me.grounded
            && let Some((dark, light)) = sim::dual::bars(&me)
        {
            let lance = (Input::RIGHT, sim::moves::dual::LANCE);
            let storm = (Input::LEFT, sim::moves::dual::STORM);
            let order = if light >= dark {
                [lance, storm]
            } else {
                [storm, lance]
            };
            if let Some((click, kind)) = order.into_iter().find(|h| sim::dual::affords(&me, h.1)) {
                let (_, _, wire) = toward(at);
                let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, at);
                let input = Input::looking_at(click, wire, pitch);
                self.holding = (click, sim::moves::get(me.class, kind).channel + 2, input);
                self.cooldown = SWING_GAP * 2;
                self.swings += 1;
                return input;
            }
        }
        if let Some((at, _)) = aimed
            && open
            && self.cooldown == 0
            && me.action.actionable()
        {
            let (mut think, mut off, mut go) = (0, 0, true);
            if let Some(x) = self.lapse.as_mut() {
                (think, off) = (x.between(x.skill.think_min, x.skill.think_max), x.off());
                go = x.roll(100) < x.skill.punish;
            }
            if go {
                self.cooldown = SWING_GAP + think;
                self.swings += 1;
                let (_, _, wire) = toward(at);
                let wire = wire.wrapping_add(off);
                let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, at);
                let input = Input::looking_at(Input::LEFT | held, wire, pitch);
                let left = if tail.down() {
                    (t::quarry_rear() + STRIKES + t::quarry_down() - tail.frame() - behind).max(0)
                } else {
                    60
                };
                return self.hands.hit(w, &me, at, input, Some(left));
            }
            self.cooldown = think;
        }

        // Chase the exposed tip seen a reaction ago. A ranged hunter
        // already in reach could attack it above, a melee hunter has to
        // close first. If nothing has broken the surface, there is no bait.
        if tail.doing() == Doing::Lure
            && let Some((at, _)) = nearest
        {
            let (dir, aim, wire) = toward(at);
            return Input::aimed(stood(steer(aim, dir)) | held, wire);
        }
        // Otherwise: to the plate that lies there, or to where it waits.
        if let Some(i) = plate
            && tail.plate(i) != Plate::Off
        {
            let at = of_plate.map_or(pieces[i].at, |b| b.0);
            let (dir, aim, wire) = toward(at);
            let close = of_plate.is_some_and(|b| gap(&b) <= keep.mul(Fx::ratio(7, 10)));
            let walk = if close { 0 } else { stood(steer(aim, dir)) };
            return Input::aimed(walk | held, wire);
        }
        let far = wide_flat_dist(root, me.pos);
        let walk = if far > Fx::from_int(WAITS + 4) {
            steer(root_aim, root_dir)
        } else if far < Fx::from_int(WAITS - 4) {
            steer(root_aim, root_dir.scale(Fx::ONE.neg()))
        } else {
            0
        };
        Input::aimed(stood(walk) | held, root_wire)
    }
}

/// How one hunt went.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fight {
    pub won: bool,
    pub lost: bool,
    pub frames: u32,
    pub taken: i32,
    /// Health the tail lost.
    pub dealt: i32,
    pub broken: u32,
    pub cracked: u32,
    /// Damage taken from a burst, a slam's body, the ground it shakes, a sweep,
    /// and what the breaking ground throws.
    pub from: [i32; 5],
    pub dodges: u32,
    pub jumps: u32,
    pub swings: u32,
    /// Frames on which the tail lost health.
    pub landed: u32,
    /// Times the hunter was floored (`ImpactRecovery::None` to `Airborne`).
    pub downed: u32,
    /// Frames the hunter spent in any knockdown state.
    pub down_frames: u32,
}

/// Is a loss of this much a clod's or a falling trunk's (`sim::heave`)? No blow
/// of the tail's deals the same.
fn thrown(hurt: i32) -> bool {
    let (clod, tree) = (t::heave_clod_damage(), t::heave_tree_damage());
    hurt > 0 && [clod, tree, clod + tree].contains(&hurt)
}

/// Who fights.
#[derive(Clone, Copy, Debug, Default)]
pub struct How {
    /// Played as well as this person would; `None`: as well as the plan can.
    pub by: Option<Skill>,
    pub heedless: bool,
    /// Take the bait in the upper bowl, in reach of the free animal.
    pub ambush: bool,
    /// On the trial line, the ground breaking over it
    /// (`World::quarry_on_the_line`), and not on flat ground.
    pub line: bool,
    /// Started the other way about: on the flat in two files with it coming up
    /// close by them, as they stand on the line; on the line in one row, as on
    /// the flat. To tell the ground from where they begin.
    pub swapped: bool,
}

/// Each of the first `n` put where `at` says, on the ground.
fn place(w: &mut World, n: usize, at: impl Fn(usize) -> V3) {
    let ground = w.terrain();
    for (i, p) in w.players.iter_mut().enumerate().take(n) {
        let to = at(i);
        let y = ground.floor_below(V3::new(to.x, Fx::from_int(1000), to.z));
        p.pos = V3::new(to.x, y, to.z);
        if let sim::class::Mechanic::Shadow(_) = p.mechanic {
            let beside = sim::class::Shadow::attending(p.pos, p.facing);
            p.mechanic = sim::class::Mechanic::Shadow(beside);
        }
    }
}

/// The ground they meet it on.
fn meeting<const N: usize>(classes: [Class; N], how: How, standoff: i32, seed: u32) -> World {
    if how.ambush {
        return World::quarry_ambush(classes, standoff, seed);
    }
    if !how.line {
        let mut w = World::quarry_hunt(classes, standoff, seed);
        if how.swapped {
            let root = w.bred.live[0].pos();
            let ahead = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE.neg());
            place(&mut w, N, |i| {
                let far = Fx::from_int(13 + 4 * (i as i32 / 2));
                let side = Fx::from_int(if i % 2 == 0 { -6 } else { 6 });
                root.add(ahead.scale(far))
                    .add(V3::new(side, Fx::ZERO, Fx::ZERO))
            });
        }
        return w;
    }
    let mut w = World::quarry_on_the_line(classes);
    if how.swapped {
        let origin = w.map_origin();
        let (at, way) = sim::heave::along(sim::heave::RANGE_LINE, Fx::from_int(86));
        let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
        place(&mut w, N, |i| {
            at.add(across.scale(Fx::from_int(3 * i as i32))).sub(origin)
        });
    }
    // Its luck is the fight's own, as it is on the flat.
    let luck = &mut w.bred.live[0].brain.rng[0];
    *luck = (*luck ^ seed.wrapping_mul(2_654_435_769)) | 1;
    w
}

/// **Play one hunt**, for up to `limit` frames.
pub fn play(class: Class, how: How, seed: u32, standoff: i32, limit: u32) -> Fight {
    let mut w = meeting([class], how, standoff, seed);
    w.players[1].health = 0;
    let mut plan = QuarryPlan::new(0, class, seed);
    plan.heedless = how.heedless;
    if let Some(skill) = how.by {
        plan = plan.played_by(skill, seed.wrapping_mul(1000).wrapping_add(standoff as u32));
    }
    let mut fight = Fight::default();
    let full = of(&w).map_or(0, |l| l.health as i32);
    while w.frame < limit && matches!(w.phase, Phase::Fighting) {
        plan.watch(&w);
        let input = plan.act(&w);
        let was = w.players[0];
        let before = was.health;
        w.advance([input, Input::default()]);
        fight.frames = w.frame;
        let (r0, r1) = (was.impact_recovery(), w.players[0].impact_recovery());
        fight.downed +=
            (r0 == ImpactRecovery::None && matches!(r1, ImpactRecovery::Airborne { .. })) as u32;
        fight.down_frames += (r1 != ImpactRecovery::None) as u32;
        let Some(l) = of(&w) else { break };
        let now = w.players[0].health;
        let left = l.health.max(0) as i32;
        fight.landed += (left < full - fight.dealt) as u32;
        if now < before {
            let hurt = before - now.max(0);
            fight.taken += hurt;
            let tail = Tail::of(&l);
            let from = match tail.doing() {
                Doing::Burst => 0,
                Doing::Sweep => 3,
                // The body as it comes down, the shake after.
                Doing::Slam if tail.frame() <= quarry::lands_at() => 1,
                _ => 2,
            };
            fight.from[if thrown(hurt) { 4 } else { from }] += hurt;
        }
        fight.dealt = full - l.health.max(0) as i32;
        let tail = Tail::of(&l);
        fight.broken = (0..PLATES).filter(|&n| tail.plate(n) == Plate::Off).count() as u32;
        fight.cracked = (0..PLATES)
            .filter(|&n| tail.plate(n) == Plate::Cracked)
            .count() as u32;
        if l.health <= 0 {
            fight.won = true;
            break;
        }
        if now <= 0 {
            fight.lost = true;
            break;
        }
    }
    (fight.dodges, fight.jumps, fight.swings) = (plan.dodges, plan.jumps, plan.swings);
    fight
}

/// **The crew**: one of each class that moves, as whalers work one animal.
pub const CREW: [Class; 5] = sim::class::MOVERS;

/// How one hunt by a crew went.
#[derive(Clone, Copy, Debug, Default)]
pub struct CrewFight {
    pub won: bool,
    /// All of them down.
    pub lost: bool,
    pub frames: u32,
    /// Health the tail lost.
    pub dealt: i32,
    pub broken: u32,
    /// The frame each fell on, if they did.
    pub fell: [Option<u32>; 5],
    /// Blows begun at each, and the most running at one of them while another
    /// still stood.
    pub at: [u32; 5],
    pub running: u32,
    /// Damage the whole crew took, by move: a burst, a slam's body, the
    /// ground it shakes, a sweep, and a roll.
    pub from: [i32; 6],
}

/// **Play one hunt with a crew of `crew`**, each by its own plan. Five is one
/// of each; fewer take their classes in turn from `first`, so that a run of
/// fights goes round them all.
pub fn play_crew(
    crew: usize,
    first: usize,
    how: How,
    seed: u32,
    standoff: i32,
    limit: u32,
) -> CrewFight {
    match crew {
        1 => crew_of::<1>(first, how, seed, standoff, limit),
        2 => crew_of::<2>(first, how, seed, standoff, limit),
        3 => crew_of::<3>(first, how, seed, standoff, limit),
        4 => crew_of::<4>(first, how, seed, standoff, limit),
        _ => crew_of::<5>(0, how, seed, standoff, limit),
    }
}

/// The class in seat `i` of a crew that starts at `first`.
pub fn seat_of(first: usize, i: usize) -> Class {
    CREW[(first + i) % CREW.len()]
}

fn crew_of<const N: usize>(
    first: usize,
    how: How,
    seed: u32,
    standoff: i32,
    limit: u32,
) -> CrewFight {
    let classes: [Class; N] = std::array::from_fn(|i| seat_of(first, i));
    let mut w = meeting(classes, how, standoff, seed);
    // A world of one has a second seat that is not in it.
    for p in w.players.iter_mut().skip(N) {
        p.health = 0;
    }
    let mut plans: [QuarryPlan; N] = std::array::from_fn(|i| {
        let own = seed.wrapping_mul(1000).wrapping_add(standoff as u32) + 7919 * i as u32;
        let mut plan = QuarryPlan::new(i, classes[i], own);
        plan.heedless = how.heedless;
        match how.by {
            Some(skill) => plan.played_by(skill, own),
            None => plan,
        }
    });
    let mut fight = CrewFight::default();
    let full = of(&w).map_or(0, |l| l.health as i32);
    let (mut last, mut running) = (usize::MAX, 0);
    while w.frame < limit && matches!(w.phase, Phase::Fighting) {
        let inputs: [Input; N] = std::array::from_fn(|i| {
            plans[i].watch(&w);
            plans[i].act(&w)
        });
        let before: [i32; N] = std::array::from_fn(|i| w.players[i].health.max(0));
        w.advance(inputs);
        fight.frames = w.frame;
        let Some(l) = of(&w) else { break };
        let tail = Tail::of(&l);
        let from = match tail.doing() {
            Doing::Burst => 0,
            Doing::Slam if tail.frame() <= quarry::lands_at() => 1,
            Doing::Slam => 2,
            Doing::Sweep => 3,
            d if d.rolls().is_some() => 4,
            _ => 5,
        };
        for (i, was) in before.iter().enumerate() {
            let hurt = (was - w.players[i].health.max(0)).max(0);
            fight.from[if thrown(hurt) { 5 } else { from }] += hurt;
        }
        for i in 0..N {
            if fight.fell[i].is_none() && w.players[i].health <= 0 {
                fight.fell[i] = Some(w.frame);
            }
        }
        if matches!(tail.doing(), Doing::Slam | Doing::Sweep) && tail.frame() == 1 {
            let him = tail.after().min(N - 1);
            fight.at[him] += 1;
            running = if him == last { running + 1 } else { 1 };
            last = him;
            if fight.fell[..N].iter().filter(|f| f.is_none()).count() > 1 {
                fight.running = fight.running.max(running);
            }
        }
        fight.dealt = full - l.health.max(0) as i32;
        fight.broken = (0..PLATES).filter(|&n| tail.plate(n) == Plate::Off).count() as u32;
        if l.health <= 0 {
            fight.won = true;
            break;
        }
        if w.players[..N].iter().all(|p| p.health <= 0) {
            fight.lost = true;
            break;
        }
    }
    fight
}
