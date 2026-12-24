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
//! solids**: eight sectors about the middle are looked along, centre and
//! both edges ([`Place::clear`], from the middle, so the rays are the ones
//! the sight tests use); where a solid stands in one, the members of that
//! sector are held short of it, and where there is one anywhere each member
//! is looked along and drawn in to the near side. Sixteen lines for the
//! swarm in open ground, however many it is drawn as.
//!
//! What it gives up, from afford.md: nothing in it can be hit alone (it is
//! one box with one health), none can flee or fight on its own, none stands
//! on a ledge a body would not. Gnats, a shoal, a flock overhead.
//!
//! **In the world** (round 4, `world::swarm_of`): the record is not stored,
//! it is the creature's own [`world::Live`](super::world::Live) -- its place
//! and its facing -- and its genome's count and spread, so it costs the
//! snapshot nothing and has nothing to shift. [`SwarmRecord::shift`] is for a
//! swarm held outside a world.
//! Nothing here allocates: [`SwarmRecord::fill`] writes into a slice the
//! caller owns.

use super::actor::{Actor, spin};
use super::fx;
use super::mind::MAX_SWARM;
use super::place::Place;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::tuning;

/// How much higher than the swarm's middle a member may stand on a bank or a step.
const STEP: Fx = fx(2, 1);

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
    /// Its members swim: in water they are at the swarm's depth. A land
    /// swarm's stand on whatever is under them, the bed of the lake too.
    pub swims: bool,
    /// Who a herd's members give way to, and how long since it was struck
    /// ([`super::herd::Note`]); nought for nobody, and for every other swarm.
    pub note: i32,
    /// Its members are animals that stand on the ground, each in its own place,
    /// and not a cloud that wanders over it.
    pub herd: bool,
    /// Which way he goes, turns.
    pub his: Fx,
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
            swims: a.caps.swims,
            note: 0,
            herd: false,
            his: Fx::ZERO,
        })
    }

    /// What the world does to every position it keeps, on a change of
    /// frame (`World::shift`).
    pub fn shift(&mut self, by: V3) {
        self.at = self.at.add(by);
    }

    /// **How far open each sector is**: from the middle, a hand's breadth
    /// off the floor, along the sector's centre and along each of its two
    /// edges, the whole spread, then half, a quarter, an eighth; the least
    /// of the three is the sector's. Sixteen lines for the whole swarm and
    /// four tries at most to each, however many it is drawn as.
    pub fn parting(&self, place: &dyn Place) -> Parting {
        let from = self.at.add(V3::new(Fx::ZERO, self.lift(), Fx::ZERO));
        let along = |angle: Fx| {
            let dir = V3::new(cos_turns(angle), Fx::ZERO, sin_turns(angle));
            let mut share = Fx::ONE;
            for _ in 0..4 {
                if place.clear(from, from.add(dir.scale(self.spread.mul(share)))) {
                    return share;
                }
                share = share.mul(fx(1, 2));
            }
            Fx::ZERO
        };
        let mut edge = [Fx::ONE; SECTORS];
        for (k, e) in edge.iter_mut().enumerate() {
            *e = along(fx(k as i32, SECTORS as i32));
        }
        let mut open = [Fx::ONE; SECTORS];
        for (k, o) in open.iter_mut().enumerate() {
            let centre = along(fx(2 * k as i32 + 1, 2 * SECTORS as i32));
            *o = centre.min(edge[k]).min(edge[(k + 1) % SECTORS]);
        }
        open
    }

    /// How high above the floor the middle is looked out from.
    fn lift(&self) -> Fx {
        self.spread.mul(fx(1, 8))
    }

    /// Which sector member `i` is nominally in: where the spiral puts it,
    /// turned with the heading.
    fn sector(&self, i: usize) -> usize {
        let around = spiral(i).add(self.heading);
        ((around.raw() & 0xFFFF) as usize * SECTORS) >> 16
    }

    /// **Where member `i` is at `frame`, from the record's middle**: a point
    /// of a spiral about it, plus the wander it has on its own clock, turned
    /// with the heading and held inside what its sector leaves open. `y` is
    /// how far it hovers over the floor. A pure function of the record, the
    /// frame and the index.
    pub fn member(&self, i: usize, frame: i32, parting: &Parting) -> V3 {
        let n = (self.count as i32).max(1);
        // Equal areas: the radius grows as the root of the member's rank.
        let radius = self.spread.mul(fx(2 * i as i32 + 1, 2 * n).sqrt());
        let base = spiral(i);
        if self.herd {
            // Strung out: some close in, some well out, and a few stragglers.
            let (out, turn) = super::herd::strung(i, radius, base);
            let out = out.min(self.spread.mul(parting[self.sector(i)]));
            let turn = turn.add(self.heading);
            return V3::new(out.mul(cos_turns(turn)), Fx::ZERO, out.mul(sin_turns(turn)));
        }
        // Each member's own clock: a phase from its index, a rate from the
        // Oven, so they drift apart and back and do not buzz in step.
        let phase = member_hash(i);
        let clock = Fx::from_raw(
            ((frame as i64 * tuning::breed_swarm_rate().raw() as i64 / 60 + phase as i64) & 0xFFFF)
                as i32,
        );
        let buzz = self.spread.mul(tuning::breed_swarm_buzz());
        let mut local = V3::new(
            radius.mul(cos_turns(base)).add(buzz.mul(sin_turns(clock))),
            Fx::ZERO,
            radius
                .mul(sin_turns(base))
                .add(buzz.mul(cos_turns(clock.add(Fx::from_raw(phase >> 3))))),
        );
        // Held short of what its sector leaves open: the whole record, the
        // wander too, stays on its side of a solid.
        let room = self.spread.mul(parting[self.sector(i)]);
        let out = local.len();
        if out > room && out > Fx::ZERO {
            local = local.scale(room.div(out));
        }
        let flat = spin(local, self.heading);
        let hover = self
            .lift()
            .mul(Fx::ONE.add(sin_turns(clock.add(Fx::from_raw(phase >> 5)))));
        V3::new(flat.x, hover, flat.z)
    }

    /// **The whole swarm, in the world**: every member's place, as far as
    /// `out` is long (and the count). Parted round what the place has in it:
    /// where a sector is blocked anywhere, every member is looked along
    /// (a ray each) and one whose line is short is drawn in until it clears;
    /// with all eight sectors open all the way it costs the sixteen lines
    /// and nothing more. Each member sits on the floor under it. A solid
    /// narrower than a sector is at its range can slip between the lines
    /// and the swarm flows through it: a post, not a wall. Returns how many
    /// it wrote.
    pub fn fill(&self, frame: i32, place: &dyn Place, out: &mut [V3]) -> usize {
        let parting = self.parting(place);
        let from = self.at.add(V3::new(Fx::ZERO, self.lift(), Fx::ZERO));
        let blocked = parting.iter().any(|o| *o < Fx::ONE);
        let n = (self.count as usize).min(MAX_SWARM).min(out.len());
        for (i, slot) in out[..n].iter_mut().enumerate() {
            let mut m =
                super::herd::gives_way(self.member(i, frame, &parting), self.note, self.his);
            if blocked {
                for _ in 0..4 {
                    let to = self.at.add(V3::new(m.x, self.lift(), m.z));
                    if place.clear(from, to) {
                        break;
                    }
                    m = V3::new(m.x.mul(fx(1, 2)), m.y, m.z.mul(fx(1, 2)));
                }
            }
            // On whatever is there to stand on, a bank or a step as well as the
            // land, up to what the middle could step onto; and out of any solid
            // the sector's lines passed the corner of, drawn in toward the
            // middle until it is not in one.
            let mut at = V3::ZERO;
            for tries in 0..=4 {
                let x = self.at.x.add(m.x);
                let z = self.at.z.add(m.z);
                let mut ground = place.top(x, z, self.at.y.add(STEP));
                // In water they swim at the depth the swarm is at, not on
                // the bed under it.
                if self.swims
                    && let Some((surface, _)) = place.water_column(x, z)
                {
                    ground = ground.max(self.at.y.min(surface));
                }
                at = V3::new(x, ground.add(m.y), z);
                if !place.buried(at) {
                    break;
                }
                // The last is the middle's own spot: with the middle against a
                // wall, no share of the way there is out of it.
                let share = if tries < 3 { fx(1, 2) } else { Fx::ZERO };
                m = V3::new(m.x.mul(share), m.y, m.z.mul(share));
            }
            // With the middle hard against a rock even that may not do: the
            // middle, which is kept out of rock, is.
            if place.buried(at) {
                let ground = place.top(self.at.x, self.at.z, self.at.y.add(STEP));
                at = V3::new(self.at.x, ground.max(self.at.y).add(m.y), self.at.z);
            }
            *slot = at;
        }
        n
    }
}

/// Where member `i` is round the middle in the swarm's own frame, in turns:
/// the golden angle each, so no two line up.
fn spiral(i: usize) -> Fx {
    Fx::from_raw(GOLDEN.raw().wrapping_mul(i as i32))
}

/// A number from an index alone: what a member's clock starts at.
pub(super) fn member_hash(i: usize) -> i32 {
    let mut z = (i as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) & 0xFFFF) as i32
}
