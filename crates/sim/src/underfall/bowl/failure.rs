use super::{World, intact};

impl World {
    pub fn roof_intact(&self) -> bool {
        self.arena == crate::underfall::START
            && self.heave.line == 0
            && (crate::scene::column::is(self)
                || crate::breed::quarry::ambush(&self.bred.live[0]).is_some()
                || crate::breed::quarry::on_the_line(&self.bred.live[0])
                    .is_some_and(|(line, _)| line == crate::heave::BOWL_LINE))
    }

    pub(crate) fn breaks_the_roof(&self) -> bool {
        use crate::breed::quarry;
        let l = &self.bred.live[0];
        self.roof_intact()
            && l.alive()
            && quarry::Tail::of(l).beating() == Some(quarry::lands_at())
            && quarry::pieces(l)[quarry::PLATES / 2..].iter().any(|piece| {
                let at = piece.at;
                crate::atlas::underfall().in_hole(at.x, at.z) && !intact().in_hole(at.x, at.z)
            })
    }
}

/// Time for the break to travel from the striking plate to this map point.
/// The nearest four metres fail together. A seam then races ahead of the
/// falling shelves, with oblique ledges lingering beyond the point of impact.
pub fn failure_delay(hit: crate::V3, x: crate::Fx, z: crate::Fx) -> u32 {
    let d = crate::math::wide_flat_dist(hit, crate::V3::new(x, hit.y, z));
    d.sub(crate::Fx::from_int(4)).max(crate::Fx::ZERO).raw() as u32 / 65536
}
