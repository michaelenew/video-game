//! **Whose blow it was**, for the player's own running total (2026-12-26, the
//! owner: "it should be per player, so up top of the screen ... That makes big
//! aoe things or switching targets feel as big and effective as they are").
//!
//! Every place a fighter's doing takes health off a body says so here, and the
//! frame's sum is added to `World::dealt` as the frame ends. It is only for
//! the picture: nothing in the fight reads it. A new way of hurting a body is
//! one line: wrap it in [`seen`]; `tests/credit.rs` holds the sum against the
//! health that went.
//!
//! The scratch is one frame's and one thread's: emptied as a frame starts and
//! read as it ends, so a rollback cannot see it.

use crate::state::MAX_PLAYERS;
use std::cell::Cell;

thread_local! {
    static FRAME: Cell<[u16; MAX_PLAYERS]> = const { Cell::new([0; MAX_PLAYERS]) };
}

pub(crate) fn clear() {
    FRAME.set([0; MAX_PLAYERS]);
}

/// `by`'s doing took `dealt` off somebody. Gives `dealt` back. Nobody's (the
/// creature, the ground) is not counted.
pub(crate) fn seen(by: usize, dealt: i32) -> i32 {
    if by < MAX_PLAYERS && dealt > 0 {
        let mut all = FRAME.get();
        all[by] = all[by].wrapping_add(dealt.min(i32::from(u16::MAX)) as u16);
        FRAME.set(all);
    }
    dealt
}

pub(crate) fn frame() -> [u16; MAX_PLAYERS] {
    FRAME.get()
}
