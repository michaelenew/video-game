//! The morph: a companion that becomes what it is fed.
//!
//! The world's first use of breeding (`docs/design/exploration/0022`
//! §12), built for short sessions: the reward has to land at once. Feed it
//! an **egg** and it starts over as that creature's young -- the egg's
//! genome, small. Feed it a **trophy** and that is a **generation**: the
//! trophy grafted on at the morph's rates ([`super::cross::feed`]), always
//! with a change you can see, and the morph grows a step toward full size.
//! What changed is returned ([`Feeding`]), and [`changes`] finds it again
//! from two genomes, so the game can say it.
//!
//! A morph is a value small enough for the snapshot: its genome, how grown
//! it is, its generation, its dice. Its body is built from those wherever
//! it is drawn.

use super::cross::{self, Trophy, TrophyKind};
use super::plan::assess;
use super::{
    Build, Crown, Genome, HeadKind, Hide, Jaw, Rng, Role, STATIONS, Stance, Tail, TailTip, Tip, fx,
};
use crate::fixed::Fx;

/// One thing a feeding changed, for the game to put into words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    Stance(Stance),
    Head(HeadKind),
    /// Its tail is now this: grown, lost, raised, drooping.
    Tail(Tail),
    /// Its body took on a thorax or an abdomen, or lost one.
    Segments,
    /// A pair at a station became this build, in this role.
    Limb(usize, Build, Role),
    /// A pair budded where there was none.
    NewLimb(usize, Build),
    /// A pair at a station is gone.
    LostLimb(usize),
    /// A pair at a station ends in this now: a hoof, a claw, a blade.
    Tip(usize, Tip),
    Jaw(Jaw),
    Crown(Crown),
    TailTip(TailTip),
    Hide(Hide),
    Back,
    Flies(bool),
    Burrows(bool),
    /// Its adult size moved, by this much (a share, signed).
    Size(Fx),
}

/// What one feeding did.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Feeding {
    /// The trophy, or none for an egg.
    pub trophy: Option<TrophyKind>,
    pub lines: [Option<Line>; 6],
}

impl Feeding {
    fn push(&mut self, line: Line) {
        if let Some(slot) = self.lines.iter_mut().find(|l| l.is_none()) {
            *slot = Some(line);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.iter().all(|l| l.is_none())
    }

    pub fn iter(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter().flatten()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Morph {
    /// What it is, grown.
    pub genome: Genome,
    /// How grown, nought to one: it is drawn at this share of its size.
    pub growth: Fx,
    /// Trophies eaten since its egg.
    pub generation: u16,
    /// The creature its egg was, by species id; [`Morph::UNFORMED`] for
    /// one that has eaten no egg yet.
    pub of: u8,
    /// Whose it is: its dice are its seat's, its genome's and its
    /// generation's, so two morphs fed alike still differ.
    pub seat: u8,
    /// **A stance changing over** (2026-10-19): the stance it is coming
    /// from, and how many of [`Morph::SETTLING`] feedings it has stood the
    /// new one for. A stance is one switch -- a body's legs sprawled out or
    /// under it -- and flipped in one feeding it read as the whole creature
    /// shrinking or growing at once; drawn between the two, it comes over a
    /// third a feeding ([`Morph::stance_blend`]).
    pub stance_was: Stance,
    pub settled: u8,
    /// **Stages passed once grown** (systems morph cut H): a morph at full
    /// growth that eats a part which moves it nowhere visible -- it has come
    /// to be the creature it was fed -- is not finished; it passes a stage
    /// ([`Morph::mature`]), larger each time, up to `MorphStages`. Growth
    /// before it is the young one's; this is what comes after, so that
    /// feeding a grown morph is never a meal that changes nothing.
    pub tier: u8,
    /// **How much creature it has eaten** since its egg, in metres of
    /// creature ([`Morph::fill`]), saturating: what swells it, so that every
    /// part makes it bigger and a big creature's part bigger than a small
    /// one's. In the padding of the value: no bytes of the `World`.
    pub heft: u8,
}

impl Morph {
    /// What a morph that has eaten no egg is of.
    pub const UNFORMED: u8 = u8::MAX;

    /// Feedings a new stance takes to come all the way over.
    pub const SETTLING: u8 = 3;

    /// An egg, hatched: the creature's young.
    pub fn hatch(egg: &Genome, seat: u8) -> Morph {
        Morph {
            genome: *egg,
            growth: crate::tuning::morph_born(),
            generation: 0,
            of: Morph::UNFORMED,
            seat,
            stance_was: egg.stance,
            settled: Morph::SETTLING,
            tier: 0,
            heft: 0,
        }
    }

    /// Whether it has reached full growth (what a stage needs).
    pub fn grown(&self) -> bool {
        // Growth comes in the Oven's steps and the last may stop a hair
        // short of one in 16.16: a hundredth is full.
        self.growth >= Fx::ONE.sub(Fx::ratio(1, 100))
    }

    /// Where it is, in a word: young until grown, then a stage a meal.
    pub fn stage(&self) -> &'static str {
        const WORDS: [&str; 4] = ["grown", "elder", "great", "ancient"];
        if !self.grown() {
            return "young";
        }
        WORDS[(self.tier as usize).min(WORDS.len() - 1)]
    }

    /// **A stage past growth**: its size up by `MorphElder`, one more tier.
    /// Nothing happens past `MorphStages`. Returns whether it passed one.
    pub fn mature(&mut self) -> bool {
        if !self.grown() || self.tier as i32 >= crate::tuning::morph_stages() {
            return false;
        }
        self.tier += 1;
        let size = self.genome.sliders.size.add(crate::tuning::morph_elder());
        self.genome.sliders.set(super::Slider::Size, size);
        true
    }

    /// Fed an egg of species `of`: it starts over as that creature, young.
    pub fn eat_egg(&mut self, egg: &Genome, of: u8) {
        *self = Morph {
            of,
            ..Morph::hatch(egg, self.seat)
        };
    }

    /// This feeding's dice.
    fn rng(&self) -> Rng {
        Rng::new(
            self.genome.fingerprint()
                ^ (self.generation as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                ^ (self.seat as u64) << 56,
        )
    }

    /// Fed a trophy of `kind` from `donor`: a generation.
    pub fn eat(&mut self, kind: TrophyKind, donor: &Genome) -> Feeding {
        let before = self.genome;
        let trophy = Trophy {
            kind,
            donor: *donor,
        };
        let was_grown = self.grown();
        let mut rng = self.rng();
        let out = cross::feed(&before, &trophy, &mut rng);
        self.genome = out.genome;
        if self.genome.stance != before.stance {
            // From where it stood: a stance still coming over starts the
            // next from the one it came from, at the share it had reached
            // -- near enough, and never a jump the other way.
            if self.settled * 2 >= Morph::SETTLING {
                self.stance_was = before.stance;
            }
            self.settled = 1;
        } else if self.settled < Morph::SETTLING {
            self.settled += 1;
        }
        self.generation = self.generation.saturating_add(1);
        self.growth = self.growth.add(crate::tuning::morph_grows()).min(Fx::ONE);
        // Grown and moved nowhere by this part: it passes a stage instead,
        // which is a visible change of its own (its size).
        if was_grown && !cross::visible(&before, &self.genome) {
            self.mature();
        }
        changes(&before, &self.genome, Some(kind))
    }

    /// While a stance is coming over: the body as it stood before -- the
    /// genome it is drawn as, in its old stance, made to stand -- and the
    /// share of the way to the new one, a third a feeding. None once it
    /// has come all the way.
    pub fn stance_blend(&self) -> Option<(Genome, Fx)> {
        if self.settled >= Morph::SETTLING || self.stance_was == self.genome.stance {
            return None;
        }
        let mut was = self.shown();
        was.stance = self.stance_was;
        super::plan::repair(&mut was);
        Some((was, Fx::ratio(self.settled as i32, Morph::SETTLING as i32)))
    }

    /// It has eaten a part of a creature `metres` long (at least one).
    pub fn fill(&mut self, metres: Fx) {
        let m = metres.to_int().clamp(1, u8::MAX as i32) as u8;
        self.heft = self.heft.saturating_add(m);
    }

    /// **What its meals add to its size**, on the size slider: toward
    /// `MorphSwell` as it eats, half way at `MorphSwellHalf` metres of
    /// creature. It never goes down and never passes the knob, so every part
    /// swells it and no diet grows it without end.
    pub fn swell(&self) -> Fx {
        let h = Fx::from_int(self.heft as i32);
        let half = crate::tuning::morph_swell_half().max(Fx::ONE);
        crate::tuning::morph_swell().mul(h.div(h.add(half)))
    }

    /// The genome it is drawn and moves as: its size scaled by how grown
    /// it is -- a young one is small -- and swelled by what it has eaten.
    pub fn shown(&self) -> Genome {
        let mut g = self.genome;
        // The swelling may pass the slider's end by its own knob, so that a
        // morph of the biggest creature still grows.
        g.sliders.size = g.sliders.size.mul(self.growth).add(self.swell());
        g
    }
}

/// Everything a player would see differ between `a` and `b`: the one
/// definition of a visible change, which [`cross::visible`] asks too.
pub fn changes(a: &Genome, b: &Genome, trophy: Option<TrophyKind>) -> Feeding {
    let mut f = Feeding {
        trophy,
        ..Feeding::default()
    };
    if a.stance != b.stance {
        f.push(Line::Stance(b.stance));
    }
    if a.head != b.head {
        f.push(Line::Head(b.head));
    }
    if a.segments.tail != b.segments.tail {
        f.push(Line::Tail(b.segments.tail));
    }
    if a.segments.thorax != b.segments.thorax || a.segments.abdomen != b.segments.abdomen {
        f.push(Line::Segments);
    }
    for i in 0..STATIONS {
        match (a.limbs[i], b.limbs[i]) {
            (Some(x), Some(y)) if x.build != y.build || x.role != y.role => {
                f.push(Line::Limb(i, y.build, y.role));
            }
            (Some(x), Some(y)) if x.tip != y.tip => f.push(Line::Tip(i, y.tip)),
            (None, Some(y)) => f.push(Line::NewLimb(i, y.build)),
            (Some(_), None) => f.push(Line::LostLimb(i)),
            _ => {}
        }
    }
    if a.minors.jaw != b.minors.jaw {
        f.push(Line::Jaw(b.minors.jaw));
    }
    if a.minors.crown != b.minors.crown {
        f.push(Line::Crown(b.minors.crown));
    }
    if a.minors.tail_tip != b.minors.tail_tip {
        f.push(Line::TailTip(b.minors.tail_tip));
    }
    if a.minors.hide != b.minors.hide {
        f.push(Line::Hide(b.minors.hide));
    }
    if a.minors.back != b.minors.back {
        f.push(Line::Back);
    }
    let (ca, cb) = (assess(a).caps, assess(b).caps);
    if ca.flies != cb.flies {
        f.push(Line::Flies(cb.flies));
    }
    if ca.burrows != cb.burrows {
        f.push(Line::Burrows(cb.burrows));
    }
    let d = b.sliders.size.sub(a.sliders.size);
    if d.abs() >= fx(1, 10) {
        f.push(Line::Size(d));
    }
    f
}
