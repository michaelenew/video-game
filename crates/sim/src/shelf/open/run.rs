//! **The run**: a long low hunter with a frill, a tall grazer and a broad one
//! with a club for a tail, on the bare rock west of the great bones. It
//! stalks them, rushes, they bolt; the tall one, **the runner**, goes all the
//! way to the reeds at the seep. Nobody has to be there for it: a walker on
//! the worn way passes it, and one who follows the runner is at the head of
//! the trail of prints.
//!
//! **Where each is meant to be is a function of the frame number** and of
//! nothing else, as a drift's box is (`crate::drift`): a [`Part`]'s score is a
//! table of times and points, gone round every [`CYCLE`]. Nothing of it is in
//! the snapshot. The animal itself is one of the bred pool's records, really
//! stepped: it *walks* to its point (`breed::world`), as fast as it must and
//! never faster than its own legs go, so a step is never a slide. It wakes at
//! its point of that frame, and with a fighter by it, or struck, it leaves the
//! score and its own mind has it.
//!
//! The kinds are the food web's own: the hunter's prey in the Underfall's
//! table (`docs/world/creatures/generator/ecology/tables.md`, U14) is U26 and
//! U31. Cutting the scene is deleting [`CAST`]'s rows.

use super::Spot;
use crate::fixed::Fx;

/// A place on a score: when (tenths of a second into the cycle), and the
/// point (whole metres on the map).
pub type Mark = (i32, i32, i32);

/// One animal's part.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub name: &'static str,
    /// Its row of `breed::bred::TABLE`.
    pub kind: usize,
    /// A fighter by it is noticed whatever its senses make of him. The
    /// hunter's eyes are made for the dark and it has nothing else, so on the
    /// open roof it would run past a man in its way.
    pub minds: bool,
    /// From the cycle's first moment to its last, which are one point.
    pub score: &'static [Mark],
}

/// The scene's cue, for the walks' logs: the middle of the grazing.
pub const SPOT: Spot = ("the run", (-248, 520), 30);

/// Once round, in tenths of a second.
pub const ROUND: i32 = 800;
/// Frames in a tenth of a second.
const TENTH: i32 = crate::TICK_HZ as i32 / 10;
/// Once round, in frames: 80 seconds, a rush every 40 or so.
pub const CYCLE: i32 = ROUND * TENTH;
/// When the two rushes begin, and how long each is worth watching (tenths).
pub const RUSHES: [(i32, i32); 2] = [(0, 200), (410, 205)];
/// The quiet stretch of the score, walked there and back when there is no
/// hunter left to run from (tenths).
const QUIET: (i32, i32) = (690, 760);

/// How far ahead on its score an animal looks (frames): it goes at the speed
/// that would bring it there by then, so it is on its point when it keeps up
/// and slows into a stop.
pub const LEAD: i32 = 45;
/// It goes at most this much faster than its score to catch it up, and at
/// least this share of its top speed once it is this far off (m).
pub const HASTE: Fx = Fx::ratio(5, 4);
pub const TROT: Fx = Fx::ratio(7, 10);
pub const ASTRAY: i32 = 12;
/// This near a point that is not moving it stands (m).
pub const THERE: i32 = 1;
/// **They wake and rest at this many times the Oven's distances**, and come
/// before the lid's others for a place among the four awake: a cast
/// member's distance counts for a third. A scene with one of it asleep is no
/// scene, and its bodies are the ones that show at eighty metres.
pub const SEEN: i32 = 2;
pub const FIRST: i32 = 3;

pub const RUNNER: usize = 31;
pub const GRAZER: usize = 26;
pub const HUNTER: usize = 14;

pub const CAST: [Part; 3] = [
    // Seven metres tall on six legs, the fastest of them (6.8 m/s).
    Part {
        name: "the runner",
        kind: RUNNER,
        minds: false,
        score: &[
            (0, -236, 526),
            // The last to see it.
            (30, -236, 526),
            // Round the great bones' guard, well south of it.
            (58, -226, 512),
            (90, -206, 505),
            (130, -180, 500),
            (179, -150, 490),
            (222, -128, 473),
            // The reeds.
            (255, -119, 465),
            (320, -119, 465),
            (354, -128, 473),
            (424, -150, 490),
            (503, -180, 500),
            (569, -206, 505),
            (622, -226, 512),
            (658, -236, 520),
            (688, -240, 530),
            (730, -240, 530),
            (753, -236, 526),
            (ROUND, -236, 526),
        ],
    },
    // Six metres long, low, a sail and a club tail (5.2 m/s).
    Part {
        name: "the club-tailed grazer",
        kind: GRAZER,
        minds: false,
        score: &[
            (0, -248, 515),
            (15, -248, 515),
            (62, -240, 497),
            (100, -252, 484),
            (160, -262, 492),
            (220, -262, 492),
            (280, -258, 504),
            (330, -258, 504),
            (370, -256, 512),
            // The second rush is at it.
            (425, -256, 512),
            (471, -276, 522),
            // Round in a ring toward the way, the hunter on the inside of it.
            (507, -289, 534),
            (540, -279, 546),
            (580, -259, 547),
            (612, -246, 538),
            (660, -246, 538),
            (740, -248, 515),
            (ROUND, -248, 515),
        ],
    },
    // Nine metres long, a frill as tall as itself (4.6 m/s): slower than
    // either, so what it has is the first moment.
    Part {
        name: "the hunter",
        kind: HUNTER,
        minds: true,
        score: &[
            (0, -260, 528),
            (56, -236, 522),
            (120, -212, 507),
            (171, -190, 502),
            (201, -182, 500),
            // It watches the runner go.
            (235, -182, 500),
            (310, -205, 506),
            (405, -235, 500),
            (410, -235, 500),
            (465, -256, 512),
            (515, -276, 520),
            (544, -284, 530),
            (572, -276, 539),
            (606, -262, 541),
            (640, -262, 541),
            // Round behind them again.
            (690, -274, 535),
            (735, -276, 526),
            (765, -270, 524),
            (ROUND, -260, 528),
        ],
    },
];

/// With a fighter this near, one of the scene thinks for itself: what the
/// lid's other animals mind him at.
pub fn by_it() -> Fx {
    Fx::from_int(super::fauna::CALM)
}

/// Whether there is a hunter to run from, from the pool's bits of the slain.
pub fn hunted(slain: u64) -> bool {
    slain >> HUNTER & 1 == 0
}

/// The part a kind plays, if it has one.
pub fn part(kind: usize) -> Option<&'static Part> {
    CAST.iter().find(|p| p.kind == kind)
}

/// **Where an animal of the scene is meant to be** on a frame, map metres
/// (`x`, `z`). `hunted` is whether the hunter lives: with it dead the others
/// graze to and fro and nothing bolts.
pub fn at(part: &Part, frame: i32, hunted: bool) -> (Fx, Fx) {
    let t = if hunted {
        frame.rem_euclid(CYCLE)
    } else {
        let long = (QUIET.1 - QUIET.0) * TENTH;
        let k = frame.rem_euclid(2 * long);
        QUIET.0 * TENTH + if k < long { k } else { 2 * long - k }
    };
    let mut last = part.score[0];
    for &next in &part.score[1..] {
        if t <= next.0 * TENTH {
            let share = Fx::ratio(t - last.0 * TENTH, (next.0 - last.0) * TENTH);
            let on = |a: i32, b: i32| Fx::from_int(a).add(Fx::from_int(b - a).mul(share));
            return (on(last.1, next.1), on(last.2, next.2));
        }
        last = next;
    }
    (Fx::from_int(last.1), Fx::from_int(last.2))
}

/// **Which way it faces there**, as a step on the map: the way it is about to
/// go, or standing, the way it came.
pub fn heading(part: &Part, frame: i32, hunted: bool) -> (Fx, Fx) {
    let here = at(part, frame, hunted);
    let step = |a: (Fx, Fx), b: (Fx, Fx)| (b.0.sub(a.0), b.1.sub(a.1));
    let ahead = step(here, at(part, frame + LEAD, hunted));
    if ahead != (Fx::ZERO, Fx::ZERO) {
        return ahead;
    }
    // No rest on a score is longer than the last of these.
    for back in 1..=4 {
        let came = step(at(part, frame - back * CYCLE / 32, hunted), here);
        if came != (Fx::ZERO, Fx::ZERO) {
            return came;
        }
    }
    (Fx::ONE, Fx::ZERO)
}
