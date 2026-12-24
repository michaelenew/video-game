//! **What grows up here**: [`patch`], which the lures grow with. Drawn only;
//! a walker goes through it.

use crate::shelf::kit::{TOP, jit, noise, polar};
use crate::underfall::growth::{Kind, Plant};

/// `n` plants of one kind scattered within `r` cm of `at` (whole metres),
/// each between `size` cm across and tall, `(r0, r1, h0, h1)`.
#[allow(clippy::too_many_arguments)]
pub fn patch(
    out: &mut Vec<Plant>,
    seed: u32,
    at: (i32, i32),
    r: i32,
    n: i32,
    kind: Kind,
    (r0, r1, h0, h1): (i32, i32, i32, i32),
) {
    for i in 0..n {
        let p = polar(
            (at.0 * 100, at.1 * 100),
            noise(seed, i, 1),
            noise(seed, i, 2) * r / 1000,
        );
        let a = noise(seed, i, 3);
        out.push(Plant {
            kind,
            x: p.0 + jit(seed, i, 4, 40),
            z: p.1 + jit(seed, i, 5, 40),
            y: TOP,
            r: r0 + (r1 - r0) * a / 1000,
            h: h0 + (h1 - h0) * noise(seed, i, 6) / 1000,
            yaw: (noise(seed, i, 7) * 65) as u16,
            variant: (i % 3) as u8,
            sink: 0,
            hard: false,
        });
    }
}
