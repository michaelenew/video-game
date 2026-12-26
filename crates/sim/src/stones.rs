//! Stones: the Elementalist's structures, as things that take up space.
//!
//! A structure used to be a marker — a position, an age that drove a cosmetic
//! rise, and nothing else. It is a **solid** now, and the only moving one in
//! the game. That asks three questions, and this module is the three answers.
//!
//! **What happens when a stone arrives where another already is.** Whatever is
//! in the way gets moved, along whichever axis is the shorter way out: straight
//! up if the new stone comes up underneath, sideways if it comes up beside. A
//! stone thrown into another hands over the speed it was carrying and both come
//! out of it slower, so a stone cannot bowl through a row of them.
//!
//! **What happens when a stone arrives where a fighter is.** The same rule, so
//! you can stand on one. That is the point: the class builds the terrain, and
//! terrain you cannot get on top of is a wall rather than a floor. A stone
//! still climbing carries whoever is on it, which is what makes raising one
//! under your own feet a way up rather than a way to be shoved aside.
//!
//! **What it costs to be standing on the spot when one comes up.** A stone
//! spends the first half of its rise barely out of the floor, and that half
//! **slows** whoever is over it — the ground is churning, and you feel it
//! before you see it. The second half is the eruption, and that **hits**: a
//! little damage and a stagger, once per fighter, because a stone erupts once.
//!
//! The phases come off the rise *curve* rather than a frame count, so reshaping
//! the rise moves the telegraph with it. A warning that can drift out of step
//! with the thing it is warning about is worse than no warning.

use crate::DT;
use crate::arena::{self, Terrain};
use crate::class::{MAX_STRUCTURES, Mechanic, Shield, Structure};
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::{Action, Fighters, MAX_PLAYERS, Player};
use crate::tuning as t;

/// Every stone the arena can hold: the per-fighter cap, once per fighter.
pub const MAX_STONES: usize = MAX_PLAYERS * MAX_STRUCTURES;

/// Every stone on the field, flattened out of the mechanics that own them.
///
/// Indexed by `owner * MAX_STRUCTURES + slot`, so the owner of a stone is
/// arithmetic and writing the field back is never a search. A fixed order is
/// also what makes resolving every pair deterministic.
pub type Field = [Option<Structure>; MAX_STONES];

/// What a stone is doing, which is what decides whether it is a warning or a
/// hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Still under the floor, churning the ground it is coming through.
    Churning,
    /// Coming out, fast. The part that hurts.
    Erupting,
    /// Out, and just a solid from here on.
    Standing,
}

impl Structure {
    /// A stone as it is raised: buried, still, and having caught nobody.
    pub fn raised(at: V3) -> Structure {
        Structure {
            at,
            vel: V3::ZERO,
            age: 0,
            struck: Fighters::EMPTY,
            launched: false,
            launch_from: V3::ZERO,
            knock_struck: Fighters::EMPTY,
            rise: t::structure_rise(),
            // Straight up, and nobody is thrown by it. Every stone on the
            // field but one.
            erupt: V3::ZERO,
            scale: Fx::ONE,
            lit: 0,
            aloft: false,
            meteor: false,
        }
    }

    /// **A Blood mage's plant** (2026-11-04): what a spike leaves standing
    /// where it erupted out of a pool. Out of the floor already -- the spike
    /// was its rise, so it never churns or erupts as a stone does -- and
    /// `tuning::plant_scale` of a stone, wide and tall. Its `age` is how long
    /// it has stood, which is what `tuning::plant_stands` runs out.
    pub fn planted(at: V3) -> Structure {
        Structure {
            age: 1,
            rise: 1,
            scale: t::plant_scale(),
            ..Structure::raised(at)
        }
    }

    /// The stone the **earth jump** brings up with her: fully out of the
    /// floor already, its top at her feet, leaving with a share of her
    /// velocity (`tuning::earth_stone_keep_up`, `earth_stone_keep_flat`). See
    /// [`Structure::aloft`].
    pub fn brought_up(feet: V3, vel: V3) -> Structure {
        let stone = Structure::raised(feet);
        let flat = t::earth_stone_keep_flat();
        Structure {
            at: V3::new(feet.x, feet.y.sub(stone.height()), feet.z),
            vel: V3::new(
                vel.x.mul(flat),
                vel.y.mul(t::earth_stone_keep_up()),
                vel.z.mul(flat),
            ),
            age: stone.rise,
            aloft: true,
            ..stone
        }
    }

    /// A stone **driven** up rather than raised: Landfall's slab, thrown out
    /// of the floor in front of the Elementalist as she arrives.
    ///
    /// Two differences from [`raised`](Structure::raised), and they are the
    /// same difference twice. It comes out **quicker**, because the telegraph
    /// was the plunge rather than the rise. And it comes out **leaning**, at
    /// `tuning::landfall_tilt` above the floor along `away` — so whoever is
    /// standing over it is thrown up and back along the lean instead of merely
    /// staggered where they stand.
    ///
    /// `away` is the flat direction from her to the stone. Flattened by the
    /// caller or not, the lean is built here: the angle is the knob's and the
    /// bearing is the stone's, so retuning the angle moves every slab rather
    /// than one.
    pub fn slammed(at: V3, away: V3) -> Structure {
        let flat = V3::new(away.x, Fx::ZERO, away.z).normalized();
        let tilt = t::landfall_tilt();
        let erupt = V3::new(
            flat.x.mul(crate::fixed::cos_turns(tilt)),
            crate::fixed::sin_turns(tilt),
            flat.z.mul(crate::fixed::cos_turns(tilt)),
        )
        .normalized();
        Structure {
            rise: t::landfall_rise(),
            erupt,
            ..Structure::raised(at)
        }
    }

    /// How far out of the ground it is, from none of it to all of it.
    pub fn risen(&self) -> Fx {
        self.risen_at(self.age)
    }

    /// The rise at a given age, along the Oven's curve.
    ///
    /// A method rather than a free function now that the *length* of the rise
    /// is per stone: a slab driven up by a slam is out of the floor in a third
    /// of the time a raised one takes, and the curve is what both of them are
    /// shaped by.
    fn risen_at(&self, age: u16) -> Fx {
        let frames = self.rise.max(1);
        t::structure_rise_curve().at(Fx::ratio(age as i32, frames as i32))
    }

    /// How wide it is: the Oven's stone, at this one's scale.
    pub fn radius(&self) -> Fx {
        t::structure_radius().mul(self.scale)
    }

    /// How tall it is once fully out of the floor.
    pub fn height(&self) -> Fx {
        t::structure_height().mul(self.scale)
    }

    /// The surface you can stand on.
    pub fn top(&self) -> Fx {
        self.at.y.add(self.height().mul(self.risen()))
    }

    /// How tall the part above its own base is. Zero while fully buried, which
    /// is what keeps a stone that has not arrived yet from blocking anything.
    pub fn standing_height(&self) -> Fx {
        self.height().mul(self.risen())
    }

    pub fn phase(&self) -> Phase {
        if self.age >= self.rise {
            Phase::Standing
        } else if self.risen().raw() >= t::stone_erupt().raw() {
            Phase::Erupting
        } else {
            Phase::Churning
        }
    }

    /// How fast the top of this stone is moving.
    ///
    /// Its own speed plus how fast it is still coming out of the ground. This
    /// is the number that makes an eruption a launch rather than a lift: the
    /// burst climbs far faster than anything walks, and whatever is riding the
    /// top keeps that speed when the burst ends.
    pub fn surface_speed(&self) -> Fx {
        let grew = self
            .risen_at(self.age)
            .sub(self.risen_at(self.age.saturating_sub(1)));
        self.vel.y.add(self.height().mul(grew).div(DT))
    }

    /// Has the eruption already caught this fighter?
    fn already_struck(&self, player: usize) -> bool {
        self.struck.has(player)
    }

    /// Would this stone leave the churn on its next frame?
    ///
    /// The last frame of the rise's first half is where Raise's hold takes
    /// over: released before it, the press was a tap and the stone erupts as
    /// it always did; still held on it, the stone is kept churning and the
    /// hold becomes Fissure's. See `state::hold_the_churn`.
    pub fn about_to_erupt(&self) -> bool {
        let mut next = *self;
        next.age = next.age.saturating_add(1);
        self.phase() == Phase::Churning && next.phase() != Phase::Churning
    }

    /// Keep this stone on the last frame of its churn.
    ///
    /// `step` ages every stone at the top of the frame; this winds the one
    /// being held back to the last age that is still churning, so it stays a
    /// warning under the floor for as long as the button is down and erupts
    /// the frame it is let go.
    pub fn hold_churning(&mut self) {
        while self.phase() != Phase::Churning && self.age > 0 {
            self.age -= 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Gathering
// ---------------------------------------------------------------------------

/// Every stone in the world, in one flat array.
///
/// Stones belong to a fighter's mechanic, which is right — the cap of three is
/// the Elementalist's resource and nothing else should be able to spend it. But
/// they act on *each other* and on *both* fighters, and neither of those can be
/// written from inside one player's borrow. Gathering, resolving and writing
/// back is the whole trick.
///
/// **And the Bulwark's planted shield.** It is a solid for exactly the reasons
/// a stone is one, so it is gathered into the same field -- into its owner's
/// first slot, which a Bulwark never fills -- and every query that walks the
/// stones walks it too. See [`crate::bulwark::wall`].
pub fn gather(players: &[Player; MAX_PLAYERS]) -> Field {
    let mut field = [None; MAX_STONES];
    for (owner, p) in players.iter().enumerate() {
        if let Mechanic::Shield(Shield::Planted { pos, weight }) = p.mechanic {
            field[owner * MAX_STRUCTURES] = Some(crate::bulwark::wall(pos, weight));
            continue;
        }
        // A Blood mage's plants stand in her slots, and are never written
        // back: see `class::Garden`.
        if let Mechanic::Blood(garden) = p.mechanic {
            for (slot, plant) in garden.plants.iter().enumerate() {
                field[owner * MAX_STRUCTURES + slot] = *plant;
            }
            continue;
        }
        let Mechanic::Structures(slots) = p.mechanic else {
            continue;
        };
        for (slot, stone) in slots.iter().enumerate() {
            field[owner * MAX_STRUCTURES + slot] = *stone;
        }
    }
    field
}

/// Is slot `index` of the field one of a Blood mage's plants?
pub fn is_a_plant(players: &[Player; MAX_PLAYERS], index: usize) -> bool {
    players
        .get(index / MAX_STRUCTURES)
        .is_some_and(|p| matches!(p.mechanic, Mechanic::Blood(_)))
}

fn scatter(players: &mut [Player; MAX_PLAYERS], field: &Field) {
    for (owner, p) in players.iter_mut().enumerate() {
        let Mechanic::Structures(mut slots) = p.mechanic else {
            continue;
        };
        for (slot, stone) in slots.iter_mut().enumerate() {
            *stone = field[owner * MAX_STRUCTURES + slot];
        }
        p.mechanic = Mechanic::Structures(slots);
    }
}

/// Who owns the stone at this index.
fn owner_of(index: usize) -> u8 {
    (index / MAX_STRUCTURES) as u8
}

// ---------------------------------------------------------------------------
// The stones' own frame
// ---------------------------------------------------------------------------

/// Where each meteor that reached the ground this frame came down: its
/// middle, for the shatter the world throws there. See [`Structure::meteor`].
pub type Landed = [Option<V3>; MAX_STONES];

/// Age the stones, move them, and settle them against each other.
///
/// Runs **before** the fighters step, so what a fighter collides with this
/// frame is where the stone actually is rather than where it was.
///
/// Returns where every meteor came down. The stone itself is gone by then:
/// shattering throws pieces, and the pieces are the world's, not a stone's.
pub fn step(players: &mut [Player; MAX_PLAYERS], arena: &Terrain) -> Landed {
    let mut field = gather(players);
    let mut landed: Landed = [None; MAX_STONES];

    for stone in field.iter_mut().flatten() {
        // Saturating, because this is not a lifetime: once a stone is out of
        // the ground the number stops mattering and the stone stays.
        stone.age = stone.age.saturating_add(1);
        // Fire on it burns down.
        stone.lit = stone.lit.saturating_sub(1);
        // Gravity always. A stone at rest has its fall zeroed by the floor
        // every frame, which costs nothing and means resting needs no flag.
        // An aloft one falls more gently -- that is what brings her down on
        // to it.
        let mut fall = t::gravity();
        if stone.aloft {
            fall = fall.mul(t::earth_stone_gravity());
        }
        stone.vel.y = stone.vel.y.add(fall.mul(DT));
        stone.at = stone.at.add(stone.vel.scale(DT));
    }

    // Every pair once, in index order, so two stones settle the same way on
    // every machine.
    for i in 0..MAX_STONES {
        for j in (i + 1)..MAX_STONES {
            let (Some(a), Some(b)) = (field[i], field[j]) else {
                continue;
            };
            let (a, b) = meet(a, b);
            field[i] = Some(a);
            field[j] = Some(b);
        }
    }

    for (index, slot) in field.iter_mut().enumerate() {
        let Some(stone) = slot else { continue };
        // Still coming up through the floor under her: not held back by it
        // until it is out. See `Structure::brought_up`.
        if stone.aloft
            && stone.vel.y.raw() > 0
            && stone.at.y.raw() < arena.ground_under(stone.at).raw()
        {
            continue;
        }
        let falling = stone.vel.y.raw() < 0;
        let r = arena.resolve_sized(
            stone.at,
            stone.vel,
            true,
            stone.radius(),
            stone.standing_height(),
        );
        stone.at = r.pos;
        stone.vel = r.vel;
        // Come to rest: an aloft stone is an ordinary one from here on, and
        // a meteor has arrived.
        if falling && stone.vel.y.raw() == 0 {
            stone.aloft = false;
            if stone.meteor {
                let half = stone.standing_height().mul(Fx::ratio(1, 2));
                landed[index] = Some(V3::new(stone.at.x, stone.at.y.add(half), stone.at.z));
                *slot = None;
                continue;
            }
        }
        if r.wall {
            // Hitting a wall is a collision, not a glance: the resolver above
            // only zeroes the component that was driving the stone into the
            // wall, which on its own leaves a diagonally-kicked stone free to
            // keep sliding along the wall at whatever speed it had sideways --
            // `launch_decel` has no idea a wall was ever there and would
            // otherwise keep paying out from the kick's own distance budget
            // regardless. Cutting the remaining speed the same way two
            // stones knocking into each other do, and ending the launch,
            // hands the rest of it to ordinary friction below -- a real stop
            // rather than a slow creep along the wall.
            stone.vel.x = stone.vel.x.mul(t::stone_knock_damp());
            stone.vel.z = stone.vel.z.mul(t::stone_knock_damp());
            stone.launched = false;
        }
        if stone.launched {
            // A kicked stone dies off on its own schedule, not the ambient
            // friction every other stone rubs to a halt with -- see
            // `launch_decel`.
            launch_decel(stone);
        } else if stone.vel.y.raw() == 0 {
            // A stone that is not falling is resting on something, and a
            // resting stone rubs to a halt. Without this a knocked stone
            // slides until it finds a wall, which makes the knock a delivery
            // rather than a shove.
            stone.vel.x = stone.vel.x.mul(t::stone_friction());
            stone.vel.z = stone.vel.z.mul(t::stone_friction());
        }
    }

    // Whoever a fast stone swept past this frame, caught against positions
    // from *before* anyone moves. `resolve_body` keeps a body from ever
    // penetrating a solid, which is right for a wall and wrong for a check
    // that reads "did this connect" -- it would otherwise push a standing
    // fighter out to exactly the boundary every single frame, so a kicked
    // stone could close the whole arena on someone and never once measure as
    // closer than `reach`.
    knock_touch(&mut field, players);

    scatter(players, &field);
    landed
}

/// A launched stone catching a fighter on its way past. See `step`'s comment
/// on why this runs here rather than alongside the churn/eruption checks in
/// `touch`.
fn knock_touch(field: &mut Field, players: &mut [Player; MAX_PLAYERS]) {
    for (index, slot) in field.iter_mut().enumerate() {
        let Some(stone) = slot else { continue };
        let reach = t::body_radius().add(stone.radius());
        if !stone.launched {
            continue;
        }
        let owner = owner_of(index);
        for (i, p) in players.iter_mut().enumerate() {
            if i as u8 == owner || p.health <= 0 || p.untouchable() || stone.knock_struck.has(i) {
                continue;
            }
            let apart = V3::new(p.pos.x.sub(stone.at.x), Fx::ZERO, p.pos.z.sub(stone.at.z));
            if apart.flat_len().raw() >= reach.raw() {
                continue;
            }

            // Speed *relative to the target* -- the same quantity `knock`
            // hands between two stones -- so a stone barely still moving does
            // not read as a hit just because it once was fast.
            let dir = apart.normalized();
            let closing = stone.vel.sub(p.vel).dot(dir);
            if closing.raw() <= t::bolt_knock_min_speed().raw() {
                continue;
            }
            stone.knock_struck.set(i);
            let dmg = closing
                .mul(Fx::from_int(t::bolt_knock_damage_per_speed()))
                .to_int()
                .max(0);
            crate::credit::seen(owner as usize, p.wound(dmg));
            p.action = Action::Stagger {
                left: t::bolt_knock_stagger(),
            };
            let push = dir.scale(closing.mul(t::bolt_knock_push()));
            p.vel.x = push.x;
            p.vel.z = push.z;
        }
    }
}

/// Two stones sharing space. The shorter way out wins.
fn meet(mut a: Structure, mut b: Structure) -> (Structure, Structure) {
    let span = a.radius().add(b.radius());
    let apart = V3::new(b.at.x.sub(a.at.x), Fx::ZERO, b.at.z.sub(a.at.z));
    let flat = apart.flat_len();
    if flat.raw() >= span.raw() {
        return (a, b);
    }
    let (a_top, b_top) = (a.top(), b.top());
    if a_top.raw() <= b.at.y.raw() || b_top.raw() <= a.at.y.raw() {
        return (a, b);
    }

    let side = span.sub(flat);
    // How far each would have to climb to stand clear on top of the other.
    let b_climbs = a_top.sub(b.at.y);
    let a_climbs = b_top.sub(a.at.y);

    // Two stones sharing a centre exactly have no sideways to separate along,
    // so the way out is up -- the same reason `resolve_body` sends a fighter
    // upward out of one.
    if flat.raw() == 0 || b_climbs.min(a_climbs).raw() <= side.raw() {
        // Up. Always the one already nearer the other's top, and never the
        // other way about -- pushing the lower one down would drive it into the
        // floor it is standing on.
        if b_climbs.raw() <= a_climbs.raw() {
            ride(&mut b, &a, apart);
        } else {
            ride(&mut a, &b, V3::ZERO.sub(apart));
        }
    } else {
        knock(&mut a, &mut b, apart.normalized(), side);
    }
    (a, b)
}

/// Put `rider` on top of `under`, moving at whatever speed that top is moving.
///
/// A still surface only stops the fall — the rider has landed. A climbing one
/// **throws** it: straight up if it sits square on the middle, and increasingly
/// outward the further off centre it sits, because a boulder coming up under
/// the edge of another flips it clear rather than balancing it there. That is
/// the only thing on the field that gives a stone horizontal speed today, and
/// it is what makes one stone knocking into another something you can actually
/// make happen.
fn ride(rider: &mut Structure, under: &Structure, offset: V3) {
    rider.at.y = under.top();
    let climb = under.surface_speed().mul(t::stone_lift());
    if climb.raw() <= 0 {
        if rider.vel.y.raw() < 0 {
            rider.vel.y = Fx::ZERO;
        }
        return;
    }
    rider.vel.y = climb.max(rider.vel.y);

    let span = rider.radius().add(under.radius());
    let out = climb.mul(offset.flat_len().div(span));
    let away = offset.normalized();
    // Set rather than added: the rider is standing on a moving surface for as
    // long as the burst lasts, not being hit by it once a frame.
    rider.vel.x = away.x.mul(out);
    rider.vel.z = away.z.mul(out);
}

/// Two stones meeting sideways.
///
/// They separate evenly, the closing speed is handed across, and both keep less
/// than they brought. The damping is what makes a knock cost something: without
/// it one stone could be relayed the length of the arena through the others.
fn knock(a: &mut Structure, b: &mut Structure, away: V3, overlap: Fx) {
    let push = away.scale(overlap.mul(Fx::ratio(1, 2)));
    a.at = a.at.sub(push);
    b.at = b.at.add(push);

    let closing = a.vel.sub(b.vel).dot(away);
    if closing.raw() <= 0 {
        return;
    }
    let handed = away.scale(closing.mul(t::stone_knock_handed()));
    a.vel = a.vel.sub(handed);
    b.vel = b.vel.add(handed);
    for stone in [a, b] {
        stone.vel.x = stone.vel.x.mul(t::stone_knock_damp());
        stone.vel.z = stone.vel.z.mul(t::stone_knock_damp());
    }
}

// ---------------------------------------------------------------------------
// The Elementalist's auto, aimed through a stone
// ---------------------------------------------------------------------------
//
// See `docs/design/kits/elementalist.md`. Bolt reads what it is aimed
// through: a structure in the way is not a fighter to poke, it is terrain to
// kick -- fast at first, dying off over the back quarter of its travel, and
// hurting whoever it is still moving fast enough to catch.

/// Ease a kicked stone's speed down over the back of its travel, and let it
/// go once that travel is spent.
///
/// A stone friction alone would not do: friction only fires once a stone is
/// resting, and a kicked stone is briefly airless-fast and grounded at once.
/// This is the shot's own schedule, keyed to *distance travelled* rather than
/// frames, so retuning the range moves the whole shape with it the same way
/// the structure rise curve does for the telegraph.
fn launch_decel(stone: &mut Structure) {
    let travelled = V3::new(
        stone.at.x.sub(stone.launch_from.x),
        Fx::ZERO,
        stone.at.z.sub(stone.launch_from.z),
    )
    .flat_len();
    let range = t::bolt_knock_range().max(Fx::ratio(1, 10));
    let progress = travelled.div(range);
    if progress.raw() >= Fx::ONE.raw() {
        // Spent. An ordinary stone from here on, subject to ordinary friction.
        stone.launched = false;
        return;
    }

    let start = t::bolt_knock_decel_start();
    if progress.raw() <= start.raw() {
        return; // full speed until the last stretch
    }
    let span = Fx::ONE.sub(start).max(Fx::ratio(1, 100));
    let eased = crate::math::smoothstep(progress.sub(start).div(span));
    let retain = Fx::ONE.sub(eased);

    // A ceiling, not a floor: collisions with other stones already cost this
    // one speed, and the decel should never hand any of that back.
    let allowed = t::bolt_knock_speed().mul(retain);
    let speed = V3::new(stone.vel.x, Fx::ZERO, stone.vel.z).flat_len();
    if speed.raw() > allowed.raw() && speed.raw() > 0 {
        let scale = allowed.div(speed);
        stone.vel.x = stone.vel.x.mul(scale);
        stone.vel.z = stone.vel.z.mul(scale);
    }
}

/// Kick the stone at `index` (as `aim::Contact::Stone` reports it) forward
/// along `dir` at the shot's launch speed.
///
/// `dir` is the shot's real, three-dimensional aim -- pitch included, not
/// flattened -- so a structure struck while aiming above the horizon takes
/// some of that speed upward instead of only forward. Aimed level or below,
/// there is nothing to add: a kick cannot drive a stone through the floor, so
/// only the case that means something changes anything.
///
/// Resets its own strike record rather than touching `struck`: a stone that
/// already erupted once is still fair game to hurt someone when it is kicked,
/// because the kick is a different event.
pub fn kick(players: &mut [Player; MAX_PLAYERS], index: usize, dir: V3) {
    shove(players, index, dir, t::bolt_knock_speed());
}

/// The same kick at a speed of the caller's choosing.
///
/// The beam's kick is the reference speed; the Gale's push is a share of it
/// scaled by how much of itself the disc has become (`tuning::gale_stone_push`).
/// One launch path for both, so a stone pushed by the disc dies off, hits and
/// hands over speed exactly the way a kicked one does.
pub fn shove(players: &mut [Player; MAX_PLAYERS], index: usize, dir: V3, speed: Fx) {
    let mut field = gather(players);
    if let Some(stone) = field[index].as_mut() {
        stone.launched = true;
        stone.launch_from = stone.at;
        stone.knock_struck = Fighters::EMPTY;
        stone.vel.x = dir.x.mul(speed);
        stone.vel.z = dir.z.mul(speed);
        if dir.y.raw() > 0 {
            stone.vel.y = dir.y.mul(speed);
        }
        // **A stone in the air can be driven down**, which a stone on the
        // floor cannot: there is no floor under it to drive it through. Shot
        // down out of the air, it is a meteor and shatters where it lands --
        // the earth jump's stone, Galed back down at somebody.
        if dir.y.raw() < 0 && stone.vel.y.raw() != 0 {
            stone.vel.y = stone.vel.y.min(dir.y.mul(speed));
            stone.meteor = true;
        }
    }
    scatter(players, &field);
}

/// Keep a fighter's aloft stones under her: their run is hers. Called for an
/// Elementalist in the air holding forward, and nothing else -- see
/// `state::World::advance`.
pub fn keep_under(players: &mut [Player; MAX_PLAYERS], owner: usize) {
    let run = players[owner].vel;
    let Mechanic::Structures(mut slots) = players[owner].mechanic else {
        return;
    };
    for stone in slots.iter_mut().flatten() {
        if stone.aloft {
            stone.vel.x = run.x;
            stone.vel.z = run.z;
        }
    }
    players[owner].mechanic = Mechanic::Structures(slots);
}

/// Somebody is standing on the stone at `index`: if it is aloft, it stops
/// travelling and only sinks.
pub fn bear(players: &mut [Player; MAX_PLAYERS], index: usize) {
    let mut field = gather(players);
    if let Some(stone) = field[index].as_mut().filter(|s| s.aloft) {
        stone.vel.x = Fx::ZERO;
        stone.vel.z = Fx::ZERO;
    }
    scatter(players, &field);
}

/// Drive the stone at `index` straight down at `speed`, to shatter where it
/// lands: the earth jump off a stone in the air.
pub fn drive_down(players: &mut [Player; MAX_PLAYERS], index: usize, speed: Fx) {
    let mut field = gather(players);
    if let Some(stone) = field[index].as_mut() {
        stone.vel = V3::new(Fx::ZERO, Fx::ZERO.sub(speed), Fx::ZERO);
        stone.meteor = true;
        stone.aloft = false;
    }
    scatter(players, &field);
}

/// Which of the field's stones a fighter is standing on top of, if any.
///
/// By the same skin the body resolve uses to say a body is grounded on one:
/// over its top, and within the arena's skin of it.
pub fn under(players: &[Player; MAX_PLAYERS], feet: V3) -> Option<usize> {
    under_in(&gather(players), feet)
}

/// [`under`], asked of a field already gathered.
pub fn under_in(field: &Field, feet: V3) -> Option<usize> {
    field.iter().enumerate().find_map(|(index, stone)| {
        let stone = (*stone)?;
        let apart = V3::new(stone.at.x.sub(feet.x), Fx::ZERO, stone.at.z.sub(feet.z));
        let over = apart.flat_len().raw() <= stone.radius().add(t::body_radius()).raw();
        // The arena's skin, widened by how far the stone moved this frame: a
        // body on a stone in the air is a frame behind it, and so is one on a
        // stone still erupting (2026-10-21), by its climb.
        let moving = if stone.phase() == Phase::Erupting {
            stone.vel.y.abs().max(stone.surface_speed().abs())
        } else {
            stone.vel.y.abs()
        };
        let skin = arena::SKIN.add(moving.mul(DT));
        let on = feet.y.sub(stone.top()).abs().raw() <= skin.raw();
        (over && on && stone.standing_height().raw() > 0).then_some(index)
    })
}

/// Remove the stone at `index` outright, and say where its middle was.
///
/// The Elementalist's Cataclysm breaks a structure rather than moving it --
/// see `docs/design/kits/elementalist.md`. Everything else that ever happens
/// to a stone displaces it; the cap-of-three eviction is otherwise the only
/// way one leaves the field, and that only ever happens to the fighter's own
/// oldest. This is the one place combat actually destroys one.
///
/// **The middle, not `at`.** `at` is the stone's base, on the floor -- fine
/// for everything else here, which tests a whole standing volume against it,
/// but wrong for a single point a spray of debris radiates from: a piece
/// aimed level or down would leave that point already inside the ground.
/// Cataclysm's own blast is the one caller that wants a point rather than a
/// volume, so it gets the point that is actually inside the thing that broke.
///
/// **Not a planted shield.** It stops Cataclysm like any solid and is not
/// broken by it: the wall is bypass-only, per `bulwark-v2.md`, and a wall the
/// opponent could break would spend the Bulwark's weight for him.
pub fn destroy(players: &mut [Player; MAX_PLAYERS], index: usize) -> Option<V3> {
    if !matches!(
        players[owner_of(index) as usize].mechanic,
        Mechanic::Structures(_)
    ) {
        return None;
    }
    let mut field = gather(players);
    let at = field[index].take().map(|s| {
        let half = s.standing_height().mul(Fx::ratio(1, 2));
        V3::new(s.at.x, s.at.y.add(half), s.at.z)
    });
    scatter(players, &field);
    at
}

// ---------------------------------------------------------------------------
// Raising one
// ---------------------------------------------------------------------------

/// Put a structure into a fighter's mechanic, collapsing the oldest if the cap
/// is already full.
///
/// **The cap is the resource** — `class::MAX_STRUCTURES`, and spending it is
/// what makes hoarding stones cost you new ones. This is here rather than
/// beside either of the two things that raise one — the mechanic key, and
/// Landfall — because a second copy of "and if there are already three" is how
/// one of them ends up quietly not spending it.
pub fn raise(p: &mut Player, stone: Structure) -> Option<usize> {
    let Mechanic::Structures(mut slots) = p.mechanic else {
        return None;
    };
    let slot = match slots.iter().position(|s| s.is_none()) {
        Some(free) => {
            slots[free] = Some(stone);
            free
        }
        None => {
            slots.rotate_left(1);
            slots[MAX_STRUCTURES - 1] = Some(stone);
            MAX_STRUCTURES - 1
        }
    };
    p.mechanic = Mechanic::Structures(slots);
    Some(slot)
}

/// Set fire to the stone at `index`, for `tuning::lit_stone_life`.
pub fn light(players: &mut [Player; MAX_PLAYERS], index: usize) {
    let mut field = gather(players);
    if let Some(stone) = field[index].as_mut() {
        stone.lit = t::lit_stone_life();
    }
    scatter(players, &field);
}

/// Set fire to every stone whose base is within `radius` of `at`.
pub fn light_within(players: &mut [Player; MAX_PLAYERS], at: V3, radius: Fx) {
    let inside = within(players, at, radius);
    for (index, hit) in inside.into_iter().enumerate() {
        if hit {
            light(players, index);
        }
    }
}

/// Set fire to every stone a column of fire touches: `radius` wide, from
/// `foot` up `height`, against each stone's own column as it stands now.
///
/// What "fire on a stone lights it" means since 2026-10-18, from play:
/// **every** contact, for as long as the fire and the stone share space --
/// not only the pillar's footprint on the frame it was cast. A stone raised
/// into a standing pillar, or one a tornado runs over, catches.
pub fn light_touching(players: &mut [Player; MAX_PLAYERS], foot: V3, radius: Fx, height: Fx) {
    let field = gather(players);
    for (index, slot) in field.iter().enumerate() {
        let Some(s) = slot else { continue };
        let apart = V3::new(s.at.x.sub(foot.x), Fx::ZERO, s.at.z.sub(foot.z));
        let touches = crate::math::wide_flat_len(apart).raw() <= radius.add(s.radius()).raw()
            && foot.y.raw() <= s.top().raw()
            && foot.y.add(height).raw() >= s.at.y.raw();
        if touches {
            light(players, index);
        }
    }
}

/// [`light_touching`] for a strip of fire: every stone the segment from `a`
/// to `b`, `radius` thick, touches.
pub fn light_along(players: &mut [Player; MAX_PLAYERS], a: V3, b: V3, radius: Fx) {
    let field = gather(players);
    for (index, slot) in field.iter().enumerate() {
        let Some(s) = slot else { continue };
        let base = V3::new(s.at.x, s.at.y.sub(radius), s.at.z);
        let tall = s.standing_height().add(radius).add(radius);
        if crate::math::segment_meets_column(a, b, base, s.radius().add(radius), tall) {
            light(players, index);
        }
    }
}

/// Is the stone at `index` on fire?
pub fn is_lit(players: &[Player; MAX_PLAYERS], index: usize) -> bool {
    gather(players)[index].is_some_and(|s| s.lit > 0)
}

/// Send the stone at `index` straight up at `speed`, as an Updraft does. Not
/// a launch: it goes up and comes down where it was, and a stone coming down
/// hurts nobody -- what it is for is being earth in the air, where the beam
/// can kick it down on to somebody.
pub fn loft(players: &mut [Player; MAX_PLAYERS], index: usize, speed: Fx) {
    let mut field = gather(players);
    if let Some(stone) = field[index].as_mut() {
        stone.vel.y = stone.vel.y.max(speed);
    }
    scatter(players, &field);
}

/// Drive the stone at `index` down at `speed`, as a Downdraft does to one
/// that is off the floor.
pub fn press(players: &mut [Player; MAX_PLAYERS], index: usize, speed: Fx) {
    let mut field = gather(players);
    if let Some(stone) = field[index].as_mut() {
        stone.vel.y = stone.vel.y.min(Fx::ZERO.sub(speed));
    }
    scatter(players, &field);
}

/// Is the stone at `index` resting on something, rather than in the air?
pub fn resting(players: &[Player; MAX_PLAYERS], index: usize) -> bool {
    let field = gather(players);
    field[index].is_some_and(|s| s.vel.y.raw() == 0)
}

/// Every stone whose base is within `radius` of `at`, flat, as `aim` counts
/// them.
pub fn within(players: &[Player; MAX_PLAYERS], at: V3, radius: Fx) -> [bool; MAX_STONES] {
    let field = gather(players);
    std::array::from_fn(|i| {
        field[i].is_some_and(|s| {
            let apart = V3::new(s.at.x.sub(at.x), Fx::ZERO, s.at.z.sub(at.z));
            apart.flat_len().raw() <= radius.add(s.radius()).raw()
        })
    })
}

/// Move the stone at `index` (as `aim::Contact::Stone` counts them) to `to`,
/// settled on whatever is under that spot, and let it erupt there.
///
/// Fissure's end: the stone she held churning at one place comes up at the
/// far end of the crack instead. It is the same stone -- same slot, same
/// rise curve -- so the cap is not spent twice and the eruption's damage and
/// stagger are the ordinary ones. Its own eruption record is reset, because
/// arriving somewhere new is a new chance to catch somebody.
pub fn relocate_and_erupt(
    players: &mut [Player; MAX_PLAYERS],
    index: usize,
    to: V3,
    arena: &Terrain,
) {
    let mut field = gather(players);
    let settled = crate::aim::settle(to, &field, arena);
    if let Some(stone) = field[index].as_mut() {
        stone.at = settled;
        stone.vel = V3::ZERO;
        stone.struck = Fighters::EMPTY;
        // Off the churn's last frame and into the eruption: the next `step`
        // carries it out of the ground.
        while stone.phase() == Phase::Churning && stone.age < stone.rise {
            stone.age += 1;
        }
    }
    scatter(players, &field);
}

/// Carry the stone at `index` to `to`, settled on what is under it, without
/// touching its rise: Fissure's surge brings it up out of the ground *while*
/// it slides, so it keeps erupting on its own clock as it goes.
pub fn slide_to(players: &mut [Player; MAX_PLAYERS], index: usize, to: V3, arena: &Terrain) {
    let mut field = gather(players);
    let mut others = field;
    others[index] = None;
    let settled = crate::aim::settle(to, &others, arena);
    if let Some(stone) = field[index].as_mut() {
        stone.at = settled;
        stone.vel = V3::ZERO;
    }
    scatter(players, &field);
}

// ---------------------------------------------------------------------------
// Stones against fighters
// ---------------------------------------------------------------------------

/// **[`resolve_body`] after the terrain's own answer `r`, and the stone gives
/// way where the two cannot both be had.**
///
/// The rock pushes a body into the stone, the stone pushes it back into the
/// rock, and a body between them went nowhere, whatever it pressed: a corner
/// of the mountain and an Elementalist's own stone held her (2026-12-23). So
/// where a stone moves a body sideways, the rock is asked again, and the
/// stone after it, a few times. Wedged in a gap that narrows, each answer is a
/// little further out than the last, and the stone holds. Where the two only
/// hand her back and forth between the same two spots, she is let through the
/// stone, and the rock's answer stands.
pub fn resolve_against(
    field: &Field,
    arena: &Terrain,
    r: arena::Resolved,
    was_grounded: bool,
) -> arena::Resolved {
    /// The most times each is asked, and how near to agreeing is agreeing.
    const ROUNDS: usize = 12;
    const AGREED: Fx = Fx::ratio(1, 50);
    /// Back where it was a round ago, but for the arithmetic: a millimetre.
    const AGAIN: Fx = Fx::ratio(1, 1000);
    /// How far aside she is tried, to see if she is held or only balanced.
    const NUDGE: Fx = Fx::ratio(1, 20);
    let first = resolve_body(field, r.pos, r.vel, r.grounded, was_grounded);
    let moved = |a: V3, b: V3| V3::new(a.x.sub(b.x), Fx::ZERO, a.z.sub(b.z)).flat_len();
    let mut at = first.pos;
    if moved(at, r.pos).raw() == 0 {
        return first;
    }
    for _ in 0..ROUNDS {
        let rock = arena.resolve(at, V3::ZERO, first.grounded).pos;
        if moved(rock, at).raw() <= AGREED.raw() {
            return first;
        }
        let next = resolve_body(field, rock, V3::ZERO, first.grounded, first.grounded).pos;
        if moved(rock, next).raw() <= AGREED.raw() {
            return first;
        }
        if moved(next, at).raw() <= AGAIN.raw() {
            // Held, or only balanced: between a flat wall and a round stone
            // there is one spot where the two are square to each other, and a
            // step aside slides her out of it. Nudged aside, a body that is
            // held comes back.
            let across = V3::new(rock.z.sub(at.z), Fx::ZERO, at.x.sub(rock.x)).normalized();
            let slides = [across, across.scale(Fx::ONE.neg())]
                .into_iter()
                .any(|side| {
                    let to = at.add(side.scale(NUDGE));
                    let rock = arena.resolve(to, V3::ZERO, first.grounded).pos;
                    let out =
                        resolve_body(field, rock, V3::ZERO, first.grounded, first.grounded).pos;
                    out.sub(at).dot(side) > NUDGE
                });
            return if slides { first } else { r };
        }
        at = next;
    }
    first
}

/// Push a fighter out of the stones, and tell them what they are standing on.
///
/// The arena's least-penetration rule against a cylinder instead of a box. A
/// stone is a wall the Elementalist made, so it stops you like a wall and holds
/// you up like a platform, and a climbing one takes you with it.
pub fn resolve_body(
    field: &Field,
    mut pos: V3,
    mut vel: V3,
    mut grounded: bool,
    was_grounded: bool,
) -> arena::Resolved {
    let height = t::body_height();

    for stone in field.iter().flatten() {
        let reach = t::body_radius().add(stone.radius());
        let top = stone.top();
        let feet = pos.y;
        let head = pos.y.add(height);
        if head.raw() <= stone.at.y.raw() || feet.raw() >= top.raw() {
            continue;
        }
        let apart = V3::new(pos.x.sub(stone.at.x), Fx::ZERO, pos.z.sub(stone.at.z));
        let flat = apart.flat_len();
        if flat.raw() >= reach.raw() {
            continue;
        }

        let side = reach.sub(flat);
        let step_up = top.sub(feet);
        let duck_under = head.sub(stone.at.y);

        // Dead centre there is no sideways to be pushed, and a body with
        // nowhere to go is a body stuck inside a stone. The vertical way out
        // always exists, and it is the one a fighter wants anyway: a stone that
        // lands on you should put you on top of it.
        if flat.raw() > 0 && step_up.min(duck_under).raw() > side.raw() {
            // Out the side. Only the speed *into* the stone is spent, so a
            // fighter slides around one instead of sticking to it.
            let away = apart.normalized();
            pos.x = pos.x.add(away.x.mul(side));
            pos.z = pos.z.add(away.z.mul(side));
            let into = vel.x.mul(away.x).add(vel.z.mul(away.z));
            if into.raw() < 0 {
                vel.x = vel.x.sub(away.x.mul(into));
                vel.z = vel.z.sub(away.z.mul(into));
            }
        } else if step_up.raw() <= duck_under.raw() {
            pos.y = top;
            let climb = stone.surface_speed().mul(t::stone_lift());
            if climb.raw() > vel.y.raw() {
                // Carried. A stone erupting under your feet is the class's way
                // up, and it has to hand over real speed or it is a lift in a
                // game that is about jumping.
                vel.y = climb;
            } else if vel.y.raw() < 0 {
                vel.y = Fx::ZERO;
            }
            // **Grounded even when she is outrunning it, and that is the
            // structure jump.**
            //
            // The obvious-looking rule is that a surface you are rising faster
            // than is not holding you up, so a fighter who has already jumped
            // off an erupting stone should read as airborne. It was tried on
            // 2026-09-17 and reverted the same day, because what it actually
            // deletes is the technique the class is built around -- see
            // `docs/design/feel-log.md`.
            //
            // The stone's top **is** under her feet: that is why this branch
            // ran. A body standing on a surface can jump off it, and the jump
            // is level-triggered so that holding space hops the moment you
            // land. Put those together and an eruption that catches up with a
            // fighter mid-rise hands her another takeoff -- and a second stone
            // raised a few frames behind the first hands her a third. That is
            // the double structure jump, and it is not the double jump
            // `docs/design/README.md` §4 rules out: that question is about
            // space doing something with **nothing under you**, and this is a
            // surface, placed by an ability, that costs structure slots and a
            // frame-tight read of two eruptions to put there.
            //
            // The height is bounded by how fast the eruption climbs -- the
            // `stones` family in the Oven, and `structure_rise` in particular
            // -- and that is where it is tuned. Nothing here is an exception
            // case.
            grounded = true;
        } else {
            pos.y = stone.at.y.sub(height);
            if vel.y.raw() > 0 {
                vel.y = Fx::ZERO;
            }
        }
    }

    // Resolved exactly on to a surface, there is nothing left to collide with
    // next frame, so without a skin a fighter standing on a stone reads as
    // airborne every other frame. Same tolerance the arena uses for its own
    // platforms.
    if !grounded && was_grounded && vel.y.raw() <= 0 && standing_on(field, pos) {
        grounded = true;
    }

    // **On a moving stone, on it.** A stone that is still climbing but slowing
    // -- an eruption's tail, the earth jump's stone coming to its stop --
    // leaves the speed it carried her at in her `vel`, so she drifts a hair
    // clear of the top every frame and reads as airborne every few: a click
    // there is an air move, which on the earth click is Landfall slamming her
    // back to the floor (the person's report, 2026-10-09). Somebody who was
    // standing on it and is not moving away from it faster than a jump does
    // is put back on the top, at its speed. A jump is the one thing that
    // leaves it: half a jump clear of the stone's own climb.
    if !grounded && was_grounded {
        if let Some(stone) = riding(field, pos) {
            let climb = stone.surface_speed().mul(t::stone_lift()).max(Fx::ZERO);
            let away = vel.y.sub(climb);
            if away.raw() <= t::jump_speed().mul(Fx::ratio(1, 2)).raw() {
                pos.y = stone.top();
                vel.y = climb;
                grounded = true;
            }
        }
    }

    // A fighter sliding off the side of a stone is not a wall contact in the
    // sense `stones::step` cares about -- that flag is for a *stone* meeting
    // the arena, not a body meeting a stone.
    arena::Resolved {
        pos,
        vel,
        grounded,
        wall: false,
        wall_normal: V3::ZERO,
        bank: V3::ZERO,
    }
}

/// The stone a body is on or just over, by the skin widened by how far the
/// stone moved this frame (the same widening [`under`] uses): a body on a
/// stone that is moving is a frame behind it.
fn riding(field: &Field, pos: V3) -> Option<Structure> {
    field.iter().flatten().copied().find(|stone| {
        let reach = t::body_radius().add(stone.radius());
        let apart = V3::new(pos.x.sub(stone.at.x), Fx::ZERO, pos.z.sub(stone.at.z));
        let skin = arena::SKIN.add(stone.vel.y.abs().add(stone.surface_speed().abs()).mul(DT));
        apart.flat_len().raw() < reach.raw()
            && pos.y.sub(stone.top()).abs().raw() <= skin.raw()
            && stone.standing_height().raw() > 0
    })
}

/// Is there a stone directly beneath the feet?
fn standing_on(field: &Field, pos: V3) -> bool {
    field.iter().flatten().any(|stone| {
        let reach = t::body_radius().add(stone.radius());
        let apart = V3::new(pos.x.sub(stone.at.x), Fx::ZERO, pos.z.sub(stone.at.z));
        apart.flat_len().raw() < reach.raw()
            && pos.y.sub(stone.top()).abs().raw() <= arena::SKIN.raw()
    })
}

/// What it costs to be standing where a stone is coming up.
///
/// Runs after both fighters have moved, like the persistent effects do, so
/// being knocked on to a stone costs you the same as walking on to it.
pub fn touch(players: &mut [Player; MAX_PLAYERS]) {
    let mut field = gather(players);

    for (index, slot) in field.iter_mut().enumerate() {
        let Some(stone) = slot else { continue };
        let reach = t::body_radius().add(stone.radius());
        let owner = owner_of(index);
        for (i, p) in players.iter_mut().enumerate() {
            // A stone never touches the fighter who raised it. She raises them
            // under her own feet on purpose, and a class that staggers itself
            // doing the thing it is for is not a class.
            if i as u8 == owner || p.health <= 0 {
                continue;
            }
            let apart = V3::new(p.pos.x.sub(stone.at.x), Fx::ZERO, p.pos.z.sub(stone.at.z));
            if apart.flat_len().raw() >= reach.raw() {
                continue;
            }
            // A lit stone is a stove: standing on it burns, on the effects'
            // own tick. Never its owner, like everything else a stone does.
            if stone.lit > 0
                && stone.lit % t::effect_tick_frames().max(1) == 0
                && p.pos.y.sub(stone.top()).abs().raw() <= arena::SKIN.raw()
            {
                crate::credit::seen(owner as usize, p.wound(t::lit_stone_burn()));
            }
            match stone.phase() {
                // The churn is felt through the floor, so jumping clears it.
                Phase::Churning => {
                    if p.grounded {
                        p.slow(t::slow_frames(), t::stone_churn_slow());
                    }
                }
                Phase::Erupting => {
                    // Feet at the top counts, and has to: the eruption pushes
                    // whoever was standing over it up on to itself, so a strict
                    // test would mean the stone only ever caught people it had
                    // already missed.
                    let caught = p.pos.y.raw() <= stone.top().raw()
                        && p.pos.y.add(t::body_height()).raw() > stone.at.y.raw();
                    if !caught || stone.already_struck(i) || p.untouchable() {
                        continue;
                    }
                    stone.struck.set(i);
                    crate::credit::seen(owner as usize, p.wound(t::stone_erupt_damage()));
                    p.action = Action::Stagger {
                        left: t::stone_erupt_stagger(),
                    };
                    // A slab levered out of the floor at an angle throws you
                    // along the angle. Zero on every ordinary stone, which
                    // comes up square and leaves you standing where you were
                    // -- see `Structure::slammed`, which is the one thing on
                    // the field that sets this.
                    //
                    // **Set, not added.** They are staggered as of the line
                    // above, so what is left of their own velocity is a thing
                    // that is already decaying and the shove is the whole of
                    // where they go next. Taking their feet off the floor with
                    // it is the same rule a launching hit follows.
                    if stone.erupt.len_sq().raw() > 0 {
                        p.vel = stone.erupt.scale(t::landfall_erupt());
                        p.grounded = false;
                    }
                }
                Phase::Standing => {}
            }
        }
    }

    scatter(players, &field);
}
