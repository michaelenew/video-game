//! **The Meadow's animals, as the picture and the words see them.** Distant
//! herds are records in `regions::Ledger`'s `sim::meadow::Meadow`, not bodies
//! in the `World`. This reads them exactly as the game's renderer does
//! (`crates/game/src/sighted.rs`): both call `sim::meadow::Meadow::records`,
//! the one rule for which animals are records and where they stand.
//!
//! The id is the record's own (`Record::id`, the index in the Meadow, which
//! the engine keeps through every hand-over). A body in the world that came
//! from a record answers to the same id: [`id_of_critter`].

use sim::critter::Critter;
use sim::meadow::{Meadow, tier};
use sim::{Fx, World};

/// One Meadow animal that is a record now, placed in the world's frame.
#[derive(Clone, Copy, Debug)]
pub struct Distant {
    /// The record's id: stable across promotion and demotion.
    pub id: u16,
    pub herd: u8,
    pub slot: u8,
    /// A critter as the renderer would build it: feet, yaw, walking velocity.
    pub critter: Critter,
    /// Its species, for the body and the name.
    pub species: sim::species::SpeciesId,
    /// Moving (a record's last step was not zero).
    pub moving: bool,
    /// Whole percent of its health, and its mood (`sim::meadow::mood`).
    pub hp: u8,
    pub mood: u8,
}

/// Every animal that is a record at the world's frame, in the world's own
/// coordinates: `sim::meadow::Meadow::records`, the one read, built into
/// critters. Empty (no work) when the place has no Meadow.
pub fn distant(world: &World, m: &Meadow) -> Vec<Distant> {
    m.records(world)
        .map(|s| {
            let mut c = Critter::new(s.species.get(), s.kind, s.pos, s.yaw);
            c.vel = s.vel;
            c.clock = world.frame as u16;
            Distant {
                id: s.id,
                herd: s.herd,
                slot: s.slot,
                critter: c,
                species: s.species,
                moving: s.vel.x != Fx::ZERO || s.vel.z != Fx::ZERO,
                hp: s.hp,
                mood: s.mood,
            }
        })
        .collect()
}

/// The id of the body at critter index `i` of the world: the id of the
/// Meadow record it came from, or `i` itself where the place keeps no Meadow
/// (or the body has no record, which the Meadow counts as a violation).
pub fn id_of_critter(world: &World, m: &Meadow, i: usize) -> usize {
    if !world.meadow.on || !m.live {
        return i;
    }
    m.animals[..m.n]
        .iter()
        .find(|r| {
            r.slot as usize == i
                && matches!(r.tier, tier::NEAR | tier::PROMOTING | tier::DEMOTING)
                && !m.is_record(r, world.frame)
        })
        .map_or(i, |r| r.id as usize)
}
