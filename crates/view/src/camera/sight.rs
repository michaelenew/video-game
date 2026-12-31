//! When a tell lines up with the hunter, let it read through the hunter's
//! silhouette. The reticle can be well above both on a downhill approach.
//! Keep the eye and its aim untouched. Never fade the other combatant.

use super::Framing;
use crate::math::{V3, add, dot, length, normalize_or, scale, sub};
use sim::breed::world;

#[derive(Default)]
pub struct Sightline {
    dim: f32,
}

impl Sightline {
    /// Additional translucency for the local player only.
    pub fn dim(&self) -> f32 {
        self.dim
    }

    /// Ease in within a few frames of the warning. Ease out more slowly
    /// so running and bobbing heads do not make the hunter strobe.
    pub fn update(&mut self, dt: f32, frame: &Framing, feet: V3, w: &sim::World) {
        let goal = obstruction(frame, feet, w);
        let seconds = if goal > self.dim { 0.050 } else { 0.125 };
        self.dim += (goal - self.dim) * (1. - (-dt.max(0.) / seconds).exp());
        if self.dim < 0.001 {
            self.dim = 0.;
        }
    }
}

fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn point(v: sim::V3) -> V3 {
    [crate::fx(v.x), crate::fx(v.y), crate::fx(v.z)]
}

fn obstruction(frame: &Framing, feet: V3, w: &sim::World) -> f32 {
    if !w.bred.on || !w.bred.stirring() {
        return 0.;
    }
    let forward = normalize_or(sub(frame.look_at, frame.eye), [0., 0., 1.]);
    let hero = sub(feet, frame.eye);
    let mut best = 0_f32;
    for l in &w.bred.live {
        if !l.alive()
            || (l.act != 3 && !l.brain.pursuit.chasing())
            || sim::breed::quarry::is(l)
            || world::swarm_of(l).is_some()
        {
            continue;
        }
        let range = length(sub(point(world::stands(l)), feet));
        if range >= 38. {
            continue;
        }
        let mut parts = [world::PartBox {
            centre: sim::V3::ZERO,
            axes: [sim::V3::ZERO; 3],
            half: sim::V3::ZERO,
            name: "",
        }; sim::beast::MAX_PARTS];
        let n = world::boxes(l, w.frame as i32, w.map_origin(), &mut parts);
        for b in &parts[..n] {
            // The leading face carries the commitment, the shoulders
            // its direction. A sweeping tail alone cannot obscure them.
            if !matches!(
                b.name,
                "head" | "head, muzzle" | "shoulders" | "thorax" | "seg0"
            ) {
                continue;
            }
            let target = sub(point(b.centre), frame.eye);
            let value = cover(forward, hero, target);
            best = best.max(value * (1. - smooth(27., 38., range)));
        }
    }
    best
}

/// Where the ray to the dangerous part crosses the plane of the local
/// hunter. Distances here are metres at the hunter, independent of FOV,
/// monitor size and aspect ratio.
fn cover(forward: V3, hero: V3, target: V3) -> f32 {
    let centre = add(hero, [0., 0.98, 0.]);
    let player = dot(centre, forward);
    let enemy = dot(target, forward);
    let beyond = enemy - player;
    if player <= 0. || beyond <= 0. {
        return 0.;
    }
    let gap = sub(scale(target, player / enemy), centre);
    let lateral = gap[0].hypot(gap[2]);
    let across = 1. - smooth(0.16, 0.58, lateral);
    let overlap = 1. - smooth(0.64, 1.04, gap[1].abs());
    // At contact the animal fills much more of the picture. Give
    // the hunter their full weight back as the two meet.
    0.72 * across * overlap * smooth(0., 3.5, beyond)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_rush_below_the_reticle_needs_a_clear_line_only_while_covered() {
        let eye = [0., 0., 1.];
        let hero = [0., -3., 7.];
        let at = |x, y, z| cover(eye, hero, [x, y, z]);
        assert!(at(0., -6., 21.) > 0.7);
        assert_eq!(at(4., -6., 21.), 0.);
        assert_eq!(at(0., 0., 21.), 0.);
        assert_eq!(at(0., -2., 5.), 0.);
        assert!(at(0., -2., 8.) < 0.2);
    }
}
