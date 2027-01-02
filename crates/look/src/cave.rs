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
pub const BODY_FILL: f32 = 0.40;
/// The same for the pass breaker's tail (`game::quarry`): a pale body many
/// times a fighter's, which at the fighters' share stood out of the pit as a
/// flat, unshadowed orange band (2027-01-02, the pass pictures).
pub const TAIL_FILL: f32 = 0.10;
/// **The great back of a pass** (`game::quarry`, 2027-01-02): a dark hide as
/// long as a hill, which takes almost none: the fill is a flat wash no shade or
/// fog can reach, and a body that size is lit by the pit, not by it.
pub const PASS_FILL: f32 = 0.03;
/// **The most the roofed fill may add to a hide, in luminance** (`skin.wgsl`
/// `FILL_CAP`, held equal by a test): the fill is a share of the hide's own
/// colour, so a pale hide at the fighters' 0.40 was lifted by 0.36 and stood
/// out of the pit as a glowing pink herd (2027-01-02). A dark hide is below the
/// cap and reads as it did: a fighter of albedo luminance 0.35 or less.
pub const FILL_CAP: f32 = 0.08;

/// The roofed fill actually added to a hide of this albedo luminance (linear),
/// as `skin.wgsl` computes it: `BODY_FILL` of the colour, to `FILL_CAP`.
pub fn fill_added(luma: f32, fill: f32) -> f32 {
    (luma * fill).min(FILL_CAP)
}

/// **The fill as a material carries it** (`Detail::on.w`): a BRED body's is
/// sent negative, which `skin.wgsl` reads as "cap what this adds at
/// [`FILL_CAP`]"; a fighter's stays positive and is never capped, so a pale
/// coat does not dim in the pit (2027-01-02, the coordinator).
pub fn capped(fill: f32) -> f32 {
    -fill.abs()
}

/// What a material's `on.w` adds to a hide of this luminance, as the shader
/// reads it.
pub fn fill_of(luma: f32, on_w: f32) -> f32 {
    if on_w < 0.0 {
        fill_added(luma, -on_w)
    } else {
        luma * on_w
    }
}

/// **The throats of the holes**: the gain on the ambient term at the sky end
/// of a hole's inner wall, how it falls toward the cave (the height share to
/// this power), how far from a hole's edge a wall counts as its throat, and
/// the same for the underside round the opening (gain at the edge, metres it
/// fades over).
pub const THROAT_GAIN: f32 = 140.0;
/// The fall hole's throat only (the new hole keeps `THROAT_GAIN`): the rock
/// round the great fall's lip is the brightest rock in the cave. 260 is 140
/// plus 86 %, the share of the day the fall's hole gets (`docs/world/fallgoal`).
pub const THROAT_GAIN_FALL: f32 = 260.0;
pub const THROAT_FALL: f32 = 1.4;
/// The fall hole's throat falls off faster than the new hole's: its share is
/// raised to this power, so the gain is for the lip, where the water leaves
/// the hole, and the wall behind the water is not lifted to a wash (the foot
/// of the fall had no water left to read against it).
pub const THROAT_LIP: f32 = 3.0;
pub const THROAT_REACH: f32 = 7.0;
pub const THROAT_UNDER_GAIN: f32 = 40.0;
pub const THROAT_UNDER_FADE: f32 = 9.0;
/// How much of a throat's lighting is its face's own tilt: a cut-back bed turns
/// its triangles a long way from the wall's, and this is how much of that the
/// light is given (the rest is the wall's own direction), 1 a flat wall.
pub const THROAT_FACET: f32 = 0.6;
/// The share of the sky's gain a throat triangle takes by how far it faces up
/// (-1 to 1): `[at level, per unit up, least, most]`.
pub const THROAT_SKY: [f32; 4] = [0.3, 0.9, 0.05, 1.0];

/// **Cave rock** (`docs/world/roof/light-plan.md`, step 3): what the roof's
/// underside, the walls of the pit and the throats are made of. A slate that
/// is blue-grey rather than snow, with iron stain in places and the damp
/// green-teal of wet stone in the hollows. Judged lit, in the cave's own
/// ambient (40) and the crystals' field, which is why the body is lighter than
/// a rock in the open would be.
pub const ROCK_DEEP: [f32; 3] = [0.20, 0.23, 0.31];
pub const ROCK_BODY: [f32; 3] = [0.36, 0.40, 0.49];
pub const ROCK_PALE: [f32; 3] = [0.58, 0.61, 0.64];
pub const ROCK_STAIN: [f32; 3] = [0.46, 0.37, 0.32];
pub const ROCK_DAMP: [f32; 3] = [0.24, 0.40, 0.42];

/// **A piece of cave rock**: `tone` 0 (deep in a crevice) to 1 (a pale
/// knuckle standing proud), `stain` 0..1 the iron in it, `damp` 0..1 the wet.
/// Never above one.
pub fn rock(tone: f32, stain: f32, damp: f32) -> [f32; 3] {
    let t = tone.clamp(0.0, 1.0);
    let base = if t < 0.5 {
        crate::tint::mix(ROCK_DEEP, ROCK_BODY, t * 2.0)
    } else {
        crate::tint::mix(ROCK_BODY, ROCK_PALE, (t - 0.5) * 2.0)
    };
    let c = crate::tint::mix(base, ROCK_STAIN, 0.55 * stain.clamp(0.0, 1.0));
    let c = crate::tint::mix(c, ROCK_DAMP, 0.6 * damp.clamp(0.0, 1.0));
    c.map(|v| v.clamp(0.0, 1.0))
}

/// **A bed that has slipped and hangs from the roof** (`sim::underfall::
/// geology`'s folds), seen from 200 m: what its two sides are told apart by.
/// The steep face is broken rock in its own shadow; the long side lies open
/// to the crystals and is paler. Strata run along both, strongest on the
/// face; the lowest edge is a pale lip. The colour is a multiple of the
/// rock's, the gain one on the ambient term (the light it catches).
pub const FOLD_SHADOW: [f32; 3] = [0.86, 0.82, 0.86];
pub const FOLD_LIT: [f32; 3] = [1.14, 1.20, 1.22];
pub const FOLD_LIP: [f32; 3] = [1.36, 1.38, 1.30];
pub const FOLD_BEDS: [f32; 5] = [1.45, 0.74, 1.14, 0.70, 1.28];
/// How much more of the ambient the long side and the lip take.
pub const FOLD_CATCH: f32 = 1.3;

/// The rock of a fold: `rock` as it would be flat, `fold` how far into one
/// it is (0..1), `steep` 0 (the long side) to 1 (the face), `bed` which
/// stratum, `lip` 0..1 by the lowest edge. The colour and the gain.
pub fn fold(rock: [f32; 3], fold: f32, steep: f32, bed: i32, lip: f32) -> ([f32; 3], f32) {
    let side = crate::tint::mix(FOLD_LIT, FOLD_SHADOW, steep);
    let side = crate::tint::mix(side, FOLD_LIP, lip);
    let strata = FOLD_BEDS[bed.rem_euclid(FOLD_BEDS.len() as i32) as usize];
    let strata = 1.0 + (strata - 1.0) * (0.25 + 0.75 * steep);
    let out = [0, 1, 2].map(|k| {
        let v = rock[k] * side[k] * strata;
        (rock[k] + (v - rock[k]) * fold).clamp(0.0, 1.0)
    });
    let catch = ((1.0 - steep).max(lip)) * fold;
    (out, 1.0 + (FOLD_CATCH - 1.0) * catch)
}

/// **The cracks of the roof** (`sim::underfall::geology`), judged from
/// below in the cave's light: black inside, a sharp pale lip and a stain of
/// mineral and damp beside a seam that water came down, dark earth beside one
/// a root has got into.
pub const CRACK_DEEP: [f32; 3] = [0.015, 0.02, 0.035];
pub const CRACK_WALL: [f32; 3] = [0.07, 0.09, 0.13];
pub const SEAM_LIP: [f32; 3] = [0.80, 0.86, 0.84];
pub const SEAM_MINERAL: [f32; 3] = [0.62, 0.70, 0.68];
pub const SEAM_DAMP: [f32; 3] = [0.10, 0.21, 0.24];
pub const ROOT_LIP: [f32; 3] = [0.40, 0.29, 0.20];
pub const ROOT_EARTH: [f32; 3] = [0.15, 0.095, 0.07];
/// The gain on the ambient term of a seam's pale rock: it catches what
/// light there is.
pub const SEAM_CATCH: f32 = 1.5;

/// **The broken lip of a fold**, an overhang: its wall in shadow with the
/// beds showing in it, and the underside behind it lit from below, bedded
/// too. Multiplied by nothing: judged in the cave's light.
pub const LIP_WALL: [[f32; 3]; 3] = [[0.17, 0.20, 0.28], [0.34, 0.38, 0.48], [0.12, 0.14, 0.21]];
pub const LIP_UNDER: [[f32; 3]; 4] = [
    [0.90, 0.95, 0.98],
    [0.50, 0.56, 0.68],
    [0.76, 0.81, 0.88],
    [0.40, 0.45, 0.57],
];
pub const LIP_CATCH: f32 = 1.9;

/// **The wall of the pit at height `y`** (metres over the lake): beds of hard
/// and soft stone, a few metres to a few tens thick, so a face of it reads as
/// layered rock and says how tall it is. `broad` and `fine` are 0..1 noise at
/// the metres of a stain and a stone; the beds wander with `broad`. A little
/// damper at the foot of the wall.
pub fn wall(y: f32, broad: f32, fine: f32) -> [f32; 3] {
    let phase = y * 0.52 + 5.0 * broad;
    let bed = 0.5 + 0.30 * phase.sin() + 0.20 * (phase * 0.37 + 1.3).sin();
    let tone = (0.30 + 0.45 * bed + 0.22 * (fine - 0.5)).clamp(0.0, 1.0);
    let stain = ((broad - 0.45) * 2.4).clamp(0.0, 1.0) * (0.4 + 0.6 * (phase * 0.21).sin().abs());
    let damp = ((22.0 - y) / 22.0).clamp(0.0, 1.0) * 0.8;
    rock(tone, stain, damp)
}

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
        for c in [
            AMBIENT, FILL, FOG, DAYLIGHT, ROCK_DEEP, ROCK_BODY, ROCK_PALE, ROCK_STAIN, ROCK_DAMP,
        ] {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
        }
    }

    #[test]
    fn the_shader_holds_the_same_cap() {
        let wgsl = include_str!("../../game/src/skin.wgsl");
        assert!(wgsl.contains(&format!("const FILL_CAP: f32 = {FILL_CAP:.2};")));
    }

    #[test]
    fn a_pale_bred_hide_is_lifted_by_no_more_than_the_cap() {
        use crate::palette::lit;
        let hide = [0.80f32, 0.45, 0.45];
        let luma = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let add = fill_added(luma(hide), BODY_FILL);
        assert!(add <= FILL_CAP && luma(hide) * BODY_FILL > FILL_CAP);
        let k = add / luma(hide);
        let capped = lit(hide.map(|v| v * (1.0 + k)));
        let flat = lit(hide.map(|v| v * (1.0 + BODY_FILL)));
        assert!(luma(capped) < luma(flat));
        // A dark hide is untouched by the cap.
        assert_eq!(fill_added(0.15, BODY_FILL), 0.15 * BODY_FILL);
    }

    #[test]
    fn only_a_bred_body_is_capped_and_a_fighter_keeps_the_full_fill() {
        let pale = 0.7;
        assert_eq!(fill_of(pale, BODY_FILL), pale * BODY_FILL);
        assert_eq!(fill_of(pale, capped(BODY_FILL)), FILL_CAP);
        assert!(fill_of(pale, capped(BODY_FILL)) < fill_of(pale, BODY_FILL));
        assert!(capped(BODY_FILL) < 0.0);
        let wgsl = include_str!("../../game/src/skin.wgsl");
        assert!(wgsl.contains("worn.detail.on.w < 0.0"));
    }

    #[test]
    fn the_cave_is_darker_than_the_open_sky_it_replaces() {
        const { assert!(AMBIENT_BRIGHTNESS < 130.0 && FILL_ILLUMINANCE < 2900.0) };
    }
}
