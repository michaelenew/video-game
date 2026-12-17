//! **Where the Underfall's dozen live** (the first slice of putting bred
//! creatures into the world; `docs/world/creatures/generator/fights.md`).
//!
//! A simple rule, read off the genes, with no ecology in it: a creature that
//! is not a land animal (`Form::medium` is water, or both) lives in **the
//! near shallows**, where the bowl is knee deep; one that clings
//! (`plan::Caps::clings`) lives **at the foot of the way down's last terrace**,
//! under its wall; the rest are **spread over the basin floor**, away from
//! the start. Each is one fixed point in the Underfall's map coordinates,
//! metres, taken in order within its haunt from the table of that haunt.
//!
//! **Level data**, like the Underfall's layout: where things stand, judged by
//! `tests/bred_world.rs` standing a body on every one of them (dry for a land
//! animal, in water for a swimmer, far from the start, on the floor). A
//! sleeping creature's place is an *index into this table*, so it is never in
//! the snapshot and never in `World::shift`: the map's coordinates are the
//! table's own.

use super::bred::TABLE;
use super::{Genome, Medium};

/// Where a creature lives, from its genes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Haunt {
    /// The knee-deep bowl of the near lake.
    Shallows,
    /// The foot of a wall.
    Wall,
    /// The basin floor.
    Floor,
}

/// The near shallows, east of the waders' middle and round it (x, z).
const SHALLOWS: [(i32, i32); 6] = [
    (-8, 115),
    (14, 128),
    (-22, 140),
    (20, 142),
    (-4, 152),
    (8, 164),
];
/// Under the last terrace's front (z 73): a creature that climbs finds its
/// wall a step ahead (x, z).
const WALL: [(i32, i32); 6] = [(-52, 76), (-26, 76), (-2, 76), (24, 76), (50, 76), (70, 76)];
/// The basin floor, west and east of the bowl and below the way down (x, z).
const FLOOR: [(i32, i32); 12] = [
    (-46, 88),
    (38, 90),
    (-18, 86),
    (-58, 108),
    (54, 106),
    (8, 84),
    (-34, 124),
    (40, 124),
    (-64, 92),
    (64, 90),
    (22, 96),
    (-30, 100),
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

/// The map point (metres, `x` and `z`) the creature of table row `kind`
/// sleeps at: the next free one of its haunt's table, in the order of the
/// rows.
pub fn home(kind: usize) -> (i32, i32) {
    let mine = haunt(&TABLE[kind].genome);
    let ordinal = (0..kind)
        .filter(|&k| TABLE[k].place == 0 && TABLE[k].name.is_empty())
        .filter(|&k| haunt(&TABLE[k].genome) == mine)
        .count();
    match mine {
        Haunt::Shallows => SHALLOWS[ordinal % SHALLOWS.len()],
        Haunt::Wall => WALL[ordinal % WALL.len()],
        Haunt::Floor => FLOOR[ordinal % FLOOR.len()],
    }
}
