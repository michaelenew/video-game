//! **The lookout's shelf: the edge fight** (the owner, 2027-01-02: "I like the
//! ledge fight. I think we should make sure that a well timed dodge near the
//! edge is a way to beat the fight. That's high risk high reward and clever
//! play that we should encourage").
//!
//! The first resting place of the climb (`seam::RESTS[0]`, a broad stone 5.45
//! m over the lake's surface, straight on from the first two steps) is widened
//! into **one broken shelf of rock, about 12 m by 6.5, and it is LAND**: six
//! overlapping pads of the land's own ground ([`PADS`]) with steep faces
//! ([`BANK`]), R0's own stone buried in its top, so `Place::floor`, a home and
//! a bred body's feet all read it as they read any ground. Its **west end is
//! the lip**: nothing stands on it, and under it is the deep water (3 m over
//! the bed) the lake's beast goes round, 10 m off at the nearest. **Its east
//! end is the back**: three rock buttresses ([`wall`]); **its south rim** is
//! a low kerb of rock ([`ROCKS`], 0.35 m: stepped over, but a charge is
//! stopped by it), the south-west tongue, where a fighter jumps in from the
//! step before, behind it. The home of the one animal that lives here
//! ([`HOME`], kind 29) is a lane's length from the lip. The next stone of the
//! climb, the first lift (`seam::SLABS[0]`), waits against the shelf's north
//! side.
//!
//! **The fight**: kind 29 (4.51 m long, 2.76 m tall; its Rush, 13.5 m of
//! drive, is move 8 of its kit). Its lane runs from [`HOME`] west along
//! [`LANE_Z`] to the lip, 7.4 m, and the rest of its drive beyond it: a walker
//! is never carried over an edge (`Actor::keep_to_water` stops it at a face too
//! steep to climb), but a *charge* is (`Actor::fell`, `world::fall_from`), into
//! water deep enough to sweep it out of the fight (`Pool::swept`), and an
//! animal the fighter sends over **counts as beaten** (`Pool::slain`, no
//! carcass). **Stand in its lane and dodge at the last moment, and it goes
//! over.** The floor tells the lane (`breed::stone::charge_cue`, violet through
//! the windup, red while it runs; it ends where the shelf does), for
//! `homes::LANE_KIND`.
//!
//! The lip rule (a lunge that connects stops at the lip into its recovery) is
//! the Combat lead's and is not on the line yet; `tests/underfall_ledge.rs`
//! holds the test for it, ignored.
//!
//! Level data in centimetres of the map; no state; nothing is in the snapshot.

use super::seam::RESTS;
use crate::arena::{Material, Solid, cm};
use crate::fixed::Fx;
use crate::valley::land::Pad;

/// The shelf's top over the lake's surface, centimetres (the first rest's).
pub const TOP: i32 = RESTS[0].top;
/// The lane the animal charges along, `z`: from [`HOME`] toward `-x`.
pub const LANE_Z: i32 = 55800;
/// Where the animal sleeps: its middle, `x` then `z`. A body's length from
/// the wall's face, a lane's length (7.5 m) from the lip.
pub const HOME: (i32, i32) = (300, LANE_Z);
/// How far its Rush carries it from its home, metres (`rush_length` 12 m
/// plus the body in front of its middle, measured by `tests/underfall_ledge.rs`).
pub const CARRY_M: i32 = 13;
/// The water under and round it is this deep (the bed is [`super::course::BED`]).
pub const WATER_M: i32 = 3;

/// **The shelf is land** (2027-01-02, the coordinator's ruling): a union of
/// rectangles of the land's own ground, each `(x0, z0, x1, z1, y)` in map
/// centimetres with the height its top is *made* at (mounds and the land's
/// noise add to it: `y` is set by measurement, so the top comes out at
/// [`TOP`]). Overlapping, so the outline is stepped and broken rather than one
/// rectangle; the faces are steep ([`BANK`], walls to a walker), the west end
/// open along the lane ([`LANE_Z`]) is the lip.
pub const PADS: [(i32, i32, i32, i32, i32); 6] = [
    (-120, 55660, 840, 56190, 545),
    (-440, 55700, -50, 55990, 545),
    (340, 55600, 850, 55860, 545),
    (-300, 55980, 35, 56230, 545),
    (250, 56100, 600, 56240, 545),
    // The south-west tongue, where a fighter jumps in from the step before.
    (-40, 55560, 160, 55720, 545),
];

/// **The south kerb** (2027-01-02): low rock columns along the shelf's south
/// rim (`x`, `z`, how tall over the top, radius at the foot and at the head),
/// the tongue's neck included. A fighter steps over it (0.75 m step-up) and the
/// climb's straight lines cross it, but a lunge's drive meets it and stops (a
/// wide one of 0.35 m does, 0.30 m is stepped over; a gap between boulders of
/// 1.1 to 1.5 m leaks; the seam's light over the rim needs it under 0.4 m), so
/// a charge at a fighter on the step before does not run off that face onto
/// the apron's bank: the lip is the one way off. They are solids because a
/// lunge's drive meets rock, and not a face of land. (The narrower west run
/// shuts the rim to the pad's west corner.)
pub const ROCKS: [(i32, i32, i32, i32, i32); 14] = [
    (-100, 55675, 35, 80, 80),
    (10, 55675, 35, 80, 80),
    (120, 55675, 35, 80, 80),
    (230, 55675, 35, 80, 80),
    (340, 55675, 35, 80, 80),
    (450, 55675, 35, 80, 80),
    (560, 55675, 35, 80, 80),
    (670, 55675, 35, 80, 80),
    (780, 55675, 35, 80, 80),
    (890, 55675, 35, 80, 80),
    (-400, 55735, 35, 50, 50),
    (-310, 55735, 35, 50, 50),
    (-220, 55735, 35, 50, 50),
    (-130, 55735, 35, 50, 50),
];

/// How steeply the shelf's faces fall (rise over run): a wall, against the
/// land's `terrain_steepest` of 1.05.
pub const BANK: i32 = 5;

/// The shelf's pads, for the land (`layout::land_with`).
pub fn pads() -> Vec<Pad> {
    let m = |v: i32| Fx::ratio(v, 100);
    PADS.iter()
        .map(|&(x0, z0, x1, z1, y)| Pad {
            lo: (m(x0), m(z0)),
            hi: (m(x1), m(z1)),
            y: m(y),
            rim: None,
            door: (Fx::ZERO, Fx::ZERO),
            ledge: false,
            bank: Fx::from_int(BANK),
        })
        .collect()
}

/// How far from [`TOP`] a fighter's feet may be and still stand on the first
/// rest (`seam::Rest::holds`): the land's top is not level (mounds and the
/// land's own noise), and the rest is the whole shelf.
pub const SLACK: i32 = 25;

/// How far a buttress's foot is sunk under [`TOP`]: the land's top is not level.
pub const SINK: i32 = 100;

/// A rock buttress on the back rim: where it stands (`x`, `z`), how tall
/// it is over the shelf, its radius at the foot and at the top.
pub const WALL: [(i32, i32, i32, i32, i32); 3] = [
    (700, 55690, 330, 90, 65),
    (740, 55790, 380, 95, 70),
    (700, 55880, 300, 85, 65),
];

/// The back wall's solids: columns standing on the shelf's top, wholly on it (a
/// body drawn up past the rim meets no overhang).
pub fn wall() -> Vec<Solid> {
    WALL.iter()
        .chain(ROCKS.iter())
        .map(|&(x, z, tall, foot, head)| {
            Solid::round(
                cm(x),
                cm(z),
                cm(TOP - SINK),
                cm(TOP + tall),
                cm(foot),
                cm(head),
                Material::Rock,
            )
        })
        .collect()
}

/// Is a point of the map (centimetres) within `margin` of the shelf's top: on
/// it, or on the steep face that falls from it?
pub fn near(p: (i32, i32), margin: i32) -> bool {
    PADS.iter().any(|&(x0, z0, x1, z1, _)| {
        (x0 - margin..=x1 + margin).contains(&p.0) && (z0 - margin..=z1 + margin).contains(&p.1)
    })
}

/// Is a point of the map (centimetres) on the shelf's top?
pub fn on(p: (i32, i32)) -> bool {
    PADS.iter()
        .any(|&(x0, z0, x1, z1, _)| (x0..=x1).contains(&p.0) && (z0..=z1).contains(&p.1))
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
