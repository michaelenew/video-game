//! **The animals of the open ground**: kinds of the Underfall's bred pool
//! (`crate::breed`) given a home on the lid instead of the basin floor. No
//! species is changed and the snapshot holds no byte more: a creature awake
//! up here is one of the pool's four records, and a sleeper is this row.
//!
//! **A second home, not a move**: a kind still has its home in the basin,
//! and its one record is at whichever of the two a fighter is near. A row
//! deleted takes it off the lid.

/// One animal's home on the lid: the cue's name, its row of
/// `breed::bred::TABLE`, the point (whole metres on the map), the ring it
/// walks round the point while nobody is near -- its radius (m) and how long
/// once round takes (frames) -- and at how many times the Oven's distances it
/// wakes and rests ([`FAR`], [`CLOSE`]).
#[derive(Clone, Copy, Debug)]
pub struct Home {
    pub name: &'static str,
    pub kind: usize,
    pub x: i32,
    pub z: i32,
    pub beat: i32,
    pub round: i32,
    pub seen: i32,
}

const fn at(
    name: &'static str,
    kind: usize,
    (x, z): (i32, i32),
    (beat, round): (i32, i32),
    seen: i32,
) -> Home {
    Home {
        name,
        kind,
        x,
        z,
        beat,
        round,
        seen,
    }
}

/// **A wanderer wakes and rests at this many times the Oven's distances**: on
/// open ground an animal 45 m off would appear in front of the walker.
pub const FAR: i32 = 2;
/// **A lurker at the Oven's own**: it is not for seeing from afar, and awake
/// it holds one of the four places from something that is.
pub const CLOSE: i32 = 1;
/// How near its home counts as having come to an animal.
pub const REACH: i32 = 14;
/// With no fighter this near (m) an animal walks its ring, at this share of
/// its speed (percent).
pub const CALM: i32 = 18;
pub const AMBLE: i32 = 35;

pub const HOMES: [Home; 8] = [
    // The great grazer by the climb-out, six metres tall.
    at("the tall grazer", 28, (-92, 522), (9, 3600), FAR),
    // Something small that flits off.
    at("the flitter", 11, (-66, 598), (7, 900), FAR),
    // The swarm on the ribs, at the end of the drag.
    at("the feeders", 8, (-116, 507), (3, 1200), FAR),
    // What guards the great bones toward the mountain, and comes for you.
    at("the bone guard", 7, (-212, 540), (10, 1800), CLOSE),
    // In the thicket: it hears you and comes.
    at("the thing in the reeds", 17, (-190, 604), (4, 1500), CLOSE),
    // A swarm on the ring of rock by the tower.
    at("the nest's swarm", 19, (-152, 640), (3, 900), FAR),
    // A big slow flocking grazer on the way south.
    at("the southern grazer", 25, (-172, 372), (14, 4200), FAR),
    // Lying by the bones at the far end of the spoor.
    at("the thing by the hole", 30, (-112, 74), (5, 2400), CLOSE),
];

/// The row of the kind of this number, if it sleeps on the lid.
pub fn row(kind: usize) -> Option<&'static Home> {
    HOMES.iter().find(|h| h.kind == kind)
}

/// Where it sleeps.
pub fn home(kind: usize) -> Option<(i32, i32)> {
    row(kind).map(|h| (h.x, h.z))
}
