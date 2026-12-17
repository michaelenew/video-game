//! **A swarm is one record, drawn as many** (generator B7).
//!
//! `docs/world/creatures/generator/afford.md` measured what teeming costs:
//! a real body is 61 bytes of the snapshot and about half a microsecond of
//! the advance, and the pair scan that keeps bodies apart is a square. A
//! swarm of two hundred and fifty-five gnats as **one record** is one slot,
//! the one body's bytes and a few rays, and each member is placed by a pure
//! function of the record, the frame and its index -- so it is a function of
//! the snapshot, and rolls back as the far herds do.
//!
//! The record is a body ([`super::actor::Actor`]) with a count and a spread
//! (`Genome::mind.swarm`). Each member sits at a point of a spiral about the
//! record's middle, turned by its heading -- **the swarm turns as one** --
//! and wanders a little about it on a clock of its own. **It parts round
//! solids**: eight sectors about the middle are looked along
//! ([`Place::clear`], from the middle, so the rays are the ones the sight
//! tests use); where a solid stands in one, the members of that sector are
//! held short of it. That is eight lines and a few halvings for the whole
//! swarm, however many it is drawn as.
//!
//! What it gives up, from afford.md: nothing in it can be hit alone (it is
//! one box with one health), none can flee or fight on its own, none stands
//! on a ledge a body would not. Gnats, a shoal, a flock overhead.
//!
//! **Not in the `World` snapshot yet.** [`SwarmRecord`] is 24 bytes and
//! [`SwarmRecord::shift`] is the line it needs in `World::shift` when it is
//! put there; that is a wiring job for the world and was left for it.
//! Nothing here allocates: [`SwarmRecord::fill`] writes into a slice the
//! caller owns.

use super::actor::{Actor, spin};
use super::fx;
use super::mind::MAX_SWARM;
use super::place::Place;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::tuning;

/// How many sectors about its middle a swarm looks for a solid in.
pub const SECTORS: usize = 8;

/// Where the swarm is, which way it faces, how many it is and how wide.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SwarmRecord {
    /// Its middle, on the floor.
    pub at: V3,
    /// Which way it faces, turns from `+x` toward `+z`.
    pub heading: Fx,
    /// How wide it spreads, metres.
    pub spread: Fx,
    pub count: u8,
}

/// How far each sector is open, as a share of the spread: `1` is clear all
/// the way.
pub type Parting = [Fx; SECTORS];

/// The golden angle, in turns: what spreads a spiral's members so none
/// lines up behind another.
const GOLDEN: Fx = Fx::from_raw(25_033);

impl SwarmRecord {
    /// The swarm an actor is, if its genome says it is one.
    pub fn of(a: &Actor) -> Option<SwarmRecord> {
        let s = a.genome.mind.swarm;
        (s.count > 0).then_some(SwarmRecord {
            at: a.at,
            heading: a.facing,
            spread: s.spread,
            count: s.count,
        })
    }

    /// What the world does to every position it keeps, on a change of
    /// frame (`World::shift`).
    pub fn shift(&mut self, by: V3) {
        self.at = self.at.add(by);
    }

    /// **How far open each sector is**: from the middle, a hand's breadth
    /// off the floor, along the sector's centre, the whole spread, then half,
    /// a quarter, an eighth. Four rays at most to a sector.
    pub fn parting(&self, place: &dyn Place) -> Parting {
        let mut open = [Fx::ONE; SECTORS];
        let from = self.at.add(V3::new(Fx::ZERO, self.lift(), Fx::ZERO));
        for (k, o) in open.iter_mut().enumerate() {
            let angle = fx(2 * k as i32 + 1, 2 * SECTORS as i32);
            let dir = V3::new(cos_turns(angle), Fx::ZERO, sin_turns(angle));
            *o = Fx::ZERO;
            let mut share = Fx::ONE;
            for _ in 0..4 {
                let to = from.add(dir.scale(self.spread.mul(share)));
                if place.clear(from, to) {
                    *o = share;
                    break;
                }
                share = share.mul(fx(1, 2));
            }
        }
        open
    }

    /// How high above the floor the middle is looked out from.
    fn lift(&self) -> Fx {
        self.spread.mul(fx(1, 8))
    }

    /// **Where member `i` is at `frame`, from the record's middle**: a point
    /// of a spiral about it, held inside what its sector leaves open, turned
    /// with the heading, plus the wander it has on its own clock. `y` is
    /// how far it hovers over the floor. A pure function of the record,
    /// the frame and the index.
    pub fn member(&self, i: usize, frame: i32, parting: &Parting) -> V3 {
        let n = (self.count as i32).max(1);
        // Equal areas: the radius grows as the root of the member's rank.
        let share = fx(2 * i as i32 + 1, 2 * n).sqrt();
        let around = Fx::from_raw(GOLDEN.raw().wrapping_mul(i as i32)).add(self.heading);
        let sector = ((around.raw() & 0xFFFF) as usize * SECTORS) >> 16;
        let radius = self.spread.mul(share).mul(parting[sector]);
        // Each member's own clock: a phase from its index, a rate from the
        // Oven, so they drift apart and back and do not buzz in step.
        let phase = member_hash(i);
        let clock = Fx::from_raw(
            ((frame as i64 * tuning::breed_swarm_rate().raw() as i64 / 60 + phase as i64) & 0xFFFF)
                as i32,
        );
        let buzz = self.spread.mul(tuning::breed_swarm_buzz());
        let local = V3::new(
            radius.mul(cos_turns(around.sub(self.heading))),
            Fx::ZERO,
            radius.mul(sin_turns(around.sub(self.heading))),
        )
        .add(V3::new(
            buzz.mul(sin_turns(clock)),
            Fx::ZERO,
            buzz.mul(cos_turns(clock.add(Fx::from_raw(phase >> 3)))),
        ));
        let flat = spin(local, self.heading);
        let hover = self
            .lift()
            .mul(Fx::ONE.add(sin_turns(clock.add(Fx::from_raw(phase >> 5)))));
        V3::new(flat.x, hover, flat.z)
    }

    /// **The whole swarm, in the world**: every member's place, as far as
    /// `out` is long (and the count). Parted round what the place has in it,
    /// each on the floor under it. Returns how many it wrote.
    pub fn fill(&self, frame: i32, place: &dyn Place, out: &mut [V3]) -> usize {
        let parting = self.parting(place);
        let n = (self.count as usize).min(MAX_SWARM).min(out.len());
        for (i, slot) in out[..n].iter_mut().enumerate() {
            let m = self.member(i, frame, &parting);
            let x = self.at.x.add(m.x);
            let z = self.at.z.add(m.z);
            *slot = V3::new(x, place.floor(x, z).add(m.y), z);
        }
        n
    }
}

/// A number from an index alone: what a member's clock starts at.
fn member_hash(i: usize) -> i32 {
    let mut z = (i as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) & 0xFFFF) as i32
}
