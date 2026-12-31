use super::{Fx, V3, World, intact};
use crate::{breed::quarry, heave, tuning as t};

impl World {
    pub fn roof_intact(&self) -> bool {
        self.arena == crate::underfall::START
            && matches!(self.heave.line, 0 | heave::BODY_LINE)
            && self.heave.breach().is_none()
            && (crate::scene::column::is(self)
                || crate::breed::quarry::ambush(&self.bred.live[0]).is_some()
                || crate::breed::quarry::on_the_line(&self.bred.live[0])
                    .is_some_and(|(line, _)| line == crate::heave::BOWL_LINE))
    }

    /// The fleeing lure draws its owner into the turn around the bowl.
    /// It need not be tied to the cart, or even land the subsequent blow.
    pub(crate) fn back_rises(&self) -> bool {
        let l = &self.bred.live[0];
        self.roof_intact()
            && l.alive()
            && quarry::on_the_line(l).is_some_and(|(line, at)| {
                line == heave::BOWL_LINE
                    && heave::length(line).sub(at) <= t::heave_bowl_lead()
                    && quarry::Tail::of(l).doing() == quarry::Doing::Run
            })
    }

    pub(crate) fn roof_strike(&self) -> Option<V3> {
        let l = &self.bred.live[0];
        if !self.roof_intact()
            || !l.alive()
            || quarry::Tail::of(l).beating() != Some(quarry::lands_at())
        {
            return None;
        }
        quarry::pieces(l)[quarry::PLATES / 2..]
            .iter()
            .rev()
            .filter_map(|piece| {
                let floor = intact().relief_at(piece.at);
                quarry::ground_contact(piece, floor)
            })
            .find(|at| {
                crate::atlas::underfall().in_hole(at.x, at.z) && !intact().in_hole(at.x, at.z)
            })
    }
}

/// Support fails first along a narrow fault from the striking plate to
/// the weakened roof over the burrow. Turf breaks away to either side of
/// the fault. The overhanging bank holds longer than the steep scarp.
/// Return ticks since the strike for both the floor and its drawn shelves.
pub fn failure_delay(hit: V3, x: Fx, z: Fx) -> u32 {
    let (mx, mz) = super::BODY[0];
    let fault = V3::new(Fx::ratio(mx, 100), hit.y, Fx::ratio(mz, 100)).sub(hit);
    let dir = fault.normalized();
    let p = V3::new(x, hit.y, z).sub(hit);
    let nearest = dir.scale(p.dot(dir).clamp(Fx::ZERO, fault.len()));
    let gap = p
        .sub(nearest)
        .len()
        .sub(t::heave_fault_half())
        .max(Fx::ZERO);
    let shelf = p.x.mul(dir.z) < p.z.mul(dir.x);
    let ticks = if shelf {
        gap.mul(t::heave_shelf_delay())
    } else {
        gap.mul(t::heave_scarp_delay())
    };
    (ticks.raw() as u32 >> 16).min(heave::Heave::LAST_FALL)
}

impl heave::Heave {
    /// Upper bound on the lifetime of any still loaded shelf.
    pub(crate) const LAST_FALL: u32 = 180;
}
