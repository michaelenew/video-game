//! **What grows up here**, and the green round the great grazer's ground:
//! the one patch of it in sight from the climb-out. Drawn only; a walker
//! goes through it. Also [`patch`], which the other lures grow with.

use super::{Lure, Spot};
use crate::shelf::kit::{TOP, jit, noise, polar};
use crate::underfall::growth::{Kind, Plant};

pub const SPOT: Spot = ("the green", (-90, 528), 12);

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

pub fn lure() -> Lure {
    let mut plants = Vec::new();
    // Three clumps, not a disc.
    for (k, (x, z, r, n)) in [
        (-90, 528, 700, 46),
        (-80, 516, 450, 20),
        (-101, 512, 500, 24),
    ]
    .into_iter()
    .enumerate()
    {
        let s = 0x401 + k as u32;
        patch(
            &mut plants,
            s,
            (x, z),
            r,
            n / 3,
            Kind::Bush,
            (50, 130, 60, 170),
        );
        patch(
            &mut plants,
            s + 40,
            (x, z),
            r + 250,
            n,
            Kind::Sedge,
            (30, 70, 30, 80),
        );
    }
    // Loose tufts and sticks out toward the climb-out, so the plain is not
    // bare between.
    for (k, (x, z)) in [(-46, 560), (-58, 540), (-72, 532), (-44, 590), (-56, 604)]
        .into_iter()
        .enumerate()
    {
        let s = 0x440 + k as u32;
        patch(
            &mut plants,
            s,
            (x, z),
            300,
            9,
            Kind::Sedge,
            (30, 60, 30, 70),
        );
        patch(
            &mut plants,
            s + 9,
            (x, z),
            400,
            2,
            Kind::Deadwood,
            (60, 120, 20, 45),
        );
    }
    Lure {
        solids: Vec::new(),
        plants,
    }
}
