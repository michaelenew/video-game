//! Place the glint of an already confirmed thrust on the struck joint.
//! A fixed point in front of the chest can pick a leg beside the spear.
use sim::beast::MAX_PARTS;
use sim::breed::{quarry, strike, world};
use sim::{Fx, V3, World};

const EMPTY: world::PartBox = world::PartBox {
    centre: V3::ZERO,
    axes: [V3::ZERO; 3],
    half: V3::ZERO,
    name: "",
};

pub(super) fn entry(w: &World, live: &world::Live, seat: usize) -> Option<[f32; 3]> {
    let blade = sim::state::hitbox(w.players.get(seat)?)?;
    if blade.flat || quarry::is(live) || world::swarm_of(live).is_some() {
        return None;
    }
    // Same part order and overlap as world::contact::blade. Only pose
    // once, when the mark starts, never once per streak or drawing.
    let mut parts = [EMPTY; MAX_PARTS];
    let n = world::boxes(live, w.frame as i32, w.map_origin(), &mut parts);
    let p = point(&parts[..n], blade.from, blade.to, blade.radius)?;
    Some([p.x, p.y, p.z].map(Fx::to_f32_for_render))
}

fn point(parts: &[world::PartBox], from: V3, to: V3, radius: Fx) -> Option<V3> {
    let part = parts
        .iter()
        .find(|p| !strike::decoration(p.name) && p.touches(from, to, radius))?;
    // Find where the leading edge first touches, even for a glancing
    // thrust whose centre line never enters the box. Eight halvings
    // locate a 2.4 m spear within a centimetre.
    let (mut lo, mut hi) = (from, to);
    for _ in 0..8 {
        let mid = sim::math::lerp3(lo, hi, Fx::ratio(1, 2));
        if part.touches(from, mid, radius) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let offset = hi.sub(part.centre);
    let h = part.half;
    let mut at = part.centre;
    for (axis, half) in part.axes.into_iter().zip([h.x, h.y, h.z]) {
        at = at.add(axis.scale(offset.dot(axis).clamp(half.neg(), half)));
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_face_of_a_crossed_limb_and_a_glancing_tip() {
        let x = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
        let y = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);
        let z = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
        let leg = world::PartBox {
            name: "hind.l.root",
            centre: x.scale(Fx::from_int(2)),
            axes: [y, z, x],
            half: V3::new(Fx::ONE, Fx::ONE, Fx::ratio(1, 2)),
        };
        let strike = |hand: V3| {
            point(
                &[leg],
                hand,
                hand.add(x.scale(Fx::from_int(3))),
                Fx::ratio(1, 4),
            )
        };
        let face = x.scale(Fx::ratio(3, 2));
        assert_eq!(strike(V3::ZERO), Some(face));
        assert_eq!(strike(y.scale(Fx::ratio(6, 5))), Some(face.add(y)));
        assert_eq!(strike(y.scale(Fx::ratio(13, 10))), None);
    }
}
