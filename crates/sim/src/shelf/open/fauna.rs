//! **The animals of the open ground**: kinds of the Underfall's bred pool
//! (`crate::breed`) given a home on the lid instead of the basin floor. No
//! species is changed and the snapshot holds no byte more: a creature awake
//! up here is one of the pool's four records, and a sleeper is this row.
//!
//! **A second home, not a move**: a kind still has its home in the basin,
//! and its one record is at whichever of the two a fighter is near. A row
//! deleted takes it off the lid.

/// One animal's home on the lid: the cue's name, its row of
/// `breed::bred::TABLE`, the point (whole metres on the map), and the ring it
/// walks round the point while nobody is near: its radius (m) and how long
/// once round takes (frames).
#[derive(Clone, Copy, Debug)]
pub struct Home {
    pub name: &'static str,
    pub kind: usize,
    pub x: i32,
    pub z: i32,
    pub beat: i32,
    pub round: i32,
}

const fn at(name: &'static str, kind: usize, x: i32, z: i32, beat: i32, round: i32) -> Home {
    Home {
        name,
        kind,
        x,
        z,
        beat,
        round,
    }
}

/// **They wake and rest at this many times the Oven's distances**: on open
/// ground an animal 45 m off would appear in front of the walker.
pub const SEEN: i32 = 2;
/// How near its home counts as having come to an animal.
pub const REACH: i32 = 14;
/// With no fighter this near (m) an animal walks its ring, at this share of
/// its speed (percent).
pub const CALM: i32 = 18;
pub const AMBLE: i32 = 35;

pub const HOMES: [Home; 12] = [
    // By the climb-out: tall enough to hit, and it does nothing to you.
    at("the near grazer", 15, -75, 580, 5, 1500),
    // The great grazer, six metres tall.
    at("the tall grazer", 28, -92, 522, 9, 3600),
    // What guards the great bones toward the mountain, and comes for you.
    at("the bone guard", 7, -212, 540, 10, 1800),
    // In the thicket: it hears you and comes.
    at("the thing in the reeds", 17, -190, 604, 4, 1500),
    // A swarm on the ring of rock by the tower.
    at("the nest's swarm", 19, -152, 640, 3, 900),
    // The line from the climb-out to the hole, west of x -40.
    at("the southern grazer", 25, -56, 420, 12, 4200),
    at("the southern swarm", 8, -54, 300, 6, 1500),
    at("the southern hunter", 23, -56, 182, 8, 2400),
    // The line from the mountain to the hole.
    at("the great walker", 31, -236, 348, 12, 4800),
    at("the carpet", 0, -192, 246, 6, 1800),
    at("the lurker", 29, -148, 152, 8, 3000),
    // Lying by the bones at the far end.
    at("the thing by the hole", 30, -112, 74, 5, 2400),
];

/// The row of the kind of this number, if it sleeps on the lid.
pub fn row(kind: usize) -> Option<&'static Home> {
    HOMES.iter().find(|h| h.kind == kind)
}

/// Where it sleeps.
pub fn home(kind: usize) -> Option<(i32, i32)> {
    row(kind).map(|h| (h.x, h.z))
}
