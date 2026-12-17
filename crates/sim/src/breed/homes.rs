//! **Where the Underfall's kinds live** (a dozen in the first slice of putting bred
//! creatures into the world, [`super::world::KINDS`] since round four; `docs/world/creatures/generator/fights.md`).
//!
//! A simple rule, read off the genes, with no ecology in it: a creature that
//! is not a land animal (`Form::medium` is water, or both) lives in **the
//! near shallows**, where the bowl is knee deep; one that clings
//! (`plan::Caps::clings`) lives **at the foot of the way down's last terrace**,
//! under its wall; the rest are **spread over the basin floor**, away from
//! the start, **no two nearer than [`MIN_SPACING`]**. Each is one fixed point in the Underfall's map coordinates,
//! metres, taken in order within its haunt from the table of that haunt.
//!
//! **Level data**, like the Underfall's layout: where things stand, judged by
//! `tests/bred_world.rs` standing a body on every one of them (dry for a land
//! animal, in water for a swimmer, far from the start, on the floor). A
//! sleeping creature's place is an *index into this table*, so it is never in
//! the snapshot and never in `World::shift`: the map's coordinates are the
//! table's own.

use super::bred::TABLE;
use super::world::KINDS;
use super::{Genome, Medium};
use std::sync::OnceLock;

/// Where a creature lives, from its genes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Haunt {
    /// The knee-deep bowl of the near lake.
    Shallows = 0,
    /// The foot of a wall.
    Wall = 1,
    /// The basin floor.
    Floor = 2,
}

/// The least two homes of the table may be apart, metres (round 4: forty
/// creatures to a place, and no two asleep on top of each other).
/// `tests/bred_world.rs` measures every pair, across the three tables.
pub const MIN_SPACING: i32 = 10;

/// The near shallows, round the lake's middle (x, z): the first six were the
/// dozen's, the rest are found the same way (wet, the floor level a body
/// length round it, nothing over it) by walking a lattice of the bowl.
const SHALLOWS: [(i32, i32); 12] = [
    (-8, 115),
    (14, 128),
    (-22, 140),
    (20, 142),
    (-4, 152),
    (8, 164),
    (-8, 100),
    (-24, 108),
    (12, 108),
    (24, 116),
    (-32, 120),
    (0, 128),
];
/// Under the last terrace's front (z 73): a creature that climbs finds its
/// wall a step ahead (x, z).
const WALL: [(i32, i32); 6] = [(-52, 76), (-26, 76), (-2, 76), (24, 76), (50, 76), (70, 76)];
/// The basin floor, a hex lattice twelve metres a side over the dry floor
/// west and east of the bowl and below the way down (x, z): rows eleven
/// metres apart from z 88, every other row half a step along, a point kept
/// where it is dry, level, roofless and far from the start.
const FLOOR: [(i32, i32); 40] = [
    (-72, 88),
    (-60, 88),
    (-48, 88),
    (-24, 88),
    (-12, 88),
    (0, 88),
    (12, 88),
    (24, 88),
    (36, 88),
    (48, 88),
    (60, 88),
    (-66, 99),
    (-54, 99),
    (-42, 99),
    (-30, 99),
    (-18, 99),
    (6, 99),
    (30, 99),
    (42, 99),
    (54, 99),
    (66, 99),
    (-72, 110),
    (-60, 110),
    (-48, 110),
    (-36, 110),
    (36, 110),
    (48, 110),
    (60, 110),
    (-66, 121),
    (-54, 121),
    (-42, 121),
    (42, 121),
    (54, 121),
    (66, 121),
    (-72, 132),
    (-60, 132),
    (-48, 132),
    (60, 132),
    (-66, 143),
    (-54, 143),
];

/// Which haunt a genome has.
pub fn haunt(g: &Genome) -> Haunt {
    if g.form.medium != Medium::Land {
        Haunt::Shallows
    } else if super::plan::assess(g).caps.clings {
        Haunt::Wall
    } else {
        Haunt::Floor
    }
}

/// Where each kind sleeps: the next free point of its haunt's table, in the
/// order of the rows, worked out once from the genes.
fn placed() -> &'static [(Haunt, usize); KINDS] {
    static PLACED: OnceLock<[(Haunt, usize); KINDS]> = OnceLock::new();
    PLACED.get_or_init(|| {
        let mut out = [(Haunt::Floor, 0usize); KINDS];
        let mut used = [0usize; 3];
        for (k, o) in out.iter_mut().enumerate() {
            let mine = haunt(&TABLE[k].genome);
            let which = mine as usize;
            *o = (mine, used[which]);
            used[which] += 1;
        }
        out
    })
}

/// How many kinds of the Underfall have each haunt: shallows, wall, floor.
pub fn crowd() -> [usize; 3] {
    let mut n = [0; 3];
    for (h, _) in placed() {
        n[*h as usize] += 1;
    }
    n
}

/// How many points each haunt's table holds: shallows, wall, floor.
pub const CAPACITY: [usize; 3] = [SHALLOWS.len(), WALL.len(), FLOOR.len()];

/// The map point (metres, `x` and `z`) the creature of table row `kind`
/// sleeps at: the next free one of its haunt's table, in the order of the
/// rows. A table that ran out would wrap round and stack two homes, which
/// `tests/bred_world.rs` forbids by counting.
pub fn home(kind: usize) -> (i32, i32) {
    let (mine, ordinal) = placed()[kind];
    match mine {
        Haunt::Shallows => SHALLOWS[ordinal % SHALLOWS.len()],
        Haunt::Wall => WALL[ordinal % WALL.len()],
        Haunt::Floor => FLOOR[ordinal % FLOOR.len()],
    }
}

/// **Where a clinger hangs** while it waits: on the face of the last terrace,
/// above where a fighter walks at its foot. The map's own coordinates, in
/// centimetres so a face can sit between metres (`x`, `z`, how far up the
/// face it holds above the floor), one for each of [`WALL`]'s homes, `None`
/// where that terrace has no face to hold.
///
/// **Why the face and not the roof** (the engine lead asked for the roof, and
/// the roof was looked for): the roof over the Underfall's basin is the lid,
/// 134.7 m up (`Habitat::roof`'s 135), and a clinger hung there drops 134 m
/// and is a speck nobody sees; the only hanging solid near the clingers'
/// homes is a catwalk's underside over the terrace at x -24 to -18, a patch
/// a few metres across. A face is eight metres of cliff (9.0 over a 1.0
/// floor), the creature hangs five up it, and it drops where the fighter
/// walks. Each is a point `Terrain::wall` holds a body to, a tenth of a
/// metre inside the farthest z that does (found by sweeping it along z):
/// `tests/bred_world.rs` keeps them honest.
const PERCH: [Option<(i32, i32, i32)>; 6] = [
    // x -52: held out to z 68.0.
    Some((-52_00, 67_90, 5_00)),
    // x -26: held out to z 70.8.
    Some((-26_00, 70_70, 5_00)),
    // x -2: held out to z 69.3.
    Some((-2_00, 69_20, 5_00)),
    // x 24: no terrace there, a ramp.
    None,
    // x 50: held out to z 65.0.
    Some((50_00, 64_90, 5_00)),
    // x 70: held out to z 64.3.
    Some((70_00, 64_20, 5_00)),
];

/// Where the creature of table row `kind` waits if it hangs: centimetres
/// `(x, z, rise)` and the turn its wall's normal points -- out of the cliff,
/// toward the basin, `+z`. `None` for one that sleeps on the ground.
pub fn perch(kind: usize) -> Option<((i32, i32, i32), i32)> {
    let (mine, ordinal) = placed()[kind];
    if mine != Haunt::Wall {
        return None;
    }
    // A quarter turn: +z.
    PERCH[ordinal % PERCH.len()].map(|p| (p, 16384))
}
