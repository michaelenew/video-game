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

/// **The one colour the quarry's tail is named for** (sRGB): the plum of
/// the exposed back under the broken roof.
pub const QUARRY: Rgb = [0.36, 0.27, 0.40];

/// The earth it comes up out of, and what clings to it.
pub const EARTH: Rgb = [0.53, 0.36, 0.16];

/// **The three lightnesses it is read by** (Oklab): its back, its flank and
/// its belly. A step between each that is still there with no colour at all.
const BACK: f32 = 0.30;
const FLANK: f32 = 0.52;
const BELLY: f32 = 0.78;

/// What a piece of the tail's armour or skin is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tailpiece {
    /// The plate on its back.
    Back,
    /// A plate down a flank.
    Flank,
    /// The hide the plates lie on, all round.
    Core,
    /// The knob of ridge on a back plate.
    Keel,
    /// The socket where a plate has come off.
    Socket,
}

/// **Which flat of a piece**: a piece is cut into flats, each one colour, so
/// that where two meet is a sharp line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Facet {
    /// The broad face of a plate; the top of the hide under it.
    Face,
    /// The end of a plate that lies under the one before it.
    Tuck,
    /// A bevelled edge, and the upright side under it.
    Bevel,
    Wall,
    /// The line rubbed smooth: along a keel, and along the edge of a flank
    /// that drags on the ground. Only a shade off the plate: **pale means
    /// cracked**, and nothing else.
    Worn,
    /// A line of growth, across a plate.
    Growth,
    /// The split in a cracked plate, and the fresh horn at its lips.
    Break,
    Lip,
    /// The belly, its two broad bands.
    Under,
    Band,
}

/// **The colour of one flat of the tail**, sRGB. `u` is how far along the tail
/// its piece is, 0 at the root and 1 at the tip, and `grit` a noise, 0 to 1.
pub fn tail(part: Tailpiece, facet: Facet, u: f32, grit: f32) -> Rgb {
    let named = Lch::of(QUARRY);
    let horn = |l: f32, c: f32| Lch { l, c, ..named }.rgb();
    // Toward the tip it hardens: darker.
    let tip = smooth(0.45, 1.0, u);
    let back = horn(BACK - 0.03 * tip, 0.071);
    let flank = horn(FLANK - 0.06 * tip, 0.083);
    let belly = Lch::new(BELLY, 0.03, 0.21).rgb();
    if part == Tailpiece::Socket {
        let raw = [0.86, 0.09, 0.05];
        let torn = [0.36, 0.02, 0.04];
        return match facet {
            Facet::Bevel | Facet::Tuck => torn,
            _ => mix(raw, [0.98, 0.34, 0.22], smooth(0.62, 0.9, grit) * 0.6),
        };
    }
    let base = match part {
        Tailpiece::Back | Tailpiece::Keel => back,
        _ => flank,
    };
    let light = |by: f32| {
        let of = Lch::of(base);
        Lch { l: of.l + by, ..of }.rgb()
    };
    let crease = horn(0.16, 0.025);
    let mut out = match (part, facet) {
        (Tailpiece::Core, Facet::Under) => belly,
        (Tailpiece::Core, Facet::Band) => mix(belly, flank, 0.14),
        (Tailpiece::Core, Facet::Bevel) => mix(belly, flank, 0.45),
        (Tailpiece::Core, Facet::Wall) => mix(crease, flank, 0.4),
        (Tailpiece::Core, _) => crease,
        (_, Facet::Worn) => light(0.03),
        (_, Facet::Lip) => Lch::new(0.86, 0.06, 0.2).rgb(),
        (_, Facet::Break) => [0.05, 0.015, 0.015],
        (_, Facet::Growth) => light(-0.03),
        (_, Facet::Tuck) => light(-0.09),
        (_, Facet::Bevel) => light(0.05),
        (_, Facet::Wall) => light(-0.05),
        _ => base,
    };
    // Earth where it came out of the ground: packed into the hide between the
    // plates, and up the lower parts of them.
    let buried = smooth(0.5, 0.08, u);
    let takes = match (part, facet) {
        // Never over a break: it is what says the plate is cracked.
        (_, Facet::Break | Facet::Lip) => 0.0,
        (Tailpiece::Core, Facet::Face | Facet::Tuck | Facet::Wall) => 1.0,
        (Tailpiece::Core, _) => 0.75,
        (_, Facet::Tuck | Facet::Wall) => 1.0,
        (Tailpiece::Flank, Facet::Bevel) => 0.8,
        (Tailpiece::Flank, _) => 0.45,
        _ => 0.25,
    };
    let clod = smooth(0.95, 0.7, grit + 1.0 - 1.3 * takes * buried);
    out = mix(out, EARTH, clod);
    let k = 0.93 + 0.14 * grit;
    [out[0] * k, out[1] * k, out[2] * k]
}

/// **The great back of a pass** (2027-01-02, the owner: "truly huge"; the
/// lead's ruling: a dark slate hide, no pale or saturated plates, earth on its
/// flanks): one hide's colour at `rim` (nought along the spine, one down its
/// flanks, where it runs into the earth heaved up it) with `grit` a noise,
/// nought to one. The tail's own darkest swatch (`u` one, its tip: the hide
/// hardened) along the top, the lower flanks mixed toward the earth it comes
/// out of, **darkened** so that no flank is paler than the back it hangs from
/// by more than the roofed place's light lifts it.
pub fn pass_back(rim: f32, grit: f32) -> Rgb {
    let back = tail(Tailpiece::Back, Facet::Face, 1.0, grit);
    let flank = tail(Tailpiece::Core, Facet::Wall, 1.0, grit);
    let earth = EARTH.map(|v| v * 0.42);
    let to_flank = smooth(0.15, 0.7, rim);
    let hide = mix(back, flank, to_flank * 0.6);
    let out = mix(
        hide,
        earth,
        smooth(0.45, 1.0, rim) * 0.55 * (0.6 + 0.8 * grit),
    );
    let k = 0.92 + 0.16 * grit;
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
    fn the_tails_back_flank_and_belly_step_apart_without_their_colour() {
        let at = |part, facet| Lch::of(tail(part, facet, 0.6, 0.5));
        let back = at(Tailpiece::Back, Facet::Face);
        let flank = at(Tailpiece::Flank, Facet::Face);
        let belly = at(Tailpiece::Core, Facet::Under);
        assert!(flank.l > back.l + 0.12, "{flank:?} {back:?}");
        assert!(belly.l > flank.l + 0.2, "{belly:?} {flank:?}");
        // Its bands are quiet, its socket is not.
        assert!((belly.l - at(Tailpiece::Core, Facet::Band).l).abs() < 0.08);
        assert!(at(Tailpiece::Socket, Facet::Face).c > back.c + 0.1);
        // A crack is dark between pale lips.
        let lip = at(Tailpiece::Back, Facet::Lip);
        assert!(lip.l > at(Tailpiece::Back, Facet::Break).l + 0.4);
    }

    #[test]
    fn a_pass_back_is_dark_slate_with_earth_on_its_flanks_and_never_pale() {
        for rim in [0.0, 0.3, 0.6, 1.0] {
            for grit in [0.0, 0.5, 1.0] {
                let c = Lch::of(pass_back(rim, grit));
                assert!(c.l < 0.40, "pale at {rim} {grit}: {c:?}");
                assert!(c.c < 0.09, "saturated at {rim} {grit}: {c:?}");
            }
        }
        // The flank is earthier (warmer) than the spine.
        let (spine, flank) = (pass_back(0.0, 0.5), pass_back(1.0, 0.5));
        assert!(flank[0] - flank[2] > spine[0] - spine[2]);
    }

    #[test]
    fn on_a_plate_pale_means_cracked_and_nothing_else() {
        let l = |part, facet, u, grit| Lch::of(tail(part, facet, u, grit)).l;
        // Every flat a whole plate is cut into.
        let whole = [
            Facet::Face,
            Facet::Tuck,
            Facet::Bevel,
            Facet::Wall,
            Facet::Worn,
            Facet::Growth,
        ];
        for part in [Tailpiece::Back, Tailpiece::Flank, Tailpiece::Keel] {
            for u in [0.0, 0.25, 0.5, 0.75, 1.0] {
                for grit in [0.0, 0.5, 1.0] {
                    let lip = l(part, Facet::Lip, u, grit);
                    for facet in whole {
                        let palest = l(part, facet, u, grit);
                        assert!(lip > palest + 0.2, "{part:?} {facet:?} {u} {grit}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_back_is_darker_than_the_belly_wherever_it_is_painted() {
        let h = Hide::of([0.5, 0.3, 0.2]);
        assert!(l(h.at(1.0, 0.0, 0.0, 0.5, 0.5)) < l(h.at(0.0, 0.0, 0.0, 0.5, 0.5)));
    }
}
