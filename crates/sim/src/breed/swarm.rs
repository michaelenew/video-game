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
//! and wanders a little about it on a clock of its own. **It keeps off
//! solids**: each thing that stands near the middle is a half-plane its
//! members stay this side of ([`crate::arena::Hem`]), which fades out past
//! the thing's ends, so they close up round it. All of it is **smooth in
//! where the swarm is**: there is no room for state, so a member's place may
//! not turn on a yes or a no, or it jumps the frame the answer changes (it
//! was eight sectors' rays, halved until clear: 8 m in a frame). A thing
//! looked at from the middle costs one hem, and each member a few multiplies
//! a hem.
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
use crate::arena::Hem;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::{V3, smoothstep};
use crate::tuning;

/// How much higher than the swarm's middle a member may stand on a bank or a
/// step; what stands higher than this it keeps off.
const STEP: Fx = fx(1, 1);
/// Half of it: what stands no higher is only stepped on.
const HALF: Fx = fx(1, 2);

/// The most solids a swarm keeps off at once. More than any place has within
/// its reach (a ring of stones has fifty-six): which were left out changed from
/// frame to frame, and its members jumped.
pub const HEMS: usize = 64;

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
    /// ([`super::herd::Note`]); nought for nobody. **Of every other swarm,
    /// how high it has risen** off where it hovers, raw metres: it gathers
    /// before a rush ([`gathered`]).
    pub note: i32,
    /// Its members are animals that stand on the ground, each in its own place,
    /// and not a cloud that wanders over it.
    pub herd: bool,
    /// Which way he goes, turns.
    pub his: Fx,
    /// Its members have wings ([`winged`]): they hover. Without, each stands
    /// on whatever is under it.
    pub flies: bool,
}

/// Has its body a pair of wings?
pub fn winged(g: &super::Genome) -> bool {
    g.pairs().any(|(_, p)| p.role == super::Role::Wing)
}

/// **How far gathered a swarm is `frame` frames into a rush**, nought to one:
/// drawn in over the first two thirds of the windup, held through the rest of
/// it and all the while it goes, and let out again over the recovery. **The
/// rush's tell**: nought only before and after, so it is never struck from
/// full width.
pub fn gathered(frame: i32, startup: i32, active: i32, recovery: i32) -> Fx {
    let drawn = (startup - startup / 3).max(1);
    let share = if frame <= startup + active {
        Fx::ratio(frame, drawn)
    } else {
        Fx::ratio(startup + active + recovery - frame, recovery.max(1))
    };
    smoothstep(share.min(Fx::ONE).max(Fx::ZERO))
}

/// The most hems a move's whole way is kept off.
pub const WAY_HEMS: usize = 192;

/// **A move that carries the swarm**: where its middle ends, and how much of
/// the whole way there its members are kept off, nought to one. A member kept
/// off everything along the way keeps its place while the middle goes past,
/// so the cloud narrows to what clears the path and widens after.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Carried {
    pub from: V3,
    pub to: V3,
    pub share: Fx,
}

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
            flies: winged(&a.genome),
        })
    }

    /// What the world does to every position it keeps, on a change of
    /// frame (`World::shift`).
    pub fn shift(&mut self, by: V3) {
        self.at = self.at.add(by);
    }

    /// How high over the floor its members hover, on the average.
    fn lift(&self) -> Fx {
        self.spread.mul(fx(1, 8))
    }

    /// **Where member `i` is at `frame`, from the record's middle**: a point
    /// of a spiral about it, plus the wander it has on its own clock, turned
    /// with the heading. `y` is how far it hovers over the floor. A pure
    /// function of the record, the frame and the index.
    pub fn member(&self, i: usize, frame: i32) -> V3 {
        let n = (self.count as i32).max(1);
        // Equal areas: the radius grows as the root of the member's rank.
        let radius = self.spread.mul(fx(2 * i as i32 + 1, 2 * n).sqrt());
        let base = spiral(i);
        if self.herd {
            // Strung out: some close in, some well out, and a few stragglers.
            let (out, turn) = super::herd::strung(i, radius, base);
            let out = out.min(self.spread);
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
        // Never past its spread, the wander and all.
        let out = local.len();
        if out > self.spread && out > Fx::ZERO {
            local = local.scale(self.spread.div(out));
        }
        let flat = spin(local, self.heading);
        let hover = if self.flies {
            self.lift()
                .mul(Fx::ONE.add(sin_turns(clock.add(Fx::from_raw(phase >> 5)))))
        } else {
            Fx::ZERO
        };
        V3::new(flat.x, hover, flat.z)
    }

    /// **The whole swarm, in the world**: every member's place, as far as
    /// `out` is long (and the count), kept off what the place has in it
    /// ([`kept_off`]). Each member sits on the floor under it. Returns how
    /// many it wrote.
    pub fn fill(&self, frame: i32, place: &dyn Place, out: &mut [V3]) -> usize {
        self.fill_carried(frame, place, None, out)
    }

    /// [`SwarmRecord::fill`] in the middle of a move that carries it.
    pub fn fill_carried(
        &self,
        frame: i32,
        place: &dyn Place,
        carried: Option<Carried>,
        out: &mut [V3],
    ) -> usize {
        let mut hems = [Hem::default(); HEMS];
        let reach = self
            .spread
            .mul(Fx::ONE.add(tuning::breed_swarm_buzz()))
            .add(tuning::breed_swarm_shy())
            .add(if self.herd {
                tuning::herd_burst().add(tuning::herd_lane())
            } else {
                Fx::ONE
            });
        // A member can stand a full step uphill from the middle. Keep
        // the trunk on that bank solid all the way up the step, then
        // fade its influence over the next half step.
        let clearance = if self.herd { STEP } else { STEP.add(HALF) };
        let under = self.at.y.add(clearance);
        let found = place.hems(self.at, reach, self.at.y.add(HALF), under, &mut hems);
        let hems = &hems[..found];
        let shy = tuning::breed_swarm_shy();
        // A cloud rotates with its body, so its rim needs more room to
        // fan out around a corner. A herd keeps its heading as it turns.
        let fan = if self.herd {
            tuning::herd_fan()
        } else {
            tuning::breed_swarm_fan()
        };
        // What stands by the whole of a move's way, a step at a time.
        let mut along = [Hem::default(); WAY_HEMS];
        let mut met = 0;
        let carried = carried.filter(|c| c.share > Fx::ZERO && c.from != c.to);
        if let Some(c) = carried {
            let way = c.to.sub(c.from);
            let steps = (way.len().div(STEP).to_int() + 1).clamp(1, (WAY_HEMS / 8) as i32);
            for k in 0..=steps {
                let at = c.from.add(way.scale(Fx::ratio(k, steps)));
                met += place.hems(at, reach, self.at.y.add(HALF), under, &mut along[met..]);
            }
        }
        let met = one_of_each(&mut along[..met]);
        let along = &along[..met];
        let n = (self.count as usize).min(MAX_SWARM).min(out.len());
        for (i, slot) in out[..n].iter_mut().enumerate() {
            let mut m = self.member(i, frame);
            if self.herd {
                m = super::herd::gives_way(m, self.note, self.his);
            } else {
                m.y = m.y.add(Fx::from_raw(self.note));
            }
            let mut kept = kept_off(m, self.at.y, under, hems, shy, fan);
            if let Some(c) = carried {
                let whole = kept_off(m, self.at.y, under, along, shy, fan);
                kept = kept.add(whole.sub(kept).scale(c.share));
            }
            let mut m = kept;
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
                    && let Some((surface, _)) = place.water_column(V3::new(x, self.at.y, z))
                {
                    ground = ground.max(self.at.y.min(surface));
                }
                at = V3::new(x, ground.add(m.y), z);
                if !place.buried(at) {
                    break;
                }
                // Only what no hem said (a shape its box is not): in toward the
                // middle, whose own spot the last is.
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

/// **`m`, a place about the middle, kept off every hem**: moved straight back
/// off each it is past, by all of that within the thing's own width, and by
/// `fan` less for each metre past its end; a thing only just too high to step
/// onto, or only just low enough overhead to be in the way, by a share. Every
/// step of it is smooth in `m` and in the hems, and none takes `m` further
/// from the middle. Twice over, for what one pushes into another.
fn kept_off(mut m: V3, at: Fx, under: Fx, hems: &[Hem], shy: Fx, fan: Fx) -> V3 {
    for _ in 0..2 {
        let before = m;
        for h in hems {
            // Stood on, or passed under, by shares as the middle steps up
            // or down.
            let share = h
                .top
                .sub(at.add(HALF))
                .min(under.sub(h.bottom))
                .div(HALF)
                .clamp(Fx::ZERO, Fx::ONE);
            if h.hole > Fx::ZERO {
                let from = V3::new(m.x.sub(h.nx), Fx::ZERO, m.z.sub(h.nz));
                let far = from.len();
                let most = h.hole.sub(shy).max(Fx::ZERO);
                if far > most {
                    let by = far.sub(most).mul(share).div(far);
                    m.x = m.x.sub(from.x.mul(by));
                    m.z = m.z.sub(from.z.mul(by));
                }
                continue;
            }
            let past =
                m.x.mul(h.nx)
                    .add(m.z.mul(h.nz))
                    .sub(h.off.sub(shy).max(Fx::ZERO));
            if past <= Fx::ZERO {
                continue;
            }
            let side = m.z.mul(h.nx).sub(m.x.mul(h.nz));
            let over = h.from.sub(side).max(side.sub(h.to)).max(Fx::ZERO);
            let by = past.sub(over.mul(fan)).max(Fx::ZERO).mul(share);
            m.x = m.x.sub(h.nx.mul(by));
            m.z = m.z.sub(h.nz.mul(by));
        }
        // Nothing moved it: a second round would not either.
        if m == before {
            break;
        }
    }
    m
}

/// How near two faces' ways must be to be one face.
const SAME_WAY: Fx = fx(1, 64);

/// **One face of a rock met at several places along a way is one hem**: the
/// nearest of it, as wide as all of them. So what a member is kept off along
/// a rush is what stands there, and not that over again for every step of it
/// (the most of what four swarms cost to draw). Returns how many are left, at
/// the front of `hems`.
fn one_of_each(hems: &mut [Hem]) -> usize {
    let mut n = 0;
    for i in 0..hems.len() {
        let h = hems[i];
        let same = hems[..n].iter_mut().find(|k| {
            h.hole == Fx::ZERO
                && k.hole == Fx::ZERO
                && k.top == h.top
                && k.bottom == h.bottom
                && k.nx.sub(h.nx).abs() <= SAME_WAY
                && k.nz.sub(h.nz).abs() <= SAME_WAY
        });
        match same {
            Some(k) => {
                k.off = k.off.min(h.off);
                k.from = k.from.min(h.from);
                k.to = k.to.max(h.to);
            }
            None => {
                hems[n] = h;
                n += 1;
            }
        }
    }
    n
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
