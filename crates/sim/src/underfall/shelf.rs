//! **The lookout's shelf: the edge fight** (the owner, 2027-01-02: "I like the
//! ledge fight. I think we should make sure that a well timed dodge near the
//! edge is a way to beat the fight. That's high risk high reward and clever
//! play that we should encourage").
//!
//! The first resting place of the climb (`seam::RESTS[0]`, a broad stone 5.45
//! m over the lake's surface, straight on from the first two steps) is widened
//! into **one broken shelf of rock, about 12 m by 8**: the rest's own disc and
//! three more pieces at its top (`seam::STONES`, "R0 (its west piece)" and the
//! two after it), a rim that is not a rectangle. Its **west end is the lip**:
//! nothing stands on it, and under it is the deep water (3 m over the bed)
//! the lake's beast goes round, 9 m off at the nearest. **Its east end is
//! the back**: three rock buttresses ([`wall`]) grown out of the rim, and the
//! home of the one animal that lives here ([`HOME`]) a lane's length from the
//! lip. The next stone of the climb, the first lift (`seam::SLABS[0]`), waits
//! against the shelf's north side: a walker comes in from the south (the
//! steps), crosses, and goes on from the far side.
//!
//! **The fight**: kind 23 (3.26 m long, 2.17 m tall; its Rush, 12 m of drive,
//! carries it about 13.6 m from its home and floors anybody it meets). Its
//! lane runs from [`HOME`] west along [`LANE_Z`] to the lip, 7.5 m, and the rest
//! of its drive beyond it: a walker is never carried over an edge (an ordinary step stops at
//! it), but a *charge* is (`Actor::fell`, `world::fall_from`), into water deep
//! enough to sweep it out of the fight (`Pool::swept`), and an animal the
//! fighter sends over **counts as beaten** (`Pool::slain`, no carcass).
//! **Stand in its lane and dodge at the last moment, and it goes over.** The
//! floor tells the lane (`breed::stone::charge_cue`, violet through the windup,
//! red while it runs; it ends where the shelf does).
//!
//! **Not wired to a home yet** (see `docs/context/places/underfall.md`, the
//! ledge fight): a kind has one home, kind 23's is the far shore's
//! (`homes::SETTLED`), and a home is a point of the lower land
//! (`world::home_in`), so one on a stone hung over the lake needs a raised
//! home as well. [`HOME`] is where it goes when the owner's call is made.
//!
//! Level data in centimetres of the map; no state; nothing is in the snapshot.

use super::seam::{RESTS, STONES};
use crate::arena::{Material, Solid, cm};

/// The shelf's top over the lake's surface, centimetres (the first rest's).
pub const TOP: i32 = RESTS[0].top;
/// The lane the animal charges along, `z`: from [`HOME`] toward `-x`.
pub const LANE_Z: i32 = 55800;
/// Where the animal sleeps: its middle, `x` then `z`. A body's length from
/// the wall's face, a lane's length (7.5 m) from the lip.
pub const HOME: (i32, i32) = (340, LANE_Z);
/// How far its Rush carries it from its home, metres (`rush_length` 12 m
/// plus the body in front of its middle, measured by `tests/underfall_ledge.rs`).
pub const CARRY_M: i32 = 13;
/// The water under and round it is this deep (the bed is [`super::course::BED`]).
pub const WATER_M: i32 = 3;

/// A rock buttress on the back rim: where it stands (`x`, `z`), how tall
/// it is over the shelf, its radius at the foot and at the top.
pub const WALL: [(i32, i32, i32, i32, i32); 3] = [
    (600, 55690, 330, 90, 65),
    (640, 55790, 380, 95, 70),
    (600, 55880, 300, 85, 65),
];

/// The back wall's solids: columns standing on the shelf's top, wholly on it (a
/// body drawn up past the rim meets no overhang).
pub fn wall() -> Vec<Solid> {
    WALL.iter()
        .map(|&(x, z, tall, foot, head)| {
            Solid::round(
                cm(x),
                cm(z),
                cm(TOP),
                cm(TOP + tall),
                cm(foot),
                cm(head),
                Material::Rock,
            )
        })
        .collect()
}

/// Is a point of the map (centimetres) on the shelf's top?
pub fn on(p: (i32, i32)) -> bool {
    STONES.iter().any(|s| s.top == TOP && s.covers(p))
}

/// **The lip**: the first point along the lane, walking west from [`HOME`],
/// that is off the shelf (centimetres, `x`).
pub fn lip() -> i32 {
    let mut x = HOME.0;
    while on((x, LANE_Z)) {
        x -= 5;
    }
    x
}
