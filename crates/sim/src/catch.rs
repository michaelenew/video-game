//! **Light catches, stone carries** (`docs/world/climb22/README.md`): the two
//! things that make the Underfall's climb forgiving.
//!
//! - **A slab rises while it is ridden** and goes back when it is left: a
//!   [`crate::drift::Kind::Ridden`] drift, whose place is [`World::lifts`].
//! - **A lit rest draws a faller back**: a fighter who has stood on a rest and
//!   is falling, well under their last footing, over the climb's ground, is
//!   carried back to it as light, unhurt. Holding crouch lets them fall.
//!
//! Where the rests and slabs are is level data ([`crate::underfall::seam`]).
//! The state is `World::lifts`, `Player::lit`, `Player::drawn` and
//! `Player::drawn_of`; none is a position.

use crate::arena::{Terrain, cm};
use crate::drift::{Drift, Hold, Kind, attached, lifted};
use crate::fixed::Fx;
use crate::input::Input;
use crate::math::{V3, smoothstep};
use crate::state::{Action, Ledge, MAX_PLAYERS, Phase, Player, World};
use crate::tuning as t;
use crate::underfall::seam;

/// How many ridden slabs a world keeps the clocks of.
pub const LIFTS: usize = 4;
/// Each slab's frames up its rise.
pub type Lifts = [u16; LIFTS];

/// Where else on a rest a faller is set down, if somebody stands at its
/// middle: in body widths from the middle.
const ASIDE: [(i32, i32); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];

impl Drift {
    /// **Moved by being ridden, not by the clock.**
    pub const fn ridden(&self) -> bool {
        matches!(self.kind, Kind::Ridden { .. })
    }

    /// The frames a ridden drift takes from the bottom to the top: nought for
    /// a clocked one.
    pub fn ride_frames(&self) -> u16 {
        let Kind::Ridden { speed, .. } = self.kind else {
            return 0;
        };
        let ease = t::lift_ease().max(1) as i32;
        // Wide, because a rise in metres times 6000 passes what `Fx` holds.
        let cm = self.travel.y.raw() as i64 * (crate::TICK_HZ as i64 * 100);
        let cruise = (cm / (speed.max(1) as i64 * Fx::ONE.raw() as i64)) as i32;
        // Never shorter than speeding up and slowing down again.
        (cruise + ease).max(2 * ease) as u16
    }

    /// How far from its first stop a ridden drift is with the clocks at
    /// `lifts`: speeding up, steady, and slowing for as long as it sped up.
    pub fn ridden_offset(&self, lifts: &Lifts) -> V3 {
        let Kind::Ridden { slot, .. } = self.kind else {
            return V3::ZERO;
        };
        let (whole, a) = (self.ride_frames() as i64, t::lift_ease().max(1) as i64);
        let p = (lifts[slot as usize % LIFTS] as i64).min(whole);
        let twice = if p < a {
            p * p
        } else if p <= whole - a {
            2 * a * p - a * a
        } else {
            2 * a * (whole - a) - (whole - p) * (whole - p)
        };
        let share = Fx::from_raw((twice * Fx::ONE.raw() as i64 / (2 * a * (whole - a))) as i32);
        self.travel.scale(share)
    }
}

/// How many frames a draw of this length takes: the knob's, or what keeps its
/// peak, one and a half times its mean, under the knob's speed.
pub fn draw_frames(far: Fx) -> u16 {
    let at_speed = (far.raw() as i64 * (crate::TICK_HZ as i64 * 3)
        / (t::catch_speed().raw().max(1) as i64 * 2)) as i32;
    (at_speed + 2).max(t::catch_draw() as i32) as u16
}

/// The share of what is left of its way that a draw covers in the frame with
/// `drawn` frames to go, out of `whole`: eased at both ends.
fn draw_share(whole: i32, drawn: i32) -> Fx {
    let done = whole - drawn;
    let now = smoothstep(Fx::ratio(done, whole));
    let next = smoothstep(Fx::ratio(done + 1, whole));
    let left = Fx::ONE.sub(now);
    if drawn <= 1 || left.raw() <= 0 {
        Fx::ONE
    } else {
        next.sub(now).div(left)
    }
}

/// Where a body being drawn is going, read off its last step: nothing else
/// keeps it.
fn heading_for(p: &Player) -> V3 {
    let share = draw_share(p.drawn_of.max(p.drawn) as i32, p.drawn as i32 + 1);
    if share.raw() <= 0 {
        return p.pos;
    }
    let step = p
        .vel
        .scale(Fx::ONE.div(Fx::from_int(crate::TICK_HZ as i32)));
    p.pos.add(step.scale(Fx::ONE.sub(share).div(share)))
}

/// **A frame of the way back**: eased at both ends, and worked out from where
/// the body is, so nothing about where it began is kept.
fn draw_back(p: &mut Player, spot: V3, lowest: Fx) {
    let share = draw_share(p.drawn_of.max(p.drawn) as i32, p.drawn as i32);
    let step = spot.sub(p.pos).scale(share);
    p.pos = if p.drawn <= 1 { spot } else { p.pos.add(step) };
    p.vel = step.scale(Fx::from_int(crate::TICK_HZ as i32));
    p.grounded = false;
    // No fall is counted, on the way or at the end of it.
    p.fall_over = lowest;
    p.drawn -= 1;
    if p.drawn == 0 {
        p.drawn_of = 0;
        p.vel = V3::ZERO;
        p.grounded = true;
        p.falling_from(spot.y);
    }
}

impl World {
    /// Where a drift is from its first stop, this frame.
    pub fn drift_offset(&self, d: &Drift) -> V3 {
        if d.ridden() {
            d.ridden_offset(&self.lifts)
        } else {
            d.offset(self.frame)
        }
    }

    /// **A drift's box this frame**, given in the world's coordinates.
    pub fn drift_box(&self, d: &Drift) -> crate::arena::Solid {
        lifted(d, self.drift_offset(d))
    }

    /// **A frame of the slabs' clocks**: each up while anybody rides it, back
    /// when nobody does, held while somebody is under it. Answers the clocks as
    /// they were, which is where the slabs were.
    pub(crate) fn tend_the_slabs(&mut self) -> Lifts {
        let before = self.lifts;
        // Only while the fight is on: a round that is over returns before
        // anybody is carried, and a slab must not leave its rider behind.
        if !self.valley.on || !matches!(self.phase, Phase::Fighting) {
            return before;
        }
        let o = self.map_origin();
        let r = t::body_radius();
        // A quarter of a metre: what is under the top is under the slab.
        let hair = Fx::from_raw(Fx::ONE.raw() >> 2);
        // The same seats `carry_riders` moves.
        let seats = self.drift_seats();
        for d in &crate::atlas::of(self.arena).drifts {
            let Kind::Ridden { slot, .. } = d.kind else {
                continue;
            };
            let slot = slot as usize % LIFTS;
            let d = d.moved(V3::ZERO.sub(o));
            let was = lifted(&d, d.ridden_offset(&before));
            let up = before[slot];
            let riding = self.players[seats.clone()].iter().any(|p| {
                if p.health <= 0 || p.drawn > 0 || p.aboard() {
                    return false;
                }
                match attached(p, &was) {
                    Some(Hold::On | Hold::Hanging) => true,
                    // Jumping on a slab on its way is riding it still.
                    _ => {
                        up > 0
                            && !p.grounded
                            && was.over(p.pos.x, p.pos.z, r)
                            && p.pos.y.raw() >= was.max.y.sub(hair).raw()
                            && p.pos.y.raw() < was.max.y.add(t::lift_over()).raw()
                    }
                }
            });
            if riding {
                self.lifts[slot] = up.saturating_add(1).min(d.ride_frames());
            } else if up > 0 {
                let mut next = self.lifts;
                next[slot] = up.saturating_sub(t::lift_back());
                let low = d.ridden_offset(&next).y.add(d.solid.min.y);
                let under = self.players[seats.clone()].iter().any(|p| {
                    p.health > 0
                        && p.drawn == 0
                        && was.over(p.pos.x, p.pos.z, r)
                        && p.pos.y.raw() < was.max.y.sub(hair).raw()
                        && p.pos.y.add(t::body_height()).add(hair).raw() > low.raw()
                });
                if !under {
                    self.lifts[slot] = next[slot];
                }
            }
        }
        before
    }

    /// Is this fighter's fall one the light takes up?
    fn falls_to_the_light(&self, i: usize, ground: &Terrain, input: Input) -> bool {
        let p = &self.players[i];
        if p.lit == 0
            || p.health <= 0
            || p.frozen > 0
            || p.grounded
            || p.aboard()
            || p.ledge.is_some()
            || p.vel.y.raw() >= 0
            || input.has(Input::CROUCH)
            || matches!(p.action, Action::Held { .. })
            || p.fall_over.raw() <= ground.lowest().raw()
        {
            return false;
        }
        // `fall_over` is the last footing less the free fall. Asked of where
        // this frame's step and the next would leave them, so that nothing
        // lands a hair past the free fall in between.
        let footing = p.fall_over.add(t::fall_free());
        let tick = p.vel.y.div(Fx::from_int(crate::TICK_HZ as i32));
        let ahead = p.pos.y.add(tick).add(tick);
        let here = p.pos.add(self.map_origin());
        if !seam::over(here) {
            return false;
        }
        // **A slide down the shaft's wall is a fall**, though a wall is
        // footing: without this the light waited for the whole slide. Only in
        // the shaft, and only well under the rest last lit.
        let rest = &seam::RESTS[(p.lit as usize).clamp(1, seam::RESTS.len()) - 1];
        let slid = p.sliding
            && here.y.raw() > cm(seam::SHAFT_FOOT).raw()
            && here.y.raw() < cm(rest.top).sub(t::catch_drop()).raw();
        slid || ahead.raw() < footing.sub(t::catch_drop()).raw()
    }

    /// **Light catches**: lights a rest for whoever stands on it, takes up a
    /// fighter who has lit one and is falling, and draws the taken ones back.
    /// A drawn fighter's buttons are not heard.
    pub(crate) fn tend_the_catch(&mut self, ground: &Terrain, inputs: &mut [Input; MAX_PLAYERS]) {
        if !(seam::LAID && self.valley.on && crate::underfall::is(self.arena)) {
            // Taken out of the Underfall mid-catch: nothing is held over.
            for p in &mut self.players {
                (p.lit, p.drawn, p.drawn_of) = (0, 0, 0);
            }
            self.lifts = [0; LIFTS];
            return;
        }
        let origin = self.map_origin();
        let seats = self.present();
        // A body and a little: nearer than that another is standing there.
        let r = t::body_radius();
        let width = r.add(r).add(r);
        for i in 0..seats {
            let p = self.players[i];
            let mut taken = false;
            if p.drawn == 0 {
                if p.grounded && p.health > 0 {
                    let feet = p.pos.add(origin);
                    if let Some(k) = seam::RESTS.iter().position(|r| r.holds(feet)) {
                        self.players[i].lit = k as u8 + 1;
                    }
                }
                if !self.falls_to_the_light(i, ground, inputs[i]) {
                    continue;
                }
                let p = &mut self.players[i];
                taken = true;
                p.action = Action::Free;
                p.haul = 0;
                p.ledge = Ledge::NONE;
                p.vel = V3::ZERO;
                p.sliding = false;
            }
            inputs[i].bits = 0;
            let lit = (self.players[i].lit as usize).clamp(1, seam::RESTS.len());
            let middle = seam::RESTS[lit - 1].middle().sub(origin);
            let spots = ASIDE.map(|(x, z)| {
                let aside = V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z));
                middle.add(aside.scale(width).add(aside.scale(width)))
            });
            let p = self.players[i];
            // Set down where nobody stands -- chosen only while there is way
            // left to ease a change into. Late in the draw it keeps to the
            // spot it is already heading for, so no last step jumps.
            let spot = if taken || p.drawn > p.drawn_of / 3 {
                spots
                    .iter()
                    .copied()
                    .find(|at| {
                        (0..seats).all(|j| {
                            let q = &self.players[j];
                            j == i || q.drawn > 0 || q.pos.sub(*at).len().raw() > width.raw()
                        })
                    })
                    .unwrap_or(middle)
            } else {
                let end = heading_for(&p);
                spots
                    .iter()
                    .copied()
                    .min_by_key(|at| at.sub(end).flat_len().raw())
                    .unwrap_or(middle)
            };
            if taken {
                let p = &mut self.players[i];
                p.drawn_of = draw_frames(spot.sub(p.pos).len());
                p.drawn = p.drawn_of;
            }
            draw_back(&mut self.players[i], spot, ground.lowest());
        }
    }
}
