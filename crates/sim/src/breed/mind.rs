//! **How a creature finds you, and what it decides** (generator round 1,
//! Pass B, `docs/world/creatures/generator/cut-round-1.md`).
//!
//! The body genes say what a creature *is*. These say what it *knows* and
//! what it *does about it*: seven genes, each free to combine with every
//! other, each off in the cast ([`Mind::NONE`]), so the eleven creatures
//! decide exactly as they did and every fingerprint is the one it was.
//!
//! | Gene | Says |
//! | --- | --- |
//! | B1 [`Senses`] | which of sight (none to sharp; in the dark; of motion only), hearing, the floor's tremor and smell it perceives by |
//! | B2 [`Mind::ambush`] | it lies still until prey is within a strike's reach |
//! | B3 [`Fear`] | it flees what outmatches it, or bolts to its flock, or fights |
//! | B4 [`Mind::den`] | it holds a home, chases out to a leash and comes back |
//! | B5 [`Mind::scavenger`] | it is drawn to a fallen body over live prey, and keeps out of fights |
//! | B6 [`Mind::shy`] | it retreats from light, and from a lit fighter, and is bold in the dark |
//! | B7 [`Swarm`] | one record drawn as many ([`super::swarm`]) |
//! | C1 [`Mind::curious`], [`Mind::lure`] | it goes to a light; it dangles one |
//!
//! None of them adds a bone, a part or a move: they are read by
//! [`super::brain::Brain`], through [`super::senses`], and the body that is
//! built is the body it was. Repair ([`super::plan`]) settles the
//! combinations that mean nothing.

use super::fx;
use crate::fixed::Fx;

/// How well it sees, ahead of everything else it can sense by.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Eyes {
    /// **No sense at all**: the glance the cast has always had, which takes
    /// the fighter's position and velocity from anywhere, through anything.
    /// With every other sense off too, this is the cast.
    Perfect,
    /// Blind. It can still hear, feel and smell.
    None,
    /// Short of range: it sees a body close by.
    Poor,
    /// Sharp: it sees a long way.
    Sharp,
}

impl Eyes {
    pub const ALL: [Eyes; 4] = [Eyes::Perfect, Eyes::None, Eyes::Poor, Eyes::Sharp];
}

/// What a creature perceives by.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Senses {
    pub eyes: Eyes,
    /// **Sight in the dark, and blinded by light**: it sees by what little
    /// there is, and a lit place (or a carried light near it) blinds it.
    pub dark: bool,
    /// **It sees only what moves**: a fighter who stands still is not
    /// there.
    pub motion: bool,
    /// It hears a body that moves.
    pub hearing: bool,
    /// **It feels the floor**: a body moving on the ground, through it,
    /// blind or not. A fighter in the air, or standing, is not felt.
    pub vibration: bool,
    /// **It smells a trail**, and a fallen body from further off: where
    /// a fighter has been, not where it is.
    pub smell: bool,
}

impl Senses {
    /// The cast's: none of it.
    pub const NONE: Senses = Senses {
        eyes: Eyes::Perfect,
        dark: false,
        motion: false,
        hearing: false,
        vibration: false,
        smell: false,
    };

    /// Whether any of it is on: a creature with senses perceives, one
    /// without glances at the fighter's position.
    pub fn any(&self) -> bool {
        *self != Senses::NONE
    }
}

/// What a creature does about something that outmatches it (B3).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Fear {
    /// It fights whatever it meets: the cast.
    Fight,
    /// It runs from what is longer than it is.
    Flee,
    /// It runs too, but toward its mates, so a herd bolts together.
    Flock,
}

impl Fear {
    pub const ALL: [Fear; 3] = [Fear::Fight, Fear::Flee, Fear::Flock];
}

/// **B7**: one record, drawn as many.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Swarm {
    /// How many it is drawn as: `0` is a body, not a swarm. Up to
    /// [`MAX_SWARM`].
    pub count: u8,
    /// How wide it spreads round its middle, metres.
    pub spread: Fx,
}

impl Swarm {
    pub const NONE: Swarm = Swarm {
        count: 0,
        spread: Fx::ZERO,
    };
}

/// The most animals one swarm record is drawn as. afford.md measured 256
/// drawn gnats as one slot, 61 bytes, about 18 us of view.
pub const MAX_SWARM: usize = 255;

/// The widest a swarm spreads, metres, and the narrowest.
pub const SWARM_WIDEST: Fx = fx(20, 1);
pub const SWARM_NARROWEST: Fx = fx(1, 2);

/// The largest a swarm's member is, as the size slider: a swarm is small
/// things (the longest is about two metres). Creature data, as
/// [`super::MAX_TRUNK`] is.
pub const SWARM_BIGGEST: Fx = fx(7, 20);

/// The shortest and longest leash a den guard has, in its own body lengths.
pub const LEASH_LEAST: Fx = fx(1, 1);
pub const LEASH_MOST: Fx = fx(40, 1);

/// The behaviour genes together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Mind {
    /// B1.
    pub senses: Senses,
    /// B2: lies still, springs when prey comes within reach.
    pub ambush: bool,
    /// B3.
    pub fear: Fear,
    /// B4: the leash of a den guard, in body lengths from its home; `0`
    /// holds no home.
    pub den: Fx,
    /// B5.
    pub scavenger: bool,
    /// B6.
    pub shy: bool,
    /// B7.
    pub swarm: Swarm,
    /// **C1, curious**: it is drawn to a light, as a moth is, and stops
    /// near it.
    pub curious: bool,
    /// **C1, the lure**: it lies still like an ambusher and dangles its
    /// glow, brightening and dimming it, to draw the curious in. Needs a
    /// glow ([`super::Organ::glow`]).
    pub lure: bool,
}

impl Mind {
    /// **It picks a fight**: it has no prey's fear and no scavenger's
    /// restraint, so what it senses it goes at. The decide table reads this
    /// where a gene that is not a fight (a light it is drawn to) would
    /// otherwise be all it did.
    pub fn hunts(&self) -> bool {
        self.fear == Fear::Fight && !self.scavenger
    }

    /// **A scavenging swarm** (B5 with B7): it finds the dead all round
    /// it, goes to them ahead of everything its light or its fear would have
    /// it do, draws in over them, and goes home when there are none.
    pub fn flocks_to_the_dead(&self) -> bool {
        self.scavenger && self.swarm.count > 0
    }

    /// **A curious scavenger that goes about alone** (B5 with C1): a light
    /// it has never seen does not keep it from a carcass it senses; with none
    /// it goes home, unless somebody has struck it, and one who has comes
    /// before its meal.
    pub fn leaves_off_to_eat(&self) -> bool {
        self.scavenger && self.curious && self.swarm.count == 0
    }

    /// The cast: every gene off.
    pub const NONE: Mind = Mind {
        senses: Senses::NONE,
        ambush: false,
        fear: Fear::Fight,
        den: Fx::ZERO,
        scavenger: false,
        shy: false,
        swarm: Swarm::NONE,
        curious: false,
        lure: false,
    };
}
