//! **What a morph wears of what it has eaten** (the owner, 2026-12-19: "I
//! also fed it the brackenmaw trophy and nothing happened"): a colour a
//! creature, on the limbs it flushes and the knobs it grows, and a colour
//! for the claws a clawed part puts on it. Bright and far apart, because the
//! job is to be seen on a body the size of a dog, across a meadow.

use crate::brackenmaw::{self, Rgb};

/// The colour of creature `species` (by id) on a morph that has eaten it.
pub fn hide(species: u8) -> Rgb {
    match species {
        0 => [0.62, 0.42, 0.22],  // Ridgeback: umber
        1 => [0.55, 0.52, 0.46],  // Gnawers: mouse grey
        2 => [0.85, 0.52, 0.16],  // Hornback: ochre
        3 => [0.22, 0.34, 0.14],  // Mireback: bog
        4 => [0.90, 0.72, 0.34],  // Sandmaw: sand
        5 => [0.90, 0.60, 0.30],  // Pair
        6 => [0.42, 0.12, 0.38],  // Broodmother: plum
        7 => [0.82, 0.80, 0.92],  // Veilstalker: pale lilac
        8 => [0.40, 0.72, 0.20],  // Mantis: leaf
        9 => [0.20, 0.45, 0.85],  // Galewing: sky slate
        10 => [0.20, 0.55, 0.52], // Siegeshell: verdigris
        14 => [0.92, 0.66, 0.70], // Lakestilts: shell pink
        16 => [0.16, 0.28, 0.62], // Brackenmaw: its dark blue back
        _ => [0.70, 0.70, 0.70],
    }
}

/// Its claws' colour: bone, and the brackenmaw's own.
pub fn claw(species: u8) -> Rgb {
    match species {
        16 => brackenmaw::BONE,
        7 => [0.95, 0.95, 1.0],
        _ => [0.20, 0.16, 0.12],
    }
}
