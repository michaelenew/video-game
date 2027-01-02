//! **The lake's beast** ([`super::homes::BEAST`], the owner 2027-01-02:
//! "swimming should be a nerve wracking moment, so perhaps there is something
//! big and nasty in the water that starts coming for you if you enter the
//! water, so ... it becomes a calculated choice where you have to judge the
//! distance to the water thing vs your swim speed").
//!
//! It is one of the table's own animals, the spined charger of the lake's knot (kind 15),
//! given three rules of its own and nothing else -- no record, no byte of the
//! pool: the same [`Live`](super::world::Live) any kind has.
//!
//! - **It is seen before anyone commits.** Awake, with nobody to go for, it
//!   **cruises** a ring round its home ([`cruise`], a function of the frame
//!   alone) with its back out of the water ([`super::actor::Actor::beast`]),
//!   and it wakes when a fighter is within `BredNear` of its home, like any
//!   sleeper: a walker on the shore sees a wake move in the deep.
//! - **It goes for a swimmer and for nobody on land** ([`sees`]): the only
//!   subjects it is given are fighters who are swimming -- over their heads in
//!   water, feet at its surface -- within `BeastSees` of it. A fighter who
//!   climbs out, or swims further off, is not there to be sensed, and it
//!   forgets where he was after `BreedMemory`, as any animal that senses does.
//! - **It is outswum by one who judges well**: it swims at `BeastPace` of a
//!   swimmer's own pace (under one), and it keeps to the water
//!   ([`super::actor::Actor::beast`] stops it as a body of the water is
//!   stopped), so a bank is the end of it.
//!
//! Damage is never denied: what it takes and deals back is the kind's own kit
//! (a bite, a stomp, a rush that floors), through the same `apply_hit`.
//!
//! Enforced by `tests/underfall_beast.rs`.

use super::actor::Actor;
use super::brain::{Brain, Choice};
use super::place::Place;
use super::senses::Subject;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;

/// Is this fighter swimming: over its head in water, feet in the surface?
/// What [`crate::water::afloat`] says of a player, asked of a subject.
fn swimming(place: &dyn Place, at: V3) -> bool {
    place.water_column(at).is_some_and(|(surface, bed)| {
        surface.sub(bed).raw() >= crate::tuning::water_swim_from().raw()
            && at.y.raw() <= surface.raw()
    })
}

/// **Keep what the beast may go for**: the fighters swimming within
/// `BeastSees` of it (flat), nobody else -- no fighter on land, no carcass.
/// Compacts `subjects` in place and returns how many are left.
pub fn sees(subjects: &mut [Subject], me: V3, place: &dyn Place) -> usize {
    let reach = crate::tuning::beast_sees();
    let mut kept = 0;
    for i in 0..subjects.len() {
        let s = subjects[i];
        if s.fallen
            || crate::math::wide_flat_dist(s.at, me).raw() > reach.raw()
            || !swimming(place, s.at)
        {
            continue;
        }
        subjects[kept] = s;
        kept += 1;
    }
    kept
}

/// **The beast's cruise** with nobody to go for: toward a point going round
/// its `home` once a lap (`BeastLap` frames, `BeastRound` metres wide), a
/// function of the frame alone so it costs the snapshot nothing. At the
/// point's own pace when near it, quicker from further back, so it never
/// stops on arriving and sets off again (as an animal of the lid's amble does).
pub fn cruise(brain: &mut Brain, me: &Actor, now: i32, home: V3, place: &dyn Place) -> Choice {
    let lap = crate::tuning::beast_lap().max(1);
    let ring = crate::tuning::beast_round();
    let turn = Fx::ratio(now.rem_euclid(lap), lap);
    let to = V3::new(
        home.x.add(cos_turns(turn).mul(ring)),
        me.at.y,
        home.z.add(sin_turns(turn).mul(ring)),
    );
    // The metres a second the point itself goes at, and how far behind it the
    // beast is, no more than the ring's width.
    let around = crate::math::turns_to_radians(Fx::ONE)
        .mul(ring)
        .mul(Fx::from_int(crate::TICK_HZ as i32))
        .div(Fx::from_int(lap));
    let behind = crate::math::wide_flat_dist(to, me.at).min(ring.max(Fx::ONE));
    // A pace goes as the root of the share it is asked for, so the share is
    // the square of the pace's.
    let pace = around
        .mul(behind)
        .div(me.gait_for(Fx::ONE).speed)
        .min(Fx::ONE);
    brain.amble(me, to, pace.mul(pace), place)
}
