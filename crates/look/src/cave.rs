//! **The light of a roofed place**, as data: the Underfall is a pit under a
//! roof with two holes in it (the owner, 2026-12-16), so the sky's light is not
//! what lights it. Daylight comes down the two holes
//! ([`crate::lightwell`]); everywhere else the air is the cave's -- low, cool
//! and dark -- and the only sky in the picture is what is seen through a hole.
//!
//! Nothing here is an engine type. `game::cave` puts these numbers on the
//! lights, the fog and the bodies' skins, and only for a place that
//! [`roofed`] says is one: **every other arena is lit exactly as it was.**
//! Colours are sRGB, each channel at or under one, and are judged lit
//! (`docs/world/roof/`), never as albedo.

use crate::sky::Sky;
use sim::arena::ArenaId;

/// Is this a place under a roof, lit by its holes and not by the sky?
pub fn roofed(id: ArenaId) -> bool {
    id == ArenaId::UNDERFALL
}

/// **The ambient term**: what the cave's air gives every face, in a cool
/// blue-green, and how much of it (the open sky's is 130). The rock's
/// `Palette::bounce` is a gain on this term alone, so this one number is also
/// how dark the lifted rock is.
pub const AMBIENT: [f32; 3] = [0.50, 0.60, 0.74];
pub const AMBIENT_BRIGHTNESS: f32 = 40.0;

/// **The cave's fill**: the one directional light that gives a form to the
/// shade, from above and a little off (the roof's own glow, standing in for
/// the crystals until they are drawn), cool, no shadows. The open sky's is
/// 2900 lux from low on one side.
pub const FILL: [f32; 3] = [0.50, 0.62, 0.78];
pub const FILL_ILLUMINANCE: f32 = 420.0;
/// Where the fill comes from, as a vector from the middle of the scene.
pub const FILL_FROM: [f32; 3] = [2.0, 14.0, -3.0];

/// **The cave's air**: the colour everything far off fades to, in place of the
/// sky's horizon. Dark and cool; the sky's own colour is only in the shafts
/// under the holes, which add it back as light.
pub const FOG: [f32; 3] = [0.075, 0.10, 0.135];

/// **A fill added to a body's own colour** in the shade, on top of the
/// lights (`skin.wgsl`, `Detail::on.w`): the fighter and the creatures, which
/// no bounce lifts, so they read as well as the Brackenmaw's own fill
/// (`brackenmaw::FILL`, 0.30) does in the open Underfall's shade.
pub const BODY_FILL: f32 = 0.30;

/// **Daylight**: the colour of the sun down a hole, and the illuminance the
/// spot light down it gives on the axis of its beam, in lux. The open sky's
/// sun is 11 000.
pub const DAYLIGHT: [f32; 3] = [1.0, 0.95, 0.84];
pub const DAYLIGHT_LUX: f32 = 7500.0;

/// The sky's own drawing is kept for what is seen through a hole, so the
/// *air* is the one the fog and the clear colour read: this sky with its
/// horizon and its ground made the cave's. A place that is not roofed gets
/// its sky back untouched.
pub fn air(id: ArenaId, sky: &Sky) -> Sky {
    if !roofed(id) {
        return *sky;
    }
    Sky {
        horizon: FOG,
        ground: FOG,
        ..*sky
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_underfall_is_roofed_and_every_other_sky_is_returned_as_it_was() {
        for arena in sim::arena::all() {
            let sky = crate::skies::of(arena.id);
            let air = air(arena.id, &sky);
            if arena.id == ArenaId::UNDERFALL {
                assert!(roofed(arena.id));
                assert_eq!(air.horizon, FOG);
            } else {
                assert!(!roofed(arena.id));
                assert_eq!(air.horizon, sky.horizon);
                assert_eq!(air.reach, sky.reach);
            }
        }
    }

    #[test]
    fn the_caves_colours_are_never_above_one() {
        for c in [AMBIENT, FILL, FOG, DAYLIGHT] {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
        }
    }

    #[test]
    fn the_cave_is_darker_than_the_open_sky_it_replaces() {
        const { assert!(AMBIENT_BRIGHTNESS < 130.0 && FILL_ILLUMINANCE < 2900.0) };
    }
}
