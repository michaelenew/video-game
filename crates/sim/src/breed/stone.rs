//! **A stone creature's attacks** (`docs/world/creatures/magic/design.md`
//! section 2.1, `docs/world/creatures/magic/stone.md`).
//!
//! A creature of stone magic has one conjured move, and what that move is
//! comes from the looks its body wears -- the indicator parts, not the gene
//! that says "stone" (`organ::indicators`). Three attacks, each the
//! Elementalist's own rule in an animal's body:
//!
//! | Attack | Looks | Rule it copies | Tell on the floor | Answer |
//! | --- | --- | --- | --- | --- |
//! | **Stamp** | dorsal ridge, shoulder plates, tail club | Quake | a disc shivers through the windup | anyone *moving* in it staggers; the slab comes up at the centre only: stand still, or step out |
//! | **Crack** | burrowing spades | Fissure | a line churns out along the floor | leave the line (or jump it) |
//! | **Hurl** | crusted forelimb | a thrown thing | the landing mark, and the lane to it | sidestep, or block |
//!
//! A body with two stone looks that mean different attacks has both, and
//! picks by how far away its target is ([`pick`]): the nearer one up close,
//! the farther one beyond [`crate::tuning::stone_near`] of its reach. The
//! order from near to far is stamp, crack, hurl.
//!
//! **This is a layer over the kit, not a change to it.** The move is still
//! the one [`MoveKind::Conjure`] the generator measured (its windup, its
//! reach, the slab of the old stamp), so nothing the generator reads about
//! any baked creature moves: the kit is the stamp's, and the crack and the
//! hurl are played over it. What an attack does with its frames is here: its
//! ground cue ([`cue`]), what it hits ([`hit`]), what it does to a fighter
//! who is moving through it ([`shiver`]) and how hard it hits ([`damage_of`]).
//!
//! **Nothing here is state.** Every number is a function of the genome, the
//! move's frame and the distance the creature aimed, which are in the
//! snapshot already (`Live::act_a`, `Live::dist`).

use super::actor::{Actor, Surface, dir_of};
use super::build::{MoveKind, MoveSpec, proportions};
use super::organ::{self, Parts, School};
use super::place::Place;
use super::strike::{self, Hit, MAX_SPHERES, SHOCK_HEIGHT, Sphere, mark_radius};
use super::{Genome, Magic};
use crate::fixed::Fx;
use crate::math::V3;
use crate::tuning;

/// A stone attack.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Attack {
    /// The ground round the slab shivers, then it comes up at the centre.
    Stamp,
    /// A line churns out along the floor, then breaks.
    Crack,
    /// A slab is cupped against the chest and thrown to a mark.
    Hurl,
}

impl Attack {
    pub const ALL: [Attack; 3] = [Attack::Stamp, Attack::Crack, Attack::Hurl];

    pub const fn name(self) -> &'static str {
        match self {
            Attack::Stamp => "stamp",
            Attack::Crack => "crack",
            Attack::Hurl => "hurl",
        }
    }

    /// Near to far: which of two is used up close.
    pub const fn rank(self) -> u8 {
        match self {
            Attack::Stamp => 0,
            Attack::Crack => 1,
            Attack::Hurl => 2,
        }
    }

    /// The attack a stone look brings (an index into `School::Stone`'s looks).
    pub const fn of_look(look: u8) -> Attack {
        match look {
            // The crusted forelimb.
            0 => Attack::Hurl,
            // The burrowing spades.
            3 => Attack::Crack,
            // The tail club (the tail slams instead of a foreleg), the
            // dorsal ridge and the shoulder plates.
            _ => Attack::Stamp,
        }
    }
}

/// **The attacks a body has**, in the order of its looks: the stone looks of
/// the indicators it wears, one attack each, the same attack once. A stone
/// creature with no school written on it (the Oven's older rows) has the
/// stamp, which is what every stone creature did before the looks.
pub fn attacks(g: &Genome) -> [Option<Attack>; 2] {
    let mut out = [None; 2];
    if g.organ.magic != Magic::Stone {
        return out;
    }
    let parts = Parts::of(g);
    for ind in organ::indicators(&g.organ.schools, &parts)
        .into_iter()
        .flatten()
    {
        if ind.school != School::Stone {
            continue;
        }
        let a = Attack::of_look(ind.look);
        if out.contains(&Some(a)) {
            continue;
        }
        if let Some(slot) = out.iter_mut().find(|s| s.is_none()) {
            *slot = Some(a);
        }
    }
    if out[0].is_none() {
        out[0] = Some(Attack::Stamp);
    }
    out
}

/// **Which attack this cast is**, from how far away it was aimed: the only
/// choice a body with two makes. One attack is always that attack.
pub fn pick(g: &Genome, aimed: Fx, reach: Fx) -> Attack {
    let [first, second] = attacks(g);
    let first = first.unwrap_or(Attack::Stamp);
    let Some(second) = second else {
        return first;
    };
    let (near, far) = if first.rank() <= second.rank() {
        (first, second)
    } else {
        (second, first)
    };
    let far_off = if aimed > Fx::ZERO { aimed } else { reach };
    if far_off <= reach.mul(tuning::stone_near()) {
        near
    } else {
        far
    }
}

/// How hard an attack hits, of the damage the move was built with.
pub fn damage_of(a: &Actor, spec: &MoveSpec) -> i32 {
    let Some((_, _, m)) = a.striking() else {
        return spec.damage;
    };
    let share = match pick(&a.genome, m.aim_at, spec.reach) {
        Attack::Stamp => return spec.damage,
        Attack::Crack => tuning::stone_crack_damage(),
        Attack::Hurl => tuning::stone_hurl_damage(),
    };
    Fx::from_int(spec.damage).mul(share).to_int()
}

/// A line on the floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Line {
    pub from: V3,
    /// Flat and unit.
    pub dir: V3,
    pub length: Fx,
    /// To either side.
    pub half: Fx,
}

/// **What an attack shows on the floor and on the body while it plays**:
/// what the game draws and what the tests hold to the rule that every attack
/// is told for a reaction (monster-design M1). Positions are in the world.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cue {
    pub attack: Attack,
    /// Frames into the move.
    pub frame: i32,
    /// Nought to one through the windup; one from the strike on.
    pub progress: Fx,
    /// The windup is over: the blow, or the slab in the air.
    pub live: bool,
    /// The ground that is told: the stamp's shivering disc, the hurl's
    /// landing mark. Nothing for a crack.
    pub field: Option<(V3, Fx)>,
    /// What the blow lands on, in the stamp: the centre the slab comes up at.
    pub core: Option<(V3, Fx)>,
    /// The crack's line, and the hurl's flight.
    pub line: Option<Line>,
    /// The slab: cupped at the chest through the windup, then in the air.
    pub slab: Option<(V3, Fx)>,
}

/// The stone Conjure a creature is playing, if it is on the floor playing
/// one: the move, how far in, and its motion.
fn playing(a: &Actor) -> Option<(MoveSpec, i32, strike::Motion)> {
    let (spec, frame, m) = a.striking()?;
    (spec.kind == MoveKind::Conjure
        && a.genome.organ.magic == Magic::Stone
        && matches!(a.surface, Surface::Floor))
    .then_some((spec, frame, m))
}

/// How many frames a hurled slab is in the air: never past the move. Longer
/// for what of its way is under water, where it is slower.
fn flight_of(a: &Actor, spec: &MoveSpec, m: &strike::Motion, place: &dyn Place) -> i32 {
    let base = tuning::stone_hurl_flight();
    let Hurl { chest, down, .. } = hurl(a, spec, m, place);
    let len = down.sub(chest).len();
    let cost = place.shot_cost(chest, down);
    let flight = if cost > len && len > Fx::ZERO {
        Fx::from_int(base).mul(cost.div(len)).to_int()
    } else {
        base
    };
    flight.min(spec.active + spec.recovery)
}

/// The hurl's lane: where the slab leaves the chest, which way, how far, and
/// where its middle comes down.
struct Hurl {
    chest: V3,
    dir: V3,
    length: Fx,
    down: V3,
}

/// Water on the way spends its reach, so it lands shorter.
fn hurl(a: &Actor, spec: &MoveSpec, m: &strike::Motion, place: &dyn Place) -> Hurl {
    let p = proportions(&a.genome);
    let size = slab_radius(mark_radius(p.len));
    let chest = at_front(
        a,
        m,
        p.front.add(slab_radius(mark_radius(p.len))),
        a.posture.root,
    );
    let (dir, length, _) = lane(a, spec, m, chest, place);
    let high = V3::new(chest.x, a.at.y.add(Fx::ONE), chest.z);
    let far = place.shot_run(high, dir, spec.reach).min(length);
    let land = chest.add(dir.scale(far));
    let down = V3::new(land.x, place.floor(land).add(size), land.z);
    Hurl {
        chest,
        dir,
        length: far,
        down,
    }
}

/// How long the attack's blow is out from the strike: the move's own active
/// frames, but a slab's flight for the hurl.
fn live_frames(
    a: &Actor,
    attack: Attack,
    spec: &MoveSpec,
    m: &strike::Motion,
    place: &dyn Place,
) -> i32 {
    match attack {
        Attack::Hurl => flight_of(a, spec, m, place),
        _ => spec.active,
    }
}

/// Which attack the move being played is.
pub fn attack_of(a: &Actor) -> Option<Attack> {
    let (spec, _, m) = playing(a)?;
    Some(pick(&a.genome, m.aim_at, spec.reach))
}

/// **Whether a blow is out this frame**: the strike's frames, and the hurled
/// slab's flight, which outlasts them.
pub fn blowing(a: &Actor, place: &dyn Place) -> bool {
    let Some((spec, frame, m)) = playing(a) else {
        return false;
    };
    let attack = pick(&a.genome, m.aim_at, spec.reach);
    frame >= spec.startup && frame < spec.startup + live_frames(a, attack, &spec, &m, place)
}

/// The crack's line, or the hurl's lane, from where the body ends toward
/// where it was aimed, as far as the place lets it go.
fn lane(
    a: &Actor,
    spec: &MoveSpec,
    m: &strike::Motion,
    from: V3,
    place: &dyn Place,
) -> (V3, Fx, V3) {
    let ahead = if m.aim_at > Fx::ZERO {
        m.aim_at.min(spec.reach)
    } else {
        spec.reach
    };
    path(a, m, from, place, ahead)
}

fn path(a: &Actor, m: &strike::Motion, from: V3, place: &dyn Place, ahead: Fx) -> (V3, Fx, V3) {
    let dir = dir_of(
        a.surface,
        a.facing,
        V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
        m.struck.yaw,
    );
    let dir = V3::new(dir.x, Fx::ZERO, dir.z).normalized();
    let high = V3::new(from.x, a.at.y.add(Fx::ONE), from.z);
    let room = place.room(high, dir, ahead).max(Fx::ZERO);
    (dir, room, from.add(dir.scale(room)))
}

/// A body-frame point `x` ahead of its middle at height `y`, in the world.
fn at_front(a: &Actor, m: &strike::Motion, x: Fx, y: Fx) -> V3 {
    a.to_world(super::actor::spin(V3::new(x, y, Fx::ZERO), m.struck.yaw))
}

/// **The first hunt's charge, told on the floor as a crack is**: the lane it
/// will run, from the body's front, as far as the place lets it (`lane`, the
/// crack's own), a mark's radius to either side; filling through the warning
/// and red while it runs, shorter as it goes.
fn charge_cue(a: &Actor, place: &dyn Place) -> Option<Cue> {
    // **The first hunt's charge, and the Rush of the animal on the lookout's
    // shelf** (`homes::tells_its_lane`, 2027-01-02): the same lane on the floor,
    // which for the Rush ends where the shelf does (the lip it runs off).
    let quarry = super::homes::is_first_quarry(&a.genome);
    let (spec, frame, m) = a.striking()?;
    // **And the Rush of the crossing's hunters** (`homes::ROUTE`).
    let rusher = super::homes::tells_its_lane(&a.genome)
        || (spec.kind == MoveKind::Rush && super::homes::is_route_body(&a.genome));
    if !(quarry || rusher) || !matches!(a.surface, Surface::Floor) {
        return None;
    }
    let kind = if quarry {
        MoveKind::Charge
    } else {
        MoveKind::Rush
    };
    if spec.kind != kind || frame >= spec.startup + spec.active {
        return None;
    }
    let p = proportions(&a.genome);
    let from = at_front(a, &m, p.front, Fx::ZERO);
    // A charge passes the point where the hunter stood. A thrown stone
    // stops there. Keep the far end fixed and let the *body* consume the
    // lane as it accelerates, or it appears to retreat under a pursuer.
    let (dir, length, _) = path(a, &m, from, place, m.struck.surge);
    let length = if rusher {
        length.min(floor_runs(a, from, dir, length, place))
    } else {
        length
    };
    let live = frame >= spec.startup;
    let progress = Fx::ratio(frame, spec.startup.max(1)).min(Fx::ONE);
    let gone = if live {
        strike::drive_at(&a.genome, &m, &spec, frame)
            .surge
            .max(Fx::ZERO)
    } else {
        Fx::ZERO
    };
    if gone >= length {
        // A zero-length line would read as a disc on the floor.
        return None;
    }
    let from = from.add(dir.scale(gone));
    let length = length.sub(gone);
    Some(Cue {
        attack: Attack::Crack,
        frame,
        progress,
        live,
        field: None,
        core: None,
        line: Some(Line {
            from,
            dir,
            length,
            half: mark_radius(p.len),
        }),
        slab: None,
    })
}

/// **How far along a line the floor goes on** at the body's level: to the
/// first place it drops away by more than a step (a lip), or `length`. Every
/// half metre; at most a few dozen floor reads, asked of a telegraph.
fn floor_runs(a: &Actor, from: V3, dir: V3, length: Fx, place: &dyn Place) -> Fx {
    let half = Fx::ratio(1, 2);
    let level = a.at.y;
    let mut run = Fx::ZERO;
    while run < length {
        let next = run.add(half).min(length);
        let at = from.add(dir.scale(next));
        let floor = place.floor(V3::new(at.x, level.add(Fx::ONE), at.z));
        if floor.add(crate::tuning::step_up()) < level {
            break;
        }
        run = next;
    }
    run
}

/// **The first hunt's other heavy moves, told on the floor as the charge is**:
/// a disc where each will land, violet through the windup and red while it is
/// out. The slam lands ahead of it, the stamp at the forefoot, and the tail
/// and the back kick behind it. One language for every heavy move of the
/// animal; the bite is a reach of the jaw and is not marked.
fn blow_cue(a: &Actor) -> Option<Cue> {
    if !matches!(a.surface, Surface::Floor) {
        return None;
    }
    let (spec, frame, m) = a.striking()?;
    // The first hunt's animal, and the crossing's hunters' heavy blows.
    if !super::homes::is_first_quarry(&a.genome)
        && !super::homes::tells_on_the_floor(&a.genome, spec.kind)
    {
        return None;
    }
    if frame >= spec.startup + spec.active {
        return None;
    }
    let p = proportions(&a.genome);
    // Where along its body, in its own lengths from the middle, and how wide:
    // the slam and the stamp land ahead, turned as the move is aimed; the tail
    // sweeps round from its root, and the kick lands behind.
    let (along, wide) = match spec.kind {
        MoveKind::RearSlam | MoveKind::Stomp | MoveKind::BellyFlop => (p.front, spec.reach),
        MoveKind::TailSweep => (p.front.neg(), spec.reach.add(spec.reach)),
        MoveKind::BackKick => (p.front.neg(), spec.reach),
        _ => return None,
    };
    let centre = at_front(a, &m, along, Fx::ZERO);
    let live = frame >= spec.startup;
    let progress = if live {
        Fx::ONE
    } else {
        Fx::ratio(frame, spec.startup.max(1))
    };
    Some(Cue {
        attack: Attack::Stamp,
        frame,
        progress,
        live,
        field: Some((centre, wide)),
        core: None,
        line: None,
        slab: None,
    })
}

/// **The cue of a stone move being played**, or none when it is not one.
pub fn cue(a: &Actor, place: &dyn Place) -> Option<Cue> {
    if let Some(c) = charge_cue(a, place) {
        return Some(c);
    }
    if let Some(c) = blow_cue(a) {
        return Some(c);
    }
    let (spec, frame, m) = playing(a)?;
    let attack = pick(&a.genome, m.aim_at, spec.reach);
    if frame >= spec.startup + live_frames(a, attack, &spec, &m, place) {
        return None;
    }
    let p = proportions(&a.genome);
    let r = mark_radius(p.len);
    let live = frame >= spec.startup;
    let progress = if live {
        Fx::ONE
    } else {
        Fx::ratio(frame, spec.startup.max(1))
    };
    let mut cue = Cue {
        attack,
        frame,
        progress,
        live,
        field: None,
        core: None,
        line: None,
        slab: None,
    };
    match attack {
        Attack::Stamp => {
            let centre = a.to_world(strike::slab_at(&m, &spec, m.struck.yaw));
            cue.field = Some((centre, r.mul(tuning::stone_disc())));
            cue.core = Some((centre, r));
        }
        Attack::Crack => {
            let from = at_front(a, &m, p.front, Fx::ZERO);
            let (dir, length, _) = lane(a, &spec, &m, from, place);
            cue.line = Some(Line {
                from,
                dir,
                length,
                half: crack_half(r, length),
            });
        }
        Attack::Hurl => {
            let Hurl {
                chest,
                dir,
                length,
                down,
            } = hurl(a, &spec, &m, place);
            let size = slab_radius(r);
            let floor = place.floor(down);
            let land = V3::new(down.x, floor, down.z);
            cue.field = Some((land, size));
            cue.line = Some(Line {
                from: chest,
                dir,
                length,
                half: size,
            });
            let t = if live {
                Fx::ratio(frame - spec.startup, flight_of(a, &spec, &m, place).max(1))
            } else {
                Fx::ZERO
            };
            let down = V3::new(land.x, floor.add(size), land.z);
            let to = V3::new(chest.x, chest.y, chest.z).add(down.sub(chest).scale(t));
            cue.slab = Some((to, size));
        }
    }
    Some(cue)
}

/// The crack's half-width: a share of the eruption's radius, and never so
/// thin that forty balls cannot cover the line.
fn crack_half(r: Fx, length: Fx) -> Fx {
    r.mul(tuning::stone_crack_width())
        .max(length.div(Fx::from_int(MAX_SPHERES as i32 - 8)))
}

/// The hurled slab's radius.
fn slab_radius(r: Fx) -> Fx {
    r.mul(tuning::stone_hurl_size())
}

/// **What the attack hits this frame**, in the world, for the two attacks
/// that are not the stamp's slab (that is `strike::hit_on`'s, unchanged).
/// `None` for a stamp or a move that is not a stone one.
pub fn hit(a: &Actor, place: &dyn Place) -> Option<Hit> {
    let (spec, frame, m) = playing(a)?;
    let attack = pick(&a.genome, m.aim_at, spec.reach);
    let mut out = Hit::EMPTY;
    if attack == Attack::Stamp {
        return None;
    }
    if frame < spec.startup || frame >= spec.startup + live_frames(a, attack, &spec, &m, place) {
        return Some(out);
    }
    let p = proportions(&a.genome);
    let r = mark_radius(p.len);
    match attack {
        Attack::Stamp => {}
        Attack::Crack => {
            // The whole line, every strike frame: what breaks breaks along
            // its length. A low ball a jump clears.
            let from = at_front(a, &m, p.front, Fx::ZERO);
            let (dir, length, _) = lane(a, &spec, &m, from, place);
            let half = crack_half(r, length);
            let mut along = Fx::ZERO;
            while along <= length && out.count < MAX_SPHERES {
                let x = from.x.add(dir.x.mul(along));
                let z = from.z.add(dir.z.mul(along));
                out.spheres[out.count] = Sphere {
                    at: V3::new(x, place.floor(V3::new(x, from.y, z)), z),
                    radius: half,
                    height: SHOCK_HEIGHT,
                };
                out.count += 1;
                along = along.add(half);
            }
        }
        Attack::Hurl => {
            // The slab through the frame's share of its flight, strung
            // close enough that nothing passes between two frames.
            let Hurl { chest, down, .. } = hurl(a, &spec, &m, place);
            let size = slab_radius(r);
            out.thrown = Some(strike::Thrown {
                from: chest,
                fire: false,
            });
            let flight = flight_of(a, &spec, &m, place).max(1);
            let (f0, f1) = (frame - spec.startup, frame - spec.startup + 1);
            let at = |f: i32| chest.add(down.sub(chest).scale(Fx::ratio(f, flight)));
            let (a0, a1) = (at(f0), at(f1));
            let step = a1.sub(a0);
            let n = (step.len().div(size).to_int() + 1).clamp(1, 8);
            for k in 0..=n {
                let c = a0.add(step.scale(Fx::ratio(k, n)));
                out.spheres[out.count] = Sphere {
                    at: c,
                    radius: size,
                    height: Fx::ZERO,
                };
                out.count += 1;
            }
        }
    }
    Some(out)
}

/// **The disc a stamp is shivering**, while it winds up: where, and how wide.
/// Anyone *moving* on it staggers (the Elementalist's Quake, with its own
/// knobs, `tuning::quake_still_speed` and `quake_stagger`); standing still is
/// the answer. Over when the slab comes up.
pub fn shiver(a: &Actor) -> Option<(V3, Fx)> {
    let (spec, frame, m) = playing(a)?;
    if frame >= spec.startup || pick(&a.genome, m.aim_at, spec.reach) != Attack::Stamp {
        return None;
    }
    let r = mark_radius(proportions(&a.genome).len);
    Some((
        a.to_world(strike::slab_at(&m, &spec, m.struck.yaw)),
        r.mul(tuning::stone_disc()),
    ))
}

/// Whether a stamp's eruption begins this frame: the frame the shiver's
/// once-a-fighter record is cleared on, so a fighter it staggered is still
/// hit by the slab if it stands at the centre.
pub fn erupting_now(a: &Actor) -> bool {
    let Some((spec, frame, m)) = playing(a) else {
        return false;
    };
    frame == spec.startup && pick(&a.genome, m.aim_at, spec.reach) == Attack::Stamp
}
