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
//! there. The limbs are left out: they stand on the ground, swing over a kerb,
//! and would make a spider as wide as a road.
//!
//! Two rules, both asked of the [`Place`](super::place::Place) and of nothing
//! else:
//!
//! - **It is pushed out of what is solid** ([`Actor::keep_out_of_rock`]), every
//!   frame, after it has moved, by whichever disc is in it: a walk slides along
//!   a face, a rush stops where its nose meets one, and a tail turning beside
//!   a rock pushes the whole body clear rather than swinging through it. A
//!   place with no room for it anywhere near is one it does not go into: it stays
//!   where, and turned as, it was.
//! - **It goes round** ([`Actor::way_round`]): a walk whose next few metres are
//!   not wide enough for it is turned to the nearest way, off the way it
//!   already faces, that is; and it does not turn into a rock beside it. It
//!   is a pure function of where it stands, which way it faces and what it was
//!   told, so nothing of it is in the snapshot.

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
#[derive(Clone, Copy, Debug)]
pub struct Girth {
    discs: [Disc; MAX_DISCS],
    len: usize,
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
        for i in 0..body.part_count {
            if strike::decoration(body.parts[i].name) || limb(body.parts[i].name) {
                continue;
            }
            let p = body.placed(i);
            let along = |a: Fx, b: Fx, c: Fx| {
                a.abs()
                    .mul(p.half.x)
                    .add(b.abs().mul(p.half.y))
                    .add(c.abs().mul(p.half.z))
            };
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
        Girth { discs, len }
    }

    /// The discs of a body standing at `at` and turned to `facing`, `share`
    /// of their width: over the kerb it steps over.
    fn stood(&self, at: V3, facing: Fx, share: Fx) -> ([Disc; MAX_DISCS], usize) {
        let kerb = tuning::bred_kerb();
        let mut out = self.discs;
        for d in out.iter_mut().take(self.len) {
            let p = at.add(spin(V3::new(d.at.x, Fx::ZERO, d.at.z), facing));
            d.bank = at.y.add(d.at.y).add(kerb);
            // Half its clearance: a rush crouches, and its legs are down there.
            let low = d.at.y.mul(fx(1, 2)).max(kerb);
            d.at = V3::new(p.x, at.y.add(low), p.z);
            d.top = at.y.add(d.top).max(d.at.y.add(fx(1, 10)));
            d.radius = d.radius.mul(share);
        }
        (out, self.len)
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

    /// **How wide it is this frame.** Walking or standing, as it is at rest. In
    /// a move, read off the body the move has made of it -- a neck thrown out
    /// flat, a tail swung to one side -- but only with something solid in
    /// reach of it: `None` is a move with nothing near.
    fn girth_now(&self, place: &dyn Place, root: V3) -> Option<Girth> {
        if !matches!(self.act, Act::Strike { .. }) {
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
        if place.out_of(&[near]) == Out::CLEAR {
            return None;
        }
        let mut d = self.drive();
        d.surge = Fx::ZERO;
        d.yaw = Fx::ZERO;
        let body = super::build::body_driven(&self.genome, &self.posture, &d);
        Some(Girth::of(&body))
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
        if share <= Fx::ZERO || self.surface != Surface::Floor {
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
        // Where it woke is where it is put; it walked from nowhere.
        let woke = self.age <= 1;
        let steps = if woke {
            1
        } else {
            (far.div(thin).to_int() + 1).clamp(1, 8)
        };
        let most = tuning::bred_shove();
        let slack = fx(1, 50);
        let start = if woke {
            root
        } else {
            V3::new(from.x, root.y, from.z)
        };
        let step = if woke {
            V3::ZERO
        } else {
            moved.scale(fx(1, steps))
        };
        let mut at = start;
        let mut touched = false;
        // A slide along a face is about as long as the step that met it.
        let slide = far.mul(fx(2, steps)).add(fx(1, 10));
        for _ in 0..steps {
            let to = at.add(step);
            let (discs, n) = girth.stood(to, yaw, share);
            let out = place.out_of(&discs[..n]);
            if out == Out::CLEAR {
                at = to;
                continue;
            }
            touched = true;
            if woke || (out.left <= slack && out.push.len() <= slide) {
                at = to.add(out.push);
                continue;
            }
            // No room for it there: it goes no further, if there is where it is.
            let (discs, n) = girth.stood(at, yaw, share);
            let here = place.out_of(&discs[..n]);
            if here == Out::CLEAR {
                // A walk goes along it instead, and past it when it can.
                if let Act::Go { turn, .. } = self.act {
                    let side = if turn < Fx::ZERO { -1 } else { 1 };
                    for eighths in [side, -side, 2 * side, -2 * side] {
                        let by = spin(step, fx(eighths, 8));
                        let (discs, n) = girth.stood(at.add(by), yaw, share);
                        let out = place.out_of(&discs[..n]);
                        if out.left <= slack && out.push.len() <= slide {
                            at = at.add(by).add(out.push);
                            break;
                        }
                    }
                }
                break;
            }
            // It is the turn that has no room: a walk steps back to make it, or
            // does not make it.
            if matches!(self.act, Act::Go { .. }) && yaw != was {
                let (discs, n) = girth.stood(at, was, share);
                if place.out_of(&discs[..n]) == Out::CLEAR {
                    let pace = far.max(fx(1, 50));
                    let back = |yaw| spin(V3::new(pace.neg(), Fx::ZERO, Fx::ZERO), yaw);
                    // Back and round at once; or toward where there is room to
                    // turn; or straight back, until there is; or straight on.
                    let aside = held(here.push, pace);
                    self.facing = was;
                    let on = V3::ZERO.sub(back(was));
                    for (by, yaw) in [(back(yaw), yaw), (aside, was), (back(was), was), (on, was)] {
                        let (discs, n) = girth.stood(at.add(by), yaw, share);
                        let out = place.out_of(&discs[..n]);
                        if out.left <= slack && out.push.len() <= slide {
                            at = at.add(by).add(out.push);
                            self.facing = yaw;
                            break;
                        }
                    }
                    break;
                }
            }
            // It is in it already: out by the shorter way, and never held.
            let worse = |a: &Out, b: &Out| (a.left, a.push.len()) > (b.left, b.push.len());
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

    /// Is the way `reach` metres past its nose along `heading` wide enough?
    fn way_open(&self, place: &dyn Place, heading: Fx, reach: Fx, share: Fx) -> bool {
        const LOOKS: usize = 4;
        let (nose, wide) = self.girth.ahead();
        let r = wide.mul(share);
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
        place.out_of(&discs) == Out::CLEAR
    }

    /// **Round what is in the way**: what it was told, turned to a way that is
    /// wide enough for it. Told to stand, to strike, or with the way ahead
    /// open and no rock where it would turn, it does as it was told.
    pub fn way_round(&self, choice: Choice, place: &dyn Place) -> Choice {
        let Choice::Go { share, turn } = choice else {
            return choice;
        };
        let girth = tuning::bred_girth();
        if girth <= Fx::ZERO || self.surface != Surface::Floor || self.under() {
            return choice;
        }
        let (nose, _) = self.girth.ahead();
        let mut reach = nose.mul(tuning::bred_look_ahead()).max(Fx::ONE);
        // No further than what it is after: somebody with their back to a rock
        // is walked up to.
        if let Some(q) = self.about.quarry {
            let gap = crate::math::wide_flat_dist(q, self.at).sub(nose);
            reach = reach.min(gap.max(fx(1, 4)));
        }
        let walk = fx(2, 5);
        if self.way_open(place, self.facing, reach, girth) {
            if turn == Fx::ZERO {
                return choice;
            }
            // Turning the way it wants to, would it be turning into rock?
            let side = if turn > Fx::ZERO {
                fx(1, 16)
            } else {
                fx(-1, 16)
            };
            if self.way_open(place, self.facing.add(side), reach, girth) {
                return choice;
            }
            // Along it, until it can.
            return Choice::Go {
                share: share.max(walk),
                turn: Fx::ZERO,
            };
        }
        // The nearest open way off the one it faces, its own side first.
        let first = if turn < Fx::ZERO { -1 } else { 1 };
        // In a corner nothing is open that far: then the first few steps are.
        for reach in [reach, reach.mul(fx(1, 4))] {
            for n in 1..=5 {
                for side in [first, -first] {
                    let off = fx(side * n, 12);
                    if self.way_open(place, wrap_half(self.facing.add(off)), reach, girth) {
                        return Choice::Go {
                            share: if n > 2 { fx(1, 10) } else { walk },
                            turn: Fx::from_int(side),
                        };
                    }
                }
            }
        }
        choice
    }
}
