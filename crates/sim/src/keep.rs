//! **What you carry, and the morph** (the world's first use of breeding,
//! `docs/design/exploration/0022` §12).
//!
//! Every creature has an **egg**: it lies near the creature when its hunt
//! begins, and walking into it picks it up. A creature whose egg you carry
//! does not stop: it is roused at once, it hunts the one carrying it, and
//! the hunt cannot be walked away from -- it ends when the creature is
//! beaten, or when the carrier falls and drops the egg. A beaten creature
//! drops its **trophies**, picked up the same way.
//!
//! Each seat has a **morph** at heel that eats what you carry -- but the
//! morph, and what you carry besides eggs, are **not here** (2026-10-19).
//! They are each player's own, kept by their game (`game::bag`), and
//! using an item is an input like a move: both machines see "fed it a
//! Mantis feather" on the frame it was sent and agree it was eaten, never
//! having had to agree it was carried. The owner: *"I want to avoid bloat
//! in the state the players need to agree on since we're on a budget for
//! that."*
//!
//! **What is here** is what the fight itself reads. What lies on the floor
//! ([`Loose`], on the `World`, in the place's coordinates). Which eggs each
//! seat carries ([`Keep`], the journey's: a bit a creature, because a
//! creature hunts whoever carries its egg, and both machines have to agree
//! who that is). And what each seat picked up this frame
//! ([`World::picked`]), which is how the game hears of a trophy to put in
//! its bag -- read by frame number, so a rollback that undoes a pickup
//! undoes it in the bag too.

use crate::breed::archetypes;
use crate::breed::cross::TrophyKind;
use crate::fixed::Fx;
use crate::math::V3;
use crate::species::SpeciesId;
use crate::state::{MAX_PLAYERS, World};
use crate::tuning as t;

/// Things that can lie on the floor of a place at once. **Eight** since the
/// Novice's wreck (2026-12-16): its eight pieces fill the floor, and one of
/// them is always carried or lying, so a swap never overflows it; the
/// Underfall's own egg and a won hunt's trophies wait for room (`lay` says
/// no when there is none). Five before; the checksum still reads the first
/// five the way it did.
pub const LOOSE: usize = 8;

/// Something carried, or lying on the floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Item {
    /// A creature's egg, by species.
    Egg(SpeciesId),
    /// A trophy: what it is, and whose.
    Trophy(TrophyKind, SpeciesId),
    /// **A piece of the Novice's wreck** (`crate::salvage`): taken by a
    /// `Take` word, never walked into, and never fed to a morph.
    Gear(crate::salvage::Piece),
}

/// An item on the floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lying {
    pub item: Item,
    /// On the floor, in the place's coordinates.
    pub at: V3,
    /// The frame it was laid: which of two parts is the older when a full
    /// floor must give one up (`World::lay_dropped`). Not hashed.
    pub since: u32,
}

pub type Loose = [Option<Lying>; LOOSE];

/// **The part a kill of each species leaves** (`World::mourn`), by species
/// id. **A placeholder, one a species**: the creature lead names each
/// species' own part and what it means (what the morph makes of it); until
/// then it is whatever kind of part `appetite` understands that suits the
/// body, so that a kill is worth something to feed. The array is as long as
/// the ids are, so a species added without an entry does not build; the id
/// 15 nobody holds has one too (`tests/kills.rs`).
pub const PART: [TrophyKind; crate::species::COUNT] = [
    TrophyKind::Plate,   // 0 Ridgeback
    TrophyKind::Tooth,   // 1 Gnawers
    TrophyKind::Horn,    // 2 Hornback
    TrophyKind::Shell,   // 3 Mireback
    TrophyKind::Fang,    // 4 Sandmaw
    TrophyKind::Pelt,    // 5 Pair
    TrophyKind::Sac,     // 6 Broodmother
    TrophyKind::Talon,   // 7 Veilstalker
    TrophyKind::Chitin,  // 8 Mantis
    TrophyKind::Feather, // 9 Galewing
    TrophyKind::Shell,   // 10 Siegeshell
    TrophyKind::Quill,   // 11 Gnats (dev)
    TrophyKind::Plate,   // 12 Sentinel (dev)
    TrophyKind::Hoof,    // 13 Warden
    TrophyKind::Talon,   // 14 Lakestilts: a leg bone, in the kinds there are
    TrophyKind::Tooth,   // 15 (unregistered)
    TrophyKind::Claw,    // 16 Brackenmaw
];

/// The part a kill of `s` leaves.
pub fn part_of(s: SpeciesId) -> TrophyKind {
    PART.get(s.0 as usize).copied().unwrap_or(TrophyKind::Tooth)
}

/// Which creatures' eggs each seat carries: the journey's, so they go with
/// you through a seam and survive a won hunt, which rebuilds the fighters.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Keep {
    /// A bit a species, by its id.
    pub eggs: [u32; MAX_PLAYERS],
}

impl Keep {
    /// Whether seat `i` carries the egg of `s`.
    pub fn carries_egg(&self, i: usize, s: SpeciesId) -> bool {
        s.0 < 32 && self.eggs.get(i).is_some_and(|e| e & 1 << s.0 != 0)
    }

    /// Seat `i` has the egg of `s` now.
    pub fn carry_egg(&mut self, i: usize, s: SpeciesId) {
        if s.0 < 32
            && let Some(e) = self.eggs.get_mut(i)
        {
            *e |= 1 << s.0;
        }
    }

    /// The egg of `s` out of seat `i`'s hands; whether it had it.
    pub fn lose_eggs(&mut self, i: usize, s: SpeciesId) -> bool {
        let had = self.carries_egg(i, s);
        if had {
            self.eggs[i] &= !(1 << s.0);
        }
        had
    }

    /// Every egg seat `i` carries.
    pub fn eggs_of(&self, i: usize) -> impl Iterator<Item = SpeciesId> + '_ {
        (0..32u8)
            .map(SpeciesId)
            .filter(move |s| self.carries_egg(i, *s))
    }
}

impl World {
    fn seats_played(&self) -> usize {
        (self.seats as usize).clamp(1, MAX_PLAYERS)
    }

    /// Something put on the floor at `at`, if there is room.
    pub fn lay(&mut self, item: Item, at: V3) -> bool {
        match self.loose.iter_mut().find(|l| l.is_none()) {
            Some(slot) => {
                *slot = Some(Lying {
                    item,
                    at,
                    since: self.frame,
                });
                true
            }
            None => false,
        }
    }

    /// **A kill's part set down** (`World::mourn`): in a free slot, else in
    /// place of the oldest *dropped* part (an `Item::Trophy`); the wreck's
    /// gear and any egg are never given up. With nothing to give, it is not
    /// laid: `false`.
    pub fn lay_dropped(&mut self, item: Item, at: V3) -> bool {
        if self.lay(item, at) {
            return true;
        }
        let oldest = self
            .loose
            .iter()
            .enumerate()
            .filter_map(|(k, l)| match l {
                Some(Lying {
                    item: Item::Trophy(..),
                    since,
                    ..
                }) => Some((k, *since)),
                _ => None,
            })
            // The first of equals: `min_by_key` keeps the first.
            .min_by_key(|(_, since)| *since)
            .map(|(k, _)| k);
        match oldest {
            Some(k) => {
                self.loose[k] = Some(Lying {
                    item,
                    at,
                    since: self.frame,
                });
                true
            }
            None => false,
        }
    }

    /// **A creature died** (the valley, once a frame, before anything is
    /// picked up): each body that was alive at the end of the last frame and
    /// is dead now leaves **one part of its species**, [`part_of`], where it
    /// fell -- if a standing fighter is within [`t::kill_witness`] to have
    /// seen it. Which were alive is `World::living`, a bit a slot (the
    /// monsters, then the critters), read back off the bodies every frame.
    /// A walk-in picks the part up like any trophy (`picked`), so a game's
    /// bag and `feed` need nothing new.
    pub(crate) fn mourn(&mut self) {
        let mut now = 0u64;
        let was = self.living;
        let seats = self.seats_played();
        let witnessed = |w: &World, at: V3| {
            (0..seats).any(|i| {
                w.players[i].health > 0
                    && crate::math::wide_flat_dist(w.players[i].pos, at).raw()
                        <= t::kill_witness().raw()
            })
        };
        let parts = t::kill_parts() > 0;
        for k in 0..crate::monster::MAX_MONSTERS {
            let Some(m) = self.monsters[k] else { continue };
            if m.alive() {
                now |= 1 << k;
            } else if was >> k & 1 != 0 && parts && witnessed(self, m.pos) {
                self.lay_part(m.species, m.pos);
            }
        }
        let base = crate::monster::MAX_MONSTERS;
        for k in 0..crate::critter::MAX_CRITTERS {
            let c = self.critters.all[k];
            if c.alive() {
                now |= 1 << (base + k);
            } else if c.state == crate::critter::is::DEAD
                && was >> (base + k) & 1 != 0
                && parts
                && witnessed(self, c.pos)
            {
                self.lay_part(self.critters.species, c.pos);
            }
        }
        self.living = now;
    }

    fn lay_part(&mut self, species: SpeciesId, at: V3) {
        let at = V3::new(at.x, self.terrain().ground_under(at), at.z);
        self.lay_dropped(Item::Trophy(part_of(species), species), at);
    }

    /// **A hunt begins**: the creature's egg on the floor near it, unless
    /// somebody already carries it or it already lies here.
    pub(crate) fn lay_the_egg(&mut self, species: SpeciesId) {
        if !self.valley.on || archetypes::of_species(species).is_none() {
            return;
        }
        let egg = Item::Egg(species);
        let seats = self.seats_played();
        let carried = (0..seats).any(|i| self.valley.keep.carries_egg(i, species));
        let lying = self.loose.iter().flatten().any(|l| l.item == egg);
        if carried || lying {
            return;
        }
        // Behind the creature, from where the hunters came in: you have to
        // go past it to get it.
        let mother = self
            .monsters
            .iter()
            .flatten()
            .map(|m| m.pos)
            .next()
            .or_else(|| self.critters.iter().find(|c| c.alive()).map(|c| c.pos));
        let Some(mother) = mother else {
            return;
        };
        let from = self.players[0].pos;
        let away = V3::new(mother.x.sub(from.x), Fx::ZERO, mother.z.sub(from.z));
        let len = away.len();
        let dir = if len.raw() > 0 {
            away.scale(Fx::ONE.div(len))
        } else {
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
        };
        let spot = mother.add(dir.scale(t::egg_behind()));
        let at = V3::new(spot.x, self.terrain().ground_under(spot), spot.z);
        self.lay(egg, at);
    }

    /// **A hunt won**: each beaten creature's trophies, on the floor where
    /// it fell -- a few of what its parts are, a different few each time.
    pub(crate) fn drop_trophies(&mut self) {
        if !self.valley.on {
            return;
        }
        let mut fallen = [None; crate::monster::MAX_MONSTERS];
        for (k, m) in self.monsters.iter().enumerate() {
            if let Some(m) = m {
                fallen[k] = Some((m.species, m.pos));
            }
        }
        if fallen.iter().all(|f| f.is_none())
            && let Some(c) = self.critters.iter().next()
            && let Some(s) = self.hunted().into_iter().flatten().next()
        {
            fallen[0] = Some((s, c.pos));
        }
        let each = t::trophies_dropped().max(1) as usize;
        for (species, at) in fallen.into_iter().flatten() {
            let Some(g) = archetypes::of_species(species) else {
                continue;
            };
            let kinds = archetypes::drops(g);
            let n = kinds.iter().flatten().count();
            if n == 0 {
                continue;
            }
            for j in 0..each.min(n) {
                let k = (self.frame as usize + j) % n;
                let Some(kind) = kinds.iter().flatten().nth(k).copied() else {
                    continue;
                };
                // Spread round where it fell, a little apart.
                let off = crate::breed::actor::spin(
                    V3::new(t::pickup_reach(), Fx::ZERO, Fx::ZERO),
                    Fx::ratio(j as i32, each.min(n) as i32),
                );
                self.lay(Item::Trophy(kind, species), at.add(off));
            }
        }
    }

    /// The seat carrying the egg of a creature being hunted here, if any:
    /// the one it will not stop for.
    pub fn egg_carrier(&self) -> Option<(usize, SpeciesId)> {
        if !self.valley.on || !self.hunting() {
            return None;
        }
        let seats = self.seats_played();
        for s in self.hunted().into_iter().flatten() {
            for i in 0..seats {
                if self.players[i].health > 0 && self.valley.keep.carries_egg(i, s) {
                    return Some((i, s));
                }
            }
        }
        None
    }

    /// **Once a frame, in the valley**: eggs dropped by the fallen, what is
    /// underfoot picked up, and the creature after its egg.
    pub(crate) fn step_keep(&mut self) {
        if !self.valley.on {
            return;
        }
        self.mourn();
        let seats = self.seats_played();
        // A fighter down in a hunt drops the eggs they carry where they fell.
        if self.hunting() {
            for i in 0..seats {
                if self.players[i].health > 0 {
                    continue;
                }
                for s in self.hunted().into_iter().flatten() {
                    if self.valley.keep.lose_eggs(i, s) {
                        let at = self.players[i].pos;
                        self.lay(Item::Egg(s), at);
                    }
                }
            }
        }
        // Underfoot: one thing a seat a frame. An egg is carried; a
        // trophy is the game's to keep (`picked`).
        let (egg_reach, part_reach) = (t::pickup_reach(), t::part_reach());
        for i in 0..seats {
            if self.players[i].health <= 0 || self.picked[i].is_some() {
                continue;
            }
            let p = self.players[i].pos;
            for k in 0..LOOSE {
                let Some(l) = self.loose[k] else { continue };
                // The wreck is taken with a word, not walked over.
                if matches!(l.item, Item::Gear(_)) {
                    continue;
                }
                let reach = if matches!(l.item, Item::Egg(_)) {
                    egg_reach
                } else {
                    part_reach
                };
                let flat = V3::new(l.at.x.sub(p.x), Fx::ZERO, l.at.z.sub(p.z)).len();
                let up = l.at.y.sub(p.y).abs();
                if flat <= reach && up <= t::body_height() {
                    // A seat with a morph puts a part in its bag (and leaves
                    // it where it lies if the bag is full).
                    let to_bag = self.morphs[i].has && matches!(l.item, Item::Trophy(..));
                    if to_bag && !self.morphs[i].put(l.item) {
                        continue;
                    }
                    self.loose[k] = None;
                    self.picked[i] = Some(l.item);
                    if let Item::Egg(s) = l.item {
                        self.valley.keep.carry_egg(i, s);
                    }
                    break;
                }
            }
        }
        // The creature after its egg: roused, held by nothing, on the one
        // carrying it.
        if let Some((i, _)) = self.egg_carrier() {
            self.valley.roused = true;
            // Further off than it fights from, it knows where its egg is:
            // nothing it cannot see hides that (exploration 0023).
            let carrier = self.players[i].pos;
            let engage = t::roam_engage();
            for m in self.monsters.iter_mut().flatten() {
                m.brain.grace = 0;
                m.brain.target = i as u8;
                if crate::math::wide_flat_dist(carrier, m.pos).raw() > engage.raw() {
                    m.brain.seen = carrier;
                }
            }
            if let Some(pack) = self.pack.as_mut() {
                pack.grace = 0;
                pack.mood = crate::pack::mood::HUNTING;
            }
        }
    }

    /// Seat `i` used an item (`Destination::Feed`): fed it to its morph.
    /// A trophy was the sender's own, and nothing here changes -- the
    /// games that draw the morph read the input. An egg is let go of here
    /// too, unless its creature is still hunting them for it, when it is
    /// not eaten at all (and the games, seeing it still carried, agree).
    pub(crate) fn fed(&mut self, i: usize, item: Item) {
        // A seat with a morph feeds it from its own bag, which the world
        // holds: what it does not carry changes nothing.
        if self.morphs.get(i).is_some_and(|m| m.has) {
            self.morph_feed(i, item);
            return;
        }
        if let Item::Egg(s) = item
            && self.refusal(i, item).is_none()
        {
            self.valley.keep.lose_eggs(i, s);
        }
    }

    /// Seat `i` asked to take a salve (`Destination::Mend`,
    /// `crate::salvage`): **refused** unless it is standing, holds a salve and
    /// is missing at least [`t::salvage_salve_floor`] per cent of what one
    /// mends; otherwise the sim spends the pot and mends it by the Oven's
    /// amount, up to full. A forged word changes nothing.
    pub(crate) fn mended(&mut self, i: usize) {
        let heals = t::salvage_salve_heals();
        if let Some(p) = self.players.get_mut(i)
            && p.health > 0
            && p.kit.may_drink(p.full_health() - p.health)
        {
            p.kit.drink();
            p.health = (p.health + heals).min(p.full_health());
        }
    }

    /// Seat `i` was given an item from the `--dev` panel: an egg carried,
    /// a trophy put in `picked` for its game to keep.
    pub(crate) fn granted(&mut self, i: usize, item: Item) {
        // **Only a developer's world hears a grant** (`World::dev`): in play
        // a peer's word cannot hand anybody an item, whoever sent it.
        if !self.dev {
            return;
        }
        // A seat with a morph is handed the part for its bag: not carried,
        // not `picked`. (The wreck's parts are not this: the world finds
        // those itself, `World::take_part`.)
        if self.morphs.get(i).is_some_and(|m| m.has) {
            self.morphs[i].put(item);
            return;
        }
        if let Item::Egg(s) = item {
            self.valley.keep.carry_egg(i, s);
        }
        if let Some(p) = self.picked.get_mut(i) {
            *p = Some(item);
        }
    }

    /// Why seat `i` cannot feed its morph `item` now, as far as the world
    /// knows: down, an egg it does not carry, or an egg whose creature is
    /// after it. Whether it has a trophy, and whether its morph is still
    /// eating, are its game's to know.
    pub fn refusal(&self, i: usize, item: Item) -> Option<Refusal> {
        if self.players.get(i).is_none_or(|p| p.health <= 0) {
            return Some(Refusal::Down);
        }
        if let Item::Egg(s) = item {
            if !self.valley.keep.carries_egg(i, s) {
                return Some(Refusal::Empty);
            }
            if self.egg_carrier().is_some_and(|(_, c)| c == s) {
                return Some(Refusal::Chased(s));
            }
        }
        None
    }
}

/// Why a morph will not eat something.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// It is not carried.
    Empty,
    /// The one feeding it is down.
    Down,
    /// It is still eating the last thing.
    Eating,
    /// Its creature is hunting you for it: beat it first.
    Chased(SpeciesId),
}

impl World {
    /// Whether anything has been carried or laid down yet.
    pub(crate) fn keep_touched(&self) -> bool {
        self.loose.iter().any(|l| l.is_some()) || self.valley.keep.eggs.iter().any(|e| *e != 0)
    }

    /// The eggs carried and what lies on the floor, into the world's
    /// checksum.
    pub(crate) fn hash_keep(&self, h: &mut crate::state::Fnv) {
        for e in &self.valley.keep.eggs {
            h.write_u32(*e);
        }
        for (k, l) in self.loose.iter().enumerate() {
            match l {
                // The slots past the first five were not there when a
                // checksum was first pinned: an empty one says nothing.
                None if k >= 5 => {}
                Some(l) => {
                    h.write_u32(match l.item {
                        Item::Egg(s) => 1 | (s.0 as u32) << 8,
                        Item::Trophy(k, s) => 2 | (k as u32) << 8 | (s.0 as u32) << 16,
                        Item::Gear(p) => 3 | p.code() << 8,
                    });
                    for c in [l.at.x, l.at.y, l.at.z] {
                        h.write_u32(c.raw() as u32);
                    }
                    // Which part gives way when the floor is full.
                    h.write_u32(l.since);
                }
                None => h.write_u32(0),
            }
        }
    }
}
