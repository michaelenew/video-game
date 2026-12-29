//! **The morph, in the snapshot** (systems lead, `docs/world/systems/bytes-plan-morph.md`).
//!
//! Until 2026-12-16 a seat's morph lived outside the `World`, in the player's
//! own game (`tend::Kept`), and everything that *decided* an outcome -- when it
//! eats, what a meal lends, what it has grown into -- was applied round
//! `advance` rather than inside it. A rollback, or a second machine, would not
//! have seen a lent virtue. This is the same state, held where the frame
//! reads it: **a [`MorphSeat`] per seat** (eight, [`MAX_PLAYERS`]: any seat can
//! hold a morph), plain, no packing.
//!
//! What is here is what decides: the body ([`Morph`]), how hungry it is
//! ([`Appetite`]), the last second of fighting counted, what a meal lent
//! ([`Lent`]), what it has eaten (a count a species, and which was last), its
//! meals, and the **bag** the parts it will be fed are carried in. What stays
//! in `tend` is what only decides what is said and drawn: the words, where the
//! cage stands and where the morph walks, the refusals told, the blows counted.
//!
//! **Inside `advance`**, for a seat that has a morph and no other:
//!
//! - a part picked up from the floor ([`World::step_keep`]) goes into its bag,
//!   and one set down ([`Destination::SetDown`]) comes out of it, onto the
//!   floor ahead of it: one [`Item`], the one `keep::Loose` and the Novice's
//!   kit use;
//! - a feeding is an input ([`Destination::Feed`]): the item is looked up in
//!   *this seat's bag*, so a forged word for a part it does not hold changes
//!   nothing, and it eats only if it is hungry;
//! - **the fighting seconds are counted here** ([`World::morph_after`]): a
//!   second counts if any creature lost health in it while something of the
//!   seat's was at work -- a blow of its own near the creature, or anything it
//!   owns in the world, or a bleed it opened -- once a second however many
//!   creatures or hits;
//! - **the lent virtue is applied here**: an Edge adds a share to a creature's
//!   lost health, a Ward gives back a share of a hit taken.
//!
//! Every value is clamped to the Oven's bounds as the frame reads it
//! ([`MorphSeat::clamp`]), so a snapshot from elsewhere cannot hold a morph
//! the rules could not have made. A seat with no morph ([`MorphSeat::has`]
//! false) ignores all of it, and **is not hashed**: a world with no morph
//! hashes exactly as it did before there was one.

use crate::appetite::{Appetite, Lent, Virtue};
use crate::breed::archetypes;
use crate::breed::morph::{Feeding, Morph};
use crate::critter::MAX_CRITTERS;
use crate::fixed::Fx;
use crate::keep::{Item, Refusal};
use crate::math::V3;
use crate::monster::MAX_MONSTERS;
use crate::species::{self, SpeciesId};
use crate::state::{Action, Fnv, MAX_PLAYERS, World};
use crate::tuning as t;

/// Parts a seat can carry at once.
pub const BAG: usize = 8;

/// **What the wreck holds for a morph**, in the order of
/// `underfall::wreck::PARTS` (where each lies): an egg, three of the same easy
/// part (what a spammer would feed), a feather and a horn. A seat's
/// [`MorphSeat::taken`] says which it has taken.
pub const WRECK: [Item; 6] = [
    Item::Trophy(crate::breed::cross::TrophyKind::Chitin, SpeciesId::MANTIS),
    Item::Trophy(crate::breed::cross::TrophyKind::Tooth, SpeciesId::GNAWERS),
    Item::Trophy(crate::breed::cross::TrophyKind::Tooth, SpeciesId::GNAWERS),
    Item::Trophy(crate::breed::cross::TrophyKind::Tooth, SpeciesId::GNAWERS),
    Item::Trophy(
        crate::breed::cross::TrophyKind::Feather,
        SpeciesId::GALEWING,
    ),
    Item::Trophy(crate::breed::cross::TrophyKind::Horn, SpeciesId::HORNBACK),
];

/// No species: [`MorphSeat::last`] before it has eaten.
pub const NO_SPECIES: u8 = u8::MAX;

/// One seat's morph, and everything that decides what it does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MorphSeat {
    /// Whether this seat has a morph at all. Without one nothing here is read
    /// or hashed.
    pub has: bool,
    pub morph: Morph,
    /// How hungry: whether it has eaten, and the seconds fought since.
    pub appetite: Appetite,
    /// The second (`frame / 60`) last counted, **plus one**, so that a second
    /// counts once and `0` is none.
    pub counted: u32,
    /// What the last meal lends, and until when.
    pub lent: Option<Lent>,
    /// Meals eaten since its egg (saturating).
    pub meals: u16,
    /// What the Ward turned back this frame, for the one who tells it. Said
    /// by `tend`, **not hashed**: emptied every frame, like `World::picked`.
    pub turned: u16,
    /// The damage this seat's own blows drew from creatures this frame, before
    /// any edge was added: what `tend` counts blows by. Said, **not hashed**.
    pub drew: u16,
    /// Parts eaten since its egg, by species id (saturating).
    pub eaten: [u8; species::COUNT],
    /// The species eaten last: what wins a tie in [`MorphSeat::leaning`].
    pub last: u8,
    /// What it will be fed.
    pub bag: [Option<Item>; BAG],
    /// **Which of the wreck's parts ([`WRECK`]) this seat has taken**, a bit
    /// each: the sim decides it (`World::take_part`), from a take word that
    /// names nothing. In the padding of the seat: no bytes of the `World`.
    pub taken: u8,
}

/// What one meal was, for the one who tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Meal {
    pub item: Item,
    /// What the part changed (an egg changes none: it starts over).
    pub feeding: Feeding,
    /// It passed a stage with this part.
    pub passed: bool,
    /// It was grown before this part.
    pub was_grown: bool,
    /// The species whose genome the part was eaten as (the leaning one, once
    /// grown).
    pub from: SpeciesId,
    /// Whether `from` has a genome of its own, or is stood in for.
    pub own: bool,
    /// What it lends now, for a trophy.
    pub virtue: Option<Virtue>,
}

/// The genome a species' parts are eaten as, and whether it is its own.
///
/// The lakestilts and the brackenmaw are not in the bred cast, but the
/// creature lead wrote each a genome ([`archetypes::LAKESTILT`],
/// [`archetypes::BRACKENMAW`]), and their parts are eaten as those: the
/// brackenmaw's claw is a 5.5 m hunter's, with its hooked forepaws. Anything
/// else with no genome (a dev pack) is eaten as the gnawers it hatched from.
pub fn donor_genome(s: SpeciesId) -> (&'static crate::breed::Genome, bool) {
    if let Some(g) = archetypes::of_species(s) {
        return (g, true);
    }
    match s {
        SpeciesId::BRACKENMAW => (&archetypes::BRACKENMAW, true),
        SpeciesId::LAKESTILTS => (&archetypes::LAKESTILT, true),
        _ => (&archetypes::GNAWER, false),
    }
}

/// How long a creature of species `s` is, nose to rump, metres: what a part
/// of it is worth to a morph ([`Morph::fill`]).
pub fn bulk_of(s: SpeciesId) -> Fx {
    crate::breed::build::length_m(donor_genome(s).0.sliders.size)
}

impl Morph {
    /// **A part of `of`, eaten**: the one rule of what a meal of a trophy
    /// does to a body, for the world's morph and for a game's own copy of
    /// one (`game::bag`). A generation toward `toward` (the part's own
    /// creature, or for a grown morph the one it has eaten most), and
    /// swelled by the size of the creature the part came off.
    pub fn eat_part(
        &mut self,
        kind: crate::breed::cross::TrophyKind,
        of: SpeciesId,
        toward: SpeciesId,
    ) -> Feeding {
        let feeding = self.eat(kind, donor_genome(toward).0);
        self.fill(bulk_of(of));
        feeding
    }
}

impl MorphSeat {
    /// A seat with no morph: nothing in it is read.
    pub const NONE: MorphSeat = MorphSeat {
        has: false,
        morph: Morph {
            genome: archetypes::GNAWER,
            growth: Fx::ZERO,
            generation: 0,
            of: Morph::UNFORMED,
            seat: 0,
            stance_was: archetypes::GNAWER.stance,
            settled: Morph::SETTLING,
            tier: 0,
            heft: 0,
        },
        appetite: Appetite {
            fed: false,
            fought: 0,
        },
        counted: 0,
        lent: None,
        meals: 0,
        turned: 0,
        drew: 0,
        eaten: [0; species::COUNT],
        last: NO_SPECIES,
        bag: [None; BAG],
        taken: 0,
    };

    /// The wreck rescue has no species until it eats.
    pub fn unformed(seat: usize) -> Self {
        let mut m = Self::wake(seat);
        m.morph.of = Morph::UNFORMED;
        m
    }

    /// Standalone morph trials and older saves start with a young gnawer.
    pub fn wake(seat: usize) -> MorphSeat {
        let base = archetypes::of_species(SpeciesId::GNAWERS)
            .copied()
            .unwrap_or(archetypes::RIDGEBACK);
        let mut morph = Morph::hatch(&base, seat.min(MAX_PLAYERS - 1) as u8);
        morph.of = SpeciesId::GNAWERS.0;
        MorphSeat {
            has: true,
            morph,
            ..MorphSeat::NONE
        }
    }

    /// What it has eaten most of, if it has eaten. **A tie goes to the
    /// species eaten last** (it was the earlier-eaten before the morph went
    /// into the snapshot); a tie among others, to the lower id.
    pub fn leaning(&self) -> Option<(SpeciesId, u32)> {
        let top = *self.eaten.iter().max()?;
        if top == 0 {
            return None;
        }
        let last = self.last as usize;
        let pick = if last < self.eaten.len() && self.eaten[last] == top {
            last
        } else {
            self.eaten.iter().position(|&n| n == top)?
        };
        Some((SpeciesId(pick as u8), top as u32))
    }

    fn tally(&mut self, s: SpeciesId) {
        if let Some(n) = self.eaten.get_mut(s.0 as usize) {
            *n = n.saturating_add(1);
            self.last = s.0;
        }
    }

    /// Parts in the bag.
    pub fn carried(&self) -> usize {
        self.bag.iter().flatten().count()
    }

    /// The bag, in order.
    pub fn items(&self) -> impl Iterator<Item = Item> + '_ {
        self.bag.iter().flatten().copied()
    }

    /// Whether another part will fit.
    pub fn has_room(&self) -> bool {
        self.bag[BAG - 1].is_none()
    }

    /// Put a part in the bag (an egg or a trophy: never the Novice's gear);
    /// whether it fit.
    pub fn put(&mut self, item: Item) -> bool {
        // Gear is never eaten, and **an egg is not food for a morph in the
        // world**: it has no egg to start over from (2026-12-28).
        if matches!(item, Item::Gear(_) | Item::Egg(_)) {
            return false;
        }
        match self.bag.iter_mut().find(|s| s.is_none()) {
            Some(slot) => {
                *slot = Some(item);
                true
            }
            None => false,
        }
    }

    /// Which slot (0-based) holds `item` first, counting only the filled.
    pub fn slot_of(&self, item: Item) -> Option<usize> {
        self.items().position(|i| i == item)
    }

    /// Take the `n`th part out of the bag (0-based; the bag is kept packed
    /// to the front), the ones after it closing up.
    pub fn take_out(&mut self, n: usize) -> Option<Item> {
        let item = self.bag.get(n).copied().flatten()?;
        for j in n..BAG - 1 {
            self.bag[j] = self.bag[j + 1];
        }
        self.bag[BAG - 1] = None;
        Some(item)
    }

    /// Hold every value to what the Oven allows: growth at most one, a stage
    /// at most `MorphStages`, the seconds fought at most `MorphFight`, and a
    /// lent virtue no further off than `MorphVirtue` frames from `frame`. A
    /// bag is packed to the front.
    pub fn clamp(&mut self, frame: u32) {
        self.morph.growth = self.morph.growth.max(Fx::ZERO).min(Fx::ONE);
        self.morph.tier = self.morph.tier.min(t::morph_stages().clamp(0, 255) as u8);
        self.appetite.fought = self.appetite.fought.clamp(0, t::morph_fight().max(0));
        if let Some(l) = self.lent.as_mut() {
            l.until = l
                .until
                .min(frame.saturating_add(t::morph_virtue().max(0) as u32));
        }
        if self.last != NO_SPECIES && self.last as usize >= species::COUNT {
            self.last = NO_SPECIES;
        }
        // Packed: a hole closes, an egg or trophy only.
        let mut packed = [None; BAG];
        let mut n = 0;
        for i in self.bag.iter().flatten() {
            if !matches!(i, Item::Gear(_)) {
                packed[n] = Some(*i);
                n += 1;
            }
        }
        self.bag = packed;
        self.taken &= (1u8 << WRECK.len()) - 1;
    }

    /// Whether it would eat now.
    pub fn ask(&self) -> Result<(), Refusal> {
        self.appetite.ask()
    }

    /// **It eats the `n`th part in the bag** (0-based): out of the bag, the
    /// appetite sated, a meal counted, and the part's effect on the body --
    /// an egg starts it over as that creature's young, a trophy is a
    /// generation (a grown morph is pulled toward what it has eaten most) and
    /// lends its virtue from `frame`. Nothing is asked of its hunger here:
    /// [`MorphSeat::feed`] asks it. `None` if there is nothing at `n` or it is
    /// the Novice's gear.
    pub fn eat_slot(&mut self, n: usize, frame: u32) -> Option<Meal> {
        let item = self.items().nth(n)?;
        if matches!(item, Item::Gear(_)) {
            return None;
        }
        self.take_out(n)?;
        self.appetite.ate();
        self.meals = self.meals.saturating_add(1);
        let mut meal = Meal {
            item,
            feeding: Feeding::default(),
            passed: false,
            was_grown: self.morph.grown(),
            from: SpeciesId::GNAWERS,
            own: true,
            virtue: None,
        };
        match item {
            Item::Egg(s) => {
                meal.from = s;
                if let Some(g) = archetypes::of_species(s) {
                    self.morph.eat_egg(g, s.0);
                }
                self.eaten = [0; species::COUNT];
                self.last = NO_SPECIES;
            }
            Item::Trophy(k, s) => {
                self.tally(s);
                // A grown morph is pulled toward what it has eaten most, not
                // only toward this part's creature: that is what it is turning
                // into. A young one takes each part as it comes.
                let grown = self.morph.grown();
                let lean = self.leaning().map_or(s, |(l, _)| l);
                let from = if grown { lean } else { s };
                let own = donor_genome(from).1;
                let tier = self.morph.tier;
                meal.feeding = self.morph.eat_part(k, s, from);
                if self.morph.of == Morph::UNFORMED {
                    self.morph.of = s.0;
                }
                meal.passed = self.morph.tier > tier;
                meal.from = from;
                meal.own = own;
                let l = Lent::of(k, frame);
                meal.virtue = Some(l.virtue);
                self.lent = Some(l);
            }
            Item::Gear(_) => {}
        }
        Some(meal)
    }

    /// **A feeding, as the world has it**: `item` must be in this bag, and the
    /// morph hungry. The first of its kind in the bag is the one eaten.
    pub fn feed(&mut self, item: Item, frame: u32) -> Result<Meal, Refusal> {
        let n = self.slot_of(item).ok_or(Refusal::Empty)?;
        self.ask()?;
        self.eat_slot(n, frame).ok_or(Refusal::Empty)
    }

    /// What goes into the checksum: everything but what is only told.
    fn hash(&self, h: &mut Fnv) {
        let m = &self.morph;
        h.write_u64(m.genome.fingerprint());
        h.write_u32(m.growth.raw() as u32);
        h.write_u32(m.generation as u32 | (m.of as u32) << 16 | (m.seat as u32) << 24);
        h.write_u32(
            m.stance_was as u32
                | (m.settled as u32) << 8
                | (m.tier as u32) << 16
                | (m.heft as u32) << 24,
        );
        h.write_u32(self.appetite.fed as u32);
        h.write_u32(self.appetite.fought as u32);
        h.write_u32(self.counted);
        match self.lent {
            Some(l) => {
                h.write_u32(1 | (l.virtue as u32) << 8);
                h.write_u32(l.until);
            }
            None => h.write_u32(0),
        }
        h.write_u32(self.meals as u32 | (self.last as u32) << 16 | (self.taken as u32) << 24);
        for c in self.eaten.chunks(4) {
            let mut w = [0u8; 4];
            w[..c.len()].copy_from_slice(c);
            h.write_u32(u32::from_le_bytes(w));
        }
        for i in self.bag {
            h.write_u32(match i {
                None => 0,
                Some(Item::Egg(s)) => 1 | (s.0 as u32) << 8,
                Some(Item::Trophy(k, s)) => 2 | (k as u32) << 8 | (s.0 as u32) << 16,
                Some(Item::Gear(p)) => 3 | p.code() << 8,
            });
        }
    }
}

/// What the world looked like going into a frame, for the morph's reading of
/// what the frame did: creatures' health, who owned something at work, who
/// was mid-blow, and every seat's health.
#[derive(Clone, Copy)]
pub(crate) struct Seen {
    monsters: [Option<i32>; MAX_MONSTERS],
    critters: [i16; MAX_CRITTERS],
    owned: u8,
    blow: u8,
    hp: [i32; MAX_PLAYERS],
}

impl World {
    /// On the landing between the wagon tongue and the scattered crates.
    pub fn waiting_morph(&self, seat: usize) -> Option<V3> {
        let p = self.players.get(seat)?;
        if self.arena != crate::arena::ArenaId::UNDERFALL
            || p.class != crate::Class::Recruit
            || self.morphs[seat].has
        {
            return None;
        }
        use crate::underfall::wreck::{HULK, HULK_FLOOR};
        Some(
            V3::new(
                Fx::from_int(HULK.0 - 6),
                Fx::from_int(HULK_FLOOR),
                Fx::from_int(HULK.1 - 2),
            )
            .sub(self.map_origin()),
        )
    }

    pub fn can_befriend(&self, seat: usize) -> bool {
        self.waiting_morph(seat).is_some_and(|at| {
            let p = self.players[seat];
            let gap = p.pos.sub(at);
            p.health > 0
                && gap.flat_len() <= crate::tuning::morph_offer_reach()
                && gap.y.abs() <= crate::tuning::morph_offer_height()
        })
    }

    /// Whether any seat has a morph: when none does, the frame does nothing
    /// for them and costs nothing.
    pub fn any_morph(&self) -> bool {
        self.morphs.iter().any(|m| m.has)
    }

    /// A seat's morph, if it has one.
    pub fn morph_of(&self, seat: usize) -> Option<&MorphSeat> {
        self.morphs.get(seat).filter(|m| m.has)
    }

    /// **Seat `seat` wakes with a morph** (level setup, as a cage is
    /// opened): a young, formless one, hungry for its first meal, with an
    /// empty bag. Whatever it had is gone.
    pub fn wake_morph(&mut self, seat: usize) {
        if let Some(m) = self.morphs.get_mut(seat) {
            *m = MorphSeat::wake(seat);
        }
    }

    /// A part handed to the bag outside a frame: what a level's own setup
    /// (the wreck's parts, which are not in `loose`) does, as walking onto a
    /// kill's part does inside one. Whether it fit.
    pub fn put_in_bag(&mut self, seat: usize, item: Item) -> bool {
        self.morphs
            .get_mut(seat)
            .filter(|m| m.has)
            .is_some_and(|m| m.put(item))
    }

    /// **Seat `i` takes the wreck's part within reach** (`Destination::Take`,
    /// which names nothing): the nearest of [`WRECK`] not yet taken, within
    /// [`t::morph_reach`] along the floor and a body's height, in the
    /// Underfall, into the bag if there is room. The sim finds the part; the
    /// word cannot name one, so a forged word changes nothing. Whether one
    /// was taken.
    pub(crate) fn take_part(&mut self, i: usize) -> bool {
        if self.players[i].health <= 0
            || !self.morphs[i].has
            || !crate::underfall::is(self.arena)
            || !self.morphs[i].has_room()
        {
            return false;
        }
        let me = self.players[i].pos;
        let origin = self.map_origin();
        let reach = t::morph_reach();
        let mut best: Option<(usize, Fx)> = None;
        for (k, at) in crate::underfall::wreck::parts().iter().enumerate() {
            if self.morphs[i].taken >> k & 1 != 0 {
                continue;
            }
            let at = at.sub(origin);
            let gap = at.sub(me).flat_len();
            if gap.raw() <= reach.raw()
                && at.y.sub(me.y).abs().raw() <= t::body_height().raw()
                && best.is_none_or(|(_, g)| gap.raw() < g.raw())
            {
                best = Some((k, gap));
            }
        }
        let Some((k, _)) = best else { return false };
        if !self.morphs[i].put(WRECK[k]) {
            return false;
        }
        self.morphs[i].taken |= 1 << k;
        true
    }

    /// Seat `i` fed its morph `item` (`Destination::Feed`).
    pub(crate) fn morph_feed(&mut self, i: usize, item: Item) {
        if self.players[i].health <= 0 {
            return;
        }
        let frame = self.frame;
        self.morphs[i].clamp(frame);
        let _ = self.morphs[i].feed(item, frame);
    }

    /// Seat `i` sets down `item` from its bag (`Destination::SetDown`), on the
    /// floor ahead of it, out of reach of itself so that it is not picked up
    /// again at once; if there is no room on the floor, it keeps it.
    pub(crate) fn morph_set_down(&mut self, i: usize, item: Item) {
        if self.players[i].health <= 0 || !self.morphs[i].has {
            return;
        }
        let frame = self.frame;
        self.morphs[i].clamp(frame);
        let Some(n) = self.morphs[i].slot_of(item) else {
            return;
        };
        let p = &self.players[i];
        let flat = V3::new(p.facing.x, Fx::ZERO, p.facing.z);
        let len = flat.len();
        let dir = if len.raw() > 0 {
            flat.scale(Fx::ONE.div(len))
        } else {
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
        };
        let ahead = p.pos.add(dir.scale(t::part_reach().add(t::pickup_reach())));
        let at = V3::new(ahead.x, self.terrain().ground_under(ahead), ahead.z);
        if self.lay(item, at) {
            self.morphs[i].take_out(n);
        }
    }

    /// Who owns something at work in the world, a bit a seat: an effect, a
    /// bolt, a gust, a shard, a patch of ground, a creature bleeding from a
    /// bleed it opened. What lets a caster's damage, which lands long after
    /// and far from the cast, be hers.
    fn owners(&self) -> u8 {
        let mut m = 0u8;
        let mut set = |o: u8| {
            if (o as usize) < MAX_PLAYERS {
                m |= 1 << o;
            }
        };
        self.effects.iter().flatten().for_each(|e| set(e.owner));
        self.bolts.iter().flatten().for_each(|b| set(b.owner));
        self.gusts.iter().flatten().for_each(|g| set(g.owner));
        self.debris.iter().flatten().for_each(|d| set(d.owner));
        self.ground
            .iter()
            .filter(|g| g.live())
            .for_each(|g| set(g.owner));
        self.monsters
            .iter()
            .flatten()
            .filter(|b| b.bleeding > 0)
            .for_each(|b| set(b.bled_by));
        m
    }

    /// The world going into a frame, as far as the morphs read it. Only when
    /// some seat has a morph.
    pub(crate) fn morph_seen(&self) -> Option<Seen> {
        if !self.any_morph() {
            return None;
        }
        let mut blow = 0u8;
        for (i, p) in self.players.iter().enumerate() {
            if matches!(p.action, Action::Active { .. }) {
                blow |= 1 << i;
            }
        }
        Some(Seen {
            monsters: core::array::from_fn(|k| self.monsters[k].as_ref().map(|m| m.health)),
            critters: core::array::from_fn(|k| self.critters.all[k].health),
            owned: self.owners(),
            blow,
            hp: core::array::from_fn(|i| self.players[i].health),
        })
    }

    /// **What the frame did, read for every seat that has a morph**: the
    /// edge on the blows it landed, the fighting second counted, the ward on
    /// the hits it took, a lent virtue run out. `seen` is the world going in.
    pub(crate) fn morph_after(&mut self, seen: &Seen) {
        let frame = self.frame;
        let close = t::morph_sense();
        let has: [bool; MAX_PLAYERS] = core::array::from_fn(|i| self.morphs[i].has);
        for i in 0..MAX_PLAYERS {
            if has[i] {
                self.morphs[i].clamp(frame);
                self.morphs[i].turned = 0;
                self.morphs[i].drew = 0;
            }
        }
        // The blood each seat drew this frame, and the edge on it. Only what
        // the seat's own blow did: a creature hurting another is not blood on
        // its hands, so a hit counts while a blow is active and the creature
        // is near. One creature is cut by one edge, the first seat's.
        let mine: [bool; MAX_PLAYERS] = core::array::from_fn(|i| {
            has[i]
                && (seen.blow >> i & 1 != 0
                    || matches!(self.players[i].action, Action::Active { .. }))
        });
        let near =
            |w: &World, i: usize, at: V3| at.sub(w.players[i].pos).flat_len().raw() <= close.raw();
        let mut drawn = [0i32; MAX_PLAYERS];
        let mut lost = false;
        for (k, was) in seen.monsters.iter().enumerate() {
            let (Some(was), Some((health, at))) =
                (*was, self.monsters[k].as_ref().map(|m| (m.health, m.pos)))
            else {
                continue;
            };
            if health >= was {
                continue;
            }
            lost = true;
            let dealt = was - health;
            let mut cut = false;
            for i in 0..MAX_PLAYERS {
                if mine[i] && near(self, i, at) {
                    drawn[i] += dealt;
                    if !cut && let Some(l) = self.morphs[i].lent {
                        cut = true;
                        let more = l.extra(frame, dealt);
                        // A blow that killed stays a kill: the edge cuts only
                        // what the blow left standing -- and may finish it,
                        // through the death a blow's own damage goes through
                        // (`Monster::take_extra`), so the part drops.
                        if let Some(now) = self.monsters[k].as_mut()
                            && now.alive()
                        {
                            now.take_extra(more);
                        }
                    }
                }
            }
        }
        for k in 0..MAX_CRITTERS {
            let was = seen.critters[k];
            let (health, at) = (self.critters.all[k].health, self.critters.all[k].pos);
            if health >= was || was <= 0 {
                continue;
            }
            lost = true;
            let dealt = (was - health) as i32;
            let mut cut = false;
            for i in 0..MAX_PLAYERS {
                if mine[i] && near(self, i, at) {
                    drawn[i] += dealt;
                    if !cut && let Some(l) = self.morphs[i].lent {
                        cut = true;
                        let more = l.extra(frame, dealt);
                        let left = self.critters.all[k].health as i32;
                        if more >= left && left > 0 {
                            // The edge finishes it: the pack's own door for a
                            // blow that kills (`pack::hurt`), the death and
                            // its rout, with no shove.
                            let _ = crate::pack::hurt(
                                &mut self.pack,
                                &mut self.critters,
                                k,
                                left,
                                V3::ZERO,
                                Fx::ZERO,
                                Fx::ZERO,
                                crate::pack::By::NOBODY,
                            );
                        } else if left > 0 {
                            self.critters.all[k].health = (left - more.max(0)) as i16;
                        }
                    }
                }
            }
        }
        // **Fighting time is what fills it** (systems morph cut M): a blow
        // count starved the caster. A second counts if any creature lost
        // health in it while something of the seat's own was at work.
        let owned = seen.owned | self.owners();
        for i in 0..MAX_PLAYERS {
            if !has[i] {
                continue;
            }
            let hers = drawn[i] > 0 || (lost && owned >> i & 1 != 0);
            let second = frame / 60 + 1;
            let m = &mut self.morphs[i];
            m.drew = drawn[i].clamp(0, u16::MAX as i32) as u16;
            if hers && m.counted != second {
                m.counted = second;
                m.appetite.fought_for(1);
                m.appetite.fought = m.appetite.fought.min(t::morph_fight().max(0));
            }
            // The ward on a hit taken.
            let (hp, was) = (self.players[i].health, seen.hp[i]);
            if let Some(l) = m.lent
                && hp > 0
                && hp < was
            {
                let back = l.turned(frame, was - hp);
                if back > 0 {
                    let full = self.players[i].full_health();
                    self.players[i].health = (hp + back).min(full);
                    m.turned = back.clamp(0, u16::MAX as i32) as u16;
                }
            }
            if let Some(l) = m.lent
                && !l.holds(frame)
            {
                m.lent = None;
            }
        }
    }

    /// The morphs, into the checksum: **only for a seat that has one**, and
    /// only if any does.
    pub(crate) fn hash_morphs(&self, h: &mut Fnv) {
        if !self.any_morph() {
            return;
        }
        h.write_u32(0x40E9);
        for (i, m) in self.morphs.iter().enumerate() {
            if m.has {
                h.write_u32(i as u32);
                m.hash(h);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appetite::Lent;
    use crate::breed::cross::TrophyKind;
    use crate::class::Class;
    use crate::valley::{self, ranges};

    /// A lent Edge cuts what a blow left standing, may finish it, and never
    /// keeps alive what the blow killed: raised to 1 hp, a dead creature drew
    /// blood on every frame after, each second counted, each meal lent
    /// another Edge.
    #[test]
    fn a_lent_edge_never_keeps_alive_a_creature_a_blow_killed() {
        let r = ranges::RANGES
            .iter()
            .find(|r| r.species == SpeciesId::MANTIS)
            .unwrap();
        let mut w = World::arrive(
            [Class::Champion],
            valley::Journey::default(),
            r.arena,
            Some(0),
            1,
        );
        w.wake_morph(0);
        w.morphs[0].lent = Some(Lent::of(TrophyKind::Tooth, w.frame));
        let at = w.players[0].pos;
        w.monsters[0].as_mut().unwrap().pos = at;
        w.monsters[0].as_mut().unwrap().health = 100;
        let mut seen = w.morph_seen().unwrap();
        seen.blow |= 1;
        // The blow leaves it standing: the edge cuts further, to 1 at most.
        w.monsters[0].as_mut().unwrap().health = 50;
        w.morph_after(&seen);
        let h = w.monsters[0].as_ref().unwrap().health;
        assert!(
            h > 0 && h < 50,
            "the edge cut a creature left standing: {h}"
        );
        // The blow kills: it stays dead, and the edge adds nothing.
        w.monsters[0].as_mut().unwrap().health = 100;
        let mut seen = w.morph_seen().unwrap();
        seen.blow |= 1;
        w.monsters[0].as_mut().unwrap().health = -5;
        w.morph_after(&seen);
        assert_eq!(w.monsters[0].as_ref().unwrap().health, -5);
        assert!(!w.monsters[0].as_ref().unwrap().alive());
    }

    /// **The Edge can finish a creature**: a blow leaves it at 1 hp and the
    /// edge takes it through the death a blow's own damage goes through, so it
    /// is dead for the frame after and its part is laid where it fell.
    #[test]
    fn a_lent_edge_finishes_a_creature_and_it_drops_its_part() {
        let r = ranges::RANGES
            .iter()
            .find(|r| r.species == SpeciesId::MANTIS)
            .unwrap();
        let mut w = World::arrive(
            [Class::Champion],
            valley::Journey::default(),
            r.arena,
            Some(0),
            1,
        );
        w.loose = [None; crate::keep::LOOSE];
        w.wake_morph(0);
        w.morphs[0].lent = Some(Lent::of(TrophyKind::Tooth, w.frame));
        let at = w.players[0].pos;
        w.monsters[0].as_mut().unwrap().pos = at;
        w.monsters[0].as_mut().unwrap().health = 100;
        w.mourn(); // it is alive: so it can die
        let mut seen = w.morph_seen().unwrap();
        seen.blow |= 1;
        w.monsters[0].as_mut().unwrap().health = 1;
        w.morph_after(&seen);
        let m = w.monsters[0].as_ref().unwrap();
        assert!(!m.alive(), "the edge finished it: {}", m.health);
        assert!(matches!(m.doing, crate::monster::Doing::Dead));
        // The next frame's mourning lays its part, as for a blow's kill.
        w.mourn();
        assert!(
            w.loose
                .iter()
                .flatten()
                .any(|l| matches!(l.item, Item::Trophy(..))),
            "a creature the edge finished leaves its part"
        );
    }

    /// The same for a small body: the edge finishes a critter through the
    /// pack's own door, so it is dead, and its part is laid.
    #[test]
    fn a_lent_edge_finishes_a_critter_and_it_drops_its_part() {
        let r = ranges::RANGES
            .iter()
            .find(|r| r.species == SpeciesId::GNAWERS)
            .unwrap();
        let mut w = World::arrive(
            [Class::Champion],
            valley::Journey::default(),
            r.arena,
            Some(0),
            1,
        );
        w.loose = [None; crate::keep::LOOSE];
        w.wake_morph(0);
        w.advance([crate::input::Input::new(0)]);
        let i = (0..MAX_CRITTERS)
            .find(|i| w.critters.all[*i].alive())
            .expect("a live gnawer");
        w.morphs[0].lent = Some(Lent::of(TrophyKind::Tooth, w.frame));
        let at = w.critters.all[i].pos;
        w.players[0].pos = at;
        w.mourn();
        let mut seen = w.morph_seen().unwrap();
        seen.blow |= 1;
        w.critters.all[i].health = 1;
        seen.critters[i] = 40;
        w.morph_after(&seen);
        assert!(!w.critters.all[i].alive(), "the edge finished the critter");
        assert_eq!(w.critters.all[i].state, crate::critter::is::DEAD);
        w.mourn();
        assert!(
            w.loose
                .iter()
                .flatten()
                .any(|l| matches!(l.item, Item::Trophy(..))),
            "its part is laid"
        );
    }
}
