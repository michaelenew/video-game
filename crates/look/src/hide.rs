//! **A creature's hide, from one colour** (2026-10-23).
//!
//! A creature's look names a colour per kind of part (`game::species`), and
//! the first grown bodies multiplied that colour up and down for the back and
//! the belly. On a near-black armour like the Ridgeback's, that is near-black
//! made a little darker or a little less dark: the hide read as one flat
//! shape. A hide is a palette, as an arena's sky is: the colour a creature is
//! named for is its **flank**, and the rest is derived from it here, in
//! perceptual terms (`tint::Lch`), so any species -- a bred one too -- gets a
//! whole hide from the one colour it names.
//!
//! What every one is made of, from how large animals are coloured:
//!
//! - **Countershading**: a darker, cooler back and a paler, warmer belly. Sun
//!   from above lights a back and shades a belly; a hide painted the other
//!   way cancels it, and nearly every large animal is.
//! - **Bands** across the back, a little darker than it, as a pattern is.
//! - **Light on its ridges, dark in its creases** -- what a painter puts on a
//!   form so it reads, and what the cast's painted textures carry too.
//!
//! The flank is lifted to a middle lightness first: a colour near black has no
//! room below it for a back and the eye cannot read a pattern in it.

use crate::tint::{Lch, Rgb, mix};

/// One hide, sRGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hide {
    pub back: Rgb,
    pub flank: Rgb,
    pub belly: Rgb,
    pub band: Rgb,
    pub ridge: Rgb,
    pub crease: Rgb,
}

/// The lightness (Oklab, 0 to 1) a flank is lifted to at least.
const FLANK_AT_LEAST: f32 = 0.5;
/// The belly's own colour, before the flank's hue is mixed into it: a warm
/// pale buff.
const BUFF: Rgb = [0.86, 0.78, 0.62];

impl Hide {
    /// The hide a creature named for `flank` (sRGB) wears.
    pub fn of(flank: Rgb) -> Hide {
        let named = Lch::of(flank);
        let flank = Lch {
            l: named.l.max(FLANK_AT_LEAST),
            ..named
        };
        let back = flank.lighter(-0.17).vivid(1.15).turned(0.02);
        let band = back.lighter(-0.09).vivid(1.2);
        let flank_rgb = flank.rgb();
        Hide {
            back: back.rgb(),
            flank: flank_rgb,
            belly: mix(flank_rgb, BUFF, 0.6),
            band: band.rgb(),
            ridge: flank.lighter(0.12).vivid(0.8).toward_hue(0.22, 0.25).rgb(),
            crease: back.lighter(-0.12).rgb(),
        }
    }

    /// The colour at a point of the hide, sRGB: `up` how much its surface
    /// faces the sky (0 straight down, 1 straight up), `band` how deep in a
    /// band it is (0 to 1), `bend` its ridge (-1) or crease (+1), `mottle` a
    /// slow noise (0 to 1), `plate` how far from the seam between two
    /// armour plates (0 on a seam, 1 at a plate's middle).
    pub fn at(&self, up: f32, band: f32, bend: f32, mottle: f32, plate: f32) -> Rgb {
        let belly = smooth(0.42, 0.05, up);
        let back = smooth(0.55, 0.95, up);
        let mut c = mix(self.flank, self.belly, belly);
        c = mix(c, self.back, back);
        c = mix(c, self.band, band * smooth(0.3, 0.7, up) * 0.85);
        if bend < 0.0 {
            c = mix(c, self.ridge, (-bend).min(1.0) * 0.6);
        } else {
            c = mix(c, self.crease, bend.min(1.0) * 0.55);
        }
        // Armour plates on what faces the sky: dark seams between them, and
        // each plate's middle a little lighter, as a worn plate is.
        let armour = smooth(0.35, 0.7, up);
        c = mix(
            c,
            self.crease,
            (1.0 - smooth(0.0, 0.35, plate)) * armour * 0.8,
        );
        c = mix(c, self.ridge, smooth(0.6, 1.0, plate) * armour * 0.18);
        let k = 0.9 + 0.2 * mottle;
        [c[0] * k, c[1] * k, c[2] * k]
    }
}

/// **The rest of a monster's hide** (2026-10-23, exploration 0030): the
/// stone of its carapace, the dark in the grooves between scutes, the moss
/// and lichen on what faces the sky, the char beside a weak point and the
/// heat in it, and the horn of its spines and claws -- the palette the
/// sculpted Ridgeback was painted in, derived from the one colour a species
/// names, so a grown body of any species gets it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carapace {
    pub stone: Rgb,
    pub stone_warm: Rgb,
    pub stone_dark: Rgb,
    pub groove: Rgb,
    pub moss: Rgb,
    pub lichen: Rgb,
    pub char: Rgb,
    pub ember: Rgb,
    pub ember_deep: Rgb,
    pub horn_root: Rgb,
    pub horn_tip: Rgb,
}

impl Carapace {
    /// The carapace of a creature named for `flank`, whose weak points are
    /// `weak` (both sRGB). Stone is the flank bleached nearly to bone and
    /// warmed; it is pale because a dark carapace on a dark hide is one
    /// silhouette, and the read is the two against each other.
    pub fn of(flank: Rgb, weak: Rgb) -> Carapace {
        let f = Lch::of(flank);
        let stone = Lch {
            l: 0.86,
            c: (f.c * 0.4).min(0.04),
            ..f
        }
        .toward_hue(0.2, 0.5);
        let ember = Lch::of(weak);
        Carapace {
            stone: stone.rgb(),
            stone_warm: stone.lighter(-0.02).vivid(2.2).toward_hue(0.18, 0.6).rgb(),
            stone_dark: stone.lighter(-0.2).rgb(),
            groove: stone.lighter(-0.72).rgb(),
            moss: Lch {
                l: 0.52,
                c: 0.055,
                h: 0.32,
            }
            .rgb(),
            lichen: Lch {
                l: 0.72,
                c: 0.07,
                h: 0.2,
            }
            .rgb(),
            char: f.lighter(-0.3).vivid(0.6).rgb(),
            ember: Lch { l: 0.72, ..ember }.vivid(1.2).rgb(),
            ember_deep: Lch { l: 0.38, ..ember }.rgb(),
            horn_root: f.lighter(-0.28).vivid(0.6).rgb(),
            horn_tip: Lch {
                l: 0.92,
                c: 0.035,
                h: 0.22,
            }
            .rgb(),
        }
    }
}

// ---------------------------------------------------------------------------
// The quarry's tail
// ---------------------------------------------------------------------------

/// **The one colour the quarry's tail is named for** (sRGB): an old plum
/// brown. Away from the raw red of a socket, and away from any ground it
/// fights on.
pub const QUARRY: Rgb = [0.50, 0.33, 0.39];

/// The earth it comes up out of, and what clings to it.
pub const EARTH: Rgb = [0.56, 0.43, 0.23];

/// What a piece of the tail's armour or skin is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tailpiece {
    /// The plate on its back.
    Back,
    /// A plate down a flank; `low` is which way along the plate's width is
    /// toward the ground, one or less one.
    Flank { low: i8 },
    /// The hide the plates lie on, all round.
    Core,
    /// The keel on a back plate.
    Keel,
    /// The socket where a plate has come off.
    Socket,
}

/// **The colour at a point of the tail**, sRGB. The point is on a piece's own
/// box, each of `x`, `y`, `z` from -0.5 to 0.5: `x` toward the tip, `y` out
/// from the body (up, on the core), `z` across. `u` is how far along the tail
/// the piece is, 0 at the root and 1 at the tip, and `grit` a noise, 0 to 1.
pub fn tail(part: Tailpiece, x: f32, y: f32, z: f32, u: f32, grit: f32) -> Rgb {
    let h = Hide::of(QUARRY);
    let c = Carapace::of(QUARRY, [0.80, 0.07, 0.05]);
    // Toward the tip it hardens: darker, and its edges paler, as horn is.
    let tip = smooth(0.45, 1.0, u);
    let mut out = match part {
        Tailpiece::Back | Tailpiece::Flank { .. } => {
            let face = match part {
                Tailpiece::Back => mix(h.back, h.flank, smooth(0.1, 0.4, z.abs()) * 0.6),
                _ => mix(h.flank, h.back, 0.35),
            };
            let mut face = mix(face, c.horn_root, tip * 0.55);
            // Two lines of growth across it, and worn pale along its middle.
            let ring = (1.0 - smooth(0.0, 0.07, (x + 0.16).abs()))
                .max(1.0 - smooth(0.0, 0.07, (x - 0.08).abs()));
            face = mix(face, h.crease, ring * 0.6);
            face = mix(face, h.ridge, (1.0 - smooth(0.0, 0.2, z.abs())) * 0.2);
            // Its root end lies in the shade of the plate over it.
            face = mix(face, h.crease, smooth(-0.22, -0.46, x) * 0.85);
            // Its free edge, toward the tip, catches the light.
            let lit = smooth(0.2, 0.34, x) * smooth(-0.1, 0.25, y);
            face = mix(face, mix(h.ridge, c.horn_tip, 0.35 + 0.35 * tip), lit);
            // Its lower rim is worn and dirty.
            let low = match part {
                Tailpiece::Flank { low } => smooth(0.18, 0.42, z * low as f32),
                _ => smooth(0.34, 0.48, z.abs()),
            };
            let grime = mix(h.crease, EARTH, 0.35 + 0.45 * grit);
            mix(face, grime, low * (0.6 + 0.4 * grit))
        }
        Tailpiece::Core => {
            // The belly, pale and crossed with the seams of its own scales:
            // what comes round when it rolls.
            let belly = smooth(-0.05, -0.34, y);
            let skin = mix(h.crease, h.flank, smooth(0.45, -0.05, y) * 0.5);
            let seam = 1.0 - smooth(0.0, 0.06, ((x * 3.0).rem_euclid(1.0) - 0.5).abs());
            let pale = mix(h.belly, h.crease, seam * 0.4);
            mix(skin, pale, belly)
        }
        Tailpiece::Keel => mix(c.horn_root, c.horn_tip, smooth(-0.3, 0.5, x) * 0.7),
        Tailpiece::Socket => {
            // Raw all over, dark at its torn rim and wet in the middle.
            let raw = [0.86, 0.09, 0.05];
            let torn = smooth(0.24, 0.46, z.abs()).max(smooth(0.3, 0.48, x.abs()));
            let mut face = mix(raw, [0.36, 0.02, 0.04], torn);
            face = mix(face, [0.98, 0.34, 0.22], smooth(0.62, 0.9, grit) * 0.6);
            return face;
        }
    };
    // Earth on it where it came out of the ground.
    let buried = smooth(0.5, 0.05, u);
    let clod = smooth(0.85 - 0.55 * buried, 1.0 - 0.55 * buried, grit);
    out = mix(out, EARTH, clod * buried);
    let k = 0.9 + 0.2 * grit;
    [out[0] * k, out[1] * k, out[2] * k]
}

/// Smoothstep from `a` to `b` (either way round).
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(c: Rgb) -> f32 {
        Lch::of(c).l
    }

    #[test]
    fn a_dark_creature_still_gets_a_hide_with_room_in_it() {
        // The Ridgeback's armour.
        let h = Hide::of([0.24, 0.27, 0.23]);
        assert!(l(h.back) < l(h.flank) && l(h.flank) < l(h.belly));
        assert!(l(h.band) < l(h.back));
        assert!(l(h.belly) - l(h.back) > 0.2, "{h:?}");
        assert!(l(h.ridge) > l(h.flank) && l(h.crease) < l(h.back));
    }

    #[test]
    fn a_carapace_is_paler_than_the_hide_it_grows_on_and_dark_in_its_grooves() {
        let flank = [0.42, 0.34, 0.26];
        let h = Hide::of(flank);
        let c = Carapace::of(flank, [0.86, 0.32, 0.22]);
        assert!(l(c.stone) > l(h.flank) + 0.2);
        assert!(l(c.groove) < l(h.back));
        assert!(l(c.horn_tip) > l(c.horn_root) + 0.4);
    }

    #[test]
    fn the_tails_socket_and_plates_and_belly_are_told_apart() {
        let at = |part, x, y, z| Lch::of(tail(part, x, y, z, 0.6, 0.4));
        let plate = at(Tailpiece::Back, 0.0, 0.5, 0.0);
        let socket = at(Tailpiece::Socket, 0.0, 0.5, 0.0);
        assert!(socket.c > plate.c + 0.1, "{socket:?} {plate:?}");
        // A plate has a lit edge at its free end, and a shaded root end.
        assert!(at(Tailpiece::Back, 0.45, 0.4, 0.0).l > plate.l + 0.15);
        assert!(at(Tailpiece::Back, -0.48, 0.4, 0.0).l < plate.l);
        // The belly is far paler than the back, so a roll shows.
        let belly = at(Tailpiece::Core, 0.0, -0.5, 0.0);
        assert!(belly.l > plate.l + 0.2, "{belly:?} {plate:?}");
    }

    #[test]
    fn the_back_is_darker_than_the_belly_wherever_it_is_painted() {
        let h = Hide::of([0.5, 0.3, 0.2]);
        assert!(l(h.at(1.0, 0.0, 0.0, 0.5, 0.5)) < l(h.at(0.0, 0.0, 0.0, 0.5, 0.5)));
    }
}
