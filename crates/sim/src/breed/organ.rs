//! **What a creature does that you see** (generator round 1, Pass C,
//! `docs/world/creatures/generator/cut-round-1.md`).
//!
//! Pass A said what a body is and Pass B what it knows. These are the
//! organs it shows: a light it carries, a spit it throws, and the animal's
//! way of doing what a class does with magic. Each is off in the cast
//! ([`Organ::NONE`]), so the eleven creatures are the creatures they were
//! and every fingerprint is the one it was.
//!
//! | Gene | Says |
//! | --- | --- |
//! | C1 [`Organ::glow`] | a lit part, and how bright it burns (nought is off). The light is read by [`super::senses`] through [`Lit`] and [`super::actor::Actor::subject`] |
//! | C1 [`super::Mind::lure`] | the glow is dangled -- brightened and dimmed on a clock -- to draw something in (a behaviour, so it is a mind gene) |
//! | C2 [`Organ::spit`] | a ranged spit: a windup the whole body shows, then a shot along the floor, stopped by the first solid thing ([`super::place::Place::room`]) |
//! | C3 [`Organ::magic`] | a kind, and the organ that shows it -- [`expression`] says what each does |
//!
//! **The magic gene follows the classes.** Every kind is a kind of magic a
//! class has (`docs/design/`), and its [`Expression`] cites the line it
//! follows. The Champion and the Bulwark have none, so there is no kind for
//! them; and the cut's "transformation" has no class behind it, so it is not
//! a kind (a creature that changes when it is hurt is metamorphosis, which
//! the cut kept for a later round).
//!
//! Nothing here allocates.

use super::fx;
use crate::fixed::Fx;
use crate::math::V3;

/// A kind of magic: which class's, and so what the organ does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Magic {
    /// The cast: none.
    None,
    /// The Elementalist's stone: a patch of floor churns, and a slab comes up.
    Stone,
    /// The Elementalist's air: a gust that pushes.
    Air,
    /// The Elementalist's fire: cinders thrown, that light what they touch.
    Fire,
    /// The Blood mage's: a spray that spills the other and heals her.
    Blood,
    /// The Reaver's shadow: it is somewhere else, cloaked, and then there.
    Shadow,
    /// The Dual mage's light: a flash that lights everything round it.
    Light,
    /// The Dual mage's dark: an eye that drinks the light round it.
    Dark,
}

impl Magic {
    pub const ALL: [Magic; 8] = [
        Magic::None,
        Magic::Stone,
        Magic::Air,
        Magic::Fire,
        Magic::Blood,
        Magic::Shadow,
        Magic::Light,
        Magic::Dark,
    ];
}

/// The organs together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Organ {
    /// **C1**: how bright the lit part burns, nought (no organ) to one.
    pub glow: Fx,
    /// **C2**: a ranged spit.
    pub spit: bool,
    /// **C3**.
    pub magic: Magic,
}

impl Organ {
    /// The cast: no organ.
    pub const NONE: Organ = Organ {
        glow: Fx::ZERO,
        spit: false,
        magic: Magic::None,
    };

    /// Whether it has a lit part.
    pub fn glows(&self) -> bool {
        self.glow > Fx::ZERO
    }
}

/// The dimmest a glow burns, once it is a glow at all.
pub const GLOW_LEAST: Fx = fx(1, 10);

/// What a kind of magic is, as a creature: the part that shows it, the doc
/// line it follows, and what of it is not real yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Expression {
    pub magic: Magic,
    /// The organ's part, named so a striker can name it by prefix.
    pub organ: &'static str,
    /// What the creature does, in a line.
    pub does: &'static str,
    /// The class doc line it follows: file, then the words.
    pub rule: &'static str,
    /// **What is stubbed**: empty if the whole expression is simulated, else
    /// what would need a system the world does not have.
    pub stub: &'static str,
}

/// The one expression each kind has.
pub const fn expression(magic: Magic) -> Option<Expression> {
    let (organ, does, rule, stub) = match magic {
        Magic::None => return None,
        Magic::Stone => (
            "gland.stone",
            "the floor ahead churns through the windup, then a slab comes up there and hits what stands on it",
            "elementalist-v2.md, Quake: \"shakes through a slow, visible wind-up ... Then it erupts ... and leaves a stone at its centre\"",
            "the stone left standing: the world has no structure a creature raises (Cue::Slab says where it would be)",
        ),
        Magic::Air => (
            "gland.air",
            "a gust round the body, wide, with no more than a rap in it",
            "elementalist-v2.md, inputs: \"Gale -- more knockback; pushes stones\"",
            "the push: a hit here carries no knockback (Cue::Gust says how far it would shove)",
        ),
        Magic::Fire => (
            "gland.fire",
            "cinders thrown along the floor, a short spray",
            "elementalist-v2.md, inputs: \"M -- Cinder spray\"; mechanic: \"Fire on a stone lights it\"",
            "the burning: nothing here takes fire (Cue::Cinders marks where it would)",
        ),
        Magic::Blood => (
            "gland.blood",
            "a spray that spills the other, and the creature takes some of it back",
            "blood-mage.md, mechanic: \"Every cast is a cut ... every hit spills the other fighter onto the floor\"; \"the only heal in the class\"",
            "the pool and the healing: the world owns health, so only the share is named (tuning::breed_blood_heal)",
        ),
        Magic::Shadow => (
            "gland.shadow",
            "it clouds its outline and is a few metres on, in a straight line, short of a solid",
            "shadow-reaver-v2.md, identity: \"Then she crosses the gap in one invulnerable line, arrives at the shadow\"",
            "the invulnerable frames: nothing here makes a body untouchable (Cue::Veil says it is veiled)",
        ),
        Magic::Light => (
            "gland.light",
            "a flash of light-scale: it lights the place round it, and blinds eyes made for the dark",
            "dual-mage-v2.md, mechanic: \"Dark and Light, each from empty to full\" -- the light being",
            "",
        ),
        Magic::Dark => (
            "gland.dark",
            "an eye that drinks the light round it, dimming the place",
            "dual-mage-v2.md, mechanic: \"Dark and Light\" -- the dark being; the dark auto \"raises Dark\"",
            "",
        ),
    };
    Some(Expression {
        magic,
        organ,
        does,
        rule,
        stub,
    })
}

/// **Which part glows and how bright**: what the renderer draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GlowCue {
    /// The lit part's name on the body.
    pub part: &'static str,
    /// How bright it burns now, nought to one.
    pub level: Fx,
}

/// A source of light (or of the dark's drinking of it) in a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lamp {
    pub at: V3,
    /// How bright at its middle, nought to one.
    pub level: Fx,
    /// How far it reaches, metres.
    pub radius: Fx,
    /// It takes light away rather than giving it.
    pub drinks: bool,
}

impl Lamp {
    /// How much of the light it gives (or takes) at a point on the floor:
    /// all of its level at its middle, none at its edge.
    pub fn at_point(&self, x: Fx, z: Fx) -> Fx {
        let d = crate::math::wide_flat_dist(self.at, V3::new(x, self.at.y, z));
        if self.radius <= Fx::ZERO || d >= self.radius {
            return Fx::ZERO;
        }
        self.level.mul(Fx::ONE.sub(d.div(self.radius)))
    }
}

/// **A place with creatures' lights in it** (C1): the place, and the lamps
/// that lie on it. Its light is the place's, brightened by every glow and
/// dimmed by every drinking eye; everything else is the place's own.
pub struct Lit<'a> {
    pub place: &'a dyn super::place::Place,
    pub lamps: &'a [Lamp],
}

impl super::place::Place for Lit<'_> {
    fn floor(&self, x: Fx, z: Fx) -> Fx {
        self.place.floor(x, z)
    }
    fn water(&self, x: Fx, z: Fx) -> Option<Fx> {
        self.place.water(x, z)
    }
    fn roof(&self, x: Fx, z: Fx) -> Option<Fx> {
        self.place.roof(x, z)
    }
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.place.wall(at, normal, height)
    }
    fn clear(&self, from: V3, to: V3) -> bool {
        self.place.clear(from, to)
    }
    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        self.place.room(from, dir, reach)
    }
    fn light(&self, x: Fx, z: Fx) -> Fx {
        let mut light = self.place.light(x, z);
        for l in self.lamps.iter().filter(|l| !l.drinks) {
            light = light.max(l.at_point(x, z));
        }
        for l in self.lamps.iter().filter(|l| l.drinks) {
            light = light.sub(light.mul(l.at_point(x, z)));
        }
        light.clamp(Fx::ZERO, Fx::ONE)
    }
}

/// What a magic cast shows while it plays: the cue the renderer and the
/// world read. Where, how wide, and how far in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastCue {
    pub magic: Magic,
    /// Where it is, in the world: the churning floor, the cloud.
    pub at: V3,
    pub radius: Fx,
    /// In its windup (the tell), or in the strike.
    pub striking: bool,
}

/// How much of what a blood spray dealt heals the one who threw it
/// (generator C3). The world owns health, so this only names the share.
pub fn blood_heal(dealt: i32) -> i32 {
    Fx::from_int(dealt)
        .mul(crate::tuning::breed_blood_heal())
        .to_int()
}
