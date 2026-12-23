//! **What is built the first time it is asked for**: the maps, the Underfall's
//! tables, the bred kinds' derived halves. Each is paid for by whoever asks
//! first, so each is asked for while something is loading, never by a frame
//! -- and every one of them is made through here, so that a test can say so
//! without a clock: [`built`] does not move across a frame
//! (`tests/cold_start.rs`).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

static BUILT: AtomicU32 = AtomicU32::new(0);

/// **Everything the valley asks for the first time**, asked now: its map,
/// its cairns and the Great Wood's kinds. What a game calls as it starts,
/// since a match that began on a versus stage walks into the valley on a
/// frame (`Travel::VALLEY`, a tutorial hall). About a quarter of a second on
/// a desktop; nothing when it has been done.
pub fn load_valley() {
    crate::valley::cairns();
    crate::breed::world::warm_wood();
}

/// How many tables and derived halves this process has built.
pub fn built() -> u32 {
    BUILT.load(Ordering::Relaxed)
}

/// One more has been.
pub(crate) fn note() {
    BUILT.fetch_add(1, Ordering::Relaxed);
}

/// The table in `cell`, made first if nobody has asked for it.
pub(crate) fn table<T>(cell: &'static OnceLock<T>, make: impl FnOnce() -> T) -> &'static T {
    cell.get_or_init(|| {
        note();
        make()
    })
}
