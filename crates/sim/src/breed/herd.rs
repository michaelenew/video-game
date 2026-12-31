//! **The herds of the Shelf's plain** (`crate::shelf::open::fauna`): each a
//! swarm, one record drawn as many, whose members mind whoever comes through.
//! They give way to a fighter and close up behind him; struck, they burst away
//! from where the blow was and come together again. A herd starts no fight.
//!
//! **Where he is among them, and how long since they were struck, is in the
//! record**: in how far it was aimed to throw (`Live::dist`), which nothing
//! reads of an animal that is not throwing, and a herd never throws. So the
//! members' places are a function of the record, the frame and the floor, and
//! it is no byte of the snapshot ([`Note`]).

use super::actor::{Act, Actor};
use super::brain::{Brain, Choice};
use super::place::Place;
use super::senses::Subject;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::{V3, smoothstep, wide_flat_dist};
use crate::tuning;

/// Their rows of `breed::bred::TABLE`: one by the way from the climb-out, one
/// at the mountain's foot.
pub const CLIMB_OUT: usize = 8;
pub const MOUNTAIN: usize = 5;

/// Is this one a herd, on the lid?
pub fn is(kind: usize, lid: bool) -> bool {
    lid && (kind == CLIMB_OUT || kind == MOUNTAIN)
}

/// How many a herd is, how wide it stands (m).
pub fn many() -> u8 {
    tuning::herd_many().clamp(1, crate::breed::mind::MAX_SWARM as i32) as u8
}

/// Slower than this he is standing (m a frame).
const STILL: Fx = Fx::ratio(1, 60);
/// How far off the way he goes it stands before it turns to it, and how near
/// that it stops (turns).
const OFF: Fx = Fx::ratio(1, 16);
const ROUND: Fx = Fx::ratio(1, 64);
/// The clock's last frames: it minds the living again, and the lane opens over
/// so many of them.
const SETTLES: i32 = 40;

/// What the record holds of it: where he is from its middle, and the clock of a
/// blow, nought when it is over. While the clock runs, `him` is where the blow
/// was struck from and does not move, so nobody is thrown the other way by his
/// walking over the place they stood.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    pub him: Option<V3>,
    pub clock: i32,
}

impl Note {
    pub const NONE: Note = Note {
        him: None,
        clock: 0,
    };

    /// Twelve bits each way, in thirty-seconds of a metre, and eight of clock;
    /// `him` dead centre is a step off it, so nought is nobody.
    pub fn bits(self) -> i32 {
        let part = |v: Fx| (v.raw() >> 11).clamp(-2047, 2047) & 0xFFF;
        let at = self.him.map_or(0, |h| match (part(h.x), part(h.z)) {
            (0, 0) => 1 << 12,
            (x, z) => x << 12 | z,
        });
        at << 8 | self.clock & 0xFF
    }

    pub fn of(bits: i32) -> Note {
        // Each half back to a signed number.
        let part = |v: i32| Fx::from_raw((v << 20 >> 20) << 11);
        let at = bits >> 8 & 0xFF_FFFF;
        Note {
            him: (at != 0).then(|| V3::new(part(at >> 12), Fx::ZERO, part(at & 0xFFF))),
            clock: bits & 0xFF,
        }
    }
}

/// How long they take to burst out, stay out, and come back (frames).
fn beats() -> (i32, i32, i32) {
    (
        tuning::herd_bursts().max(1),
        tuning::herd_stays(),
        tuning::herd_gathers().max(1),
    )
}

/// How far out they are, nought to one, `clock` frames after a blow.
fn out(clock: i32) -> Fx {
    let (up, stay, down) = beats();
    if clock <= up {
        // Fast away, slowing.
        let left = Fx::ONE.sub(Fx::ratio(clock.max(0), up));
        Fx::ONE.sub(left.mul(left))
    } else {
        smoothstep(Fx::ONE.sub(Fx::ratio((clock - up - stay).max(0), down)))
    }
}

/// How far the lane is open, nought to one: shut while they are scattered.
fn lane(clock: i32) -> Fx {
    let (up, stay, down) = beats();
    if clock <= up {
        Fx::ONE.sub(smoothstep(Fx::ratio(clock, up)))
    } else {
        smoothstep(Fx::ratio((clock - up - stay - down).max(0), SETTLES))
    }
}

/// **Struck**: they burst, from where the nearest fighter stands. Already out,
/// they stay out as long again; coming back, they turn from as far as they had
/// got; the last moment before they mind him again is let go by.
pub(super) fn struck(bits: i32) -> i32 {
    let mut n = Note::of(bits);
    let (up, stay, down) = beats();
    if n.him.is_none() {
        return bits;
    }
    n.clock = match n.clock {
        0 => 1,
        c if c <= up => c,
        c if c <= up + stay => up,
        c if c <= up + stay + down => {
            let far = out(c);
            (1..=up).find(|&k| out(k) >= far).unwrap_or(up)
        }
        c => c,
    };
    n.bits()
}

/// **What a blow is worth to it**: whole to a herd that is together, and a share
/// of it to one that has scattered, for it catches fewer of them.
pub(super) fn worth(bits: i32, damage: i32) -> i32 {
    match Note::of(bits).clock {
        0 => damage,
        _ => Fx::from_int(damage)
            .mul(tuning::herd_scattered())
            .to_int()
            .max(damage.min(1)),
    }
}

/// A frame of the record: the clock runs, and he is where he is.
pub(super) fn noted(bits: i32, at: V3, fighters: &[Subject]) -> i32 {
    let was = Note::of(bits);
    let (up, stay, down) = beats();
    let over = up + stay + down;
    let clock = match was.clock {
        0 => 0,
        c if c >= (over + SETTLES).min(255) => 0,
        c => c + 1,
    };
    let him = if clock > 0 && clock <= over {
        was.him
    } else {
        nearest(at, fighters).map(|f| f.at.sub(at))
    };
    Note { him, clock }.bits()
}

fn nearest(at: V3, fighters: &[Subject]) -> Option<&Subject> {
    let near = tuning::herd_minds();
    fighters
        .iter()
        .filter(|f| wide_flat_dist(f.at, at) <= near && f.at.y.sub(at.y).abs() <= near)
        .min_by_key(|f| wide_flat_dist(f.at, at).raw())
}

/// What it does with a fighter near it, or `None` where it walks its ring.
pub(super) fn does(
    brain: &mut Brain,
    me: &Actor,
    bits: i32,
    fighters: &[Subject],
    place: &dyn Place,
) -> Option<Choice> {
    let Some(him) = nearest(me.at, fighters) else {
        return brain.engaged().then_some(Choice::Stand);
    };
    let (up, stay, _) = beats();
    let clock = Note::of(bits).clock;
    if clock > 0 && clock <= up + stay {
        let away = me.at.add(me.at.sub(him.at));
        return Some(brain.amble(me, away, Fx::ONE, place));
    }
    let pace = V3::new(him.velocity.x, Fx::ZERO, him.velocity.z);
    if pace.len() <= STILL {
        return brain.engaged().then_some(Choice::Stand);
    }
    Some(faces(me, crate::math::wide_normalized(pace)))
}

/// It stands, turned the way `on` goes: round on the spot when that has got
/// well off its nose, and not a little at a time.
pub(super) fn faces(me: &Actor, on: V3) -> Choice {
    let rel = me.to_own(me.at.add(on.scale(tuning::herd_wide())));
    let off = crate::math::atan2_turns(rel.z, rel.x);
    let turning = matches!(me.act, Act::Go { .. });
    if off.abs() <= if turning { ROUND } else { OFF } {
        return Choice::Stand;
    }
    Choice::Settle {
        share: Fx::ZERO,
        turn: off.div(me.turn_rate()),
    }
}

/// **Where one that would be at `m` from the middle is**, with him there and
/// the blow's clock where it is (`bits`): straight aside off the lane along
/// `facing`, and out from the blow, both less the further it was from him, so
/// none passes another.
pub(super) fn gives_way(m: V3, bits: i32, facing: Fx) -> V3 {
    let n = Note::of(bits);
    let Some(him) = n.him else { return m };
    let from = m.sub(him);
    let from = V3::new(from.x, Fx::ZERO, from.z);
    let mut to = m;
    let open = lane(n.clock);
    if open > Fx::ZERO {
        let (ax, az) = (cos_turns(facing), sin_turns(facing));
        let along = from.x.mul(ax).add(from.z.mul(az)).abs();
        let aside = from.z.mul(ax).sub(from.x.mul(az));
        let (long, wide) = (tuning::herd_long(), tuning::herd_wide());
        if along < long && aside.abs() < wide {
            // Whole beside him, and none at the ends.
            let near = smoothstep(Fx::ONE.sub(along.div(long)));
            let push = tuning::herd_lane()
                .mul(near)
                .mul(open)
                .mul(Fx::ONE.sub(aside.abs().div(wide)))
                // A turning walker can move the lane sideways quickly.
                // Spread the change of side over a body length so a
                // member crossing the centre cannot jump across it.
                .mul(
                    aside
                        .div(tuning::herd_long_each().max(Fx::ONE))
                        .clamp(Fx::ONE.neg(), Fx::ONE),
                );
            to = V3::new(to.x.sub(az.mul(push)), to.y, to.z.add(ax.mul(push)));
        }
    }
    if n.clock > 0 {
        let burst = tuning::herd_burst();
        let far = tuning::herd_burst_reach().max(burst);
        let d = from.len();
        if d > Fx::ZERO && d < far {
            let by = burst.mul(Fx::ONE.sub(d.div(far))).mul(out(n.clock));
            to = to.add(from.scale(by.div(d)));
            // In bounds, highest half way, and down at both ends.
            let p = out(n.clock);
            let arc = p.mul(Fx::ONE.sub(p));
            let bound = crate::fixed::sin_turns(by.div(tuning::herd_leap_long().max(Fx::ONE)))
                .abs()
                .mul(arc.add(arc));
            to.y = to.y.add(tuning::herd_leap().mul(bound));
        }
    }
    to
}

/// **Which way one at `at` looks away to**, and how much of the way round it has
/// turned (nought to one): out from the blow as it runs, and back to the way
/// the herd faces as it settles. `middle` is the herd's.
pub fn startled(at: V3, middle: V3, bits: i32) -> Option<(Fx, Fx)> {
    let n = Note::of(bits);
    let him = n.him.filter(|_| n.clock > 0)?;
    let from = at.sub(middle.add(him));
    let much = out(n.clock);
    (much > Fx::ZERO).then(|| (crate::math::atan2_turns(from.z, from.x), much))
}

/// **Where one of a herd stands about its middle**, how far and which way, from
/// its even place (`far`, `turn`): nudged off it by its number, so they stand in
/// knots with gaps between, and one in so many well outside, a straggler.
pub(super) fn strung(i: usize, far: Fx, turn: Fx) -> (Fx, Fx) {
    let h = super::swarm::member_hash(i);
    // Its two bytes, nought to one each.
    let (a, b) = (Fx::from_raw((h & 0xFF) << 8), Fx::from_raw(h & 0xFF00));
    let loose = tuning::herd_loose();
    // From `1 - loose` to `1 + loose` of the way out, and up to `herd_round`
    // of that round.
    let nudge = |v: Fx| v.add(v).sub(Fx::ONE).mul(loose);
    let out = far.mul(Fx::ONE.add(nudge(a)));
    let every = tuning::herd_stragglers().max(1) as usize;
    let out = if i % every == every - 1 {
        tuning::herd_spread()
    } else {
        out.mul(tuning::herd_core())
    };
    (out, turn.add(nudge(b).mul(tuning::herd_round())))
}
