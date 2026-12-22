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
//!                    under the surface ([`swim_line`]), whatever is under
//!                    it, and never touches the bed. It moves at
//!                    `water_swim_speed` of a walk. **She fights**
//!                    (`water_fight`, on): the ordinary step as a body that is
//!                    not grounded -- clicks, abilities, and a dodge of
//!                    `water_dodge` of its length. No guard, no jump, and no
//!                    move that drives her up or waits for a floor
//!                    (`state::water_refuses`). With the knob off a swimmer's
//!                    step is `state::swim_the_water`, which reads none of
//!                    them. Either way [`buoy`] holds her at the surface.
//!   a bank           climbs out onto ground within `water_climb_out` over
//!                    the surface (a bank, a stone at the edge, or one whose
//!                    top is under it) in one step, which is all a hoist is:
//!                    pressed against it and stopped, she is put on its top
//!                    ([`hoist`], from where she was stopped, so a stone that
//!                    flares is found). A face higher is a wall, and the way
//!                    out is the shallows. A body wading past its knees is
//!                    hoisted the same way past its waist ([`climb_out`]).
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

/// **The column of water at a point**: its surface, and the top of whatever
/// is under it -- the bed, or a stone standing in it. `None` where the land
/// holds no water. A top over the surface is a stone or a bank standing out
/// of it. The same answer [`wet`] gives a swimmer there, asked without a body:
/// what a creature of the water asks of a point it is not yet at
/// (`breed::place::Place::water_column`).
pub fn column(ground: &Terrain, x: Fx, z: Fx) -> Option<(Fx, Fx)> {
    let over = ground.water_depth_at(x, z)?;
    let surface = ground.relief_at(x, z).add(over);
    let at = V3::new(x, surface.sub(t::water_float()), z);
    Some((surface, ground.ground_under(at)))
}

/// **How much water a body this tall needs under the surface to be in it as
/// a swimmer**: all of it, up to the knee's depth -- so the big are not shut
/// out of a lake shallower than they are tall (they go along its bed).
pub fn draught(height: Fx) -> Fx {
    height.min(t::water_knee())
}

/// **The depths a swimming creature may be at** in a column of water, as
/// where its feet are (`breed::actor` says which it wants).
#[derive(Clone, Copy, Debug)]
pub struct Depths {
    /// Up: its back `breed_dive_cover` out of the water (a body thinner than
    /// that has its feet at the surface).
    pub top: Fx,
    /// Lurking: its back that far under.
    pub under: Fx,
    /// Dived: `breed_swim_hold`'s share of the depth under the surface,
    /// whatever the depth, its back under and clear of the bed.
    pub deep: Fx,
}

/// The depths of a body this tall here; `None` in water too shallow to cover
/// it, where it cannot dive and stands on the bed.
pub fn depths(surface: Fx, bed: Fx, height: Fx) -> Option<Depths> {
    let cover = t::breed_dive_cover();
    let column = surface.sub(bed);
    if column < height.add(cover) {
        return None;
    }
    let top = surface.sub(height.sub(cover).max(Fx::ZERO)).max(bed);
    let under = surface.sub(height).sub(cover).max(bed);
    let below = column.mul(t::breed_swim_hold()).max(height.add(cover));
    let deep = surface.sub(below).max(bed.add(cover)).min(under).max(bed);
    Some(Depths { top, under, deep })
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

/// **Where a swimmer's feet are held** in this water: the one place a
/// swimmer's depth is decided. Today it is the surface's line for everybody;
/// whatever lets a body go under changes this and nothing that asks it.
pub fn swim_line(w: &Wet) -> Fx {
    w.surface.sub(t::water_float()).max(w.floor)
}

/// **A swimmer who may fight** (`tuning::water_fight`): over its head, and
/// the knob on. Off, nothing that asks this asks the ground at all.
pub fn fighting(p: &Player, ground: &Terrain) -> bool {
    t::water_fight() && afloat(p, ground)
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
/// herself up. `None` where it is no higher than her feet or is a wall. (A
/// top only a step over her feet counts: a swimmer's step has no stepping
/// up, and she is held a float under the surface, so a stone whose top is
/// under the water is a wall to her unless she is lifted onto it.)
pub fn bank_at(ground: &Terrain, from: V3, to: V3, surface: Fx) -> Option<Fx> {
    match bank_top(ground, from, to, surface) {
        Bank::Top(top) => Some(top),
        _ => None,
    }
}

/// What is at a point a swimmer might climb onto.
enum Bank {
    /// Nothing over her feet.
    None,
    /// A top she can reach.
    Top(Fx),
    /// A face higher than she can pull herself up: nothing past it is hers.
    Wall,
}

fn bank_top(ground: &Terrain, from: V3, to: V3, surface: Fx) -> Bank {
    let reach = surface.add(t::water_climb_out());
    let top = ground.ground_under(V3::new(to.x, reach, to.z));
    if top.raw() > reach.raw() {
        Bank::Wall
    } else if top.raw() > from.y.raw() {
        Bank::Top(top)
    } else {
        Bank::None
    }
}

/// **A swimmer pressed against a bank is hoisted onto it** (2026-12-21,
/// `docs/world/water10/README.md`): from where she was stopped, the ground
/// is asked at eight points out along `dir`, to a body's width past her
/// middle and `water_climb_reach` more. The first that is a top over her
/// feet and within her reach is where her feet and her middle go, so she is
/// on the stone and not beside it. Out from where she **is stopped**, not a
/// body's width from where she would be: a stone that flares has a waist
/// wider than its top, and the waist is what stops her. A face too high on
/// the way is a wall, and nothing past it is looked at.
pub fn hoist(ground: &Terrain, from: V3, dir: V3, surface: Fx) -> Option<V3> {
    if dir.flat_len().raw() == 0 {
        return None;
    }
    let far = t::body_radius().add(t::water_climb_reach());
    for i in 1..=8 {
        let d = far.mul(Fx::ratio(i, 8));
        let at = V3::new(from.x.add(dir.x.mul(d)), from.y, from.z.add(dir.z.mul(d)));
        match bank_top(ground, from, at, surface) {
            Bank::Top(top) => return Some(V3::new(at.x, top, at.z)),
            Bank::Wall => return None,
            Bank::None => {}
        }
    }
    None
}

/// **Out of the water onto a bank she is pressed against**: [`hoist`] along
/// the way she pushes (`pushing`), and then along the way into the face that
/// stopped her (`face`, the face's own normal, out of it), and she is put
/// on what she is hoisted onto, standing. Swimming or wading, in water over
/// her knees; true if she was lifted.
pub fn climb_out(p: &mut Player, ground: &Terrain, pushing: V3, face: V3) -> bool {
    let Some(w) = wet(ground, p.pos) else {
        return false;
    };
    let into = V3::new(face.x.neg(), Fx::ZERO, face.z.neg());
    let Some(on) =
        hoist(ground, p.pos, pushing, w.surface).or_else(|| hoist(ground, p.pos, into, w.surface))
    else {
        return false;
    };
    p.pos = on;
    p.vel.y = Fx::ZERO;
    p.grounded = true;
    true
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
    let line = swim_line(&w);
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
