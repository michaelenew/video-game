//! **What the first hunt's quarry looks like**, for `--sight screen`: its pose
//! and its motion in plain words, read off the boxes the renderer hangs its skin
//! on (`sim::breed::world::boxes`, `view::bred`) and the eye draws.
//!
//! **Pose only.** Never the move's name, never what comes of it, never how long
//! is left. And **never before the body shows it**: a phase begins a few frames
//! before the eye could tell, so each sentence waits for a measure of the body
//! ([`shows`]) -- the head really down, the forefeet really up -- and a move whose
//! pose is changed until it no longer does what its sentence says is not given
//! the sentence (`tests/screen_sight.rs` fails). The table, and what it is read from, is
//! `docs/context/first-hour/evidence-screen-mode.md`.

use sim::breed::build::{MoveKind, MoveSpec};
use sim::breed::homes::FIRST_HUNT;
use sim::breed::world::{self, Live, PartBox};
use sim::{Fx, V3};

use crate::m;

/// What a body is seen to be doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    /// On its four feet, its head up.
    Level,
    /// Gathered: the windup's pose has been reached.
    Drawn(MoveKind),
    /// Let go: the strike's motion is under way.
    Loosed(MoveKind),
    /// Its head and frill hanging, after a blow.
    Sagging,
    /// Jerked by a blow it took.
    Flinching,
}

/// (the sentence said once, as it is first seen; the words `obs` keeps for it)
type Words = (&'static str, &'static str);

fn drawn(k: MoveKind) -> Option<Words> {
    Some(match k {
        MoveKind::Bite => (
            "it draws its head up and back over its shoulders, haunches sinking",
            "head drawn back over its shoulders",
        ),
        MoveKind::Charge => (
            "it drops its head low and a forefoot rakes the ground",
            "head low, legs braced",
        ),
        MoveKind::TailSweep => (
            "it twists at the hips and its tail curls up and out to one side",
            "body twisted, tail out to one side",
        ),
        MoveKind::Stomp => (
            "it lifts one forefoot high, its head up and turned aside",
            "one forefoot held high",
        ),
        MoveKind::BackKick => (
            "it leans forward onto its forefeet, shoulders dipping, its head turned aside",
            "leaning onto its forefeet",
        ),
        MoveKind::RearSlam => (
            "it rears its head and forequarters up, both forefeet off the ground",
            "reared up, both forefeet off the ground",
        ),
        MoveKind::Shake => (
            "it sinks low over all four feet, head and tail drawn to one side",
            "crouched low over all four feet",
        ),
        MoveKind::SpikeSpray => (
            "its tail lifts high over its back and quills stand up along it",
            "tail high over its back, quills standing",
        ),
        _ => return None,
    })
}

fn loosed(k: MoveKind) -> Option<Words> {
    Some(match k {
        MoveKind::Bite => ("its head comes forward and down", "head thrust low"),
        MoveKind::Charge => (
            "it runs straight ahead, head low",
            "running straight ahead, head low",
        ),
        MoveKind::TailSweep => (
            "its body spins and its tail swings across behind it, low",
            "body spun round, tail low",
        ),
        MoveKind::Stomp => (
            "the lifted forefoot comes down",
            "that forefoot down again, shoulders low",
        ),
        MoveKind::BackKick => (
            "both hind feet go out behind it, off the ground",
            "hind feet out behind it",
        ),
        MoveKind::RearSlam => (
            "it drops forward, both forefeet coming down",
            "down on its forefeet, shoulders low",
        ),
        MoveKind::Shake => (
            "it springs up and its head and tail whip round to the other side",
            "up on its feet, head thrown to one side",
        ),
        MoveKind::SpikeSpray => ("quills fly out from it", "tail swinging down"),
        _ => return None,
    })
}

impl Pose {
    /// What is said as this pose is first seen, coming from `was`.
    pub fn sentence(self, was: Pose) -> Option<&'static str> {
        match self {
            Pose::Level if was == Pose::Sagging => {
                Some("its head comes up and its frill stands up again")
            }
            Pose::Level => Some("it stands level on its four feet, head up"),
            Pose::Drawn(k) => drawn(k).map(|w| w.0),
            Pose::Loosed(k) => loosed(k).map(|w| w.0),
            Pose::Sagging => Some("its head sinks and its frill goes down"),
            Pose::Flinching => Some("it flinches"),
        }
    }

    /// What there is in it for a hand to answer, for the log: a blow gathered, let
    /// go, or spent. Never in a reply.
    pub(crate) fn to_answer(self) -> Option<&'static str> {
        match self {
            Pose::Drawn(_) => Some("drawn"),
            Pose::Loosed(_) => Some("loosed"),
            Pose::Sagging => Some("sagging"),
            Pose::Level | Pose::Flinching => None,
        }
    }

    /// The words an observation keeps for it, while it lasts.
    pub fn held(self) -> &'static str {
        match self {
            Pose::Level => "on its four feet, head up",
            Pose::Drawn(k) => drawn(k).map_or("moving", |w| w.1),
            Pose::Loosed(k) => loosed(k).map_or("moving", |w| w.1),
            Pose::Sagging => "head hanging, frill down",
            Pose::Flinching => "flinching",
        }
    }
}

/// The joints the sentences speak of, metres in the world.
struct Joints {
    head: [f32; 3],
    shoulders: [f32; 3],
    haunch: [f32; 3],
    tail: [f32; 3],
    fore: [[f32; 3]; 2],
    hind: [[f32; 3]; 2],
}

fn joints(l: &Live) -> Option<Joints> {
    let mut b = [PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    }; sim::beast::MAX_PARTS];
    let n = world::boxes(l, 0, V3::ZERO, &mut b);
    let at = |name: &str| {
        b[..n]
            .iter()
            .find(|p| p.name == name)
            .map(|p| [m(p.centre.x), m(p.centre.y), m(p.centre.z)])
    };
    Some(Joints {
        head: at("head")?,
        shoulders: at("shoulders")?,
        haunch: at("haunch")?,
        tail: at("tail tip")?,
        fore: [at("fore.l.foot")?, at("fore.r.foot")?],
        hind: [at("hind.l.foot")?, at("hind.r.foot")?],
    })
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// Does the body at `l` show what the sentence of this phase says? `rest` is the
/// same animal standing there, `cocked` the last of its windup.
fn shows(k: MoveKind, struck: bool, now: &Joints, rest: &Joints, cocked: &Joints) -> bool {
    let up = |a: [f32; 3], b: [f32; 3]| a[1] - b[1];
    let head = up(now.head, rest.head);
    let shoulders = up(now.shoulders, rest.shoulders);
    let haunch = up(now.haunch, rest.haunch);
    let tail = up(now.tail, rest.tail);
    let fore = [0, 1].map(|i| up(now.fore[i], rest.fore[i]));
    match (k, struck) {
        (MoveKind::Bite, false) => {
            flat(now.head, now.haunch) < flat(rest.head, rest.haunch) - 0.4 && head > 0.1
        }
        (MoveKind::Bite, true) => up(now.head, cocked.head) < -0.5,
        (MoveKind::Charge, false) => head < -0.4 && fore[0].max(fore[1]) > 0.1,
        (MoveKind::Charge, true) => flat(now.haunch, cocked.haunch) > 0.4,
        (MoveKind::TailSweep, false) => tail > 0.2,
        (MoveKind::TailSweep, true) => flat(now.tail, cocked.tail) > 1.0,
        (MoveKind::Stomp, false) => fore[0].max(fore[1]) > 0.5 && fore[0].min(fore[1]) < 0.1,
        (MoveKind::Stomp, true) => fore[0].max(fore[1]) < 0.5,
        (MoveKind::BackKick, false) => shoulders < -0.12 && head < -0.25,
        (MoveKind::BackKick, true) => {
            flat(now.hind[0], cocked.hind[0]) > 0.5 && up(now.hind[0], rest.hind[0]) > 0.3
        }
        (MoveKind::RearSlam, false) => fore[0].min(fore[1]) > 0.3 && head > 0.6,
        (MoveKind::RearSlam, true) => fore[0].max(fore[1]) < 0.4,
        (MoveKind::Shake, false) => shoulders < -0.2 && haunch < -0.2,
        (MoveKind::Shake, true) => up(now.shoulders, cocked.shoulders) > 0.4,
        (MoveKind::SpikeSpray, false) => tail > 1.0,
        // Drawn from the first live frame (`view::spoor`, `Sign::Flight`).
        (MoveKind::SpikeSpray, true) => true,
        _ => false,
    }
}

/// **The frames of a move at which each pose is first seen**, for the move the
/// body is in (its aim is fixed as it begins). `None` where the body never does
/// what the sentence says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seen {
    kind: MoveKind,
    drawn: Option<i32>,
    loosed: Option<i32>,
    sags: i32,
    level: i32,
}

/// The move the first hunt's quarry is in.
pub fn move_of(l: &Live) -> Option<MoveSpec> {
    (l.kind as usize == FIRST_HUNT && l.alive() && l.act == 3)
        .then(|| {
            world::moves_of(FIRST_HUNT)
                .0
                .get(l.index as usize)
                .copied()?
        })
        .flatten()
}

impl Seen {
    pub fn of(l: &Live) -> Option<Seen> {
        let spec = move_of(l)?;
        let at = |f: i32| {
            joints(&Live {
                act_a: f as i16,
                stun: 0,
                // Whole: what it has lost is the live body's to say ([`now`]).
                health: world::health_of(FIRST_HUNT) as i16,
                ..*l
            })
        };
        let rest = joints(&Live {
            act: 0,
            act_a: 0,
            act_b: 0,
            index: 0,
            stun: 0,
            ..*l
        })?;
        let (up, done) = (spec.startup, spec.startup + spec.active);
        let end = done + spec.recovery;
        let cocked = at(up - 1)?;
        let first = |from: i32, to: i32, struck: bool| {
            (from..to)
                .find(|f| at(*f).is_some_and(|j| shows(spec.kind, struck, &j, &rest, &cocked)))
        };
        // The slump the renderer and the blow both read (`world::spent_cue`): said
        // once it is half down.
        let sags = done + (sim::tuning::first_sag() / 2).max(1);
        let level = (sags + 1..end)
            .find(|f| {
                // Nearly back where it stands, and staying there.
                at(*f).is_some_and(|j| j.head[1] - rest.head[1] > -0.3)
                    && at(end - 1).is_some_and(|j| j.head[1] - rest.head[1] > -0.3)
                    && (*f..end)
                        .step_by(3)
                        .all(|g| at(g).is_some_and(|j| j.head[1] - rest.head[1] > -0.3))
            })
            .unwrap_or(end);
        Some(Seen {
            kind: spec.kind,
            drawn: first(1, up, false),
            loosed: first(up, done, true),
            sags,
            level,
        })
    }

    /// What is to be seen on frame `f` of it.
    pub fn at(&self, f: i32) -> Pose {
        if f >= self.level {
            Pose::Level
        } else if f >= self.sags {
            Pose::Sagging
        } else if self.loosed.is_some_and(|g| f >= g) {
            Pose::Loosed(self.kind)
        } else if self.drawn.is_some_and(|g| f >= g) {
            Pose::Drawn(self.kind)
        } else {
            Pose::Level
        }
    }
}

/// The pose of a live first quarry now, `seen` being its move's ([`Seen::of`]).
pub fn now(l: &Live, seen: Option<&Seen>) -> Pose {
    if l.stun > 0 {
        return Pose::Flinching;
    }
    match seen {
        Some(s) if l.act == 3 => match s.at(i32::from(l.act_a)) {
            // The slump is the opening's (`world::spent_cue`): when that is over
            // the frill is up, whatever is left of the recovery.
            Pose::Sagging if world::spent_cue(l).is_none() => Pose::Level,
            p => p,
        },
        _ => Pose::Level,
    }
}

/// Which way a walking body goes, off the fighter at `me`, one frame after it stood
/// at `was`: what the legs and the gap show.
pub fn going(was: &Live, l: &Live, me: V3) -> Option<&'static str> {
    if l.act != 1 || was.kind != l.kind {
        return None;
    }
    let step = l.pos().sub(was.pos());
    let to = me.sub(l.pos());
    let (x, z, tx, tz) = (m(step.x), m(step.z), m(to.x), m(to.z));
    let (along, far) = (x * tx + z * tz, x.hypot(z) * tx.hypot(tz));
    if x.hypot(z) < 0.005 || far <= 0.0 {
        return None;
    }
    Some(match along / far {
        c if c < -0.5 => "away from you",
        c if c > 0.5 => "toward you",
        _ => "across in front of you",
    })
}

/// A point a share of the way along a lane.
pub(crate) fn along(line: &sim::breed::stone::Line, share: Fx) -> V3 {
    line.from.add(line.dir.scale(line.length.mul(share)))
}
