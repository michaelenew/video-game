//! **The run**: a long low hunter with a frill, a grazer with a club for a
//! tail and a humped eater of the dead, on the bare rock west of the great
//! bones. The hunter stalks them, rushes, they bolt; the grazer, **the
//! runner**, goes all the way to the reeds at the seep. Nobody has to be there
//! for it: a walker on the worn way passes it, and one who follows the runner
//! is at the head of the trail of prints.
//!
//! **Where each is meant to be is a function of the frame number** and of
//! nothing else, as a drift's box is (`crate::drift`): a [`Part`]'s score is a
//! table of times and points, gone round every [`CYCLE`]. Nothing of it is in
//! the snapshot. The animal itself is one of the bred pool's records, really
//! stepped: it *walks* to its point (`breed::world`), as fast as it must and
//! never faster than its own legs go, so a step is never a slide. **One asleep
//! is drawn at the same walk**, which is written down when its kind is built
//! (`breed::world`'s track), so that it wakes and rests in its stride. With a
//! fighter by it, or struck, an awake one leaves the score and its own mind has
//! it.
//!
//! The kinds are the food web's own: the hunter's prey in the Underfall's
//! table (`docs/world/creatures/generator/ecology/tables.md`, U14) is U25 and
//! U26 among others. Cutting the scene is deleting [`CAST`]'s rows.
//!
//! **The quarrel** ([`QUARREL`]) is a second scene of the same make, on the
//! empty stretch from there to the sinkhole: a two-legged charger drives a
//! seven-metre giant north, the giant turns at bay and drives it back.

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
    /// The same with the hunter dead, coming to its first moment by the same
    /// last legs, so that it stands as it would have there and the one takes
    /// over from the other. (The hunter's own is its score.)
    pub quiet: &'static [Mark],
    /// The kind it is about: with that one dead it goes [`Part::quiet`].
    pub foe: usize,
    /// The scene it is in: a point its glances are kept against.
    pub spot: Spot,
}

/// The scene's cue, for the walks' logs: the middle of the grazing.
pub const SPOT: Spot = ("the run", (-248, 520), 30);
/// The other scene's: the middle of the ground they drive each other over.
pub const QUARREL: Spot = ("the quarrel", (-50, 250), 30);

/// Once round, in tenths of a second.
pub const ROUND: i32 = 800;
/// Frames in a tenth of a second.
const TENTH: i32 = crate::TICK_HZ as i32 / 10;
/// Once round, in frames: 80 seconds, a rush every 40 or so.
pub const CYCLE: i32 = ROUND * TENTH;
/// When the two rushes begin, and how long each is worth watching (tenths).
pub const RUSHES: [(i32, i32); 2] = [(0, 200), (410, 225)];
/// When the quarrel's two drives begin, and how long each lasts (tenths):
/// the charger's at the giant, and the giant's at the charger. Between them
/// they stand at bay.
pub const DRIVES: [(i32, i32); 2] = [(8, 314), (398, 342)];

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
/// They wake and rest at this many times the Oven's distances: the ordinary
/// ones. Nobody need be awake to be seen, for one asleep goes round in the
/// very stride it would awake (`breed::world`), so none of them takes a place
/// among the four from an animal that is nearer.
pub const SEEN: i32 = 1;

pub const RUNNER: usize = 26;
pub const HUMPBACK: usize = 25;
pub const HUNTER: usize = 14;
pub const CHARGER: usize = 23;
pub const GIANT: usize = 31;

/// The kinds somebody's part is about, a bit each.
pub const FOES: u64 = {
    let (mut m, mut k) = (0, 0);
    while k < CAST.len() {
        m |= 1 << CAST[k].foe;
        k += 1;
    }
    m
};

pub const CAST: [Part; 5] = [
    // Six metres long, low, a sail and a club tail; the only kind free that
    // outruns the hunter (5.2 m/s).
    Part {
        name: "the runner",
        foe: HUNTER,
        spot: SPOT,
        kind: RUNNER,
        minds: false,
        score: &[
            (0, -236, 526),
            // The last to see it.
            (25, -236, 526),
            // Round the great bones' guard, well south of it.
            (60, -226, 512),
            (102, -206, 505),
            (155, -180, 500),
            (218, -150, 490),
            (274, -128, 473),
            // The reeds.
            (305, -119, 465),
            (355, -119, 465),
            (387, -128, 473),
            (459, -150, 490),
            (540, -180, 500),
            (608, -206, 505),
            (663, -226, 512),
            (698, -236, 520),
            (730, -240, 530),
            (753, -236, 526),
            (ROUND, -236, 526),
        ],
        quiet: &[
            (0, -236, 526),
            (150, -236, 526),
            (250, -246, 518),
            (350, -244, 508),
            (520, -244, 508),
            (663, -226, 512),
            (698, -236, 520),
            (730, -240, 530),
            (753, -236, 526),
            (ROUND, -236, 526),
        ],
    },
    // Smaller, a hump higher than its head, and slower than what is after it
    // (3.7 m/s): it goes the moment the hunter does.
    Part {
        name: "the humpback",
        foe: HUNTER,
        spot: SPOT,
        kind: HUMPBACK,
        minds: false,
        score: &[
            (0, -248, 515),
            (12, -248, 515),
            (70, -240, 497),
            (122, -252, 484),
            (180, -262, 492),
            (240, -262, 492),
            (300, -258, 504),
            (350, -258, 504),
            (385, -256, 512),
            // The second rush is at it.
            (408, -256, 512),
            (473, -276, 522),
            // Round in a ring toward the way, the hunter on the inside of it.
            (524, -289, 534),
            (569, -279, 546),
            (629, -259, 547),
            (680, -246, 538),
            (700, -246, 538),
            (770, -248, 515),
            (ROUND, -248, 515),
        ],
        quiet: &[
            (0, -248, 515),
            (60, -248, 515),
            (140, -256, 506),
            (230, -267, 512),
            (330, -267, 512),
            (450, -266, 528),
            (590, -259, 547),
            (680, -246, 538),
            (700, -246, 538),
            (770, -248, 515),
            (ROUND, -248, 515),
        ],
    },
    // Nine metres long, a frill as tall as itself (4.6 m/s): it gives a rush
    // up after twenty seconds, whatever it is gaining.
    Part {
        name: "the hunter",
        foe: HUNTER,
        spot: SPOT,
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
            (514, -276, 520),
            (545, -284, 529),
            (555, -284, 529),
            // A second wind, and it gives up.
            (600, -275, 537),
            (635, -266, 539),
            (660, -266, 539),
            // Round behind them again.
            (700, -274, 535),
            (735, -276, 526),
            (765, -270, 524),
            (ROUND, -260, 528),
        ],
        quiet: &[],
    },
    // **The quarrel**, on the bare plain inside the loop the intro's cart is
    // dragged round (`docs/world/bowl30`: it stood on that line until
    // 2026-12-26). No
    // hunt: a charger a third of the giant's height goes at it and drives it
    // 110 m north, it turns at bay, and drives the charger back. Neither gives
    // way for good. They have 80 seconds, so a drive is 30 and the wheeling
    // round between them seven.
    Part {
        name: "the charger",
        foe: GIANT,
        spot: QUARREL,
        kind: CHARGER,
        minds: false,
        score: &[
            (0, -38, 173),
            (8, -38, 173),
            (76, -61, 189),
            (137, -79, 206),
            (187, -77, 227),
            (260, -60, 251),
            (312, -57, 271),
            (378, -57, 271),
            (398, -50, 276),
            (424, -41, 270),
            (481, -33, 252),
            (558, -10, 235),
            (613, -6, 216),
            (698, -25, 192),
            (740, -29, 175),
            (757, -31, 168),
            (772, -37, 168),
            (785, -38, 173),
            (ROUND, -38, 173),
        ],
        quiet: &[
            (0, -38, 173),
            (120, -38, 173),
            (260, -48, 183),
            (400, -48, 183),
            (530, -17, 224),
            (624, -13, 214),
            (698, -25, 192),
            (740, -29, 175),
            (757, -31, 168),
            (772, -37, 168),
            (785, -38, 173),
            (ROUND, -38, 173),
        ],
    },
    Part {
        name: "the giant",
        foe: CHARGER,
        spot: QUARREL,
        kind: GIANT,
        minds: false,
        score: &[
            (0, -38, 193),
            (12, -38, 193),
            (24, -42, 195),
            (40, -48, 198),
            (96, -68, 208),
            (146, -68, 229),
            (209, -57, 251),
            (278, -41, 274),
            (326, -57, 286),
            (338, -62, 291),
            (354, -68, 288),
            (368, -65, 283),
            (385, -65, 283),
            (410, -52, 278),
            (455, -54, 262),
            (543, -25, 247),
            (609, -7, 230),
            (690, -28, 208),
            (734, -38, 193),
            (ROUND, -38, 193),
        ],
        quiet: &[
            (0, -38, 193),
            (100, -38, 193),
            (260, -51, 208),
            (380, -51, 208),
            (560, -40, 224),
            (690, -28, 208),
            (734, -38, 193),
            (ROUND, -38, 193),
        ],
    },
];

/// With a fighter this near, one of the scene thinks for itself: what the
/// lid's other animals mind him at.
pub fn by_it() -> Fx {
    Fx::from_int(super::fauna::CALM)
}

/// The part a kind plays, if it has one.
pub fn part(kind: usize) -> Option<&'static Part> {
    CAST.iter().find(|p| p.kind == kind)
}

/// **Where an animal of the scene is meant to be** on a frame, map metres
/// (`x`, `z`). `hunted` is whether there is a hunter to run from
/// (`breed::world`): with none the others graze and nothing bolts.
pub fn at(part: &Part, frame: i32, hunted: bool) -> (Fx, Fx) {
    let t = frame.rem_euclid(CYCLE);
    let score = if hunted || part.quiet.is_empty() {
        part.score
    } else {
        part.quiet
    };
    let mut last = score[0];
    for &next in &score[1..] {
        if t <= next.0 * TENTH {
            let share = Fx::ratio(t - last.0 * TENTH, (next.0 - last.0) * TENTH);
            let on = |a: i32, b: i32| Fx::from_int(a).add(Fx::from_int(b - a).mul(share));
            return (on(last.1, next.1), on(last.2, next.2));
        }
        last = next;
    }
    (Fx::from_int(last.1), Fx::from_int(last.2))
}
