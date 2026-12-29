//! **A dying hunter's orders** (the owner, 2026-12-23; `docs/world/open20/README.md`):
//! the player wakes as a low-level recruit of a hunters' expedition, and the
//! senior hunter lying beside them on the wake ledge says what to do: arm
//! yourself from the wreck, get to the waterfall, climb out. A player told
//! nothing else knows who they are and where they are going.
//!
//! Level data and one pure function of the world ([`due`]): nothing here is in
//! the snapshot, nothing changes a fight, and nobody bumps into the hunter
//! (no solid; they never move, die or fall silent). That each line is said
//! **once** is a memory, so it is `sim::wreck::Camp`'s, which the game and
//! `play` share. The figure is the Look lead's to draw, from [`HUNTER`] and
//! [`POINTS_AT`].

use crate::fixed::Fx;
use crate::math::V3;
use crate::state::World;

/// Where the hunter lies: the point of the hips on the ground, map
/// centimetres `(x, y, z)`. On the wake ledge just right of the player, whose
/// first look has the great fall in the middle and the wagon past this place,
/// low at the right. Nothing stands behind them to lean on.
pub const HUNTER: (i32, i32, i32) = (-2325, 4500, 2390);

/// What the hunter's arm points at: the lookout of the climb, beside the
/// fall's foot. Their heading is the flat way from [`HUNTER`] to here.
pub const POINTS_AT: (i32, i32, i32) = (350, 2400, 55200);

/// Who speaks, for the words on the screen.
pub const SPEAKER: &str = crate::scene::NAMES[crate::scene::MAREN];

/// One line: the frame of the world it begins on, and the words. It stays up
/// until the next begins; the last until [`QUIET`].
pub struct Line {
    pub from: u32,
    pub says: &'static str,
}

/// **The orders**, in the order they are said: the way out first, since it is
/// the one a player must not miss. Long enough apart to read each
/// at an easy pace.
pub const LINES: [Line; 4] = [
    Line {
        from: 0,
        says: "Recruit... you're alive. Good.",
    },
    Line {
        from: 180,
        says: "See the waterfall? The stones beside it go all the way up. It's the only way out.",
    },
    Line {
        from: 600,
        says: "But what hit us is still down here. Arm yourself first. The wagon, there.",
    },
    Line {
        from: 990,
        says: "Go. That's an order.",
    },
];

/// The frame the hunter has no more to say from.
pub const QUIET: u32 = 1200;

/// How far off the hunter is heard, in metres: the ledge, the wreck, the
/// terraces and the first of the plain. A player who only holds forward from
/// waking still hears the way out and to arm themselves.
pub const HEARD: i32 = 90;

/// The hunter's hips in the world's coordinates.
pub fn hunter(w: &World) -> V3 {
    let (x, y, z) = HUNTER;
    let c = crate::arena::cm;
    V3::new(c(x), c(y), c(z)).sub(w.map_origin())
}

/// **Which line is due** for a seat, by the world's frame, while the hunter
/// can be heard. The memory of what was said already is the caller's.
pub fn due(w: &World, seat: usize) -> Option<usize> {
    if !super::is(w.arena) || w.frame >= QUIET {
        return None;
    }
    let gap = w.players[seat].pos.sub(hunter(w));
    let far = Fx::from_int(HEARD);
    if [gap.x, gap.y, gap.z].iter().any(|d| d.abs() > far) {
        return None;
    }
    LINES.iter().rposition(|l| w.frame >= l.from)
}
