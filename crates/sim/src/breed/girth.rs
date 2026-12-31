//! **A body is kept out of rock by its parts, not only by its middle** (the
//! owner, 2026-12-23: "Some animals will still walk into / through parts of
//! the terrain or big stone outcroppings").
//!
//! An [`Actor`] is moved as one point. Until this, nothing asked what was
//! solid at that point, let alone at a nose four metres in front of it: a
//! bred creature stood on the land and walked through whatever stood on
//! the land. Here a body has a [`Girth`]: at most [`MAX_DISCS`] upright
//! cylinders in a row from its rump to its nose, each as wide as the trunk,
//! neck, head or tail is there, and with the underside and the top it has
//! there. The limbs are left out of the discs' own widths: they stand on the ground
//! and swing over a kerb.
//!
//! Two rules, both asked of the [`Place`](super::place::Place) and of nothing
//! else:
//!
//! - **It is pushed out of what is solid** ([`Actor::keep_out_of_rock`]), every
//!   frame, after it has moved, by whichever disc is in it: a walk slides along
//!   a face, a rush stops where its nose meets one, and a tail turning beside
//!   a rock pushes the whole body clear rather than swinging through it. A
//!   place with no room for it anywhere near is one it does not go into: it stays
//!   where, and turned as, it was. **Its legs are given room too**
//!   (`BredLegRoom`): a body that splays its legs to the sides
//!   (`Stance::Lowslung`) is, where it has legs, as wide as they stand, so it
//!   walks by a face with its feet out of it.
//! - **It goes round** ([`Actor::way_round`]): a walk whose next few metres are
//!   not wide enough for it takes the nearest way, off the one it wants, that
//!   is, and keeps to the side it took ([`Round`]) till it is past.

use super::actor::{Act, Actor, Surface, spin, wrap_half};
use super::brain::Choice;
use super::build::Body;
use super::fx;
use super::place::Place;
use super::strike;
use crate::beast::MAX_PARTS;
use crate::fixed::Fx;
use crate::math::V3;
use crate::tuning;

/// **As deep as counts as out**, metres: a body between two rocks a hair closer
/// than it is wide scrapes through.
pub const SLACK: Fx = Fx::from_raw(65536 / 50);

/// Deeper in a rock than this it steps whichever way is out of it.
const WELL_IN: Fx = Fx::from_raw(65536 * 3 / 8);

/// The most discs a body has along it.
pub const MAX_DISCS: usize = 8;

/// One upright piece of a body in the world: a cylinder from `at.y` up to
/// `top`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Disc {
    /// Its middle, and its underside.
    pub at: V3,
    pub radius: Fx,
    pub top: Fx,
    /// Land that rises past this height at its middle is as solid as a rock to
    /// it: a bank its belly does not clear.
    pub bank: Fx,
}

impl Disc {
    const NONE: Disc = Disc {
        at: V3::ZERO,
        radius: Fx::ZERO,
        top: Fx::ZERO,
        bank: Fx::ZERO,
    };
}

/// What a place says of a body in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Out {
    /// The flat push that takes it out of what is solid.
    pub push: V3,
    /// How deep the deepest of it still is after that push, metres: more
    /// than nought where there is no room for it.
    pub left: Fx,
}

impl Out {
    /// It touches nothing.
    pub const CLEAR: Out = Out {
        push: V3::ZERO,
        left: Fx::ZERO,
    };
}

/// **How wide a body is along itself**, at rest, in its own frame: each disc's
/// `at` is how far ahead its middle is and how high its underside.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Girth {
    discs: [Disc; MAX_DISCS],
    len: usize,
    /// How far to a side its legs stand, and which discs have legs beside
    /// them, a bit each.
    stance: Fx,
    legged: u8,
}

/// How near a thing that can move has to be for where a body lies not to be
/// kept, metres: past the longest body and the furthest it is pushed.
const KEPT_WITHIN: Fx = Fx::from_int(32);
/// How far past a body the ground is read for it: the metre `out_of` looks
/// over, and the half a slope does, rounded up.
const READ_PAST: Fx = Fx::from_int(2);
/// How many answers are kept: four awake, asked of a home or two each, with
/// room for those lately awake.
const LAINS: usize = 32;

/// **Where a body was put down**, with everything the answer came of, all of
/// it compared: so it is worked out or remembered and nobody can tell which,
/// a rollback least of all. Nothing here is the world's, and none of it is in
/// the snapshot.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Lain {
    girth: Girth,
    at: V3,
    facing: Fx,
    ground: super::place::Ground,
    edits: u32,
    to: V3,
}

thread_local! {
    static LAIN: std::cell::RefCell<[Option<Lain>; LAINS]> =
        const { std::cell::RefCell::new([None; LAINS]) };
}

/// What stops a way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    Open,
    Rock,
    /// Water it does not go into, or, for a body of the water, too little.
    Water,
}

/// The ways round are looked at a sixteenth of a turn apart, and along a shore
/// only as far as three of them: past that it would be going away.
const WAYS: i32 = 16;
const SHORE: i32 = 3;
/// How many places along a way the water is asked.
const WADES: i32 = 3;

/// **Which way round it is going**, kept for a few seconds after the last rock
/// it went round, so that at the next one it goes on the same way. Four bits
/// ([`Round::bits`]), which the snapshot had to spare.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Round {
    back: bool,
    /// Beats left of it, up to [`Round::MOST`]; nought for none taken.
    left: u8,
}

impl Round {
    /// Frames to a beat.
    const BEAT: i32 = 32;
    const MOST: u8 = 7;

    pub fn bits(self) -> u8 {
        self.back as u8 | self.left << 1
    }
    pub fn of(bits: u8) -> Round {
        Round {
            back: bits & 1 != 0,
            left: bits >> 1 & 7,
        }
    }
    fn taken(&self) -> bool {
        self.left > 0
    }
    fn side(&self) -> Option<i32> {
        self.taken().then_some(if self.back { -1 } else { 1 })
    }
    fn take(&mut self, side: i32) {
        *self = Round {
            back: side < 0,
            left: Round::MOST,
        };
    }
    fn pass(&mut self) {
        self.left = self.left.saturating_sub(1);
        self.back &= self.left > 0;
    }
}

/// A push, no longer than `most`.
fn held(push: V3, most: Fx) -> V3 {
    let far = push.len();
    if far > most {
        push.scale(most.div(far))
    } else {
        push
    }
}

/// Is this one of its limbs (`build::LIMB_NAMES`, a wing)?
fn limb(name: &str) -> bool {
    // `t0.l`: a leg of a trunk of many pairs.
    if name.starts_with('t') && name.as_bytes().get(1).is_some_and(u8::is_ascii_digit) {
        return true;
    }
    ["fore.", "midfore.", "hind.", "midhind.", "wing"]
        .iter()
        .any(|n| name.starts_with(n))
}

impl Girth {
    /// Read off a body at rest.
    pub fn of(body: &Body) -> Girth {
        // Each part's box about the body's own axes: its middle and halves.
        let mut parts = [(V3::ZERO, V3::ZERO); MAX_PARTS];
        let mut n = 0;
        let mut stance = Fx::ZERO;
        // From the rearmost foot to the foremost.
        let (mut legs_from, mut legs_to) = (Fx::MAX, Fx::MAX.neg());
        for i in 0..body.part_count {
            let name = body.parts[i].name;
            if strike::decoration(name) {
                continue;
            }
            let p = body.placed(i);
            let along = |a: Fx, b: Fx, c: Fx| {
                a.abs()
                    .mul(p.half.x)
                    .add(b.abs().mul(p.half.y))
                    .add(c.abs().mul(p.half.z))
            };
            if limb(name) {
                if !name.starts_with("wing") {
                    stance = stance.max(p.centre.z.abs().add(along(p.u.z, p.v.z, p.w.z)));
                    let x = along(p.u.x, p.v.x, p.w.x);
                    legs_from = legs_from.min(p.centre.x.sub(x));
                    legs_to = legs_to.max(p.centre.x.add(x));
                }
                continue;
            }
            parts[n] = (
                p.centre,
                V3::new(
                    along(p.u.x, p.v.x, p.w.x),
                    along(p.u.y, p.v.y, p.w.y),
                    along(p.u.z, p.v.z, p.w.z),
                ),
            );
            n += 1;
        }
        let parts = &parts[..n];
        let (mut rear, mut nose, mut wide) = (Fx::ZERO, Fx::ZERO, fx(1, 10));
        for (c, h) in parts {
            rear = rear.min(c.x.sub(h.x));
            nose = nose.max(c.x.add(h.x));
            wide = wide.max(h.z);
        }
        let span = nose.sub(rear);
        // Near enough together that what is round does not fit between two.
        let len = (span.div(wide.mul(fx(6, 5))).to_int() + 1).clamp(1, MAX_DISCS as i32) as usize;
        let step = span.div(Fx::from_int(len as i32));
        let mut discs = [Disc::NONE; MAX_DISCS];
        for (k, disc) in discs.iter_mut().enumerate().take(len) {
            let from = rear.add(step.mul(Fx::from_int(k as i32)));
            let to = from.add(step);
            let (mut lo, mut hi) = (None::<V3>, V3::ZERO);
            for (c, h) in parts {
                if c.x.add(h.x) <= from || c.x.sub(h.x) >= to {
                    continue;
                }
                let (a, b) = (c.sub(*h), c.add(*h));
                (lo, hi) = match lo {
                    None => (Some(a), b),
                    Some(l) => (
                        Some(V3::new(l.x, l.y.min(a.y), l.z.min(a.z))),
                        V3::new(hi.x, hi.y.max(b.y), hi.z.max(b.z)),
                    ),
                };
            }
            let lo = lo.unwrap_or(V3::ZERO);
            // As wide as it is there -- to one side, for a tail swung out --
            // and never so thin that a corner fits between it and the next.
            let r = hi.z.sub(lo.z).mul(fx(1, 2)).max(step.mul(fx(5, 8)));
            let middle = from.add(step.mul(fx(1, 2)));
            // An end's disc ends where the body does.
            let (least, most) = (rear.add(r), nose.sub(r));
            let x = if least < most {
                middle.clamp(least, most)
            } else {
                middle
            };
            *disc = Disc {
                at: V3::new(x, lo.y.max(Fx::ZERO), hi.z.add(lo.z).mul(fx(1, 2))),
                radius: r,
                top: hi.y,
                bank: Fx::ZERO,
            };
        }
        let legged = (0..len).fold(0u8, |bits, k| {
            let (x, r) = (discs[k].at.x, discs[k].radius);
            bits | ((x.add(r) > legs_from && x.sub(r) < legs_to) as u8) << k
        });
        Girth {
            discs,
            len,
            stance,
            legged,
        }
    }

    /// The girth of a body that does not splay its legs: only its trunk is
    /// kept out.
    pub(super) fn upright_legs(mut self) -> Girth {
        self.legged = 0;
        self
    }

    /// **How far out its legs are kept from rock**, to each side: the Oven's
    /// share of how far they stand. Nought with no legs.
    fn leg_room(&self) -> Fx {
        if self.legged == 0 {
            return Fx::ZERO;
        }
        // A share of it, and of a wide stance no more than a hand's breadth
        // less than the whole: a fifth of a big one's is a leg in the rock.
        self.stance
            .mul(tuning::bred_leg_room())
            .max(self.stance.sub(tuning::bred_leg_slack()))
    }

    /// The discs of a body standing at `at` and turned to `facing`, `share`
    /// of their width: over the kerb it steps over.
    fn stood(&self, at: V3, facing: Fx, share: Fx) -> ([Disc; MAX_DISCS], usize) {
        self.stepped(at, at.y, facing, share)
    }

    /// The same of one stepping down to `at` from `rear` high: what is behind
    /// its middle comes down after it, so a stone it walks off is not in its
    /// tail.
    fn stepped(&self, at: V3, rear: Fx, facing: Fx, share: Fx) -> ([Disc; MAX_DISCS], usize) {
        let kerb = tuning::bred_kerb();
        let mut out = self.discs;
        let front = at;
        let legs = self.leg_room();
        for (k, d) in out.iter_mut().enumerate().take(self.len) {
            let at = if d.at.x < Fx::ZERO {
                V3::new(front.x, front.y.max(rear), front.z)
            } else {
                front
            };
            let p = at.add(spin(V3::new(d.at.x, Fx::ZERO, d.at.z), facing));
            d.bank = at.y.add(d.at.y).add(kerb);
            // A splayed foot passes beside the base of the stone even
            // when the belly clears its top. Allow half a step for the
            // swing there, half the body's clearance elsewhere.
            let low = if self.legged >> k & 1 != 0 {
                kerb.mul(fx(1, 2))
            } else {
                d.at.y.mul(fx(1, 2)).max(kerb)
            };
            d.at = V3::new(p.x, at.y.add(low), p.z);
            d.top = at.y.add(d.top).max(d.at.y.add(fx(1, 10)));
            d.radius = d.radius.mul(share);
            // As wide as its legs, where it has legs.
            if self.legged >> k & 1 != 0 {
                d.radius = d.radius.max(legs);
            }
        }
        (out, self.len)
    }

    /// **Put down at `at`**, and moved out of whatever is solid there: pushed
    /// until it is clear, for one push may leave it touching. With its legs
    /// out of it too, as far as there is room for them no further off than
    /// they stand wide; where there is none, its trunk alone.
    ///
    /// **The answer is kept** ([`Lain`]), because the same one is asked for
    /// frame after frame -- where a home would have it lie, by the pool that
    /// may put it back there (`Pool::may_rest`) and by a creature going home
    /// -- and where rocks leave it no room, asking costs half a frame's budget.
    fn put_down(&self, at: V3, facing: Fx, place: &dyn Place) -> V3 {
        let Some(ground) = place.unmoving(at, KEPT_WITHIN) else {
            return self.work_out(at, facing, place).0;
        };
        let asked = Lain {
            girth: *self,
            at,
            facing,
            ground,
            edits: crate::oven::edits(),
            to: at,
        };
        let row = {
            let h = (at.x.raw() as u32).wrapping_mul(0x9E37_79B1)
                ^ (at.z.raw() as u32).wrapping_mul(0x85EB_CA77)
                ^ (facing.raw() as u32).wrapping_mul(0xC2B2_AE35);
            (h >> 16) as usize % LAINS
        };
        LAIN.with(|kept| {
            if let Some(k) = kept.borrow()[row].filter(|k| Lain { to: at, ..*k } == asked) {
                return k.to;
            }
            let (to, strayed) = self.work_out(at, facing, place);
            // Only if all it looked at was where nothing moves: its own
            // length past the furthest it was pushed, and the metre past that
            // `out_of` and a slope read.
            if strayed.add(self.round()).add(READ_PAST) <= KEPT_WITHIN {
                kept.borrow_mut()[row] = Some(Lain { to, ..asked });
            }
            to
        })
    }

    /// [`Girth::put_down`] worked out, and the furthest from `at` it stood on
    /// the way.
    fn work_out(&self, at: V3, facing: Fx, place: &dyn Place) -> (V3, Fx) {
        const PUSHES: usize = 4;
        let share = tuning::bred_girth();
        if share <= Fx::ZERO {
            return (at, Fx::ZERO);
        }
        let mut strayed = Fx::ZERO;
        let mut pushed = |wide: Fx| {
            let mut to = at;
            for _ in 0..PUSHES {
                strayed = strayed.max(crate::math::wide_flat_dist(to, at));
                let (mut discs, n) = self.stood(to, facing, share);
                for d in &mut discs[..n] {
                    d.radius = d.radius.max(wide);
                }
                let out = place.out_of(&discs[..n]);
                if out == Out::CLEAR {
                    return (to, true);
                }
                // Wedged: asked again it would say the same.
                if out.push == V3::ZERO {
                    break;
                }
                to = to.add(out.push);
            }
            (to, false)
        };
        let to = [8, 7, 6, 5, 4]
            .into_iter()
            .map(|eighths| pushed(self.stance.mul(fx(eighths, 8))))
            .find(|&(to, clear)| clear && crate::math::wide_flat_dist(to, at) <= self.stance)
            .unwrap_or_else(|| pushed(Fx::ZERO))
            .0;
        (to, strayed)
    }

    /// The furthest any of it is from the middle it is turned about.
    fn round(&self) -> Fx {
        self.discs[..self.len].iter().fold(self.stance, |r, d| {
            let out = crate::math::wide_flat_len(d.at);
            r.max(out.add(d.radius.max(self.stance)))
        })
    }

    /// How far ahead its nose is, and how wide it is at its widest.
    fn ahead(&self) -> (Fx, Fx) {
        self.discs[..self.len]
            .iter()
            .fold((Fx::ZERO, Fx::ZERO), |(nose, wide), d| {
                (nose.max(d.at.x.add(d.radius)), wide.max(d.radius))
            })
    }
}

impl Actor {
    /// Where its body is turned about, and which way it is turned, counting
    /// what a move has done so far.
    pub(super) fn posed(&self) -> (V3, Fx) {
        if !matches!(self.act, Act::Strike { .. }) {
            return (self.at, self.facing);
        }
        let d = self.drive();
        let yaw = self.facing.add(d.yaw);
        let surge = spin(V3::new(d.surge, Fx::ZERO, Fx::ZERO), yaw);
        (self.at.add(surge), yaw)
    }

    /// **How wide it is this frame.** Walking straight or standing, as at
    /// rest. In a strike or a turn near stone, follow the actual pose.
    /// A turning neck can lead the shoulders right into a tree.
    fn girth_now(&self, place: &dyn Place, root: V3) -> Option<Girth> {
        let turning = matches!(self.act, Act::Go { turn, .. } if turn != Fx::ZERO);
        if !turning && !matches!(self.act, Act::Strike { .. }) {
            return Some(self.girth);
        }
        let len = super::build::proportions(&self.genome).len;
        let near = Disc {
            at: root,
            radius: len.add(Fx::ONE),
            top: root.y.add(len),
            bank: root.y.add(self.height().mul(fx(1, 2))),
        };
        // A frame's travel is walked over this same circle and a little more.
        if !place.touches(&[near]) {
            return None;
        }
        let mut d = self.drive();
        d.surge = Fx::ZERO;
        d.yaw = Fx::ZERO;
        let body = super::build::body_driven(&self.genome, &self.posture, &d);
        // Its legs as they stand at rest: a leg flung out in a move does not
        // shove the body about.
        let mut now = Girth::of(&body);
        now.stance = self.girth.stance;
        if self.girth.legged == 0 {
            now = now.upright_legs();
        }
        Some(now)
    }

    /// **Out of what is solid**: the push [`Place::out_of`] gives its discs as
    /// it stands this frame, the move it is in and all. `from` and `was` are
    /// where its body was and faced a frame ago ([`Actor::posed`]), and what it
    /// has covered since is walked in steps no longer than it is thin, so a
    /// rush does not begin a frame one side of a rock and end it the other.
    /// Where there is no room for it, it goes no further, and a walk does not
    /// turn there either. Whether it was moved.
    pub(super) fn keep_out_of_rock(&mut self, place: &dyn Place, from: V3, was: Fx) -> bool {
        let share = tuning::bred_girth();
        if share <= Fx::ZERO || self.surface != Surface::Floor || self.settling {
            return false;
        }
        let (root, yaw) = self.posed();
        let girth = match self.girth_now(place, root) {
            Some(g) => g,
            None => return false,
        };
        let moved = V3::new(root.x.sub(from.x), Fx::ZERO, root.z.sub(from.z));
        let thin = girth.discs[..girth.len]
            .iter()
            .fold(girth.discs[0].radius, |r, d| r.min(d.radius))
            .mul(share)
            .max(fx(1, 20));
        let far = crate::math::wide_flat_len(moved);
        let steps = (far.div(thin).to_int() + 1).clamp(1, 8);
        let most = tuning::bred_shove();
        let step = moved.scale(fx(1, steps));
        let stride = step.len();
        let ahead = if stride > Fx::ZERO {
            step.scale(Fx::ONE.div(stride))
        } else {
            V3::ZERO
        };
        let mut at = V3::new(from.x, root.y, from.z);
        let mut touched = false;
        // Put down where it wakes, it is out of all of it before it takes a
        // step, or its first steps go on getting out.
        if self.age <= 1 {
            let put = girth.put_down(at, yaw, place);
            touched = put != at;
            at = put;
        }
        // A slide along a face is about as long as the step that met it.
        let slide = far.mul(fx(2, steps)).add(fx(1, 10));
        for _ in 0..steps {
            let to = at.add(step);
            let (discs, n) = girth.stepped(self.level(place, to), root.y, yaw, share);
            let out = place.out_of(&discs[..n]);
            if out == Out::CLEAR {
                at = to;
                continue;
            }
            touched = true;
            let turn_told = matches!(self.act, Act::Go { turn, .. } if turn != Fx::ZERO);
            let ok = |out: &Out| out.left <= SLACK && out.push.len() <= slide;
            let mut by = ok(&out).then(|| step.add(out.push));
            let walks = matches!(self.act, Act::Go { .. });
            // A walk that would be turned back or stopped by it goes along it
            // instead, whichever way takes it furthest on: the way that did a
            // frame ago still does, so it goes round a corner without a wobble.
            let gain = |by: V3| by.x.mul(ahead.x).add(by.z.mul(ahead.z));
            if walks && by.is_none_or(|by| gain(by) < stride.mul(fx(1, 2))) {
                // The side it is turning to, or the one the face leans to.
                let lean = ahead.x.mul(out.push.z).sub(ahead.z.mul(out.push.x));
                let side = match self.act {
                    Act::Go { turn, .. } if turn != Fx::ZERO => turn,
                    _ => lean,
                };
                let side = if side < Fx::ZERO { -1 } else { 1 };
                let along = |eighths: i32| {
                    let along = spin(step, fx(eighths, 8));
                    let to = self.level(place, at.add(along));
                    let (discs, n) = girth.stepped(to, root.y, yaw, share);
                    let out = place.out_of(&discs[..n]);
                    ok(&out).then(|| along.add(out.push))
                };
                let least = stride.mul(fx(1, 8));
                for way in [side, -side].into_iter().filter_map(along) {
                    if by.is_none_or(|by| gain(way) > gain(by).add(least)) {
                        by = Some(way);
                    }
                }
                // Straight into a corner nothing takes it on: along the face
                // to one side, if that is not back.
                if turn_told && by.is_none_or(|by| gain(by) < least) {
                    by = [2 * side, -2 * side]
                        .into_iter()
                        .filter_map(along)
                        .find(|way| gain(*way) >= Fx::ZERO)
                        .or(by);
                }
            }
            // No room for it there: it goes no further, if there is where it is.
            let (discs, n) = girth.stepped(self.level(place, at), root.y, yaw, share);
            let here = place.out_of(&discs[..n]);
            let worth = if turn_told {
                Fx::ZERO
            } else {
                stride.mul(fx(1, 4))
            };
            let free = here.left <= SLACK && here.push.len() <= fx(1, 256);
            match by {
                // Never a step back out of nothing, nor, told straight on, one
                // that is all to the side.
                Some(by) if !walks || gain(by) >= worth || (turn_told && !free) => {
                    at = at.add(by);
                    continue;
                }
                _ if free => break,
                _ => {}
            }
            // It is the turn that has no room: a walk steps back to make it, or
            // does not make it.
            if matches!(self.act, Act::Go { .. }) && yaw != was {
                let (discs, n) = girth.stepped(self.level(place, at), root.y, was, share);
                if !place.touches(&discs[..n]) {
                    let pace = far.max(fx(1, 50));
                    let back = |yaw| spin(V3::new(pace.neg(), Fx::ZERO, Fx::ZERO), yaw);
                    // Back and round at once; or toward where there is room to
                    // turn; or straight back, until there is; or straight on.
                    let aside = held(here.push, pace);
                    self.facing = was;
                    let on = V3::ZERO.sub(back(was));
                    for (by, yaw) in [(back(yaw), yaw), (aside, was), (back(was), was), (on, was)] {
                        let (discs, n) =
                            girth.stepped(self.level(place, at.add(by)), root.y, yaw, share);
                        let out = place.out_of(&discs[..n]);
                        if out.left <= SLACK && out.push.len() <= slide {
                            at = at.add(by).add(out.push);
                            self.facing = yaw;
                            break;
                        }
                    }
                    break;
                }
            }
            // It is in it already: it walks on out of it if that is no deeper in,
            // or it is put out by the shorter way, and never held.
            let worse = |a: &Out, b: &Out| (a.left, a.push.len()) > (b.left, b.push.len());
            if walks && !worse(&out, &here) {
                at = to;
                continue;
            }
            // Told straight on, deeper in, it goes up a bank and stops at a
            // rock: what steers it will turn it.
            if walks && !turn_told {
                if self.gets_over(place, to, root.y, &girth, yaw) {
                    at = to;
                    continue;
                }
                break;
            }
            at = if worse(&out, &here) {
                at.add(held(here.push, most))
            } else {
                to.add(held(out.push, most))
            };
            break;
        }
        if !touched {
            return false;
        }
        let push = V3::new(at.x.sub(root.x), Fx::ZERO, at.z.sub(root.z));
        self.at.x = self.at.x.add(push.x);
        self.at.z = self.at.z.add(push.z);
        self.velocity = self.velocity.add(push);
        push != V3::ZERO
    }

    /// **Off a wall it held**, and level again: it faces the wall as it did
    /// going up it, and stands its own nose's length out, or half of it would
    /// be in the rock.
    pub(super) fn spring_off(&mut self, normal: V3) {
        if tuning::bred_girth() <= Fx::ZERO {
            return;
        }
        let out = self.girth.ahead().0.add(tuning::bred_kerb());
        self.at.x = self.at.x.add(normal.x.mul(out));
        self.at.z = self.at.z.add(normal.z.mul(out));
        self.facing = crate::math::atan2_turns(normal.z.neg(), normal.x.neg());
    }

    /// **Where it lies at a home**: the point, out of whatever is solid there
    /// for its whole length turned to `heading` -- where it was put down when it
    /// woke, and so where going home is going to.
    pub(super) fn lies_at(&self, place: &dyn Place, home: V3, heading: Fx) -> V3 {
        self.girth.put_down(home, heading, place)
    }

    /// **The height it would stand at there**, for a walk: a step down onto a
    /// lower bed beside a stone it was over is a step into the stone, and is
    /// asked as one, not found out of and pushed back from a frame later; and
    /// one up a bank carries its tail up with it.
    fn level(&self, place: &dyn Place, p: V3) -> V3 {
        if !matches!(self.act, Act::Go { .. }) || self.caps.swims {
            return p;
        }
        let floor = place.floor(p);
        if floor >= p.y {
            return V3::new(p.x, floor, p.z);
        }
        let bed = place.water_column(p).map_or(floor, |(_, b)| b);
        V3::new(p.x, p.y.min(bed.max(floor)), p.z)
    }

    /// Would it stand in nothing at `at` but a bank, or a stone it is all but
    /// over (a second kerb's height)? For one already in it with no other
    /// way: land is climbed, and a low stone is stepped off.
    fn gets_over(&self, place: &dyn Place, at: V3, rear: Fx, girth: &Girth, yaw: Fx) -> bool {
        let at = self.level(place, at);
        let (mut discs, n) = girth.stepped(at, rear, yaw, tuning::bred_girth());
        for d in &mut discs[..n] {
            d.bank = Fx::MAX.mul(fx(1, 2));
            d.at.y = d.at.y.add(tuning::bred_kerb());
            d.top = d.top.max(d.at.y.add(fx(1, 10)));
        }
        !place.touches(&discs[..n])
    }

    /// **Between a rock and water it does not go into**: its step off the one
    /// was into the other, so it is taken again from where it was (`before`,
    /// faced `was`): turning where it stands, or a little to one side, or
    /// back the way it came: the first that is clear, or no deeper in than it
    /// is already. With none of them open it stays as it was.
    pub(super) fn between(&mut self, place: &dyn Place, before: V3, was: Fx) {
        let share = tuning::bred_girth();
        let yaw = self.facing;
        let pace = match self.act {
            Act::Go { gait, .. } => gait.speed.div(Fx::from_int(super::locomotion::FPS)),
            _ => Fx::ZERO,
        };
        let step = |eighths: i32| {
            let way = V3::new(pace, Fx::ZERO, Fx::ZERO);
            spin(way, yaw.add(fx(eighths, 8)))
        };
        let here = V3::new(before.x, self.at.y, before.z);
        self.velocity = V3::ZERO;
        self.at = here;
        self.facing = was;
        let out = |at: V3, yaw: Fx| {
            let (discs, n) = self
                .girth
                .stepped(self.level(place, at), here.y, yaw, share);
            place.out_of(&discs[..n])
        };
        let deep = |o: Out| o.left.max(o.push.len());
        let most = deep(out(here, was));
        let ways = [
            (V3::ZERO, yaw),
            (step(1), yaw),
            (step(-1), yaw),
            (step(2), yaw),
            (step(-2), yaw),
            (step(4), yaw),
            (step(4), was),
        ];
        // Told straight on it only slides: a step back is to make a turn.
        let ways = if yaw == was { &ways[1..3] } else { &ways[..] };
        let mut best: Option<(Fx, V3, Fx)> = None;
        for (by, yaw) in ways {
            let to = here.add(*by);
            let d = deep(out(to, *yaw));
            if d <= most && !self.out_of_its_water(place, to, here) {
                best = Some((d, *by, *yaw));
                break;
            }
        }
        // Between a bank and the water it goes up the bank, or along it, if no
        // stone is on it: land is climbed.
        if best.is_none() {
            best = [0, 1, -1]
                .into_iter()
                .map(step)
                .find(|by| {
                    let to = here.add(*by);
                    self.gets_over(place, to, here.y, &self.girth, yaw)
                        && !self.out_of_its_water(place, to, here)
                })
                .map(|by| (Fx::ZERO, by, yaw));
        }
        // Well in the rock, with its way straight out in the water: whichever step
        // takes it further out of the rock.
        if best.is_none() && most > WELL_IN {
            for eighths in 0..8 {
                let by = step(eighths);
                let to = here.add(by);
                let d = deep(out(to, was));
                if d < best.map_or(most, |b| b.0) && !self.out_of_its_water(place, to, here) {
                    best = Some((d, by, was));
                }
            }
        }
        // Wedged, and told to turn: it turns where it stands, brushing the stone
        // with its nose or its tail, rather than stand there for good.
        if best.is_none() && yaw != was {
            best = Some((most, V3::ZERO, yaw));
        }
        if let Some((_, by, yaw)) = best {
            self.at = here.add(by);
            self.facing = yaw;
            self.velocity = by;
        }
    }

    /// What is on the way `reach` metres past its nose along `heading`.
    fn way(&self, place: &dyn Place, heading: Fx, reach: Fx, water: &Option<(Fx, Fx)>) -> Way {
        const LOOKS: usize = 4;
        let share = tuning::bred_girth();
        let (nose, wide) = self.girth.ahead();
        // Wide enough for its legs too, or it walks up to what it is then
        // pushed back from.
        let r = wide.mul(share).max(self.girth.leg_room());
        let kerb = tuning::bred_kerb();
        let dir = spin(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), heading);
        let from = nose.sub(wide).max(Fx::ZERO);
        let to = nose.add(reach).sub(wide).max(from);
        let mut discs = [Disc::NONE; LOOKS];
        for (k, d) in discs.iter_mut().enumerate() {
            let x = from.add(to.sub(from).mul(fx(k as i32 + 1, LOOKS as i32)));
            let p = self.at.add(dir.scale(x));
            *d = Disc {
                at: V3::new(p.x, self.at.y.add(kerb), p.z),
                radius: r,
                top: self.at.y.add(self.height().max(kerb.add(kerb))),
                // It climbs as it goes: what is steeper than one in two is a bank.
                bank: self
                    .at
                    .y
                    .add(self.girth.discs[self.girth.len - 1].at.y)
                    .add(kerb)
                    .add(x.mul(fx(1, 2))),
            };
        }
        if place.touches(&discs) {
            return Way::Rock;
        }
        // Water is asked of its middle, as the water itself asks it.
        if let Some((least, most)) = *water {
            for k in 0..=WADES {
                // Its next step or two first: there may be a hole at its feet.
                let far = reach.mul(fx(k, WADES)).max(fx(1, 10));
                let p = self.at.add(dir.scale(far));
                let d = place.water(p).unwrap_or(Fx::ZERO);
                if d < least || d > most {
                    return Way::Water;
                }
            }
        }
        Way::Open
    }

    /// The least and the most water it can go on in from `from`
    /// (`Actor::keep_to_water`'s rule); `None` for a body no water stops.
    fn waters(&self, place: &dyn Place, from: V3) -> Option<(Fx, Fx)> {
        let here = || place.water(from).unwrap_or(Fx::ZERO);
        match self.genome.form.medium {
            super::Medium::Land => Some((Fx::ZERO, self.wade_depth().max(here()))),
            super::Medium::Water => {
                Some((crate::water::draught(self.height()).min(here()), Fx::MAX))
            }
            _ => None,
        }
    }

    /// Is `at` in water it does not go into from `before`?
    pub(super) fn out_of_its_water(&self, place: &dyn Place, at: V3, before: V3) -> bool {
        self.waters(place, before).is_some_and(|(least, most)| {
            let d = place.water(at).unwrap_or(Fx::ZERO);
            d < least || d > most
        })
    }

    /// **Round what is in the way**: what it was told, turned to a way that is
    /// wide enough for it. `goal` is the point it was told to go to, `None`
    /// for on the way it faces. Told to stand, to strike, or with the way
    /// open, it does as it was told.
    ///
    /// The way it takes is **the first open one off the way it wants, on the
    /// side it has taken** (`round`): so it follows a face round, out of a corner
    /// and past the end of it, and not to and fro. Water it will not go
    /// into closes a way as a rock does; with nothing but water between it and
    /// `goal` it goes along the edge only while that brings it nearer, and
    /// stands at the nearest point.
    pub fn way_round(
        &self,
        choice: Choice,
        goal: Option<V3>,
        round: &mut Round,
        place: &dyn Place,
    ) -> Choice {
        let Choice::Go { share, turn } = choice else {
            return choice;
        };
        if tuning::bred_girth() <= Fx::ZERO || self.surface != Surface::Floor || self.under() {
            return choice;
        }
        if self.age.rem_euclid(Round::BEAT) == 0 {
            round.pass();
        }
        let (nose, _) = self.girth.ahead();
        let mut reach = nose.mul(tuning::bred_look_ahead()).max(Fx::ONE);
        let mut wish = self.facing;
        if let Some(p) = goal {
            // No further than where it is going: somebody with their back to a
            // rock is walked up to.
            let gap = crate::math::wide_flat_dist(p, self.at);
            reach = reach.min(gap.sub(nose).max(fx(1, 4)));
            if gap > fx(1, 10) {
                wish = crate::math::atan2_turns(p.z.sub(self.at.z), p.x.sub(self.at.x));
            }
        }
        let water = self.waters(place, self.at);
        let off = wrap_half(wish.sub(self.facing));
        let on = self.way(place, wish, reach, &water);
        let ahead = if off.abs() < fx(1, 64) {
            on
        } else {
            self.way(place, self.facing, reach, &water)
        };
        let (walk, creep) = (fx(2, 5), fx(1, 10));
        // In the water, what is a way for it is the water's own rule.
        let swims = self.genome.form.medium == super::Medium::Water;
        if on == Way::Open || (swims && on == Way::Water && !round.taken()) {
            // Turning to it past something: slowly, till it has turned.
            let share = if ahead == Way::Rock {
                share.min(creep)
            } else {
                share
            };
            return Choice::Go { share, turn };
        }
        let shore = on == Way::Water && !round.taken();
        let most = if shore { SHORE } else { WAYS - 1 };
        // The side it has taken, or the one it is turned to already.
        let turned = if off > Fx::ZERO { -1 } else { 1 };
        let sides: [i32; 2] = match round.side() {
            Some(s) => [s, 0],
            None => [turned, -turned],
        };
        // In a corner nothing is open that far: then the first few steps are.
        for reach in [reach, reach.mul(fx(1, 4))] {
            for n in 1..=most {
                for side in sides.into_iter().filter(|s| *s != 0) {
                    let heading = wrap_half(wish.add(fx(side * n, WAYS)));
                    if self.way(place, heading, reach, &water) != Way::Open {
                        continue;
                    }
                    if !shore {
                        round.take(side);
                    }
                    let off = wrap_half(heading.sub(self.facing));
                    let share = if off.abs() > fx(1, 6) {
                        fx(1, 20)
                    } else if ahead == Way::Open {
                        share.max(walk)
                    } else if off.abs() > fx(1, 12) {
                        creep
                    } else {
                        walk
                    };
                    // As much of its turn as brings it round, and no more.
                    return Choice::Go {
                        share,
                        turn: off
                            .div(self.turn_rate().max(fx(1, 1000)))
                            .clamp(Fx::ONE.neg(), Fx::ONE),
                    };
                }
            }
        }
        choice
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{ArenaId, Solid, Terrain};
    use crate::state::World;

    /// The ground of the Underfall, and points by its homes: where rocks and
    /// banks are, and where a creature is put down.
    fn pit() -> Terrain {
        World::arrive(
            [crate::Class::Champion; 2],
            crate::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        )
        .terrain()
    }

    fn by_a_home(ground: &Terrain, k: usize) -> V3 {
        let kinds = crate::breed::world::kinds_of(ArenaId::UNDERFALL).count();
        let (x, z) = crate::breed::homes::home(k % kinds);
        let off = |n: usize| Fx::ratio((k * n % 241) as i32 - 120, 10);
        let o = ground.origin();
        let x = Fx::from_int(x).add(off(37)).sub(o.x);
        let z = Fx::from_int(z).add(off(101)).sub(o.z);
        V3::new(x, ground.floor(crate::atlas::lower_land(x, z)), z)
    }

    fn long_body() -> Girth {
        let mut g = Girth {
            discs: [Disc::NONE; MAX_DISCS],
            len: MAX_DISCS,
            stance: fx(3, 2),
            legged: 0b11,
        };
        for (i, d) in g.discs.iter_mut().enumerate() {
            d.at = V3::new(fx(2 * i as i32 - 4, 1), fx(1, 2), Fx::ZERO);
            d.radius = fx(4, 5);
            d.top = fx(3, 1);
            d.bank = Fx::ONE;
        }
        g
    }

    /// The short question is the long one's answer, in rock and out of it.
    #[test]
    fn a_body_touches_what_it_would_be_pushed_out_of() {
        let ground = pit();
        let body = long_body();
        let mut said = [0; 2];
        for k in 0..6000 {
            let at = by_a_home(&ground, k);
            let (discs, n) = body.stood(at, fx((k % 64) as i32, 64), Fx::ONE);
            let touches = ground.touches(&discs[..n]);
            assert_eq!(
                touches,
                ground.out_of(&discs[..n]) != Out::CLEAR,
                "at {at:?}"
            );
            said[touches as usize] += 1;
        }
        assert!(said.iter().all(|&n| n > 300), "clear, touching: {said:?}");
    }

    /// Where a body lies is the same remembered as worked out, and a stone
    /// raised beside it is seen at once, and gone at once when it goes.
    #[test]
    fn where_a_body_lies_is_kept_only_while_nothing_moves() {
        let ground = pit();
        let body = long_body();
        let mut moved = 0;
        for k in 0..400 {
            let at = by_a_home(&ground, k);
            let yaw = fx((k % 64) as i32, 64);
            let lies = body.work_out(at, yaw, &ground).0;
            for _ in 0..2 {
                assert_eq!(body.put_down(at, yaw, &ground), lies);
            }
            let mut with = ground;
            let half = V3::new(Fx::ONE, Fx::ZERO, Fx::ONE);
            let up = V3::new(Fx::ZERO, fx(3, 1), Fx::ZERO);
            with.raise(Solid::new(lies.sub(half), lies.add(half).add(up)));
            let beside = body.put_down(at, yaw, &with);
            assert_eq!(beside, body.work_out(at, yaw, &with).0);
            moved += (beside != lies) as usize;
            assert_eq!(body.put_down(at, yaw, &ground), lies);
        }
        assert!(moved > 350, "the stone moved it {moved} times of 400");
    }
}
