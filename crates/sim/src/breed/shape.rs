//! **A body's shape, as a few numbers** (generator round 2,
//! `docs/world/creatures/generator/first-proof.md`, "Round 2").
//!
//! The first proof gave a dozen near-copies: a wide grey slab with a big head
//! on stubby feet, at four sizes. Three things in the generator need to ask
//! "what does this body look like, apart from how big it is" and they ask it
//! here, once:
//!
//! - **the variety term** of the dozen's selection ([`distance`]): a near-copy
//!   of a winner already kept, at another size, scores low;
//! - **the shape rules** of the plausibility ([`habitat::RULES`]): a gene
//!   brings its body (a clinger is low and flat, a swimmer has fins and a long
//!   tail, a burrower is narrow, a huge body has legs to match, and the slab
//!   is penalised);
//! - **the plan** ([`Plan`]) a body is, which the search's archive is keyed
//!   by so a trunk, a limbless body and a ball are each kept alive beside the
//!   quadrupeds, and which the silhouette part of how a creature reads
//!   measures against the cast.
//!
//! It is built from [`build::proportions`] and the genes: microseconds, no
//! body is built. Everything is [`Fx`] and nothing allocates.
//!
//! [`habitat::RULES`]: super::habitat::RULES

use super::build::proportions;
use super::{Genome, Medium, Stance, Tail, TailTip, Tip, fx};
use crate::fixed::Fx;

/// What a body looks like apart from its size: the things the owner's "types
/// of body, limb" names. Proportions are shares of the body's length, so a
/// body at another size has the same ones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shape {
    /// Walking legs: two a pair, or two a segment of a trunk.
    pub legs: i32,
    /// Leg-bearing segments in a chain, else the torso's count of bodies
    /// (one, plus a thorax, plus an abdomen).
    pub segments: i32,
    pub limbless: bool,
    /// The tail's length, and the kind of its tip (0 plain, 1 club, 2 blade, 3 sting).
    pub tail: Fx,
    pub tail_tip: u8,
    pub neck: Fx,
    /// Height off the floor to the top of the torso, and width across it, each
    /// as a share of the body's length.
    pub tall: Fx,
    pub wide: Fx,
    /// How long the walking legs are, a share of the body's length.
    pub leg: Fx,
    /// Which kinds of foot it has, a bit each ([`tip_bit`]).
    pub tips: u16,
    pub wings: bool,
    /// 0 plain, 1 a ball, 2 in the water, 3 under the ground.
    pub form: u8,
    pub stance: Stance,
}

fn tip_bit(t: Tip) -> u16 {
    1 << (t as u16)
}

impl Shape {
    pub fn of(g: &Genome) -> Shape {
        let p = proportions(g);
        let len = p.len;
        let mut longest = Fx::ZERO;
        let mut tips = 0u16;
        for (st, pair) in g.pairs() {
            tips |= tip_bit(pair.tip);
            if pair.role.grounded() {
                longest = longest.max(p.limb[st.index()]);
            }
        }
        let limbless = g.stance == Stance::Limbless;
        // A low body's legs sprawl out and do not lift it.
        let lift = match g.stance {
            Stance::Limbless => Fx::ZERO,
            Stance::Lowslung => longest.mul(fx(1, 3)),
            _ => longest,
        };
        let depth = p.half_h.mul(Fx::from_int(2));
        let legs = if g.form.trunk > 0 {
            2 * g.form.trunk as i32
        } else {
            2 * g.grounded_pairs() as i32
        };
        let segments = if g.form.trunk > 0 {
            g.form.trunk as i32
        } else {
            1 + g.segments.thorax as i32 + g.segments.abdomen as i32
        };
        let form = if g.form.ball {
            1
        } else if g.form.medium == Medium::Water {
            2
        } else if super::plan::assess(g).caps.burrows {
            3
        } else {
            0
        };
        Shape {
            legs,
            segments,
            limbless,
            tail: if g.segments.tail == Tail::None {
                Fx::ZERO
            } else {
                p.tail_len.div(len)
            },
            tail_tip: match g.minors.tail_tip {
                TailTip::Plain => 0,
                TailTip::Club => 1,
                TailTip::Blade => 2,
                TailTip::Sting => 3,
            },
            neck: p.neck_len.div(len),
            tall: lift.add(depth).div(len),
            wide: p.half_w.mul(Fx::from_int(2)).div(len),
            leg: longest.div(len),
            tips,
            wings: g.has_wings(),
            form,
            stance: g.stance,
        }
    }

    /// The wide box on stubby feet: the torso is both deeper and
    /// three times wider than the legs it stands on are long.
    pub fn slab(&self) -> bool {
        if self.limbless || self.legs == 0 {
            return false;
        }
        let deep = self.tall.sub(match self.stance {
            Stance::Lowslung => self.leg.mul(fx(1, 3)),
            _ => self.leg,
        });
        deep > self.leg.mul(fx(3, 2)) && self.wide > self.leg.mul(Fx::from_int(3))
    }
}

/// The body plans the search keeps apart: a creature is in exactly one, and
/// the archive holds the best of each plan in each cell, so a trunk or a
/// limbless body is never crowded out by the quadrupeds that score higher.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Plan {
    /// A ball: rolls up.
    Ball,
    /// A chain of leg-bearing segments.
    Trunk,
    /// No limbs at all.
    Limbless,
    /// Wings that lift it.
    Flier,
    /// A pair of walking legs.
    Biped,
    /// Two pairs.
    Quad,
    /// Three pairs.
    Hexapod,
    /// Four.
    Octopod,
}

/// How many plans there are.
pub const PLANS: usize = 8;

impl Plan {
    pub const ALL: [Plan; PLANS] = [
        Plan::Ball,
        Plan::Trunk,
        Plan::Limbless,
        Plan::Flier,
        Plan::Biped,
        Plan::Quad,
        Plan::Hexapod,
        Plan::Octopod,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Plan::Ball => "ball",
            Plan::Trunk => "trunk",
            Plan::Limbless => "limbless",
            Plan::Flier => "flier",
            Plan::Biped => "biped",
            Plan::Quad => "quadruped",
            Plan::Hexapod => "six-legged",
            Plan::Octopod => "eight-legged",
        }
    }

    pub fn of(g: &Genome) -> Plan {
        if g.form.ball {
            Plan::Ball
        } else if g.form.trunk > 0 {
            Plan::Trunk
        } else if g.stance == Stance::Limbless {
            Plan::Limbless
        } else if super::plan::assess(g).caps.flies {
            Plan::Flier
        } else {
            match g.grounded_pairs() {
                0 | 1 => Plan::Biped,
                2 => Plan::Quad,
                3 => Plan::Hexapod,
                _ => Plan::Octopod,
            }
        }
    }
}

/// How far apart two shapes are, in tenths of a unit; a body of the same
/// shape at any size is `0`, and one that differs in every way is around
/// twenty. Size is not in it: the owner's complaint was the same animal at
/// two sizes.
///
/// | what | counts |
/// | --- | --- |
/// | legs | up to 2 |
/// | segments, limbless | 1 and 1.5 |
/// | tail, its tip | 1 and 0.5 |
/// | neck | 1 |
/// | tall, wide, leg | 1.5 each |
/// | the kinds of foot | 1.5 |
/// | wings, form | 1.5 each |
pub fn distance(a: &Shape, b: &Shape) -> Fx {
    let one = Fx::ONE;
    // How different two numbers are, nought to one: the difference over the
    // larger, but never counting less than a small floor as different.
    let rel = |x: Fx, y: Fx, floor: Fx| -> Fx {
        let top = x.max(y).max(floor);
        x.sub(y).abs().div(top).min(one)
    };
    let mut d = Fx::ZERO;
    let legs = Fx::from_int((a.legs - b.legs).abs().min(8));
    d = d.add(legs.div(Fx::from_int(4)));
    d = d.add(Fx::from_int((a.segments - b.segments).abs().min(6)).div(Fx::from_int(6)));
    if a.limbless != b.limbless {
        d = d.add(fx(3, 2));
    }
    d = d.add(rel(a.tail, b.tail, fx(1, 10)));
    if a.tail_tip != b.tail_tip {
        d = d.add(fx(1, 2));
    }
    d = d.add(rel(a.neck, b.neck, fx(1, 20)));
    d = d.add(rel(a.tall, b.tall, fx(1, 10)).mul(fx(3, 2)));
    d = d.add(rel(a.wide, b.wide, fx(1, 10)).mul(fx(3, 2)));
    d = d.add(rel(a.leg, b.leg, fx(1, 10)).mul(fx(3, 2)));
    let either = (a.tips | b.tips).count_ones() as i32;
    if either > 0 {
        let both = (a.tips & b.tips).count_ones() as i32;
        d = d.add(Fx::ratio(either - both, either).mul(fx(3, 2)));
    }
    if a.wings != b.wings {
        d = d.add(fx(3, 2));
    }
    if a.form != b.form {
        d = d.add(fx(3, 2));
    }
    d
}

/// The least distance two creatures of one place's dozen may have: under
/// this a creature is a near-copy of one already kept.
pub const MIN_APART: Fx = fx(2, 1);
