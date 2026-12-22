//! **What a kind leaves where it lives** (`docs/world/creatures/marks.md`; the
//! owner, 2026-12-19: "digging dens or making mounds, webs, nests, scratch marks,
//! etc are all marks that can make a place feel inhabited and alive").
//!
//! A mark is **a function of the genes, the baked table and the map, and
//! nothing else**: which kinds leave one is read off a kind's genome
//! ([`marks_of`]), where it lies is the kind's home ([`super::homes::home`], a
//! fixed map point), and whether it is fresh or old is the ecology run's own
//! answer ([`super::ecology_baked::Placed::lives`]). So it has **no byte in the
//! `World`, none in the [`super::world::Pool`], nothing in `World::shift`, and
//! no frame of the simulation ever reads it** -- the renderer asks for the table
//! (`crates/game/src/marks.rs`) and draws it. Whether the kind has been killed
//! in this match is the pool's own `slain` bit, which the renderer reads where
//! it already reads the snapshot; a slain kind's mark goes cold with no byte
//! kept for it.
//!
//! **Not a quota and not a sign of intent.** A kind leaves a mark only where a
//! gene of its own *does* something that leaves one; a kind with no such gene
//! leaves nothing, and a place with none has none. What the Underfall's single
//! sign of intent is (the builder's spiral and den, `underfall::layout::HILL`)
//! stays alone: a mark is the plain work of an animal and ordered against
//! nothing, and [`FAR_FROM_INTENT`] keeps them apart on the map
//! (`tests/marks.rs`).
//!
//! | Mark | Read off | Where | Reads as |
//! | --- | --- | --- | --- |
//! | [`Kind::Den`] | [`super::Mind::den`] over nought, on land | at the kind's home, the mouth turned toward its feeding ground | something lives here and comes back to it; how wide the mouth is says how big |
//!
//! Further marks (docs, "what else the genes imply") are rows of this table
//! when somebody builds them, not new fields.

use super::bred::TABLE;
use super::world::KINDS;
use super::{ecology_baked, homes};
use crate::fixed::Fx;

/// What the mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// **A den mouth**: a hollow in a low heap of its own spoil, a bare scrape
    /// before it where it goes in and out.
    Den,
}

/// One mark, in the map's own centimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub kind: Kind,
    /// The row of `bred::TABLE` that leaves it.
    pub row: u8,
    pub x: i32,
    pub z: i32,
    /// Which way the mouth opens: a 16-bit turn, 0 along `+x`, as a sign's.
    pub yaw: u16,
    /// How wide the mouth is, centimetres: from the kind's size.
    pub width: i32,
    /// Whether the ecology run left the kind alive: `false` is a relict's mark,
    /// old from the start. (A kind slain in the match goes cold too: the
    /// renderer reads the pool's `slain` bit for that.)
    pub lives: bool,
}

/// How far a mark must keep from the Underfall's one sign of intent (the
/// builder's spiral and den), metres. The marks' homes are 190 m and more from
/// it, so this is a floor the test holds, not a fit.
pub const FAR_FROM_INTENT: i32 = 100;

/// How far behind its home, metres, the mouth is dug: a creature that wakes
/// stands at the mouth rather than in the heap.
const SET_BACK: i32 = 2;

/// How wide a den mouth is at the least and at the most, centimetres: the
/// gnawer's and the Siegeshell's.
const MOUTH: (i32, i32) = (60, 280);

/// **The marks the kind of table row `row` leaves**, from its genes.
pub fn marks_of(row: usize) -> Option<Mark> {
    let g = &TABLE[row].genome;
    // A den: a creature that holds a home and goes back to it, and lives on
    // the land (a swimmer's is the water's, which this mark is not).
    // The builder is not marked here: its den is the place's own, beside its
    // spiral, and that is the one sign of intent (`habitat::builds`).
    if g.mind.den.raw() > 0 && g.form.medium == super::Medium::Land && !super::habitat::builds(g) {
        let (hx, hz) = homes::home(row);
        let (fx_, fz) = homes::feeding_ground(row).0;
        // Toward where it feeds, and the heap set back from home the other way.
        let (dx, dz) = (fx_ - hx, fz - hz);
        let toward = if dx == 0 && dz == 0 {
            // It feeds where it dens: the mouth faces the basin's middle line.
            (0, 1)
        } else {
            let l = isqrt(dx * dx + dz * dz).max(1);
            (dx * 1024 / l, dz * 1024 / l)
        };
        let yaw = (crate::math::atan2_turns(Fx::from_int(toward.1), Fx::from_int(toward.0)).raw()
            & 0xFFFF) as u16;
        let size = g.sliders.size.raw().clamp(0, 1 << 16) as i64;
        let width = MOUTH.0 + (((MOUTH.1 - MOUTH.0) as i64 * size) >> 16) as i32;
        return Some(Mark {
            kind: Kind::Den,
            row: row as u8,
            x: hx * 100 - toward.0 * SET_BACK * 100 / 1024,
            z: hz * 100 - toward.1 * SET_BACK * 100 / 1024,
            yaw,
            width,
            lives: ecology_baked::PLACED[row].lives,
        });
    }
    None
}

/// **Every mark of the Underfall**, in the order of the table's rows.
pub fn underfall() -> impl Iterator<Item = Mark> {
    (0..KINDS).filter_map(marks_of)
}

/// The integer square root, rounded down.
fn isqrt(n: i32) -> i32 {
    let (mut lo, mut hi) = (0i32, 46_340);
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}
