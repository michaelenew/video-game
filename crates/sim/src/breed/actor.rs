//! A creature stepped through time: where it stands, which way it faces,
//! what it is doing, and its body this frame.
//!
//! The motion modules say what a body looks like at a moment; this is the
//! part that **moves it through the world**. A walk carries it at its
//! gait's speed and turns it no faster than its size allows -- a giant
//! turns slowly, which is what makes getting round to its side an answer.
//! A move plays its frames from where and how the actor stood when it
//! started; when it ends, the actor is **where the move carried it**,
//! facing the way it ended, so a charge leaves it forty metres on and a
//! tail sweep turned round.
//!
//! The body is **cached**: it is rebuilt only when the drive changes, so a
//! creature standing still or holding a pose costs nothing to draw again.
//! Nothing here allocates: an actor is a value, its kit an array.

use super::build::{self, Body, MoveKind, MoveSpec, proportions};
use super::drive::Drive;
use super::locomotion::{self, FPS, Gait};
use super::organ;
use super::place::Place;
use super::posture::{self, Posture};
use super::senses::Subject;
use super::strike::{self, Hit, Motion};
use super::{Genome, fx};
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;

/// What the actor is doing.
#[derive(Clone, Copy, Debug)]
pub enum Act {
    Stand,
    /// Moving at a gait, turning by a share of its turn rate (`-1` to `1`,
    /// toward `+z` positive).
    Go {
        gait: Gait,
        phase: Fx,
        turn: Fx,
    },
    /// Under the floor, travelling the way it faces and turning by a share
    /// of its rate, for `frames` so far. It cannot be hit; the ground
    /// churns over it; it has to come up within
    /// [`crate::tuning::breed_under_most`].
    Under {
        frames: i32,
        turn: Fx,
    },
    /// Playing a move of its kit, turned to where it was aimed: `bearing`
    /// turns off its facing, and `distance` metres ahead for a throw.
    Strike {
        index: usize,
        frame: i32,
        bearing: Fx,
        distance: Fx,
    },
}

/// How far a climber that has come off its wall falls in a frame, metres
/// (fifteen a second).
const LETS_GO: Fx = Fx::ratio(1, 4);

/// Churning ground: where a body under the floor is, or is coming up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mark {
    pub at: V3,
    pub radius: Fx,
    /// It is coming up here: an eruption's windup.
    pub rising: bool,
    /// **How high the ground swells over it**, metres (generator A5): the
    /// public cue a burrower gives. A body travelling under pushes the floor
    /// up in a low ridge as it goes; coming up, the swell grows through the
    /// whole windup to the height of the column it bursts out as. Nothing
    /// here draws it: `look` and the game read the cue.
    pub swell: Fx,
}

/// What a body is standing, hanging or climbing on (generator A4). Its own
/// frame turns with it: on a roof it is upside down, on a wall its back is
/// to the wall and its head is up it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Floor,
    /// A wall, `normal` flat and unit, pointing out of it into the room.
    Wall {
        normal: V3,
    },
    Roof,
}

#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub genome: Genome,
    pub posture: Posture,
    /// Where it stands, on the floor, in the world.
    pub at: V3,
    /// Which way it faces, turns from `+x` toward `+z`.
    pub facing: Fx,
    pub act: Act,
    /// Its moves, with their motions, as the kit fills them.
    pub kit: [Option<(MoveSpec, Motion)>; build::MAX_MOVES],
    pub kit_len: usize,
    /// Its travel last frame, metres: what somebody glancing at it sees.
    pub velocity: V3,
    /// What its plan can do ([`super::plan::assess`]), read once.
    pub caps: super::plan::Caps,
    /// How wide it is along itself, for what is solid ([`super::girth`]):
    /// read once, off its body at rest.
    pub girth: super::girth::Girth,
    /// This step is the last of its way to where it lies
    /// (`brain::Choice::Settle`), which no rock stops: for one step.
    pub settling: bool,
    /// **The floor dropped away under it this step** (`settle`): where its
    /// body went over the edge (flat) and the height it left from. Scratch,
    /// read by the pool the frame it is set ([`super::world`]), which turns a
    /// body that may fall into a thrown one ([`super::world::THROWN`]); for a
    /// body that may not, `at.y` is glued to the floor below as it always was.
    pub fell: Option<V3>,
    /// **The pool says this body may fall** (scratch, loaded each frame by
    /// [`super::world`]): not a herd's, the quarry's, the first hunt's, a
    /// swarm's or the run's. Whether it does is [`Actor::lunging`]'s to say.
    pub may_fall: bool,
    /// **This move has hit a fighter** (scratch, loaded each frame from
    /// [`super::world::Live::struck`], the move's own hit record): a lunge
    /// that connected does not go over an edge, it stops at the lip
    /// ([`Actor::stop_at_the_lip`]).
    pub connected: bool,
    /// What it is on (a clinger's): the floor, a wall, or the roof.
    pub surface: Surface,
    /// It is swimming this frame: a swimmer's gait. For a body that lives
    /// only in water, any water; for the rest, water enough to swim in
    /// ([`crate::water::draught`]), kept down to half of that so the gait
    /// does not flicker at the edge.
    pub in_water: bool,
    /// It is the lake's beast ([`super::homes::BEAST`]): set once, as it is
    /// built, and never changed. It swims at a swimmer's pace, cruises with
    /// its back showing, and **never leaves the water** as an amphibian does.
    pub beast: bool,
    /// **How much faster it runs while it chases**, for a crossing hunter
    /// ([`super::homes::ROUTE`]): set once as it is built; `hurrying` is the
    /// scratch that says a chase is on, set from the record before the gait.
    pub pace: Fx,
    /// A chase is on, so [`Actor::pace`] applies.
    pub hurrying: bool,
    /// What it is about, for how deep it swims. **Scratch**: set from the
    /// brain's stored state each frame ([`Actor::attend`]), never state.
    pub about: About,
    /// A ball's roll, metres a frame: where the slope is carrying it.
    pub roll: V3,
    /// Frames it has been stepped: the clock a lure's glow dangles on, kept
    /// here so it is the actor's own and never the renderer's.
    pub age: i32,
    /// Frames spent feeding at this stop. Zero while alert or moving.
    pub(super) feeding: i16,
    cache: Option<(Drive, Body)>,
    /// How many times the body has been built, for the cache's test.
    pub builds: u32,
}

/// What a swimmer's depth follows.
#[derive(Clone, Copy, Debug, Default)]
pub struct About {
    /// Where it believes what it is after, or wary of, is.
    pub quarry: Option<V3>,
    /// A chase is on.
    pub chasing: bool,
    /// It is hurt.
    pub hurt: bool,
}

/// `v` turned by `yaw` turns about the vertical, toward `+z`.
pub fn spin(v: V3, yaw: Fx) -> V3 {
    let (c, s) = (cos_turns(yaw), sin_turns(yaw));
    V3::new(v.x.mul(c).sub(v.z.mul(s)), v.y, v.x.mul(s).add(v.z.mul(c)))
}

/// A turn wrapped into `-1/2..1/2`.
pub fn wrap_half(t: Fx) -> Fx {
    let w = t.sub(Fx::from_int(t.add(fx(1, 2)).to_int()));
    let w = if w < fx(-1, 2) { w.add(Fx::ONE) } else { w };
    if w >= fx(1, 2) { w.sub(Fx::ONE) } else { w }
}

/// A vector in a body's own frame as the world has it, for the surface it
/// is on: turned by its facing on the floor; rolled over, on the roof, so
/// that its up is down; and on a wall with its back to the wall and its
/// head up it. `yaw` is turned over its facing, as a move's is.
pub fn dir_of(surface: Surface, facing: Fx, p: V3, yaw: Fx) -> V3 {
    match surface {
        Surface::Floor => spin(p, facing.add(yaw)),
        Surface::Roof => spin(V3::new(p.x, p.y.neg(), p.z.neg()), facing.add(yaw)),
        Surface::Wall { normal } => {
            let (x, y, z) = (
                V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO),
                normal,
                V3::new(normal.z, Fx::ZERO, normal.x.neg()),
            );
            x.scale(p.x).add(y.scale(p.y)).add(z.scale(p.z))
        }
    }
}

/// The inverse of [`dir_of`] without the yaw: a world vector in the body's
/// frame.
pub fn own_of(surface: Surface, facing: Fx, d: V3) -> V3 {
    match surface {
        Surface::Floor => spin(d, facing.neg()),
        Surface::Roof => {
            let q = spin(d, facing.neg());
            V3::new(q.x, q.y.neg(), q.z.neg())
        }
        Surface::Wall { normal } => {
            let z = V3::new(normal.z, Fx::ZERO, normal.x.neg());
            V3::new(
                d.y,
                d.x.mul(normal.x).add(d.z.mul(normal.z)),
                d.x.mul(z.x).add(d.z.mul(z.z)),
            )
        }
    }
}

impl Actor {
    pub fn new(genome: &Genome, at: V3, facing: Fx) -> Actor {
        let q = posture::posture(genome);
        let (kit, kit_len) = strike::kit(genome, &q);
        Actor {
            genome: *genome,
            posture: q,
            at,
            facing,
            act: Act::Stand,
            kit,
            kit_len,
            velocity: V3::ZERO,
            caps: super::plan::assess(genome).caps,
            girth: {
                let girth = super::girth::Girth::of(&build::body_in(genome, &q));
                // Legs splayed to the sides are what go into a face walked by.
                if genome.stance == super::Stance::Lowslung {
                    girth
                } else {
                    girth.upright_legs()
                }
            },
            settling: false,
            fell: None,
            may_fall: false,
            connected: false,
            surface: Surface::Floor,
            in_water: false,
            beast: false,
            pace: Fx::ONE,
            hurrying: false,
            about: About::default(),
            roll: V3::ZERO,
            age: 0,
            feeding: 0,
            cache: None,
            builds: 0,
        }
    }

    /// How fast it can turn, in turns a frame: slower as the square root
    /// of its length ([`crate::tuning::breed_turn`]), quicker for a quick
    /// one.
    pub fn turn_rate(&self) -> Fx {
        let len = proportions(&self.genome).len.max(fx(1, 2));
        let per_second = crate::tuning::breed_turn()
            .div(len.sqrt())
            .mul(fx(1, 2).add(self.genome.sliders.speed));
        let per_second = if super::homes::is_first_quarry(&self.genome) {
            per_second.mul(crate::tuning::first_turn())
        } else {
            per_second
        };
        per_second.div(Fx::from_int(FPS))
    }

    /// How tall it stands, metres: what another creature's senses take of
    /// it, and what the water is measured against.
    pub fn height(&self) -> Fx {
        self.posture.root.add(proportions(&self.genome).half_h)
    }

    /// Tell it what it is about, before it steps: where its brain believes
    /// its quarry is, whether a chase is on, and whether it is hurt.
    pub fn attend(&mut self, quarry: Option<V3>, chasing: bool, hurt: bool) {
        self.about = About {
            quarry,
            chasing,
            hurt,
        };
    }

    /// Is its quarry close enough to be struck at: within its longest move
    /// and two of its lengths, on the flat.
    fn near_quarry(&self) -> Option<V3> {
        let q = self.about.quarry.filter(|_| self.about.chasing)?;
        let longest = self.kit[..self.kit_len]
            .iter()
            .flatten()
            .filter(|(spec, _)| spec.damage > 0)
            .fold(Fx::ZERO, |far, (spec, _)| far.max(spec.reach));
        let len = proportions(&self.genome).len;
        let within = longest.add(len).add(len);
        (crate::math::wide_flat_dist(self.at, q) <= within).then_some(q)
    }

    /// The height of its feet for a blow at `quarry`, or at nobody: its
    /// prey's, no higher than breaking the surface and no lower than the bed.
    fn strike_height(&self, to: &crate::water::Depths, bed: Fx, quarry: Option<V3>) -> Fx {
        quarry.map_or(to.top, |q| q.y.min(to.top).max(bed))
    }

    /// **How deep it wants to be**, as the height of its feet, in water with
    /// this surface and bed. Resting and roaming, dived; chasing, lurking just
    /// under the surface; with its quarry near, at the quarry's depth; hurt, or
    /// wary of somebody and not chasing, dived and up once every
    /// `breed_up_every` frames for `breed_up_for` (the rise not counted). In
    /// water too shallow to cover it, on the bed.
    pub fn depth_wanted(&self, surface: Fx, bed: Fx) -> Fx {
        let Some(to) = crate::water::depths(surface, bed, self.height()) else {
            return bed;
        };
        if let Some(q) = self.near_quarry() {
            return self.strike_height(&to, bed, Some(q));
        }
        let wary = self.about.quarry.is_some()
            && !self.about.chasing
            && self.genome.mind.fear != super::Fear::Fight;
        if self.about.hurt || wary {
            let pace = crate::tuning::water_buoy().mul(crate::DT).max(fx(1, 256));
            let rise = to.top.sub(to.deep).div(pace).to_int() + 1;
            let every = crate::tuning::breed_up_every().max(1);
            let up = self.age.rem_euclid(every) < rise + crate::tuning::breed_up_for();
            return if up { to.top } else { to.deep };
        }
        if self.about.chasing {
            to.under
        } else if self.beast {
            // Its back shows as it cruises: that is how it is seen.
            to.top
        } else {
            to.deep
        }
    }

    /// Is it in the middle of a blow, or of the windup to one? Its depth is
    /// held: the tell is seen where the blow comes from.
    fn holding_depth(&self) -> bool {
        matches!(self.striking(), Some((spec, frame, _))
            if spec.damage > 0 && frame < spec.startup + spec.active)
    }

    /// **May the blow it has just been told to throw begin here?** A swimmer
    /// in water deep enough to dive comes up (or goes down) to the blow's
    /// depth first, and never during the windup. What comes up from under the
    /// floor or drops from a roof, and what hurts nobody, is not asked.
    fn at_strike_depth(&self, place: &dyn Place) -> bool {
        let Some((spec, _, _)) = self.striking() else {
            return true;
        };
        if !self.caps.swims
            || self.surface != Surface::Floor
            || spec.damage <= 0
            || matches!(spec.kind, MoveKind::Erupt | MoveKind::Drop)
        {
            return true;
        }
        let Some((surface, bed)) = place.water_column(self.at) else {
            return true;
        };
        let Some(to) = crate::water::depths(surface, bed, self.height()) else {
            return true;
        };
        if bed > surface.add(crate::tuning::water_climb_out()) {
            return true;
        }
        let want = self.strike_height(&to, bed, self.about.quarry);
        self.at.y.sub(want).abs() <= crate::tuning::breed_dive_cover().mul(fx(1, 2))
    }

    /// How far under the surface its back is here, metres (less than nought
    /// showing); `None` out of water.
    pub fn back_under(&self, place: &dyn Place) -> Option<Fx> {
        let (surface, bed) = place.water_column(self.at)?;
        (bed < surface).then(|| surface.sub(self.at.y.add(self.height())))
    }

    /// Whether it is free to be told something new.
    pub fn idle(&self) -> bool {
        matches!(self.act, Act::Stand | Act::Go { .. })
    }

    /// Stand still.
    pub fn stand(&mut self) {
        if self.idle() {
            self.act = Act::Stand;
        }
    }

    /// Move at `share` of its top speed, turning by `turn` of its rate.
    /// Under the floor it only steers.
    pub fn go(&mut self, share: Fx, turn: Fx) {
        let turn = turn.max(Fx::ONE.neg()).min(Fx::ONE);
        if let Act::Under { frames, .. } = self.act {
            self.act = Act::Under { frames, turn };
            return;
        }
        if !self.idle() {
            return;
        }
        let gait = self.gait_for(share);
        let phase = match self.act {
            Act::Go { phase, .. } => phase,
            _ => Fx::ZERO,
        };
        self.act = Act::Go { gait, phase, turn };
    }

    /// **The gait it would go at** `share` of its top speed where it is: a
    /// swimmer's in water, slowed on a wall or a roof. What [`Actor::go`]
    /// sets, and what a creature kept as a share is given back.
    pub fn gait_for(&self, share: Fx) -> Gait {
        let gait = if self.in_water && self.genome.form.medium != super::Medium::Land {
            locomotion::swimming(&self.genome, &self.posture, share, self.beast)
        } else {
            locomotion::at(&self.genome, &self.posture, share)
        };
        // On a wall or a roof it goes at its own pace.
        if self.surface == Surface::Floor {
            if self.hurrying && self.pace > Fx::ONE {
                gait.slowed(self.pace)
            } else {
                gait
            }
        } else {
            gait.slowed(crate::tuning::breed_cling_speed())
        }
    }

    /// Start move `index` of its kit, aimed at `bearing` turns off its
    /// facing (as far as a windup turns; see [`strike::toward`]).
    pub fn strike(&mut self, index: usize, bearing: Fx) -> bool {
        self.strike_at(index, bearing, Fx::ZERO)
    }

    /// [`Actor::strike`], a thrown move aimed to come down `distance`
    /// metres ahead.
    pub fn strike_at(&mut self, index: usize, bearing: Fx, distance: Fx) -> bool {
        if index >= self.kit_len {
            return false;
        }
        let Some((spec, _)) = self.kit[index] else {
            return false;
        };
        // Under, the only move is up; above, there is no coming up.
        let under = self.under();
        let allowed = match spec.kind {
            MoveKind::Erupt => under,
            // From the roof or a wall, or nowhere.
            MoveKind::Drop => self.idle() && (self.on_roof() || self.on_wall()),
            _ => self.idle(),
        };
        if !allowed {
            return false;
        }
        self.act = Act::Strike {
            index,
            frame: 0,
            bearing: wrap_half(bearing),
            distance,
        };
        true
    }

    /// Whether it is under the floor, travelling there.
    pub fn under(&self) -> bool {
        matches!(self.act, Act::Under { .. })
    }

    /// Whether anything can hit it: not under, not once a burrow has
    /// taken it down, and not until an eruption breaks the floor.
    pub fn exposed(&self) -> bool {
        match self.striking() {
            Some((spec, frame, _)) => match spec.kind {
                MoveKind::Burrow => frame < spec.startup,
                MoveKind::Erupt => frame >= spec.startup,
                _ => true,
            },
            None => !self.under(),
        }
    }

    /// The churning ground over a body that is under: where it is, and
    /// how wide. Through an eruption's windup, where it will come up --
    /// the floor marker that is its tell (bestiary §1.4) -- with `rising`.
    pub fn mark(&self) -> Option<Mark> {
        let len = proportions(&self.genome).len;
        if let Some((spec, frame, m)) = self.striking()
            && spec.kind == MoveKind::Erupt
            && frame < spec.startup + spec.active
        {
            let up = spin(V3::new(m.struck.surge, Fx::ZERO, Fx::ZERO), m.struck.yaw);
            // The swell grows through the whole windup, from the ridge it
            // travelled under to the column it comes up as.
            let radius = strike::mark_radius(len);
            let grown = Fx::ratio(frame.min(spec.startup), spec.startup.max(1));
            return Some(Mark {
                at: self.to_world(up),
                radius,
                rising: true,
                swell: radius.mul(fx(1, 6).add(grown.mul(fx(1, 3)))),
            });
        }
        // A slab is coming up: the floor ahead churns through the whole
        // windup and the strike, as an eruption's does (generator C3).
        if let Some((spec, frame, m)) = self.striking()
            && spec.kind == MoveKind::Conjure
            && self.genome.organ.magic == super::Magic::Stone
            && frame < spec.startup + spec.active
        {
            let radius = strike::mark_radius(len);
            let grown = Fx::ratio(frame.min(spec.startup), spec.startup.max(1));
            return Some(Mark {
                at: self.to_world(strike::slab_at(&m, &spec, m.struck.yaw)),
                radius,
                rising: true,
                swell: radius.mul(fx(1, 6).add(grown.mul(fx(1, 3)))),
            });
        }
        if self.under() {
            let radius = strike::mark_radius(len).mul(fx(1, 2));
            return Some(Mark {
                at: self.at,
                radius,
                rising: false,
                swell: radius.mul(fx(1, 3)),
            });
        }
        None
    }

    /// The move it is playing and how far in, if it is.
    pub fn striking(&self) -> Option<(MoveSpec, i32, Motion)> {
        match self.act {
            Act::Strike {
                index,
                frame,
                bearing,
                distance,
            } => self.kit[index].map(|(spec, m)| {
                (
                    spec,
                    frame,
                    strike::aimed_for(&self.genome, &m, bearing, distance),
                )
            }),
            _ => None,
        }
    }

    /// One frame on.
    pub fn step(&mut self) {
        self.age += 1;
        let before = self.root();
        let rate = self.turn_rate();
        match &mut self.act {
            Act::Stand => {}
            Act::Under { frames, turn } => {
                *frames += 1;
                self.facing = wrap_half(self.facing.add(turn.mul(rate)));
                let ahead = spin(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), self.facing);
                let speed = locomotion::at(&self.genome, &self.posture, Fx::ONE)
                    .speed
                    .mul(crate::tuning::breed_under_speed());
                self.at = self.at.add(ahead.scale(speed.div(Fx::from_int(FPS))));
                // Under for as long as it may be, and no longer: up where
                // it is.
                if *frames >= crate::tuning::breed_under_most()
                    && let Some(k) = self.kind_at(MoveKind::Erupt)
                {
                    self.strike_at(k, Fx::ZERO, Fx::ONE);
                }
            }
            Act::Go { gait, phase, turn } => {
                self.facing = wrap_half(self.facing.add(turn.mul(rate)));
                let ahead = dir_of(
                    self.surface,
                    self.facing,
                    V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                    Fx::ZERO,
                );
                self.at = self.at.add(ahead.scale(gait.speed.div(Fx::from_int(FPS))));
                let cycle = Fx::from_int(gait.cycle.max(1));
                let next = phase.add(Fx::ONE.div(cycle));
                *phase = if next >= Fx::ONE {
                    next.sub(Fx::ONE)
                } else {
                    next
                };
            }
            Act::Strike {
                index,
                frame,
                bearing,
                distance,
            } => {
                let entry = self.kit[*index];
                *frame += 1;
                // A burrow ends under the floor, not back on it.
                if let Some((spec, _)) = entry
                    && spec.kind == MoveKind::Burrow
                    && *frame >= spec.startup + spec.active
                {
                    self.act = Act::Under {
                        frames: 0,
                        turn: Fx::ZERO,
                    };
                } else if let Some((spec, m)) = entry
                    && *frame >= strike::frames(&spec)
                {
                    // Where the move carried it, facing the way it ended.
                    let end = strike::aimed_for(&self.genome, &m, *bearing, *distance).struck;
                    let carried = dir_of(
                        self.surface,
                        self.facing,
                        V3::new(end.surge, Fx::ZERO, Fx::ZERO),
                        end.yaw,
                    );
                    self.at = self.at.add(carried);
                    self.facing = wrap_half(self.facing.add(end.yaw));
                    self.act = Act::Stand;
                }
            }
        }
        // What somebody glancing at it sees move: its root, which a move
        // carries before it is committed.
        self.velocity = self.root().sub(before);
    }

    /// **Which way it has come round by now**: its facing, and as much of the
    /// turn the move in hand will leave it with as of the move has gone. It
    /// reaches the new facing on the frame the move hands it over, and goes
    /// there evenly: what a swarm's cloud turns by.
    pub(super) fn swung(&self) -> Fx {
        match self.striking() {
            Some((spec, frame, motion)) => {
                let share = Fx::ratio(frame, strike::frames(&spec).max(1)).min(Fx::ONE);
                wrap_half(self.facing.add(motion.struck.yaw.mul(share)))
            }
            None => self.facing,
        }
    }

    /// **Where the move in hand will have carried it**, from where it began,
    /// and how much that way counts for a cloud now: coming in over its
    /// windup, whole while it goes, and out over its recovery.
    pub(super) fn carries(&self) -> Option<(V3, V3, Fx)> {
        let (spec, frame, motion) = self.striking()?;
        let end = motion.struck;
        if end.surge == Fx::ZERO {
            return None;
        }
        let to = self.at.add(dir_of(
            self.surface,
            self.facing,
            V3::new(end.surge, Fx::ZERO, Fx::ZERO),
            end.yaw,
        ));
        let in_by = spec.startup - spec.startup / 3;
        let out_over = spec.recovery - spec.recovery / 4;
        let coming = Fx::ratio(frame, in_by.max(1)).min(Fx::ONE);
        let going = Fx::ratio(strike::frames(&spec) - frame, out_over.max(1)).min(Fx::ONE);
        let share = crate::math::smoothstep(coming.min(going).max(Fx::ZERO));
        Some((self.at, to, share))
    }

    /// Where its root is over the floor, in the world, counting a move's
    /// travel so far.
    pub fn root(&self) -> V3 {
        let d = self.drive();
        self.at.add(dir_of(
            self.surface,
            self.facing,
            V3::new(d.surge, Fx::ZERO, Fx::ZERO),
            d.yaw,
        ))
    }

    /// **Whether a move is carrying it**: in a committed move whose travel is
    /// at least half its own length (a Charge, a Rush, a Pounce, a Leap, a
    /// Plough, a Lunge: read off the move table's `surge`, not a list). A
    /// burrow, an eruption, a drop from the roof and a blink are not a body
    /// being carried over the ground.
    pub fn lunging(&self) -> bool {
        if !matches!(self.act, Act::Strike { .. }) {
            return false;
        }
        self.striking().is_some_and(|(spec, _, m)| {
            !matches!(
                spec.kind,
                MoveKind::Burrow | MoveKind::Erupt | MoveKind::Drop | MoveKind::Conjure
            ) && m.struck.surge >= proportions(&self.genome).len.mul(fx(1, 2))
        })
    }

    /// **A lunge that hit somebody stops at the lip** (2027-01-02, the
    /// coordinator's ruling: the dodge decides the fall). If the next frame of
    /// a connected lunge would put its posed root over ground more than
    /// `StepUp` below where it stands, it goes into its recovery here: the
    /// move's clock jumps to the end of its active beat and the surge it
    /// has reached becomes the move's whole travel, kept in the record as a
    /// **negative `distance`** (`strike::aimed`), so the body holds this
    /// point through its recovery and ends the move on it. No new byte, and
    /// a pure function of the record and the floor. On flat ground nothing
    /// is cut.
    fn stop_at_the_lip(&mut self, place: &dyn Place) {
        if !self.lunging() || self.surface != Surface::Floor {
            return;
        }
        let Act::Strike {
            index,
            frame,
            bearing,
            distance,
        } = self.act
        else {
            return;
        };
        let Some((spec, m)) = self.kit[index] else {
            return;
        };
        let m = strike::aimed_for(&self.genome, &m, bearing, distance);
        let root_at = |f: i32| {
            let d = strike::drive_at(&self.genome, &m, &spec, f);
            self.at.add(dir_of(
                self.surface,
                self.facing,
                V3::new(d.surge, Fx::ZERO, Fx::ZERO),
                d.yaw,
            ))
        };
        let next = root_at(frame + 1);
        if self.at.y.sub(place.floor(next)) <= crate::tuning::step_up() {
            return;
        }
        let surge = strike::drive_at(&self.genome, &m, &spec, frame).surge;
        // Not yet off its start: nothing to hold (and nought would read as
        // "no stop").
        if surge <= Fx::ZERO {
            return;
        }
        let over = spec.startup + spec.active;
        self.act = Act::Strike {
            index,
            frame: frame.max(over - 1),
            bearing,
            distance: surge.neg(),
        };
    }

    /// This frame's drive.
    pub fn drive(&self) -> Drive {
        match self.act {
            Act::Stand => {
                let mut d = locomotion::rest(&self.genome);
                if self.feeding > 0 {
                    // Lower the muzzle, crop a mouthful, then lift to chew.
                    // Drive the same jaw, neck and collar used in combat.
                    let t = i32::from(self.feeding) % 108;
                    let down = crate::math::smoothstep(fx(t.min(108 - t).min(32), 32));
                    let bite = sin_turns(fx(t, 27));
                    d.neck_reach = down.mul(fx(1, 12));
                    d.neck_pitch = down.mul(fx(-12, 100).add(bite.mul(fx(1, 100))));
                    d.neck_yaw = sin_turns(fx(t, 108)).mul(fx(1, 22));
                    d.jaw = down.mul(Fx::ONE.add(bite)).mul(fx(1, 5));
                }
                d
            }
            Act::Under { .. } => locomotion::rest(&self.genome)
                .plus(&strike::under_drive(&self.genome, &self.posture)),
            Act::Go { gait, phase, turn } => {
                locomotion::drive(&self.genome, &self.posture, &gait, phase, turn)
            }
            Act::Strike { .. } => match self.striking() {
                Some((spec, frame, motion)) => {
                    strike::drive_at(&self.genome, &motion, &spec, frame)
                }
                None => locomotion::rest(&self.genome),
            },
        }
    }

    /// This frame's body, in its own frame (`at` and `facing` put it in
    /// the world): rebuilt only when the drive has changed.
    pub fn body(&mut self) -> Body {
        let d = self.drive();
        if let Some((cached, body)) = &self.cache
            && *cached == d
        {
            return *body;
        }
        let body = build::body_driven(&self.genome, &self.posture, &d);
        self.builds += 1;
        self.cache = Some((d, body));
        body
    }

    /// The kit index of a move it has.
    pub fn kind_at(&self, kind: MoveKind) -> Option<usize> {
        (0..self.kit_len).find(|&k| self.kit[k].is_some_and(|(s, _)| s.kind == kind))
    }

    /// A point of its body in the world.
    pub fn to_world(&self, p: V3) -> V3 {
        self.at.add(dir_of(self.surface, self.facing, p, Fx::ZERO))
    }

    /// A point in the world in its own frame: ahead `+x`, its left `+z`.
    pub fn to_own(&self, p: V3) -> V3 {
        own_of(self.surface, self.facing, p.sub(self.at))
    }

    /// Whether it is curled into a ball: a [`MoveKind::Curl`] past its
    /// windup (generator A6). A public cue; what a ball takes of a blow is
    /// the game's to read from it.
    pub fn curled(&self) -> bool {
        matches!(self.striking(), Some((spec, frame, _))
            if spec.kind == MoveKind::Curl && frame >= spec.startup)
    }

    /// Whether it hangs from the roof.
    pub fn on_roof(&self) -> bool {
        self.surface == Surface::Roof
    }

    /// Whether it holds a wall.
    pub fn on_wall(&self) -> bool {
        matches!(self.surface, Surface::Wall { .. })
    }

    /// **Which part glows and how bright, now** (generator C1): the cue the
    /// renderer draws. A lit part burns at its gene; a lure dangles it,
    /// bright for [`crate::tuning::breed_lure_lit`] of its cycle and dim
    /// for the rest; a light gland brightens through its windup and
    /// flashes full on the strike. `None` for a creature with neither.
    pub fn glow(&self) -> Option<organ::GlowCue> {
        if let Some((spec, frame, _)) = self.striking()
            && spec.kind == MoveKind::Conjure
            && self.genome.organ.magic == super::Magic::Light
        {
            let rise = Fx::ratio(frame.min(spec.startup), spec.startup.max(1));
            let strike = frame >= spec.startup && frame < spec.startup + spec.active;
            return Some(organ::GlowCue {
                part: organ::expression(super::Magic::Light)?.organ,
                level: if strike { Fx::ONE } else { rise.mul(fx(1, 2)) },
            });
        }
        let o = &self.genome.organ;
        if !o.glows() {
            return None;
        }
        let level = if self.genome.mind.lure {
            let period = crate::tuning::breed_lure_every();
            let phase = Fx::ratio(self.age.rem_euclid(period), period);
            if phase < crate::tuning::breed_lure_lit() {
                o.glow
            } else {
                o.glow.mul(fx(1, 8))
            }
        } else {
            o.glow
        };
        Some(organ::GlowCue {
            part: "lamp",
            level,
        })
    }

    /// The lights it puts in the place it is in: its glow, round it as far
    /// as a lamp reaches at that brightness, and a drinking eye's dimming.
    pub fn lamps(&self) -> [Option<organ::Lamp>; 2] {
        let at = self.root();
        let reach = crate::tuning::breed_lamp();
        let light = self
            .glow()
            .filter(|c| c.level > Fx::ZERO)
            .map(|c| organ::Lamp {
                at,
                level: c.level,
                radius: reach.mul(c.level),
                drinks: false,
            });
        let dark = (self.genome.organ.magic == super::Magic::Dark).then(|| {
            // Always open, and wide through the cast: it drinks the light
            // round it at all times, and wider through the cast.
            let wide = matches!(self.striking(), Some((s, f, _))
                if s.kind == MoveKind::Conjure && f >= s.startup);
            organ::Lamp {
                at,
                level: crate::tuning::breed_drink(),
                radius: if wide {
                    reach.mul(crate::tuning::breed_drink_wide())
                } else {
                    reach
                },
                drinks: true,
            }
        });
        [light, dark]
    }

    /// What another creature's senses take of this one: where it is, and
    /// whether it is **lit** -- its glow burning bright enough to be a
    /// carried lamp ([`crate::tuning::breed_glow_bright`]), which a
    /// light-shy creature keeps from and eyes made for the dark are blinded
    /// by, and a curious one goes to.
    pub fn subject(&self) -> Subject {
        let mut s = Subject::standing(self.at, self.velocity);
        s.size = self.height();
        s.grounded = self.surface == Surface::Floor;
        s.lit = self
            .glow()
            .is_some_and(|c| c.level >= crate::tuning::breed_glow_bright());
        s
    }

    /// **What a kind of magic shows while it plays** (generator C3): where
    /// and how wide, and whether it has reached its strike yet. The slab's
    /// floor, the gust's ring, the shadow's veil.
    pub fn cast(&self) -> Option<organ::CastCue> {
        let (spec, frame, m) = self.striking()?;
        if spec.kind != MoveKind::Conjure || frame >= spec.startup + spec.active {
            return None;
        }
        let magic = self.genome.organ.magic;
        let len = proportions(&self.genome).len;
        let (at, radius) = match magic {
            super::Magic::Stone => (
                self.to_world(strike::slab_at(&m, &spec, m.struck.yaw)),
                strike::mark_radius(len),
            ),
            _ => (self.root(), spec.reach.max(len)),
        };
        Some(organ::CastCue {
            magic,
            at,
            radius,
            striking: frame >= spec.startup,
        })
    }

    /// **What a stone creature's move shows** while it plays: the floor mark
    /// and the slab (`breed::stone`). None for anything else.
    pub fn stone(&self, place: &dyn Place) -> Option<super::stone::Cue> {
        super::stone::cue(self, place)
    }

    /// One frame on, in a place: [`Actor::step`], and then what the place
    /// has to say about where the body now is -- a swimmer's depth, and the
    /// edge of its water; a clinger's wall, roof and drop; a ball rolling
    /// down the slope under it; the floor under everything else.
    pub fn step_in(&mut self, place: &dyn Place) {
        let before = self.at;
        self.fell = None;
        // **Carried**, asked before the step, which may end the move: only a
        // body in a committed lunge goes over an edge by itself. Walking
        // stops where it always did.
        // **A lunge that has hit nobody**: one that connected is stopped at
        // the lip instead, before its next frame takes it over.
        if self.may_fall && self.connected {
            self.stop_at_the_lip(place);
        }
        let carried = self.may_fall && self.lunging() && !self.connected;
        let (from, was) = self.posed();
        let blinking = matches!(self.striking(), Some((s, _, _)) if s.kind == MoveKind::Conjure)
            && self.genome.organ.magic == super::Magic::Shadow;
        // A blow asked for at the wrong depth is not begun: it goes there
        // first (`Actor::depth_wanted` is already taking it).
        if matches!(self.act, Act::Strike { frame: 0, .. }) && !self.at_strike_depth(place) {
            self.act = Act::Stand;
        }
        let phase = match self.act {
            Act::Go { phase, .. } => Some(phase),
            _ => None,
        };
        self.step();
        // A blink carried it where it was aimed: short of the first solid
        // thing on the way (generator C3).
        if blinking && self.idle() && self.at != before {
            let flat = V3::new(self.at.x.sub(before.x), Fx::ZERO, self.at.z.sub(before.z));
            let far = flat.len();
            if far > fx(1, 100) {
                let dir = flat.scale(Fx::ONE.div(far));
                let from = V3::new(before.x, before.y.add(Fx::ONE), before.z);
                let room = place.room(from, dir, far).max(Fx::ZERO);
                if room < far {
                    self.at = before.add(dir.scale(room));
                }
            }
        }
        let stepped = self.at;
        self.settle(place, before, (from, was), carried);
        self.settling = false;
        if let Some(phase) = phase {
            self.pace_legs(before, stepped, phase);
        }
    }

    /// **Its legs keep to what it really moved.** A step the place refused,
    /// wholly or in part, carries the walk's phase on by only that share of
    /// a frame's: stopped, it stands mid-stride with its legs still; sliding
    /// along an edge it walks slower; and it goes on from the same pose. A
    /// step nothing touched is as `step` left it.
    fn pace_legs(&mut self, before: V3, stepped: V3, from: Fx) {
        if self.at.x == stepped.x && self.at.z == stepped.z {
            return;
        }
        let moved = crate::math::wide_flat_dist(self.at, before);
        let meant = crate::math::wide_flat_dist(stepped, before);
        if let Act::Go { gait, phase, .. } = &mut self.act
            && meant > Fx::ZERO
        {
            let share = moved.div(meant).min(Fx::ONE);
            let next = from.add(Fx::ONE.div(Fx::from_int(gait.cycle.max(1))).mul(share));
            *phase = if next >= Fx::ONE {
                next.sub(Fx::ONE)
            } else {
                next
            };
        }
    }

    fn settle(&mut self, place: &dyn Place, before: V3, was: (V3, Fx), carried: bool) {
        // A ball: carried by the slope while it is curled. Before the water
        // is asked, so it rolls no further in than it may.
        if self.curled() {
            let (gx, gz) = place.slope(self.at);
            let per_frame = crate::tuning::breed_roll_speed().div(Fx::from_int(FPS));
            let target = V3::new(gx.neg().mul(per_frame), Fx::ZERO, gz.neg().mul(per_frame));
            self.roll = self.roll.add(target.sub(self.roll).scale(fx(1, 8)));
            self.at = self.at.add(self.roll);
        } else {
            self.roll = V3::ZERO;
        }

        let len = proportions(&self.genome).len;
        let medium = self.genome.form.medium;
        let column = if self.surface == Surface::Floor {
            self.keep_to_water(place, before, carried)
        } else {
            place.water_column(self.at)
        };
        // Out of what is solid, by its whole length: after the water, which
        // would put it back in.
        let column = if self.keep_out_of_rock(place, was.0, was.1) {
            // A walk pushed off a rock is not pushed out of its water, or over
            // its depth.
            if matches!(self.act, Act::Go { .. }) && self.out_of_its_water(place, self.at, before) {
                self.between(place, before, was.1);
            }
            place.water_column(self.at)
        } else {
            column
        };
        // A rush keeps its start in `at` until recovery ends. Sample the
        // column and the floor under the same moving body, or a swimmer
        // charging out of the shallows stays at the old depth on dry land.
        let under = if self.surface == Surface::Floor {
            self.posed().0
        } else {
            self.at
        };
        let column = if under == self.at {
            column
        } else {
            place.water_column(under)
        };
        let deep = column.map_or(Fx::ZERO, |(s, b)| s.sub(b).max(Fx::ZERO));
        let need = crate::water::draught(self.height());
        self.in_water = deep > Fx::ZERO
            && (medium == super::Medium::Water
                || deep >= need
                || (self.in_water && deep >= need.mul(fx(1, 2))));

        // A drop: held on the roof through its windup, then down.
        if let Some((spec, frame, _)) = self.striking()
            && spec.kind == MoveKind::Drop
            && frame >= spec.startup
        {
            // Down from where it hangs -- the roof's underside or a height
            // up a wall -- a share of what is left each frame, so the last
            // frame of the drop is the floor and it falls the same way from
            // either. It is on the floor, to a blow, from the first frame.
            let floor = place.floor(self.at);
            let left = spec.startup + spec.active - frame;
            self.at.y = if left <= 1 {
                floor
            } else {
                self.at.y.sub(self.at.y.sub(floor).div(Fx::from_int(left)))
            };
            if let Surface::Wall { normal } = self.surface {
                self.spring_off(normal);
            }
            self.surface = Surface::Floor;
            return;
        }

        match self.surface {
            Surface::Floor => {
                let floor = place.floor(under);
                // **Over an edge**: a body carried by its own lunge that was
                // standing higher than any step it climbs above the floor it
                // is now over is falling (the pool makes it so,
                // `Actor::fell`). A walking body is not: it stays on the
                // floor it walks on, as it always did.
                if carried
                    && self.age > 1
                    && !self.caps.swims
                    && !self.caps.clings
                    && medium != super::Medium::Water
                    && !self.curled()
                    && !self.under()
                    && self.at.y.sub(floor) > crate::tuning::step_up()
                {
                    self.fell = Some(V3::new(under.x, self.at.y, under.z));
                }
                self.at.y = match column {
                    // In the lake: a swimmer holds a depth, or stands on the
                    // bed; a wader stands on the bed or a stone in it; on a
                    // stone or a bank within a climb of the surface either is
                    // on top of it.
                    Some((surface, bed))
                        if bed <= surface.add(crate::tuning::water_climb_out()) =>
                    {
                        let want = if self.caps.swims && deep > Fx::ZERO {
                            if self.holding_depth() && self.age > 1 {
                                self.at.y.max(bed)
                            } else {
                                self.depth_wanted(surface, bed)
                            }
                        } else {
                            bed.max(floor)
                        };
                        // It rises and sinks at the water's own pace (no
                        // pop onto a stone); the first frame it is simply
                        // there.
                        let step = crate::tuning::water_buoy().mul(crate::DT);
                        let gap = want.sub(self.at.y);
                        if self.age <= 1 || gap.abs() <= step {
                            want
                        } else if gap > Fx::ZERO {
                            self.at.y.add(step).max(floor.min(want))
                        } else {
                            self.at.y.sub(step).max(floor.min(want))
                        }
                    }
                    // A swimmer left well above dry ground -- the water
                    // stopped short over ground under its surface -- sinks
                    // to it at the water's pace, not in one frame.
                    None if self.caps.swims
                        && self.age > 1
                        && self.at.y.sub(floor) > crate::tuning::water_climb_out() =>
                    {
                        self.at
                            .y
                            .sub(crate::tuning::water_buoy().mul(crate::DT))
                            .max(floor)
                    }
                    // Off the top or the end of a wall it was climbing: down
                    // to the floor in the air, not in one frame.
                    _ if self.caps.clings && self.age > 1 => self.at.y.sub(LETS_GO).max(floor),
                    _ => floor,
                };
                if self.caps.clings && self.at.y <= floor {
                    self.try_wall(place, len);
                }
            }
            Surface::Wall { normal } => {
                let floor = place.floor(self.at);
                let reach = len.max(Fx::ONE);
                let held = place.wall(self.at, normal, reach.mul(fx(1, 2)));
                if let Some(roof) = place.roof(self.at)
                    && roof.sub(self.at.y) <= reach
                {
                    // Up to the roof: out onto it, away from the wall.
                    self.surface = Surface::Roof;
                    self.at.y = roof;
                    self.facing = crate::math::atan2_turns(normal.z, normal.x);
                } else if held < reach.mul(fx(1, 4)) || self.at.y <= floor {
                    // Out of wall, or back down to the floor.
                    self.surface = Surface::Floor;
                    // It lets go where it is: a swimmer in the water swims
                    // from there, anything else falls from there, and what
                    // of it is in the rock is put out of it as it goes.
                    self.at.y = self.at.y.max(floor);
                }
            }
            Surface::Roof => match place.roof(self.at) {
                Some(roof) => self.at.y = roof,
                // The roof has ended under it: it falls.
                None => {
                    self.surface = Surface::Floor;
                    self.at.y = place.floor(self.at);
                }
            },
        }
    }

    /// How deep a land body of this height wades: [`Actor::height`] by
    /// `breed_wade_share`.
    pub fn wade_depth(&self) -> Fx {
        self.height().mul(crate::tuning::breed_wade_share())
    }

    /// **A creature stays in the water it can be in.** One that lives only in
    /// water goes nowhere too shallow for it; one on land nowhere deeper than
    /// it wades ([`Actor::wade_depth`], over a stone's top where one is under
    /// it); and neither is held fast, a step no worse than where it stands
    /// being always open. No body but a water one goes into what stands
    /// higher out of the lake than it can climb. A step that would is cut
    /// short, or slid along whichever axis is open. A body of the water
    /// going straight at its edge turns toward the side with more of it; a
    /// land body is only stopped, and what it does next is its brain's.
    ///
    /// Returns the column of water where it ends up, so it is asked once.
    fn keep_to_water(&mut self, place: &dyn Place, before: V3, carried: bool) -> Option<(Fx, Fx)> {
        let column = place.water_column(self.at);
        if self.at.x == before.x && self.at.z == before.z {
            return column;
        }
        let medium = self.genome.form.medium;
        let only_water = medium == super::Medium::Water || self.beast;
        let wades = (medium == super::Medium::Land).then(|| self.wade_depth());
        // **The lake's beast** holds to water a swimmer swims in, whatever its
        // own draught: it does not come into the shallows after one.
        let need = if self.beast {
            crate::water::draught(self.height()).max(crate::tuning::water_swim_from())
        } else {
            crate::water::draught(self.height())
        };
        let climb = crate::tuning::water_climb_out();
        // What stands here: how deep, and whether higher than it can climb.
        let read = |c: Option<(Fx, Fx)>| {
            c.map_or((Fx::ZERO, false), |(surface, bed)| {
                (surface.sub(bed).max(Fx::ZERO), bed > surface.add(climb))
            })
        };
        let feet = self.at.y;
        // A land body carried over an edge by its own lunge is not wading
        // into what is below: it falls there (`Actor::fell`), and the fall's
        // landing is what the water does to it. One that walks is stopped at
        // the edge of what it may wade, as it always was.
        let off = |x: Fx, z: Fx| {
            carried
                && wades.is_some()
                && !self.caps.swims
                && !self.caps.clings
                && self.age > 1
                && feet.sub(place.floor(V3::new(x, feet, z))) > crate::tuning::step_up()
        };
        // **A face of land too steep to climb is a wall to a land body that
        // walks** (2027-01-02, the lookout's shelf, which is land with steep
        // faces): as it is to a fighter (`Terrain::too_steep_to_climb`). Asked
        // only where the floor is not where its feet are, and never of a body
        // carried by its own lunge (that is the fall, `off`).
        let steep = |x: Fx, z: Fx| {
            let at = V3::new(x, feet, z);
            wades.is_some()
                && !self.caps.swims
                && !self.caps.clings
                && place.floor(at).sub(feet).abs() > fx(1, 200)
                && {
                    let (gx, gz) = place.slope(at);
                    gx.abs().max(gz.abs()) > crate::tuning::terrain_steepest()
                }
        };
        let there = |x: Fx, z: Fx| {
            if off(x, z) {
                (Fx::ZERO, false)
            } else {
                let (d, walled) = read(place.water_column(V3::new(x, feet, z)));
                (d, walled || steep(x, z))
            }
        };
        // Whether a point will do with nothing asked about where it stands:
        // nearly every step, and all the dry ones.
        let fine = |d: Fx, walled: bool| match wades {
            _ if only_water => d >= need,
            Some(most) => !walled && d <= most,
            None => !walled,
        };
        let (d, walled) = there(self.at.x, self.at.z);
        if fine(d, walled) {
            return column;
        }
        // It would not: then no worse than where it stands will.
        let (was, was_walled) = there(before.x, before.z);
        let open = |x: Fx, z: Fx| {
            let (d, walled) = there(x, z);
            if only_water {
                return d >= need || (d > Fx::ZERO && d >= was);
            }
            (was_walled || !walled) && wades.is_none_or(|most| d <= most || d <= was)
        };
        if open(self.at.x, self.at.z) {
            return column;
        }
        let (dx, dz) = (self.at.x.sub(before.x), self.at.z.sub(before.z));
        let slide = || {
            let least = fx(1, 256);
            if dx.abs() > least && open(self.at.x, before.z) {
                Some((self.at.x, before.z))
            } else if dz.abs() > least && open(before.x, self.at.z) {
                Some((before.x, self.at.z))
            } else {
                None
            }
        };
        // A step slides along what stops it, or stays; a whole move's length,
        // come all at once, is cut short along its own line first.
        let way = if dx.abs().add(dz.abs()) > Fx::ONE {
            (1..8)
                .rev()
                .map(|i| fx(i, 8))
                .find_map(|s| {
                    let (x, z) = (before.x.add(dx.mul(s)), before.z.add(dz.mul(s)));
                    open(x, z).then_some((x, z))
                })
                .or_else(slide)
        } else {
            slide()
        };
        let (x, z) = way.unwrap_or((before.x, before.z));
        // What it is seen to move is what it moved.
        self.velocity.x = self.velocity.x.sub(self.at.x.sub(x));
        self.velocity.z = self.velocity.z.sub(self.at.z.sub(z));
        self.at.x = x;
        self.at.z = z;
        // Turned, never snapped round: at its own rate, and only when it is
        // not already steering.
        if wades.is_none() && matches!(self.act, Act::Go { turn, .. } if turn == Fx::ZERO) {
            // A run's length ahead, on each side.
            let reach = proportions(&self.genome)
                .len
                .mul(crate::tuning::breed_run_lengths());
            let room = |side: Fx| {
                let dir = spin(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), self.facing.add(side));
                place.deep_room(self.at, dir, reach, need)
            };
            let rate = self.turn_rate();
            let way = if room(fx(1, 8)) >= room(fx(-1, 8)) {
                rate
            } else {
                Fx::ZERO.sub(rate)
            };
            self.facing = wrap_half(self.facing.add(way));
        }
        place.water_column(self.at)
    }

    /// A clinger walking at a wall goes up it: the face has to be there
    /// ahead of its nose, a body's length high.
    fn try_wall(&mut self, place: &dyn Place, len: Fx) {
        if !matches!(self.act, Act::Go { .. }) {
            return;
        }
        let ahead = dir_of(
            Surface::Floor,
            self.facing,
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            Fx::ZERO,
        );
        let at = self.at.add(ahead.scale(len.mul(fx(1, 2))));
        let normal = ahead.scale(Fx::ONE.neg());
        let height = len.max(Fx::ONE);
        if place.wall(at, normal, height) >= height.mul(fx(1, 2)) {
            self.surface = Surface::Wall { normal };
            self.at = at;
        }
    }

    /// What it hits this frame, in the world.
    pub fn hit(&mut self) -> Hit {
        let Some((spec, frame, motion)) = self.striking() else {
            return Hit::EMPTY;
        };
        if strike::beat(&spec, frame) != strike::Beat::Strike {
            return Hit::EMPTY;
        }
        let body = self.body();
        let mut hit = strike::hit_on(&self.genome, &body, &motion, &spec, frame);
        for s in hit.spheres[..hit.count].iter_mut() {
            s.at = self.to_world(s.at);
        }
        hit
    }

    /// [`Actor::hit`] **in a place**: a thing thrown (a spit, a spray) flies
    /// only as far as the place lets it -- the first solid thing on its
    /// lane stops it ([`Place::room`], which on the map is
    /// [`crate::aim::room_along`]) -- and what is past that is not hit.
    pub fn hit_in(&mut self, place: &dyn Place) -> Hit {
        // A stone creature's crack and hurl are the look's own
        // (`breed::stone`); its stamp is the kit's slab, below.
        if let Some(hit) = super::stone::hit(self, place) {
            return hit;
        }
        let mut hit = self.hit();
        let Some((spec, frame, motion)) = self.striking() else {
            return hit;
        };
        if motion.delivery != strike::Delivery::Thrown || hit.count == 0 {
            return hit;
        }
        let body = self.body();
        let from = self.to_world(strike::thrown_from(&body, &motion));
        let from = V3::new(from.x, self.at.y.add(Fx::ONE), from.z);
        let yaw = strike::drive_at(&self.genome, &motion, &spec, frame).yaw;
        let dir = dir_of(
            self.surface,
            self.facing,
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            yaw,
        );
        let room = place.room(from, dir, spec.reach).max(Fx::ZERO);
        let mut kept = 0;
        for k in 0..hit.count {
            let s = hit.spheres[k];
            let along =
                s.at.x
                    .sub(from.x)
                    .mul(dir.x)
                    .add(s.at.z.sub(from.z).mul(dir.z));
            if along <= room {
                hit.spheres[kept] = s;
                kept += 1;
            }
        }
        hit.count = kept;
        // A tongue is the body reaching; everything else here has left it,
        // and water slows and shortens it: the same frames cover less
        // (`crate::water`).
        if spec.kind != MoveKind::Tongue {
            let flat = V3::new(dir.x, Fx::ZERO, dir.z).normalized();
            for s in hit.spheres[..hit.count].iter_mut() {
                let along =
                    s.at.x
                        .sub(from.x)
                        .mul(flat.x)
                        .add(s.at.z.sub(from.z).mul(flat.z));
                if along > Fx::ZERO {
                    let at = V3::new(from.x, s.at.y, from.z);
                    let short = along.sub(place.shot_run(at, flat, along).min(along));
                    s.at = s.at.sub(flat.scale(short));
                }
            }
            hit.thrown = Some(strike::Thrown {
                from,
                fire: spec.kind == MoveKind::Conjure
                    && self.genome.organ.magic == super::Magic::Fire,
            });
        }
        hit
    }
}
