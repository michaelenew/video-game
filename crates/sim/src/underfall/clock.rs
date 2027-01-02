//! **The pass breaker as the pit's clock** (owner, 2027-01-02: "the Underfall
//! as a race against the clock, as the pass breaker slowly turns under you and
//! you have no idea when it will come back ... a few moments of it cresting
//! through ground it splits, armored body rushing by, perhaps following the
//! player throughout, and a real danger if you wait too long that it will
//! come and kill you").
//!
//! **The animal is the real one**: the quarry ([`crate::breed::quarry`]), one
//! of the pool's eight [`crate::breed::world::Live`] records, stepped by
//! `quarry::step` like any other. This file only says *when it is there* and,
//! for three passes, *where it goes before it is let to choose*. Nothing is
//! kept for it: no field, no byte of the world's own, nothing in
//! `World::shift`. The schedule is a function of [`Heave::pit_age`](crate::heave::Heave::pit_age)
//! (frames since the Recruit woke, read back from the head that is in the
//! snapshot already); a pass's heading rides in the record's own run heading,
//! which nothing reads while it is under.
//!
//! **Three passes, then the hunt.** [`PASSES`]: the first a long way off
//! (at 75 s of the Recruit's time in the pit, the body rushing across the floor 50 m ahead of the
//! Recruit and 60 m each side of the line to the fall), the second, at 135 s,
//! nearer (30 m), the third, at 194 s, across the way 12 m ahead. They last
//! 342, 314 and 286 frames (5.7, 5.2 and 4.8 s) and are let go at about 199 s.
//! A walker reaches the fall's foot at 1:41 to 2:46 (the ledger), so before the
//! hunt; a dawdler is killed by about four minutes. A pass is the animal going under the floor at the quarry's own run
//! pace ([`tuning::quarry_runs`](crate::tuning::quarry_runs)), in the ground
//! the game draws as a wake and a crease; it is buried, so it has no
//! collision and strikes nobody. The first two are laid, run and gone
//! (the record is rested); the third is let go at its end and **is the
//! pursuit**: from there the quarry's own `Under` arm swims it after the
//! nearest fighter at `quarry_swims`, it comes up within `quarry_comes_up`, and what it does then
//! is the fight as it has always been, real and unsoftened. If it is left
//! more than [`GONE`] metres behind, or nobody is in the pit, it is rested;
//! and it comes again at the next frame that is a multiple of [`RETURN`],
//! [`SPAWN`] metres off the Recruit. No text, no timer.
//!
//! Level data (where the tracks run, how far, when), as a drift's stops and a
//! course's stones are (`tests/knobs.rs`); the speeds and the damage are the
//! quarry's own knobs. Judged by `tests/underfall_pass_breaker.rs`.

use crate::arena::Terrain;
use crate::breed::quarry;
use crate::breed::world::{Blow, LIVE, Live};
use crate::fixed::Fx;
use crate::math::{V3, atan2_turns, wide_flat_dist};
use crate::state::World;
use crate::tuning as t;

/// One pass: the frame of the Recruit's time in the pit it sets out on, how
/// far ahead of the Recruit toward the fall **the near edge of the earth its
/// back heaves** crosses ([`PASS_EDGE`] short of its axis), and how far each
/// side of the line to the fall it runs, metres.
#[derive(Clone, Copy, Debug)]
pub struct Pass {
    pub at: u32,
    pub ahead: i32,
    pub half: i32,
}

/// **How far the near edge of a pass's heaved earth is from its axis**, metres:
/// the body's radius ([`quarry::PASS_GIRTH`], 12 m, half its 24 m thickness)
/// and the skirt of earth it heaves up its flanks, 8 m more. A pass is laid so
/// that this edge is `ahead` metres from the Recruit: nobody is rolled over by
/// a pass that was meant to miss.
pub const PASS_EDGE: i32 = 20;

/// At 75 s, 135 s and 194 s; the gaps after each pass (54.3 s, then 53.8 s)
/// shrink; each nearer than the last, the last across the way.
pub const PASSES: [Pass; 3] = [
    Pass {
        at: 4500,
        ahead: 50,
        half: 60,
    },
    Pass {
        at: 8100,
        ahead: 30,
        half: 55,
    },
    Pass {
        at: 11640,
        ahead: 12,
        half: 50,
    },
];

/// The hunt comes again at every frame that is a multiple of this (thirty
/// seconds), once the third pass is over, if it has been left behind.
pub const RETURN: u32 = 1800;
/// How far off the Recruit it is laid for a return, and how far behind it
/// is let go, metres.
pub const SPAWN: i32 = 70;
pub const GONE: i32 = 140;
/// A fighter this close to its root, looming, is dived under, metres.
pub const ROOT: i32 = 5;
/// A record this far from everybody may be put to sleep to make room.
pub const EVICT: i32 = 100;
/// The most its root may rise in a frame (about seventy degrees at its
/// swimming pace): it does not swim up a face.
const RISE: Fx = Fx::ratio(1, 2);
/// The way the pit goes, on the map: the foot of the great fall. What is
/// "ahead" is toward it.
pub const FALL: (i32, i32) = (4, 515);
/// **The pit's own ground, on the map**, metres: `x` and `z` ranges of the
/// lower land under the roof, from the Lip to past the foot of the fall
/// ([`FALL`]). The clock is the pit's: a fighter anywhere else on the
/// Underfall's map (the bowl's camp, Harrowgate, the valley beyond) is not
/// its quarry.
pub const PIT_X: (i32, i32) = (-250, 250);
pub const PIT_Z: (i32, i32) = (0, 700);

/// Is this map point (metres) in the pit's ground?
pub fn in_the_pit(x: Fx, z: Fx) -> bool {
    let within = |v: Fx, (lo, hi): (i32, i32)| v >= Fx::from_int(lo) && v <= Fx::from_int(hi);
    within(x, PIT_X) && within(z, PIT_Z)
}

/// A track's floor may change this much in four metres (about twenty degrees),
/// or it is not laid there.
const SLOPE: i32 = 3;

/// How many frames a pass lasts: its length at the quarry's run pace.
pub fn frames(p: &Pass) -> u32 {
    let far = (2 * p.half) as i64;
    (far * 60 * 65536 / t::quarry_runs().raw().max(1) as i64) as u32
}

/// **Which pass is out at this age, and how many frames into it**; the frame
/// it ends on is `frames` in.
pub fn window(age: u32) -> Option<(usize, u32)> {
    PASSES.iter().enumerate().find_map(|(k, p)| {
        let into = age.checked_sub(p.at)?;
        (into <= frames(p)).then_some((k, into))
    })
}

/// **One swell** (2027-01-02, the owner: "its midsection cresting for a few
/// moments then falling"): the back comes up over this many frames (two
/// seconds) and goes down over as many.
const SWELL: i32 = 120;

/// **How high pass `k`'s back rides `into` frames in**, nought to one (the axis
/// [`quarry::PASS_GIRTH`] under the plane, to the axis on it: a crest of one
/// stands that far over the plane): up over [`SWELL`] frames, held, and down
/// over the last [`SWELL`]. It is what the quarry is drawn, ploughs and is
/// heard by (`quarry::Tail::cresting`), the clock's own and a function of
/// nothing but the frame.
pub fn crest(k: usize, into: u32) -> Fx {
    let left = frames(&PASSES[k]).saturating_sub(into);
    let rise = Fx::ratio((into as i32).clamp(0, SWELL), SWELL);
    let fall = Fx::ratio((left as i32).clamp(0, SWELL), SWELL);
    crate::math::smoothstep(rise.min(fall))
}

/// The age after which it is the hunt, not a pass.
pub fn hunt_from() -> u32 {
    let last = PASSES[PASSES.len() - 1];
    last.at + frames(&last)
}

/// Is the straight way from `from` along `dir` for `len` metres floor it could
/// go under: in the pit, and nowhere a cliff?
fn fits(here: &Terrain, from: V3, dir: V3, len: i32) -> bool {
    let mut was = here.still_at(from);
    let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x).scale(quarry::PASS_GIRTH);
    for s in (4..=len).step_by(4) {
        let at = from.add(dir.scale(Fx::from_int(s)));
        let up = V3::new(at.x, from.y, at.z);
        let floor = here.still_at(up);
        // **Its back is 24 m thick**: no cliff under either flank.
        let flank = |edge: V3| here.on_upper(V3::new(edge.x, from.y, edge.z));
        if here.on_upper(up)
            || flank(at.add(side))
            || flank(at.sub(side))
            || floor.sub(was).abs() > Fx::from_int(SLOPE)
        {
            return false;
        }
        was = floor;
    }
    true
}

/// How long its back is behind its head, metres, and a little more.
const BODY: i32 = 52;

/// **Is a pass's whole track dry land**: from its body's end behind `from` to
/// `run` metres along `dir`, no water deeper than a fighter's waist (a
/// stream is not a lake). It throws earth up, and a lake has none to throw.
fn dry(here: &Terrain, from: V3, dir: V3, run: i32, whole: bool) -> bool {
    let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x).scale(quarry::PASS_GIRTH);
    let back = if whole { BODY } else { 36 };
    (-back..=run).step_by(4).all(|s| {
        let at = from.add(dir.scale(Fx::from_int(s)));
        // Its back is 24 m thick: the flanks are over the ground too (and,
        // where there is no such corridor, the centre line alone).
        !deep(here, at) && (!whole || (!deep(here, at.add(side)) && !deep(here, at.sub(side))))
    })
}

/// **Is the pit's water over this x, z a lake's**: deeper than a fighter's
/// waist, where a pass's plate throws water and not earth (the game's wake
/// asks, 2027-01-02). An ankle stream is ground. The same threshold as [`dry`].
pub fn deep(here: &Terrain, at: V3) -> bool {
    here.water_depth_at(crate::atlas::lower_land(at.x, at.z))
        .is_some_and(|d| d > t::body_height().mul(Fx::ratio(1, 2)))
}

/// A pass may be laid here: [`fits`] and [`dry`].
fn lays(here: &Terrain, from: V3, dir: V3, len: i32, run: i32) -> bool {
    fits(here, from, dir, len) && dry(here, from, dir, run, true)
}

/// The same way, the other way round.
fn turned_back(v: V3) -> V3 {
    V3::new(v.x.neg(), Fx::ZERO, v.z.neg())
}

/// The way toward the fall from `me`, flat and unit, in the world's frame.
fn forward(me: V3, origin: V3) -> V3 {
    let to = V3::new(
        Fx::from_int(FALL.0).sub(origin.x).sub(me.x),
        Fx::ZERO,
        Fx::from_int(FALL.1).sub(origin.z).sub(me.z),
    );
    let f = to.normalized();
    if f == V3::ZERO {
        V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE)
    } else {
        f
    }
}

/// A point on the floor, at the floor's height.
fn on_floor(here: &Terrain, at: V3, ref_y: Fx) -> V3 {
    V3::new(at.x, here.still_at(V3::new(at.x, ref_y, at.z)), at.z)
}

/// **Where pass `k` starts and which way it goes** for a Recruit at `me`: on
/// the side the pass alternates to, or the other if that is no floor; and if
/// neither is (the foot of the fall, the apron), **the nearest floor that fits
/// within 40 m of the Recruit, on any bearing**, its track across the way or
/// along it, whole or half as long. `None` only where nothing fits at all.
pub fn lay(here: &Terrain, me: V3, origin: V3, k: usize) -> Option<(V3, Fx)> {
    let p = PASSES[k];
    let f = forward(me, origin);
    let l = V3::new(f.z.neg(), Fx::ZERO, f.x);
    let first = if k % 2 == 0 { 1 } else { -1 };
    let usual = [first, -first].into_iter().find_map(|side| {
        let across = l.scale(Fx::from_int(-side));
        let start = on_floor(
            here,
            me.add(f.scale(Fx::from_int(p.ahead + PASS_EDGE)))
                .add(l.scale(Fx::from_int(side * p.half))),
            me.y,
        );
        lays(here, start, across, 2 * p.half, 2 * p.half)
            .then(|| (start, atan2_turns(across.z, across.x)))
    });
    // **Dry land first, within 60 m, then the nearest floor that fits**: the
    // foot of the great fall is a pool with no dry track a pass's length near
    // it, and the clock does not skip a pass there.
    usual.or_else(|| {
        // Its whole back on dry land, then its centre line, then any floor.
        for (dry_only, whole) in [(true, true), (true, false), (false, false)] {
            for r in [10, 20, 30, 40, 50, 60] {
                if !dry_only && r > 40 {
                    break;
                }
                for i in 0..16 {
                    let start = on_floor(
                        here,
                        me.add(V3::from_turns(Fx::ratio(i, 16)).scale(Fx::from_int(r))),
                        me.y,
                    );
                    for len in [2 * p.half, p.half] {
                        for across in [l, turned_back(l)] {
                            if fits(here, start, across, len)
                                && (!dry_only || dry(here, start, across, 2 * p.half, whole))
                            {
                                return Some((start, atan2_turns(across.z, across.x)));
                            }
                        }
                    }
                }
            }
        }
        None
    })
}

/// **Where the hunt comes from**: [`SPAWN`] metres behind the Recruit, or
/// either side, or any bearing, on floor that runs level to the Recruit.
pub fn pursuit_point(here: &Terrain, me: V3, origin: V3) -> Option<V3> {
    let f = forward(me, origin);
    let l = V3::new(f.z.neg(), Fx::ZERO, f.x);
    let far = Fx::from_int(SPAWN);
    let ways = [turned_back(f), l, turned_back(l)]
        .into_iter()
        .chain((0..16).map(|i| V3::from_turns(Fx::ratio(i, 16))));
    for way in ways {
        let at = on_floor(here, me.add(way.scale(far)), me.y);
        if !here.on_upper(V3::new(at.x, me.y, at.z)) && fits(here, at, turned_back(way), SPAWN) {
            return Some(at);
        }
    }
    None
}

impl World {
    /// **A slot for the clock's animal**: a free one, or else the record
    /// furthest from every fighter, if that is at least [`EVICT`] metres off
    /// (it goes dormant and wakes again as a fighter comes to its home; its
    /// wounds are not kept). `None` if all eight are about the Recruit.
    fn clock_slot(&mut self) -> Option<usize> {
        if let Some(s) = self.bred.live.iter().position(|l| !l.here()) {
            return Some(s);
        }
        let present = self.present();
        let away = |l: &Live| {
            self.players[..present]
                .iter()
                .map(|p| wide_flat_dist(l.pos(), p.pos))
                .min()
                .unwrap_or(Fx::MAX)
        };
        let (s, d) = (0..LIVE)
            .filter(|&s| !quarry::is(&self.bred.live[s]))
            .map(|s| (s, away(&self.bred.live[s])))
            .max_by_key(|&(_, d)| d)?;
        (d >= Fx::from_int(EVICT)).then(|| {
            self.bred.live[s] = Live::EMPTY;
            s
        })
    }

    /// **Tend the pass breaker**, once a frame, after the pool has stepped and
    /// with `before` the pool as that step found it. In the pit only, while
    /// the Recruit's clock runs. **The blow its back has out** along a pass,
    /// if a plate is out of the floor (`quarry::pass_blow`).
    pub(crate) fn tend_the_pass_breaker(
        &mut self,
        before: &[Live; LIVE],
        here: &Terrain,
    ) -> Option<Blow> {
        if !self.bred.on || !crate::underfall::is(self.arena) {
            return None;
        }
        let age = self.heave.pit_age()?;
        // **A killed one stays killed**: its carcass is the hunt's end. Nothing
        // more is laid while it lies.
        if self.bred.live.iter().any(|l| quarry::is(l) && !l.alive()) {
            return None;
        }
        let ours = self
            .bred
            .live
            .iter()
            .position(|l| quarry::is(l) && l.alive());
        let origin = self.map_origin();
        let present = self.present();
        // The fighters in the pit, nearest the quarry first if it is out.
        let mut who = None;
        let mut nearest = Fx::MAX;
        for i in 0..present {
            let p = &self.players[i];
            let on_map = p.pos.add(origin);
            if p.health <= 0 || here.on_upper(p.pos) || !in_the_pit(on_map.x, on_map.z) {
                continue;
            }
            let d = ours.map_or(Fx::ZERO, |s| wide_flat_dist(self.bred.live[s].pos(), p.pos));
            if who.is_none() || d < nearest {
                (who, nearest) = (Some(i), d);
            }
        }
        let Some(who) = who else {
            if let Some(s) = ours {
                self.bred.live[s] = Live::EMPTY;
            }
            return None;
        };
        let me = self.players[who].pos;
        let (seed, seats) = (self.frame | 1, self.seats as usize);
        let pass = window(age);
        let on_pass = pass.is_some_and(|(k, into)| into > 0 && into < frames(&PASSES[k]));

        // **It is a thing of the ground, and does not swim up a face**: a
        // stroke that would lift its root more than [`RISE`] in a frame is not
        // made. A climber well above the floor is out of its blows' reach
        // (`tests/underfall_pass_breaker.rs`, `the_climb_is_out_of_its_reach`).
        if let Some(s) = ours
            && !on_pass
            && quarry::is(&before[s])
        {
            let (was, now) = (before[s].pos(), self.bred.live[s].pos());
            if now.y.sub(was.y) > RISE {
                let l = &mut self.bred.live[s];
                (l.x, l.y, l.z) = (was.x.raw(), was.y.raw(), was.z.raw());
            }
        }

        if let Some((k, into)) = pass {
            let p = PASSES[k];
            if into == 0 {
                if ours.is_none()
                    && let Some((root, heading)) = lay(here, me, origin, k)
                    && let Some(s) = self.clock_slot()
                {
                    self.bred.live[s] = quarry::passing(root, heading, seed, seats);
                }
            } else if let Some(s) = ours {
                if into >= frames(&p) {
                    // The end: the first two are gone; the third is let go.
                    if k + 1 < PASSES.len() {
                        self.bred.live[s] = Live::EMPTY;
                    } else {
                        // Let go: whom the back ran over is struck again.
                        quarry::pass_over(&mut self.bred.live[s]);
                        self.bred.live[s].struck = 0;
                    }
                } else {
                    let was = before[s].pos();
                    let heading = quarry::pass_heading(&before[s]);
                    let to =
                        was.add(V3::from_turns(heading).scale(t::quarry_runs().mul(crate::DT)));
                    let y = here.still_at(V3::new(to.x, was.y, to.z));
                    quarry::pass_to(
                        &mut self.bred.live[s],
                        V3::new(to.x, y, to.z),
                        heading,
                        crest(k, into),
                        |v| here.still_at(v),
                    );
                    return quarry::pass_blow(&self.bred.live[s], s);
                }
            } else if k + 1 == PASSES.len() && into == frames(&p) {
                // The last pass could not be laid: the hunt is let go at its
                // own point now, not half a minute on.
                self.lay_the_hunt(here, me, origin, seed, seats);
            }
            return None;
        }
        // **Nobody may live on its root**: its blows do not reach the ground by
        // it, so a fighter who walks up and stands there is never touched.
        // Looming, with a fighter within [`ROOT`] of it, it dives and comes
        // up under them, with the burst's own warning: a Recruit who sees it
        // and steps out takes nothing. (The first hunt is not the clock's.)
        if let Some(s) = ours {
            for i in 0..present {
                let p = &self.players[i];
                if p.health > 0
                    && !here.on_upper(p.pos)
                    && quarry::dive_under(&mut self.bred.live[s], p.pos, Fx::from_int(ROOT))
                {
                    break;
                }
            }
        }
        if age < hunt_from() {
            return None;
        }
        match ours {
            Some(s) => {
                let gone = Fx::from_int(GONE);
                if wide_flat_dist(self.bred.live[s].pos(), me) > gone {
                    self.bred.live[s] = Live::EMPTY;
                }
            }
            None if self.frame % RETURN == 0 => self.lay_the_hunt(here, me, origin, seed, seats),
            None => {}
        }
        None
    }

    /// The hunt, [`SPAWN`] metres off the Recruit.
    fn lay_the_hunt(&mut self, here: &Terrain, me: V3, origin: V3, seed: u32, seats: usize) {
        if let Some(at) = pursuit_point(here, me, origin)
            && let Some(s) = self.clock_slot()
        {
            self.bred.live[s] = quarry::born(at, seed, seats);
        }
    }
}
