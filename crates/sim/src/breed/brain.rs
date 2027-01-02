//! Which move when: a crossbred creature's brain, built on what its moves
//! were measured to do.
//!
//! It **glances**, it does not watch (bestiary §1.5): every few frames it
//! takes a sample of where its target is and how it is moving, and it
//! decides on the newest sample that is at least
//! [`HUMAN_REACTION_FRAMES`] old, projected forward along the velocity it
//! saw. So anything that looks like a reaction to you is a reaction to
//! something it saw a reaction-time ago, and a move it starts locks where
//! it was pointed: step off the line after the tell and it misses.
//!
//! It chooses **only moves that can land**: a move is a candidate when the
//! target is in the lane and between the near and far reach that
//! [`super::verdict`] measured for it -- the same measurement the contract
//! is judged by, so a brain never throws a move the verdict says cannot
//! reach. Among candidates it picks by the move's appetite (its weight),
//! never the same move twice running when there is another, and after a
//! move it waits a beat that its aggression shortens. With nothing that
//! can land it turns to face the target, closes on it, or circles when it
//! is too close for anything it has.
//!
//! [`HUMAN_REACTION_FRAMES`]: crate::tuning::HUMAN_REACTION_FRAMES

use super::actor::{Actor, wrap_half};
use super::build::{self, MoveKind, proportions};
use super::mind::{Fear, Mind};
use super::senses::{self, Subject, Surroundings};
use super::strike::{Delivery, MOST_TURN};
use super::verdict::{self, Extent, Lane, Reading};
use super::{Rng, fx};
use crate::fixed::Fx;
use crate::math::{V3, atan2_turns};
use crate::pursuit::Pursuit;
use crate::tuning::{self, HUMAN_REACTION_FRAMES};

/// How many glances it remembers: enough to hold one a reaction old
/// however often it glances (one a frame, at the Oven's least).
const MEMORY: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Glance {
    pub at: V3,
    /// Metres a frame.
    pub velocity: V3,
    pub frame: i32,
    /// What it made of what it saw (generator B3, B5, B6).
    pub look: Look,
}

/// What a glance took of the thing it was at, besides where: how large it
/// stood, whether it was a fallen body, whether it carried a light, whether
/// it crouched. [`Look::NONE`] is a glance that was not told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Look {
    pub size: Fx,
    pub fallen: bool,
    pub lit: bool,
    pub crouched: bool,
}

impl Look {
    pub const NONE: Look = Look {
        size: Fx::ZERO,
        fallen: false,
        lit: false,
        crouched: false,
    };

    fn of(s: &Subject) -> Look {
        Look {
            size: s.size,
            fallen: s.fallen,
            lit: s.lit,
            crouched: s.crouched,
        }
    }
}

/// What it decided this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    /// Nothing new: it is busy, resting, or has seen nothing yet.
    Hold,
    /// A move, aimed `bearing` turns off its facing and, if thrown, to
    /// come down `distance` metres ahead.
    Strike {
        index: usize,
        bearing: Fx,
        distance: Fx,
    },
    Go {
        share: Fx,
        turn: Fx,
    },
    /// **The last of the way to where it lies** ([`Brain::lie_down`]): a `Go`
    /// that no rock stops, for where it lies is clear of them and a long body
    /// turning in beside one may not be.
    Settle {
        share: Fx,
        turn: Fx,
    },
    /// **Lie still** (generator B2, B4, B5): stop where it is.
    Stand,
}

#[derive(Clone, Copy, Debug)]
pub struct Brain {
    glances: [Option<Glance>; MEMORY],
    /// How many of the ring's slots it uses: [`MEMORY`], or [`LEAN`] in the
    /// lean mode ([`Brain::lean`]) a creature in the world's snapshot has.
    span: usize,
    next: usize,
    last_glance: i32,
    rng: Rng,
    readings: [Option<Reading>; build::MAX_MOVES],
    extent: Extent,
    /// The planted hoof's shock as built. Independent of the changing
    /// target, so it needs no per-frame evaluation or rollback state.
    hoof: Option<super::strike::Sphere>,
    last: Option<usize>,
    rest_until: i32,
    /// Frames it rests after a move over and above [`Brain::commit`]'s pause:
    /// the first hunt's animal, standing spent for its hunter. Nought for every
    /// other, and part of what was built, not of the state.
    spent: i32,
    /// **A crossing hunter** ([`super::homes::ROUTE`]): its chase goes as far
    /// as [`tuning::route_leash`] and it keeps a quarry it cannot sense for
    /// [`tuning::route_memory`]. Part of what was built.
    presses: bool,
    /// **The spitter**: its shot is aimed where a walker will be
    /// ([`tuning::route_lead`]). Part of what was built.
    leads: bool,
    /// [`Lean::base`].
    base: u8,
    /// Which moves it has thrown, by kit index: its variety.
    pub thrown: [u32; build::MAX_MOVES],
    /// What it senses and decides by (generator Pass B).
    mind: Mind,
    /// Its length, how high its eyes are, how far its longest blow reaches
    /// past its body.
    len: Fx,
    eye: Fx,
    reach: Fx,
    /// A den guard's home: where it first stood, unless told.
    home: Option<V3>,
    /// A guard going home, and not to be turned.
    returning: bool,
    /// An ambusher that has sprung.
    sprung: bool,
    /// **Struck, and not yet looked round** ([`Lean::strike`]): its next
    /// glance finds who is nearest, whatever its senses would have missed.
    struck: bool,
    /// **Roused by a blow**: what let it be -- a lamp nobody carries, a
    /// scavenger's restraint, an ambush not sprung -- no longer does. Until it
    /// loses who did it or gives up on them.
    roused: bool,
    /// **It starts no fight** ([`Brain::mild`]): struck, it fights back.
    mild: bool,
    /// Aggression a guard at home, or a creature in the dark, is given.
    fury: Fx,
    /// **How its chase ends** ([`crate::pursuit`]): the same rule the
    /// hand-written creatures ask.
    pursuit: Pursuit,
    /// Where it leashes to: its home, a fixed point of the map (`None` for a
    /// brain out of the world, which has no leash).
    anchor: Option<V3>,
    /// Where this frame's walk is to: worked out each frame, never kept.
    bound: Option<V3>,
    /// Which way round a rock it is going.
    round: super::girth::Round,
}

impl Brain {
    /// A brain for this actor's body and kit, its rolls seeded by `seed`.
    pub fn new(me: &Actor, seed: u64) -> Brain {
        let g = &me.genome;
        let q = &me.posture;
        let rest = build::body_in(g, q);
        let mut readings = [None; build::MAX_MOVES];
        for (k, entry) in me.kit[..me.kit_len].iter().enumerate() {
            if let Some((spec, m)) = entry {
                readings[k] = Some(verdict::read(g, q, &rest, spec, m));
            }
        }
        let mut extent = verdict::extent(&rest, g.stance == super::Stance::Limbless);
        // **It fights as its plan does.** How far each of its moves goes past
        // its body, and which side it covers, are measured to a few
        // centimetres, and a haunch or a deeper belly moved them across a
        // line: a kick that touched nobody covered both flanks by the width
        // of a hip and took the place of what it threw there, a swelling no
        // longer went all round. Flesh is what is struck and what strikes,
        // not what it chooses.
        // On the quarry the frill and the club change which side of the
        // body can hit a fighter. The bare plan grades both the slam and
        // the tail as side attacks. Use the animal the player sees.
        if build::flesh::worn_by(g) && !super::homes::is_first_quarry(g) {
            let q = &super::posture::bare(g);
            let rest = build::body_in(g, q);
            let (kit, _) = super::strike::kit(g, q);
            for (reading, entry) in readings.iter_mut().zip(&me.kit[..me.kit_len]) {
                let same = |(spec, _): &&(build::MoveSpec, super::strike::Motion)| {
                    entry.is_some_and(|(own, _)| own.kind == spec.kind)
                };
                if let Some((spec, m)) = kit.iter().flatten().find(same) {
                    *reading = Some(verdict::read(g, q, &rest, spec, m));
                }
            }
            extent = verdict::extent(&rest, g.stance == super::Stance::Limbless);
        }
        let len = proportions(g).len;
        let reach = readings
            .iter()
            .flatten()
            .filter(|r| r.damaging && r.lane != Lane::Aboard)
            .map(|r| r.beyond)
            .fold(Fx::ZERO, Fx::max);
        Brain {
            mind: g.mind,
            len,
            eye: len.mul(tuning::breed_eye()),
            reach,
            home: None,
            returning: false,
            sprung: false,
            struck: false,
            roused: false,
            mild: false,
            fury: Fx::ZERO,
            pursuit: Pursuit::NONE,
            anchor: None,
            bound: None,
            round: Default::default(),
            glances: [None; MEMORY],
            span: MEMORY,
            next: 0,
            last_glance: i32::MIN / 2,
            rng: Rng::new(seed ^ g.fingerprint()),
            readings,
            extent,
            hoof: me.kind_at(MoveKind::Stomp).and_then(|k| {
                let (spec, motion) = me.kit[k]?;
                let hit =
                    super::strike::hit_at(g, q, &motion, &spec, spec.startup + spec.active - 1);
                hit.iter().find(|s| s.height > Fx::ZERO).copied()
            }),
            last: None,
            rest_until: 0,
            spent: 0,
            presses: false,
            leads: false,
            base: 0,
            thrown: [0; build::MAX_MOVES],
        }
    }

    /// Whether it lets whoever comes be until it is struck
    /// (`crate::shelf::open::fauna::MILD`): said each frame from where it is,
    /// and in no snapshot.
    pub fn mild(&mut self, mild: bool) {
        self.mild = mild;
    }

    /// Take a glance, if one is due.
    pub fn glance(&mut self, now: i32, at: V3, velocity: V3) {
        self.glance_of(now, at, velocity, Look::NONE);
    }

    /// Frames between glances: the Oven's, and in the lean mode no fewer than
    /// the ring needs to hold one a reaction old.
    fn gap(&self) -> i32 {
        let asked = crate::tuning::breed_glance();
        if self.span >= MEMORY {
            return asked;
        }
        // `span - 1` glances back is as far as the ring reaches.
        let reach = (self.span as i32 - 1).max(1);
        asked.max((HUMAN_REACTION_FRAMES as i32 + reach - 1) / reach)
    }

    fn glance_of(&mut self, now: i32, at: V3, velocity: V3, look: Look) {
        if now - self.last_glance < self.gap() {
            return;
        }
        self.glances[self.next] = Some(Glance {
            at,
            velocity,
            frame: now,
            look,
        });
        self.next = (self.next + 1) % self.span;
        self.last_glance = now;
    }

    /// **Take a glance at what it can sense** (generator B1): of every
    /// `subject`, what its senses ([`senses::sample`]) give it, and of those
    /// the one it cares for -- the nearest live one, or for a scavenger the
    /// nearest fallen body before any. A glance that senses nobody keeps
    /// the old one, which it keeps leading until it forgets
    /// ([`tuning::breed_memory`]). With no sense gene it is the old glance.
    pub fn notice(&mut self, now: i32, me: &Actor, subjects: &[Subject], around: &Surroundings) {
        if now - self.last_glance < self.gap() {
            return;
        }
        let eye = me.at.add(V3::new(Fx::ZERO, self.eye, Fx::ZERO));
        let mut best: Option<((bool, Fx), senses::Sample, Look)> = None;
        for s in subjects {
            // A hunter has no use for the dead.
            if s.fallen && !self.mind.scavenger {
                continue;
            }
            // **Its fight has begun** (it has been struck, or is after somebody):
            // a fighter who stops is not forgotten within so many of its
            // lengths. Before that, the first approach is a hunt's own, and
            // a still hunter can creep up ([`senses::sample`]).
            let fight_on = super::homes::is_first_quarry(&me.genome)
                && (self.roused || self.pursuit.chasing());
            let sample = senses::sample(me, eye, s, around).or_else(|| {
                if fight_on
                    && crate::perception::within_reach(
                        me.at,
                        s.at,
                        build::proportions(&me.genome)
                            .len
                            .mul(tuning::first_fight_notice()),
                    )
                    && around
                        .place
                        .clear(eye, crate::aim::standing_middle(s.at, s.size))
                {
                    return Some(senses::Sample {
                        at: s.at,
                        velocity: s.velocity,
                    });
                }
                // **A scavenging swarm, and a curious one alone, has a nose
                // for the dead**: it finds them as far off as anything smells
                // them, over a rise and behind it.
                (s.fallen
                    && (self.mind.flocks_to_the_dead() || self.mind.leaves_off_to_eat())
                    && crate::math::wide_flat_dist(me.at, s.at) <= tuning::breed_carrion())
                .then_some(senses::Sample {
                    at: s.at,
                    velocity: V3::ZERO,
                })
            });
            let Some(sample) = sample else {
                continue;
            };
            let d = crate::math::wide_flat_dist(me.at, sample.at);
            // A scavenger takes the dead before the living.
            // **Roused, it looks to the living first**: eating does not make
            // it harmless to whoever struck it.
            let first =
                s.fallen && self.mind.scavenger && !(self.roused && self.mind.leaves_off_to_eat());
            let key = (!first, d);
            if best.is_none_or(|(k, _, _)| key < k) {
                best = Some((key, sample, Look::of(s)));
            }
        }
        // A blow is felt by anything: who is nearest did it, whether or not
        // it sees, hears or smells them, and before any carcass.
        if self.struck {
            self.struck = false;
            let who = subjects
                .iter()
                .filter(|s| !s.fallen)
                .min_by_key(|s| crate::math::wide_flat_dist(me.at, s.at).raw());
            if let Some(s) = who {
                self.glance_of(now, s.at, s.velocity, Look::of(s));
                return;
            }
        }
        if let Some((_, sample, look)) = best {
            // **A fight is not dropped for a meal**: roused, and with the
            // one who did it still in mind, it takes no notice of the dead,
            // so it turns to look for him.
            let fresh = HUMAN_REACTION_FRAMES as i32 + self.memory();
            if look.fallen
                && self.roused
                && self.mind.leaves_off_to_eat()
                && self
                    .glances
                    .iter()
                    .flatten()
                    .any(|g| !g.look.fallen && now - g.frame <= fresh)
            {
                return;
            }
            self.glance_of(now, sample.at, sample.velocity, look);
        }
    }

    /// **It cannot miss this one**, whatever its senses are: a glance at a
    /// fighter who is right by an animal in the middle of something
    /// (`crate::shelf::open::run`), if it has not just had one.
    pub fn minds(&mut self, now: i32, s: &Subject) {
        if now - self.last_glance >= self.gap() {
            self.glance_of(now, s.at, s.velocity, Look::of(s));
        }
    }

    /// Where its home is, if it has one: set it, or it is where the guard
    /// first stood.
    pub fn home_at(&mut self, p: V3) {
        self.home = Some(p);
    }

    /// Where it believes the target is now: its newest glance at least a
    /// reaction old, carried forward along the velocity it saw.
    pub fn believes(&self, now: i32) -> Option<V3> {
        self.believed(now).map(|(at, _)| at)
    }

    /// Lead a straight run from a remembered glance. Freeze the lane at
    /// commitment. A feint, stop or sidestep during the tell can fool it.
    fn rush_line(&self, me: &Actor, now: i32, spec: &build::MoveSpec) -> Option<V3> {
        let g = self.reacted(now)?;
        let ahead = now - g.frame + spec.startup + spec.active / 2;
        Some(me.to_own(g.at.add(g.velocity.scale(Fx::from_int(ahead)))))
    }

    /// Where a shot of [`tuning::route_lead`] is aimed for a target that
    /// walks: its remembered glance carried on to the frame the bolt reaches
    /// it. `None` for anybody else's move.
    fn led(
        &self,
        me: &Actor,
        now: i32,
        spec: &build::MoveSpec,
        motion: &super::strike::Motion,
        rel: V3,
    ) -> Option<V3> {
        if !self.leads
            || spec.damage <= 0
            || !matches!(motion.delivery, Delivery::Thrown)
            || spec.reach <= Fx::ZERO
        {
            return None;
        }
        let g = self.reacted(now)?;
        let flat = V3::new(rel.x, Fx::ZERO, rel.z).len();
        let reached = Fx::from_int(spec.active).mul(flat.div(spec.reach).min(Fx::ONE));
        let led = Fx::from_int(spec.startup)
            .add(reached)
            .mul(tuning::route_lead());
        let ahead = Fx::from_int(now - g.frame).add(led);
        Some(me.to_own(g.at.add(g.velocity.scale(ahead))))
    }

    fn reacted(&self, now: i32) -> Option<&Glance> {
        self.glances
            .iter()
            .flatten()
            .filter(|g| now - g.frame >= HUMAN_REACTION_FRAMES as i32)
            .max_by_key(|g| g.frame)
    }

    /// [`Brain::believes`], and what it made of it. A creature that senses
    /// forgets what it has not sensed for [`tuning::breed_memory`] frames;
    /// one that does not never does, as it never did.
    fn believed(&self, now: i32) -> Option<(V3, Look)> {
        let old = HUMAN_REACTION_FRAMES as i32;
        let seen = self.reacted(now)?;
        if self.mind.senses.any() && now - seen.frame > old + self.memory() {
            return None;
        }
        Some((
            seen.at
                .add(seen.velocity.scale(Fx::from_int(now - seen.frame))),
            seen.look,
        ))
    }

    /// How far a point in its own frame is outside its body, on the floor.
    fn outside(&self, rel: V3) -> Fx {
        let e = &self.extent;
        let dx = if rel.x > e.nose {
            rel.x.sub(e.nose)
        } else if rel.x < e.rump {
            e.rump.sub(rel.x)
        } else {
            Fx::ZERO
        };
        let dz = rel.z.abs().sub(e.half).max(Fx::ZERO);
        V3::new(dx, Fx::ZERO, dz).len()
    }

    /// Whether a target at `rel` (its own frame), `bearing` turns off its
    /// nose, is in a lane: ahead within a windup's turn, behind, beside,
    /// or anywhere for a move that hits all round.
    fn in_lane(&self, lane: Lane, rel: V3, bearing: Fx) -> bool {
        let e = &self.extent;
        let slack = fx(1, 16);
        match lane {
            Lane::Front | Lane::Above => {
                rel.x > e.nose.mul(fx(1, 2)) && bearing.abs() <= MOST_TURN.add(slack)
            }
            Lane::Rear => {
                rel.x < e.rump.mul(fx(1, 2))
                    && wrap_half(bearing.sub(fx(1, 2))).abs() <= MOST_TURN.add(slack)
            }
            Lane::Side => rel.x <= e.nose && rel.x >= e.rump,
            Lane::Around => true,
            Lane::Aboard => false,
        }
    }

    /// Decide, for this frame, on open ground: [`Brain::think_in`] where
    /// nobody has said what the place is.
    pub fn think(&mut self, me: &Actor, now: i32) -> Choice {
        self.think_in(me, now, &Surroundings::OPEN)
    }

    /// Decide, for this frame, in a place and among its own kind. A creature
    /// with no mind gene goes straight to [`Brain::fight`], which is all
    /// `think` ever was.
    pub fn think_in(&mut self, me: &Actor, now: i32, around: &Surroundings) -> Choice {
        self.bound = None;
        let choice = self.wish(me, now, around);
        self.round_to(me, choice, around.place)
    }

    /// Round what is solid on the way to where it is bound ([`super::girth`]).
    fn round_to(&mut self, me: &Actor, choice: Choice, place: &dyn super::place::Place) -> Choice {
        me.way_round(choice, self.bound, &mut self.round, place)
    }

    /// What it would do with nothing solid in its way.
    fn wish(&mut self, me: &Actor, now: i32, around: &Surroundings) -> Choice {
        if me.under() {
            return self.under(me, now);
        }
        self.pursue(me, now);
        if !me.idle() || now < self.rest_until {
            // **It draws breath**: the first quarry, between close moves,
            // steps back out of reach with its head up, so the pause is
            // something to see and not a stand on top of the fighter.
            if me.idle()
                && now < self.rest_until
                && tuning::first_breath() > 0
                && super::homes::is_first_quarry(&me.genome)
                && self
                    .last
                    .and_then(|k| me.kit[k])
                    .is_some_and(|(s, _)| !matches!(s.kind, MoveKind::Charge | MoveKind::Shake))
                && let Some(target) = self.believes(now)
                && self.outside(me.to_own(target)) < tuning::first_breath_out()
            {
                return self.run_from(me, target, &[], Fx::ZERO);
            }
            return Choice::Hold;
        }
        // **It has given up** ([`crate::pursuit`]): it goes home, and what it
        // was after is nothing to it until the cool-down is over.
        // The first quarry does not walk off from a fighter who is within its
        // charge: a hunt with somebody standing at arm's length is not over
        // for a quarter of a minute because it tired.
        let at_hand = super::homes::is_first_quarry(&me.genome)
            && self
                .believes(now)
                .is_some_and(|t| self.outside(me.to_own(t)) <= tuning::first_charge_from());
        if self.pursuit.cooling() && !at_hand {
            return self.retreat(me);
        }
        if self.mind != Mind::NONE {
            if let Some(choice) = self.decide(me, now, around) {
                return choice;
            }
            // A creature that senses and has lost what it was after stops,
            // rather than going on as it was.
            if self.believed(now).is_none() {
                // Calm again once it has forgotten who did it; a glance too
                // young to act on is not forgotten.
                let old = HUMAN_REACTION_FRAMES as i32 + self.memory();
                self.roused &=
                    self.struck || self.glances.iter().flatten().any(|g| now - g.frame <= old);
                return Choice::Stand;
            }
        }
        // Going after somebody: a chase begins (unless it is cooling).
        if let Some((at, _)) = self.believed(now) {
            // The first quarry sees the road beyond its short leash. Starting
            // a chase there gives up on the next frame and ignores the actual
            // approach for half a minute. Let the hunter come into range.
            if !self.pursuit.chasing()
                && super::homes::is_first_quarry(&me.genome)
                && self.anchor.is_some_and(|home| {
                    crate::math::wide_flat_dist(home, at) > tuning::first_hunt_leash()
                })
            {
                return self.retreat(me);
            }
            self.pursuit.begin();
        }
        self.fight(me, now)
    }

    /// **A frame of its pursuit** ([`crate::pursuit`]): what it senses
    /// restarts its memory, and it gives up when the chase has gone too far
    /// from home, on too long, or out of its senses too long.
    fn pursue(&mut self, me: &Actor, now: i32) {
        if now - self.last_glance <= self.gap() {
            self.pursuit.sensed();
        }
        let mut t = tuning::bred_pursuit();
        if super::homes::is_first_quarry(&me.genome) {
            t.leash = t.leash.min(tuning::first_hunt_leash());
        }
        // **A crossing hunter chases to the end of its ground**: a walker who
        // ignores it is followed, not left behind.
        if self.presses {
            t.leash = t.leash.max(tuning::route_leash());
            t.memory = t.memory.max(tuning::route_memory());
        }
        // **The lake's beast never tires of a swimmer** (the owner: "tracking
        // you any time you are in deep water"): no leash, no stamina, no
        // ceiling, no cool-down to speak of. It still loses one it cannot
        // sense for its memory (a swimmer it is not given is not sensed).
        if me.beast {
            t.leash = Fx::from_int(30_000);
            t.stamina = i32::MAX;
            t.ceiling = i32::MAX;
            t.cooldown = 1;
        }
        let far = self.anchor.is_some_and(|home| {
            let quarry = self.believed(now).map_or(me.at, |(at, _)| at);
            Pursuit::beyond_leash(&t, home, me.at, quarry)
        });
        if self.pursuit.step(&t, far).is_some() {
            self.sprung = false;
            self.roused = false;
        }
    }

    /// **A spent animal that has been hurt enough rouses** (the first hunt's
    /// quarry only): when it has lost [`tuning::first_rouse_share`] of its
    /// whole health from the end of its last move, it plays its own Shake, which
    /// is the whole of the announcing, and then answers -- the Charge if the
    /// fighter is in its lane and out of reach of its slam, the RearSlam if
    /// they are close, the SpikeSpray if beyond the charge. Nothing else about
    /// it changes: the rest it was in is cut short by nothing but that. `None`
    /// is "think as usual". The baseline is the health it had when it last was
    /// not spent, kept in [`Lean::base`].
    pub fn rouse(
        &mut self,
        me: &Actor,
        now: i32,
        health: i32,
        max: i32,
        nearest: Option<Fx>,
    ) -> Option<Choice> {
        const OWES: u8 = 0x80;
        const ANSWERING: u8 = 0x40;
        let share = |h: i32| ((h.max(0) * 31 + max / 2) / max.max(1)).clamp(1, 31) as u8;
        // The answer in hand: it stands through its blows (`World::flinch`
        // reads [`Lean::steady`]) until the move is over, and then it is
        // what it was.
        if self.base & ANSWERING != 0 {
            if me.idle() {
                self.base = share(health);
            }
            return None;
        }
        let spent = self.last.is_some()
            && now < self.rest_until
            && me
                .striking()
                .is_none_or(|(spec, frame, _)| frame >= spec.startup + spec.active);
        // (`nearest` is the truth, the flat distance to the nearest fighter
        // from its middle; what it believes lags a glance behind.)
        let afar = nearest.is_some_and(|d| d.sub(self.extent.nose) > tuning::first_rouse_range());
        // Standing idle and shot from afar is no different from resting so.
        let shot = afar && me.idle() && self.base & 0x1f > share(health) && self.base & OWES == 0;
        if !spent && !shot && self.base & OWES == 0 {
            self.base = share(health);
            return None;
        }
        let shake = me.kind_at(MoveKind::Shake)?;
        if self.base & OWES == 0 {
            let was = i32::from(self.base & 0x1f) * max / 31;
            let lost = Fx::from_int(was - health);
            // **The rest belongs to whoever stood the charge**: a blow from
            // afar, any blow, ends it; near, it takes the share.
            let enough = lost >= Fx::from_int(max).mul(tuning::first_rouse_share());
            // Compare in the same units. Rounding a stored fraction back
            // up to whole health used to provoke answers to phantom hits.
            let from_afar = afar && self.base & 0x1f > share(health);
            if !enough && !from_afar {
                return None;
            }
            self.base |= OWES;
        }
        if !me.idle() {
            return Some(Choice::Hold);
        }
        let target = self.believes(now);
        let (rel, bearing) = match target {
            Some(t) => {
                let rel = me.to_own(t);
                (rel, atan2_turns(rel.z, rel.x))
            }
            None => (V3::ZERO, Fx::ZERO),
        };
        // The announcement first, for what is near: the Shake. Far off it
        // does not stand to announce itself: it turns to them, and goes.
        if self.last != Some(shake) && !afar {
            let keep = std::mem::take(&mut self.spent);
            let choice = self.commit(me, shake, rel, bearing, now);
            self.spent = keep;
            return Some(choice);
        }
        // Then the answer, once, and the ordinary rest after it.
        if target.is_none() {
            self.base = share(health);
            return None;
        }
        let dist = self.outside(rel);
        let lands = |brain: &Brain, kind: MoveKind, far: Option<Fx>| {
            let k = me.kind_at(kind)?;
            let r = brain.readings[k]?;
            (r.damaging
                && (kind != MoveKind::Stomp || brain.can_stamp(rel, bearing))
                && brain.in_lane(r.lane, rel, bearing)
                && dist <= far.unwrap_or(r.beyond)
                && dist.add(fx(1, 2)) >= r.near)
                .then_some(k)
        };
        // Roused from afar with its back to them it turns to face them
        // first (a visible turn, and it stands through it), then closes with
        // the charge -- warned by its lane as ever -- or, where a charge
        // cannot reach them, spits.
        if afar {
            for (kind, far) in [
                (MoveKind::Charge, Some(tuning::first_charge_length())),
                (MoveKind::SpikeSpray, None),
            ] {
                if let Some(k) = me.kind_at(kind)
                    && let Some(r) = self.readings[k]
                    && r.damaging
                    && dist <= far.unwrap_or(r.beyond)
                {
                    if self.in_lane(r.lane, rel, bearing) {
                        break;
                    }
                    let turn = if bearing > Fx::ZERO {
                        Fx::ONE
                    } else {
                        Fx::ONE.neg()
                    };
                    return Some(Choice::Go {
                        share: Fx::ZERO,
                        turn,
                    });
                }
            }
        }
        self.base = share(health);
        let answer = afar
            .then(|| lands(self, MoveKind::Charge, Some(tuning::first_charge_length())))
            .flatten()
            .or_else(|| lands(self, MoveKind::TailSweep, None))
            .or_else(|| lands(self, MoveKind::Stomp, None))
            .or_else(|| lands(self, MoveKind::RearSlam, None))
            .or_else(|| lands(self, MoveKind::Charge, Some(tuning::first_charge_length())))
            .or_else(|| lands(self, MoveKind::SpikeSpray, None));
        let choice = answer.map(|k| self.commit(me, k, rel, bearing, now));
        if choice.is_some() {
            self.base |= ANSWERING;
        }
        choice
    }

    /// How near it lets somebody it keeps from: twice as far once struck, so
    /// one shot from a distance goes too.
    fn wary(&self) -> Fx {
        let near = tuning::breed_wary();
        if self.roused { near.add(near) } else { near }
    }

    /// **Going home having given up**: to its home and standing there.
    fn retreat(&mut self, me: &Actor) -> Choice {
        match self.anchor {
            Some(home) if crate::math::wide_flat_dist(me.at, home) > tuning::breed_home_reach() => {
                self.toward(me, home, Fx::ONE)
            }
            _ => Choice::Stand,
        }
    }

    /// **Going back to where it rests, and standing as it lay** (`home`,
    /// `heading`): what a creature that is wanted back at rest does with
    /// nobody to fight ([`super::world`]). `None` while it is after somebody,
    /// or knows of one -- unless every fighter has `left` it far behind -- or
    /// is off the floor. Slower as it comes near, then round on the spot.
    pub fn lie_down(
        &mut self,
        me: &Actor,
        now: i32,
        home: V3,
        heading: Fx,
        left: bool,
        place: &dyn super::place::Place,
    ) -> Option<Choice> {
        let at_hand = super::homes::is_first_quarry(&me.genome)
            && self
                .believes(now)
                .is_some_and(|t| self.outside(me.to_own(t)) <= tuning::first_charge_from());
        let calm = left || (self.pursuit.cooling() && !at_hand) || self.believed(now).is_none();
        if !calm || self.pursuit.chasing() || !me.idle() || me.on_roof() || me.on_wall() {
            return None;
        }
        // Out of the rock beside it, as it was put down there.
        let home = me.lies_at(place, home, heading);
        // As much of its turn rate as brings it round by `off` and no more.
        let round = |off: Fx| off.div(me.turn_rate().max(fx(1, 1000)));
        let away = crate::math::wide_flat_dist(me.at, home);
        if away > self.len.max(Fx::ONE) {
            let choice = self.toward(me, home, self.pace_to(away));
            return Some(self.round_to(me, choice, place));
        }
        if away > fx(1, 10) {
            // The last of it straight at the spot, turned to it first where it
            // stands: a large one curving in would circle it for ever.
            let rel = me.to_own(home);
            let off = atan2_turns(rel.z, rel.x);
            let share = if off.abs() > fx(1, 32) {
                Fx::ZERO
            } else {
                fx(1, 10)
            };
            return Some(Choice::Settle {
                share,
                turn: round(off),
            });
        }
        let off = wrap_half(heading.sub(me.facing));
        if off.abs() <= fx(1, 256) {
            // For the first hunt, walking back and turning to face the road
            // ends the retreat. A caster already in the lane can be seen
            // again even if they came straight back after being downed.
            if self.pursuit.cooling() && super::homes::is_first_quarry(&me.genome) {
                self.pursuit = Pursuit::NONE;
            }
            return Some(Choice::Stand);
        }
        Some(Choice::Settle {
            share: Fx::ZERO,
            turn: round(off),
        })
    }

    /// How long it keeps a quarry it cannot sense: the Oven's, and a crossing
    /// hunter's own when that is longer.
    fn memory(&self) -> i32 {
        if self.presses {
            tuning::breed_memory().max(tuning::route_memory())
        } else {
            tuning::breed_memory()
        }
    }

    /// How far inside its reach it wants a walker's lead point to be before
    /// it rushes: nought for all but a crossing hunter.
    fn slack(&self) -> Fx {
        if self.presses {
            tuning::route_slack()
        } else {
            Fx::ZERO
        }
    }

    /// Say what the crossing makes of it, as it is built.
    pub fn route(&mut self, presses: bool, leads: bool) {
        self.presses = presses;
        self.leads = leads;
    }

    /// Stand spent for this many frames more after every move.
    pub fn rests_after(&mut self, frames: i32) {
        self.spent = frames.max(0);
    }

    /// A blow of its landed: the one thing that gives a chase more time.
    pub fn landed(&mut self) {
        self.pursuit.landed();
    }

    /// The forefoot comes down off-centre. Swing it toward the last
    /// glimpse within the same maximum windup turn as the animation.
    fn hoof_turn(&self, bearing: Fx) -> Fx {
        self.hoof.map_or(Fx::ZERO, |foot| {
            wrap_half(bearing.sub(atan2_turns(foot.at.z, foot.at.x)))
                .clamp(MOST_TURN.neg(), MOST_TURN)
        })
    }

    fn can_stamp(&self, rel: V3, bearing: Fx) -> bool {
        self.hoof.is_some_and(|foot| {
            let at = super::actor::spin(foot.at, self.hoof_turn(bearing));
            at.sub(rel).flat_len() <= foot.radius.add(tuning::body_radius())
        })
    }

    /// **Hurt enough for the quick moves** (the first quarry only): its health
    /// as it stood when its last move was over ([`Lean::base`]) is at most
    /// what [`tuning::first_quick_after`] leaves of it. Until then the bite
    /// and the back kick, whose warnings barely outlast a reaction, stay held
    /// back, and what it reaches for is the slow, well-warned moves.
    fn quick_out(&self) -> bool {
        // `base` counts 31sts of its whole health.
        const WHOLE: i32 = 0x1f;
        let kept = Fx::ONE.sub(tuning::first_quick_after());
        i32::from(self.base & 0x1f) <= kept.mul(Fx::from_int(WHOLE)).to_int()
    }

    /// The first quarry defends the part of its body the hunter pressures.
    /// The target is the usual delayed glimpse. Moving once the animal
    /// plants its feet can make it commit to the wrong side.
    fn plated_answer(
        &self,
        me: &Actor,
        rel: V3,
        bearing: Fx,
        dist: Fx,
        moving: bool,
    ) -> Option<usize> {
        let last = self.last.and_then(|k| me.kit[k]).map(|(s, _)| s.kind);
        let reaches = |kind| {
            let k = me.kind_at(kind)?;
            let r = self.readings[k]?;
            let far = if kind == MoveKind::Charge {
                tuning::first_charge_from()
            } else {
                r.beyond
            };
            (r.damaging
                && (kind != MoveKind::Stomp || self.can_stamp(rel, bearing))
                && self.in_lane(r.lane, rel, bearing)
                && dist <= far
                && dist.add(fx(1, 2)) >= r.near)
                .then_some(k)
        };
        // **A fighter who stays at its face through a bite is answered with
        // the rear slam** (the coordinator, 2027-01-02): the most readable
        // mark on the floor for "do not stand at the face", and it is the
        // position the player chose, not the damage they dealt.
        if last == Some(MoveKind::Bite)
            && let Some(k) = reaches(MoveKind::RearSlam)
        {
            return Some(k);
        }
        // A hunter who passes the charge can hit the hindquarters in
        // recovery. Staying there invites the club. At the ribs the
        // forefoot comes down, leaving the opposite flank untouched.
        for kind in [MoveKind::TailSweep, MoveKind::Stomp] {
            // Turn to face a hunter sheltering behind the leg. One
            // who follows the club back into its arc risks a fresh
            // sweep. Turning after them can keep both circling forever.
            if (last != Some(kind) || (kind == MoveKind::TailSweep && moving))
                && let Some(k) = reaches(kind)
            {
                return Some(k);
            }
        }
        // Worry at the face with the jaws. The next time the hunter
        // crowds the nose it has to rear for a much longer commitment.
        if last != Some(MoveKind::Bite)
            && self.quick_out()
            && let Some(k) = reaches(MoveKind::Bite)
        {
            return Some(k);
        }
        if let Some(k) = reaches(MoveKind::RearSlam) {
            return Some(k);
        }
        // Chasing a retreating hunter, spread the spines before another
        // rush. A player who stays at the edge can bait the longer run.
        if last == Some(MoveKind::Charge)
            && let Some(k) = reaches(MoveKind::SpikeSpray)
        {
            return Some(k);
        }
        reaches(MoveKind::Charge)
    }

    /// What it does when nothing else decides: attack what can land, close
    /// in, face it, circle it.
    fn fight(&mut self, me: &Actor, now: i32) -> Choice {
        let Some(target) = self.believes(now) else {
            return Choice::Hold;
        };
        let rel = me.to_own(target);
        let bearing = atan2_turns(rel.z, rel.x);
        let dist = self.outside(rel);
        let len = proportions(&me.genome).len;
        // **From the roof, or a wall** (generator A4): it hangs still, and
        // lets go onto whoever is under it. Nothing else it has reaches from
        // there.
        if me.on_roof() || (me.on_wall() && me.kind_at(MoveKind::Drop).is_some()) {
            let Some(k) = me.kind_at(MoveKind::Drop) else {
                return Choice::Hold;
            };
            let Some((spec, _)) = me.kit[k] else {
                return Choice::Hold;
            };
            let flat = V3::new(target.x.sub(me.at.x), Fx::ZERO, target.z.sub(me.at.z)).len();
            // Struck where it hangs, it comes down whoever is under it.
            if flat <= spec.reach || self.roused {
                return self.commit(me, k, rel, bearing, now);
            }
            return Choice::Hold;
        }
        // **A ball** (A6) curls when something is on top of it, when it
        // guards at all.
        if let Some(k) = me.kind_at(MoveKind::Curl)
            && dist < len.mul(fx(3, 2))
            && self.rng.chance(me.genome.sliders.guard)
        {
            return self.commit(me, k, rel, Fx::ZERO, now);
        }
        // **A magic that hits nothing** (C3): the shadow blinks to close a
        // gap and the dark eye opens when something is near. Neither is a
        // blow, so neither is weighed with them.
        if let Some(k) = me.kind_at(MoveKind::Conjure)
            && let Some((spec, _)) = me.kit[k]
            && spec.damage == 0
        {
            let flat = V3::new(rel.x, Fx::ZERO, rel.z);
            let far = flat.len();
            match me.genome.organ.magic {
                super::Magic::Shadow
                    if far > len.mul(tuning::breed_run_lengths())
                        && far <= spec.reach
                        && self.rng.chance(fx(1, 6)) =>
                {
                    // To the foot of it, not through it.
                    let short = flat.scale(far.sub(len).max(fx(1, 2)).div(far));
                    return self.commit(me, k, short, bearing, now);
                }
                super::Magic::Dark
                    if far <= spec.reach.mul(fx(3, 2)) && self.rng.chance(fx(1, 8)) =>
                {
                    return self.commit(me, k, rel, Fx::ZERO, now);
                }
                _ => {}
            }
        }
        // **A stone creature opens with its stone, and comes back to it**
        // (design 2.1: it "fights from behind" its stone): with the target
        // out past its bite -- coming in, or backing off -- the stone is its
        // first reach, not one move of eight weighed alike. Never twice
        // running, so it is a creature with a school, not a turret.
        if me.genome.organ.magic == super::Magic::Stone
            && let Some(k) = me.kind_at(MoveKind::Conjure)
            && let Some((spec, _)) = me.kit[k]
            && spec.damage > 0
            && self.last != Some(k)
            && let Some(r) = self.readings[k]
            && self.in_lane(r.lane, rel, bearing)
        {
            let len = proportions(&me.genome).len;
            let far = spec.reach.add(super::strike::mark_radius(len));
            if dist > spec.reach.mul(tuning::stone_open_from())
                && dist <= far
                && self.rng.chance(tuning::stone_open_chance())
            {
                return self.commit(me, k, rel, bearing, now);
            }
        }
        // **The teacher opens with its flash, and comes back to it** (the
        // owner, 2026-12-24: "teach the dodge"): begun when they are far
        // enough off that they walk into it as it goes off, so the first
        // thing anybody meets in the cavern is the one that asks for a dodge.
        if super::homes::teaches(&me.genome)
            && let Some(k) = me.kind_at(MoveKind::Conjure)
            && self.last != Some(k)
            && dist <= tuning::teach_from()
        {
            return self.commit(me, k, rel, bearing, now);
        }
        if super::homes::is_first_quarry(&me.genome) {
            // **A noticed fighter who hangs back is walked toward** until they
            // are within the Charge's range, and then charged: nobody gets a
            // quiet animal by standing off.
            if dist > tuning::first_charge_from() {
                return self.toward(me, target, Fx::ONE);
            }
            // A lunge at the ribs stops against the animal. Projecting
            // it straight through to the other flank made the animal
            // reverse its turn every few steps. Use the same delayed
            // glimpse without the lead while they are this close.
            let crowd = len.mul(fx(9, 20));
            let seen = self.reacted(now).map(|g| me.to_own(g.at));
            if let Some(rel) = seen.filter(|p| p.flat_len() < crowd) {
                let bearing = atan2_turns(rel.z, rel.x);
                let last = self.last.and_then(|k| me.kit[k]).map(|(s, _)| s.kind);
                // Someone slipping inside the club or the shake can
                // end up beside the folded shins. Kick from there.
                // A step to the face or outside the knees beats it.
                if matches!(last, Some(MoveKind::TailSweep | MoveKind::Shake))
                    && self.quick_out()
                    && bearing.abs() > MOST_TURN
                    && rel.flat_len() <= len.mul(fx(1, 4))
                    && let Some(k) = me.kind_at(MoveKind::BackKick)
                {
                    return self.commit(me, k, rel, bearing, now);
                }
                // Having beaten the forefoot, a hunter crowding the
                // flank is beside the hind feet. Kick out with them,
                // or bring the club round if they stepped past the hip.
                if last == Some(MoveKind::Stomp) && bearing.abs() >= fx(1, 5) {
                    let kind = if rel.flat_len() <= len.mul(fx(1, 3)) && self.quick_out() {
                        MoveKind::BackKick
                    } else {
                        MoveKind::TailSweep
                    };
                    if let Some(k) = me.kind_at(kind) {
                        return self.commit(me, k, rel, bearing, now);
                    }
                }
                // If the hunter stayed at the hip through the kick,
                // rake it with the club. At the ribs the sweep can fall
                // short on one side. Leave the forefoot free to stamp.
                if last == Some(MoveKind::BackKick)
                    && bearing.abs() >= fx(3, 10)
                    && let Some(k) = me.kind_at(MoveKind::TailSweep)
                {
                    return self.commit(me, k, rel, bearing, now);
                }
                let stamp = last != Some(MoveKind::Stomp) && self.can_stamp(rel, bearing);
                if !stamp && bearing.abs() > MOST_TURN {
                    return Choice::Go {
                        turn: if bearing > Fx::ZERO {
                            Fx::ONE
                        } else {
                            Fx::ONE.neg()
                        },
                        share: Fx::ZERO,
                    };
                }
                let kind = if last == Some(MoveKind::Stomp) && rel.flat_len() >= len.mul(fx(1, 5)) {
                    MoveKind::RearSlam
                } else {
                    MoveKind::Stomp
                };
                if let Some(k) = me.kind_at(kind) {
                    return self.commit(me, k, rel, bearing, now);
                }
            }
            // The same delayed look and its lead. Ignore drift that
            // would leave the hunter covering the same patch of ground.
            let moving = seen.is_some_and(|p| rel.sub(p).flat_len() > tuning::body_radius());
            if let Some(k) = self.plated_answer(me, rel, bearing, dist, moving) {
                return self.commit(me, k, rel, bearing, now);
            }
            // A flank outside the shock is a real safe spot. Bring it
            // round in front of the stamping foot before committing.
            // Out past its breathing distance nobody is at its flank: it
            // comes round at a walk, not the turn on the spot that is for
            // the fighter close at its side.
            if bearing.abs() > MOST_TURN {
                if dist > tuning::first_breath_out() {
                    return self.toward(me, target, Fx::ONE);
                }
                return self.steer(bearing, fx(1, 10));
            }
        }
        // How far its stone reaches, if it is a stone creature with a stone
        // that hurts: past it, it walks in rather than rushing.
        let stone_far = (me.genome.organ.magic == super::Magic::Stone)
            .then(|| me.kind_at(MoveKind::Conjure))
            .flatten()
            .and_then(|k| me.kit[k])
            .filter(|(spec, _)| spec.damage > 0)
            .map(|(spec, _)| spec.reach.add(super::strike::mark_radius(len)));
        // Every move that can land from here, weighed.
        let mut weights = [Fx::ZERO; build::MAX_MOVES];
        let mut total = Fx::ZERO;
        let mut options = 0;
        let slack = fx(1, 2);
        let entries = self.readings.iter().zip(me.kit.iter()).take(me.kit_len);
        for (w, (reading, entry)) in weights.iter_mut().zip(entries) {
            let (Some(r), Some((spec, m))) = (reading, entry) else {
                continue;
            };
            // Going under is a way to close on anybody not already at its
            // nose -- a burrower's own way to approach -- weighed like a
            // move.
            if spec.kind == MoveKind::Burrow {
                let len = proportions(&me.genome).len;
                if dist > super::strike::mark_radius(len).mul(crate::tuning::breed_burrow_from()) {
                    *w = spec.weight.max(fx(1, 20));
                    total = total.add(*w);
                    options += 1;
                }
                continue;
            }
            if !r.damaging || r.lane == Lane::Aboard || spec.kind == MoveKind::Erupt {
                continue;
            }
            // For the quarry, charge and stomp are aimed by plated_answer.
            if matches!(spec.kind, MoveKind::Charge | MoveKind::Stomp)
                && super::homes::is_first_quarry(&me.genome)
            {
                continue;
            }
            // **A stone creature walks in heavy; it does not charge** (design
            // 2.1: "walks heavy"): a rush from out past its stone would carry
            // it over the ground its stone is thrown across, straight to its
            // bite, and the stone would never be seen.
            if spec.kind == MoveKind::Rush && stone_far.is_some_and(|f| dist > f) {
                continue;
            }
            let far = if m.delivery == Delivery::Thrown {
                spec.reach
            } else {
                r.beyond
            };
            // **A stone creature's slab comes up where it was aimed**, not
            // where the unaimed move was measured (`breed::stone`): anywhere
            // from under its own nose to the end of its reach.
            let (near, far) =
                if spec.kind == MoveKind::Conjure && me.genome.organ.magic == super::Magic::Stone {
                    (
                        Fx::ZERO,
                        spec.reach
                            .add(super::strike::mark_radius(proportions(&me.genome).len)),
                    )
                } else {
                    (r.near, far)
                };
            if dist.add(slack) < near || dist > far || !self.in_lane(r.lane, rel, bearing) {
                continue;
            }
            // Don't spend another full windup on the departing back
            // of prey that will already be clear. Close the gap instead.
            if spec.kind == MoveKind::Rush
                && let Some(line) = self.rush_line(me, now, spec)
                && (self.outside(line) > far.sub(self.slack())
                    || atan2_turns(line.z, line.x).abs() > MOST_TURN)
            {
                continue;
            }
            *w = spec.weight.max(fx(1, 20));
            total = total.add(*w);
            options += 1;
        }
        // Closing in is an option too, when it has moves that reach less
        // far than where the target stands -- and the more so the more
        // aggressive it is -- so a spider with a web and a bite does not
        // stand off spitting forever.
        let closer = (0..me.kit_len).any(|k| {
            self.readings[k].is_some_and(|r| {
                r.damaging
                    && r.beyond < dist
                    && r.lane != Lane::Aboard
                    && !(me.kit[k].is_some_and(|(s, _)| s.kind == MoveKind::Charge)
                        && super::homes::is_first_quarry(&me.genome))
            })
        });
        let approach = if closer {
            me.genome.sliders.aggression.mul(fx(1, 2)).max(fx(1, 10))
        } else {
            Fx::ZERO
        };
        // Not the same move twice running, when there is another -- and
        // when there is not, as often as not it moves to find one rather
        // than throw the same thing again. A pounce carries the body
        // three lengths. Before repeating it, finish turning toward
        // the prey or the next leap will take it past again.
        if let Some(last) = self.last
            && weights[last] > Fx::ZERO
            && (options > 1
                || (bearing.abs() > MOST_TURN
                    && me.kit[last].is_some_and(|(s, _)| s.kind == MoveKind::Pounce))
                || self.rng.chance(fx(1, 2)))
        {
            total = total.sub(weights[last]);
            weights[last] = Fx::ZERO;
        }
        if total > Fx::ZERO {
            let mut pick = self.rng.unit().mul(total.add(approach));
            if pick >= total {
                // Committed to it for a stride or two.
                self.rest_until = now + 30;
                return Choice::Go {
                    share: fx(2, 5),
                    turn: Fx::ZERO,
                };
            }
            for (k, w) in weights.iter().enumerate() {
                if *w == Fx::ZERO {
                    continue;
                }
                if pick < *w || k + 1 == me.kit_len {
                    return self.commit(me, k, rel, bearing, now);
                }
                pick = pick.sub(*w);
            }
            // Rounding left it past the end: the last option.
            if let Some(k) = weights.iter().rposition(|w| *w > Fx::ZERO) {
                return self.commit(me, k, rel, bearing, now);
            }
        }
        // A runner cutting across a ford can leave the animal's turning
        // arc before its weight is forward. Set the feet for the intercept
        // *before* choosing a rush. A departing target can still outrun it.
        if dist > len
            && let Some(k) = me.kind_at(MoveKind::Rush)
            && let Some((spec, _)) = me.kit[k]
            && let Some(line) = self.rush_line(me, now, &spec)
            && line.sub(rel).flat_len() > fx(1, 2)
            && line.flat_len() > len
        {
            self.bound = Some(target);
            return self.steer(atan2_turns(line.z, line.x), self.pace_to(dist));
        }
        // Nothing lands from here: face it, close on it, or circle.
        self.bound = Some(target);
        let turn = if bearing.abs() < fx(1, 64) {
            Fx::ZERO
        } else if bearing > Fx::ZERO {
            Fx::ONE
        } else {
            Fx::ONE.neg()
        };
        if bearing.abs() > fx(1, 6) {
            // A burrower turns the fastest way it has: under, and up
            // facing you.
            if let Some(k) = me.kind_at(MoveKind::Burrow) {
                return self.commit(me, k, rel, Fx::ZERO, now);
            }
            return Choice::Go {
                share: fx(1, 10),
                turn,
            };
        }
        let len = proportions(&me.genome).len;
        let run = len
            .mul(crate::tuning::breed_run_lengths())
            .max(crate::tuning::breed_run_at_least());
        let share = if dist > run {
            Fx::ONE
        } else if dist > fx(1, 2) {
            fx(2, 5)
        } else {
            // Too close for anything it has ahead: circle to find a lane.
            self.bound = None;
            return Choice::Go {
                share: fx(1, 4),
                turn: Fx::ONE,
            };
        };
        Choice::Go { share, turn }
    }

    /// **What its genes decide before it fights** (generator B2 to B6), in
    /// the order they outrank each other: a den guard goes home, a creature
    /// that shuns light leaves it, prey flees what outmatches it, a
    /// scavenger goes to the dead, an ambusher lies still. `None` is "none
    /// of them has an opinion": it fights as it always did. Table-driven:
    /// every distance and share is an Oven knob (`breed_*`).
    fn decide(&mut self, me: &Actor, now: i32, around: &Surroundings) -> Option<Choice> {
        let m = self.mind;
        let place = around.place;
        let seen = self.believed(now);
        self.fury = Fx::ZERO;

        // B4, the den: it holds a home, chases out to its leash, and goes
        // back. Near home it fights hardest.
        if m.den > Fx::ZERO {
            let mut leash = self.len.mul(m.den);
            if self.presses {
                leash = leash.max(tuning::route_leash());
            }
            let home = *self.home.get_or_insert(me.at);
            let away = crate::math::wide_flat_dist(me.at, home);
            let at_home = away <= tuning::breed_home_reach();
            let chasing =
                seen.is_some_and(|(at, _)| crate::math::wide_flat_dist(at, home) <= leash);
            if at_home {
                self.returning = false;
            } else if away > leash || !chasing {
                self.returning = true;
            }
            if self.returning {
                return Some(self.toward(me, home, Fx::ONE));
            }
            if !chasing {
                return Some(Choice::Stand);
            }
            if away <= leash.mul(fx(1, 2)) {
                self.fury = self.fury.add(tuning::breed_den_fury());
            }
        }

        // B6, light-shy: it shuns light, and a lit fighter, and is bold in
        // the dark.
        if m.shy {
            let lamp = tuning::breed_lamp();
            if let Some((at, _)) = seen.filter(|(_, l)| l.lit && !l.fallen) {
                let d = crate::math::wide_flat_dist(me.at, at);
                if d < lamp.add(tuning::breed_shy_step()) {
                    return Some(self.run_from(me, at, &[], Fx::ZERO));
                }
                return Some(Choice::Stand);
            }
            let here = place.light(me.at);
            if here > tuning::breed_shy_above() {
                // The darkest of the places round it: eight ways, at a
                // step, two and four of them. Nearer is kept on a tie.
                let step = tuning::breed_shy_step();
                let mut best: Option<(Fx, V3)> = None;
                for ring in [Fx::ONE, fx(2, 1), fx(4, 1)] {
                    for k in 0..8 {
                        let a = Fx::ratio(k, 8);
                        let reach = step.mul(ring);
                        let p = me.at.add(V3::new(
                            crate::fixed::cos_turns(a).mul(reach),
                            Fx::ZERO,
                            crate::fixed::sin_turns(a).mul(reach),
                        ));
                        let l = place.light(p);
                        if best.is_none_or(|(b, _)| l < b) {
                            best = Some((l, p));
                        }
                    }
                }
                if let Some((l, p)) = best
                    && l < here
                {
                    return Some(self.toward(me, p, Fx::ONE));
                }
                return Some(match seen {
                    Some((at, _)) => self.run_from(me, at, &[], Fx::ZERO),
                    None => Choice::Stand,
                });
            }
            self.fury = self.fury.add(tuning::breed_den_fury());
        }

        // **A scavenging swarm** (`Mind::flocks_to_the_dead`): the dead come
        // before a light it has never seen and before its fear, and with none
        // it makes its way home. A fighter it would shrink from is left to
        // the rules below.
        if m.flocks_to_the_dead() {
            match seen {
                Some((at, look)) if look.fallen => {
                    let d = crate::math::wide_flat_dist(me.at, at);
                    return Some(if d <= tuning::breed_eat().mul(fx(1, 2)) {
                        Choice::Stand
                    } else {
                        let share = self.pace_to(d);
                        self.toward(me, at, share)
                    });
                }
                _ if !self.roused
                    && seen.is_none_or(|(at, _)| {
                        crate::math::wide_flat_dist(me.at, at) >= self.wary()
                    }) =>
                {
                    if let Some(home) = self.home
                        && crate::math::wide_flat_dist(me.at, home) > tuning::breed_home_reach()
                    {
                        return Some(self.toward(me, home, Fx::ONE));
                    }
                }
                _ => {}
            }
        }

        // C1, curious: it goes to a light, as a moth does, and stops near
        // it. What is not lit is nothing to it -- **unless it is a hunter**
        // (`Mind::hunts`): a light is where it goes, and a fighter it
        // senses is still a fight, at the light or away from it.
        // A carcass it senses is not a thing to stand and wait for a light
        // beside: what a scavenger does about it is below.
        let carrion = m.leaves_off_to_eat() && seen.is_some_and(|(_, l)| l.fallen);
        if m.curious && !self.roused && !carrion {
            // With none it goes back to where it lies up.
            if m.leaves_off_to_eat()
                && seen.is_none_or(|(_, l)| !l.lit)
                && let Some(home) = self.home
                && crate::math::wide_flat_dist(me.at, home) > tuning::breed_home_reach()
            {
                return Some(self.toward(me, home, Fx::ONE));
            }
            match seen {
                Some((at, look)) if look.lit && !look.fallen => {
                    let d = crate::math::wide_flat_dist(me.at, at);
                    if d > tuning::breed_eat() {
                        let share = self.pace_to(d);
                        return Some(self.toward(me, at, share));
                    }
                    if !m.hunts() {
                        return Some(Choice::Stand);
                    }
                }
                _ if !m.hunts() => return Some(Choice::Stand),
                _ => {}
            }
        }

        // Mild: a fighter is nothing to it until one strikes it.
        if self.mild && !self.roused {
            return Some(Choice::Stand);
        }

        // B3, prey: what is larger than it is, it does not fight.
        if m.fear != Fear::Fight
            && let Some((at, look)) = seen.filter(|(_, l)| !l.fallen)
        {
            let stature = if look.crouched {
                look.size.mul(tuning::breed_crouch())
            } else {
                look.size
            };
            if stature > self.len.mul(tuning::breed_outmatch()) {
                if crate::math::wide_flat_dist(me.at, at) >= self.wary() {
                    return Some(Choice::Stand);
                }
                let pull = if m.fear == Fear::Flock {
                    tuning::breed_flock_pull()
                } else {
                    Fx::ZERO
                };
                return Some(self.run_from(me, at, around.mates, pull));
            }
        }

        // B5, the scavenger: it goes to the dead, and keeps out of fights --
        // **but a den guard (B4) guards**: a fighter inside its leash (the
        // den's own rule, above, has sent it home or let it chase) is fought
        // for what it keeps, where a scavenger without a den slips away.
        if m.scavenger {
            let choice = match seen {
                Some((at, look)) if look.fallen => {
                    let d = crate::math::wide_flat_dist(me.at, at);
                    Some(if d <= tuning::breed_eat() {
                        Choice::Stand
                    } else {
                        let share = self.pace_to(d);
                        self.toward(me, at, share)
                    })
                }
                Some(_) if m.den > Fx::ZERO => None,
                // Struck, one with no fear in it turns on who did it.
                Some(_) if self.roused && m.fear == Fear::Fight => None,
                Some((at, _)) => Some(if crate::math::wide_flat_dist(me.at, at) < self.wary() {
                    self.run_from(me, at, &[], Fx::ZERO)
                } else {
                    Choice::Stand
                }),
                None => Some(Choice::Stand),
            };
            if choice.is_some() {
                return choice;
            }
        }

        // B2, the ambush: it lies still until prey is within reach, then
        // fights as it does, and lies down again when it is lost.
        if m.ambush {
            let Some((at, _)) = seen else {
                self.sprung = false;
                return Some(Choice::Stand);
            };
            // What hangs from a roof or holds a wall measures along the floor
            // under it: its own frame has the wall for a floor.
            let dist = if me.on_roof() || me.on_wall() {
                crate::math::wide_flat_dist(me.at, at)
            } else {
                self.outside(me.to_own(at))
            };
            let spring = self.reach.mul(tuning::breed_ambush_reach());
            // The teacher lies still until its flash is what to begin with:
            // its rush reaches further, and would come first.
            let spring = if super::homes::teaches(&me.genome) {
                tuning::teach_from()
            } else {
                spring
            };
            if dist <= spring || self.roused {
                self.sprung = true;
            } else if self.sprung && dist > spring.mul(tuning::breed_ambush_give_up()) {
                self.sprung = false;
            }
            if !self.sprung {
                return Some(Choice::Stand);
            }
        }
        None
    }

    /// How fast to go to something `d` metres off: flat out when it is far.
    fn pace_to(&self, d: Fx) -> Fx {
        let run = self
            .len
            .mul(tuning::breed_run_lengths())
            .max(tuning::breed_run_at_least());
        if d > run { Fx::ONE } else { fx(2, 5) }
    }

    /// Head for `bearing` (turns off its facing) at `share` of its pace:
    /// turning on the spot first when it is facing well away.
    fn steer(&self, bearing: Fx, share: Fx) -> Choice {
        let turn = if bearing.abs() < fx(1, 64) {
            Fx::ZERO
        } else if bearing > Fx::ZERO {
            Fx::ONE
        } else {
            Fx::ONE.neg()
        };
        if bearing.abs() > fx(1, 6) {
            Choice::Go {
                share: fx(1, 20),
                turn,
            }
        } else {
            Choice::Go { share, turn }
        }
    }

    /// Go to a point in the world.
    fn toward(&mut self, me: &Actor, p: V3, share: Fx) -> Choice {
        self.bound = Some(p);
        let rel = me.to_own(p);
        self.steer(atan2_turns(rel.z, rel.x), share)
    }

    /// **Walk toward a point of the world, unhurried**: what a creature of
    /// the lid does with nobody about (`crate::shelf::open`).
    pub fn amble(
        &mut self,
        me: &Actor,
        to: V3,
        share: Fx,
        place: &dyn super::place::Place,
    ) -> Choice {
        let choice = self.toward(me, to, share);
        self.round_to(me, choice, place)
    }

    /// **Run from a point**: the way directly away, and with a flock a
    /// share of the way toward where its mates are (their middle), so a
    /// herd runs together.
    fn run_from(&mut self, me: &Actor, from: V3, mates: &[V3], pull: Fx) -> Choice {
        let rel = me.to_own(from);
        let (ax, az) = flat_unit(rel.x.neg(), rel.z.neg());
        let (mut dx, mut dz) = (ax, az);
        if pull > Fx::ZERO && !mates.is_empty() {
            let n = Fx::from_int(mates.len() as i32);
            let (mut sx, mut sz) = (Fx::ZERO, Fx::ZERO);
            for p in mates {
                sx = sx.add(p.x);
                sz = sz.add(p.z);
            }
            let middle = me.to_own(V3::new(sx.div(n), me.at.y, sz.div(n)));
            let (mx, mz) = flat_unit(middle.x, middle.z);
            let keep = Fx::ONE.sub(pull);
            (dx, dz) = flat_unit(
                ax.mul(keep).add(mx.mul(pull)),
                az.mul(keep).add(mz.mul(pull)),
            );
        }
        // Somewhere off that way, further than it looks ahead.
        let away = super::actor::spin(
            V3::new(dx, Fx::ZERO, dz).scale(self.len.mul(fx(8, 1)).max(fx(8, 1))),
            me.facing,
        );
        self.bound = Some(me.at.add(away));
        self.steer(atan2_turns(dz, dx), Fx::ONE)
    }

    /// Under the floor: steer toward where it believes the target is, and
    /// come up under them once they are within its reach -- or when it
    /// must, wherever it is.
    fn under(&mut self, me: &Actor, now: i32) -> Choice {
        let Some(k) = me.kind_at(MoveKind::Erupt) else {
            return Choice::Hold;
        };
        let Some((spec, _)) = me.kit[k] else {
            return Choice::Hold;
        };
        let frames = match me.act {
            super::actor::Act::Under { frames, .. } => frames,
            _ => 0,
        };
        let Some(target) = self.believes(now) else {
            return Choice::Go {
                share: Fx::ZERO,
                turn: Fx::ZERO,
            };
        };
        let rel = me.to_own(target);
        let bearing = atan2_turns(rel.z, rel.x);
        let flat = V3::new(rel.x, Fx::ZERO, rel.z).len();
        let late = frames + spec.startup >= crate::tuning::breed_under_most();
        if (flat <= spec.reach && bearing.abs() <= MOST_TURN) || late {
            self.last = Some(k);
            self.thrown[k] += 1;
            self.rest_until = now + super::strike::frames(&spec);
            return Choice::Strike {
                index: k,
                bearing,
                distance: flat.max(Fx::ONE),
            };
        }
        let turn = if bearing.abs() < fx(1, 64) {
            Fx::ZERO
        } else if bearing > Fx::ZERO {
            Fx::ONE
        } else {
            Fx::ONE.neg()
        };
        Choice::Go {
            share: Fx::ZERO,
            turn,
        }
    }

    fn commit(&mut self, me: &Actor, k: usize, rel: V3, bearing: Fx, now: i32) -> Choice {
        let Some((spec, motion)) = me.kit[k] else {
            return Choice::Hold;
        };
        // **The spitter leads a walker**: its shot sweeps out along a line for
        // its active frames, so it is aimed where the target will be when the
        // bolt reaches them, not where they were.
        let (rel, bearing) = match self.led(me, now, &spec, &motion, rel) {
            Some(rel) => (rel, atan2_turns(rel.z, rel.x)),
            None => (rel, bearing),
        };
        let lane = self.readings[k].map(|r| r.lane).unwrap_or(Lane::Front);
        let bearing = if spec.kind == MoveKind::Rush {
            self.rush_line(me, now, &spec)
                .map_or(bearing, |line| atan2_turns(line.z, line.x))
        } else {
            bearing
        };
        // Aimed with the part that hits: a rear move turns its rear to it.
        let aim = match lane {
            // A side lane covers both flanks, but only one foot lifts.
            // Commit it toward the remembered target before the tell.
            Lane::Side if spec.kind == MoveKind::Stomp => self.hoof_turn(bearing),
            // The folded knees start forward under the ribs, but
            // the hind feet swing toward the tail.
            _ if spec.kind == MoveKind::BackKick && super::homes::is_first_quarry(&me.genome) => {
                wrap_half(bearing.sub(fx(1, 2)))
            }
            Lane::Rear => wrap_half(bearing.sub(fx(1, 2))),
            Lane::Front | Lane::Above => bearing,
            _ => Fx::ZERO,
        };
        self.last = Some(k);
        self.thrown[k] += 1;
        // A beat between moves, which aggression shortens.
        let aggression = me.genome.sliders.aggression.add(self.fury).min(Fx::ONE);
        let pause = Fx::from_int(crate::tuning::breed_pause())
            .mul(Fx::ONE.sub(aggression))
            .to_int();
        let breath = if super::homes::is_first_quarry(&me.genome)
            && !matches!(spec.kind, MoveKind::Charge | MoveKind::Shake)
        {
            tuning::first_breath()
        } else {
            0
        };
        self.rest_until = now + super::strike::frames(&spec) + pause + self.spent + breath;
        Choice::Strike {
            index: k,
            bearing: aim,
            distance: V3::new(rel.x, Fx::ZERO, rel.z).len(),
        }
    }

    /// Do what it decided.
    pub fn act(choice: Choice, me: &mut Actor) {
        match choice {
            Choice::Hold => {}
            Choice::Strike {
                index,
                bearing,
                distance,
            } => {
                me.strike_at(index, bearing, distance);
            }
            Choice::Go { share, turn } => me.go(share, turn),
            Choice::Settle { share, turn } => {
                me.go(share, turn);
                me.settling = true;
            }
            Choice::Stand => me.stand(),
        }
    }
}

/// **How many glances a lean brain keeps** (the world's mode of the same
/// brain, [`Brain::lean`]): with the glance gap raised to
/// `ceil(HUMAN_REACTION_FRAMES / (LEAN - 1))` the newest of them that is a
/// reaction old is always one still in the ring.
pub const LEAN: usize = 3;

/// One glance, as the snapshot holds it: sixteen bytes. Positions are
/// centimetres off an origin the caller names (the creature's home), the
/// frame its low sixteen bits.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Seen {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub vx: i16,
    pub vz: i16,
    pub frame: u16,
    /// Its size, in 1/1024 m.
    pub size: u16,
    /// Bit 0 fallen, 1 lit, 2 crouched; bit 7 a glance is here at all.
    pub flags: u8,
}

/// **What a brain is, as state**: what a lean brain carries from one frame to
/// the next, and nothing it can work out again from its body ([`Brain::new`]
/// reads the kit; the mind, length, eye and reach follow from the genome).
/// Its variety (`thrown`) is not kept: nothing decides by it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Lean {
    /// Oldest first.
    pub seen: [Seen; LEAN],
    pub rng: [u32; 2],
    /// The kit index it threw last, or [`Lean::NO_MOVE`].
    pub last: u8,
    /// Frames it still rests.
    pub rest: u16,
    /// Bit 0: a guard going home. Bit 1: an ambusher that has sprung. Bit 2:
    /// struck, and not yet looked round. Bit 3: roused by a blow. Bits 4 to
    /// 7: which way round a rock it is going ([`super::girth::Round`]).
    pub flags: u8,
    /// The first hunt's animal only: bits 0 to 5, its health as it stood when
    /// its last move was over (31sts of its whole); bit 7, roused, and owes
    /// its answer; bit 6, answering ([`Brain::rouse`]). Nought for every other.
    pub base: u8,
    /// How its chase is going ([`crate::pursuit`]): nought for none.
    pub pursuit: Pursuit,
}

impl Lean {
    pub const NO_MOVE: u8 = u8::MAX;

    /// **Roused, and standing through it**: from the first frame of its Shake
    /// until its answer is over, blows hurt it and do not stop it
    /// ([`Brain::rouse`]). Nought for every creature but the first hunt's.
    pub fn steady(&self) -> bool {
        self.base & 0xC0 != 0
    }

    /// A blow since the last look round.
    pub(super) fn just_struck(&self) -> bool {
        self.flags & 4 != 0
    }

    /// **It has been struck**, and knows it: it looks round for who did it
    /// ([`Brain::notice`]) and is roused, and if it had given a chase up and
    /// was ignoring the fighter it no longer is.
    pub fn strike(&mut self) {
        self.flags |= 0b1100;
        if self.pursuit.cooling() {
            self.pursuit = Pursuit::NONE;
        }
    }
}

fn cm_of(v: Fx) -> i16 {
    (v.raw() as i64 * 100 / 65536).clamp(i16::MIN as i64, i16::MAX as i64) as i16
}

fn from_cm(c: i16) -> Fx {
    Fx::from_raw((c as i64 * 65536 / 100) as i32)
}

impl Brain {
    /// **The lake's beast, with nobody in deep water to go for, forgets him**:
    /// no glance, no chase, at once. Its memory is for a swimmer it cannot
    /// see for a moment, not one who has waded out: it turns back to its loop
    /// rather than strike at the shore.
    pub fn lose_track(&mut self) {
        self.glances = [None; MEMORY];
        self.next = 0;
        self.pursuit = Pursuit::NONE;
    }

    /// **The same brain in the world's mode**: a ring of [`LEAN`] glances and
    /// a gap between them long enough to reach back a reaction.
    pub fn lean(mut self) -> Brain {
        self.span = LEAN;
        self.glances = [None; MEMORY];
        self.next = 0;
        self
    }

    /// Its state, as the snapshot keeps it, at frame `now`; glances are kept
    /// as centimetres off `origin`.
    pub fn keep(&self, now: i32, origin: V3) -> Lean {
        let mut ring: [(i32, Glance); LEAN] = [(
            0,
            Glance {
                at: V3::ZERO,
                velocity: V3::ZERO,
                frame: 0,
                look: Look::NONE,
            },
        ); LEAN];
        let mut n = 0;
        // Oldest first: from where it writes next, round the ring.
        for k in 0..self.span {
            let slot = (self.next + k) % self.span;
            if let Some(g) = self.glances[slot]
                && now - g.frame < 0x7FFF
            {
                ring[n] = (g.frame, g);
                n += 1;
            }
        }
        let mut seen = [Seen::default(); LEAN];
        for (out, (_, g)) in seen.iter_mut().zip(ring.iter()).take(n) {
            let rel = g.at.sub(origin);
            let size = (g.look.size.raw() >> 6).clamp(0, u16::MAX as i32) as u16;
            *out = Seen {
                x: cm_of(rel.x),
                y: cm_of(rel.y),
                z: cm_of(rel.z),
                vx: g.velocity.x.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16,
                vz: g.velocity.z.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16,
                frame: g.frame as u16,
                size,
                flags: 0x80
                    | g.look.fallen as u8
                    | (g.look.lit as u8) << 1
                    | (g.look.crouched as u8) << 2,
            };
        }
        Lean {
            seen,
            rng: [self.rng.0 as u32, (self.rng.0 >> 32) as u32],
            last: self.last.map_or(Lean::NO_MOVE, |k| k as u8),
            rest: (self.rest_until - now).clamp(0, u16::MAX as i32) as u16,
            flags: self.returning as u8
                | (self.sprung as u8) << 1
                | (self.struck as u8) << 2
                | (self.roused as u8) << 3
                | self.round.bits() << 4,
            base: self.base,
            pursuit: self.pursuit,
        }
    }

    /// Take a state back, at frame `now`. `home` is where a den guard's
    /// home is (`None` for one that has none).
    pub fn resume(&mut self, l: &Lean, now: i32, origin: V3, home: Option<V3>) {
        self.glances = [None; MEMORY];
        let mut n = 0;
        let mut newest = i32::MIN / 2;
        for s in l.seen.iter().filter(|s| s.flags & 0x80 != 0) {
            let frame = now - (now.wrapping_sub(s.frame as i32) & 0xFFFF);
            newest = newest.max(frame);
            self.glances[n] = Some(Glance {
                at: origin.add(V3::new(from_cm(s.x), from_cm(s.y), from_cm(s.z))),
                velocity: V3::new(
                    Fx::from_raw(s.vx as i32),
                    Fx::ZERO,
                    Fx::from_raw(s.vz as i32),
                ),
                frame,
                look: Look {
                    size: Fx::from_raw((s.size as i32) << 6),
                    fallen: s.flags & 1 != 0,
                    lit: s.flags & 2 != 0,
                    crouched: s.flags & 4 != 0,
                },
            });
            n += 1;
        }
        self.span = LEAN;
        self.next = n % LEAN;
        self.last_glance = newest;
        self.rng = Rng(l.rng[0] as u64 | (l.rng[1] as u64) << 32);
        self.last = (l.last != Lean::NO_MOVE).then_some(l.last as usize);
        self.rest_until = now + l.rest as i32;
        self.returning = l.flags & 1 != 0;
        self.sprung = l.flags & 2 != 0;
        self.struck = l.flags & 4 != 0;
        self.roused = l.flags & 8 != 0;
        self.base = l.base;
        self.round = super::girth::Round::of(l.flags >> 4);
        self.bound = None;
        self.fury = Fx::ZERO;
        self.pursuit = l.pursuit;
        self.anchor = Some(origin);
        self.home = home;
        self.thrown = [0; build::MAX_MOVES];
    }

    /// **Its chases are measured from here** and it goes back here, whatever
    /// point its glances are kept against ([`Brain::resume`]): an animal of a
    /// scene has no fixed home (`crate::shelf::open::run`).
    pub fn anchor_at(&mut self, at: V3) {
        self.anchor = Some(at);
    }

    /// **Something has it**: it has been struck and has not calmed, or it is
    /// in a chase.
    pub fn engaged(&self) -> bool {
        self.struck || self.roused || self.pursuit.chasing()
    }

    /// Whether it has given a chase up and is not to take another yet.
    pub fn cooling(&self) -> bool {
        self.pursuit.cooling()
    }
}

/// A direction in the floor plane, as a unit pair: dead ahead if there is
/// none to give.
fn flat_unit(x: Fx, z: Fx) -> (Fx, Fx) {
    let len = V3::new(x, Fx::ZERO, z).len();
    if len < fx(1, 100) {
        (Fx::ONE, Fx::ZERO)
    } else {
        (x.div(len), z.div(len))
    }
}
