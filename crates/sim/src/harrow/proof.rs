//! The first hunt's proof belongs to the shared bout. Until somebody lifts it,
//! it lies beside the carcass. A hunter returning from a save or restart
//! without that carcass finds it at the road with the same class hunter.

use crate::breed::{homes::FIRST_HUNT, world::FirstHunt};
use crate::{Fx, V3, World};

/// Where the road winds west out of camp.
pub const WATCH: super::Spot = super::Spot {
    x: -9100,
    z: 4000,
    facing: 180,
    radius: 280,
};

/// Start the floor ray above the watch on the west shoulder.
const WITNESS_PROBE_Y: Fx = Fx::from_int(12);
/// Trace from above the frill onto the uneven roadside.
const PLATE_PROBE_LIFT: Fx = Fx::from_int(4);

pub const RELEASE: &str = "That's a kill. The country's yours. Bring back what you find.";

/// Which place the returning hunter can see lit up. The rise is only a
/// landmark, never a checkpoint or a new interaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReturnLight {
    Plate,
    Rise,
    Hunter,
}

impl World {
    /// The watcher is invisible from the low meadow. On this side of
    /// the ridge light the saddle first. After cresting, anyone can
    /// approach the watcher from any direction, even through camp.
    pub fn harrow_return_light(&self, who: usize) -> Option<(ReturnLight, V3)> {
        let goal = self.harrow_proof_target()?;
        if !self.is_present(who) || self.players[who].health <= 0 || self.near_proof(who) {
            return None;
        }
        if self.bred.first_hunt == FirstHunt::HarrowWon {
            return Some((ReturnLight::Plate, goal));
        }
        let crest = self.harrow_saddle();
        Some(if self.players[who].pos.x < crest.x {
            (ReturnLight::Rise, crest)
        } else {
            (ReturnLight::Hunter, goal)
        })
    }

    /// Crest of the road before its descent to the feeding ground.
    pub fn harrow_saddle(&self) -> V3 {
        let (x, z) = crate::breed::homes::HARROW_HUNT_GATE;
        let p = V3::new(Fx::from_int(x), Fx::from_int(40), Fx::from_int(z)).sub(self.map_origin());
        V3::new(p.x, self.terrain().ground_under(p), p.z)
    }

    /// The hunter and plate stand on real ground in simulation coordinates.
    pub fn harrow_witness(&self) -> V3 {
        let p = V3::new(
            crate::arena::cm(WATCH.x),
            WITNESS_PROBE_Y,
            crate::arena::cm(WATCH.z),
        )
        .sub(self.map_origin());
        V3::new(p.x, self.terrain().ground_under(p), p.z)
    }

    /// A plate lies beyond the frill, towards the road. If the corpse has
    /// already been put away, the hunter brings the plate back to camp.
    pub fn harrow_plate(&self) -> Option<V3> {
        if self.bred.first_hunt != FirstHunt::HarrowWon || self.standing_course().is_some() {
            return None;
        }
        let home = self.harrow_witness();
        let mut at = match self.bred.slot_of(FIRST_HUNT) {
            Some(i) => {
                let p = self.bred.live[i].pos();
                let d = home.sub(p);
                let toward = V3::new(d.x, Fx::ZERO, d.z).normalized();
                p.add(toward.scale(crate::tuning::proof_offset()))
            }
            None => home.add(V3::new(Fx::from_int(-1), Fx::ZERO, Fx::ZERO)),
        };
        at.y = self
            .terrain()
            .ground_under(at.add(V3::new(Fx::ZERO, PLATE_PROBE_LIFT, Fx::ZERO)));
        Some(at)
    }

    /// While holding a plate the next interaction is with the witness.
    pub fn harrow_proof_target(&self) -> Option<V3> {
        if !super::is(self.arena) || self.standing_course().is_some() {
            return None;
        }
        match self.bred.first_hunt {
            FirstHunt::HarrowWon => self.harrow_plate(),
            FirstHunt::HarrowPlate => Some(self.harrow_witness()),
            _ => None,
        }
    }

    pub fn near_proof(&self, who: usize) -> bool {
        self.is_present(who)
            && self.players[who].health > 0
            && self.harrow_proof_target().is_some_and(|at| {
                let d = at.sub(self.players[who].pos);
                d.flat_len() <= crate::arena::cm(WATCH.radius)
                    && d.y.abs() <= crate::tuning::proof_height()
            })
    }

    /// Spend one ordinary Take at the appropriate spot. Each transition
    /// keeps the kill, including the plate after the token is notched.
    pub(crate) fn take_proof(&mut self, who: usize) -> bool {
        if !self.near_proof(who) {
            return false;
        }
        self.bred.first_hunt = match self.bred.first_hunt {
            FirstHunt::HarrowWon => FirstHunt::HarrowPlate,
            FirstHunt::HarrowPlate => FirstHunt::HarrowNotched,
            _ => return false,
        };
        true
    }
}
