//! A rest at Harrowgate. The hunter comes back freshly stood up, with the
//! same companion, not a snapshot of a battle. Rebuild the body by feeding
//! it the ordered meals the sim accepted, never by trusting saved stats.

use super::{Scene, Start};
use crate::{
    Fx, V3, World,
    arena::ArenaId,
    breed::world::FirstHunt,
    class::{Class, MOVERS},
    input::{Destination, Travel},
    keep::Item,
    morph_seat::{BAG, MorphSeat, WRECK},
    salvage::Carry,
};

// Travel's feed word fits in 16 bits. Keep a bounded recipe separate
// from the eight parts the player can carry at once. A replay start
// remains Copy. This adds no bytes to World or to a rollback frame.
const MEALS: usize = 10 * BAG;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Camp {
    eaten: [u16; MEALS],
    held: [u16; BAG],
    taken: u8,
    hunt: FirstHunt,
    origin: Origin,
    /// Which of `harrow::camp::HUNTERS` the seat stands on the mark of, plus
    /// one; 0 is the road in (a tool's start, never a save's).
    mark: u8,
    /// A Recruit's kit as `Carry::saved` keeps it: weapon, armour and salves,
    /// and the wear on the armour. Zero is bare hands (and every old save).
    kit: u8,
    wear: u16,
}

/// The mark that is not a hunter's: by the fire, hurt (`Camp::hurt_by_fire`).
const BY_THE_FIRE: u8 = 6;
/// The mark on the east rise, where a first crossing stands (`Camp::at_the_rise`):
/// a tool's start, never a save's. Every other mark and a save stand at the
/// bend ([`crate::harrow::ROAD`]), so a reload does not walk the camp again.
const AT_THE_RISE: u8 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Alone,
    Wreck,
    Gnawer,
}

fn part(word: u16) -> Option<Item> {
    let word = u32::from(word);
    let Destination::Feed(item) = Travel(word).destination()? else {
        return None;
    };
    let Item::Trophy(_, s) = item else {
        return None;
    };
    (usize::from(s.0) < crate::species::COUNT && Travel::feed(item).0 == word).then_some(item)
}

fn word(item: Item) -> Option<u16> {
    let n = u16::try_from(Travel::feed(item).0).ok()?;
    (part(n)? == item).then_some(n)
}

impl Camp {
    /// The accepted feedings, including those before the latest reload.
    pub fn meals(&self) -> impl Iterator<Item = Item> + '_ {
        self.eaten
            .iter()
            .take_while(|&&n| n != 0)
            .map(|&n| part(n).expect("validated food"))
    }

    pub fn arrival(w: &World, meals: &[Item]) -> Option<Start> {
        let m = &w.morphs[0];
        let class = w.players[0].class;
        // A Recruit hunting alone, or the class the plate bought.
        if !w.harrow_hunt_laid()
            || !Self::keeps(w, class)
            || meals.len() != usize::from(m.meals)
            || meals.len() > MEALS
        {
            return None;
        }
        let mut camp = Camp {
            eaten: [0; MEALS],
            held: [0; BAG],
            taken: m.taken,
            hunt: w.bred.first_hunt,
            origin: if m.has { Origin::Gnawer } else { Origin::Alone },
            mark: 0,
            kit: 0,
            wear: 0,
        };
        if class == Class::Recruit {
            (camp.kit, camp.wear) = w.players[0].kit.saved();
        }
        for (slot, &item) in camp.eaten.iter_mut().zip(meals) {
            *slot = word(item)?;
        }
        for (slot, item) in camp.held.iter_mut().zip(m.items()) {
            *slot = word(item)?;
        }
        if m.has && camp.companion()?.morph != m.morph {
            camp.origin = Origin::Wreck;
        }
        let back = camp.companion()?;
        if back.morph != m.morph
            || back.eaten != m.eaten
            || back.last != m.last
            || back.bag != m.bag
        {
            return None;
        }
        Some(Start {
            classes: [class; crate::state::MAX_PLAYERS],
            arena: Some(ArenaId::YARD),
            seats: 1,
            temper: 0,
            hunt: None,
            dev: false,
            draft: false,
            scene: Some(Scene::Harrow(camp)),
        })
    }

    /// The same camp with the seat on the mark of `class`'s hunter.
    pub(crate) fn on_mark_of(mut self, class: Class) -> Option<Camp> {
        let i = crate::harrow::camp::HUNTERS
            .iter()
            .position(|h| h.class == class)?;
        self.mark = u8::try_from(i + 1).ok()?;
        Some(self)
    }

    /// **By the fire, hurt to a quarter**: a tool's start (pictures and
    /// tests of the camp fire's rest, `sim::fire`), never a save's. The mark
    /// past the five hunters'.
    pub(crate) fn hurt_by_fire(mut self) -> Camp {
        self.mark = BY_THE_FIRE;
        self
    }

    /// **On the east rise, as a first crossing leaves the seat**: a tool's start
    /// (the camp's opening look), never a save's. The mark past the fire's.
    pub(crate) fn at_the_rise(mut self) -> Camp {
        self.mark = AT_THE_RISE;
        self
    }

    /// Record proof, growth and carried parts together. Return None on
    /// incompatible or incomplete history. Lessons and rewinds cannot
    /// replace a later result. Ordinary unchanged frames need no replay.
    pub fn record(start: &mut Start, w: &World, meals: &[Item]) -> Option<bool> {
        use FirstHunt::{HarrowLaid, HarrowNotched, HarrowPlate, HarrowWon};
        let Some(Scene::Harrow(camp)) = &start.scene else {
            return None;
        };
        if w.standing_course().is_some()
            || !w.harrow_hunt_laid()
            || !Self::keeps(w, w.players[0].class)
        {
            return None;
        }
        // The plate handed to a hunter: the Recruit the save began as is now
        // the class it chose, and the save moves on to that.
        if w.players[0].class != start.classes[0] {
            if start.classes[0] != Class::Recruit || w.bred.first_hunt != HarrowNotched {
                return None;
            }
            *start = Self::arrival(w, meals)?;
            return Some(true);
        }
        let next = w.bred.first_hunt;
        if next != camp.hunt
            && !matches!(
                (camp.hunt, next),
                (HarrowLaid, HarrowWon | HarrowPlate | HarrowNotched)
                    | (HarrowWon, HarrowPlate | HarrowNotched)
                    | (HarrowPlate, HarrowNotched)
            )
        {
            return None;
        }
        let m = &w.morphs[0];
        if m.has != (camp.origin != Origin::Alone)
            || m.taken != camp.taken
            || meals.len() != usize::from(m.meals)
            || meals.len() > MEALS
        {
            return None;
        }
        // A recipe can grow but cannot change what this hunter already fed.
        let prior = camp.eaten.partition_point(|&n| n != 0);
        if meals.len() < prior {
            return None;
        }
        if next == camp.hunt
            && meals.len() == prior
            && camp.held.iter().copied().map(part).eq(m.bag)
            // Armour wear alone does not rewrite a save; it rides the next one.
            && camp.kit == w.players[0].kit.saved().0
        {
            return Some(false);
        }
        let proposed = Self::arrival(w, meals)?;
        let Some(Scene::Harrow(saved)) = proposed.scene else {
            return None;
        };
        if saved.eaten[..prior] != camp.eaten[..prior] {
            return None;
        }
        *start = proposed;
        Some(true)
    }

    /// Whether seat one is a class the camp keeps: a Recruit, or a graduate
    /// of the movers.
    fn keeps(w: &World, class: Class) -> bool {
        class == Class::Recruit || (w.players[0].kit.is_graduated() && MOVERS.contains(&class))
    }

    fn companion(self) -> Option<MorphSeat> {
        if self.taken >> WRECK.len() != 0 {
            return None;
        }
        let mut m = match self.origin {
            Origin::Alone => {
                return (self.taken == 0 && self.eaten == [0; MEALS] && self.held == [0; BAG])
                    .then_some(MorphSeat::NONE);
            }
            Origin::Gnawer => MorphSeat::wake(0),
            Origin::Wreck => MorphSeat::unformed(0),
        };
        m.taken = self.taken;
        for word in self.eaten.into_iter().filter(|&n| n != 0) {
            if !m.put(part(word)?) {
                return None;
            }
            m.eat_slot(0, 0)?;
        }
        m.lent = None;
        for word in self.held.into_iter().filter(|&n| n != 0) {
            if !m.put(part(word)?) {
                return None;
            }
        }
        Some(m)
    }

    pub(super) fn world(self, start: &Start) -> World {
        let mut w = World::versus_in(start.classes, ArenaId::YARD).seated(1);
        // The bend, so a reload does not walk the camp again; only a tool's
        // start stands on the rise.
        let spot = if self.mark == AT_THE_RISE {
            crate::harrow::ARRIVAL
        } else {
            crate::harrow::ROAD
        };
        w.stand_harrowgate(start.classes, spot);
        // A Recruit's kit comes back as saved; a graduate's is its mark.
        w.players[0].kit = if start.classes[0] != Class::Recruit {
            Carry::GRADUATED
        } else {
            Carry::restored(self.kit, self.wear).expect("validated camp")
        };
        if let Some(h) = usize::from(self.mark)
            .checked_sub(1)
            .and_then(|i| crate::harrow::camp::HUNTERS.get(i))
        {
            let at = V3::new(
                crate::arena::cm(h.mark.x),
                Fx::ZERO,
                crate::arena::cm(h.mark.z),
            )
            .sub(w.map_origin());
            w.players[0].pos = V3::new(at.x, w.arena().ground_under(at), at.z);
        }
        if self.mark == BY_THE_FIRE {
            let at = V3::new(
                crate::arena::cm(crate::harrow::BY_FIRE.x),
                Fx::ZERO,
                crate::arena::cm(crate::harrow::BY_FIRE.z),
            )
            .sub(w.map_origin());
            w.players[0].pos = V3::new(at.x, w.arena().ground_under(at), at.z);
            w.players[0].health = w.players[0].full_health() / 4;
        }
        w.morphs[0] = self.companion().expect("validated camp");
        w.begin_harrow_hunt();
        w.bred.first_hunt = self.hunt;
        w.developer(start.dev)
    }

    pub(super) fn encode(self) -> String {
        let mut text = std::iter::once(u16::from(self.taken))
            .chain(self.eaten[..BAG].iter().copied())
            .chain(self.held)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(".");
        // The original eight meals and eight held slots keep their positions.
        // Count the extension so truncation cannot erase the latest meal.
        let len = self.eaten.partition_point(|&n| n != 0);
        if len > BAG {
            use std::fmt::Write;
            write!(text, ".more.{}", len - BAG).unwrap();
            for n in &self.eaten[BAG..len] {
                write!(text, ".{n}").unwrap();
            }
        }
        text.push_str(match self.origin {
            Origin::Alone => ".alone",
            Origin::Wreck => ".wreck",
            Origin::Gnawer => "",
        });
        text.push_str(match self.hunt {
            FirstHunt::HarrowWon => ".won",
            FirstHunt::HarrowPlate => ".plate",
            FirstHunt::HarrowNotched => ".notched",
            _ => "",
        });
        if self.kit != 0 {
            text.push_str(&format!(".kit{}", self.kit));
            if self.wear != 0 {
                text.push_str(&format!(".wear{}", self.wear));
            }
        }
        if self.mark != 0 {
            text.push_str(&format!(".at{}", self.mark));
        }
        text
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut fields = text.split('.');
        let mut camp = Camp {
            taken: fields.next()?.parse().ok()?,
            hunt: FirstHunt::HarrowLaid,
            origin: Origin::Gnawer,
            mark: 0,
            kit: 0,
            wear: 0,
            eaten: [0; MEALS],
            held: [0; BAG],
        };
        for slot in camp.eaten[..BAG].iter_mut().chain(&mut camp.held) {
            *slot = fields.next()?.parse().ok()?;
        }
        let mut next = fields.next();
        if next == Some("more") {
            let n = fields.next()?.parse::<usize>().ok()?;
            if n == 0 || n > MEALS - BAG || camp.eaten[..BAG].contains(&0) {
                return None;
            }
            for slot in &mut camp.eaten[BAG..BAG + n] {
                *slot = fields.next()?.parse().ok()?;
                part(*slot)?;
            }
            next = fields.next();
        }
        for slots in [&camp.eaten[..], &camp.held[..]] {
            if slots.windows(2).any(|p| p[0] == 0 && p[1] != 0) {
                return None;
            }
        }
        if let Some(mode @ ("alone" | "wreck")) = next {
            camp.origin = if mode == "alone" {
                Origin::Alone
            } else {
                Origin::Wreck
            };
            next = fields.next();
        }
        camp.hunt = match next {
            Some("won") => FirstHunt::HarrowWon,
            Some("plate") => FirstHunt::HarrowPlate,
            Some("notched") => FirstHunt::HarrowNotched,
            _ => FirstHunt::HarrowLaid,
        };
        if matches!(next, Some("won" | "plate" | "notched")) {
            next = fields.next();
        }
        if let Some(n) = next.and_then(|f| f.strip_prefix("kit")) {
            camp.kit = n.parse().ok().filter(|&k| k != 0)?;
            next = fields.next();
            if let Some(n) = next.and_then(|f| f.strip_prefix("wear")) {
                camp.wear = n.parse().ok().filter(|&k| k != 0)?;
                next = fields.next();
            }
        }
        Carry::restored(camp.kit, camp.wear)?;
        match next {
            None => {}
            Some(f) => {
                let n: u8 = f.strip_prefix("at")?.parse().ok()?;
                camp.mark = (1..=AT_THE_RISE).contains(&n).then_some(n)?;
            }
        }
        camp.companion()?;
        fields.next().is_none().then_some(camp)
    }
}
