//! Where an ability goes. **The only place in the game that decides.**
//!
//! # The rule
//!
//! The player's whole frame of reference is the crosshair. So:
//!
//! > **Every skillshot starts with one raycast, from the camera through the
//! > crosshair, ignoring anything behind the character model. Take the first
//! > thing it meets. That point is what the player is pointing at, and the
//! > ability goes there.**
//!
//! That ray meets **terrain and the ability's own max-range sphere** — one
//! list, a property of the world rather than of the ability doing the aiming.
//! Whatever it reaches first wins. **The Elementalist's structures are not on
//! it**, for any ability (2026-11-03): the ray goes through her stones to the
//! place behind, so nobody's stones move anybody's aim. What else stands in the
//! field -- a Bulwark's planted shield -- is, and to an *attack* its top is not
//! ground — see [`sight_for_attack`].
//!
//! **Bodies are not on that list.** Neither other fighters nor the creature.
//! The ray is answering *which place is the player pointing at*, and a body is
//! a thing standing in a place rather than a place of its own; what it is in
//! the way of is a separate question, asked of the path afterwards by
//! [`first_along`]. It reads as a fine distinction and is not: a creature up
//! close fills the screen, so the crosshair sits on its chest several metres
//! up, and an ability that went *there* sailed over it. See [`sight`].
//!
//! # The two kinds, and the two things that are not one
//!
//! ```text
//!   Grounded    the thing lands on the floor       structures, fire pillar
//!   Skillshot   the thing flies through the air    the Elementalist's auto,
//!                                                   the Blood mage's blade
//!   Swing       not aimed at all                   every melee attack
//!   Mechanic    wherever the mechanic is standing  the Reaver's blades
//! ```
//!
//! **Grounded** — [`grounded_path`]:
//!
//! - Hit the ground, and it is cast *exactly* there. Not a pixel different.
//! - Hit the max-range sphere, and it is cast at max range on the ground, in
//!   the direction the mouse is facing.
//! - Anything else — a body, a wall, a stone — drops to whatever is underneath
//!   it, because the thing being placed comes out of the floor.
//! - If it travels, it travels from the character to that point.
//!
//! **Skillshot** — [`skillshot_path`]:
//!
//! - Hit the ground, and the target is that spot raised straight up to the
//!   height the ability leaves the caster at. The shot flies level over the
//!   place the crosshair is on rather than diving into the dirt.
//! - Hit anything else — terrain that is not ground, a planted shield (its
//!   top included), or the max-range sphere — and the target is the point of
//!   intersection exactly. Her stones are not on the ray to hit.
//! - Either way the ability travels in a straight line from the caster to that
//!   point, and that line is its whole reach.
//!
//! **Swing** is not aimed. A sword is a body moving, and pointing the camera at
//! the floor must not put the blade there; a swing comes out along `facing`, at
//! the move's own reach — from one shoulder rather than from the chest if the
//! move is thrown with one arm, which is [`Hand`]. It is in this list so that
//! "which of the four is this move" is a question with an answer for every move
//! rather than a thing each caller decides for itself — see
//! [`crate::moves::Move::aim`].
//!
//! # Why this file exists, and why nothing else may do this
//!
//! Because the two rays are not the same ray. The camera sits behind and above
//! the shoulder, so a ray from the *chest* along the *look direction* is
//! parallel to the crosshair's and never converges with it: the reticle sits on
//! one spot and the ability goes to another, by metres, and the error grows
//! with distance. Every version of this bug has been someone writing their own
//! intersection logic next to the ability that needed it.
//!
//! So: **all ray-against-shape arithmetic lives in [`crate::math`], and all
//! decisions about where an ability goes live here.** `crates/sim/tests/one_aim.rs`
//! fails the build if another module reaches for the primitives directly.
//! Adding an ability means calling [`grounded_path`] or [`skillshot_path`]; if
//! neither fits, change them, and the change is then true of every ability at
//! once.
//!
//! The cost is that this has to know where the eye is, so the camera's geometry
//! is simulation state and its numbers are in the desync checksum. See
//! `crate::camera`, which says what that bought and what it cost.

use crate::arena::{self, Terrain};
use crate::class::{Mechanic, Structure};
use crate::critter::Critters;
use crate::effects::{EffectKind, Effects};
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::input::Input;
use crate::math::V3;
use crate::monster::Herd;
use crate::state::{MAX_PLAYERS, Player};
use crate::stones::Field;
use crate::tuning as t;

/// A straight line something follows, from where it leaves to where it ends.
///
/// Both kinds of skillshot produce one, so the thing that travels and the thing
/// the overlay draws are the same object and cannot disagree about direction.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Path {
    pub from: V3,
    pub to: V3,
}

impl Path {
    /// Unit vector along the path. Zero for a path of no length.
    pub fn dir(self) -> V3 {
        self.to.sub(self.from).normalized()
    }

    pub fn length(self) -> Fx {
        self.to.sub(self.from).len()
    }

    /// A point some distance along it.
    pub fn at(self, dist: Fx) -> V3 {
        self.from.add(self.dir().scale(dist))
    }
}

/// Which of the four ways a move is pointed.
///
/// Every move answers this, and [`crate::moves::Move::aim`] is where it is
/// answered. Two of the four are skillshots and go through the raycast above;
/// the others are pointed by something the player decided earlier -- which way
/// their body is facing, or where they put the mechanic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Lands on the floor. [`grounded_path`].
    Grounded,
    /// Flies to the point the crosshair is on. [`skillshot_path`].
    Skillshot,
    /// A body moving: out along `facing`, at the move's own reach, tilted by
    /// the camera's pitch outside a dead zone. [`swing_path`].
    Swing,
    /// Wherever the class mechanic is standing. The player aimed when they put
    /// it there. [`mechanic_path`].
    AtTheMechanic,
    /// From the stone the Elementalist is holding churning, **flat toward the
    /// crosshair's spot on the ground**, as far as the hold bought. Fissure --
    /// a crack that races through the ground from a place she already chose,
    /// in a direction she is choosing now -- and, since 2026-10-09, the Air
    /// ball, which rolls the same way from where she raised it, its hold buying
    /// size rather than distance. [`racing_path`].
    Racing,
    /// **From behind the caster, through where she stands**, to the point the
    /// crosshair is on (2026-11-04; it left from over her head from 2026-10-12):
    /// the Dual mage's magic is aimed at her, and she dodges it so it lands on
    /// what she was looking at -- the lance and the chain. The target is the
    /// skillshot's; only the end it leaves from is not her hand. [`behind_path`].
    Behind,
}

impl Kind {
    /// Does the crosshair's raycast decide where this goes?
    ///
    /// Two of the four. The other two are pointed by something the player
    /// already decided -- which way their body is facing, or where they put the
    /// mechanic -- and consult nothing.
    pub const fn is_a_skillshot(self) -> bool {
        matches!(self, Kind::Grounded | Kind::Skillshot | Kind::Behind)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Kind::Grounded => "grounded",
            Kind::Skillshot => "skillshot",
            Kind::Swing => "swing",
            Kind::AtTheMechanic => "mechanic",
            Kind::Racing => "racing",
            Kind::Behind => "behind",
        }
    }

    /// How the move table stores it. Unknown codes read as a swing, which is
    /// the one that asks nothing of the world and so cannot be wrong by
    /// accident.
    pub const fn from_code(code: u8) -> Kind {
        match code {
            1 => Kind::Grounded,
            2 => Kind::Skillshot,
            3 => Kind::AtTheMechanic,
            4 => Kind::Racing,
            5 => Kind::Behind,
            _ => Kind::Swing,
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Kind::Swing => 0,
            Kind::Grounded => 1,
            Kind::Skillshot => 2,
            Kind::AtTheMechanic => 3,
            Kind::Racing => 4,
            Kind::Behind => 5,
        }
    }
}

/// **The live bred creatures, as a path meets them**: the pool and what a
/// body needs to be posed from it -- the frame and the map's origin. Cheap to
/// carry (a reference and four words); a body is posed only for a path that
/// comes within its coarse bound.
#[derive(Clone, Copy)]
pub struct BredView<'a> {
    pub pool: Option<&'a crate::breed::world::Pool>,
    pub now: i32,
    pub origin: V3,
}

impl<'a> BredView<'a> {
    /// A view of `pool` at frame `now`; empty when nothing of it stirs.
    pub fn of(pool: &'a crate::breed::world::Pool, now: i32, origin: V3) -> BredView<'a> {
        if !pool.on || !pool.stirring() {
            return BredView::NONE;
        }
        BredView {
            pool: Some(pool),
            now,
            origin,
        }
    }

    pub const NONE: BredView<'static> = BredView {
        pool: None,
        now: 0,
        origin: V3::ZERO,
    };
}

impl Default for BredView<'_> {
    fn default() -> Self {
        BredView::NONE
    }
}

/// Everything a ray can meet.
///
/// One bundle rather than an argument each, because "what can be aimed at" is a
/// property of the world: an ability that quietly left bodies out of its own
/// trace would aim through people.
pub struct Scene<'a> {
    pub stones: &'a Field,
    pub players: &'a [Player; MAX_PLAYERS],
    pub effects: &'a Effects,
    /// Every creature slot. A versus match is all of them empty.
    pub quarry: &'a Herd,
    /// Every small body (`crate::critter`). All empty outside a pack fight.
    pub critters: &'a Critters,
    /// The Underfall's bred creatures, live (`crate::breed::world`): a body
    /// a path runs into as it runs into a creature's part. Empty anywhere
    /// else, and `Default` is that.
    pub bred: BredView<'a>,
    /// Where the fight is, as it stands this frame: the arena's solids and
    /// the ones the fight has raised are terrain to every ray here, and the
    /// floor hazards are what [`sight_clear`] sees through or not.
    pub arena: &'a Terrain,
}

impl Scene<'_> {
    /// Is there anything in this fight that may be shorter than a fighter: a
    /// pack's small body, or one of the Underfall's? What a standing swing
    /// asks before it looks for one to stoop to ([`swing_stands`]).
    pub fn has_small_bodies(&self) -> bool {
        self.critters.any()
            || self
                .bred
                .pool
                .is_some_and(|p| p.live.iter().any(|l| l.alive()))
    }
}

/// Where a fighter standing at `pos` casts from: the height abilities leave at.
pub fn origin(pos: V3) -> V3 {
    V3::new(pos.x, pos.y.add(t::cast_height()), pos.z)
}

/// The point a shot aimed at a patch of *floor* should actually go to: the
/// middle of a fighter standing on it.
///
/// The floor is never the target. Aiming at somebody puts the crosshair through
/// them and onto the ground behind -- bodies are not on the ray -- so a ground
/// hit means "there", and a shot sent to the dirt at `there` passes under
/// whoever is standing on it.
///
/// **Half a body up from the ground it hit**, not up to the caster's own cast
/// height, which is what this used to be. The two are the same number on flat
/// ground and nothing like it off it: from the top of a dais the caster's cast
/// height is three metres above the arena floor, so every skillshot aimed at
/// somebody below flew level out of the platform and over their head, and the
/// only way to land one was to aim at a patch of floor well in front of them.
/// Measuring from the ground the ray met makes the rule true from any height.
pub fn standing_middle(ground: V3, height: Fx) -> V3 {
    V3::new(
        ground.x,
        ground.y.add(height.div(Fx::from_int(2))),
        ground.z,
    )
}

/// **How tall "there" is**: the height of the last body the crosshair's ray
/// passed through on its way to the place it met -- a fighter's standing
/// height when it passed through none, or only fighters.
///
/// Bodies are still not on the ray. Nothing here stops it short, and the place
/// the player is pointing at is still the floor behind whoever stands on it;
/// the only thing a body now contributes is *how tall the thing standing there
/// is*. It was a constant, the middle of a fighter, because the only things
/// that stood were fighters -- and a knee-high gnawer then had every skillshot
/// aimed through it raised to a fighter's middle and sent over its back, and
/// every standing swing pointed at it held level over its head. See
/// `docs/design/creatures/gnawers.md` §1a and `docs/design/aiming.md`.
///
/// **Where only fighters stand, every answer is what it was**: they report
/// `body_height`, standing rather than crouched -- crouch is the move table's
/// `hits_crouching`, decided by property, not by this. A creature's skeleton
/// is not a body here either: a Ridgeback is a place you aim *at*, and what a
/// shot meets on it is [`first_along`]'s question.
///
/// The ray runs to the terrain it meets, with no reach sphere: what is under
/// the crosshair is a question about the world, not about the move asking.
pub fn stands_at(who: usize, look: Input, scene: &Scene) -> Stand {
    let caster = &scene.players[who];
    let eye = crate::camera::eye_under(
        caster.pos,
        look,
        caster.aloft,
        caster.clear,
        caster.over,
        scene.arena,
    );
    let dir = look.look_dir();
    let near = near_clip(eye, dir, origin(caster.pos));
    // Terrain only ever takes bodies off the ray, so it is asked no further
    // than the farthest one: with none on it, not at all. A line of no end is
    // a query of every box on the map.
    let Some(past) = farthest_body(who, eye, dir, near, scene) else {
        return Stand::fighter();
    };
    let limit = nearest_within(eye, dir, near, past, scene);
    stands_along(who, eye, dir, near, limit, scene)
}

/// How far along the ray the farthest thing [`stands_along`] could count may
/// be, whatever stands in the way. `None` if the ray meets none.
fn farthest_body(who: usize, eye: V3, dir: V3, near: Fx, scene: &Scene) -> Option<Fx> {
    let mut far: Option<Fx> = None;
    let mut keep = |hit: Option<Fx>| {
        if let Some(d) = hit
            && d.raw() >= near.raw()
            && far.is_none_or(|b| d.raw() > b.raw())
        {
            far = Some(d);
        }
    };
    for (i, p) in scene.players.iter().enumerate() {
        if i != who && p.health > 0 {
            keep(crate::math::ray_hits_cylinder(
                eye,
                dir,
                p.pos,
                t::body_radius(),
                t::body_height(),
            ));
        }
    }
    if scene.critters.any() {
        let sp = scene.critters.sp();
        for c in scene.critters.iter().filter(|c| c.alive()) {
            let body = c.body(sp);
            keep(crate::math::ray_hits_box(
                body.to_local(eye),
                body.dir_to_local(dir),
                body.min(),
                body.max(),
            ));
        }
    }
    // A bred body is met within a distance that depends a hair on how long
    // the line is, so it is asked for with a metre to spare and, if the ray
    // passes that close, counted as anywhere in its range.
    let reach = t::bred_far();
    for slot in 0..crate::breed::world::LIVE {
        if bred_along(scene, slot, eye, dir, reach, Fx::ONE).is_some() {
            keep(Some(reach.max(near)));
        }
    }
    far
}

/// The limit [`stands_along`] is given: how far to the first terrain, if that
/// is within `past`, and no limit if it is not. Only the distance of
/// [`nearest_terrain`], asked a stretch of the line at a time: one query of a
/// long slanting line covers so many tiles that it walks every box on the
/// map. Everything is still measured from the eye, the floor's walk is cut at
/// a whole metre so it takes the same steps as a longer one, and a box met
/// within a stretch is found by that stretch's query.
fn nearest_within(eye: V3, dir: V3, near: Fx, past: Fx, scene: &Scene) -> Fx {
    let past = Fx::from_int(past.raw().saturating_add(Fx::ONE.raw() - 1) >> 16);
    let mut best = Fx::MAX;
    let mut keep = |hit: Option<Fx>| {
        if let Some(d) = hit
            && d.raw() >= near.raw()
            && d.raw() <= past.raw()
        {
            best = best.min(d);
        }
        best
    };
    keep(floor_hit(eye, dir, scene.arena, past));
    for (index, slot) in scene.stones.iter().enumerate() {
        if let Some(stone) = slot
            && !is_structure(scene, index)
        {
            keep(stone_hit(eye, dir, stone));
        }
    }
    let mut from = Fx::ZERO;
    loop {
        let to = from.add(Fx::from_int(STRETCH)).min(past);
        let start = eye.add(dir.scale(from));
        for solid in scene.arena.along(start, dir, to.sub(from), Fx::ONE) {
            keep(crate::math::ray_hits_solid(eye, dir, &solid, Fx::ZERO));
        }
        let found = keep(None);
        if found.raw() <= to.raw() || to.raw() >= past.raw() {
            return found;
        }
        from = to;
    }
}

/// How many metres of a line [`nearest_within`] asks for at once: a couple of
/// the map's tiles.
const STRETCH: i32 = 32;

/// **What a standing swing is swung at**, for [`stoop`]: [`stands_at`], unless
/// the crosshair's ray went over everything the swing can reach.
///
/// The camera is a boom over the shoulder, so at one or two metres its ray
/// passes *through* a knee-high body only at a steep look (about -57 to -75
/// degrees); from level to the dead zone's edge it goes over the creature's
/// back and lands on the floor behind, `stands_at` finds a fighter's height,
/// and the swing flies over the gnawer. A player looking level at a small
/// thing in front of them must hit it, so:
///
/// - if the ray passed through a body **inside the swing's reach**, that body
///   is what is pointed at, as before (a look over a gnawer at a Big One's
///   head stays level);
/// - otherwise the body the swing would meet is the **nearest body in reach
///   along the facing**, within `tuning::swing_band` of its line (fighters
///   count, so a fighter nearer than a gnawer means no stoop; a short body
///   behind a taller nearer one is not the one met);
/// - a ray that found a body *beyond* reach is not pointing at anything in
///   reach, so the nearest one in reach wins over it; with none in reach the
///   answer is `stands_at`'s, unchanged.
///
/// Where only fighters stand every candidate is a fighter and the answer is a
/// fighter's height, so a fight between fighters is what it was. Creature
/// parts are not bodies here, as in `stands_at`. Flat distances only: no ray.
pub fn swing_stands(
    who: usize,
    look: Input,
    pos: V3,
    facing: V3,
    reach: Fx,
    scene: &Scene,
) -> Stand {
    let seen = stands_at(who, look, scene);
    let flat = facing.flat_len();
    if look.pitch_turns().raw() > 0 || flat.raw() <= 0 || reach.raw() <= 0 {
        return seen;
    }
    let (fx, fz) = (facing.x.div(flat), facing.z.div(flat));
    let band = t::swing_band();
    // Forward distance to a body at `at` of half-size `r`, if the swing's
    // line (reach long, `band` to each side) takes it.
    let ahead = |at: V3, r: Fx, wide: bool| -> Option<Fx> {
        let d = at.sub(pos);
        let along = d.x.mul(fx).add(d.z.mul(fz));
        let across = d.x.mul(fz).sub(d.z.mul(fx)).abs();
        let ok = along.add(r).raw() > 0
            && along.sub(r).raw() <= reach.raw()
            && (!wide || across.raw() <= band.add(r).raw());
        ok.then_some(along)
    };
    if let Some(at) = seen.at {
        if ahead(at, t::body_radius(), false).is_some() {
            return seen;
        }
    }
    let mut best: Option<(Fx, Stand)> = None;
    let mut keep = |along: Option<Fx>, stand: Stand| {
        if let Some(a) = along {
            if best.is_none_or(|(b, _)| a.raw() < b.raw()) {
                best = Some((a, stand));
            }
        }
    };
    for (i, p) in scene.players.iter().enumerate() {
        if i != who && p.health > 0 {
            keep(
                ahead(p.pos, t::body_radius(), true),
                Stand {
                    height: t::body_height(),
                    at: Some(p.pos),
                },
            );
        }
    }
    if scene.critters.any() {
        let sp = scene.critters.sp();
        for c in scene.critters.iter().filter(|c| c.alive()) {
            let body = c.body(sp);
            keep(
                ahead(body.foot, body.half_len.max(body.half_wid), true),
                Stand {
                    height: body.height,
                    at: Some(body.foot),
                },
            );
        }
    }
    for slot in 0..crate::breed::world::LIVE {
        let Some(pool) = scene.bred.pool else { break };
        let l = &pool.live[slot];
        if !l.alive() {
            continue;
        }
        let (_, h) = crate::breed::world::size_of(l.kind as usize);
        let at = crate::breed::world::stands(l);
        keep(
            ahead(at, crate::breed::world::bound_at(l), true),
            Stand {
                height: h,
                at: Some(at),
            },
        );
    }
    best.map_or(seen, |(_, s)| s)
}

/// What [`stands_at`] found: how tall the thing standing there is, and where
/// its feet are -- `None` when the ray passed through nobody, and "there" is a
/// fighter's height by definition.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stand {
    pub height: Fx,
    pub at: Option<V3>,
}

impl Stand {
    /// Nobody in particular: a fighter's standing height, which is what
    /// "there" was before anything shorter could stand in it.
    pub fn fighter() -> Stand {
        Stand {
            height: t::body_height(),
            at: None,
        }
    }
}

/// [`stands_at`] along a ray already cast: the last body between `near` and
/// `limit`.
fn stands_along(who: usize, eye: V3, dir: V3, near: Fx, limit: Fx, scene: &Scene) -> Stand {
    let mut last: Option<(Fx, Stand)> = None;
    let mut keep = |hit: Option<Fx>, stand: Stand| {
        if let Some(d) = hit {
            if d.raw() >= near.raw()
                && d.raw() <= limit.raw()
                && last.is_none_or(|(b, _)| d.raw() > b.raw())
            {
                last = Some((d, stand));
            }
        }
    };
    for (i, p) in scene.players.iter().enumerate() {
        if i == who || p.health <= 0 {
            continue;
        }
        keep(
            crate::math::ray_hits_cylinder(eye, dir, p.pos, t::body_radius(), t::body_height()),
            Stand {
                height: t::body_height(),
                at: Some(p.pos),
            },
        );
    }
    if scene.critters.any() {
        let sp = scene.critters.sp();
        for c in scene.critters.iter().filter(|c| c.alive()) {
            let body = c.body(sp);
            let hit = crate::math::ray_hits_box(
                body.to_local(eye),
                body.dir_to_local(dir),
                body.min(),
                body.max(),
            );
            keep(
                hit,
                Stand {
                    height: body.height,
                    at: Some(body.foot),
                },
            );
        }
    }
    // **The dozen**: a body of its own height, standing where it is.
    let far = limit.min(t::bred_far());
    for slot in 0..crate::breed::world::LIVE {
        let Some(hit) = bred_along(scene, slot, eye, dir, far, Fx::ZERO) else {
            continue;
        };
        let l = &scene
            .bred
            .pool
            .map_or(&crate::breed::world::Live::EMPTY, |p| &p.live[slot]);
        keep(
            Some(hit),
            Stand {
                height: crate::breed::world::size_of(l.kind as usize).1,
                at: Some(l.pos()),
            },
        );
    }
    last.map_or(Stand::fighter(), |(_, s)| s)
}
/// Which arm a move comes out of.
///
/// Most moves have no answer worth giving -- a two-handed overhead, a gesture
/// that plants something -- and those are [`Hand::Centre`], on the body's own
/// line, which is where every volume in the game sat before this existed. It is
/// here because one class is *built* on the distinction: the Dual mage holds two
/// forces apart, one in each arm, and "left is dark, right is light" is the
/// whole of how the meter is steered. A hitbox on the centre line cannot say
/// which of the two just landed.
///
/// Declared per move in [`crate::moves::hand`], next to the shape, for the same
/// reason the shape is: which arm throws a punch is what the move **is**, not a
/// number to drag.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hand {
    Left,
    Right,
    /// Both, or neither. The body's centre line.
    Centre,
}

impl Hand {
    pub const fn name(self) -> &'static str {
        match self {
            Hand::Left => "left",
            Hand::Right => "right",
            Hand::Centre => "centre",
        }
    }

    /// Which way is *away from the body* for this hand, as a sign against the
    /// strafe-right axis.
    ///
    /// One number, in one place, because everything sided reads it: where the
    /// hand is, and which way a volume thrown from it opens. Two mirrored moves
    /// then share one set of tuned numbers -- the arc of a wing is a magnitude
    /// and this is its direction -- rather than being a sign apart in the Oven,
    /// where a tuner can flip one of them and not the other.
    ///
    /// **Left is negative**, because away-from-the-body on the left hand is the
    /// way opposite to strafing right. The signs were the other way round until
    /// 2026-09-16, to follow a skeleton that was itself mirrored; both are
    /// fixed and `view/src/skeleton.rs` carries the account of how the two
    /// managed to agree with each other while disagreeing with the body.
    pub const fn outward(self) -> i32 {
        match self {
            Hand::Left => -1,
            Hand::Right => 1,
            Hand::Centre => 0,
        }
    }
}

/// A quarter turn. An angle unit, not a quantity.
const QUARTER_TURN: Fx = Fx::from_raw(1 << 14);

/// The unit vector from the body's centre line out to one hand, level.
///
/// Zero for [`Hand::Centre`], which is what makes an unsided move come out of
/// the middle of the chest exactly as it always has.
///
/// **The left hand is where a body's left hand is**: `up` crossed with the
/// facing, which for a fighter looking down `+X` is `-Z`. The renderer's
/// `Joint::ArmL` is drawn there too, and `view/tests/kinematics.rs` fails if the
/// two ever part company.
///
/// That sentence used to read the other way round and be defended at length.
/// The body was authored mirrored -- `Joint::ArmL` at `-X` in a frame where the
/// left arm is at `+X` -- and this function was written to follow it, on the
/// reasoning that what a hitbox and an animation have to agree about is which
/// arm the player can see. The reasoning is right and it was being used to hold
/// two wrongs in place: both frames agreed with each other and both were the
/// mirror of the body, so left click came out of the right hand. Fixed on
/// 2026-09-16 in both places at once; see `view/src/skeleton.rs`.
pub fn across(facing: V3, hand: Hand) -> V3 {
    match hand.outward() {
        0 => V3::ZERO,
        sign => {
            let turn = QUARTER_TURN.mul(Fx::from_int(sign));
            let (c, s) = (cos_turns(turn), sin_turns(turn));
            V3::new(
                facing.x.mul(c).sub(facing.z.mul(s)),
                Fx::ZERO,
                facing.x.mul(s).add(facing.z.mul(c)),
            )
        }
    }
}

/// Where a fighter's hand is: the cast origin, stepped out to that shoulder.
///
/// The height is [`origin`]'s, so a one-armed move leaves from the same level a
/// two-armed one does and only the side changes.
pub fn hand_origin(pos: V3, facing: V3, hand: Hand) -> V3 {
    origin(pos).add(across(facing, hand).scale(t::hand_offset()))
}

// ---------------------------------------------------------------------------
// The one raycast
// ---------------------------------------------------------------------------

/// What the crosshair's ray met.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Met {
    /// A surface you could stand on: the floor, the top of a platform, the top
    /// of a stone. The one case the two kinds of ability treat differently.
    Ground,
    /// Anything else solid — a wall, the side of a platform, the side of a
    /// stone. Not a body: bodies are not on the ray at all.
    Solid,
    /// Nothing at all within the ability's reach, so the max-range sphere.
    Reach,
}

/// Where the crosshair is pointing, and what is there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sighted {
    pub at: V3,
    /// Distance along the camera's ray, for comparing two candidates.
    pub dist: Fx,
    pub met: Met,
    /// The ground met is the top of a creature's part (A3): a place, but
    /// not one the floor knows about, so nothing settles it.
    pub aboard: bool,
}

/// **The** raycast: from the camera, through the crosshair, out to the edge of
/// what this ability can reach.
///
/// `who` is the caster's index. Nothing between the camera and the character is
/// a candidate — the eye sits behind the shoulder, and a wall the camera
/// happens to be looking through is not a thing the player is aiming at.
///
/// # What it meets, and what it passes through
///
/// Terrain, structures, and the reach sphere. **Not bodies** — not other
/// fighters and not the creature.
///
/// This is the one place the model says something the player would not guess,
/// so it is worth being exact about what the ray is *for*. It answers **which
/// place in the world is under the crosshair**, and then the ability goes to
/// that place and hits whatever is standing there on the way. A body is not a
/// place; it is a thing occupying one. So the ray goes through it and stops on
/// the geometry behind it, and the ability crosses the ground the body is
/// standing on -- which is the same thing, only pointed at properly.
///
/// Bodies *were* on the list, and the creature is what proved they should not
/// be. It is large. Up close it fills the screen, so the crosshair lands on its
/// chest or its head, several metres up and only a metre or two away. The ray
/// stopped there, the ability was aimed at that point, and every shot went over
/// the animal at exactly the range where you cannot miss. Fighters have the
/// same shape of problem in miniature -- stand nose to nose and the camera,
/// which sits above the shoulder, puts the reticle on the top of their head.
///
/// Nothing is lost by it. What a shot runs into is [`first_along`]'s question,
/// asked along the path rather than along the camera's ray, and it has always
/// been the separate question: the camera is behind and above, so the two lines
/// were never the same line and a body the camera could not see was always
/// still a body the shot went through.
pub fn sight(who: usize, look: Input, reach: Fx, scene: &Scene) -> Sighted {
    sight_over(who, look, reach, scene, true)
}

/// [`sight`] for an **attack**: the same ray, on which what stands in the
/// field is never ground -- its lid is as solid as its side.
///
/// **The Elementalist's stones are not on either ray**, since 2026-11-03 for
/// attacks and 2026-10-02 for placing (see [`nearest_terrain`]); what this
/// still decides is a Bulwark's planted shield. Its history, for stones: they
/// stayed on an attack's ray as a wall rather than a floor. A skillshot
/// that meets ground is raised to the middle of a fighter standing there, and
/// somebody standing just in front of a stone puts the crosshair through them
/// and onto its lid, a body's height up: raised another half a body from there,
/// the shot went clean over their head. Cataclysm whiffed that way at point
/// blank. So a stone is met exactly where the crosshair touches it, like a wall.
///
/// Then, from play on 2026-11-03, it came off the ray altogether: high on a
/// ledge, a crosshair through a stone at the floor below aimed at the stone, a
/// dead zone nobody meant. The Bolt still kicks a stone it passes through along
/// the line it was shot along ([`first_along`] finds it on the path).
pub fn sight_for_attack(who: usize, look: Input, reach: Fx, scene: &Scene) -> Sighted {
    sight_over(who, look, reach, scene, false)
}

/// The raycast itself; `lids` is whether the top of a stone counts as ground.
fn sight_over(who: usize, look: Input, reach: Fx, scene: &Scene, lids: bool) -> Sighted {
    let caster = &scene.players[who];
    let eye = crate::camera::eye_under(
        caster.pos,
        look,
        caster.aloft,
        caster.clear,
        caster.over,
        scene.arena,
    );
    let dir = look.look_dir();
    let cast = origin(caster.pos);

    let near = near_clip(eye, dir, cast);
    // The far clip: the ability's own range, as a sphere about the caster
    // rather than a length along the ray, because the range belongs to the
    // ability and the ability starts at the fighter. Met from within or
    // without, and it is the *far* crossing that counts -- the near one is the
    // ray on its way past the caster.
    let sphere = reach_hit(eye, dir, cast, reach);
    let limit = sphere.unwrap_or(Fx::MAX);

    let best = nearest_terrain(eye, dir, near, limit, scene, lids);
    // **Seen from above, the top of a part you could stand on is a place**
    // (A3, `creatures/siegeshell.md` §6): aboard a shell, the floor is the
    // shell, and a crosshair on your own feet means there rather than the
    // valley floor under it. Met from below or on a side the creature is
    // still a body, and the ray still goes through it.
    let mut aboard = false;
    let mut best = best;
    for beast in scene.quarry.iter().flatten() {
        let Some(d) = beast.rig().top_along(eye, dir) else {
            continue;
        };
        if d.raw() >= near.raw()
            && d.raw() <= limit.raw()
            && best.is_none_or(|(b, _)| d.raw() < b.raw())
        {
            best = Some((d, Met::Ground));
            aboard = true;
        }
    }
    // **Bodies are not on this list, and that is deliberate.** See the note on
    // this function: the ray is asking which *place* the player is pointing at,
    // and a creature is a thing standing in a place rather than the place
    // itself. Putting it on the ray made close-quarters aim at the creature
    // unusable, because up close it fills the screen and the crosshair sits on
    // its chest three metres up.

    match (best, sphere) {
        (Some((dist, met)), _) => Sighted {
            at: eye.add(dir.scale(dist)),
            dist,
            met,
            aboard,
        },
        (None, Some(edge)) => Sighted {
            at: eye.add(dir.scale(edge)),
            dist: edge,
            met: Met::Reach,
            aboard: false,
        },
        // The ray leaves the world without meeting anything, and without even
        // crossing the reach sphere -- which needs the eye to be outside it and
        // pointing away. Nothing to aim at, so the ability goes as far as it can
        // along the line anyway.
        (None, None) => Sighted {
            at: cast.add(dir.scale(reach)),
            dist: reach,
            met: Met::Reach,
            aboard: false,
        },
    }
}

/// The near clip: the front of the character model, along the ray.
fn near_clip(eye: V3, dir: V3, cast: V3) -> Fx {
    cast.sub(eye).dot(dir).sub(t::body_radius()).max(Fx::ZERO)
}

/// The first piece of terrain -- the floor, the arena's solids, a planted shield,
/// never one of the Elementalist's structures --
/// between `near` and `limit` along the ray, and whether it faces up.
fn nearest_terrain(
    eye: V3,
    dir: V3,
    near: Fx,
    limit: Fx,
    scene: &Scene,
    lids: bool,
) -> Option<(Fx, Met)> {
    let mut best: Option<(Fx, Met)> = None;
    let mut keep = |hit: Option<Fx>, met: Met| {
        if let Some(d) = hit {
            if d.raw() >= near.raw()
                && d.raw() <= limit.raw()
                && best.is_none_or(|(b, _)| d.raw() < b.raw())
            {
                best = Some((d, met));
            }
        }
    };

    // Terrain. Ground is whatever faces upward, which is what decides whether
    // a skillshot flies level over the spot or straight at it.
    keep(floor_hit(eye, dir, scene.arena, limit), Met::Ground);
    for solid in scene.arena.along(eye, dir, limit, Fx::ONE) {
        let hit = crate::math::ray_hits_solid(eye, dir, &solid, Fx::ZERO);
        keep(hit, facing(hit, eye, dir, solid.max.y));
    }
    // **The Elementalist's structures are not on the ray at all**, for any
    // ability (the owner, 2026-11-03, from play: standing high on a ledge and
    // raining shots down, a crosshair through a stone at the floor below aimed
    // at the stone's top instead -- a dead zone nobody meant, and one that
    // anybody's stones could put in anybody's aim). The ray goes through them
    // to the place behind. What a shot runs into on its way is still
    // [`first_along`]'s question. A Bulwark's planted shield stays: it is not
    // one of her structures.
    for (index, slot) in scene.stones.iter().enumerate() {
        let Some(stone) = slot else { continue };
        if is_structure(scene, index) {
            continue;
        }
        let hit = stone_hit(eye, dir, stone);
        let met = match lids {
            true => facing(hit, eye, dir, stone.top()),
            false => Met::Solid,
        };
        keep(hit, met);
    }
    best
}

/// Does a hit land on the upward face of a shape whose top is at `top`?
fn facing(hit: Option<Fx>, from: V3, dir: V3, top: Fx) -> Met {
    match hit {
        Some(d) if from.y.add(dir.y.mul(d)).sub(top).abs().raw() <= arena::SKIN.raw() => {
            Met::Ground
        }
        _ => Met::Solid,
    }
}

// ---------------------------------------------------------------------------
// The two kinds of skillshot
// ---------------------------------------------------------------------------

/// Where a **grounded** ability lands, and the line it takes to get there.
///
/// A structure, a fire pillar: things that come out of the floor, whatever the
/// caster was doing when they cast them. `from` is the character, so an ability
/// that races along the ground has its path already.
pub fn grounded_path(who: usize, look: Input, reach: Fx, scene: &Scene) -> Path {
    grounded(who, look, reach, scene, false)
}

/// [`grounded_path`] for the Elementalist's placements -- Raise, Quake, the
/// Air ball's spot: **a point she did not point down at
/// stays at her own level** ([`kept_up`]). The edge of the range past a
/// ledge, or the side of an island across a pit, comes back toward her to
/// the last footing within `tuning::placement_drop` of hers rather than
/// putting the stone on the floor below. A crosshair *on* that floor still
/// goes there. From play, 2026-10-09: her stones kept appearing far below
/// her, often in a course's void, where she had not tried to put them.
///
/// Hers only, for now: the Reaver's send has its own answer to the same
/// edge -- a short forgiveness and then a refusal (`footing_toward`) --
/// decided from play on 2026-10-04, and the other grounded casts were not
/// part of the report. Her Fire pillar left this rule on 2026-10-21, from
/// play: aimed down off a ledge it kept coming back up to her feet, and a
/// pillar is not footing, so it takes the plain [`grounded_path`].
pub fn grounded_kept(who: usize, look: Input, reach: Fx, scene: &Scene) -> Path {
    grounded(who, look, reach, scene, true)
}

fn grounded(who: usize, look: Input, reach: Fx, scene: &Scene, keep: bool) -> Path {
    // **The Elementalist's stones are not ground here** -- not their tops and
    // not their sides, for anything placed, Raise included. The ray goes
    // through them to the floor behind, and a point under one settles on the
    // floor rather than on its lid. Decided 2026-10-02, from play: a stone
    // under the crosshair moved the placement somewhere the player had not
    // meant and the opponent could not predict, faster than either could
    // notice it was there -- which made raising stones to spoil aim a
    // strategy. Where a placement lands depends on the floor and the arena,
    // never on what has been built on it. A Bulwark's planted shield is still
    // a wall: it is not one of her structures.
    let open = past_structures(scene);
    let scene = &Scene {
        stones: &open,
        ..*scene
    };
    let caster = &scene.players[who];
    // **A reach of nought is her own feet** (2026-11-06): the Dual mage's
    // majors come down where she stands. With no sphere to stop it the ray
    // would otherwise run on to the first terrain it met, however far.
    if reach.raw() <= 0 {
        return Path {
            from: caster.pos,
            to: caster.pos,
        };
    }
    let seen = sight(who, look, reach, scene);
    let to = match seen.met {
        // Out at the edge of the ability's range: max range on the ground, in
        // the direction the mouse is facing. Settling the sphere's own point
        // instead would make an upward aim land short, which reads as the
        // ability refusing to go where it was pointed.
        //
        // Mounted, the ground is the footing: the edge of the range on the
        // creature's back if it reaches that far, the floor beyond it if not
        // (A3).
        //
        // **At her own level**, for the Elementalist ([`grounded_kept`]):
        // the edge of the range past a ledge is a point she did not point
        // down at, so it comes back toward her to the last footing within
        // `tuning::placement_drop` of her own ([`kept_up`]). A crosshair *on*
        // the floor down there is the case below, and goes there.
        Met::Reach => {
            let dir = look.look_dir();
            let flat = V3::new(dir.x, Fx::ZERO, dir.z).normalized();
            let at = origin(caster.pos).add(flat.scale(reach));
            if caster.mount != crate::monster::NO_MOUNT {
                settle_aboard(at, scene)
            } else {
                let settled = settle(at, scene.stones, scene.arena);
                if keep {
                    kept_up(caster.pos, settled, scene.stones, scene.arena).unwrap_or(settled)
                } else {
                    settled
                }
            }
        }
        // On the top of a creature's part, exactly there: it is a place the
        // floor does not know about (A3).
        Met::Ground if seen.aboard => seen.at,
        // On the ground, exactly there -- `settle` is a no-op on a surface
        // something already stands on.
        Met::Ground => settle(seen.at, scene.stones, scene.arena),
        // On a wall, the floor beneath it, because that is where the thing
        // being placed can exist -- **at her own level**, for the
        // Elementalist, if that floor is a drop below her: the side of an
        // island across a pit is not the pit's floor, and pointing at it is
        // not pointing down (2026-10-09, from play).
        Met::Solid => {
            let settled = settle(seen.at, scene.stones, scene.arena);
            if keep {
                kept_up(caster.pos, settled, scene.stones, scene.arena).unwrap_or(settled)
            } else {
                settled
            }
        }
    };
    Path {
        from: caster.pos,
        to,
    }
}

/// The field with every Elementalist's structures taken off it: what a
/// placement sees ([`grounded_path`]). What stays is whatever else stands in
/// the field -- a Bulwark's planted shield.
fn past_structures(scene: &Scene) -> Field {
    let mut open = *scene.stones;
    for (index, slot) in open.iter_mut().enumerate() {
        if is_structure(scene, index) {
            *slot = None;
        }
    }
    open
}

/// Is slot `index` of the field one of an Elementalist's structures or a
/// Blood mage's plants, rather than something else standing in it (a
/// Bulwark's planted shield)? The crosshair goes through both to the place
/// behind (2026-11-04).
fn is_structure(scene: &Scene, index: usize) -> bool {
    let owner = &scene.players[index / crate::class::MAX_STRUCTURES];
    matches!(
        owner.mechanic,
        crate::class::Mechanic::Structures(_) | crate::class::Mechanic::Blood(_)
    )
}

/// The line a **skillshot** flies along: from the caster's ability origin to
/// the point the crosshair is on.
///
/// Its length is the ability's whole reach. There is no separate range: the
/// max-range sphere is part of the raycast, so a shot that meets nothing ends
/// on the sphere and a shot that meets something ends on that.
pub fn skillshot_path(who: usize, look: Input, reach: Fx, scene: &Scene) -> Path {
    let caster = &scene.players[who];
    let from = origin(caster.pos);
    let seen = sight_for_attack(who, look, reach, scene);
    let to = match seen.met {
        // Aimed at the floor, which is never really the target: raised to the
        // middle of whatever stands there -- a fighter's, unless the crosshair
        // passed through something shorter on its way ([`stands_at`]) -- so it
        // goes through whoever is on that spot instead of burying itself in
        // the dirt. See [`standing_middle`].
        Met::Ground => {
            let eye = crate::camera::eye_under(
                caster.pos,
                look,
                caster.aloft,
                caster.clear,
                caster.over,
                scene.arena,
            );
            let dir = look.look_dir();
            let near = near_clip(eye, dir, from);
            let stand = stands_along(who, eye, dir, near, seen.dist, scene);
            // Measured from the body's own feet when the ray passed through
            // one: on a floor with relief (`arena::relief`) the ground behind
            // a body is not at the body's height, and half a body up from
            // *that* is a shot over a critter's back or under its chin.
            // **A body in the water is not standing on what is under it.** The
            // ray goes on through a diver to the bed metres beyond, and a shot
            // at that spot raised to the body's height passes over the body: a
            // small one two metres off was missed with the crosshair on it
            // (2026-12-23). So the place meant is the ray's own, beside the
            // body's middle. Only where the bed the ray met is under water and
            // the body clear of it; everywhere else the rule is the floor's.
            if let Some(feet) = stand.at
                && feet.y.sub(seen.at.y).raw() > Fx::ratio(1, 2).raw()
                && scene
                    .arena
                    .swim_surface_at(seen.at)
                    .is_some_and(|top| seen.at.y.raw() < top.raw())
            {
                let middle = feet.add(V3::new(
                    Fx::ZERO,
                    stand.height.mul(Fx::ratio(1, 2)),
                    Fx::ZERO,
                ));
                let along = middle.sub(eye).dot(dir);
                return Path {
                    from,
                    to: eye.add(dir.scale(along)),
                };
            }
            let ground = match stand.at {
                Some(feet) => V3::new(seen.at.x, feet.y, seen.at.z),
                None => seen.at,
            };
            standing_middle(ground, stand.height)
        }
        // A wall, a planted shield -- lid or side -- the edge of the range:
        // the point itself, because that is the thing the player is looking
        // at. See [`sight_for_attack`] for why a lid is not ground here.
        Met::Solid | Met::Reach => seen.at,
    };
    Path { from, to }
}

/// **A line delivered at once, through water** (`crate::water`): the same line,
/// ended where its `reach` runs out, a metre under water costing more of it
/// than a metre of air. What the crosshair picked is untouched -- water is
/// not on its ray -- and a line with no water on it, or with reach to spare,
/// is the line it was. A line already longer than `reach` (a shot from behind
/// her, the slack of the range sphere) has its own length to spend.
pub fn soaked(path: Path, reach: Fx, arena: &Terrain) -> Path {
    let len = path.length();
    let budget = reach.max(len);
    if len.raw() <= 0 || crate::water::spent(arena, path.from, path.to).raw() <= budget.raw() {
        return path;
    }
    let dir = path.dir();
    let got = crate::water::run(arena, path.from, dir, budget);
    Path {
        from: path.from,
        to: path.from.add(dir.scale(got.dist)),
    }
}

/// [`soaked`] for a thing kept as a line from `from` along the unit `dir`
/// for `reach`: how far of that it gets, on a move that reaches `most`.
pub fn soaked_reach(from: V3, dir: V3, reach: Fx, most: Fx, arena: &Terrain) -> Fx {
    let to = from.add(dir.scale(reach));
    let budget = most.max(reach);
    if crate::water::under(arena, from, to).raw() <= 0
        || crate::water::spent(arena, from, to).raw() <= budget.raw()
    {
        return reach;
    }
    crate::water::run(arena, from, dir, budget).dist.min(reach)
}

/// **Where the thing hung over her head is**: the Dual mage's disk and her
/// storm cloud, `tuning::overhead_height` above her feet (2026-10-12).
pub fn overhead(pos: V3) -> V3 {
    V3::new(pos.x, pos.y.add(t::overhead_height()), pos.z)
}

/// **Where a strike aimed at her comes from** (2026-11-04): `behind, the
/// beings strike from this far back` behind `through` -- her middle -- on the
/// line from `to` through it, `behind, and this high` over it, and `side`
/// times `behind, and this far to the side` to her right (negative to her
/// left): the being over that shoulder. The light one stands over her right,
/// the dark one over her left, and a strike of both from dead behind, so the
/// line passes over her shoulder and narrowly misses her. See
/// `docs/design/exploration/0037_dual_mage_the_razor_edge.md`.
pub fn behind(through: V3, to: V3, side: Fx) -> V3 {
    let dir = to.sub(through).normalized();
    let right = V3::new(dir.z, Fx::ZERO, dir.x.neg()).normalized();
    through
        .sub(dir.scale(t::behind_back()))
        .add(V3::new(Fx::ZERO, t::behind_rise(), Fx::ZERO))
        .add(right.scale(t::behind_side().mul(side)))
}

/// The line a strike **from behind her** travels: from [`behind`] to the point
/// a skillshot thrown now would go to. The crosshair picks the target exactly
/// as it does for a skillshot -- [`skillshot_path`] is asked, and only its far
/// end is kept -- so it lands where the reticle is, having come through where
/// she stood.
pub fn behind_path(who: usize, look: Input, reach: Fx, side: Fx, scene: &Scene) -> Path {
    let shot = skillshot_path(who, look, reach, scene);
    Path {
        from: behind(shot.from, shot.to, side),
        to: shot.to,
    }
}

/// **The line of the Dual mage's Twin lance** (her ability): the lance's own
/// line from behind her ([`behind_path`], `aimed`) carried on to `reach`
/// past her, ending at the first thing that is solid -- the floor, a wall, or
/// a planted shield -- and going through everything else. A wall behind her
/// back does not end it: the search starts beside her.
pub fn twin_lance_path(aimed: Path, who: usize, reach: Fx, scene: &Scene) -> Path {
    let most = reach.add(t::behind_back());
    let whole = soaked(through(aimed, most), most, scene.arena);
    let rest = Path {
        from: whole.at(t::behind_back()),
        to: whole.to,
    };
    let mut end = rest.length();
    if let Some(floor) = floor_along(rest, scene) {
        end = end.min(floor);
    }
    let (met, n) = every_along(
        rest,
        Fx::ZERO,
        who as u8,
        scene,
        Targets::none().walls().stones(),
    );
    for contact in met[..n].iter().flatten() {
        let solid = match *contact {
            Contact::Terrain { .. } => true,
            // The stones a Bulwark puts in the field are his planted shield.
            Contact::Stone { index, .. } => matches!(
                scene.players[index / crate::class::MAX_STRUCTURES].mechanic,
                Mechanic::Shield(_)
            ),
            _ => false,
        };
        if solid {
            end = end.min(contact.dist());
        }
    }
    Path {
        from: whole.from,
        to: rest.at(end),
    }
}

/// **Whose body the Blood mage's Thorns take** (her ability): the first
/// body -- a fighter who is not on her side, a creature's part, a critter, a
/// bred animal -- on the crosshair's line (`path`, a skillshot's), `girth`
/// wide. A wall or a planted shield in front of it keeps it from her.
pub fn thorns_mark(
    path: Path,
    girth: Fx,
    who: u8,
    scene: &Scene,
    fighters: bool,
    spared: u8,
) -> Option<Contact> {
    let targets = Targets::none()
        .fighters(fighters)
        .spare(spared)
        .quarry(true)
        .stones()
        .walls();
    first_along(path, girth, who, scene, targets)
        .filter(|c| !matches!(c, Contact::Stone { .. } | Contact::Terrain { .. }))
}

/// **Where the Elementalist's Vise runs** (her ability): the grounded line to
/// the crosshair's place (`aimed`), started on the floor under her -- she may
/// be in the air -- and cut at the first wall on the way. It goes up and down
/// slopes and off a ledge; ground that rises faster than it can climb, or
/// anything solid in front of it, is a wall. No structure is ground, hers or
/// anybody's: a stone on the way does not stop it.
pub fn vise_path(aimed: Path, reach: Fx, arena: &Terrain) -> Path {
    let from = V3::new(aimed.from.x, arena.floor_below(aimed.from), aimed.from.z);
    let flat = V3::new(aimed.to.x.sub(from.x), Fx::ZERO, aimed.to.z.sub(from.z));
    let span = flat.flat_len().min(reach);
    if span.raw() <= 0 {
        return Path { from, to: from };
    }
    let dir = flat.normalized();
    let step = Fx::from_raw(t::body_radius().raw());
    // What it can rise between one look and the next: the steepest a body
    // walks, or a step up.
    let climbs = step.max(t::body_radius());
    let knee = t::vise_ridge_up();
    let mut at = from;
    let mut along = Fx::ZERO;
    while along.raw() < span.raw() {
        let next = along.add(step).min(span);
        let p = from.add(dir.scale(next));
        let over = V3::new(p.x, at.y.add(climbs).add(knee), p.z);
        let floor = arena.floor_below(over);
        let eye = V3::new(at.x, at.y.add(climbs).add(knee), at.z);
        let gap = next.sub(along);
        if floor.sub(at.y).raw() > climbs.raw()
            || room_along(eye, dir, gap, arena).raw() < gap.raw()
        {
            break;
        }
        at = V3::new(p.x, floor, p.z);
        along = next;
    }
    Path { from, to: at }
}

/// **Where a chain of lightning goes next** (2026-10-12): the body nearest
/// the bolt's line -- from `from` to `near` -- no further than `reach` from
/// it, with nothing solid between `from` and it, and not one of `spent`. The
/// answer is that body's bit -- fighters first, then creatures, then
/// critters, then the dozen's, in slot order -- and the point the bolt meets it at: a fighter's
/// or a critter's middle, a creature's surface nearest the line.
///
/// **The line, not its end** (2026-10-14, from play: it never struck the
/// Ridgeback). Bodies are not on the crosshair's ray, so the point the
/// crosshair puts the first bolt on is the ground *behind* whatever it was
/// laid on; for a creature the size of a Ridgeback that is metres past its
/// nearest part, and the bolt struck the empty floor. Measured from the
/// whole line, the body the bolt passes is the body it strikes. A later link
/// asks with `from` and `near` the same point, so for it the line is a point.
///
/// The Dual mage's Chain lightning asks it once from the cloud over her head
/// with `near` the crosshair's point, then from each body it struck with
/// `near` that body. It decides where an ability goes, so it lives here.
/// `fighters` is whether the other fighters are fair game -- in versus, not
/// in a hunt, where they are her party.
pub fn chain_next(
    from: V3,
    near: V3,
    reach: Fx,
    owner: usize,
    spent: u64,
    fighters: bool,
    scene: &Scene,
) -> Option<(u32, V3)> {
    let mut best: Option<(u32, V3, Fx)> = None;
    let mut consider = |bit: u32, at: V3| {
        if spent & (1 << bit) != 0 {
            return;
        }
        let d = crate::math::segment_gap(from, near, at, at);
        if d.raw() > reach.raw() || best.is_some_and(|(_, _, seen)| seen.raw() <= d.raw()) {
            return;
        }
        if !line_clear(from, at, scene) {
            return;
        }
        best = Some((bit, at, d));
    };
    for (index, p) in scene.players.iter().enumerate() {
        if !fighters || index == owner || p.health <= 0 || p.untouchable() {
            continue;
        }
        let middle = V3::new(
            p.pos.x,
            p.pos.y.add(t::body_height().mul(Fx::ratio(1, 2))),
            p.pos.z,
        );
        consider(index as u32, middle);
    }
    for (slot, beast) in scene.quarry.iter().enumerate() {
        let Some(beast) = beast else { continue };
        if !beast.alive() {
            continue;
        }
        let (along, _, _) = crate::math::segment_closest(from, near, beast.pos, beast.pos);
        let on_line = from.add(near.sub(from).scale(along));
        consider((MAX_PLAYERS + slot) as u32, beast.nearest_to(on_line));
    }
    if scene.critters.any() {
        let sp = scene.critters.sp();
        for (index, c) in scene.critters.iter().enumerate() {
            if !c.alive() {
                continue;
            }
            let bit = (MAX_PLAYERS + crate::monster::MAX_MONSTERS + index) as u32;
            consider(bit, c.body(sp).middle());
        }
    }
    // **The dozen's creatures** (bits after the critters'): the body's ball
    // nearest the line, the same volumes a blow and a shot are tested against.
    if let Some(pool) = scene.bred.pool {
        let bit0 =
            (MAX_PLAYERS + crate::monster::MAX_MONSTERS + crate::critter::MAX_CRITTERS) as u32;
        for (slot, l) in pool.live.iter().enumerate() {
            if !l.alive() {
                continue;
            }
            // The coarse sphere first: no ball is nearer the line than the
            // sphere that holds them all, so a body beyond `reach` of it
            // by that sphere is never posed.
            let bound = crate::breed::world::bound_at(l);
            let at = crate::breed::world::stands(l);
            if crate::math::segment_gap(from, near, at, at)
                .raw()
                .saturating_sub(bound.raw())
                > reach.raw()
            {
                continue;
            }
            let mut balls = [(V3::ZERO, Fx::ZERO); crate::breed::world::MAX_BALLS];
            let n = crate::breed::world::balls_in(
                l,
                scene.bred.now,
                scene.bred.origin,
                scene.arena,
                &mut balls,
            );
            let mut near_ball: Option<(V3, Fx)> = None;
            for (c, _) in &balls[..n] {
                let d = crate::math::segment_gap(from, near, *c, *c);
                if near_ball.is_none_or(|(_, b)| d.raw() < b.raw()) {
                    near_ball = Some((*c, d));
                }
            }
            if let Some((c, _)) = near_ball {
                consider(bit0 + slot as u32, c);
            }
        }
    }
    best.map(|(bit, at, _)| (bit, at))
}

/// The line a **swing** comes out along: the body's own direction, tilted by
/// how far the camera is looking up or down.
///
/// No raycast, because a swing is not aimed *at* anything — it is a body
/// moving, and it stops where the weapon stops rather than where the crosshair
/// lands. What it takes from the crosshair is the **plane**. The yaw is the
/// facing, because a cut goes where your shoulders are; the pitch is the
/// camera's, because melee happens in the air and on slopes and a swing pinned
/// to the horizontal misses things that are plainly in front of you. It is most
/// of what the Champion is — a hammer comes down in the plane you are aiming
/// along, and its aerials are thrown at the floor or at the sky on purpose.
///
/// **There is a dead zone below the horizon, and it is the whole trick.** The
/// camera sits above the shoulder, so looking at somebody standing at your own
/// height means looking slightly *down* at them; a swing that followed that
/// exactly would tilt into the floor every time you fought anyone. So:
///
/// ```text
///   pitch above the horizon    the swing follows it exactly
///   the first N degrees below  the swing stays level -- the standard arc
///   further down than that     the swing follows what is left over
/// ```
///
/// At the dead zone's edge the tilt is still zero and it moves a degree per
/// degree from there, so there is no step at the boundary. `N` is
/// [`crate::tuning::swing_level_to`].
///
/// **`stands` is how tall the thing under the crosshair is** ([`stands_at`]).
/// Standing, a swing pointed at something shorter than a fighter dips by the
/// angle that meets its middle at the swing's reach; for a fighter it is a
/// fighter's height and nothing changes. It reads the crosshair, not the pack:
/// point over a gnawer at the Big One's head and it swings level.
///
/// **`hand` moves where it starts, never where it points.** A punch thrown with
/// one arm leaves from that shoulder rather than from the middle of the chest,
/// which is the difference between a hitbox that comes out of the arm the player
/// can see swinging and one that comes out of the sternum. The direction is the
/// same either way: a body turns as one piece.
///
/// **Standing only.** The correction it makes is about two fighters sharing a
/// floor; off the floor the thing under the reticle really is below you, so
/// `grounded == false` follows the pitch exactly all the way down. It is also
/// the difference between the air game working and not: the look-down limit is
/// 85 degrees, and a 45-degree dead zone would cap a falling fighter's tilt at
/// 40 when the Champion's spike needs 45.
///
/// It is here rather than beside the move for the same reason everything else
/// in this file is: the look direction is one of the two ingredients of the
/// mistake this module exists to prevent, so the places that turn it into a
/// line are all in one file where they can be compared.
///
/// **`up` is the up of the surface underfoot** ([`underfoot_up`]): `+y` on
/// the floor, the back's own normal on a creature (bestiary A4). The dead zone
/// is measured against the plane that surface defines, so a rider on a back
/// banked forty degrees who looks at the wing root at their feet swings along
/// the back rather than into one wing and over the other; and the swing leaves
/// from cast height *along that up*. On the floor it is exactly `+y` and
/// nothing below changes by a bit.
#[allow(clippy::too_many_arguments)]
pub fn swing_path(
    pos: V3,
    facing: V3,
    look: Input,
    grounded: bool,
    reach: Fx,
    hand: Hand,
    stands: Stand,
    up: V3,
) -> Path {
    // From the hand: an overhead begins at the chest and a rising cut is aimed
    // from there, and a one-armed move begins a shoulder's width to one side of
    // both. Where along the body a given weapon actually hinges is
    // `moves::swing_hub`'s business; which side of it is [`Hand`].
    let level = up == V3::Y;
    let from = if level {
        hand_origin(pos, facing, hand)
    } else {
        pos.add(up.scale(t::cast_height()))
            .add(across(facing, hand).scale(t::hand_offset()))
    };
    let tilt = if level {
        swing_tilt(pos, look, grounded, reach, stands)
    } else {
        // The surface's own horizon along the facing: the facing laid onto
        // the plane `up` defines, and how far that leans out of the world's.
        // The look is read against it, the dead zone spent there, and the
        // lean put back.
        let along = facing.sub(up.scale(facing.dot(up)));
        let lean = crate::math::atan2_turns(along.y, along.flat_len());
        let rel = look.pitch_turns().sub(lean);
        let dead = Fx::ratio(t::swing_level_to(), 360);
        let off = if grounded {
            rel.max(Fx::ZERO).add(rel.add(dead).min(Fx::ZERO))
        } else {
            rel
        };
        lean.add(off)
    };
    let flat = cos_turns(tilt);
    let dir = V3::new(facing.x.mul(flat), sin_turns(tilt), facing.z.mul(flat));
    Path {
        from,
        to: from.add(dir.scale(reach)),
    }
}

/// **A swimmer's swing** ([`swing_path`], afloat), and how far below the
/// shoulder it meets what it was thrown at, zero or less, as [`stoop`] says it
/// standing.
///
/// **The surface is a floor two swimmers share.** Afloat she counts as in the
/// air, and the air's swing follows the camera down exactly; but the camera is
/// above and behind her, so the crosshair on a body a couple of metres off in
/// the water is a look sixty or seventy degrees down, and the swing went into
/// the deep under it (2026-12-23: a level look landed and an aimed one did
/// not). So she has the standing rule's dead zone, and what is in reach of her
/// is met at **its own middle**, wherever in the water that is: a floor puts a
/// short body's feet at hers, and the water does not. Looking up is as it was.
pub fn swing_afloat(
    pos: V3,
    facing: V3,
    look: Input,
    reach: Fx,
    hand: Hand,
    stands: Stand,
) -> (Path, Fx) {
    let from = hand_origin(pos, facing, hand);
    let level = swing_tilt(pos, look, true, reach, Stand::fighter());
    let met = stands
        .at
        .filter(|_| look.pitch_turns().raw() <= 0)
        .and_then(|feet| {
            let run = crate::math::wide_flat_len(feet.sub(pos));
            // In reach, or its near side is.
            let near = run.raw() <= reach.add(t::body_height()).raw();
            let drop = feet.y.add(stands.height.mul(Fx::ratio(1, 2))).sub(from.y);
            near.then_some((run.clamp(Fx::ratio(1, 2), reach.max(Fx::ONE)), drop))
        });
    let (tilt, drop) = match met {
        Some((run, drop)) => (crate::math::atan2_turns(drop, run), drop.min(Fx::ZERO)),
        None => (level, Fx::ZERO),
    };
    let flat = cos_turns(tilt);
    let dir = V3::new(facing.x.mul(flat), sin_turns(tilt), facing.z.mul(flat));
    let to = from.add(dir.scale(reach));
    (Path { from, to }, drop)
}

/// How far a swing tilts, given where the camera is looking.
///
/// Written as a sum rather than a branch so the two halves cannot disagree
/// about the boundary: above the horizon the first term is the pitch and the
/// second is zero, below it the first is zero and the second is whatever is
/// left after the dead zone is spent.
///
/// **The dead zone is a standing rule.** Its whole reason is that you fight
/// people at your own height by looking slightly down at them, and that is a
/// thing that happens with your feet on the floor. Off the ground you are
/// genuinely above what you are hitting, so the swing follows the camera all
/// the way down -- the same split `moves::swing_base` already makes for the
/// plane a weapon sweeps in.
/// **How far below the shoulder a standing swing meets what it was pointed
/// at**, as a drop in metres (zero or less): `cast height x (1 - h / fighter)`
/// for a body `h` tall, the same share of its height a level swing meets a
/// fighter at, and exactly zero where only fighters stand. A swing's path dips
/// by the angle that drop makes over the distance ([`swing_path`]); a volume
/// that lies flat at the shoulder instead of following the path's pitch -- the
/// Dual mage's wing -- comes down by the drop itself, so both meet the body at
/// the same height.
pub fn stoop(look: Input, grounded: bool, stands: Stand) -> Fx {
    let short = t::body_height().sub(stands.height);
    if !grounded || short.raw() <= 0 || look.pitch_turns().raw() > 0 {
        return Fx::ZERO;
    }
    t::cast_height().mul(short).div(t::body_height()).neg()
}

fn swing_tilt(pos: V3, look: Input, grounded: bool, reach: Fx, stands: Stand) -> Fx {
    let pitch = look.pitch_turns();
    if !grounded {
        return pitch;
    }
    let dead = Fx::ratio(t::swing_level_to(), 360);
    let tilt = pitch.max(Fx::ZERO).add(pitch.add(dead).min(Fx::ZERO));
    // **Pointed at something short, the level swing dips to meet it.** A level
    // swing meets a fighter a little above their middle -- it leaves the hand
    // at cast height -- and it should meet a short body at the same share of
    // its height: so the line is tilted to arrive, at the body, as far below
    // cast height as the body is short of a fighter, in that proportion. Over
    // the distance to the body, or the swing's reach if that is shorter.
    //
    // Zero for a fighter, so a fight between fighters is exactly what it was.
    // Only looking down -- nobody points up at a gnawer -- and never shallower
    // than the dead zone's own answer, so past the zone's edge the swing
    // follows the camera as it always did and there is no step at the edge.
    let drop = stoop(look, grounded, stands).neg();
    if drop.raw() <= 0 || reach.raw() <= 0 {
        return tilt;
    }
    let run = stands
        .at
        .map_or(reach, |at| at.sub(pos).flat_len().min(reach));
    if run.raw() <= 0 {
        return tilt;
    }
    tilt.min(crate::math::atan2_turns(drop, run).neg())
}

/// **The up of the surface a fighter is standing on**: `+y` on the floor and
/// on anything in the arena, and the mounted part's own `+y` -- the normal of
/// its top face -- on a creature. What [`swing_path`] measures its dead zone
/// against (bestiary A4).
pub fn underfoot_up(who: usize, scene: &Scene) -> V3 {
    let p = &scene.players[who];
    if p.mount == crate::monster::NO_MOUNT {
        return V3::Y;
    }
    let slot = crate::monster::mount_slot(p.mount);
    let Some(m) = scene.quarry.get(slot).and_then(|m| m.as_ref()) else {
        return V3::Y;
    };
    let part = crate::monster::mount_part(p.mount);
    let up = m.rig().of(part).rot.apply(V3::Y);
    // A back that has not tipped is the floor's up exactly, so a level ride
    // is bit-identical to standing on the ground.
    if up.x.raw() == 0 && up.z.raw() == 0 {
        V3::Y
    } else {
        up
    }
}

/// Is the crosshair on the thing standing at `at`?
///
/// The same ray [`sight`] uses -- from the eye, through the crosshair -- asked
/// a yes-or-no question about one object instead of "what is the nearest thing
/// in the world". `slack` swells the column it is tested against, so this is
/// "near enough", not "exactly on".
///
/// It exists for one input: the Reaver's forward dodge becomes a dash to her
/// shadow when she is looking at it. That is a **decision about where an
/// ability goes**, so it belongs in this file with the rest of them -- the
/// alternative was an angle between the look direction and the line to the
/// shadow, worked out beside the dodge, which is the parallel-ray mistake in
/// its usual disguise: it agrees with the crosshair at long range and is out by
/// a body at short.
///
/// Nothing occludes it. A shadow is a shadow: you can point at one through a
/// wall, and whether she can actually *get* there is a separate question asked
/// of the world rather than of the camera -- see [`clear_between`].
pub fn pointing_at(who: usize, look: Input, at: V3, slack: Fx, scene: &Scene) -> bool {
    let eye = crate::camera::eye_under(
        scene.players[who].pos,
        look,
        scene.players[who].aloft,
        scene.players[who].clear,
        scene.players[who].over,
        scene.arena,
    );
    let column = t::body_radius().add(slack);
    let foot = V3::new(at.x, at.y.sub(slack), at.z);
    crate::math::ray_hits_cylinder(
        eye,
        look.look_dir(),
        foot,
        column,
        t::body_height().add(slack.add(slack)),
    )
    .is_some()
}

/// The pitch that puts the crosshair on `at`, for a body at `pos` looking
/// along the yaw `aim`.
///
/// **The raycast run backwards**, for whatever has to *play* the game rather
/// than referee it: a bot choosing where to put its mouse, a rehearsal aiming
/// at a fighter's own feet. It asks the same camera the ray starts from, so a
/// look it returns and a ray [`sight`] casts are the same line -- which is the
/// whole reason it lives here rather than beside the bot. Aiming from the
/// chest instead is the parallel-ray mistake this file exists to prevent, made
/// by the player rather than the ability.
///
/// Settled by iteration, because the eye's own position depends on the pitch:
/// the camera swings round the body as you look up and down. The rig is smooth
/// and a few rounds agree to within a unit of the wire's angle. The yaw is
/// taken as given rather than solved for, since the eye sits straight behind
/// the body along it -- and a point directly underfoot has no yaw of its own.
pub fn look_onto(pos: V3, aim: u16, aloft: Fx, clear: Fx, at: V3) -> i16 {
    settle_look(pos, aim, aloft, clear, at, LOOK_ROUNDS)
}

/// [`look_onto`], settled for as many rounds as a steep look needs.
///
/// Six rounds are enough at the angles a fight is played at, and the sparring
/// bot's pinned fights were tuned on them, so that stays. Looking steeply down
/// they are not: the camera climbs over the body as the pitch falls, each round
/// moves the eye by most of what the last moved the pitch, and at forty-odd
/// degrees down six rounds leave the crosshair a metre above the point -- over
/// a knee-high body entirely. `critcheck` puts the crosshair on a gnawer at
/// three metres, which is exactly there, so it asks this.
pub fn look_onto_closely(pos: V3, aim: u16, aloft: Fx, clear: Fx, at: V3) -> i16 {
    settle_look(pos, aim, aloft, clear, at, LOOK_ROUNDS_CLOSELY)
}

/// Rounds of [`look_onto_closely`]: enough that the steepest look the camera
/// allows has stopped moving by a unit of the wire's angle.
const LOOK_ROUNDS_CLOSELY: usize = 32;

fn settle_look(pos: V3, aim: u16, aloft: Fx, clear: Fx, at: V3, rounds: usize) -> i16 {
    let (down, up) = crate::camera::limits();
    let mut pitch = Fx::ZERO;
    for _ in 0..rounds {
        let eye = crate::camera::eye(
            pos,
            Input::looking_at(0, aim, pitch.raw() as i16),
            aloft,
            clear,
        );
        let to = at.sub(eye);
        pitch = crate::math::atan2_turns(to.y, to.flat_len()).clamp(down.neg(), up);
    }
    pitch.raw() as i16
}

/// Rounds of [`look_onto`]. Each one moves the eye by what the last one moved
/// the pitch, and the camera's sphere shrinks that to nothing within a handful.
const LOOK_ROUNDS: usize = 6;

/// Is the crosshair on a **disc on the floor** -- an essence pool?
///
/// The same question as [`pointing_at`], asked about the Blood mage's object
/// rather than the Reaver's: the ray from the eye through the crosshair,
/// against a short cylinder standing on the disc. The disc's own radius is
/// the width, because a pool is drawn at exactly that and a player aims at
/// what they can see; `height` is the slack above it, since a reticle that
/// had to be on the floor itself would make a blink at anything past a few
/// metres a pixel-hunt. Bodies are not on the ray here either.
pub fn pointing_at_disc(
    who: usize,
    look: Input,
    at: V3,
    radius: Fx,
    height: Fx,
    scene: &Scene,
) -> bool {
    let eye = crate::camera::eye_under(
        scene.players[who].pos,
        look,
        scene.players[who].aloft,
        scene.players[who].clear,
        scene.players[who].over,
        scene.arena,
    );
    crate::math::ray_hits_cylinder(eye, look.look_dir(), at, radius, height).is_some()
}

/// **Which standing column the crosshair is on first** (2026-10-14): of
/// `columns` -- each a base on the floor, a radius and a height -- the one
/// the camera's ray passes through nearest the eye, in front of whatever the
/// ray meets ([`sight`]) and within `reach` of the caster's feet, flat.
///
/// The Blood mage's spikes ask it of her pools: a pool stands a body's
/// height at most, and a spike aimed through that column is aimed at the
/// pool, not at the floor a few metres behind it. Without it a stain had to
/// be hit on its disc, which past a few metres is a pixel-hunt. Bodies are
/// not on the ray here either.
pub fn column_on_sight(
    who: usize,
    look: Input,
    reach: Fx,
    columns: impl Iterator<Item = (V3, Fx, Fx)>,
    scene: &Scene,
) -> Option<V3> {
    let me = &scene.players[who];
    let eye = crate::camera::eye_under(me.pos, look, me.aloft, me.clear, me.over, scene.arena);
    let seen = sight(who, look, reach, scene);
    let mut best: Option<(V3, Fx)> = None;
    for (base, radius, height) in columns {
        let Some(dist) = crate::math::ray_hits_cylinder(eye, look.look_dir(), base, radius, height)
        else {
            continue;
        };
        let flat = V3::new(base.x.sub(me.pos.x), Fx::ZERO, base.z.sub(me.pos.z)).flat_len();
        if dist.raw() > seen.dist.raw() || flat.raw() > reach.raw() {
            continue;
        }
        if best.is_none_or(|(_, d)| dist.raw() < d.raw()) {
            best = Some((base, dist));
        }
    }
    best.map(|(base, _)| base)
}

/// Is there a straight line from one body to another that nothing solid
/// crosses?
///
/// The Reaver's dash to her shadow is the one thing that asks, and the rule it
/// is asking about is deliberately blunt: **the dash goes to wherever the
/// shadow is, along the straight line between them, and only a total
/// obstruction stops it.** Total means what it says -- not "a ledge is in the
/// way of her feet", which is every dash onto anything, but "there is no way
/// through at all".
///
/// `from` and `to` are the two sets of feet. Both bodies are upright columns
/// standing over a fixed spot, so **every line between them has the same
/// horizontal projection** and they differ only in how they rise. That makes
/// the four corner lines -- feet to feet, feet to head, head to feet, head to
/// head -- the extremes of the whole family, and a solid that crosses all four
/// crosses everything in between. So: clear if any one of the four is clear.
///
/// It is what lets her dash *up*. Standing at the foot of a platform with the
/// shadow on the deck, the line from her feet is through the wall of it and the
/// line from her head is over the lip -- she can see a way up, so she takes it.
/// Standing on the floor with the shadow on the far side of that platform, all
/// four lines go into it, and the dodge stays an ordinary dodge.
///
/// The four lines are measured from just above the soles and just below the
/// crown, by the collision skin. A body standing on a surface is standing
/// *exactly* on it, so a line taken from the soles themselves grazes the thing
/// it is standing on and reads as a wall. Trimming the body rather than the
/// world is what keeps two stacked solids one obstruction instead of two with a
/// hairline gap between them.
pub fn clear_between(from: V3, to: V3, scene: &Scene) -> bool {
    let sole = arena::SKIN;
    let crown = t::body_height().sub(arena::SKIN);
    [(sole, sole), (sole, crown), (crown, sole), (crown, crown)]
        .into_iter()
        .any(|(lift_a, lift_b)| {
            nothing_between(
                V3::new(from.x, from.y.add(lift_a), from.z),
                V3::new(to.x, to.y.add(lift_b), to.z),
                scene,
            )
        })
}

/// Where a **blink** ends: `reach` along the flat of `dir` from `from`, or
/// short of that, against the first thing solid in the way.
///
/// The Dual mage's dodge at the first tier is the ordinary dodge with the
/// travelling taken out: she is put where it would have ended, on its first
/// frame. Where that is has to be decided here for the same reason the dash
/// to the shadow is -- it is a body being sent somewhere, and the answer to
/// "is anything in the way" is ray-against-shape work that belongs in one
/// place. Bodies are not on the line, as ever: a blink passes through a
/// fighter to the spot behind them, and it is the arena and the stones that
/// stop it.
///
/// **Stricter than [`clear_between`], on purpose.** The dash goes wherever the
/// shadow is, up included, so a way through for any part of the body is a way
/// through; that is why one clear line out of four is enough there. A blink
/// goes along the floor, to a spot at her own height, and a low platform her
/// head would clear is still a wall to her feet -- so she stops where the
/// **first** of the four corner lines meets something, less her own radius, and
/// arrives against the obstacle rather than inside it or on top of it.
pub fn blink_to(from: V3, dir: V3, reach: Fx, scene: &Scene) -> V3 {
    let flat = V3::new(dir.x, Fx::ZERO, dir.z).normalized();
    if reach.raw() <= 0 {
        return from;
    }
    let to = from.add(flat.scale(reach));
    let sole = arena::SKIN;
    let crown = t::body_height().sub(arena::SKIN);
    // The share of the way each line gets before it is stopped, as a fraction
    // of its own length -- which is the same fraction of the flat distance,
    // because all four share one horizontal projection.
    let mut share = Fx::ONE;
    for (lift_a, lift_b) in [(sole, sole), (sole, crown), (crown, sole), (crown, crown)] {
        let a = V3::new(from.x, from.y.add(lift_a), from.z);
        let b = V3::new(to.x, to.y.add(lift_b), to.z);
        if let Some(along) = first_solid_between(a, b, scene) {
            share = share.min(along);
        }
    }
    if share.raw() >= Fx::ONE.raw() {
        return to;
    }
    let short = reach
        .mul(share)
        .sub(t::body_radius().add(arena::SKIN))
        .max(Fx::ZERO);
    from.add(flat.scale(short))
}

/// **Where the Flurry dash's run stops her** (2026-10-13): at the disk her
/// blows struck -- `to`, the spot the crosshair put the flurry on -- along the
/// straight line there, up or down as it goes, stopped short of the first
/// solid thing her body's sole or crown would meet ([`blink_to`]'s four lines,
/// not flattened), and kept inside the place's bounds. The disk was aimed when
/// the flurry was thrown; this is only how much of the way to it is clear.
pub fn flurry_dash_to(from: V3, to: V3, scene: &Scene) -> V3 {
    let way = to.sub(from);
    let far = way.len();
    if far.raw() <= 0 {
        return from;
    }
    let sole = arena::SKIN;
    let crown = t::body_height().sub(arena::SKIN);
    let mut share = Fx::ONE;
    for (lift_a, lift_b) in [(sole, sole), (sole, crown), (crown, sole), (crown, crown)] {
        let a = V3::new(from.x, from.y.add(lift_a), from.z);
        let b = V3::new(to.x, to.y.add(lift_b), to.z);
        if let Some(along) = first_solid_between(a, b, scene) {
            share = share.min(along);
        }
    }
    let end = if share.raw() >= Fx::ONE.raw() {
        to
    } else {
        let short = far
            .mul(share)
            .sub(t::body_radius().add(arena::SKIN))
            .max(Fx::ZERO);
        from.add(way.normalized().scale(short))
    };
    within_bounds(from, end, scene)
}

/// **Where the hop after one of the Dual mage's autos lands her**
/// (2026-10-12): `reach` along `dir` level, stopped the way a blink is
/// ([`blink_to`]), and `lift` up from there -- less if something solid is over
/// her head, so the hop arrives under a ledge rather than inside it. The
/// direction is the one she is holding, the height her lower bar's; both are
/// the caller's. See `docs/design/exploration/0016_dual_mage_controls.md`.
pub fn hop_to(from: V3, dir: V3, reach: Fx, lift: Fx, scene: &Scene) -> V3 {
    let level = short_of_the_land(from, blink_to(from, dir, reach, scene), scene);
    let level = within_bounds(from, level, scene);
    if lift.raw() <= 0 {
        return level;
    }
    let crown = t::body_height();
    let head = V3::new(level.x, level.y.add(crown), level.z);
    let top = V3::new(level.x, level.y.add(crown).add(lift), level.z);
    let rise = match first_solid_between(head, top, scene) {
        Some(share) => lift.mul(share).sub(arena::SKIN).max(Fx::ZERO),
        None => lift,
    };
    V3::new(level.x, level.y.add(rise), level.z)
}

/// **A hop does not leave the fight** (2026-10-13): stopped where it would
/// carry her out of the place's bounds -- a lone arena's walls, which a hop
/// lifted by a full bar sails over; on the valley's map the bounds are the
/// whole map, so nothing changes there. Walked back along the hop in half a
/// body's steps from the far end.
fn within_bounds(from: V3, to: V3, scene: &Scene) -> V3 {
    let past = to.add(
        V3::new(to.x.sub(from.x), Fx::ZERO, to.z.sub(from.z))
            .normalized()
            .scale(t::hop_keeps_inside()),
    );
    if scene.arena.inside(past) || !scene.arena.inside(from) {
        return to;
    }
    let step = Fx::from_raw(t::body_radius().raw() / 2);
    let span_v = to.sub(from);
    let span = span_v.flat_len();
    if span.raw() <= 0 {
        return from;
    }
    let dir = span_v.scale(Fx::ONE.div(span));
    // A body's width short of the edge, not on it: a lone arena's wall stands
    // on its bounds, and a hop stopped on the line landed her on its top.
    let clear = dir.scale(t::hop_keeps_inside());
    let mut along = span;
    while along.raw() > 0 {
        along = along.sub(step).max(Fx::ZERO);
        let at = from.add(dir.scale(along));
        if scene.arena.inside(at.add(clear)) {
            return at;
        }
    }
    from
}

/// **The hop stops at land it could not walk onto**: a blink asks only
/// about boxes, and the land is a height, so a hop at an arena's rim went up
/// it a hop at a time. Marched in half a body's steps: the first one over
/// ground too steep to stand on, or above her feet, is where she stops, a
/// body short of it.
fn short_of_the_land(from: V3, to: V3, scene: &Scene) -> V3 {
    let span_v = V3::new(to.x.sub(from.x), Fx::ZERO, to.z.sub(from.z));
    let span = span_v.flat_len();
    let step = Fx::from_raw(t::body_radius().raw() / 2);
    if span.raw() <= 0 {
        return to;
    }
    let dir = span_v.scale(Fx::ONE.div(span));
    let mut along = step.min(span);
    loop {
        let at = from.add(dir.scale(along));
        // At the height of the feet that are walking it.
        let feet = V3::new(at.x, from.y, at.z);
        let ground = scene.arena.relief_at(feet);
        if scene.arena.downhill(feet).is_some() || ground.raw() > from.y.add(arena::SKIN).raw() {
            let back = along.sub(t::body_radius()).max(Fx::ZERO);
            let flat = from.add(dir.scale(back));
            return V3::new(flat.x, to.y, flat.z);
        }
        if along.raw() >= span.raw() {
            return to;
        }
        along = along.add(step).min(span);
    }
}

/// Where along one line, as a share of its length, the first solid is -- or
/// `None` if nothing solid crosses it before the far end.
fn first_solid_between(a: V3, b: V3, scene: &Scene) -> Option<Fx> {
    let span = b.sub(a);
    let reach = crate::math::wide_len(span);
    if reach.raw() <= 0 {
        return None;
    }
    let dir = crate::math::wide_normalized(span);
    let mut nearest: Option<Fx> = None;
    let mut consider = |hit: Option<Fx>| {
        if let Some(d) = hit {
            if d.raw() < reach.raw() && nearest.is_none_or(|n| d.raw() < n.raw()) {
                nearest = Some(d);
            }
        }
    };
    for solid in scene.arena.along(a, dir, reach, Fx::ONE) {
        consider(crate::math::ray_hits_solid(a, dir, &solid, Fx::ZERO));
    }
    for stone in scene.stones.iter().flatten() {
        consider(crate::math::ray_hits_cylinder(
            a,
            dir,
            stone.at,
            stone.radius(),
            stone.standing_height(),
        ));
    }
    nearest.map(|d| d.div(reach))
}

/// **Is there nothing solid on the straight line from `a` to `b`?** The arena
/// and the stones; never the floor, never a body.
///
/// The pack's question when it cuts a ring round a fighter: a place with a wall
/// between it and the fighter is no place to stand, which is what makes a wall
/// at your back work against the Gnawers (`crate::pack`). Ray-against-shape
/// work in service of a decision about where something goes, so it lives here.
pub fn line_clear(a: V3, b: V3, scene: &Scene) -> bool {
    nothing_between(a, b, scene)
}

/// **How far along a straight line before something solid stops it**: from
/// `from` along `dir`, up to `reach`, against the ground's solids -- and
/// `reach` when nothing does. What a creature asks of the lane a charge or a
/// spray would run down, and how far a spray already thrown may fly
/// (`Monster::spare_the_lane`, 2026-10-21): a rock in the way is cover, not a
/// thing the spikes pass through.
pub fn room_along(from: V3, dir: V3, reach: Fx, arena: &Terrain) -> Fx {
    let mut room = reach;
    for solid in arena.along(from, dir, reach, Fx::ONE) {
        if let Some(d) = crate::math::ray_hits_solid(from, dir, &solid, Fx::ZERO) {
            if d.raw() < room.raw() {
                room = d.max(Fx::ZERO);
            }
        }
    }
    room
}

/// **Can something at `a` see `b`?** [`line_clear`] -- nothing solid between
/// them -- and no floor hazard that blocks sight (smoke) on the way.
///
/// A creature's glance asks it from its head (`perception::in_line_of_sight`:
/// the Pair do not see through a pillar or a cloud), and [`in_view`] asks it
/// from a fighter's eye. Bodies do not block it, as they do not block the
/// crosshair's ray: a body is a thing standing in a place.
pub fn sight_clear(a: V3, b: V3, scene: &Scene) -> bool {
    if !nothing_between(a, b, scene) {
        return false;
    }
    // A cloud is a column: a line through it is blocked when it passes within
    // the cloud's radius of its axis, between its floor and its top.
    //
    // A watcher standing inside the cloud is blinded by it as well, which
    // the same test says: the line starts inside the column.
    !scene
        .arena
        .floor
        .sight_blockers()
        .any(|h| crate::math::segment_meets_column(a, b, h.a, h.radius, h.height))
}

/// **Is that point on this fighter's screen, and not behind anything?** (A5.)
///
/// Inside a cone of `half_angle` (in turns) round where they are looking, from
/// their eye, and [`sight_clear`] to it from their chest. Built from the eye and the look, so
/// it lives here beside [`pointing_at`]: the Veilstalker uses it so that it
/// never reveals itself off-screen -- its brain with the look it last
/// glanced, the fight report with the live one. A question about the camera
/// rather than a line of effect; it points nothing anywhere.
///
/// **Nothing between the camera and the character hides anything**, as
/// nothing there is on the crosshair's ray ([`sight`]): the eye sits behind
/// the shoulder, and a fighter with their back to a wall has the camera
/// looking through it. So the cone is the eye's, and the line of sight is
/// the character's own. Found by the Gnawers' report, whose every bite on a
/// hunter backed against a wall counted as begun off screen.
pub fn in_view(who: usize, look: Input, at: V3, half_angle: Fx, scene: &Scene) -> bool {
    in_view_all(who, look, half_angle, scene)(at)
}

/// [`in_view`], to be asked of every point of one look: the eye, which is most
/// of what asking costs, is found once.
pub fn in_view_all<'a>(
    who: usize,
    look: Input,
    half_angle: Fx,
    scene: &'a Scene,
) -> impl Fn(V3) -> bool + 'a {
    let on_screen = on_screen_all(who, look, scene);
    // And nothing hides it **from the character's own chest**: the camera
    // the renderer draws is pulled in off any wall behind the fighter, so
    // what stands between the character and the point is what can hide it.
    // From the eye this function places, a fighter with their back to a
    // wall had the wall between the camera and everything in front of them.
    let chest = origin(scene.players[who].pos);
    move |at| on_screen(at, half_angle) && sight_clear(chest, at, scene)
}

/// **Is that point inside this fighter's screen at all**: [`in_view`]'s
/// cone, with nothing asked about what stands in front of it. For what the
/// renderer draws over everything -- the floor markers are (`OnTop`), so a
/// lane on the plateau is on the screen of a fighter on a ledge above it,
/// with the ledge between them.
pub fn on_screen(who: usize, look: Input, at: V3, half_angle: Fx, scene: &Scene) -> bool {
    on_screen_all(who, look, scene)(at, half_angle)
}

/// [`on_screen`], to be asked of every point of one look, each with its own
/// half angle: the eye is found once.
pub fn on_screen_all(who: usize, look: Input, scene: &Scene) -> impl Fn(V3, Fx) -> bool + use<> {
    let p = &scene.players[who];
    let eye = crate::camera::eye_under(p.pos, look, p.aloft, p.clear, p.over, scene.arena);
    let along = look.look_dir();
    move |at, half_angle| {
        let to = at.sub(eye);
        if crate::math::wide_len(to).raw() <= 0 {
            return true;
        }
        let dir = crate::math::wide_normalized(to);
        dir.dot(along).raw() >= cos_turns(half_angle).raw()
    }
}

/// **[`in_view`] as a creature remembers it**: a fighter who stood at `pos`
/// looking along the flat bearing `yaw` (in turns) -- their facing, which is
/// their look's yaw whenever they can act -- with the camera level. The
/// Veilstalker glances where you stood and which way you faced, a glance
/// old, and decloaks only where that view would have shown it; the eye is
/// built here, from `camera::eye_under`, as every eye the simulation aims
/// from is. Level, because the facing carries no pitch: a 40° cone round a
/// level look from a fighter's eye takes in a body standing anywhere from a
/// stride out to across the arena. And level is why no height off the floor
/// is asked for: the camera's bubble only lets an eye out of the head looking
/// up, and looking level it is already at the sphere's full radius.
pub fn in_view_from(pos: V3, aloft: Fx, yaw: Fx, at: V3, half_angle: Fx, scene: &Scene) -> bool {
    let look = Input::aimed(0, (yaw.raw() as u32 & 0xFFFF) as u16);
    let eye = crate::camera::eye_under(pos, look, aloft, Fx::ZERO, Default::default(), scene.arena);
    let to = at.sub(eye);
    if crate::math::wide_len(to).raw() <= 0 {
        return true;
    }
    let along = crate::math::wide_normalized(to).dot(look.look_dir());
    along.raw() >= cos_turns(half_angle).raw() && sight_clear(origin(pos), at, scene)
}

/// How far off a remembered look a point is, in turns of bearing in the
/// floor plane: zero dead ahead, the cone's half-angle at its edge. What the
/// Veilstalker's `edge` term reads, and the report's thirds of the screen --
/// from the same eye as [`in_view_from`], so "the edge" means one thing.
pub fn off_look(pos: V3, aloft: Fx, yaw: Fx, at: V3, scene: &Scene) -> Fx {
    let look = Input::aimed(0, (yaw.raw() as u32 & 0xFFFF) as u16);
    let eye = crate::camera::eye_under(pos, look, aloft, Fx::ZERO, Default::default(), scene.arena);
    let to = at.sub(eye);
    let want = crate::math::atan2_turns(to.z, to.x);
    crate::math::wrap_turns(want.sub(yaw)).abs()
}

/// [`in_view`] from an eye and a look direction already known -- a look the
/// creature glanced some frames ago, from where the fighter stood then.
pub fn in_view_of(eye: V3, look: V3, at: V3, half_angle: Fx, scene: &Scene) -> bool {
    let to = at.sub(eye);
    if crate::math::wide_len(to).raw() <= 0 {
        return true;
    }
    let along = crate::math::wide_normalized(to).dot(look);
    along.raw() >= cos_turns(half_angle).raw() && sight_clear(eye, at, scene)
}

/// One line of [`clear_between`], against the terrain and the structures on it.
///
/// The ground plane is not consulted: every surface a body can stand on is at
/// or above it, so the floor is never *between* two of them.
fn nothing_between(a: V3, b: V3, scene: &Scene) -> bool {
    let span = b.sub(a);
    let reach = crate::math::wide_len(span);
    if reach.raw() <= 0 {
        return true;
    }
    let dir = crate::math::wide_normalized(span);
    if !solids_clear(a, b, dir, reach, scene.arena) {
        return false;
    }
    // Short of the far end, so a line that arrives exactly on the surface the
    // other body is standing on has not been stopped by it.
    let stopped = |hit: Option<Fx>| hit.is_some_and(|d| d.raw() < reach.raw());
    for stone in scene.stones.iter().flatten() {
        if stopped(crate::math::ray_hits_cylinder(
            a,
            dir,
            stone.at,
            stone.radius(),
            stone.standing_height(),
        )) {
            return false;
        }
    }
    land_clear(a, dir, reach, scene.arena)
}

/// The terrain's half of [`nothing_between`]: the ground's solids and the
/// rise of the land, with no structures and no bodies on it. What a body
/// that is not in a fight -- a bred creature stepped by `breed::actor` on a
/// [`Terrain`] and nothing else -- asks of a line.
fn terrain_between(a: V3, b: V3, terrain: &Terrain) -> bool {
    let span = b.sub(a);
    let reach = crate::math::wide_len(span);
    if reach.raw() <= 0 {
        return true;
    }
    let dir = crate::math::wide_normalized(span);
    solids_clear(a, b, dir, reach, terrain) && land_clear(a, dir, reach, terrain)
}

/// Does a line of `reach` along `dir` from `a` stop short of every solid
/// near it? Wide: a line across the valley is longer than 16.16 can square,
/// and below a hundred metres these are `len` and `normalized` exactly.
fn solids_clear(a: V3, b: V3, dir: V3, reach: Fx, terrain: &Terrain) -> bool {
    // Coarse first: the tiles along a line hold every tree beside it, and a
    // conic or a turn is asked only of those whose box the line's box meets.
    let (lo, hi) = crate::math::segment_box(a, b, SIGHT_SKIN);
    // A long line is asked for a length at a time. One query round the whole
    // of it covers more tiles than the atlas will walk, and it hands back
    // every box on the map. Which lengths a box turns up in does not matter:
    // the answer is only whether any stops the line.
    let mut start = Fx::ZERO;
    loop {
        let length = reach.sub(start).min(SIGHT_LENGTH);
        let from = a.add(dir.scale(start));
        for solid in terrain.along(from, dir, length, Fx::ONE) {
            if !crate::math::solid_in_box(&solid, lo, hi) {
                continue;
            }
            if crate::math::ray_hits_solid(a, dir, &solid, Fx::ZERO)
                .is_some_and(|d| d.raw() < reach.raw())
            {
                return false;
            }
        }
        start = start.add(length);
        if start.raw() >= reach.raw() {
            return true;
        }
    }
}

/// How much of a sight line [`solids_clear`] asks the ground about at once.
const SIGHT_LENGTH: Fx = Fx::from_int(64);

/// **[`sight_clear`] on the terrain alone**: nothing solid between them, the
/// land does not rise between them, no floor hazard that blocks sight. The
/// question a bred creature asks from its head with no fight about it
/// (`breed::place::Place::clear`, generator B1): the same lines the scene's
/// version asks, minus the structures and the bodies a scene carries.
pub fn terrain_sight(a: V3, b: V3, terrain: &Terrain) -> bool {
    terrain_between(a, b, terrain)
        && !terrain
            .floor
            .sight_blockers()
            .any(|h| crate::math::segment_meets_column(a, b, h.a, h.radius, h.height))
}

/// **Is the line over the land all the way?** The floor is never a thing
/// between two bodies standing on it, but a rise of land is: from the Lip
/// the basin below is hidden by the edge. The line is sampled every
/// [`LAND_STEP`] metres (wider on a very long line, so never more than
/// [`LAND_SAMPLES`] looks), and stopped where it runs under the land's height
/// by more than the skin; the first and last metre are the bodies' own
/// footing and are not asked.
fn land_clear(a: V3, dir: V3, reach: Fx, terrain: &Terrain) -> bool {
    let step = Fx::from_int(LAND_STEP).max(Fx::from_raw(reach.raw() / LAND_SAMPLES));
    let end = reach.sub(Fx::ONE);
    let mut d = Fx::ONE;
    while d.raw() < end.raw() {
        let p = a.add(dir.scale(d));
        if p.y.raw() < terrain.relief_at(p).raw() - LAND_SKIN.raw() {
            return false;
        }
        d = d.add(step);
    }
    true
}

/// How far past a line's ends its box is grown for the coarse test: the
/// normalised direction is a hair short or long of the segment it came from.
const SIGHT_SKIN: Fx = Fx::from_raw(65536 / 4);

/// Metres between looks along a line over the land.
const LAND_STEP: i32 = 4;
/// The most looks one line takes.
const LAND_SAMPLES: i32 = 64;
/// How far under the land a line may run before it is stopped: a body's feet
/// are in the ground by a skin.
const LAND_SKIN: Fx = Fx::from_raw(65536 / 4);

/// Where the class mechanic is standing.
///
/// One move works this way -- the Reaver's Guillotine lotus, whose blades erupt
/// at the shadow (and, with the shadow at her heel, [`lotus_path`] throws it). The player *did* aim it, with the crosshair, when they placed
/// the shadow; throwing the move only cashes that in. Re-aiming it here would
/// quietly delete the reason shadow placement is a decision.
///
/// Falls back to the caster's own feet when the mechanic is nowhere, which the
/// move table's `needs_mechanic` should already have prevented.
pub fn mechanic_path(from: V3, mechanic: &Mechanic) -> Path {
    Path {
        from,
        to: mechanic.placed().unwrap_or(from),
    }
}

/// **The lotus thrown** (2026-12-16, `R12` of the promise card: "I want the q
/// and e to do something"): the Guillotine where the shadow is standing if it
/// is out, and **where the crosshair is** if it is at her heel -- the shadow
/// is flung to that spot as the blades come out, so `Q` is a send and a flower
/// in one press. With the shadow at her heel the lotus was a ring round her
/// own feet, which nobody who is fighting from three metres is standing in:
/// pressed at the sparring bot from two to eight metres it landed one time in
/// three. The spot is [`grounded_path`]'s, so a stone under the crosshair
/// still never moves where it goes, and the flight to it is the send's own
/// (`shadow::order`, `walk_toward`).
pub fn lotus_path(from: V3, who: usize, look: Input, throw: Fx, scene: &Scene) -> Path {
    let mechanic = &scene.players[who].mechanic;
    let out = match mechanic {
        Mechanic::Shadow(shadow) => shadow.is_out(),
        _ => true,
    };
    if out {
        mechanic_path(from, mechanic)
    } else {
        Path {
            from,
            to: grounded_path(who, look, throw, scene).to,
        }
    }
}

/// A crack racing through the ground: from `from` -- the stone the
/// Elementalist held churning, or her own feet if there is none -- **flat,
/// toward the spot on the ground under the crosshair**, for `reach`. The Air
/// ball is sent along the same line from where it was raised; only the
/// direction is read for it, since its hold buys size.
///
/// The fifth line of effect, and the argument for it being one is the same as
/// for the fourth. The place it starts was aimed already, with the crosshair,
/// when the stone was raised; what is being chosen now is a direction and a
/// distance, and the distance is the hold's. The direction is the line from
/// the stone through the crosshair's spot on the ground -- the same spot
/// [`grounded_path`] would place something on -- so the crack runs along the
/// line the player can see between the two, past the spot or short of it as
/// the hold decides. It used to be the yaw of her look, which pointed it
/// parallel to the crosshair rather than at it: from a stone off to one side,
/// the crack ran past what the reticle sat on by the stone's whole offset --
/// the mistake this file exists to prevent, made from a stone rather than a
/// chest. Changed 2026-10-08, from play.
///
/// The spot is asked for at a range that covers everywhere the crack could
/// end -- the stone's distance from her, plus `reach` -- so a crosshair on
/// the far end of the crack's run is on the floor rather than out on the
/// range sphere. Only the spot's direction from the stone is read: a crack
/// through the ground has no pitch to be given, and the distance is the
/// hold's, never how far away she happened to be looking. A crosshair on the
/// stone's own spot names no direction, and there it keeps the yaw of her
/// look. What it meets along the way is `first_along`'s question, asked by
/// the move when the crack comes out.
pub fn racing_path(from: V3, who: usize, look: Input, reach: Fx, scene: &Scene) -> Path {
    let caster = scene.players[who].pos;
    let range = from.sub(caster).flat_len().add(reach);
    let spot = grounded_path(who, look, range, scene).to;
    let toward = V3::new(spot.x.sub(from.x), Fx::ZERO, spot.z.sub(from.z)).normalized();
    let dir = if toward == V3::ZERO {
        V3::from_turns(look.aim_turns())
    } else {
        toward
    };
    Path {
        from,
        to: from.add(dir.scale(reach)),
    }
}

/// Where a move plants something **in front of the body**, on the floor.
///
/// Not a fifth line of effect, and it is worth being exact about why. The four
/// above answer *where does this ability go*, and a move declares which of them
/// it uses. This answers a narrower question that one move asks in addition to
/// its own line of effect: the Elementalist's Landfall is a [`Kind::Swing`] --
/// a body arriving, its volume on the floor at her own feet -- and the slab of
/// rock it drives up is a second thing, put down a fixed distance in front of
/// her rather than anywhere the crosshair chose. She is landing, not aiming.
///
/// It is here rather than beside the move for the reason [`pointing_at`] and
/// [`clear_between`] are: it decides where something in the world ends up, and
/// the alternative is a facing, a distance and a floor query written next to
/// the ability, which is exactly the shape of the mistake this file exists to
/// prevent. The facing is used **flat**: a plunge that put its stone nearer
/// because she happened to be looking down would be aiming after all.
///
/// [`settle`] does the last step, so the stone comes up on top of whatever is
/// under that spot -- another stone included -- rather than inside it.
///
/// **Never off a ledge** (2026-10-09, from play): a slab ahead of her past an
/// edge comes back toward her to the footing at her own level
/// ([`kept_up`]); with none between, there is no slab. Nobody aimed it, so
/// it does not go down there.
pub fn planted_ahead(
    pos: V3,
    facing: V3,
    ahead: Fx,
    stones: &Field,
    arena: &Terrain,
) -> Option<V3> {
    let flat = V3::new(facing.x, Fx::ZERO, facing.z).normalized();
    kept_up(
        pos,
        settle(pos.add(flat.scale(ahead)), stones, arena),
        stones,
        arena,
    )
}

/// **Where the Bear's paw comes down** (the Champion's ability): on the line
/// of his swing, `reach` out. Standing, that is the floor ahead of him along
/// his flat facing (or the footing at his own height nearest it, past an
/// edge); off the ground it is along the look, as his air hammer is, and no
/// lower than what is under it. `rests` is how far over the floor the paw's
/// middle stops. Not a sixth line of effect: the move is a swing, and this is
/// the second, further thing the swing puts in the world.
pub fn bear_lands(
    pos: V3,
    facing: V3,
    look: V3,
    grounded: bool,
    reach: Fx,
    rests: Fx,
    arena: &Terrain,
) -> V3 {
    let flat = V3::new(facing.x, Fx::ZERO, facing.z).normalized();
    let out = if grounded {
        pos.add(flat.scale(reach))
    } else {
        origin(pos).add(look.scale(reach))
    };
    let from = V3::new(out.x, out.y.max(origin(pos).y), out.z);
    let floor = arena.floor_below(from).add(rests);
    let y = if grounded { floor } else { out.y.max(floor) };
    V3::new(out.x, y, out.z)
}

/// **How far along a line from `from` it meets the floor**, of whichever land
/// the line is over at each point of it, within `reach`.
pub fn floor_on_line(from: V3, dir: V3, reach: Fx, terrain: &Terrain) -> Option<Fx> {
    floor_hit(from, dir, terrain, reach)
}

/// **How far along a path it meets the floor**, if it does within the path:
/// the open ground under it, which [`first_along`] does not count as
/// something a thing runs into. What the Dual mage's Flare asks so a burst
/// aimed at the floor finds it -- and kicks her off it.
pub fn floor_along(path: Path, scene: &Scene) -> Option<Fx> {
    let span = path.to.sub(path.from).len();
    floor_hit(path.from, path.dir(), scene.arena, span)
}

/// **Where the Dual mage's Phase puts her**: along `dir` -- the crosshair's
/// line, as `crate::aim` solved it -- from the middle of her body, for
/// `travel`, stopped a body short of the first wall, platform or stone it
/// would meet; and her feet half a body under that, never below what is
/// under them. A blink rather than a dash, so nothing on the way is hit and
/// nothing stops it but the world. The same question [`blink_to`] answers
/// along the floor, asked along a look. See
/// `docs/design/exploration/0010_dual_mage_spells.md`.
pub fn phase_to(who: usize, dir: V3, travel: Fx, scene: &Scene) -> V3 {
    let feet = scene.players[who].pos;
    let half = t::body_height().mul(Fx::ratio(1, 2));
    let mid = V3::new(feet.x, feet.y.add(half), feet.z);
    let path = Path {
        from: mid,
        to: mid.add(dir.scale(travel)),
    };
    let short = t::body_radius().add(t::body_radius());
    let go = first_along(
        path,
        t::body_radius(),
        who as u8,
        scene,
        Targets::none().terrain().stones(),
    )
    .map_or(travel, |c| c.dist().sub(short).max(Fx::ZERO));
    let at = mid.add(dir.scale(go));
    let floor = settle(at, scene.stones, scene.arena).y;
    V3::new(at.x, at.y.sub(half).max(floor), at.z)
}

/// The body a step along `dir` goes to: the first on the line within `reach`,
/// or within `cursed_reach` if it is cursed. Asked by [`shadowstep_to`] and
/// [`lever_to`].
fn step_body(
    who: usize,
    dir: V3,
    reach: Fx,
    cursed_reach: Fx,
    pvp: bool,
    scene: &Scene,
) -> Option<Contact> {
    let feet = scene.players[who].pos;
    let half = t::body_height().mul(Fx::ratio(1, 2));
    let mid = V3::new(feet.x, feet.y.add(half), feet.z);
    let far = reach.max(cursed_reach);
    let path = Path {
        from: mid,
        to: mid.add(dir.scale(far)),
    };
    let met = first_along(
        path,
        t::body_radius(),
        who as u8,
        scene,
        Targets::none()
            .fighters(pvp)
            .quarry(true)
            .terrain()
            .stones(),
    );
    // **A creature is found the way a thrown thing finds it**: a probe carried
    // along the line, asking the animal which part it is in
    // (`Monster::part_struck`) -- the test every bolt and blade is put to.
    // The line's own first box, grown by a body, can be a flank under the
    // line while the crosshair is on the sac above it; the probe is what
    // reaches the part she pointed at.
    let met = match (met, column_meets_quarry(path, far, scene)) {
        (Some(c), Some((slot, part, dist)))
            if dist.raw() <= c.dist().raw() || matches!(c, Contact::Quarry { .. }) =>
        {
            Some(Contact::Quarry { slot, part, dist })
        }
        (None, Some((slot, part, dist))) => Some(Contact::Quarry { slot, part, dist }),
        (Some(Contact::Quarry { .. }), None) => None,
        (c, _) => c,
    };
    let cursed = |c: Contact| match c {
        Contact::Fighter { index, .. } => {
            crate::dual::stacks(scene.players[index.min(MAX_PLAYERS - 1)].curse) > 0
        }
        Contact::Quarry { slot, .. } => scene
            .quarry
            .get(slot)
            .copied()
            .flatten()
            .is_some_and(|m| crate::dual::stacks(m.curse) > 0),
        _ => false,
    };
    met.filter(|c| {
        matches!(
            c,
            Contact::Fighter { .. }
                | Contact::Quarry { .. }
                | Contact::Critter { .. }
                | Contact::Bred { .. }
        ) && (c.dist().raw() <= reach.raw() || (cursed(*c) && c.dist().raw() <= cursed_reach.raw()))
    })
}

/// Where a Shadowstep takes her, and the body it took her to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shadowstep {
    /// Her feet, where she arrives.
    pub to: V3,
    /// The middle of the body she arrived behind -- where the lash she
    /// arrives in lands -- or `None` if the line had nobody on it.
    pub struck: Option<V3>,
}

/// **Where the Dual mage's Shadowstep puts her** (2026-10-12): along `dir` --
/// the crosshair's line, as this module solved it -- from the middle of her
/// body, to the **first body on it**, and `behind` past it -- or, a creature
/// being as big as it is, up against the part the line met. A body is found as
/// far as `reach`, or as far as `cursed_reach` if it carries a curse: a cursed
/// body is a door. Behind it, she travels as Phase does, stopped a body short
/// of the first wall. With nobody on the line, or a wall before anybody, she
/// still goes, `bare` along it, as Phase would. Bodies are fighters when
/// `pvp`, and the creatures and the critters. See
/// `docs/design/exploration/0015_dual_mage_spellbook.md`.
#[allow(clippy::too_many_arguments)]
pub fn shadowstep_to(
    who: usize,
    dir: V3,
    reach: Fx,
    cursed_reach: Fx,
    bare: Fx,
    behind: Fx,
    pvp: bool,
    scene: &Scene,
) -> Shadowstep {
    let feet = scene.players[who].pos;
    let half = t::body_height().mul(Fx::ratio(1, 2));
    let mid = V3::new(feet.x, feet.y.add(half), feet.z);
    let body = step_body(who, dir, reach, cursed_reach, pvp, scene);
    // Behind a fighter or a critter; against a creature, whose far side may
    // be ten metres off, right up to the part the line met.
    let past = |c: Contact| match c {
        Contact::Quarry { .. } => c
            .dist()
            .sub(t::body_radius().add(t::body_radius()))
            .max(Fx::ZERO),
        _ => c.dist().add(behind),
    };
    // Where the lash she arrives in lands: the body's middle on the line --
    // and for a creature the foot of the column that found it, since that is
    // the volume a burst is tested with against a creature's parts.
    let struck = |c: Contact| {
        let on = mid.add(dir.scale(c.dist()));
        match c {
            Contact::Quarry { .. } => V3::new(on.x, on.y.sub(half), on.z),
            _ => on,
        }
    };
    match body {
        Some(c) => Shadowstep {
            to: phase_to(who, dir, past(c), scene),
            struck: Some(struck(c)),
        },
        None => Shadowstep {
            to: phase_to(who, dir, bare, scene),
            struck: None,
        },
    }
}

/// What the Lever went to, and so what her hold on it follows
/// (`state::World::run_the_lever`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeverHold {
    /// A small body or a creature. Where she stood up stays where it is.
    Ground,
    /// Nobody: the blade is in nothing.
    Nobody,
    /// A fighter: she stays on them as they move.
    Fighter(usize),
    /// A plate of the quarry's tail: she rides it.
    Plate(usize),
}

impl LeverHold {
    /// Kept in the effect's `banked`, so the snapshot carries no new byte.
    pub const fn code(self) -> i32 {
        match self {
            LeverHold::Ground => 0,
            LeverHold::Nobody => i32::MIN,
            LeverHold::Fighter(i) => -1 - i as i32,
            LeverHold::Plate(n) => 1 + n as i32,
        }
    }

    pub const fn from_code(code: i32) -> LeverHold {
        match code {
            0 => LeverHold::Ground,
            i32::MIN => LeverHold::Nobody,
            c if c < 0 => LeverHold::Fighter((-1 - c) as usize),
            c => LeverHold::Plate((c - 1) as usize),
        }
    }
}

/// Where the Reaver's Lever goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lever {
    /// Her feet while the blade is in.
    pub perch: V3,
    /// Where the blade goes in.
    pub blade: V3,
    pub hold: LeverHold,
}

/// **Where the Reaver's Lever goes** (her ability, `moves::reaver::LEVER`):
/// along the line from the middle of her body to the crosshair's point, to
/// the first body on it -- the Shadowstep's own question -- and up **on** it:
///
/// - the quarry's tail, the plate that was met, or a cracked one within
///   `tuning::lever_seek` of there: on top of it while it lies, and hung
///   against its side while it stands;
/// - a fighter: against them, on her side;
/// - a creature or a small body: against the point the line met;
/// - nobody: across to the crosshair's point, `tuning::lever_bare` at most,
///   and the blade goes in just ahead of her.
///
/// Where her feet come down is always somewhere she could be: in the place,
/// over no pit, with nothing solid between ([`lever_footing`]).
pub fn lever_to(who: usize, aimed: Path, pvp: bool, scene: &Scene) -> Lever {
    let feet = scene.players[who].pos;
    let half = t::body_height().mul(Fx::ratio(1, 2));
    let mid = V3::new(feet.x, feet.y.add(half), feet.z);
    let way = aimed.to.sub(mid);
    let dir = way.normalized();
    let flat = {
        let f = V3::new(dir.x, Fx::ZERO, dir.z);
        if f.flat_len().raw() <= 0 {
            V3::new(
                scene.players[who].facing.x,
                Fx::ZERO,
                scene.players[who].facing.z,
            )
            .normalized()
        } else {
            f.normalized()
        }
    };
    let class = scene.players[who].class;
    let full = crate::moves::get(class, crate::moves::reaver::LEVER).reach;
    let met = step_body(who, dir, full, full, pvp, scene);
    if met.is_none()
        && let Some(blade) = over_the_line(mid, dir, full, scene)
    {
        return Lever {
            perch: lever_against(feet, blade, flat, scene),
            blade,
            hold: LeverHold::Ground,
        };
    }
    let Some(met) = met else {
        let go = way.len().min(t::lever_bare());
        let at = phase_to(who, dir, go, scene);
        let mut perch = lever_footing(feet, at, scene);
        // Not where somebody already stands (a friend, or anyone in a place
        // with no fighting): two bodies in one spot push each other apart, and
        // on a narrow top that was off it. Short of them, on her side.
        let wide = t::body_radius().add(t::body_radius());
        let there = scene.players.iter().enumerate().find(|(i, p)| {
            *i != who
                && p.health > 0
                && p.pos.sub(perch).flat_len().raw() < wide.raw()
                && p.pos.y.sub(perch.y).abs().raw() < t::body_height().raw()
        });
        if let Some((_, them)) = there {
            let short = them.pos.sub(flat.scale(wide));
            perch = lever_footing(feet, V3::new(short.x, perch.y, short.z), scene);
        }
        let ahead = perch.add(flat.scale(t::lever_close()));
        return Lever {
            perch,
            blade: V3::new(ahead.x, perch.y.add(half.mul(Fx::ratio(1, 2))), ahead.z),
            hold: LeverHold::Nobody,
        };
    };
    let on = mid.add(dir.scale(met.dist()));
    match met {
        Contact::Fighter { index, .. } => {
            let index = index.min(MAX_PLAYERS - 1);
            let (perch, blade) = lever_on_fighter(feet, index, scene);
            Lever {
                perch,
                blade,
                hold: LeverHold::Fighter(index),
            }
        }
        Contact::Bred { slot, .. }
            if scene
                .bred
                .pool
                .is_some_and(|p| crate::breed::quarry::is(&p.live[slot])) =>
        {
            let n = lever_plate(scene, slot, on);
            let (perch, blade) = lever_on_plate(feet, n, scene).unwrap_or((feet, on));
            Lever {
                perch,
                blade,
                hold: LeverHold::Plate(n),
            }
        }
        _ => {
            // A critter's middle; anything bigger, the point the line met.
            let blade = match met {
                Contact::Critter { index, .. } => {
                    let body = scene.critters[index].body(scene.critters.sp());
                    V3::new(
                        body.foot.x,
                        body.foot.y.add(body.height.mul(t::lever_high())),
                        body.foot.z,
                    )
                }
                _ => on,
            };
            Lever {
                perch: lever_against(feet, blade, flat, scene),
                blade,
                hold: LeverHold::Ground,
            }
        }
    }
}

/// **A creature standing over the line**: a level line at a man's middle
/// goes under a tall creature's belly, with the crosshair on its flank and the
/// floor behind it. The first point along the line with a part of one over it,
/// and how high that part begins: where the blade goes.
fn over_the_line(mid: V3, dir: V3, reach: Fx, scene: &Scene) -> Option<V3> {
    let step = t::body_radius();
    let mut along = Fx::ZERO;
    while along.raw() <= reach.raw() {
        let at = mid.add(dir.scale(along));
        for k in 0..16 {
            let high = V3::new(at.x, at.y.add(step.mul(Fx::from_int(k))), at.z);
            for beast in scene.quarry.iter().flatten() {
                if beast.alive() && beast.part_struck(high, step, step).is_some() {
                    return Some(high);
                }
            }
        }
        along = along.add(step);
    }
    None
}

/// **The Lever's hold on a fighter** this frame: her feet and the blade.
pub fn lever_on_fighter(from: V3, index: usize, scene: &Scene) -> (V3, V3) {
    let them = &scene.players[index];
    let to = V3::new(them.pos.x.sub(from.x), Fx::ZERO, them.pos.z.sub(from.z));
    let flat = if to.flat_len().raw() <= 0 {
        V3::new(them.facing.x, Fx::ZERO, them.facing.z)
            .normalized()
            .scale(Fx::ONE.neg())
    } else {
        to.normalized()
    };
    let at = them.pos.sub(flat.scale(t::lever_close()));
    // Stood at the lip of something, there is no floor on her side of them:
    // she stands where they do, which is somewhere a body can.
    let none = Default::default();
    let lip = them.grounded
        && them.pos.y.sub(settle(at, &none, scene.arena).y).raw() > t::step_over().raw();
    let blade = them.pos.add(V3::new(
        Fx::ZERO,
        them.hurt_height().mul(t::lever_high()),
        Fx::ZERO,
    ));
    let feet = if lip {
        them.pos
    } else {
        lever_footing(from, at, scene)
    };
    (feet, blade)
}

/// **The Lever's hold on plate `n` of the quarry's tail** this frame: her
/// feet and the blade. `from` is where she was cast from: the side she stays
/// on. `None` with no tail there.
pub fn lever_on_plate(from: V3, n: usize, scene: &Scene) -> Option<(V3, V3)> {
    let pool = scene.bred.pool?;
    let l = pool.live.iter().find(|l| crate::breed::quarry::is(l))?;
    let (face, up) = crate::breed::quarry::plate_face(l, n);
    let to = V3::new(face.x.sub(from.x), Fx::ZERO, face.z.sub(from.z));
    let flat = if to.flat_len().raw() <= 0 {
        V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
    } else {
        to.normalized()
    };
    let close = t::lever_close();
    // Lying: on its back, the blade down into the plate ahead of her.
    if up.y.raw() >= Fx::ratio(1, 2).raw() {
        let at = face.sub(flat.scale(close.mul(Fx::ratio(1, 2))));
        let at = lever_footing(from, at, scene);
        let blade = face.add(flat.scale(close.mul(Fx::ratio(1, 2))));
        return Some((at, blade));
    }
    // Standing: hung against the side of it, the blade in at her chest.
    let at = face.sub(flat.scale(close));
    let at = V3::new(at.x, at.y.sub(t::body_height().mul(Fx::ratio(1, 2))), at.z);
    Some((lever_footing(from, at, scene), face))
}

/// Which plate of the tail she goes to, having met it at `at`: a cracked one
/// near there, for the crack is what the blade is for; else the one met.
fn lever_plate(scene: &Scene, slot: usize, at: V3) -> usize {
    use crate::breed::quarry;
    let Some(pool) = scene.bred.pool else {
        return 0;
    };
    let l = &pool.live[slot];
    let tail = quarry::Tail::of(l);
    let met = quarry::piece_at(l, at);
    let mut best: Option<(Fx, usize)> = None;
    for (n, piece) in quarry::pieces(l).iter().enumerate() {
        let d = crate::math::wide_len(piece.at.sub(at));
        if tail.plate(n) == quarry::Plate::Cracked
            && d.raw() <= t::lever_seek().raw()
            && best.is_none_or(|(b, _)| d.raw() < b.raw())
        {
            best = Some((d, n));
        }
    }
    best.map_or(met, |(_, n)| n)
}

/// Her feet against a body met at `blade`: `tuning::lever_close` short of it
/// on her side, on the floor, or hung under it if it is high.
fn lever_against(from: V3, blade: V3, flat: V3, scene: &Scene) -> V3 {
    let at = blade.sub(flat.scale(t::lever_close()));
    let hung = at.y.sub(t::body_height().mul(t::lever_high()));
    let floor = scene.arena.ground_under(at);
    lever_footing(from, V3::new(at.x, hung.max(floor), at.z), scene)
}

/// **Where she may be**, of the places from `at` back toward `from`: in the
/// place's bounds, with nothing solid between `from` and it, no lower than
/// what is under it, clear of every wall, and over footing she could stand on
/// -- no pit, no land too steep. `from` itself when none of the way there will
/// do.
pub fn lever_footing(from: V3, at: V3, scene: &Scene) -> V3 {
    let at = within_bounds(from, at, scene);
    let half = V3::new(Fx::ZERO, t::body_height().mul(Fx::ratio(1, 2)), Fx::ZERO);
    let none = Default::default();
    let step = Fx::from_raw(t::body_radius().raw());
    let way = at.sub(from);
    let long = way.len();
    let dir = way.normalized();
    // Nothing on the way is taken that is a drop below both ends.
    let lowest = from.y.min(at.y).sub(t::placement_drop());
    let mut along = long;
    loop {
        let p = from.add(dir.scale(along));
        let under = settle(p, &none, scene.arena);
        let feet = V3::new(p.x, p.y.max(under.y), p.z);
        if standable(under, scene.arena)
            && under.y.raw() >= lowest.raw()
            && scene.arena.footing_at(under) == crate::arena::Footing::Walk
            && nothing_between(from.add(half), feet.add(half), scene)
            && lever_clear(feet, scene)
        {
            return feet;
        }
        if along.raw() <= 0 {
            return from;
        }
        along = along.sub(step).max(Fx::ZERO);
    }
}

/// **Does her hold follow** from `was` to `now`? Not down a drop: a fighter
/// knocked off a lip goes without her.
pub fn lever_follows(was: V3, now: V3, scene: &Scene) -> bool {
    let none = Default::default();
    let floor = |p: V3| settle(p, &none, scene.arena).y;
    floor(now).raw() >= floor(was).sub(t::placement_drop()).raw()
}

/// Would a body with its feet at `feet` be clear of every wall? Asked of the
/// geometry the way a step is: it must not be pushed aside.
fn lever_clear(feet: V3, scene: &Scene) -> bool {
    let pushed = scene.arena.resolve(feet, V3::ZERO, false).pos;
    let off = V3::new(pushed.x.sub(feet.x), Fx::ZERO, pushed.z.sub(feet.z));
    off.flat_len().raw() <= crate::arena::SKIN.raw()
}

/// **Where she steps back to** as she leaves the blow: `tuning::lever_off`
/// off the body on the side she came from, on the floor there -- or as much of
/// that as keeps her from going down a drop: no more than
/// `tuning::placement_drop` below both where she came from and where she
/// stood.
pub fn lever_off(from: V3, perch: V3, scene: &Scene) -> V3 {
    let to = V3::new(perch.x.sub(from.x), Fx::ZERO, perch.z.sub(from.z));
    let dir = to.normalized();
    let none = Default::default();
    let lowest = from.y.min(perch.y).sub(t::placement_drop());
    let step = t::body_radius();
    let mut back = t::lever_off().min(to.flat_len());
    loop {
        let at = perch.sub(dir.scale(back));
        let floor = settle(at, &none, scene.arena).y;
        let there = lever_footing(from, V3::new(at.x, floor, at.z), scene);
        if settle(there, &none, scene.arena).y.raw() >= lowest.raw() {
            return there;
        }
        if back.raw() <= 0 {
            return perch;
        }
        back = back.sub(step).max(Fx::ZERO);
    }
}

/// The first creature part a thin probe carried along `path` is in, out to
/// `far`: which creature, which part, and how far along. The probe is centred
/// on the line.
fn column_meets_quarry(path: Path, far: Fx, scene: &Scene) -> Option<(usize, usize, Fx)> {
    let dir = path.dir();
    // Thin, and short: a probe of the line itself rather than of a whole body
    // carried along it, because the crosshair is a point -- a sac on a
    // spider's back is behind her flank from below by less than a body's
    // width.
    let width = t::shadowstep_probe();
    let step = width;
    let half = width.add(width);
    let mut along = Fx::ZERO;
    while along.raw() <= far.raw() {
        let at = path.from.add(dir.scale(along));
        let foot = V3::new(at.x, at.y.sub(half), at.z);
        for (slot, beast) in scene.quarry.iter().enumerate() {
            let Some(beast) = beast.filter(|b| b.alive()) else {
                continue;
            };
            if let Some(part) = beast.part_struck(foot, width, half.add(half)) {
                return Some((slot, part, along));
            }
        }
        along = along.add(step);
    }
    None
}

/// **Where a thing that nobody pointed down at lands**: `to`, a point already
/// settled on what it stands on, if that is no more than
/// `tuning::placement_drop` below the footing under `from`; otherwise the
/// first point that is, scanning back along the floor toward `from` -- and a
/// body's width further onto it, if that is still the same top, so what comes
/// up there is on the ledge rather than balanced on its lip. `None` when
/// there is no such point between the two.
///
/// What it is for (2026-10-09, from play): a Raise clicked out past an edge,
/// a crack held across one, a Landfall near one, all put their stone on the
/// floor far below -- in a course's void, often -- and none of them had been
/// pointed there. A crosshair on that floor still is (`grounded_path`'s
/// ground case), and is not asked this. Structures count as footing exactly
/// as `stones` says: the placements pass the field with hers taken off it.
pub fn kept_up(from: V3, to: V3, stones: &Field, arena: &Terrain) -> Option<V3> {
    let level = settle(from, stones, arena).y;
    let lowest = level.sub(t::placement_drop());
    if to.y.raw() >= lowest.raw() {
        return Some(to);
    }
    let back = V3::new(from.x.sub(to.x), Fx::ZERO, from.z.sub(to.z));
    let span = back.flat_len();
    if span.raw() <= 0 {
        return None;
    }
    let dir = back.scale(Fx::ONE.div(span));
    // Asked from her own height: from the floor below, a ledge over it is a
    // ceiling, not footing.
    let up_here = V3::new(to.x, level, to.z);
    // Half a body at a time, as `footing_toward` scans.
    let step = Fx::from_raw(t::body_radius().raw() / 2);
    let mut along = step;
    while along.raw() <= span.raw() {
        let at = settle(up_here.add(dir.scale(along)), stones, arena);
        if at.y.raw() >= lowest.raw() {
            let further = along.add(t::body_radius()).min(span);
            let onto = settle(up_here.add(dir.scale(further)), stones, arena);
            return Some(if onto.y == at.y { onto } else { at });
        }
        along = along.add(step);
    }
    None
}

/// **A crack along the floor stops at an edge**: `path` cut short where the
/// floor under it first falls more than `tuning::placement_drop` below the
/// floor it started on. Fissure's, held from a stone up top: the crack runs
/// along the ground it was raised on to the lip (2026-10-09, from play), and
/// since 2026-10-21 the stone it carries is let go there at its speed and
/// goes over (`state::World::step_the_surge`).
/// The direction is untouched; only the length is.
pub fn kept_along(path: Path, scene: &Scene) -> Path {
    let open = past_structures(scene);
    let (stones, arena) = (&open, scene.arena);
    let level = settle(path.from, stones, arena).y;
    let lowest = level.sub(t::placement_drop());
    let dir = V3::new(
        path.to.x.sub(path.from.x),
        Fx::ZERO,
        path.to.z.sub(path.from.z),
    );
    let span = dir.flat_len();
    if span.raw() <= 0 {
        return path;
    }
    let dir = dir.scale(Fx::ONE.div(span));
    let step = Fx::from_raw(t::body_radius().raw() / 2);
    let mut along = step;
    let mut kept = Fx::ZERO;
    let up_here = V3::new(path.from.x, level, path.from.z);
    while along.raw() <= span.raw() {
        let at = settle(up_here.add(dir.scale(along)), stones, arena);
        if at.y.raw() < lowest.raw() {
            return Path {
                from: path.from,
                to: path.from.add(dir.scale(kept)),
            };
        }
        kept = along;
        along = along.add(step);
    }
    path
}

/// Which way the Reaver's shadow, **out on the field**, throws its copy of
/// her swing: flat, at the nearest body inside `reach` -- or `None`, and it
/// keeps her yaw.
///
/// Not a fifth line of effect either. The copy is still a [`Kind::Swing`] and
/// keeps everything about hers but the yaw: the pitch she committed to, the
/// shape, the frames. What this answers is the one thing a copy thrown from
/// somewhere else cannot take from her -- which way is *forward* over there.
/// With her yaw, a copy six metres away was a quarter-damage arc pointed
/// wherever her shoulders happened to be, and landed only on somebody standing
/// at exactly her offset from it. See `docs/design/shadow-reaver-v2.md`.
///
/// "In reach" is the copied move's own reach from the shadow's feet to the
/// nearest edge of a body, plus `tuning::shadow_aim_slack`. A fighter counts
/// by the edge of their column; the creature by the nearest point of whichever
/// part of it is closest to the height the swing leaves at, so a shadow standing at a Ridgeback's flank cuts the
/// flank rather than turning to face the middle of the animal. The owner is
/// never a candidate, nor anybody already down, and `fighters` is false in a
/// hunt -- the copy cannot hurt a partner, so it does not turn to one.
///
/// Here rather than beside the shadow because it is a decision about where
/// something goes, and the alternative -- a yaw to the nearest body worked out
/// in `shadow.rs` -- is the thing this file exists to stop.
pub fn shadow_faces(
    from: V3,
    owner: usize,
    reach: Fx,
    fighters: bool,
    scene: &Scene,
) -> Option<V3> {
    if !t::shadow_aims() {
        return None;
    }
    let limit = reach.add(t::shadow_aim_slack());
    let mut best: Option<(V3, Fx)> = None;
    let mut consider = |at: V3, gap: Fx| {
        if gap.raw() <= limit.raw() && best.is_none_or(|(_, seen)| gap.raw() < seen.raw()) {
            best = Some((at, gap));
        }
    };
    for (i, body) in scene.players.iter().enumerate() {
        if !fighters || i == owner || body.health <= 0 {
            continue;
        }
        let gap = body.pos.sub(from).flat_len().sub(t::body_radius());
        consider(body.pos, gap);
    }
    // From the height the swing leaves at, and in three dimensions: a part
    // overhead is not in reach however close its footprint is.
    for beast in scene.quarry.iter().flatten().filter(|b| b.alive()) {
        let hub = origin(from);
        let at = beast.nearest_to(hub);
        consider(at, crate::math::big_len(at.sub(hub)));
    }
    let (at, _) = best?;
    let flat = V3::new(at.x.sub(from.x), Fx::ZERO, at.z.sub(from.z));
    if flat.flat_len().raw() <= 0 {
        return None;
    }
    Some(flat.normalized())
}

/// Her swing's line, **thrown from the shadow** at `at` and turned onto
/// `facing`.
///
/// The copy keeps her line: where along her body it leaves, how far it goes,
/// the pitch it goes at. Only two things change, which place it starts from
/// and which way is forward. Turned rather than recomputed, because the pitch
/// on her path is what she committed to when she threw the move, and a copy
/// that re-read the camera would be a second swing rather than a copy of hers.
///
/// With `facing` equal to her own this is a plain translation, which is what an
/// attending shadow gets -- it is at her heel copying her, not fighting on its
/// own.
pub fn copied_swing(path: Path, her_pos: V3, her_facing: V3, at: V3, facing: V3) -> Path {
    let turn = |p: V3| {
        let v = p.sub(her_pos);
        // Her frame: along her facing, and across it. Then the same two
        // amounts along the new facing and across that. No angles, so no
        // trigonometry and nothing to round differently on two machines.
        let across_hers = V3::new(her_facing.z.neg(), Fx::ZERO, her_facing.x);
        let across_new = V3::new(facing.z.neg(), Fx::ZERO, facing.x);
        let along = V3::new(v.x, Fx::ZERO, v.z).dot(her_facing);
        let side = V3::new(v.x, Fx::ZERO, v.z).dot(across_hers);
        let flat = facing.scale(along).add(across_new.scale(side));
        at.add(V3::new(flat.x, v.y, flat.z))
    };
    Path {
        from: turn(path.from),
        to: turn(path.to),
    }
}

// ---------------------------------------------------------------------------
// What a path runs into
// ---------------------------------------------------------------------------

/// Which kinds of thing a travelling ability can hit.
///
/// Stated per ability rather than assumed, because they genuinely differ: the
/// Elementalist's beam lights a fire pillar it passes through, and the bolt
/// that comes out of the pillar does not.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Targets {
    pub fighters: bool,
    pub stones: bool,
    pub fire: bool,
    pub quarry: bool,
    /// The arena itself -- walls, the sides and tops of platforms.
    ///
    /// **Off for every ability that existed before 2026-09-17**, and that is
    /// not an oversight being preserved: the crosshair's ray already stops on
    /// terrain ([`sight`]), so a shot is aimed at a point the geometry allows
    /// and asking a second time along its own path would only ever agree. What
    /// wants this is an ability asking *whether there is something to pull on*,
    /// which is a question about the anchor rather than about the flight -- the
    /// Blood mage's Grasp, and her blink looking for the wall it must not go
    /// through.
    pub terrain: bool,
    /// The arena again, met by the **centre** of the line rather than its
    /// girth: a wall stops the shot where the shot's own middle reaches it.
    ///
    /// For the Elementalist's two standing beams, which pass through bodies
    /// and act only on what she built (`bolt::targets`) -- so the only thing
    /// left to end one early is a solid wall, and a wall the camera's ray
    /// could see past while her hand could not. The centre rather than the
    /// girth because the line starts at her hand, and her hand beside a wall
    /// is already inside that wall grown by a beam's thickness: measured that
    /// way, a beam aimed away from the wall would stop where it started.
    pub walls: bool,
    /// **Fighters passed through**, one bit a seat: a caster's own side on a
    /// King of the Hill map (`World::allies`), whose shots go through
    /// each other as their blows do.
    pub spared: u8,
}

impl Targets {
    pub const fn none() -> Targets {
        Targets {
            spared: 0,
            fighters: false,
            stones: false,
            fire: false,
            quarry: false,
            terrain: false,
            walls: false,
        }
    }

    pub const fn walls(mut self) -> Targets {
        self.walls = true;
        self
    }

    pub const fn terrain(mut self) -> Targets {
        self.terrain = true;
        self
    }

    pub const fn fighters(mut self, yes: bool) -> Targets {
        self.fighters = yes;
        self
    }

    /// Pass through these seats ([`Targets::spared`]).
    pub const fn spare(mut self, seats: u8) -> Targets {
        self.spared = seats;
        self
    }

    pub const fn stones(mut self) -> Targets {
        self.stones = true;
        self
    }

    pub const fn fire(mut self) -> Targets {
        self.fire = true;
        self
    }

    pub const fn quarry(mut self, yes: bool) -> Targets {
        self.quarry = yes;
        self
    }
}

/// What a travelling ability meets, and how far along its path it sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Contact {
    Fighter {
        index: usize,
        dist: Fx,
    },
    Stone {
        index: usize,
        dist: Fx,
    },
    /// Which slot of the effects array, and where along the path.
    Fire {
        effect: usize,
        dist: Fx,
    },
    /// A part of a creature: which slot of `World::monsters`, which part.
    Quarry {
        slot: usize,
        part: usize,
        dist: Fx,
    },
    /// A wall, or the side or top of a platform. Only ever reported when
    /// [`Targets::terrain`] asked for it.
    Terrain {
        dist: Fx,
    },
    /// A small body: which slot of `World::critters`. Asked for by
    /// [`Targets::quarry`], with the creatures -- a critter is quarry.
    Critter {
        index: usize,
        dist: Fx,
    },
    /// One of the Underfall's bred creatures: which slot of `World::bred`.
    /// Asked for by [`Targets::quarry`], with the creatures.
    Bred {
        slot: usize,
        dist: Fx,
    },
}

impl Contact {
    pub fn dist(self) -> Fx {
        match self {
            Contact::Fighter { dist, .. }
            | Contact::Stone { dist, .. }
            | Contact::Fire { dist, .. }
            | Contact::Quarry { dist, .. }
            | Contact::Critter { dist, .. }
            | Contact::Bred { dist, .. }
            | Contact::Terrain { dist } => dist,
        }
    }

    /// Is this something a thrown rope could hold on to?
    ///
    /// Terrain, a structure and the creature are anchors; a fighter and a fire
    /// are not -- one of them moves and the other is not there. It is a
    /// question about the world rather than about the Blood mage, so it is
    /// answered here beside the enum rather than beside her ability.
    pub fn is_an_anchor(self) -> bool {
        matches!(
            self,
            Contact::Terrain { .. } | Contact::Stone { .. } | Contact::Quarry { .. }
        )
    }
}

/// The first thing a straight path runs into, or `None` if it reaches its end
/// clear.
///
/// Separate from [`sight`] and deliberately so: the camera's ray says *where
/// the player is pointing*, and this says *what is actually in the way of the
/// thing they threw*. The two lines are not the same line, and a body the
/// camera could not see is still a body the shot passes through.
///
/// `girth` is the travelling thing's own radius, added to whatever it is tested
/// against, so "do these two volumes touch" is one ray against one shape.
pub fn first_along(
    path: Path,
    girth: Fx,
    owner: u8,
    scene: &Scene,
    targets: Targets,
) -> Option<Contact> {
    let limit = path.length();
    let mut best: Option<Contact> = None;
    each_along(path, girth, owner, scene, targets, &mut |found: Contact| {
        if found.dist().raw() <= limit.raw()
            && best.is_none_or(|b| found.dist().raw() < b.dist().raw())
        {
            best = Some(found);
        }
    });
    best
}

/// **A line carried on past the point it was aimed at**, to `reach` from where
/// it leaves: the same direction, so the crosshair still picks the line, and
/// the whole of the move's range along it. For the Elementalist's two pushes,
/// which act on everything on their line ([`every_along`]): a line that ended
/// on the near stone the crosshair was on could never reach the one behind it.
pub fn through(path: Path, reach: Fx) -> Path {
    if path.length().raw() >= reach.raw() {
        return path;
    }
    Path {
        from: path.from,
        to: path.from.add(path.dir().scale(reach)),
    }
}

/// The most things [`every_along`] reports on one path.
pub const MAX_ALONG: usize = 24;

/// **Everything** a straight path runs into, nearest first, up to the first
/// wall -- [`first_along`]'s question asked without stopping at the answer.
///
/// For the Elementalist's two pushes (2026-10-18, from play): two stones one
/// behind the other made both useless, because the near one took the shot
/// meant for the far one and the far one stopped the near one's kick. Both
/// now act on every stone and every fire on their line at once. A thing met
/// twice -- a pillar's base and its column -- is reported once, where the
/// path first meets it. A wall ends the list and is its last entry.
pub fn every_along(
    path: Path,
    girth: Fx,
    owner: u8,
    scene: &Scene,
    targets: Targets,
) -> ([Option<Contact>; MAX_ALONG], usize) {
    let limit = path.length();
    let mut out: [Option<Contact>; MAX_ALONG] = [None; MAX_ALONG];
    let mut n = 0;
    each_along(path, girth, owner, scene, targets, &mut |found: Contact| {
        if found.dist().raw() > limit.raw() {
            return;
        }
        // The same thing met again keeps only its nearer meeting.
        for c in out[..n].iter_mut().flatten() {
            if same_thing(*c, found) {
                if found.dist().raw() < c.dist().raw() {
                    *c = found;
                }
                return;
            }
        }
        if n < MAX_ALONG {
            out[n] = Some(found);
            n += 1;
        }
    });
    // Nearest first: an insertion sort over a handful.
    for a in 1..n {
        let mut b = a;
        while b > 0 && dist_of(out[b]).raw() < dist_of(out[b - 1]).raw() {
            out.swap(b, b - 1);
            b -= 1;
        }
    }
    // Nothing past the first wall.
    if let Some(wall) = out[..n]
        .iter()
        .position(|c| matches!(c, Some(Contact::Terrain { .. })))
    {
        for c in out[wall + 1..n].iter_mut() {
            *c = None;
        }
        n = wall + 1;
    }
    (out, n)
}

fn dist_of(c: Option<Contact>) -> Fx {
    c.map_or(Fx::ZERO, Contact::dist)
}

/// Are these two meetings the same thing met twice?
fn same_thing(a: Contact, b: Contact) -> bool {
    match (a, b) {
        (Contact::Stone { index: x, .. }, Contact::Stone { index: y, .. })
        | (Contact::Fighter { index: x, .. }, Contact::Fighter { index: y, .. })
        | (Contact::Critter { index: x, .. }, Contact::Critter { index: y, .. })
        | (Contact::Bred { slot: x, .. }, Contact::Bred { slot: y, .. })
        | (Contact::Fire { effect: x, .. }, Contact::Fire { effect: y, .. }) => x == y,
        (
            Contact::Quarry {
                slot: x, part: px, ..
            },
            Contact::Quarry {
                slot: y, part: py, ..
            },
        ) => x == y && px == py,
        _ => false,
    }
}

/// **How far along a ray the dozen's creature in `slot` is first met**, `girth`
/// thick: a coarse sphere first, then the body's own balls at the pose it has
/// this frame (`breed::world::balls`) -- the same volumes a fighter's swing is
/// tested against, so a shot and a blow agree about where a creature is.
fn bred_along(scene: &Scene, slot: usize, from: V3, dir: V3, limit: Fx, girth: Fx) -> Option<Fx> {
    let pool = scene.bred.pool?;
    let l = &pool.live[slot];
    if !l.alive() {
        return None;
    }
    let bound = crate::breed::world::bound_at(l).add(girth);
    let at = crate::breed::world::stands(l);
    crate::math::ray_hits_capsule(from, dir, limit, at, at, bound)?;
    let mut balls = [(V3::ZERO, Fx::ZERO); crate::breed::world::MAX_BALLS];
    let n = crate::breed::world::balls_in(
        l,
        scene.bred.now,
        scene.bred.origin,
        scene.arena,
        &mut balls,
    );
    let mut nearest: Option<Fx> = None;
    for (c, r) in &balls[..n] {
        if let Some(dist) = crate::math::ray_hits_capsule(from, dir, limit, *c, *c, r.add(girth))
            && nearest.is_none_or(|b| dist.raw() < b.raw())
        {
            nearest = Some(dist);
        }
    }
    nearest
}

/// What [`first_along`] and [`every_along`] both walk: every meeting of the
/// path with what `targets` asks for, in no order, each handed to `keep`.
fn each_along(
    path: Path,
    girth: Fx,
    owner: u8,
    scene: &Scene,
    targets: Targets,
    keep: &mut dyn FnMut(Contact),
) {
    let (from, dir, limit) = (path.from, path.dir(), path.length());

    if targets.fighters {
        for (index, p) in scene.players.iter().enumerate() {
            if index as u8 == owner
                || targets.spared & (1 << index) != 0
                || p.health <= 0
                || p.untouchable()
            {
                continue;
            }
            if let Some(dist) = body_hit(from, dir, p, girth) {
                keep(Contact::Fighter { index, dist });
            }
        }
    }
    if targets.stones {
        for (index, slot) in scene.stones.iter().enumerate() {
            let Some(stone) = slot else { continue };
            if let Some(dist) = crate::math::ray_hits_cylinder(
                from,
                dir,
                stone.at,
                stone.radius().add(girth),
                stone.standing_height(),
            ) {
                keep(Contact::Stone { index, dist });
            }
        }
    }
    if targets.fire {
        for (effect, slot) in scene.effects.iter().enumerate() {
            let Some(e) = slot else { continue };
            // A cloud of embers is fire too -- the one fire with no foot on
            // the floor, so its slab is measured about its centre. What
            // lights at a pillar lights at a cloud.
            if e.kind == EffectKind::Embers {
                let slab = e.ember_volume();
                let foot = V3::new(e.pos.x, e.pos.y.add(slab.bottom), e.pos.z);
                if let Some(dist) = crate::math::ray_hits_cylinder(
                    from,
                    dir,
                    foot,
                    slab.radius.add(girth),
                    slab.top.sub(slab.bottom),
                ) {
                    keep(Contact::Fire { effect, dist });
                }
                continue;
            }
            // The Fire carpet is a strip, so it is met as a capsule along its
            // line; the fountain's wash is a column on the floor.
            if e.kind == EffectKind::FireCarpet {
                let (a, b) = e.carpet_line();
                if let Some(dist) = crate::math::ray_hits_capsule(
                    from,
                    dir,
                    limit,
                    a,
                    b,
                    e.field_radius().add(girth),
                ) {
                    keep(Contact::Fire { effect, dist });
                }
                continue;
            }
            if e.kind == EffectKind::Fountain {
                let slab = e.fountain_volume();
                if let Some(dist) = crate::math::ray_hits_cylinder(
                    from,
                    dir,
                    e.pos,
                    slab.radius.add(girth),
                    slab.top,
                ) {
                    keep(Contact::Fire { effect, dist });
                }
                continue;
            }
            if e.kind != EffectKind::FirePillar {
                continue;
            }
            // Both of a pillar's volumes: the wide base you walk into and the
            // column above it that stops you jumping over.
            let (base, column) = e.pillar_volumes();
            for slab in [base, column] {
                let foot = V3::new(e.pos.x, e.pos.y.add(slab.bottom), e.pos.z);
                if let Some(dist) = crate::math::ray_hits_cylinder(
                    from,
                    dir,
                    foot,
                    slab.radius.add(girth),
                    slab.top.sub(slab.bottom),
                ) {
                    keep(Contact::Fire { effect, dist });
                }
            }
        }
    }
    if targets.quarry {
        for (slot, beast) in scene.quarry.iter().enumerate() {
            if let Some((part, dist)) = beast
                .as_ref()
                .and_then(|b| b.part_struck_along(from, dir, limit, girth))
            {
                keep(Contact::Quarry { slot, part, dist });
            }
        }
        // **And the small bodies** (A2 in `docs/design/bestiary.md`): a shot's
        // path runs into a critter's box as it runs into a creature's part.
        // What it meets changed, not how it is aimed -- the crosshair's ray
        // still goes through them.
        if scene.critters.any() {
            let sp = scene.critters.sp();
            let fat = V3::new(girth, girth, girth);
            for (index, c) in scene.critters.iter().enumerate() {
                if !c.alive() {
                    continue;
                }
                let body = c.body(sp);
                if let Some(dist) = crate::math::ray_hits_box(
                    body.to_local(from),
                    body.dir_to_local(dir),
                    body.min().sub(fat),
                    body.max().add(fat),
                ) {
                    keep(Contact::Critter { index, dist });
                }
            }
        }
    }
    if targets.quarry {
        for slot in 0..crate::breed::world::LIVE {
            if let Some(dist) = bred_along(scene, slot, from, dir, limit, girth) {
                keep(Contact::Bred { slot, dist });
            }
        }
    }
    if targets.terrain {
        // The blockout's own boxes, grown by the travelling thing's girth in
        // all three axes -- the same trick the stones use, so "do these two
        // volumes touch" stays one ray against one shape.
        for solid in scene.arena.along(from, dir, limit, girth.add(Fx::ONE)) {
            if let Some(dist) = crate::math::ray_hits_solid(from, dir, &solid, girth) {
                keep(Contact::Terrain { dist });
            }
        }
    }
    if targets.walls {
        for solid in scene.arena.along(from, dir, limit, Fx::ONE) {
            if let Some(dist) = crate::math::ray_hits_solid(from, dir, &solid, Fx::ZERO) {
                keep(Contact::Terrain { dist });
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The cart's irons
// ---------------------------------------------------------------------------

/// **Where an iron goes** (`crate::irons`): an aimed skillshot that leaves from
/// an engine, not from the one who aims it. The crosshair's ray picks the
/// point, and the iron flies to it from the muzzle, `ahead` of the engine's
/// `pivot` along that line.
///
/// Not [`skillshot_path`], for two reasons. An iron holds in the ground, so a
/// floor under the crosshair is the target itself and is not raised to a
/// body's middle. And its quarry is what it is thrown **into**: the engine
/// stands to one side of the eye, so a line to the ground behind a creature
/// passes beside the thing the player was looking at. So, as
/// [`rise_to`] does for a fighter, a socket the crosshair passes within
/// `socket` of is the target, and failing that the first creature the ray
/// goes through, in front of what it meets.
pub fn iron_path(
    who: usize,
    look: Input,
    pivot: V3,
    ahead: Fx,
    reach: Fx,
    socket: Fx,
    scene: &Scene,
) -> Path {
    let caster = &scene.players[who];
    let seen = sight_for_attack(who, look, reach, scene);
    let eye = crate::camera::eye_under(
        caster.pos,
        look,
        caster.aloft,
        caster.clear,
        caster.over,
        scene.arena,
    );
    let dir = look.look_dir();
    let near = near_clip(eye, dir, origin(caster.pos));
    let sight = Path {
        from: eye.add(dir.scale(near)),
        to: seen.at,
    };
    let mut on: Option<(Fx, V3)> = None;
    if let Some(pool) = scene.bred.pool {
        for l in pool.live.iter().filter(|l| crate::breed::quarry::is(l)) {
            for n in 0..crate::breed::quarry::PLATES {
                let Some(at) = crate::breed::quarry::socket(l, n) else {
                    continue;
                };
                if let Some(d) =
                    crate::math::ray_hits_capsule(sight.from, dir, sight.length(), at, at, socket)
                    && on.is_none_or(|(b, _)| d.raw() < b.raw())
                {
                    on = Some((d, at));
                }
            }
        }
    }
    let to = on.map(|(_, at)| at).unwrap_or_else(|| {
        let quarry = Targets::none().quarry(true);
        match first_along(sight, Fx::ZERO, who as u8, scene, quarry) {
            // A little into it, so that the line from the muzzle does not
            // shave past.
            Some(met) => sight.from.add(dir.scale(met.dist().add(Fx::ratio(1, 2)))),
            None => seen.at,
        }
    });
    let out = to.sub(pivot).normalized();
    Path {
        from: pivot.add(out.scale(ahead)),
        to,
    }
}

/// **What a flying iron meets on this leg of its flight**, `owner` its own
/// thrower: a body, a creature, a stone, a wall or the floor.
pub fn iron_meets(leg: Path, girth: Fx, owner: u8, scene: &Scene) -> Option<Contact> {
    if leg.length().raw() <= 0 {
        return None;
    }
    let targets = Targets::none()
        .fighters(true)
        .stones()
        .quarry(true)
        .terrain();
    let met = first_along(leg, girth, owner, scene, targets);
    match floor_along(leg, scene) {
        Some(d)
            if d.raw() <= leg.length().raw() && met.is_none_or(|m| d.raw() < m.dist().raw()) =>
        {
            Some(Contact::Terrain { dist: d })
        }
        _ => met,
    }
}

/// [`settle`], with the creatures' backs as floors too: the highest of the
/// floor, a stone, or a part's top face under the point.
fn settle_aboard(at: V3, scene: &Scene) -> V3 {
    let mut put = settle(at, scene.stones, scene.arena);
    for beast in scene.quarry.iter().flatten() {
        if let Some(top) = beast.rig().footing_under(at) {
            if top.raw() > put.y.raw() {
                put.y = top;
            }
        }
    }
    put
}

/// **Can a body stand where this settled point is?** Anywhere but a course's
/// drop: a course's islands hang over a floor a long way down, and a point that
/// settles onto that floor has fallen, not landed. Every other arena's floor is
/// a floor.
pub fn standable(at: V3, arena: &Terrain) -> bool {
    crate::course::pit_of(arena.id).is_none_or(|pit| at.y.raw() > pit.raw())
}

/// **Where the Reaver's send can put the shadow** (2026-10-10, from play: the
/// send "trivialises most movement sections"): along the floor from her feet
/// at `from` toward `to`, as far as she could **walk** -- up nothing steeper
/// than the land lets a body climb (`tuning::terrain_steepest`) and no box
/// taller than a skin, over no pit (`standable`), and down any drop. Stopped
/// short, it comes back a body's width from whatever stopped it, so the
/// shadow is not left against a wall or on a lip. `None` when that leaves
/// nowhere: the send is refused.
///
/// The question is "could she get there on foot", asked of the straight line
/// only. A ledge she could reach by walking round is still refused; a send
/// that searched for a way round would be a send that goes somewhere the
/// crosshair did not point. Structures are not footing here, for the same
/// reason they are not ground in [`grounded_path`].
///
/// It replaced a forgiveness of three metres back from the aimed spot
/// (2026-10-04 to 2026-10-10), which only asked whether the spot was over a
/// pit -- so a send pointed up a ledge put the shadow on top of it.
pub fn walk_toward(from: V3, to: V3, scene: &Scene) -> Option<V3> {
    let open = past_structures(scene);
    let span_v = V3::new(to.x.sub(from.x), Fx::ZERO, to.z.sub(from.z));
    let span = span_v.flat_len();
    let step = Fx::from_raw(t::body_radius().raw() / 2);
    if span.raw() <= step.raw() {
        let at = settle(to, &open, scene.arena);
        return standable(at, scene.arena).then_some(at);
    }
    let dir = span_v.scale(Fx::ONE.div(span));
    // How far the floor may rise in one step and still be walked up: the
    // steepest land, or a skin's lip, whichever is more.
    let climb = t::terrain_steepest()
        .mul(step)
        .max(crate::arena::SKIN)
        .add(Fx::ratio(1, 50));
    let mut floor = from.y;
    let mut walked = Fx::ZERO;
    let mut along = step.min(span);
    let mut stopped = false;
    loop {
        let flat = from.add(dir.scale(along));
        let at = settle(V3::new(flat.x, floor, flat.z), &open, scene.arena);
        if at.y.sub(floor).raw() > climb.raw() || !standable(at, scene.arena) {
            stopped = true;
            break;
        }
        floor = at.y;
        walked = along;
        if along.raw() >= span.raw() {
            break;
        }
        along = along.add(step).min(span);
    }
    let reach = if stopped {
        walked.sub(t::body_radius())
    } else {
        walked
    };
    if reach.raw() <= step.raw() {
        return None;
    }
    let flat = from.add(dir.scale(reach));
    let at = settle(
        V3::new(flat.x, from.y.max(floor), flat.z),
        &open,
        scene.arena,
    );
    Some(if stopped || reach.raw() < span.raw() {
        at
    } else {
        settle(to, &open, scene.arena)
    })
}

/// **Which way Gallows drives her** (2026-10-18): from her chest to the
/// point the crosshair is on within `reach` -- the drive's own length, so
/// pointed at open sky it is the point she ends on -- held at least `climb`
/// turns above level. Pointed up, steeper than that, it goes exactly where
/// the crosshair is; pointed level or down, it climbs at the floor's angle on
/// the crosshair's bearing. Her facing's bearing when there is none.
///
/// The owner's brief: "a mid length drive upwards and at an angle (if cursor
/// is down or around neutral) or to where the cursor is pointing precisely
/// (if cursor is pointing up)". [`plunge_dir`] turned over, and aimed off
/// [`sight`] rather than the look, so it converges on the reticle.
pub fn rise_dir(who: usize, look: Input, reach: Fx, climb: Fx, scene: &Scene) -> V3 {
    let caster = &scene.players[who];
    let from = origin(caster.pos);
    let dir = sight(who, look, reach, scene).at.sub(from).normalized();
    let floor = crate::fixed::sin_turns(climb);
    if dir.y.raw() >= floor.raw() {
        return dir;
    }
    let flat = V3::new(dir.x, Fx::ZERO, dir.z);
    let flat = if flat.len().raw() > 0 {
        flat.normalized()
    } else {
        V3::new(caster.facing.x, Fx::ZERO, caster.facing.z).normalized()
    };
    flat.scale(crate::fixed::cos_turns(climb))
        .add(V3::new(Fx::ZERO, floor, Fx::ZERO))
}

/// **How far Gallows drives her, and which way** (2026-12-16, `R15` of the
/// promise card): [`rise_dir`] and a length. With the crosshair **on a fighter**
/// within `reach` and above the climb's floor, the drive goes to the middle of
/// where he will be as it ends (`frames` on, at his own speed) and stops there, so the cut that ends it is on him; pointed at nothing
/// it is [`rise_dir`] and the whole `reach`, and never less than a body's height. Bodies are not on the sight ray, so
/// before this a Gallows aimed at somebody in the air went to the sky behind
/// him and a whole drive's length past (the sparring bot threw it twenty times
/// in fifteen bouts and never touched anybody). The cone is the dash's own,
/// `tuning::shadow_lock_cone`: the reticle on him, with the same slack.
pub fn rise_to(
    who: usize,
    look: Input,
    reach: Fx,
    climb: Fx,
    frames: u16,
    scene: &Scene,
) -> (V3, Fx) {
    let dir = rise_dir(who, look, reach, climb, scene);
    let caster = &scene.players[who];
    let from = origin(caster.pos);
    let floor = crate::fixed::sin_turns(climb);
    let mut best: Option<(Fx, V3)> = None;
    for (i, body) in scene.players.iter().enumerate() {
        if i == who || body.health <= 0 {
            continue;
        }
        // **Where he will be as the cut lands**, not where he is: `frames`
        // from now at the speed he has, falling as he falls. The drive is
        // sixteen frames long and a jumper drops five metres in them, so
        // the middle of him at the press is a place he has left.
        let then = Fx::from_int(frames as i32).mul(crate::DT);
        let fall = t::gravity().mul(then).mul(then).mul(Fx::ratio(1, 2));
        let guess = V3::new(
            body.pos.x.add(body.vel.x.mul(then)),
            body.pos.y.add(body.vel.y.mul(then)).sub(fall),
            body.pos.z.add(body.vel.z.mul(then)),
        );
        let ground = scene.arena.ground_under(guess);
        let guess = V3::new(guess.x, guess.y.max(ground), guess.z);
        let to = standing_middle(guess, t::body_height()).sub(from);
        let apart = to.len();
        if apart.raw() > reach.raw()
            || apart.raw() <= 0
            || !pointing_at(who, look, body.pos, t::shadow_lock_cone(), scene)
        {
            continue;
        }
        let toward = to.normalized();
        if toward.y.raw() >= floor.raw() && best.is_none_or(|(d, _)| apart.raw() < d.raw()) {
            best = Some((apart, toward));
        }
    }
    match best {
        Some((apart, toward)) => (toward, apart.max(t::body_height())),
        None => (dir, reach),
    }
}

/// **Which way a plunge goes** (2026-10-12): along `dir` -- the swing's line,
/// which in the air follows the camera's pitch exactly -- held inside a cone
/// of `cone` turns round straight down. Pointed inside the cone it goes where
/// the crosshair is; pointed shallower, it goes down the cone's edge on the
/// same bearing. Straight down when there is no bearing at all.
///
/// The Reaver's Plunge. The owner's brief: the aerial left click
/// lets you choose a direction, but not "outside of a 45 degree cone
/// downward" -- a dive along the look with no limit would be a dash, which is
/// the Reave's.
pub fn plunge_dir(dir: V3, cone: Fx) -> V3 {
    let down = V3::new(Fx::ZERO, Fx::ONE.neg(), Fx::ZERO);
    let flat = V3::new(dir.x, Fx::ZERO, dir.z);
    let across = flat.len();
    if across.raw() <= 0 {
        return down;
    }
    let edge = crate::fixed::cos_turns(cone);
    // Already inside the cone: how far down it points is at least the cone's.
    if dir.y.neg().raw() >= edge.raw() {
        return dir.normalized();
    }
    flat.scale(Fx::ONE.div(across))
        .scale(crate::fixed::sin_turns(cone))
        .add(down.scale(edge))
}

/// Drop a point onto whatever it would stand on.
pub fn settle(at: V3, stones: &Field, arena: &Terrain) -> V3 {
    let mut floor = arena.ground_under(at);
    for stone in stones.iter().flatten() {
        let apart = V3::new(at.x.sub(stone.at.x), Fx::ZERO, at.z.sub(stone.at.z)).flat_len();
        if apart.raw() < stone.radius().raw() && stone.top().raw() > floor.raw() {
            floor = stone.top();
        }
    }
    V3::new(at.x, floor, at.z)
}

// ---------------------------------------------------------------------------
// The shapes
// ---------------------------------------------------------------------------

/// How far along the ray the ability's own range runs out.
fn reach_hit(from: V3, dir: V3, centre: V3, radius: Fx) -> Option<Fx> {
    let m = from.sub(centre);
    let b = m.dot(dir);
    let under = b.mul(b).sub(m.len_sq().sub(radius.mul(radius)));
    if under.raw() < 0 {
        return None;
    }
    let far = under.sqrt().sub(b);
    (far.raw() > 0).then_some(far)
}

/// The arena floor. A plane rather than a box, because that is what the
/// simulation collides against -- `arena::resolve` treats `y <= 0` as the
/// ground and never consults the arena's solids for it.
/// The floor: a plane where it is flat, and the relief where the arena has
/// some (`arena::relief`) -- marched, out to the limit the caller has or the
/// far side of the arena, whichever is nearer, since a ray that reaches
/// neither has nothing to hit.
fn floor_hit(from: V3, dir: V3, arena: &Terrain, limit: Fx) -> Option<Fx> {
    // On a map the floor is every place's, each at its own height, so it is
    // walked as relief whether or not the place the ray starts in is flat.
    if arena.atlas().is_none() && crate::arena::relief::is_flat(arena.id) {
        // Flat inside its rim: the plane, exactly, wherever the ray meets
        // it inside the rim from inside the rim -- a straight line between
        // two points of a rectangle never leaves it. Anything else may meet
        // the rim's bank first, and is walked.
        let plane = if dir.y.raw() >= 0 || from.y.raw() < 0 {
            None
        } else {
            Some(from.y.div(dir.y.neg()))
        };
        let Some(rim) = arena.rim else {
            return plane;
        };
        if let Some(t) = plane {
            let hit = from.add(dir.scale(t));
            if !rim.outside(from.x, from.z) && !rim.outside(hit.x, hit.z) {
                return plane;
            }
        }
    }
    let b = arena.bounds;
    // A rim's bank is past the bounds: reach it as well.
    let past = arena.rim.map_or(Fx::ZERO, |r| {
        r.run().add(Fx::from_int(16)).mul(Fx::from_int(2))
    });
    let across = b.hi_x.sub(b.lo_x).add(b.hi_z.sub(b.lo_z)).add(past);
    let far = if limit.raw() < across.raw() {
        limit
    } else {
        across
    };
    // Each step asks from its own height (`atlas::Upper`), and never higher
    // than the ray began: one from under the upper land that rises through
    // the dividing height does not meet that land from below.
    crate::math::ray_hits_heightfield(from, dir, far, &|p| {
        arena.relief_at(V3::new(p.x, p.y.min(from.y), p.z))
    })
}

/// A stone: an upright cylinder standing on its base, with both end caps.
///
/// The top cap is not a detail. Aiming at the top of a stone is how you put the
/// next thing on top of it, and a cylinder without caps is a tube the ray goes
/// straight down.
fn stone_hit(from: V3, dir: V3, stone: &Structure) -> Option<Fx> {
    crate::math::ray_hits_cylinder(
        from,
        dir,
        stone.at,
        stone.radius(),
        // Still buried, so there is nothing there to hit.
        stone.standing_height(),
    )
}

/// A fighter: the upright cylinder their hurtbox already is, swollen by
/// `girth`. Crouching lowers it, which is what lets a crouch duck a shot aimed
/// over the head.
fn body_hit(from: V3, dir: V3, victim: &Player, girth: Fx) -> Option<Fx> {
    crate::math::ray_hits_cylinder(
        from,
        dir,
        victim.pos,
        t::body_radius().add(girth),
        victim.hurt_height(),
    )
}
