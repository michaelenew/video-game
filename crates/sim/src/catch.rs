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
//! The state is `World::lifts`, `Player::lit`, `Player::drawn`,
//! `Player::drawn_of` and `Player::drawn_way`; none is a position.

use crate::aim;
use crate::arena::{Terrain, cm};
use crate::drift::{Drift, Hold, Kind, attached, lifted};
use crate::fixed::Fx;
use crate::input::Input;
use crate::math::{
    V3, half, lines_miss, point_box_gap, segment_box, segment_box_gap, smoothstep, solid_in_box,
    wide_len,
};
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

/// How many sides of a rest a way may go up by: every other one of the
/// compass's thirty-two.
const SIDES: i32 = 16;

/// The most straight legs one choice asks the ground about: what bounds the
/// frame a draw begins.
const LEGS: u32 = 6 * SIDES as u32;

/// **Which way back**, in `Player::drawn_way`: nought straight, else the side
/// (1 to 16) it goes up by. [`UNDER`]: first out under the rest's stone to the
/// foot of that side; [`LEVEL`]: first out to it at her own height;
/// neither: straight to its head. [`AGAIN`]: chosen a second time already,
/// which is the last.
const SIDE: u8 = 0x1f;
const AGAIN: u8 = 0x20;
const UNDER: u8 = 0x40;
const LEVEL: u8 = 0x80;

/// **The way back to a rest**: the corners of it after the body, the last of
/// them the spot it is set down on. See [`way_back`].
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub at: [V3; 4],
    pub len: usize,
}

impl Way {
    pub fn points(&self) -> &[V3] {
        &self.at[..self.len]
    }

    /// How far it is along the way, from `from`.
    pub fn length(&self, from: V3) -> Fx {
        let mut last = from;
        let mut sum = Fx::ZERO;
        for &at in self.points() {
            sum = sum.add(wide_len(at.sub(last)));
            last = at;
        }
        sum
    }

    /// The point `far` along the way from `from`, and its end when the way is
    /// shorter.
    pub fn along(&self, from: V3, far: Fx) -> V3 {
        let mut last = from;
        let mut left = far;
        for &at in self.points() {
            let leg = wide_len(at.sub(last));
            if left.raw() < leg.raw() {
                return last.add(at.sub(last).scale(left.div(leg)));
            }
            left = left.sub(leg);
            last = at;
        }
        last
    }
}

/// Is there room for a body to go straight from `a` to `b` (feet), `margin`
/// clear of every stone to its sides, over its head and under its feet, and of
/// every slab **wherever it stands on its travel**?
fn open_between(ground: &Terrain, origin: V3, a: V3, b: V3, margin: Fx) -> bool {
    let d = b.sub(a);
    let far = wide_len(d);
    if far.raw() <= 0 {
        return true;
    }
    let tall = t::body_height();
    let mid = half(tall);
    let (nil, m) = (Fx::ZERO, margin);
    // Slabs first: the whole of their travel, as a box about their column.
    let grow = m.add(t::body_radius());
    let up = V3::new(nil, mid, nil);
    let thick = cm(seam::SLAB_THICK);
    for s in &seam::SLABS {
        let (x, z, h) = (cm(s.at.0), cm(s.at.1), cm(s.half));
        let lo = V3::new(x.sub(h), cm(s.top).sub(thick), z.sub(h)).sub(origin);
        let hi = V3::new(x.add(h), cm(s.top + s.rise), z.add(h)).sub(origin);
        // The body's middle against the box grown by half its height.
        let tall_by = V3::new(nil, mid, nil);
        let (low, high) = (lo.sub(tall_by), hi.add(tall_by));
        // Most columns are nowhere near: six compares before the search.
        let (from, to) = segment_box(a.add(up), b.add(up), grow);
        if to.x < low.x || from.x > high.x || to.y < low.y || from.y > high.y {
            continue;
        }
        if to.z < low.z || from.z > high.z {
            continue;
        }
        let near = segment_box_gap(a.add(up), b.add(up), low, high);
        // A body already nearer a column than that may leave it, only never
        // go nearer still.
        let held = grow.min(point_box_gap(a.add(up), low, high));
        if near.raw() < held.raw() {
            return false;
        }
    }
    let body = t::body_radius().add(m);
    let offsets = [
        V3::new(nil, mid, nil),
        V3::new(body, mid, nil),
        V3::new(body.neg(), mid, nil),
        V3::new(nil, mid, body),
        V3::new(nil, mid, body.neg()),
        V3::new(nil, m.neg(), nil),
        V3::new(nil, tall.add(m), nil),
        V3::new(nil, half(mid), nil),
        V3::new(nil, mid.add(half(mid)), nil),
        V3::new(body, tall, nil),
        V3::new(body.neg(), tall, nil),
        V3::new(nil, tall, body),
        V3::new(nil, tall, body.neg()),
    ];
    // The solids near the leg, asked for once.
    let (lo, hi) = segment_box(a, b, body.add(tall));
    ground
        .near(lo, hi)
        .all(|s| !solid_in_box(&s, lo, hi) || lines_miss(a, b, &offsets, &s))
}

/// The head of side `side`'s way up: the rest's reach and `CatchRound` out
/// from its middle, at the gate's height.
fn beside(origin: V3, k: usize, gate: V3, side: i32) -> V3 {
    let rest = &seam::RESTS[k.min(seam::RESTS.len() - 1)];
    let out = cm(rest.reach).add(t::catch_round());
    let middle = rest.middle().sub(origin);
    let d = V3::from_turns(Fx::ratio(side, SIDES));
    V3::new(
        middle.x.add(d.x.mul(out)),
        gate.y,
        middle.z.add(d.z.mul(out)),
    )
}

/// The height a way under rest `k` crosses at: under the thickest of its
/// stones, and a body under that.
fn under_of(origin: V3, k: usize) -> Fx {
    let rest = &seam::RESTS[k.min(seam::RESTS.len() - 1)];
    let middle = rest.middle().sub(origin);
    middle.y.sub(t::catch_under()).sub(t::body_height())
}

/// How far `p` is from the straight line from `a` to `b`.
fn off_leg(p: V3, a: V3, b: V3) -> Fx {
    segment_box_gap(a, b, p, p)
}

/// **The way a body at `from` is carried back to `spot` on rest `k`**, the way
/// `which` (`Player::drawn_way`, from [`choose_way`]): round, never through.
/// In the world's coordinates, worked out from where the body is and that byte
/// alone, with nothing asked of the ground.
///
/// The whole of it is: to a first point, **under** the rest's stone or **level**
/// with the body, at the foot of one side; up to the point **beside** the
/// rest, its reach and `CatchRound` out, at the gate's height; in to the
/// **gate**, `CatchGate` over the spot; and straight down on to the spot. What
/// of it is behind her already -- she is within `CatchTurn` of a later leg --
/// is left off. A straight way is the gate and the spot.
pub fn way_back(origin: V3, from: V3, spot: V3, k: usize, which: u8) -> Way {
    let gate = spot.add(V3::new(Fx::ZERO, t::catch_gate(), Fx::ZERO));
    let way = |pts: &[V3]| {
        let mut at = [spot; 4];
        at[..pts.len()].copy_from_slice(pts);
        Way { at, len: pts.len() }
    };
    let near = t::catch_turn();
    if off_leg(from, gate, spot).raw() < near.raw() {
        return way(&[spot]);
    }
    let side = (which & SIDE) as i32;
    if side == 0 {
        return way(&[gate, spot]);
    }
    let beside = beside(origin, k, gate, side - 1);
    if off_leg(from, beside, gate).raw() < near.raw() {
        return way(&[gate, spot]);
    }
    let flat = from.sub(beside).flat_len();
    let first = if which & UNDER != 0 {
        V3::new(beside.x, under_of(origin, k), beside.z)
    } else if which & LEVEL != 0 {
        V3::new(beside.x, from.y, beside.z)
    } else {
        beside
    };
    if which & (UNDER | LEVEL) == 0 || flat.raw() < near.raw() {
        way(&[beside, gate, spot])
    } else {
        way(&[first, beside, gate, spot])
    }
}

/// **Which way back**, asked when a draw begins (and at most once more, when
/// something has come into the way): straight if there is room for that; else
/// the shortest with room by one of eight sides, a body's width clear; else by
/// one of the other eight; else by any of the sixteen only just clear. A body
/// with no room anywhere -- or none found in [`LEGS`] legs -- goes down and out
/// under it.
pub fn choose_way(ground: &Terrain, origin: V3, from: V3, spot: V3, k: usize) -> u8 {
    let gate = spot.add(V3::new(Fx::ZERO, t::catch_gate(), Fx::ZERO));
    let under = under_of(origin, k);
    let r = t::body_radius();
    let wide = r.add(r);
    if open_between(ground, origin, from, gate, wide) {
        return 0;
    }
    // (margin, first side, step)
    let rounds = [
        (wide, 0, 2),
        (wide, 1, 2),
        (Fx::from_raw(r.raw() >> 2), 0, 1),
    ];
    let mut legs = 0;
    let mut clear = |a: V3, b: V3, margin: Fx| {
        legs += 1;
        legs <= LEGS && open_between(ground, origin, a, b, margin)
    };
    for (margin, start, step) in rounds {
        // Every way of this round and its length, shortest first.
        let mut tries = [(i32::MAX, 0u8); 3 * SIDES as usize];
        let mut n = 0;
        let mut side = start;
        while side < SIDES {
            let head = beside(origin, k, gate, side);
            let over = wide_len(gate.sub(head));
            let byte = side as u8 + 1;
            tries[n] = (wide_len(head.sub(from)).add(over).raw(), byte);
            if from.y.raw() < head.y.raw() {
                let level = V3::new(head.x, from.y, head.z);
                let out = wide_len(level.sub(from)).add(head.y.sub(from.y));
                tries[n + 1] = (out.add(over).raw(), byte | LEVEL);
            }
            if from.y.raw() < under.raw().saturating_add(t::body_height().raw()) {
                let low = V3::new(head.x, under, head.z);
                let climb = wide_len(low.sub(from)).add(head.y.sub(under));
                tries[n + 2] = (climb.add(over).raw(), byte | UNDER);
            }
            n += 3;
            side += step;
        }
        tries[..n].sort_unstable();
        // Each side's head to the gate is short and shared by its ways: asked
        // once.
        let (mut asked, mut open) = (0u32, 0u32);
        for &(length, which) in &tries[..n] {
            if length == i32::MAX {
                break;
            }
            let at = (which & SIDE) as i32 - 1;
            let head = beside(origin, k, gate, at);
            if asked & 1 << at == 0 {
                asked |= 1 << at;
                if clear(head, gate, margin) {
                    open |= 1 << at;
                }
            }
            if open & 1 << at == 0 {
                continue;
            }
            let first = if which & UNDER != 0 {
                V3::new(head.x, under, head.z)
            } else if which & LEVEL != 0 {
                V3::new(head.x, from.y, head.z)
            } else {
                head
            };
            if clear(from, first, margin) && (first == head || clear(first, head, margin)) {
                return which;
            }
        }
    }
    // Down and out under it: by the side nearest her own whose way up is
    // open, asked only just clear.
    let off = from.sub(spot);
    let along = |side: i32| {
        let d = V3::from_turns(Fx::ratio(side, SIDES));
        d.x.mul(off.x).add(d.z.mul(off.z)).raw()
    };
    let slim = Fx::from_raw(r.raw() >> 2);
    let up_is_open = |side: i32| {
        let head = beside(origin, k, gate, side);
        let low = V3::new(head.x, under, head.z);
        open_between(ground, origin, low, head, slim)
            && open_between(ground, origin, head, gate, slim)
    };
    let mut best = (0, i32::MIN);
    for side in 0..SIDES {
        if along(side) > best.1 && up_is_open(side) {
            best = (side, along(side));
        }
    }
    (best.0 as u8 + 1) | UNDER
}

/// **A frame of the way back**: along [`way_back`], eased at both ends, never
/// over `CatchSpeed`, steering at a point a little further along the way so
/// that its corners are rounded.
fn draw_back(p: &mut Player, way: &Way, lowest: Fx) {
    let spot = way.at[way.len - 1];
    let share = draw_share(p.drawn_of.max(p.drawn) as i32, p.drawn as i32);
    let left = way.length(p.pos);
    let most = t::catch_speed().div(Fx::from_int(crate::TICK_HZ as i32));
    // And never changing its speed sharply, whatever the way does under it.
    let was = wide_len(p.vel).div(Fx::from_int(crate::TICK_HZ as i32));
    let gain = Fx::from_raw(most.raw() / 8);
    let far = left
        .mul(share)
        .max(was.sub(gain))
        .min(was.add(gain))
        .min(most)
        .min(left);
    let ahead = way.along(p.pos, far.max(t::catch_turn()));
    let to = ahead.sub(p.pos);
    let reach = wide_len(to);
    let step = if reach.raw() <= far.raw() {
        to
    } else {
        to.scale(far.div(reach))
    };
    let there = p.drawn <= 1 && left.raw() <= most.raw();
    p.pos = if there { spot } else { p.pos.add(step) };
    p.vel = step.scale(Fx::from_int(crate::TICK_HZ as i32));
    p.grounded = false;
    // No fall is counted, on the way or at the end of it.
    p.fall_over = lowest;
    if there {
        (p.drawn, p.drawn_of, p.drawn_way) = (0, 0, 0);
        p.vel = V3::ZERO;
        p.grounded = true;
        p.falling_from(spot.y);
    } else {
        // Its time up and not there yet: held at the last frame until it is.
        p.drawn = p.drawn.saturating_sub(1).max(1);
    }
}

/// Is there something solid in the metre of the way ahead of her middle?
fn stopped(ground: &Terrain, p: &Player, way: &Way) -> bool {
    let next = way.along(p.pos, Fx::ONE);
    let to = next.sub(p.pos);
    let far = wide_len(to);
    if far.raw() <= 0 {
        return false;
    }
    let at = p
        .pos
        .add(V3::new(Fx::ZERO, half(t::body_height()), Fx::ZERO));
    aim::room_along(at, to.scale(Fx::ONE.div(far)), far, ground).raw() < far.raw()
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

    /// **The catch's own share of a frame**, alone on this world: what its
    /// cost is measured by (`tests/underfall_seam.rs`).
    #[doc(hidden)]
    pub fn catch_alone(&mut self) {
        let ground = self.terrain();
        self.tend_the_catch(&ground, &mut [Input::new(0); MAX_PLAYERS]);
    }

    /// The slab fighter `i` stands on, if it is at the top of its rise.
    fn rode_to_the_top(&self, i: usize) -> Option<usize> {
        let p = &self.players[i];
        if !p.grounded {
            return None;
        }
        let o = self.map_origin();
        let feet = p.pos.add(o);
        // A hand of its travel short of the top is at it.
        let hair = Fx::from_raw(Fx::ONE.raw() >> 3);
        // Only the slab she is over is asked, and it is made here on the
        // stack: nothing is built in a frame.
        let k = seam::SLABS.iter().position(|s| {
            let reach = cm(s.half).add(t::body_radius());
            feet.x.sub(cm(s.at.0)).abs() <= reach && feet.z.sub(cm(s.at.1)).abs() <= reach
        })?;
        let d = seam::slab_drift(k).moved(V3::ZERO.sub(o));
        let off = d.ridden_offset(&self.lifts);
        let up = d.travel.y.sub(off.y).raw() <= hair.raw();
        let on = matches!(attached(p, &lifted(&d, off)), Some(Hold::On));
        (up && on).then_some(k)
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
        // footing: without this the light waited for the whole slide, down the
        // shaft or down the cliff behind the fall. Only well over the lake,
        // and only well under the rest last lit.
        let rest = &seam::RESTS[(p.lit as usize).clamp(1, seam::RESTS.len()) - 1];
        let slid = p.sliding
            && here.y.raw() > cm(seam::SLIDE_FOOT).raw()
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
                (p.lit, p.drawn, p.drawn_of, p.drawn_way) = (0, 0, 0, 0);
            }
            self.lifts = [0; LIFTS];
            return;
        }
        let origin = self.map_origin();
        let seats = self.present();
        // A body and a little: nearer than that another is standing there.
        let r = t::body_radius();
        let width = r.add(r).add(r);
        // One way is chosen a frame, the lowest player number first: what a
        // choice costs is never paid twice in one.
        let mut chose = false;
        for i in 0..seats {
            let p = self.players[i];
            if p.drawn == 0 {
                if p.grounded && p.health > 0 {
                    let feet = p.pos.add(origin);
                    if let Some(k) = seam::RESTS.iter().position(|r| r.holds(feet)) {
                        self.players[i].lit = k as u8 + 1;
                    } else if let Some(k) = self.rode_to_the_top(i) {
                        // **A slab ridden to its top has lit the rest it goes
                        // to**: slab `k` goes from rest `2k` to rest `2k + 1`,
                        // and `lit` counts from one.
                        // The last goes out on to the lid, to no rest: it leaves
                        // the one it left lit.
                        self.players[i].lit = (2 * k + 2).min(seam::RESTS.len()) as u8;
                    }
                }
                if !self.falls_to_the_light(i, ground, inputs[i]) {
                    continue;
                }
                let p = &mut self.players[i];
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
            let free = |at: &V3| {
                (0..seats).all(|j| {
                    let q = &self.players[j];
                    j == i || q.drawn > 0 || q.pos.sub(*at).len().raw() > width.raw()
                })
            };
            // Set down where nobody stands -- chosen only while there is way
            // left to ease a change into. Late in the draw it keeps to the
            // spot it is already over, so no last step jumps.
            let over = spots
                .iter()
                .copied()
                .min_by_key(|at| at.sub(p.pos).flat_len().raw())
                .unwrap_or(middle);
            // Taken, and no way chosen for her yet.
            let begins = p.drawn_of == 0;
            let late = !begins && p.drawn <= p.drawn_of / 3 && over.sub(p.pos).flat_len() < r;
            let spot = if late {
                over
            } else {
                spots.iter().copied().find(|at| free(at)).unwrap_or(middle)
            };
            let k = lit - 1;
            let mut way = way_back(origin, p.pos, spot, k, p.drawn_way);
            // Chosen when the draw begins; and once more, at most, if
            // something has come into the way. A body whose turn it is not
            // holds still a frame where it was taken, or keeps its way one.
            if begins || p.drawn_way & AGAIN == 0 && stopped(ground, &p, &way) {
                if !chose {
                    chose = true;
                    let again = if begins { 0 } else { AGAIN };
                    let which = choose_way(ground, origin, p.pos, spot, k) | again;
                    self.players[i].drawn_way = which;
                    way = way_back(origin, p.pos, spot, k, which);
                    if begins {
                        let p = &mut self.players[i];
                        p.drawn_of = draw_frames(way.length(p.pos));
                        p.drawn = p.drawn_of;
                    }
                } else if begins {
                    let p = &mut self.players[i];
                    p.drawn = 1;
                    p.grounded = false;
                    p.fall_over = ground.lowest();
                    continue;
                }
            }
            draw_back(&mut self.players[i], &way, ground.lowest());
        }
    }
}
