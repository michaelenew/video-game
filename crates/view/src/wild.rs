//! **The Underfall's swarms, as the renderer draws them** (bred creatures,
//! round 4; `sim::breed::swarm`, `sim::breed::world`).
//!
//! A swarm is one record in the snapshot -- the creature's own `Live`, whose
//! count and spread are its genome's -- and **many bodies on the screen**:
//! every member's place is a pure function of that record, the frame and the
//! floor, so nothing about them is stored and a rollback re-derives them. This
//! is the one place that turns the records into the members a frame draws:
//! the game spawns a fixed pool of [`MAX_MITES`] boxes at startup and moves
//! them to what [`mites`] writes.
//!
//! Nothing here allocates, and its cost is what `tests/swarm.rs` measures:
//! the pool's most, with all four of the Underfall's swarms awake at once
//! (430 members), is a small share of the eighth of a frame `view` is given.
//!
//! **A swarm is hit as one body.** The members are drawn; the creature's own
//! body, at the swarm's middle, is what a blow is tested against, with one
//! health, so a member is never killed alone and a swarm that dies stops being
//! drawn as many ([`sim::breed::world::swarm_of`]).

use sim::breed::place::Place;
use sim::breed::world::{self, LIVE, SWARM_TOTAL};
use sim::state::World;

/// The most members drawn at once: every swarm of the Underfall awake.
pub const MAX_MITES: usize = SWARM_TOTAL;

/// One member of a swarm, as it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mite {
    /// Where it hovers, the world's coordinates, metres.
    pub at: [f32; 3],
    /// Which way it faces, in turns from `+x` toward `+z`: the swarm's own
    /// heading, turned a little by which member it is, so a cloud is not a
    /// grid of boxes all pointing one way.
    pub yaw: f32,
    /// Which live slot's swarm it belongs to (its colour, its size).
    pub slot: u8,
}

/// Every member of every live swarm in `w`, written into `out`: as many as
/// there are (at most `out.len()`). Returns how many. The creature of a swarm
/// that is dead has none, and is drawn as the one body it is.
pub fn mites(w: &World, ground: &dyn Place, out: &mut [Mite]) -> usize {
    if !w.bred.on {
        return 0;
    }
    let now = w.frame as i32;
    let mut at = [sim::V3::ZERO; sim::breed::mind::MAX_SWARM];
    let mut n = 0;
    for (slot, l) in w.bred.live.iter().enumerate().take(LIVE) {
        let Some(record) = world::swarm_of(l) else {
            continue;
        };
        let count = record.fill(now, ground, &mut at);
        let heading = l.facing().raw() as f32 / 65536.0;
        for (i, p) in at[..count].iter().enumerate() {
            let Some(m) = out.get_mut(n) else {
                return n;
            };
            // A twist of up to an eighth of a turn either way, from the index.
            let twist = ((i as u32).wrapping_mul(2_654_435_761) >> 20) as f32 / 4096.0 - 0.5;
            *m = Mite {
                at: [
                    p.x.raw() as f32 / 65536.0,
                    p.y.raw() as f32 / 65536.0,
                    p.z.raw() as f32 / 65536.0,
                ],
                yaw: heading + twist * 0.25,
                slot: slot as u8,
            };
            n += 1;
        }
    }
    n
}
