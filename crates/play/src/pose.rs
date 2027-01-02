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
//!
//! **The Underfall's crossing** ([`CROSSING`]) is told the same way, by [`Pose::said`],
//! [`Pose::holds`] and [`Pose::answered`]: words by kind and move ([`words`]), measures
//! by the body's own length ([`shown`]). Those bodies have no frill and no sag, so a
//! pose let go is held until they stand as they did.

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

/// **The five kinds met on the way over the Underfall's crossing**: the ford
/// hunter (six legs, no tail), the den guard (eight legs, a frill, no tail), the
/// spitter (1.2 m), the armoured swimmer (1.4 m) and the far shore's hunter (two
/// legs).
pub const CROSSING: [usize; 5] = [4, 7, 17, 22, 23];

/// Has this kind words of its own for its poses?
pub fn posed(kind: usize) -> bool {
    kind == FIRST_HUNT || CROSSING.contains(&kind)
}

/// What a move of a crossing kind is told by: gathered, or let go. `None` where the
/// body shows nothing the words could say: the curl's and the guard's halves below.
fn words(kind: usize, k: MoveKind, struck: bool) -> Option<Words> {
    use MoveKind::*;
    Some(match (kind, k, struck) {
        // The ford hunter.
        (4, Bite, false) => (
            "it draws its head back over its body",
            "head drawn back over its body",
        ),
        (4, Stomp, false) => (
            "it lifts one forefoot high, its head turned aside",
            "one forefoot raised high",
        ),
        // The den guard.
        (7, Bite, false) => (
            "it draws its head up and back, its body sinking",
            "head drawn up and back",
        ),
        (7, LegStab, false) => (
            "it lifts both forefeet up and out in front of it",
            "both forefeet raised in front of it",
        ),
        (7, LegStab, true) => (
            "its raised forefeet come down in front of it",
            "forefeet reaching out in front of it",
        ),
        (7, BellyFlop, false) => (
            "it rears its front up, both forefeet off the ground",
            "front raised, head high",
        ),
        (7, BellyFlop, true) => (
            "its whole body drops, its legs splaying out",
            "body low, legs splayed out",
        ),
        (7, Rush, false) => (
            "it draws its body back, lifting one forefoot and then the other",
            "body drawn back over its hind feet",
        ),
        // The two with six legs and eight, alike.
        (4 | 7, Bite, true) => ("its head comes forward and down", "head thrust low"),
        (4, Stomp, true) => ("the lifted forefoot comes down", "that forefoot down again"),
        (4, RearSlam, false) => (
            "it rears its head and forequarters up, both forefeet off the ground",
            "reared up, both forefeet off the ground",
        ),
        (4, RearSlam, true) => (
            "it drops forward, both forefeet coming down",
            "down on its forefeet, head low",
        ),
        (4 | 7, Shake, false) => (
            "it sinks low over all its feet, head dropping",
            "crouched low over all its feet",
        ),
        (4 | 7, Shake, true) => (
            "it springs up and its head whips round to one side",
            "up on its feet, head thrown to one side",
        ),
        (4, Rush, false) => (
            "its head drops low as its forefeet step down one after the other",
            "head low, forefeet set",
        ),
        (4 | 7, Rush, true) => (
            "it runs straight ahead, head low",
            "stretched out ahead, head low",
        ),
        // The spitter.
        (17, Spit, false) => (
            "it draws its head up and back, a wet bead gathering at its mouth",
            "head drawn up and back, a wet bead at its mouth",
        ),
        (17, Spit, true) => ("something wet flies out of its mouth", "head forward again"),
        (17, Bite, false) => ("it draws its head back", "head drawn back"),
        (17, Bite, true) => ("it pushes forward, head up", "pushed forward, head up"),
        (17, TailTrip, false) => (
            "its body twists and its tail lifts out to one side",
            "body twisted, tail out to one side",
        ),
        (17 | 23, TailTrip, true) => (
            "its body spins and its tail swings across to the other side",
            "body spun round, tail out to the other side",
        ),
        (17, Rake, false) => ("it rocks back on its feet", "rocked back"),
        (17, Rake, true) => ("it rocks forward again", "rocked forward"),
        (17, Pounce, false) => (
            "it crouches, head low and tail up",
            "crouched, head low, tail up",
        ),
        (17, Pounce, true) => (
            "it springs off the ground, forefeet reaching out in front",
            "front up, forefeet reaching",
        ),
        (17, Leap, false) => (
            "it sinks a little on all four feet, head level, tail lifting",
            "sunk a little, head level, tail up",
        ),
        (17, Leap, true) => (
            "all four feet leave the ground together, its body level",
            "off the ground, body level",
        ),
        (17, Shoulder, false) => (
            "its front dips and its head turns away to one side",
            "front low, head turned aside",
        ),
        (17, Shoulder, true) => (
            "its front comes up again and forward, head still turned aside",
            "front up again, head turned aside",
        ),
        // The armoured swimmer.
        (22, Conjure, false) => ("it hunches down low", "hunched down low"),
        (22 | 23, Conjure, true) => ("its body comes up again", "body up again"),
        (22, Bite, false) => ("it lifts its head", "head lifted"),
        (22, Bite, true) => ("it pushes forward, head up", "pushed forward, head up"),
        (22, LegStab, false) => (
            "it lifts one forefoot and reaches it forward",
            "one forefoot raised in front of it",
        ),
        (22, LegStab, true) => (
            "the lifted forefoot comes down in front of it",
            "that forefoot down in front of it",
        ),
        // Cocked and struck are one pose (`strike::motion`): nothing new to say.
        (22, Curl, false) => (
            "its legs draw in under it and its tail wraps round its side",
            "legs drawn in, tail wrapped round its side",
        ),
        (22, Shoulder, false) => (
            "its head and tail turn to one side",
            "head and tail turned to one side",
        ),
        (22, Shoulder, true) => (
            "it pushes forward, head still turned aside",
            "pushed forward, head turned aside",
        ),
        // Its five frames of gathering move no joint far enough to see.
        (22, Guard, true) => ("its whole body lifts a little", "body lifted a little"),
        (22, Rush, false) => ("its tail lifts up behind it", "tail up behind it"),
        // The far shore's hunter.
        // **One pose, two moves**: nothing but the floor tells them apart.
        (23, Conjure | Shake, false) => ("it sinks down on its legs", "sunk down on its legs"),
        (23, Shake, true) => (
            "it springs up and its tail swings out to one side",
            "up on its legs, tail out to one side",
        ),
        (23, TailTrip, false) => (
            "its tail swings out to one side, low",
            "tail out to one side, low",
        ),
        (23, Shoulder, false) => (
            "it draws back, its front dipping and its tail turning to one side",
            "drawn back, front low, tail to one side",
        ),
        (23, Shoulder, true) => (
            "it pushes forward, its front coming up",
            "pushed forward, front up",
        ),
        (23, SpikeSpray, false) => (
            "its tail lifts high over its back and quills stand up along it",
            "tail high over its back, quills standing",
        ),
        (23, SpikeSpray, true) => ("quills fly out from it", "tail swinging down"),
        (23, Rush, false) => ("its tail lifts up behind it", "tail up behind it"),
        (22 | 23, Rush, true) => ("it runs straight ahead", "stretched out ahead"),
        _ => return None,
    })
}

impl Pose {
    /// [`Pose::sentence`], for a body of this kind.
    pub fn said(self, kind: usize, was: Pose) -> Option<&'static str> {
        if kind == FIRST_HUNT {
            return self.sentence(was);
        }
        match self {
            Pose::Level => Some("it stands as it did before"),
            Pose::Drawn(k) => words(kind, k, false).map(|w| w.0),
            Pose::Loosed(k) => words(kind, k, true).map(|w| w.0),
            Pose::Sagging => None,
            Pose::Flinching => Some("it flinches"),
        }
    }

    /// [`Pose::held`], for a body of this kind.
    pub fn holds(self, kind: usize) -> &'static str {
        if kind == FIRST_HUNT {
            return self.held();
        }
        match self {
            Pose::Level | Pose::Sagging => "standing",
            Pose::Drawn(k) => words(kind, k, false).map_or("moving", |w| w.1),
            Pose::Loosed(k) => words(kind, k, true).map_or("moving", |w| w.1),
            Pose::Flinching => "flinching",
        }
    }

    /// What there is in it to answer (`to_answer`), for a body of this kind: a pose
    /// that leads to no blow is a thing seen, and nothing to dodge.
    pub fn answered(self, kind: usize) -> Option<&'static str> {
        let harmless = |k| {
            world::moves_of(kind)
                .0
                .iter()
                .flatten()
                .any(|m| m.kind == k && m.damage <= 0)
        };
        match self {
            Pose::Drawn(k) | Pose::Loosed(k) if kind != FIRST_HUNT && harmless(k) => None,
            p => p.to_answer(),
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

/// A crossing kind's drawn boxes, and how it stands.
struct Drawn {
    parts: [PartBox; sim::beast::MAX_PARTS],
    n: usize,
}

const FEET: [&str; 4] = ["fore.l.foot", "fore.r.foot", "hind.l.foot", "hind.r.foot"];

impl Drawn {
    fn of(l: &Live) -> Drawn {
        let mut parts = [PartBox {
            centre: V3::ZERO,
            axes: [V3::ZERO; 3],
            half: V3::ZERO,
            name: "",
        }; sim::beast::MAX_PARTS];
        let n = world::boxes(l, 0, V3::ZERO, &mut parts);
        Drawn { parts, n }
    }

    fn at(&self, name: &str) -> Option<[f32; 3]> {
        self.parts[..self.n]
            .iter()
            .find(|p| p.name == name)
            .map(|p| [m(p.centre.x), m(p.centre.y), m(p.centre.z)])
    }

    /// Where a part is **on the body**: along it from the haunches toward the
    /// shoulders, up, and to its side, so that a turning body measures the same.
    fn on(&self, name: &str) -> Option<[f32; 3]> {
        let (p, o, s) = (self.at(name)?, self.at("haunch")?, self.at("shoulders")?);
        let long = flat(s, o).max(0.001);
        let (ax, az) = ((s[0] - o[0]) / long, (s[2] - o[2]) / long);
        let (x, z) = (p[0] - o[0], p[2] - o[2]);
        Some([x * ax + z * az, p[1], z * ax - x * az])
    }
}

/// [`shows`] for a crossing kind. **Measured by the body's own length**: the least
/// that counts as a part having moved is a twentieth of it (`t`): 6 cm on the spitter,
/// 22 on the den guard. (The sim's own least for a windup is a sixteenth, of the whole
/// trunk: `strike::BODY_TELL`.)
fn shown(
    kind: usize,
    k: MoveKind,
    struck: bool,
    now: &Drawn,
    rest: &Drawn,
    cocked: &Drawn,
) -> Option<bool> {
    use MoveKind::*;
    words(kind, k, struck)?;
    let t = m(world::size_of(kind).0) / 20.0;
    // Off where it stands, and off the last of its windup.
    let off = |name: &str| {
        let (a, b) = (now.on(name)?, rest.on(name)?);
        Some([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
    };
    let since = |name: &str| {
        let (a, b) = (now.on(name)?, cocked.on(name)?);
        Some([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
    };
    let gone = flat(now.at("haunch")?, cocked.at("haunch")?);
    let (head, trunk, hips) = (off("head")?, off("shoulders")?, off("haunch")?);
    let tail = || off("tail tip");
    let fore = || Some([off("fore.l.foot")?[1], off("fore.r.foot")?[1]]);
    let lowest = || {
        FEET.iter()
            .try_fold(f32::MAX, |a, f| Some(a.min(off(f)?[1])))
    };
    Some(match (kind, k, struck) {
        (4, Bite, false) => head[0] < -2.0 * t,
        (4 | 7, Bite, true) => since("head")?[1] < -2.0 * t,
        (4, Stomp, false) => {
            let f = fore()?;
            f[0] > 2.5 * t && f[1] < 0.5 * t && head[2].abs() > t
        }
        (4, Stomp, true) => fore()?[0] < 1.5 * t,
        (4, RearSlam, false) => fore()?[0].min(fore()?[1]) > 1.5 * t && head[1] > 2.0 * t,
        (4, RearSlam, true) => fore()?[0].max(fore()?[1]) < 2.0 * t,
        (4 | 7, Shake, false) => hips[1] < -t && trunk[1] < -t && head[1] < -1.5 * t,
        (4 | 7, Shake, true) => since("shoulders")?[1] > 2.0 * t && head[2].abs() > t,
        (4, Rush, false) => head[1] < -2.5 * t && fore()?[1] > t,
        (7, Bite, false) => head[0] < -1.5 * t && head[1] > t && hips[1] < -0.5 * t,
        (7, LegStab, false) => fore()?[0].min(fore()?[1]) > t,
        (7, LegStab, true) => fore()?[0].max(fore()?[1]) < 1.5 * t,
        (7, BellyFlop, false) => fore()?[0].min(fore()?[1]) > 3.0 * t && head[1] > 2.0 * t,
        (7, BellyFlop, true) => since("haunch")?[1] < -2.0 * t,
        // The first foot down again and the second up.
        (7, Rush, false) => {
            let back = flat(now.at("haunch")?, rest.at("haunch")?);
            fore()?[0] < 0.5 * t && fore()?[1] > t && back > t
        }
        (17, Spit, false) => head[0] < -t && head[1] > 1.5 * t,
        // Drawn from the first live frame (`view::spoor`, `Sign::Flight`).
        (17, Spit, true) | (23, SpikeSpray, true) => true,
        (17, Bite, false) => head[0] < -t,
        (17, Bite, true) => gone > 2.0 * t && head[1] > t,
        (22, Bite, false) => head[1] > 2.0 * t,
        (22, Bite, true) => gone > 2.0 * t && head[1] > 2.0 * t,
        (17, TailTrip, false) => tail()?[2].abs() > 2.5 * t && tail()?[1] > t,
        (23, TailTrip, false) => tail()?[2].abs() > 3.0 * t,
        (17 | 23, TailTrip, true) => since("tail tip")?[2].abs() > 6.0 * t,
        (17, Rake, false) => flat(now.at("haunch")?, rest.at("haunch")?) > t,
        (17, Rake, true) => gone > 1.5 * t,
        (17, Pounce, false) => head[1] < -3.0 * t && tail()?[1] > 2.0 * t,
        (17, Pounce, true) => lowest()? > t && since("head")?[1] > t,
        (17, Leap, false) => hips[1] < -t && tail()?[1] > 2.0 * t,
        (17, Leap, true) => lowest()? > 3.0 * t,
        (17, Shoulder, false) => head[1] < -2.0 * t && head[2].abs() > 2.0 * t,
        (17, Shoulder, true) => since("head")?[1] > 2.0 * t && gone > t,
        (22, Conjure, false) => hips[1] < -t && trunk[1] < -t,
        (23, Conjure | Shake, false) => head[1] < -t && hips[1] < -0.5 * t,
        (22 | 23, Conjure, true) => since("haunch")?[1] > t,
        (22, LegStab, false) => fore()?[0] > 2.0 * t && fore()?[1] < t,
        (22, LegStab, true) => fore()?[0] < t,
        (22, Curl, false) => tail()?[2].abs() > 4.0 * t && lowest()? > t,
        (22, Shoulder, false) => head[2].abs() > t && tail()?[2].abs() > t,
        (22, Shoulder, true) => gone > 2.0 * t,
        (22, Guard, true) => hips[1] > t,
        (22, Rush, false) => tail()?[1] > 3.0 * t,
        (23, Rush, false) => tail()?[1] > 2.0 * t,
        (4 | 7 | 22 | 23, Rush, true) => gone > 3.0 * t,
        (23, Shake, true) => since("haunch")?[1] > t && tail()?[2].abs() > 3.0 * t,
        (23, Shoulder, false) => head[1] < -t && tail()?[2].abs() > 2.0 * t,
        (23, Shoulder, true) => gone > 3.0 * t,
        (23, SpikeSpray, false) => tail()?[1] > 5.0 * t,
        _ => false,
    })
}

/// Does it stand as it did, to the eye: no part of it moved by what [`shown`] counts?
fn stood(kind: usize, now: &Drawn, rest: &Drawn) -> bool {
    let t = m(world::size_of(kind).0) / 20.0;
    ["head", "shoulders", "haunch", "tail tip"]
        .iter()
        .chain(&FEET)
        .all(|name| match (now.on(name), rest.on(name)) {
            (Some(a), Some(b)) => (0..3).all(|i| (a[i] - b[i]).abs() < t),
            _ => true,
        })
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

/// The move a crossing kind is in.
fn crossing_move(l: &Live) -> Option<MoveSpec> {
    let kind = l.kind as usize;
    (CROSSING.contains(&kind) && l.alive() && l.act == 3)
        .then(|| *world::moves_of(kind).0.get(l.index as usize)?)
        .flatten()
}

impl Seen {
    /// When each pose of a crossing kind's move is first seen. Nothing sags: it is
    /// let go until it stands as it did, or, where nothing was said of the letting
    /// go, drawn until then.
    fn crossing(l: &Live, spec: &MoveSpec) -> Seen {
        let kind = l.kind as usize;
        // Whole and out of any stride: what it has lost is not the move's to show.
        let whole = Live {
            stun: 0,
            health: world::health_of(kind) as i16,
            ..*l
        };
        let at = |f: i32| {
            Drawn::of(&Live {
                act_a: f as i16,
                ..whole
            })
        };
        let rest = Drawn::of(&Live {
            act: 0,
            act_a: 0,
            act_b: 0,
            index: 0,
            ..whole
        });
        let (up, done) = (spec.startup, spec.startup + spec.active);
        let end = done + spec.recovery;
        let cocked = at(up - 1);
        let first = |from: i32, to: i32, struck: bool| {
            (from..to)
                .find(|f| shown(kind, spec.kind, struck, &at(*f), &rest, &cocked).unwrap_or(false))
        };
        let level = (done..end)
            .rev()
            .take_while(|f| stood(kind, &at(*f), &rest))
            .last()
            .unwrap_or(end);
        Seen {
            kind: spec.kind,
            drawn: first(1, up, false),
            loosed: first(up, done, true),
            sags: i32::MAX,
            level,
        }
    }

    pub fn of(l: &Live) -> Option<Seen> {
        if let Some(spec) = crossing_move(l) {
            return Some(Seen::crossing(l, &spec));
        }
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
        // once it is half down, and held to the end of the recovery.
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

/// The pose of a live first quarry, or of a crossing kind, now, `seen` being its move's ([`Seen::of`]).
pub fn now(l: &Live, seen: Option<&Seen>) -> Pose {
    if l.stun > 0 {
        return Pose::Flinching;
    }
    match seen {
        Some(s) if l.act == 3 => s.at(i32::from(l.act_a)),
        _ => Pose::Level,
    }
}

/// Does the first quarry step back after the move it is in? Not after its run, nor
/// the shake (`sim::breed::brain`, "It draws breath").
pub(crate) fn draws_breath(l: &Live) -> bool {
    move_of(l).is_some_and(|m| !matches!(m.kind, MoveKind::Charge | MoveKind::Shake))
}

/// Is the first quarry's walk its step back: still resting from a move, and no
/// further from the fighter at `me` than it steps back to? What else walks it away
/// is its walk, which `obs` has.
pub(crate) fn steps_back(l: &Live, me: V3, map_origin: V3) -> bool {
    let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
    let n = world::balls(l, 0, map_origin, &mut balls);
    let out = m(sim::tuning::first_breath_out());
    l.brain.rest > 0
        && balls[..n].iter().any(|(at, r)| {
            let gap = (m(at.x) - m(me.x)).hypot(m(at.z) - m(me.z));
            gap - m(*r) <= out
        })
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
