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
//! **Water too steep to swim** ([`too_steep`]): where a way of water comes
//! down a fall, its surface steeper than `water_swim_slope`, it is still
//! there for whoever draws or hears it and the floor is still water, but
//! nothing is in it. A body, and a shot, get the answers of dry ground: it
//! drops through to the bed, where the ground's own rules (slide, wall) hold.
//!
//! Arenas fought on alone have no depth of water (a pool there is a box to
//! stand on), so this changes nothing in a versus stage.

use crate::arena::{Edge, Terrain};
use crate::class::Class;
use crate::fixed::Fx;
use crate::species::SpeciesId;
use crate::state::{Grip, Ledge, Player};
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

/// **Is water whose surface has this slope too steep to be in?** The one
/// place that is decided; `Atlas::water_depth_at` and
/// `Atlas::swim_surface_at` ask it.
pub fn too_steep(pitch: Fx) -> bool {
    pitch.raw() > t::water_swim_slope().raw()
}

/// The water over a point, if any: asks the land, and only then what stands
/// on it.
pub fn wet(ground: &Terrain, at: V3) -> Option<Wet> {
    let over = ground.water_depth_at(at)?;
    let surface = ground.relief_at(at).add(over);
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
pub fn column(ground: &Terrain, at: V3) -> Option<(Fx, Fx)> {
    let over = ground.water_depth_at(at)?;
    let surface = ground.relief_at(at).add(over);
    let float = V3::new(at.x, surface.sub(t::water_float()), at.z);
    Some((surface, ground.ground_under(float)))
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
/// on her way out, on to what she is hoisted onto: a state with a clock
/// (`state::Grip::Out`, 2026-12-24), where it was one frame from the water to
/// the top. Swimming or wading, in water over her knees, and only with her
/// hands free: a dodge or a blow that meets a bank ends in the water, and she
/// climbs after it. True if she has started.
pub fn climb_out(p: &mut Player, ground: &Terrain, pushing: V3, face: V3) -> bool {
    if !p.action.actionable() {
        return false;
    }
    let Some(w) = wet(ground, p.pos) else {
        return false;
    };
    let into = V3::new(face.x.neg(), Fx::ZERO, face.z.neg());
    let Some(on) =
        hoist(ground, p.pos, pushing, w.surface).or_else(|| hoist(ground, p.pos, into, w.surface))
    else {
        return false;
    };
    // Straight on to where she stands: the way out, for the facing and the
    // hands.
    let out = V3::new(p.pos.x.sub(on.x), Fx::ZERO, p.pos.z.sub(on.z));
    let normal = if out.flat_len().raw() > 0 {
        out.normalized()
    } else {
        face
    };
    p.ledge = Ledge {
        edge: Edge {
            at: on,
            normal,
            out: Fx::ZERO,
        },
        from: p.pos,
        grip: Grip::Out,
        clock: 0,
        since: 0,
        fresh: false,
    };
    p.vel = V3::ZERO;
    p.grounded = false;
    true
}

/// **Held at the surface**, after the step, for anybody in water over their
/// head: the feet come to `water_float` under the surface (never lower than
/// the ground under them) at no more than `water_buoy` a second, whatever the
/// body was doing -- walking, falling in, knocked down. Never footed, so
/// there is no landing to hurt, and the fall starts again from here. **True
/// for a body it holds**: the frame's one answer to "is she swimming", which
/// the camera's framing and the stroke's clock are given.
pub fn buoy(p: &mut Player, ground: &Terrain) -> bool {
    if !may_be_wet(p) {
        return false;
    }
    let Some(w) = wet(ground, p.pos) else {
        return false;
    };
    if w.depth.raw() < t::water_swim_from().raw() || p.pos.y.raw() > w.surface.raw() {
        return false;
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
    true
}

// ---------------------------------------------------------------------------
// A shot through water
// ---------------------------------------------------------------------------
//
// The owner: "water realism less important than fun water fights. A bit of
// slowness but don't make it painful" and "fire on water burns less, not 0".
//
// ```text
//   speed      a shot under water travels at `water_shot_pace` of its speed.
//   reach      a fighter's shot keeps `water_shot_reach` of what the slower
//              pace would take from it: all of it, so it is late and not
//              short. A creature's throw is out for its move's own frames, so
//              a slower one is a shorter one still.
//   damage     fades evenly from all of it at the surface to
//              `water_shot_least` after `water_shot_fade` metres of water
//              along its own path. No hard stop.
//   fire       over water deeper than the knee burns at `water_fire_share`.
// ```
//
// One question underneath all of it: **how much of a straight line is under
// water** ([`under`]). On dry ground, and in an arena fought on alone, it is
// nought and every answer here is the one there was before, to the bit.
// Nothing is kept: where a shot is and where it came from say it all.

/// **What water does to a thing that hurts**, one answer for everything in
/// the game that does: every move of every class ([`of_move`]), every effect
/// (`effects::Effect::water`), every creature's ranged move
/// ([`of_creature`]). `tests/water_shots.rs` walks all three.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Soak {
    /// A blow in hand, a place on the bed, what rises out of the ground:
    /// untouched.
    No,
    /// A shot: slower, shorter, fading along its own path.
    Shot,
    /// A strike from above: fading by the water standing over what it hits.
    Strike,
    /// Fire: less over water deeper than the knee.
    Fire,
}

/// What water does to a fighter's move, for the volume the move itself puts
/// out. What a move leaves in the world is the effect's to answer.
pub fn of_move(class: Class, kind: u8) -> Soak {
    use crate::moves::{champion, dual, elementalist};
    match (class, kind) {
        (Class::Champion, champion::METEOR)
        | (Class::DualMage, dual::JUDGEMENT | dual::SMITE | dual::STORM) => Soak::Strike,
        (Class::Elementalist, crate::state::SLOT_SPECIAL | elementalist::FIRE_FOUNTAIN) => {
            Soak::Fire
        }
        _ => match crate::moves::get(class, kind).aim() {
            crate::aim::Kind::Skillshot | crate::aim::Kind::Behind => Soak::Shot,
            _ => Soak::No,
        },
    }
}

/// What water does to a creature's move that leaves its body. Bites, swings,
/// pounces, charges and the reach of a tongue or a tail are the body and are
/// not listed; nor are sounds, winds and waves along the floor.
pub fn of_creature(species: SpeciesId, kind: u8) -> Soak {
    use crate::species::{broodmother, galewing, mireback, ridgeback, sandmaw, veilstalker};
    match (species, kind) {
        // The kin share the Ridgeback's spray.
        (SpeciesId::RIDGEBACK | SpeciesId::SENTINEL | SpeciesId::WARDEN, ridgeback::SPRAY)
        | (SpeciesId::SANDMAW, sandmaw::SPIT)
        | (SpeciesId::VEILSTALKER, veilstalker::QUILLS) => Soak::Shot,
        // Lobbed and rained: they come down on somebody.
        (SpeciesId::BROODMOTHER, broodmother::WEB_SHOT)
        | (SpeciesId::MIREBACK, mireback::SPEW)
        | (SpeciesId::GALEWING, galewing::VOLLEY) => Soak::Strike,
        _ => Soak::No,
    }
}

/// Where a creature's shot leaves it, for measuring its path: a fighter's
/// height over where it stands, whatever it is.
pub fn mouth_of(beast: &crate::monster::Monster) -> V3 {
    let up = t::body_height();
    V3::new(beast.pos.x, beast.pos.y.add(up), beast.pos.z)
}

/// How finely a line is asked for water: a resolution, not a feel number.
/// Within a stretch where the surface is crossed the share under is read off
/// the two ends, so a level surface is found exactly.
const MARCH: Fx = Fx::ONE;

/// The most stretches one line is cut into: the longest reach in the game
/// several times over.
const MARCHES: i32 = 128;

/// How far a point is under the water's surface: nought or less is above it,
/// `None` where the land holds no water.
fn below(ground: &Terrain, at: V3) -> Option<Fx> {
    ground.swim_surface_at(at).map(|surface| surface.sub(at.y))
}

/// The metres of one stretch, `len` long, that are under water, from how far
/// under each end is.
fn stretch_under(a: Option<Fx>, b: Option<Fx>, len: Fx) -> Fx {
    let wet = |d: Option<Fx>| d.is_some_and(|d| d.raw() > 0);
    match (wet(a), wet(b)) {
        (true, true) => len,
        (false, false) => Fx::ZERO,
        _ => {
            let (deep, dry) = if wet(a) { (a, b) } else { (b, a) };
            let deep = deep.unwrap_or(Fx::ZERO);
            // Over dry land the other end has no surface to measure from:
            // the edge is taken to be half way.
            let part = match dry {
                Some(out) => share(deep, deep.sub(out)),
                None => Fx::ratio(1, 2),
            };
            len.mul(part)
        }
    }
}

/// **What a march of a line finds**: how far it got, and how much of that was
/// under water.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    /// Metres along the line.
    pub dist: Fx,
    /// Metres of those that were under water.
    pub wet: Fx,
}

/// The time a metre of water costs a shot over a metre of air, as a share.
fn slower() -> Fx {
    Fx::ONE.div(t::water_shot_pace()).sub(Fx::ONE).max(Fx::ZERO)
}

/// The reach a metre of water costs over a metre of air: as much as the time
/// it costs, less what `water_shot_reach` gives back. **Two questions and not
/// one since 2026-12-23**: spending reach as time did put half a distant
/// caster's good throws short of the body, three metres in the middle case and
/// eight at the worst, with nothing to show why. Now a shot is late and softer
/// and gets there.
fn water_extra() -> Fx {
    slower().mul(Fx::ONE.sub(t::water_shot_reach()).max(Fx::ZERO))
}

/// March from `from` along the unit `dir` for at most `len`, stopping when
/// `budget` is spent: a metre of air costs one, a metre of water `extra` more.
fn march(ground: &Terrain, from: V3, dir: V3, len: Fx, budget: Fx, extra: Fx) -> Run {
    let mut run = Run {
        dist: Fx::ZERO,
        wet: Fx::ZERO,
    };
    if len.raw() <= 0 {
        return run;
    }
    let n = (len.div(MARCH).to_int() + 1).min(MARCHES);
    let step = len.div(Fx::from_int(n));
    let mut spent = Fx::ZERO;
    let mut was = below(ground, from);
    for i in 1..=n {
        let end = if i == n {
            len
        } else {
            step.mul(Fx::from_int(i))
        };
        let piece = end.sub(run.dist);
        let now = below(ground, from.add(dir.scale(end)));
        let wet = stretch_under(was, now, piece);
        let cost = piece.add(wet.mul(extra));
        let left = budget.sub(spent);
        if cost.raw() > left.raw() {
            let part = share(left.max(Fx::ZERO), cost);
            run.dist = run.dist.add(piece.mul(part));
            run.wet = run.wet.add(wet.mul(part));
            return run;
        }
        spent = spent.add(cost);
        run.dist = end;
        run.wet = run.wet.add(wet);
        was = now;
    }
    run
}

/// **How much of the straight line from `a` to `b` is under water**, metres.
/// The one question everything about a shot and water is worked out from.
pub fn under(ground: &Terrain, a: V3, b: V3) -> Fx {
    let span = b.sub(a);
    let len = span.len();
    if len.raw() <= 0 {
        return Fx::ZERO;
    }
    let dir = span.scale(Fx::ONE.div(len));
    march(ground, a, dir, len, Fx::from_raw(i32::MAX), Fx::ZERO).wet
}

/// **How far along the unit `dir` a shot gets on `budget` of reach** -- the
/// distance it would fly in air. On dry ground the answer is `budget`,
/// exactly. Read it for a whole line and it is a reach; read it backward from
/// where a shot is, with what it has spent, and it is where the shot came from.
/// How far it gets in a *time* is [`coast`].
pub fn run(ground: &Terrain, from: V3, dir: V3, budget: Fx) -> Run {
    marched(ground, from, dir, budget, water_extra())
}

/// **How far along the unit `dir` a shot gets in the time it would take to fly
/// `air` in air**: [`run`], for what is slow and not for what is short.
pub fn coast(ground: &Terrain, from: V3, dir: V3, air: Fx) -> Run {
    marched(ground, from, dir, air, slower())
}

fn marched(ground: &Terrain, from: V3, dir: V3, budget: Fx, extra: Fx) -> Run {
    let found = march(ground, from, dir, budget, budget, extra);
    if found.wet.raw() <= 0 {
        Run {
            dist: budget,
            wet: Fx::ZERO,
        }
    } else {
        found
    }
}

/// **Where a flying thing gets to in one frame** that would have carried it
/// by `step` in air. On dry ground `at + step`, to the bit.
pub fn leg(ground: &Terrain, at: V3, step: V3) -> V3 {
    let to = at.add(step);
    let len = step.len();
    if len.raw() <= 0 || under(ground, at, to).raw() <= 0 {
        return to;
    }
    let got = coast(ground, at, step.scale(Fx::ONE.div(len)), len).dist;
    at.add(step.scale(share(got, len)))
}

/// **The reach a flying thing spent on the leg from `at` to `to`**, one that
/// would have been `step` metres in air: `step`, exactly, on dry ground.
pub fn toll(ground: &Terrain, at: V3, to: V3, step: Fx) -> Fx {
    if under(ground, at, to).raw() <= 0 {
        return step;
    }
    spent(ground, at, to).min(step)
}

/// **The share of its air speed** a flying thing has over one frame's step:
/// all of it, exactly, on dry ground. For a thing with a fall of its own,
/// whose clock runs slow under water rather than its path bending.
pub fn pace_over(ground: &Terrain, at: V3, step: V3) -> Fx {
    let len = step.len();
    if len.raw() <= 0 || under(ground, at, at.add(step)).raw() <= 0 {
        return Fx::ONE;
    }
    share(
        coast(ground, at, step.scale(Fx::ONE.div(len)), len).dist,
        len,
    )
}

/// **The water a flying thing has crossed**, from where it is, the unit way it
/// flies and the reach it has spent: walked back along its own line. Nothing
/// is kept for it.
pub fn crossed(ground: &Terrain, at: V3, dir: V3, spent: Fx) -> Fx {
    run(ground, at, dir.scale(Fx::ONE.neg()), spent).wet
}

/// The reach the line from `a` to `b` costs: its length, and more for what of
/// it is under water.
pub fn spent(ground: &Terrain, a: V3, b: V3) -> Fx {
    b.sub(a).len().add(under(ground, a, b).mul(water_extra()))
}

/// The time a flying thing takes over the first `far` metres from `from` along
/// the unit `dir`, as the metres it would have flown in air meanwhile: `far`
/// itself, exactly, where there is no water on them.
pub fn time_along(ground: &Terrain, from: V3, dir: V3, far: Fx) -> Fx {
    far.add(under(ground, from, from.add(dir.scale(far))).mul(slower()))
}

/// [`time_along`] for the line from `a` to `b`.
pub fn time_between(ground: &Terrain, a: V3, b: V3) -> Fx {
    b.sub(a).len().add(under(ground, a, b).mul(slower()))
}

/// **What share of its damage a shot carries** after `wet` metres of water.
pub fn shot_share(wet: Fx) -> Fx {
    if wet.raw() <= 0 {
        return Fx::ONE;
    }
    crate::math::lerp(
        Fx::ONE,
        t::water_shot_least(),
        share(wet, t::water_shot_fade()),
    )
}

/// `damage` at a share of it: itself, exactly, when the share is all of it.
pub fn worth(damage: i32, share: Fx) -> i32 {
    if share.raw() >= Fx::ONE.raw() {
        damage
    } else {
        Fx::from_int(damage).mul(share).to_int()
    }
}

/// The share of a shot that flew from `from` to `at`.
pub fn shot_from(ground: &Terrain, from: V3, at: V3) -> Fx {
    shot_share(under(ground, from, at))
}

/// The share of a strike that came down on `at` from above: what of the water
/// stands over it.
pub fn from_above(ground: &Terrain, at: V3) -> Fx {
    shot_share(below(ground, at).unwrap_or(Fx::ZERO))
}

/// The share fire burns at, at `at`: less over water deeper than the knee.
pub fn fire_at(ground: &Terrain, at: V3) -> Fx {
    match ground.water_depth_at(at) {
        Some(deep) if deep.raw() > t::water_knee().raw() => t::water_fire_share(),
        _ => Fx::ONE,
    }
}

/// **How far a thing in flight along `dir` from `from` has got** when in air
/// it would have gone `air`, never past `reach`.
pub fn flown(ground: &Terrain, from: V3, dir: V3, air: Fx, reach: Fx) -> Fx {
    // Past a few reaches it has long since arrived however deep it is.
    let air = air.min(reach.add(reach).add(reach.mul(slower())));
    coast(ground, from, dir, air).dist.min(reach)
}

/// **Where the leg from `a` to `b` crosses the water's surface**, if it does,
/// either way: where a splash belongs. A query for the picture and the sound;
/// nothing in the simulation reads it. Asked along the whole leg, so a line
/// that dips and comes out again answers with the first crossing.
pub fn crossing(ground: &Terrain, a: V3, b: V3) -> Option<V3> {
    let span = b.sub(a);
    let len = span.len();
    if len.raw() <= 0 {
        return None;
    }
    let dir = span.scale(Fx::ONE.div(len));
    let n = (len.div(MARCH).to_int() + 1).min(MARCHES);
    let step = len.div(Fx::from_int(n));
    // Seen, not swum: a splash on a fall is a splash.
    let below = |p: V3| ground.water_surface_at(p).map(|surface| surface.sub(p.y));
    let mut was = below(a);
    let mut at = a;
    for i in 1..=n {
        let next = if i == n {
            b
        } else {
            a.add(dir.scale(step.mul(Fx::from_int(i))))
        };
        let now = below(next);
        if let (Some(p), Some(q)) = (was, now)
            && (p.raw() > 0) != (q.raw() > 0)
        {
            let part = share(p.abs(), p.abs().add(q.abs()));
            return Some(crate::math::lerp3(at, next, part));
        }
        was = now;
        at = next;
    }
    None
}
