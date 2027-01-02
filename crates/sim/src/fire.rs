//! **The camp fire's rest** (the coordinator's 'bonfire deal', on the owner's
//! words of 2027-01-02: "You're never disallowed from doing damage, but you
//! don't because the consequences of getting hit back are much worse").
//!
//! At Harrowgate's camp a fighter may **rest by the fire**: on the ground,
//! alive, within [`tuning::rest_reach`] of it, still (no faster than
//! [`tuning::rest_drift`], hands free), and staying for [`tuning::rest_dwell`]
//! frames. The rest completes once: the fighter's health is filled, and **the
//! first hunt's quarry is made whole at that same moment, at any distance**
//! (one rule: [`crate::breed::world::Pool::first_quarry_whole`]). So the fire
//! is a retreat that costs the fight's progress, never a way to whittle the
//! animal down. Repeatable: leave the reach (or move) and come back.
//!
//! **Not while fighting.** A rest cannot begin, and one under way starts over,
//! while the quarry is on a chase (anybody's), or stands within
//! `first_hunt_leash` of the seat, or the seat has been hit in the last
//! [`tuning::rest_lockout`] frames (`Player::bruised`, set in `Player::wound`).
//! The fire is reached by running, and the animal gives up a long way short of
//! it; a hit taken on the way costs a few seconds before the fire takes you.
//!
//! **Only while the hunt is laid, won or the plate is held** (`HarrowLaid`,
//! `HarrowWon`, `HarrowPlate`); it never changes the phase. Not in a course
//! (`standing_course`), not mid-flash (`becoming`).
//!
//! **The cue**: [`World::rested`] is the frames of the flare left (the fire
//! flares and a warm glow wraps the fighter: `game::camp`). No text. The sound
//! crate may read it later (`World::rested(i) == Some(flare_length)` is the
//! one-frame edge).

use crate::breed::world::FirstHunt;
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::{Action, World};
use crate::tuning;

/// **Where the fire burns**, map centimetres: the `Kind::Fire` row of
/// `harrow::camp` (held by `tests/camp_fire.rs`).
pub const FIRE: (i32, i32) = (-4600, 0);

fn fire_at() -> V3 {
    V3::new(crate::arena::cm(FIRE.0), Fx::ZERO, crate::arena::cm(FIRE.1))
}

impl World {
    /// **Is seat `i` by the fire and still enough to be resting**, whatever
    /// the fight: the fire's half of the conditions.
    pub fn at_camp_fire(&self, i: usize) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        self.is_present(i)
            && p.health > 0
            && p.grounded
            && p.becoming == 0
            && matches!(p.action, Action::Free)
            && crate::harrow::is(self.arena)
            && matches!(
                self.bred.first_hunt,
                FirstHunt::HarrowLaid | FirstHunt::HarrowWon | FirstHunt::HarrowPlate
            )
            && self.standing_course().is_none()
            && crate::math::wide_flat_dist(p.pos.add(self.map_origin()), fire_at())
                <= tuning::rest_reach()
    }

    /// **Is seat `i` in a fight** as far as the fire is concerned: hit within
    /// `rest_lockout` frames, or the first hunt's quarry is on a chase, or
    /// within its leash of the seat.
    pub fn fighting_at_fire(&self, i: usize) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        let origin = self.map_origin();
        p.bruised > 0
            || self.bred.first_quarry_engaged(
                std::iter::once(p.pos.add(origin)),
                tuning::first_hunt_leash(),
            )
    }

    /// **The one-frame and short cue**: frames left of the flare of the rest
    /// seat `i` has just taken, `None` when there is none. The fire flares and
    /// the fighter glows while it is `Some`; it is `Some(rest_flare())` on the
    /// frame the rest was taken.
    pub fn rested(&self, i: usize) -> Option<u8> {
        let left = self.players.get(i)?.rested;
        (left > 0).then_some(left)
    }

    /// Whether the fire is flaring for anybody now.
    pub fn fire_flaring(&self) -> bool {
        (0..self.players.len()).any(|i| self.rested(i).is_some())
    }

    /// **The dwell**, a seat at a time, once a frame at the top of the step
    /// (so a hit taken last frame has counted). Completing it heals the seat
    /// and the quarry together.
    pub(crate) fn tend_the_fire(&mut self) {
        if !crate::harrow::is(self.arena) {
            return;
        }
        let drift = tuning::rest_drift();
        let dwell = tuning::rest_dwell();
        let mut done = false;
        for i in 0..self.players.len() {
            let still = self.players[i].vel.flat_len() <= drift;
            let resting = self.at_camp_fire(i) && still && !self.fighting_at_fire(i);
            let p = &mut self.players[i];
            if !resting {
                p.rest = 0;
                continue;
            }
            // A rest taken is taken once: the seat stays at the top until it
            // stirs or leaves the reach, and then may take another.
            if p.rest == u8::MAX {
                continue;
            }
            p.rest += 1;
            if p.rest >= dwell {
                p.health = p.full_health();
                p.grey = 0;
                p.rested = tuning::rest_flare();
                p.rest = u8::MAX;
                done = true;
            }
        }
        if done {
            self.bred.first_quarry_whole();
        }
    }
}
