//! **The view on the builder's hill** (round 15,
//! `docs/world/perch15/README.md`): where the climb up the hill ends. A bonus
//! branch and no way on: the lid is 135 m up. **The find is the view** from the
//! summit, the whole fall, the climb up it and the lake in one sight.
//!
//! **With the crag not laid** (`layout::CRAG_LAID` off, the low hill,
//! `docs/world/hill27`) this file lays the builder's unfinished ring of set
//! stones round a standing stone with one crystal on its head, and the west
//! wall's rock coming through the hill's turf.
//!
//! All there is here is the place to stand for it, [`STAND_AT`], a flat rock
//! proud of the north-east brow, the bare [`OUTCROP`] that leads the eye and
//! the feet to it from the summit's middle, and the [`BREAK`] that does the
//! same for the eye from where the last tread arrives, below the brow. The land is the hill's
//! (`layout::hill`); the rock is turned (`Shape::Turned`), no box, and sunk
//! into it. Level data only; no item, message or creature. Joined into the
//! plan by `super::plan`.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;

use super::summit::{Slab, slab_solid};

/// **The standing rock**: flat, its long side across the look to the fall,
/// a metre and more proud of the turf under it, so its edge stands on the
/// skyline; walked on to along [`OUTCROP`].
pub const STAND_AT: Slab = Slab {
    x: -14690,
    z: 39830,
    foot: 7900,
    top: 8360,
    half: 190,
    wide: 140,
    yaw: 330,
};

/// **The outcrop**: bare rock breaking through the turf from the summit's
/// middle down to the standing rock, west to east. The crest's piece stands
/// highest, seen from where the last treads arrive; each is a step a body
/// walks from the one before.
pub const OUTCROP: [Slab; 2] = [
    Slab {
        x: -15180,
        z: 39760,
        foot: 8250,
        top: 8410,
        half: 130,
        wide: 80,
        yaw: 40,
    },
    Slab {
        x: -14950,
        z: 39815,
        foot: 8130,
        top: 8385,
        half: 160,
        wide: 90,
        yaw: 975,
    },
];

/// **The broken ground** on the way up: low bare rock coming through the turf
/// beside the walk from where the last tread arrives to the brow, so the first
/// sight of the summit shows rock going on over it. Walked past, to the south
/// side of the walk's line; no two alike.
pub const BREAK: [Slab; 4] = [
    Slab {
        x: -15895,
        z: 39950,
        foot: 7820,
        top: 8040,
        half: 135,
        wide: 50,
        yaw: 130,
    },
    Slab {
        x: -15790,
        z: 40025,
        foot: 7940,
        top: 8088,
        half: 60,
        wide: 42,
        yaw: 35,
    },
    Slab {
        x: -15625,
        z: 39885,
        foot: 8120,
        top: 8292,
        half: 125,
        wide: 45,
        yaw: 85,
    },
    Slab {
        x: -15400,
        z: 39955,
        foot: 8200,
        top: 8372,
        half: 150,
        wide: 55,
        yaw: 120,
    },
];

/// **The walk to it**, `(x, z)` in centimetres: from the summit's middle, along
/// the outcrop, on to the rock.
pub const WAY: [(i32, i32); 4] = [
    (-15300, 39700),
    (-15180, 39760),
    (-14950, 39815),
    (-14690, 39830),
];

/// **The builder's unfinished ring, on the low hill** (`layout::CRAG_LAID`
/// off): seven set stones round a standing stone, each a metre over the last,
/// and the eighth place empty, one step short of it. None stands 9 m over the
/// turf, so a fall off one is free.
pub const SET: [Slab; 7] = [
    set(-18500, 36000, 3420, 3770, 250),
    set(-18734, 36566, 3310, 3870, 375),
    set(-19300, 36800, 3380, 3970, 500),
    set(-19866, 36566, 3530, 4070, 625),
    set(-20100, 36000, 3630, 4170, 750),
    set(-19866, 35434, 3600, 4270, 875),
    set(-19300, 35200, 3420, 4330, 0),
];

const fn set(x: i32, z: i32, foot: i32, top: i32, yaw: i32) -> Slab {
    Slab {
        x,
        z,
        foot,
        top,
        half: 130,
        wide: 100,
        yaw,
    }
}

/// **The standing stone** the ring stops short of: `(x, z)`, its foot and
/// head, and its radius at each, centimetres. Its head is 18 m over the turf:
/// up, and just out of reach.
///
/// **Laid in two pieces, each under 12 m**: the drawing takes a round rock of
/// 12 m or more in the Underfall for a great trunk's stem and draws the whole
/// tree there (`game::forms::is_stem`).
pub const STANDING: (i32, i32, i32, i32, i32, i32) = (-19300, 36000, 3450, 5550, 300, 180);
/// Where the two pieces meet, and the radius there.
pub const STANDING_JOINT: (i32, i32) = (4550, 240);
/// **The one crystal on its head**, the builder's: its top, and its radius at
/// the foot and the tip. A crystal's own glow and no lamp, so that the climb's
/// lights and the fall outshine it from the wake ledge.
pub const HEAD_CRYSTAL: (i32, i32, i32) = (5900, 110, 20);

/// **The west wall's rock coming through the low hill's turf**: big stones,
/// unlike in size and set, thickest on the south flank -- `(x, z, foot radius,
/// head radius, foot, head)`, centimetres. Each stands clear of the next, so
/// none holds a body between them, and none is 9 m over its downhill turf.
pub const BOULDERS: [(i32, i32, i32, i32, i32, i32); 9] = [
    (-17000, 33600, 459, 280, 1848, 2760),
    (-18000, 32600, 340, 220, 1439, 2222),
    (-17850, 34300, 220, 130, 2417, 2950),
    (-17600, 38500, 280, 170, 1696, 2296),
    (-15800, 33000, 160, 100, 1884, 2226),
    // A low group on the south-east shoulder.
    (-13400, 33800, 200, 120, 881, 1372),
    (-13750, 33350, 130, 80, 1296, 1618),
    // The outcrop through the east face.
    (-16800, 37800, 440, 260, 1474, 2420),
    (-16100, 38600, 200, 120, 1160, 1617),
];

/// The flat ones among them, lying as they broke.
pub const SCARP: [Slab; 5] = [
    scar(-16100, 32200, 1257, 1839, 380, 160, 250),
    scar(-18800, 33500, 2224, 2968, 280, 140, 444),
    scar(-16600, 39400, 1205, 1615, 300, 120, 97),
    scar(-17200, 34900, 2416, 3082, 420, 150, 211),
    scar(-13000, 34400, 447, 818, 180, 80, 320),
];

const fn scar(x: i32, z: i32, foot: i32, top: i32, half: i32, wide: i32, yaw: i32) -> Slab {
    Slab {
        x,
        z,
        foot,
        top,
        half,
        wide,
        yaw,
    }
}

/// Every solid of the find, in map centimetres.
pub fn solids() -> Vec<Solid> {
    if !super::layout::CRAG_LAID {
        let m = |v: i32| Fx::ratio(v, 100);
        let (x, z, foot, top, low, high) = STANDING;
        let (joint, mid) = STANDING_JOINT;
        let mut out: Vec<Solid> = SET.iter().chain(&SCARP).map(slab_solid).collect();
        for (bx, bz, r0, r1, y0, y1) in BOULDERS {
            out.push(Solid::round(
                m(bx),
                m(bz),
                m(y0),
                m(y1),
                m(r0),
                m(r1),
                Material::Rock,
            ));
        }
        for (y0, y1, r0, r1) in [(foot, joint, low, mid), (joint, top, mid, high)] {
            out.push(Solid::round(
                m(x),
                m(z),
                m(y0),
                m(y1),
                m(r0),
                m(r1),
                Material::Rock,
            ));
        }
        let (tip, base, point) = HEAD_CRYSTAL;
        out.push(Solid::round(
            m(x),
            m(z),
            m(top),
            m(tip),
            m(base),
            m(point),
            Material::Crystal,
        ));
        return out;
    }
    BREAK
        .iter()
        .chain(&OUTCROP)
        .chain([&STAND_AT])
        .map(slab_solid)
        .collect()
}

/// **Put it on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
