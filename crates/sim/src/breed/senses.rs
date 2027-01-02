//! **What a bred creature perceives** (generator B1).
//!
//! The brain used to take the fighter's position and velocity from anywhere,
//! through anything, a reaction late. A creature with a [`Senses`] gene takes
//! a sample only of what it can *sense*, and a fighter it does not sense is
//! not sampled -- which is what [`crate::perception`] says a glance is: a
//! glance that perceives nobody keeps the old sample, and the old sample
//! keeps being led, until the creature forgets it
//! ([`crate::tuning::breed_memory`]).
//!
//! The pieces are the ones the species' filters are built from, through the
//! same functions: a bearing and a sight cone and a reach
//! ([`crate::perception::bearing_off`], [`within_cone`], [`within_reach`]),
//! and a line of sight asked of the place ([`Place::clear`], which on the
//! map is [`crate::aim::terrain_sight`], the terrain's half of
//! [`crate::aim::sight_clear`]). **No sight test is written here.**
//!
//! | Sense | A fighter is sensed when |
//! | --- | --- |
//! | sight (poor, sharp) | within range and its sight cone, in a clear line, with light enough to see by |
//! | sight in the dark | the same, but by the dark: blind where it is lit |
//! | motion only | the same, and only while it moves |
//! | hearing | it moves, within hearing |
//! | floor vibration | it moves **on the ground**, within feeling |
//! | smell | it left a trail within smelling, or it is a fallen body within a longer one |
//!
//! **What is stubbed, honestly:** hearing and the floor's tremor give the
//! exact position of what they sense (a real ear gives a direction and a
//! rough distance); nothing is loud, so there is no noise louder than
//! walking ([`crate::noise`] is not read); and light is whatever the place
//! says ([`Place::light`], on the map a stub). The trail is a ring of eight
//! points the caller keeps; the simulation has no scent of its own.
//!
//! Nothing here allocates.

use super::actor::Actor;
use super::locomotion::FPS;
use super::mind::Eyes;
use super::place::Place;
use crate::fixed::Fx;
use crate::math::V3;
use crate::{perception, tuning};

/// How many points of a trail a fighter carries: the places it was, oldest
/// first, as often as the caller drops one.
pub const TRAIL: usize = 8;

/// Something a creature might perceive: a fighter, or a fallen body.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Subject {
    /// Where its feet are.
    pub at: V3,
    /// Which seat it is: what the quarry's tail remembers who it is after by.
    pub seat: u8,
    /// Metres a frame, the way a glance reads it.
    pub velocity: V3,
    /// How tall it stands, metres: what a creature that fears the large
    /// measures it by.
    pub size: Fx,
    /// It is a body, not a fighter: nothing in it moves or makes a sound.
    pub fallen: bool,
    /// It carries a light.
    pub lit: bool,
    /// It is crouching: smaller, and not a threat that stands over you.
    pub crouched: bool,
    /// Its feet are on the ground: what the floor can carry.
    pub grounded: bool,
    /// Where it has been, oldest first.
    pub trail: [V3; TRAIL],
    pub trail_len: usize,
}

impl Subject {
    /// A fighter standing on the ground, as tall as the Oven's body.
    pub fn standing(at: V3, velocity: V3) -> Subject {
        Subject {
            at,
            seat: 0,
            velocity,
            size: tuning::body_height(),
            fallen: false,
            lit: false,
            crouched: false,
            grounded: true,
            trail: [V3::ZERO; TRAIL],
            trail_len: 0,
        }
    }

    /// A body lying where it fell, `size` metres long.
    pub fn carcass(at: V3, size: Fx) -> Subject {
        Subject {
            size,
            fallen: true,
            ..Subject::standing(at, V3::ZERO)
        }
    }

    /// Leave a point on its trail: the oldest falls off the end.
    pub fn leave(&mut self, p: V3) {
        if self.trail_len == TRAIL {
            self.trail.rotate_left(1);
            self.trail[TRAIL - 1] = p;
        } else {
            self.trail[self.trail_len] = p;
            self.trail_len += 1;
        }
    }

    /// Flat metres a second.
    pub fn pace(&self) -> Fx {
        V3::new(self.velocity.x, Fx::ZERO, self.velocity.z)
            .len()
            .mul(Fx::from_int(FPS))
    }

    /// Moving, as the Oven counts it: a body slower than
    /// [`tuning::breed_still`] is still.
    pub fn moving(&self) -> bool {
        self.pace() > tuning::breed_still()
    }
}

/// What a sense hands the brain: where, and how it moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sample {
    pub at: V3,
    pub velocity: V3,
}

/// The place a creature is in, and who is with it.
#[derive(Clone, Copy)]
pub struct Surroundings<'a> {
    pub place: &'a dyn Place,
    /// Where the creature's own kind are, for a flock to bolt toward.
    pub mates: &'a [V3],
}

/// Flat open ground, daylight, nothing in the way: the place a brain is in
/// when nobody has said where it is.
pub struct OpenGround;

impl Place for OpenGround {
    fn floor(&self, _at: V3) -> Fx {
        Fx::ZERO
    }
    fn water(&self, _at: V3) -> Option<Fx> {
        None
    }
    fn roof(&self, _at: V3) -> Option<Fx> {
        None
    }
    fn wall(&self, _at: V3, _normal: V3, _height: Fx) -> Fx {
        Fx::ZERO
    }
}

impl Surroundings<'static> {
    pub const OPEN: Surroundings<'static> = Surroundings {
        place: &OpenGround,
        mates: &[],
    };
}

/// How much light there is at `p`, with `s`'s lamp counted: a carried light
/// lights its own surroundings, whatever the place says there.
pub fn light_at(p: V3, s: Option<&Subject>, place: &dyn Place) -> Fx {
    let ambient = place.light(p);
    match s {
        Some(s) if s.lit && perception::within_reach(p, s.at, tuning::breed_lamp()) => Fx::ONE,
        _ => ambient,
    }
}

/// How far these eyes see, metres; none for the blind.
fn eyesight(eyes: Eyes) -> Fx {
    match eyes {
        Eyes::None => Fx::ZERO,
        Eyes::Poor => tuning::breed_sight_poor(),
        Eyes::Perfect | Eyes::Sharp => tuning::breed_sight_sharp(),
    }
}

/// Whether `me`, looking out from `eye`, sees `s` (the eyes' half).
fn sees(me: &Actor, eye: V3, s: &Subject, around: &Surroundings) -> bool {
    let g = &me.genome.mind.senses;
    let range = eyesight(g.eyes);
    if range <= Fx::ZERO
        || !perception::within_reach(me.at, s.at, range)
        || !perception::within_cone(
            perception::bearing_off(me.at, me.facing, s.at),
            tuning::breed_sight_cone(),
        )
    {
        return false;
    }
    if g.motion && !s.moving() {
        return false;
    }
    // By light, or by the dark: made for it, an eye is blinded where it is
    // lit -- by the place, or by the lamp the fighter carries.
    let lit = if g.dark {
        light_at(me.at, Some(s), around.place) <= tuning::breed_dazzle()
    } else {
        light_at(s.at, Some(s), around.place) >= tuning::breed_dim()
    };
    lit && around
        .place
        .clear(eye, crate::aim::standing_middle(s.at, s.size))
}

/// **What `me`, with its eyes at `eye`, takes of `s`**: the sample its
/// senses give, or nothing. With no sense gene, the whole of it.
pub fn sample(me: &Actor, eye: V3, s: &Subject, around: &Surroundings) -> Option<Sample> {
    let g = &me.genome.mind.senses;
    let whole = Sample {
        at: s.at,
        velocity: s.velocity,
    };
    // **The lake's beast** feels a swimmer in its water wherever it is
    // facing: the subjects it is given are swimmers and only those
    // ([`super::beast::sees`]).
    if !g.any() || me.beast {
        return Some(whole);
    }
    // **The cheap senses first**: hearing and feeling are a distance, and
    // sight is a line through every solid beside it, the dearest thing a
    // creature asks in a frame. All three give the whole of it, so the order
    // changes what is spent, never what is taken.
    let moving = s.moving();
    if g.hearing && moving && perception::within_reach(me.at, s.at, tuning::breed_hear()) {
        return Some(whole);
    }
    if g.vibration
        && moving
        && s.grounded
        && perception::within_reach(me.at, s.at, tuning::breed_feel())
    {
        return Some(whole);
    }
    if sees(me, eye, s, around) {
        return Some(whole);
    }
    // **The first hunt's animal notices a fighter standing close by**, still
    // or not (a hunter waiting beside it is not invisible to it), within so
    // many of its own lengths and with nothing solid between.
    if super::homes::is_first_quarry(&me.genome)
        && perception::within_reach(
            me.at,
            s.at,
            super::build::proportions(&me.genome)
                .len
                .mul(tuning::first_notice_lengths()),
        )
        && around
            .place
            .clear(eye, crate::aim::standing_middle(s.at, s.size))
    {
        return Some(whole);
    }
    if g.smell {
        if s.fallen && perception::within_reach(me.at, s.at, tuning::breed_carrion()) {
            return Some(whole);
        }
        // The freshest point of the trail it can smell: it follows the
        // trail by going to where it is strongest, which is nearer the
        // end of it each time.
        let near = s.trail[..s.trail_len]
            .iter()
            .rev()
            .find(|p| perception::within_reach(me.at, **p, tuning::breed_smell()));
        if let Some(p) = near {
            return Some(Sample {
                at: *p,
                velocity: V3::ZERO,
            });
        }
    }
    None
}
