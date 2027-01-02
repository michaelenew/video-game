//! The Elementalist's auto: a line out of her hand, and the fire it can light.
//!
//! Every other attack in the game is a bubble that exists for a few frames at a
//! place the move table picked. Hers is not. It is the game's one **skillshot**
//! in the sense [`crate::aim`] means it: a short wind-up, and then an instant
//! line from her hand to *whatever the crosshair is on*. Nothing travels; there
//! is nothing to lead and nothing to dodge once it is thrown. What it meets
//! first is the whole move:
//!
//! - **a body — nothing.** Since 2026-10-02 the beam passes through fighters,
//!   creatures and critters alike: no damage, no interrupt. It was a poke, and
//!   in a crowd the poke kept landing on whoever stood between her and the
//!   burning stone she was aiming at. See [`targets`];
//! - **a solid wall** — the line ends there, and nothing happens;
//! - **a structure** — the stone is sent along the line, along the ground when
//!   she is aimed down it and up into the air when she is aimed above it;
//! - **fire** — the beam does not stop at a hazard, it *lights* one. A fire
//!   bolt leaves the pillar along the same line: fast, small, long range, low
//!   to middling damage and a little stagger. That is the poke, and it is the
//!   only part of the auto that has a speed.
//!
//! ## Where the line comes from
//!
//! [`crate::aim::skillshot_path`], and **only** from there. This module does no
//! aiming and no intersection arithmetic of its own: it asks for the path, asks
//! what is on it, and decides what that means. Both of the bugs this replaced
//! were the opposite -- a flat circle a fixed distance ahead, and then a ray
//! from the chest along the look direction, which is parallel to the
//! crosshair's ray and never converges with it.

use crate::DT;
use crate::aim::{self, Contact, Path, Scene, Targets};
use crate::arena::Terrain;
use crate::class::Class;
use crate::fixed::Fx;
use crate::math::V3;
use crate::pack;
use crate::state::{Hit, MAX_PLAYERS, Player, apply_hit, guard_against};
use crate::stones;
use crate::tuning as t;

/// How many fire bolts can be in the air at once.
///
/// A count, not a feel number. Two per fighter is already more than the auto's
/// own frame data can put in the air against any fire pillar that stands long
/// enough to be shot through twice.
pub const MAX_BOLTS: usize = crate::state::POOLED_FOR * 2;

/// Every fire bolt in flight. Fixed size for the same reason the effects array
/// is: it is part of the rollback snapshot, and a heap allocation per frame of
/// re-simulation would be the most expensive thing in the tick.
pub type Flight = [Option<FireBolt>; MAX_BOLTS];

/// Is this the Elementalist's auto?
///
/// Three conditions rather than one, and the last two are not redundant. Being
/// a skillshot is what decides how the move is *aimed* and is a property of
/// the move table, so another class could be given one tomorrow. What the shot
/// *does* when it lands -- kick a stone, light a pillar -- is this
/// class's alone, and it is specifically the auto's: Cataclysm is a second
/// skillshot on the same class, aimed the same way and resolved the same way
/// structurally, but what it does when it lands is `crate::debris`'s and
/// `crate::effects::EffectKind::FireTornado`'s answer, not this one.
pub fn throws_a_beam(p: &Player, kind: u8) -> bool {
    crate::moves::get(p.class, kind).aim() == aim::Kind::Skillshot
        && p.class == Class::Elementalist
        && kind == crate::state::SLOT_POKE
}

/// What the Elementalist's two standing beams -- the Bolt and Cataclysm -- can
/// run into: **only what she built**, and the walls.
///
/// Stones and fire, and nothing with a body. Not a fighter, not a creature,
/// not a critter: the beams go straight through all of them, with no damage
/// and no interrupt. Changed 2026-10-02, from play: with Cinder spray, the
/// pillar, lit stones and three ways to raise a stone, the beam's job is to
/// set off what she has put on the field, and a crowd standing between her
/// and a burning stone used to eat the shot as a poke instead. What reaches
/// people is what the beam sets off -- the fire bolt out of a pillar, the
/// burst of a lit stone, the debris, the tornado.
///
/// Fire is on the list here and *not* on the aiming ray's, which is the whole
/// of the pillar interaction: you can see through flame, so it never steals the
/// crosshair, but a shot passing through it comes out the far side changed.
///
/// **A solid wall ends the line** ([`Targets::walls`]). The crosshair's ray
/// already stops on terrain, but the beam leaves from her hand rather than the
/// camera, and the two can disagree about a corner.
///
/// The argument is gone: who counts as an enemy no longer matters to a shot
/// that hits nobody.
pub fn targets() -> Targets {
    Targets::none().stones().fire().walls()
}

// ---------------------------------------------------------------------------
// The fire bolt
// ---------------------------------------------------------------------------

/// A bolt of fire in flight.
///
/// The one thing the Elementalist throws that has a speed, and the only reason
/// it does is that it was lit at a pillar rather than at her hand: it has to
/// visibly come *from the fire* or the interaction is invisible.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FireBolt {
    pub pos: V3,
    /// Unit vector, taken from the beam that lit it -- so the bolt carries the
    /// crosshair's own line onward rather than working out a direction of its
    /// own. Straight, and unaffected by gravity.
    pub dir: V3,
    pub owner: u8,
    /// How far it has come, so the range is a distance rather than a clock.
    pub travelled: Fx,
}

/// Light a bolt at `at`, flying along `dir`.
///
/// The one furthest along gives way when they are all busy, the same rule the
/// effects array uses: a cap has to decide what happens when it is reached, and
/// silently dropping the new one would make the move stop working exactly when
/// it was being used most.
pub fn light(flight: &mut Flight, owner: u8, at: V3, dir: V3) {
    let fresh = FireBolt {
        pos: at,
        dir,
        owner,
        travelled: Fx::ZERO,
    };
    if let Some(slot) = flight.iter_mut().find(|s| s.is_none()) {
        *slot = Some(fresh);
        return;
    }
    let oldest = flight
        .iter()
        .enumerate()
        .max_by_key(|(_, b)| b.map_or(0, |b| b.travelled.raw()))
        .map(|(i, _)| i)
        .unwrap_or(0);
    flight[oldest] = Some(fresh);
}

/// Fly every bolt one frame, and let it hit what it passes through.
///
/// Tested along the segment it covered this frame rather than at the point it
/// arrived at, so a bolt cannot step over a body between two frames however
/// fast it is retuned to go. The segment is a [`Path`] and the test is
/// [`aim::first_along`], the same pair the beam itself uses.
pub fn step(
    flight: &mut Flight,
    players: &mut [Player; MAX_PLAYERS],
    effects: &crate::effects::Effects,
    versus: bool,
    allies: [u8; MAX_PLAYERS],
    prey: pack::Prey,
    arena: &Terrain,
) {
    let stones = stones::gather(players);
    for slot in flight.iter_mut() {
        let Some(mut shot) = *slot else { continue };
        let step = t::fire_bolt_speed().mul(DT);
        let leg = Path {
            from: shot.pos,
            to: crate::water::leg(arena, shot.pos, shot.dir.scale(step)),
        };
        // A structure stops it, the same way a structure stops everything
        // else; a pillar does not, or a bolt could not leave the one that lit
        // it. Its own fire is off the list for that reason.
        let met = {
            let seen = *players;
            let crowd = *prey.critters;
            let scene = Scene {
                stones: &stones,
                players: &seen,
                effects,
                quarry: &*prey.herd,
                critters: &crowd,
                bred: prey.bred.view(),
                arena,
            };
            aim::first_along(
                leg,
                t::fire_bolt_radius(),
                shot.owner,
                &scene,
                Targets::none()
                    .fighters(versus)
                    .spare(allies.get(shot.owner as usize).copied().unwrap_or(0))
                    .stones()
                    .quarry(!versus),
            )
        };

        // Slower and fading under water, and burning less over it
        // (`crate::water`): its own path walked back, plus this leg to where
        // it met.
        let worth = |at: V3| {
            let wet = crate::water::crossed(arena, shot.pos, shot.dir, shot.travelled)
                .add(crate::water::under(arena, shot.pos, at));
            crate::water::worth(
                crate::water::worth(t::fire_bolt_damage(), crate::water::shot_share(wet)),
                crate::water::fire_at(arena, at),
            )
        };

        match met {
            Some(Contact::Fighter { index, dist }) => {
                let victim = players[index];
                let (guarding, parried) = guard_against(&victim, shot.pos, false);
                apply_hit(
                    &mut players[index],
                    Hit {
                        damage: worth(leg.at(dist)),
                        hitstun: t::fire_bolt_stagger(),
                        blockstun: t::fire_bolt_blockstun(),
                        knockback: t::fire_bolt_knockback(),
                        launch: Fx::ZERO,
                        grabs: 0,
                        by: shot.owner,
                        // Along the line it was flying, flattened: knockback
                        // shoves people about the arena, and lifting them is a
                        // different move's job.
                        dir: V3::new(shot.dir.x, Fx::ZERO, shot.dir.z).normalized(),
                        blocked: guarding,
                        parried,
                        interrupts: true,
                        floors: true,
                    },
                );
                *slot = None;
                continue;
            }
            Some(Contact::Quarry {
                slot: which,
                part,
                dist,
            }) => {
                if let Some(beast) = prey.herd[which].as_mut() {
                    let class = players
                        .get(shot.owner as usize)
                        .map_or(crate::Class::Elementalist, |p| p.class);
                    beast.take_blow(
                        part,
                        worth(leg.at(dist)),
                        &crate::monster::Blow {
                            from: shot.pos,
                            unblockable: false,
                            who: shot.owner,
                            class,
                            kind: crate::monster::Blow::NO_MOVE,
                        },
                    );
                }
                *slot = None;
                continue;
            }
            Some(Contact::Bred { slot: which, dist }) => {
                prey.bred
                    .pool
                    .hurt_at(which, worth(leg.at(dist)), leg.at(dist));
                *slot = None;
                continue;
            }
            Some(Contact::Critter { index, dist }) => {
                let along = V3::new(shot.dir.x, Fx::ZERO, shot.dir.z).normalized();
                pack::hurt(
                    prey.pack,
                    prey.critters,
                    index,
                    worth(leg.at(dist)),
                    along,
                    t::fire_bolt_knockback(),
                    Fx::ZERO,
                    pack::By::of(
                        shot.owner,
                        players[shot.owner as usize % players.len()].class,
                        crate::state::SLOT_SPECIAL,
                    ),
                );
                *slot = None;
                continue;
            }
            // Stopped -- and fire on a stone lights it (2026-10-18: every
            // fire she makes, wherever it touches one).
            Some(Contact::Stone { index, .. }) => {
                stones::light(players, index);
                *slot = None;
                continue;
            }
            // `Terrain` cannot arrive: this does not ask for it, and the
            // arena is what stops the thing rather than what it hits. The arm
            // is here because the enum is exhaustive and the alternative is a
            // wildcard that would also swallow whatever is added next.
            Some(Contact::Fire { .. }) | Some(Contact::Terrain { .. }) | None => {}
        }

        shot.pos = leg.to;
        shot.travelled = shot
            .travelled
            .add(crate::water::toll(arena, leg.from, leg.to, step));
        // Spent, or gone off the end of the world. A bolt aimed at the sky has
        // to expire on something, and its range is the honest answer.
        *slot = (shot.travelled.raw() < t::fire_bolt_range().raw()
            && arena.inside(shot.pos)
            && !arena.inside_a_plate(shot.pos))
        .then_some(shot);
    }
}
