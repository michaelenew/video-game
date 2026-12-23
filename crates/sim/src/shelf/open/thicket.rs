//! **The thicket**: reeds and bushes over head height, too thick to see into,
//! with something in it (`fauna`). North of the way to the mountain.

use super::{Lure, Spot};
use crate::underfall::growth::Kind;

pub const SPOT: Spot = ("the thicket", (-188, 602), 8);

pub fn lure() -> Lure {
    let mut plants = Vec::new();
    for (k, (x, z, r, n)) in [
        (-188, 602, 650, 90),
        (-180, 609, 450, 40),
        (-197, 596, 400, 36),
        (-176, 594, 300, 20),
    ]
    .into_iter()
    .enumerate()
    {
        let s = 0xb1 + k as u32;
        super::green::patch(&mut plants, s, (x, z), r, n, Kind::Reed, (35, 60, 170, 290));
        super::green::patch(
            &mut plants,
            s + 10,
            (x, z),
            r + 100,
            n / 6,
            Kind::Bush,
            (90, 170, 130, 250),
        );
        super::green::patch(
            &mut plants,
            s + 20,
            (x, z),
            r + 400,
            n / 4,
            Kind::Sedge,
            (30, 70, 30, 90),
        );
    }
    Lure {
        solids: Vec::new(),
        plants,
    }
}
