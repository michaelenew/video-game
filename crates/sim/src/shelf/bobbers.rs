//! **A2 Bobbers**: where the road starts to be magic. A tooth of dark rock,
//! 15 m, with three pale slabs round it rising and sinking a few metres in
//! the air (Air, the Moorings' breath): moving things read at range. Step on
//! a slab at its low point, ride it, jump at the high point to the next, and
//! then to the tooth's ledge at 10.5 m. Miss and it is a free drop to the
//! lid. The tooth's far side is a ramp of scree lumps, a walk, slower and
//! without the view of the slabs: the magic is the quick way.
//!
//! Each slab is a drift (`lift`, a breath of `PERIOD` frames, a third of a
//! period apart) with its foot buried in the lid, so nothing is ever under
//! it and nothing is squeezed; its low point is `CLEAR` clear of the tooth.

use super::{Part, kit::*};
use crate::arena::{Material, Solid, cm};

/// The tooth's middle, centimetres.
pub const TOOTH: (i32, i32) = (-17200, 53800);
/// Each tier: foot radius, top (over the lid) and the bend of its middle
/// (cm east, cm north of the last).
pub const TIERS: [(i32, i32, (i32, i32)); 5] = [
    (320, 300, (0, 0)),
    (260, 600, (40, -50)),
    (290, 1050, (-30, 60)),
    (190, 1280, (30, -40)),
    (130, 1500, (-20, 30)),
];
/// A tier's top radius as a share (per mille) of its foot.
pub const BARREL: i32 = 880;
/// How far the slabs stand from the tooth's middle, their half length and
/// half width, their tops at the low point, and the bearing of each (thousandths
/// of a turn from +x).
pub const RING: i32 = 755;
pub const HALF: i32 = 250;
pub const WIDE: i32 = 200;
pub const LOW_TOPS: [i32; 3] = [220, 450, 720];
pub const BEARINGS: [i32; 3] = [56, 222, 389];
/// The breath: how far a slab lifts, one way's frames, and the third of a
/// period between them.
pub const LIFT: i32 = 120;
pub const GO: u16 = 135;
pub const THIRD: u16 = 90;
/// The ramp up the far side: its bearing, the first lump's distance, the
/// pitch and the top of the highest.
pub const RAMP_TURN: i32 = 625;
pub const RAMP_FROM: i32 = 460;
pub const RAMP_PITCH: i32 = 210;
pub const RAMP_TOPS: [i32; 5] = [1000, 800, 600, 400, 200];
pub const RAMP_R: i32 = 190;

/// The tooth, the slabs and the ramp.
pub fn part() -> Part {
    let mut part = Part::default();
    let mut at = TOOTH;
    let mut y0 = TOP - SINK;
    for &(r, top, bend) in &TIERS {
        at = (at.0 + bend.0, at.1 + bend.1);
        part.solids.push(Solid::round(
            cm(at.0),
            cm(at.1),
            cm(y0),
            cm(TOP + top),
            cm(r),
            cm(r * BARREL / 1000),
            Material::Rock,
        ));
        y0 = TOP + top - 30;
    }
    for k in 0..3 {
        let (x, z) = polar(TOOTH, BEARINGS[k], RING);
        let s = slab(
            x,
            z,
            TOP - 150,
            TOP + LOW_TOPS[k],
            HALF,
            WIDE,
            BEARINGS[k] + 250,
            Material::Stone,
        );
        part.drifts
            .push(drift(s, (0, LIFT, 0), 0, GO, 0, GO, THIRD * k as u16));
    }
    for (k, &top) in RAMP_TOPS.iter().enumerate() {
        let (x, z) = polar(TOOTH, RAMP_TURN, RAMP_FROM + RAMP_PITCH * k as i32);
        part.solids.push(lump(x, z, top, RAMP_R, Material::Rock));
    }
    part
}
