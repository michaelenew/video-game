//! **The Lakestilts' colours**: what a tall pale wader is painted, as a pure
//! function of which part it is and which kind of the herd. No engine here
//! (`crate::lib`); `cargo test -p look` checks every number is a colour.
//!
//! The adult is pale on purpose: the page wants a pale post against dark
//! water, and the head's height is the whole sign. So the plumage is the
//! palest thing at the lake, the legs the darkest, and the bill the one
//! warm note -- a small bright mark that says *which way the head is
//! pointed* from across the lake. The young are buff and downy, so a young
//! one is never mistaken for a small adult.
//!
//! Every channel is at or below 1.0: a surface is judged lit
//! ([`crate::palette::lit`]), and a 1.0 plumage tonemaps to a white wash.

/// An sRGB colour.
pub type Rgb = [f32; 3];

/// The family's parts, by index (`sim::family::p`).
pub mod part {
    pub const BODY: usize = 0;
    pub const NECK1: usize = 1;
    pub const NECK3: usize = 3;
    pub const HEAD: usize = 4;
    pub const BILL: usize = 5;
    pub const TAIL: usize = 6;
    pub const WING_L: usize = 7;
    pub const WING_R: usize = 8;
    pub const THIGH_L: usize = 9;
    pub const THIGH_R: usize = 10;
    pub const SHANK_L: usize = 11;
    pub const SHANK_R: usize = 12;
    pub const TOES_L: usize = 13;
    pub const TOES_R: usize = 14;
}

/// A part's colour, before the hide's own shading.
pub fn part_rgb(index: usize, young: bool) -> Rgb {
    use part::*;
    if young {
        return match index {
            BODY => [0.80, 0.72, 0.58],
            NECK1..=NECK3 => [0.84, 0.77, 0.64],
            HEAD => [0.88, 0.80, 0.66],
            BILL => [0.52, 0.46, 0.36],
            TAIL => [0.64, 0.56, 0.44],
            WING_L | WING_R => [0.70, 0.62, 0.50],
            THIGH_L | THIGH_R | SHANK_L | SHANK_R | TOES_L | TOES_R => [0.52, 0.47, 0.40],
            _ => [0.80, 0.72, 0.58],
        };
    }
    match index {
        BODY => [0.86, 0.87, 0.84],
        NECK1..=NECK3 => [0.93, 0.93, 0.90],
        HEAD => [0.95, 0.94, 0.90],
        BILL => [0.88, 0.66, 0.18],
        TAIL => [0.46, 0.49, 0.53],
        WING_L | WING_R => [0.60, 0.65, 0.70],
        THIGH_L | THIGH_R => [0.38, 0.36, 0.34],
        SHANK_L | SHANK_R | TOES_L | TOES_R => [0.27, 0.26, 0.25],
        // The two lumps that round the body out (`game::waders`).
        _ => [0.86, 0.87, 0.84],
    }
}

/// The plumage at a point: the part's colour, darker where the surface faces
/// down (`up` is 0 straight down, 1 straight up). Countershading, so a pale
/// animal still has a form.
pub fn shaded(base: Rgb, up: f32) -> Rgb {
    let k = 0.74 + 0.26 * up.clamp(0.0, 1.0);
    [base[0] * k, base[1] * k, base[2] * k]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_a_colour() {
        for young in [false, true] {
            for i in 0..15 {
                for up in [0.0, 0.5, 1.0] {
                    for c in shaded(part_rgb(i, young), up) {
                        assert!((0.0..=1.0).contains(&c), "part {i} young {young}: {c}");
                    }
                }
            }
        }
    }
}
