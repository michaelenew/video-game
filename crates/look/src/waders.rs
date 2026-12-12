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
        // Down, not plumage: duller and greyer than the adult is pale, a dusty
        // buff with a darker, smoky head, so a young one is never a small
        // adult and never as bright as one (`game::waders` mottles it).
        return match index {
            BODY => [0.66, 0.60, 0.50],
            NECK1..=NECK3 => [0.70, 0.64, 0.54],
            HEAD => [0.58, 0.53, 0.45],
            BILL => [0.46, 0.41, 0.33],
            TAIL => [0.52, 0.47, 0.39],
            WING_L | WING_R => [0.58, 0.52, 0.43],
            THIGH_L | THIGH_R | SHANK_L | SHANK_R | TOES_L | TOES_R => [0.45, 0.41, 0.35],
            _ => [0.66, 0.60, 0.50],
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

/// The light a Lakestilt's body is given on top of what falls on it, linear
/// RGB: the fall is behind the herd and the side seen is in shade, so a
/// pale bird would arrive grey against pale water without it. The near
/// bodies (`game::waders`) and the far shape (`game::far_waders`) keep the
/// same one.
pub const EMISSIVE: [f32; 3] = [0.17, 0.18, 0.20];

/// How much of its colour the far shape keeps (`shaded`'s `up` is not
/// known for a tube: this is the one share for all of it).
pub const FAR_SHADE: f32 = 0.85;

/// How tall an adult is drawn, crown to foot, in metres: a head's height
/// is the whole sign of the herd from across the lake. The far shape is
/// built to it and scaled from it.
pub const ADULT_HEIGHT: f32 = 3.6;
/// How much the tallest adult stands over the shortest: no two adults are the
/// same.
pub const ADULT_SPREAD: f32 = 0.1;
/// A young one's height: half an adult's.
pub const YOUNG_HEIGHT: f32 = 1.8;

/// **How much wider than true the far shape is drawn at a distance**, a
/// factor on its width and depth (never its height): 1 inside
/// [`FAR_WIDEN_FROM`] metres, then growing by one for every
/// [`FAR_WIDEN_PER`] metres, to at most [`FAR_WIDEN_MOST`].
///
/// A neck is a quarter of a metre through, which at 100 m is two pixels, and
/// the ink line on either side of a two-pixel post is all the post there
/// is: the herd arrived as a row of blue-outlined sticks. What reads a
/// herd as animals from a long way is the body's width against its height
/// and the row of them, so the width is kept up as the distance takes it
/// down, and the height is the true one. Modest, because a body grown wide
/// stops being a bird and becomes a plate: the far shape's own limbs are
/// drawn thick for the first hundred metres (`game::far_waders`).
pub fn far_width(distance: f32) -> f32 {
    (1.0 + (distance - FAR_WIDEN_FROM) / FAR_WIDEN_PER).clamp(1.0, FAR_WIDEN_MOST)
}
/// See [`far_width`].
pub const FAR_WIDEN_FROM: f32 = 80.0;
/// See [`far_width`].
pub const FAR_WIDEN_PER: f32 = 250.0;
/// See [`far_width`].
pub const FAR_WIDEN_MOST: f32 = 1.7;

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
    fn the_far_shape_widens_with_distance_and_stops() {
        assert_eq!(far_width(0.0), 1.0);
        assert!(far_width(100.0) > far_width(60.0));
        assert_eq!(far_width(5000.0), FAR_WIDEN_MOST);
    }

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
