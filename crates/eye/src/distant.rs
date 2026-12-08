//! **The Meadow's animals, as the picture and the words see them.** Distant
//! herds are records in `regions::Ledger`'s `sim::meadow::Meadow`, not bodies
//! in the `World`. This reads them exactly as the game's renderer does
//! (`crates/game/src/sighted.rs`, `meadow_herds`): the record carried to the
//! world's frame (`Meadow::drawn`), set on the ground under it, walking as
//! its step goes, a record while it is not a body (`MID`; `PROMOTING` until
//! its report is due; `DEMOTING` once its report is due). **If that rule
//! changes in the renderer it changes here**; the engine should expose it
//! (`docs/world/status/rig.md`, needs).
//!
//! The id is the record's own (`Record::id`, the index in the Meadow, which
//! the engine keeps through every hand-over). A body in the world that came
//! from a record answers to the same id: [`id_of_critter`].

use sim::critter::Critter;
use sim::meadow::{HERD, MAX_HERDS, Meadow, herds_of, tier};
use sim::{Fx, V3, World};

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
}

/// Whether a record is a record (not a body) at `frame`: the renderer's rule.
pub fn is_record(m: &Meadow, r: &sim::meadow::Record, frame: u32) -> bool {
    let due = m.through + r.aux as u32;
    match r.tier {
        tier::MID => true,
        tier::PROMOTING => due > frame,
        tier::DEMOTING => due <= frame,
        _ => false,
    }
}

/// Every animal that is a record at the world's frame, in the world's own
/// coordinates. Empty (no work) when the place has no Meadow.
pub fn distant(world: &World, m: &Meadow) -> Vec<Distant> {
    let mut out = Vec::new();
    if !world.meadow.on || !m.live {
        return out;
    }
    let herds = herds_of(world.arena);
    let origin = world.map_origin();
    let ground = world.terrain();
    for (i, r) in m.animals[..m.n].iter().enumerate() {
        if r.herd as usize >= MAX_HERDS.min(herds.len()) || r.slot as usize >= HERD {
            continue;
        }
        if !is_record(m, r, world.frame) {
            continue;
        }
        let species = herds[r.herd as usize].species;
        let (x, z) = m.drawn(i, world.frame);
        let (x, z) = (
            sim::arena::cm(x).sub(origin.x),
            sim::arena::cm(z).sub(origin.z),
        );
        let y = ground.ground_under(V3::new(x, Fx::ZERO, z));
        let mut c = Critter::new(species.get(), r.kind, V3::new(x, y, z), r.yaw);
        let per_second = |v: i16| Fx::from_raw(v as i32 * 60 * 65536 / 100);
        c.vel = V3::new(per_second(r.vx), Fx::ZERO, per_second(r.vz));
        c.clock = world.frame as u16;
        out.push(Distant {
            id: r.id,
            herd: r.herd,
            slot: r.slot,
            critter: c,
            species,
            moving: r.vx != 0 || r.vz != 0,
        });
    }
    out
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
                && !is_record(m, r, world.frame)
        })
        .map_or(i, |r| r.id as usize)
}
