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
use super::{Back, Crown, Genome, Lean, Medium, Stance, Tail, TailTip, Tip, fx};
use crate::fixed::Fx;
use crate::math::V3;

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
    /// The torso's own depth, a share of the body's length: `tall` less the lift of its legs.
    pub deep: Fx,
    /// How long the walking legs are, a share of the body's length.
    pub leg: Fx,
    /// Which kinds of foot it has, a bit each ([`tip_bit`]).
    pub tips: u16,
    pub wings: bool,
    /// 0 plain, 1 a ball, 2 in the water, 3 under the ground.
    pub form: u8,
    pub stance: Stance,
    /// What stands up off it: a bit for a sail on the back (1), a bit for a
    /// frill on the head (2).
    pub plates: u8,
    /// How far a lean pitches the torso, in turns, nose up positive: nought
    /// for a body with no lean gene, whatever its pitch slider says.
    pub lean: Fx,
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
            deep: depth.div(len),
            leg: longest.div(len),
            tips,
            wings: g.has_wings(),
            form,
            stance: g.stance,
            plates: (g.minors.back == Back::Sail) as u8
                | ((g.minors.crown == Crown::Frill) as u8) << 1,
            lean: if g.form.lean == Lean::Off {
                Fx::ZERO
            } else {
                super::posture::start_pitch(g)
            },
        }
    }

    /// How much of a box the torso is: its width times its depth, both as
    /// shares of the length. A log is 0.03; a slab is over 0.2.
    pub fn bulk(&self) -> Fx {
        if self.limbless || self.legs == 0 {
            return Fx::ZERO;
        }
        self.wide.mul(self.deep)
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
/// | a sail or a frill on one and not the other | 1.5 |
/// | a lean, a tenth of a turn apart | 1 |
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
    // A sail or a frill on one and not the other, each its own way; and a
    // lean, up to a tenth of a turn apart.
    if a.plates != b.plates {
        d = d.add(fx(3, 2));
    }
    d = d.add(a.lean.sub(b.lean).abs().mul(Fx::from_int(10)).min(one));
    d
}

/// The least distance two creatures of one place's dozen may have: under
/// this a creature is a near-copy of one already kept.
pub const MIN_APART: Fx = fx(2, 1);

// ---------------------------------------------------------------------------
// Silhouette (round 4): what the body looks like from the side and the front
// ---------------------------------------------------------------------------

/// The cells along a side of a silhouette's grid.
pub const GRID: usize = 24;
/// Words a view needs: [`GRID`] squared bits.
/// How many cells off a filled cell of the other view still matches it.
const NEAR: usize = 1;
const WORDS: usize = (GRID * GRID).div_ceil(64);

/// **What a body looks like at rest, from the side and from the front**, as
/// two coarse occupancy grids ([`GRID`] by [`GRID`]) over the built parts'
/// boxes. Both are scaled by the same number -- the body's longest extent --
/// so a body at any size has the same grids (size is not what makes a twin),
/// the side one standing on its lowest point from its nose, the front one
/// centred across and standing on the same line.
///
/// It is what [`distance`] cannot see: that is a count of legs, tails and
/// necks, and two bodies can agree on every one and still be the same
/// crawler with another number of feet. A silhouette is the thing a person
/// looking at a row of them takes for "the same animal".
///
/// **Offline only**: it builds a body (the generator's selection, a test).
/// No frame asks for one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Silhouette {
    side: [u64; WORDS],
    front: [u64; WORDS],
    /// The same two, each cell grown by [`NEAR`] cells every way: what a
    /// cell of the other has to land in to count as matched.
    side_near: [u64; WORDS],
    front_near: [u64; WORDS],
}

/// Whether a point of the plane `(a, b)` is covered by any part's box when
/// looked through along the axis `free` (0, 1 or 2, of the body's frame): the
/// line of sight through the cell is a line in the body, and it meets a box
/// where three slabs agree on one interval.
fn covered(boxes: &[([V3; 3], V3, V3)], free: usize, at: [Fx; 3]) -> bool {
    let comp = |v: V3, i: usize| match i {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    };
    'boxes: for (axes, centre, half) in boxes {
        let (mut lo, mut hi) = (Fx::from_int(-1000), Fx::from_int(1000));
        for (k, axis) in axes.iter().enumerate() {
            // Distance along this axis from the box's centre, as the line
            // runs: `d(t) = a + b t`.
            let d = V3::new(
                at[0].sub(centre.x),
                at[1].sub(centre.y),
                at[2].sub(centre.z),
            );
            let a = d.x.mul(axis.x).add(d.y.mul(axis.y)).add(d.z.mul(axis.z));
            let b = comp(*axis, free);
            let h = comp(*half, k);
            if b.abs() < fx(1, 500) {
                if a.abs() > h {
                    continue 'boxes;
                }
                continue;
            }
            let (t0, t1) = (h.neg().sub(a).div(b), h.sub(a).div(b));
            lo = lo.max(t0.min(t1));
            hi = hi.min(t0.max(t1));
            if lo > hi {
                continue 'boxes;
            }
        }
        return true;
    }
    false
}

impl Silhouette {
    /// The silhouette of the body a genome builds, standing at rest: what a
    /// player sees.
    pub fn of(g: &Genome) -> Silhouette {
        Silhouette::of_body(&super::build::body(g))
    }

    /// The silhouette of its plan alone ([`super::build::plan_body`]): what
    /// the search and the ecology keep creatures apart by, so that fleshing
    /// a baked row never changes which rows are baked.
    pub fn of_plan(g: &Genome) -> Silhouette {
        Silhouette::of_body(&super::build::plan_body(g))
    }

    fn of_body(body: &super::build::Body) -> Silhouette {
        let mut boxes: Vec<([V3; 3], V3, V3)> = Vec::new();
        let (mut lo, mut hi) = (
            V3::new(Fx::from_int(1000), Fx::from_int(1000), Fx::from_int(1000)),
            V3::new(
                Fx::from_int(-1000),
                Fx::from_int(-1000),
                Fx::from_int(-1000),
            ),
        );
        for i in 0..body.part_count {
            let p = &body.parts[i];
            // A school's indicator is decoration: the outline the search keeps
            // bodies apart by is the body's own (`strike::decoration`).
            if super::strike::decoration(p.name) {
                continue;
            }
            let (v, w) = super::build::frame(body.axes[i]);
            let half = p.shape.max.sub(p.shape.min).scale(fx(1, 2));
            boxes.push(([body.axes[i], v, w], body.centre(i), half));
            for c in body.corners(i) {
                lo = V3::new(lo.x.min(c.x), lo.y.min(c.y), lo.z.min(c.z));
                hi = V3::new(hi.x.max(c.x), hi.y.max(c.y), hi.z.max(c.z));
            }
        }
        if boxes.is_empty() {
            return Silhouette {
                side: [0; WORDS],
                front: [0; WORDS],
                side_near: [0; WORDS],
                front_near: [0; WORDS],
            };
        }
        let scale =
            hi.x.sub(lo.x)
                .max(hi.y.sub(lo.y))
                .max(hi.z.sub(lo.z))
                .max(fx(1, 100));
        let cell = scale.div(Fx::from_int(GRID as i32));
        let middle = lo.z.add(hi.z).mul(fx(1, 2));
        let mut s = Silhouette {
            side: [0; WORDS],
            front: [0; WORDS],
            side_near: [0; WORDS],
            front_near: [0; WORDS],
        };
        for row in 0..GRID {
            // Top row is the highest.
            let y = lo.y.add(cell.mul(Fx::from_int(row as i32).add(fx(1, 2))));
            for col in 0..GRID {
                let off = cell.mul(Fx::from_int(col as i32).add(fx(1, 2)));
                // Side: along the body from its nose; looked through z.
                if covered(&boxes, 2, [lo.x.add(off), y, Fx::ZERO]) {
                    s.side[(row * GRID + col) / 64] |= 1 << ((row * GRID + col) % 64);
                }
                // Front: across, centred; looked through x.
                let across = middle.add(off).sub(cell.mul(Fx::from_int(GRID as i32 / 2)));
                if covered(&boxes, 0, [Fx::ZERO, y, across]) {
                    s.front[(row * GRID + col) / 64] |= 1 << ((row * GRID + col) % 64);
                }
            }
        }
        s.side_near = grown(&s.side);
        s.front_near = grown(&s.front);
        s
    }

    /// How many cells of the side and front views are filled.
    pub fn filled(&self) -> (u32, u32) {
        (
            self.side.iter().map(|w| w.count_ones()).sum(),
            self.front.iter().map(|w| w.count_ones()).sum(),
        )
    }

    /// The grid as rows of text, for a look: the side view, then the front.
    pub fn rows(&self) -> Vec<String> {
        let mut out = Vec::new();
        for view in [&self.side, &self.front] {
            for row in (0..GRID).rev() {
                out.push(
                    (0..GRID)
                        .map(|col| {
                            let i = row * GRID + col;
                            if view[i / 64] >> (i % 64) & 1 == 1 {
                                '#'
                            } else {
                                '.'
                            }
                        })
                        .collect(),
                );
            }
        }
        out
    }
}

/// A view with every filled cell grown by [`NEAR`] cells in every direction.
fn grown(v: &[u64; WORDS]) -> [u64; WORDS] {
    let mut out = [0u64; WORDS];
    for row in 0..GRID {
        for col in 0..GRID {
            if v[(row * GRID + col) / 64] >> ((row * GRID + col) % 64) & 1 == 0 {
                continue;
            }
            for r in row.saturating_sub(NEAR)..=(row + NEAR).min(GRID - 1) {
                for c in col.saturating_sub(NEAR)..=(col + NEAR).min(GRID - 1) {
                    out[(r * GRID + c) / 64] |= 1 << ((r * GRID + c) % 64);
                }
            }
        }
    }
    out
}

/// How far apart two views are, nought to a thousand: the share of the cells
/// of the two that have no cell of the other within [`NEAR`] of them. A
/// body a cell higher or a leg a cell over is the same body; a pair of legs
/// where there were none, or a torso half as deep, is not.
fn views_apart(
    a: &[u64; WORDS],
    a_near: &[u64; WORDS],
    b: &[u64; WORDS],
    b_near: &[u64; WORDS],
) -> i32 {
    let (mut matched, mut total) = (0u32, 0u32);
    for i in 0..WORDS {
        matched += (a[i] & b_near[i]).count_ones() + (b[i] & a_near[i]).count_ones();
        total += a[i].count_ones() + b[i].count_ones();
    }
    if total == 0 {
        return 0;
    }
    (1000 * (total - matched) / total) as i32
}

/// **How far apart two silhouettes are**, in thousandths: the side view's and
/// the front view's share of cells that only one fills, averaged. Identical
/// outlines are `0` and bodies that share no cell are `1000`.
pub fn silhouette_distance(a: &Silhouette, b: &Silhouette) -> i32 {
    (views_apart(&a.side, &a.side_near, &b.side, &b.side_near)
        + views_apart(&a.front, &a.front_near, &b.front, &b.front_near))
        / 2
}

/// The least [`silhouette_distance`] two creatures of one place may have, in
/// thousandths: under this, from the side and from the front both, they are
/// the same animal. See `docs/world/creatures/generator/first-proof.md`,
/// round 4, for what it was set from.
pub const MIN_SILHOUETTE: i32 = 150;
