//! A rest at Harrowgate. The hunter comes back freshly stood up, with the
//! same companion, not a snapshot of a battle. Rebuild the body by feeding
//! it the ordered meals the sim accepted, never by trusting saved stats.

use super::{Scene, Start};
use crate::{
    World,
    arena::ArenaId,
    class::MOVERS,
    input::{Destination, Travel},
    keep::Item,
    morph_seat::{BAG, MorphSeat},
    salvage::Carry,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Camp {
    eaten: [u32; BAG],
    held: [u32; BAG],
    taken: u8,
}

fn part(word: u32) -> Option<Item> {
    let Destination::Feed(item) = Travel(word).destination()? else {
        return None;
    };
    let (Item::Egg(s) | Item::Trophy(_, s)) = item else {
        return None;
    };
    (usize::from(s.0) < crate::species::COUNT && Travel::feed(item).0 == word).then_some(item)
}

impl Camp {
    pub fn arrival(w: &World, meals: &[Item]) -> Option<Start> {
        let m = &w.morphs[0];
        let class = w.players[0].class;
        if !w.harrow_hunt_laid()
            || !w.players[0].kit.is_graduated()
            || !MOVERS.contains(&class)
            || !m.has
            || meals.len() != usize::from(m.meals)
            || meals.len() > BAG
        {
            return None;
        }
        let mut camp = Camp {
            eaten: [0; BAG],
            held: [0; BAG],
            taken: m.taken,
        };
        for (slot, &item) in camp.eaten.iter_mut().zip(meals) {
            *slot = Travel::feed(item).0;
        }
        for (slot, item) in camp.held.iter_mut().zip(m.items()) {
            *slot = Travel::feed(item).0;
        }
        let back = camp.companion()?;
        if back.morph != m.morph || !back.items().eq(m.items()) {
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

    fn companion(self) -> Option<MorphSeat> {
        let mut m = MorphSeat::wake(0);
        m.taken = self.taken;
        for word in self.eaten.into_iter().filter(|&n| n != 0) {
            m.put(part(word)?);
            m.eat_slot(0, 0)?;
        }
        m.lent = None;
        for word in self.held.into_iter().filter(|&n| n != 0) {
            m.put(part(word)?);
        }
        Some(m)
    }

    pub(super) fn world(self, start: &Start) -> World {
        let mut w = World::versus_in(start.classes, ArenaId::YARD).seated(1);
        w.stand_harrowgate(start.classes);
        w.players[0].kit = Carry::GRADUATED;
        w.morphs[0] = self.companion().expect("validated camp");
        w.begin_harrow_hunt();
        w.developer(start.dev)
    }

    pub(super) fn encode(self) -> String {
        std::iter::once(u32::from(self.taken))
            .chain(self.eaten)
            .chain(self.held)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(".")
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut fields = text.split('.');
        let mut camp = Camp {
            taken: fields.next()?.parse().ok()?,
            eaten: [0; BAG],
            held: [0; BAG],
        };
        for slot in camp.eaten.iter_mut().chain(&mut camp.held) {
            *slot = fields.next()?.parse().ok()?;
        }
        camp.companion()?;
        fields.next().is_none().then_some(camp)
    }
}
