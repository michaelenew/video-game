//! **Water a body wades and swims in** (2026-12-20, the owner: "it is very
//! clearly unfinished to simply walk into the water with no resistance, and
//! keep walking along the bed with normal land traversal movement"; the
//! Underfall's blind walkers crossed the lake by its bed, four of four).
//!
//! The smallest honest water, by how deep it is over the ground a body is on
//! (`Terrain::water_depth_at`, the one question; the land's own water level
//! minus its height):
//!
//! ```text
//!   to the knee      walks as on land.
//!   knee to waist    slowed, eased in: full land speed at the knee, the
//!                    waist's share (`water_waist_slow`) at the waist.
//!   waist to over    slowed further, down to the swim's speed at the depth
//!   its head         the head goes under (`water_swim_from`).
//!   over its head    swims. The body is held with its feet `water_float`
//!                    under the surface, whatever is under it, and never
//!                    touches the bed. It moves at `water_swim_speed` of a
//!                    walk. It cannot jump, dodge, guard or use an ability,
//!                    and takes no click: a swimmer's step is
//!                    `state::swim_the_water`, which returns before any of
//!                    them is read. A move already under way when the water
//!                    closes over her runs out; she is held at the surface
//!                    through it all the same ([`buoy`]).
//!   a bank           climbs out onto ground within `water_climb_out` over
//!                    the surface (a bank, a stone at the edge) in one step,
//!                    which is all a hoist is; a face higher is a wall, and
//!                    the way out is the shallows.
//! ```
//!
//! **No state.** Whether a body swims is worked out from where it is, every
//! frame ([`afloat`]): a flag kept would be one more thing a rollback could
//! hold wrong. The wading slow rides on the ordinary slow (`Player::slow`).
//!
//! A fall into deep water is a soft landing: a swimmer is never footed, so
//! the fall rule never meets it, and [`buoy`] restarts its fall at the
//! surface.
//!
//! Arenas fought on alone have no depth of water (a pool there is a box to
//! stand on), so this changes nothing in a versus stage.

use crate::arena::Terrain;
use crate::fixed::Fx;
use crate::state::Player;
use crate::{V3, tuning as t};

/// What water is over the ground at a body.
#[derive(Clone, Copy, Debug)]
pub struct Wet {
    /// The water's surface, in the place's coordinates.
    pub surface: Fx,
    /// How deep it is over the highest thing under the body (the land, or a
    /// stone it stands on).
    pub depth: Fx,
    /// That highest thing's top.
    pub floor: Fx,
}

/// The water over a point, if any: asks the land, and only then what stands
/// on it.
pub fn wet(ground: &Terrain, at: V3) -> Option<Wet> {
    let over = ground.water_depth_at(at.x, at.z)?;
    let surface = ground.relief_at(at.x, at.z).add(over);
    let floor = ground.ground_under(at).min(surface);
    Some(Wet {
        surface,
        depth: surface.sub(floor),
        floor,
    })
}

/// How fast a body walks in water this deep over its feet, as a share of its
/// walk. One on the knee and shallower; eased down to the waist's share at
/// the waist; on down to the swim's over the head.
pub fn pace(depth: Fx) -> Fx {
    let (knee, waist) = (t::water_knee(), t::water_waist().max(t::water_knee()));
    let head = t::water_swim_from().max(waist);
    let (waist_pace, swim_pace) = (t::water_waist_slow(), t::water_swim_speed());
    if depth.raw() <= knee.raw() {
        Fx::ONE
    } else if depth.raw() <= waist.raw() {
        crate::math::lerp(Fx::ONE, waist_pace, share(depth.sub(knee), waist.sub(knee)))
    } else if depth.raw() < head.raw() {
        crate::math::lerp(
            waist_pace,
            swim_pace,
            share(depth.sub(waist), head.sub(waist)),
        )
    } else {
        swim_pace
    }
}

fn share(part: Fx, whole: Fx) -> Fx {
    if whole.raw() <= 0 {
        Fx::ONE
    } else {
        part.div(whole).clamp(Fx::ZERO, Fx::ONE)
    }
}

/// Can this body be in the water at all: on its feet or in the air, alive,
/// not on a creature's back or hanging from a ledge, not the Blood mage under
/// her own ground.
fn may_be_wet(p: &Player) -> bool {
    p.health > 0 && !p.aboard() && !p.ledge.is_some() && !p.swimming()
}

/// **Is this body swimming**: over its head in water, and in it. Derived, so
/// the renderer reads the same answer the step does.
pub fn afloat(p: &Player, ground: &Terrain) -> bool {
    may_be_wet(p)
        && wet(ground, p.pos).is_some_and(|w| {
            w.depth.raw() >= t::water_swim_from().raw() && p.pos.y.raw() <= w.surface.raw()
        })
}

/// How wet a wader's feet are, for the slowing: the water over the ground
/// it stands on, and no more than what reaches up from its feet.
pub fn wading(p: &Player, ground: &Terrain) -> Option<Fx> {
    if !may_be_wet(p) {
        return None;
    }
    let w = wet(ground, p.pos)?;
    let feet = w.surface.sub(p.pos.y).min(w.depth);
    (feet.raw() > t::water_knee().raw()).then_some(feet)
}

/// Where a swimmer's feet go to climb out at `to`: the top of what is there,
/// if it is over her feet and no higher over the surface than she can pull
/// herself up. `None` where it is no higher than a step (the walk gets her
/// up that) or is a wall.
pub fn bank_at(ground: &Terrain, from: V3, to: V3, surface: Fx) -> Option<Fx> {
    let reach = surface.add(t::water_climb_out());
    let top = ground.ground_under(V3::new(to.x, reach, to.z));
    (top.raw() > from.y.add(t::step_over()).raw() && top.raw() <= reach.raw()).then_some(top)
}

/// **Held at the surface**, after the step, for anybody in water over their
/// head: the feet come to `water_float` under the surface (never lower than
/// the ground under them) at no more than `water_buoy` a second, whatever the
/// body was doing -- walking, falling in, knocked down. Never footed, so
/// there is no landing to hurt, and the fall starts again from here.
pub fn buoy(p: &mut Player, ground: &Terrain) {
    if !may_be_wet(p) {
        return;
    }
    let Some(w) = wet(ground, p.pos) else { return };
    if w.depth.raw() < t::water_swim_from().raw() || p.pos.y.raw() > w.surface.raw() {
        return;
    }
    let line = w.surface.sub(t::water_float()).max(w.floor);
    let step = t::water_buoy().mul(crate::DT);
    let gap = line.sub(p.pos.y);
    if gap.abs().raw() <= step.raw() {
        p.pos.y = line;
        p.vel.y = Fx::ZERO;
    } else if gap.raw() > 0 {
        p.pos.y = p.pos.y.add(step);
        p.vel.y = t::water_buoy();
    } else {
        p.pos.y = p.pos.y.sub(step);
        p.vel.y = t::water_buoy().neg();
    }
    p.grounded = false;
    p.fall_over = p.pos.y.sub(t::fall_free());
}
