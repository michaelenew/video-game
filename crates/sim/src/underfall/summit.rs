//! **The top of the climb** (round 13, `docs/world/top13/README.md`): the end
//! of the line up the fall, on the lid's top by the fall's hole. Round 12's
//! first walker to escape walked three minutes across a flat, empty top;
//! this is what it arrives at.
//!
//! Three things, all level data and nothing else (no message, no item, no
//! system):
//!
//! - **A view back down**: the lip, a slab that juts out over the fall's hole
//!   from its northern rim, so a body stood on its tip looks straight down
//!   the hole to the lake.
//! - **The stop**: a ledge of stone at the course's exit (`course`'s `exit`,
//!   the lid's own top by the notch), with a cairn on it and two
//!   standing stones at its back. It is one metre and a half above the lid,
//!   which the Novice's hop from the exit makes with room to spare.
//! - **Something further off**: a tall marker out on the plateau
//!   to the north-west, seen across the lid from the stop. It is walkable
//!   (the lid's top is one plateau); it is a sight, not a place.
//!
//! The lid is at [`super::layout::SHELF_TOP`] (190 m) over all of this, so
//! nothing here needs a stair. Nine solids in all; the drawing budget is spent,
//! so there are no round rocks and every solid is a plain box.
//!
//! Joined into the plan by `super::plan` after the roof, the same way the
//! other small modules are (`signs`, `wreck`, `cart_trail`).

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;
use crate::math::V3;

/// The lid's top, in centimetres (`layout::SHELF_TOP`, 190 m).
const TOP: i32 = 19000;

/// The lip over the fall's hole: `x` -4..4 m, `z` 574..585 m (its tip ten
/// metres out over the hole, its root on the lid's own rim), top 191 m and
/// underside 186 m. Its root is in the lid's solid where the rim is at 584.
const LIP: ([i32; 3], [i32; 3]) = ([-400, 18600, 57400], [400, 19100, 58500]);

/// The ledge at the course's exit: `x` -33..-26 m, `z` 574..584 m, top 191.5 m.
/// It stands on the lid's top, to the west of the hole (the hole's west edge
/// is at `x` -21 at `z` 574 and -17 at 581), and a hop from the exit stone,
/// which is 190 m high, reaches it.
const LEDGE: ([i32; 3], [i32; 3]) = ([-3300, 19000, 57400], [-2600, 19150, 58400]);

/// The cairn on the ledge, three boxes stepped down: a 2.6 m foot, a 1.8 m
/// middle and a 1 m cap, reaching 197.5 m. Centred at `x` -30, `z` 579.
const CAIRN: [([i32; 3], [i32; 3]); 3] = [
    ([-3130, 19150, 57770], [-2870, 19350, 58030]),
    ([-3090, 19350, 57810], [-2910, 19550, 57990]),
    ([-3050, 19550, 57850], [-2950, 19750, 57950]),
];

/// The two standing stones at the ledge's back, `z` 582.5..583.2 m: a
/// 7.5 m stone at `x` -33..-32.3 and an 8.5 m one at `x` -27..-26.3, so the
/// cairn stands between them and the crystal's shoulder (`x` -24.5 and east)
/// is off the ledge.
const STONES: [([i32; 3], [i32; 3]); 2] = [
    ([-3300, 19150, 58250], [-3230, 19900, 58320]),
    ([-2700, 19150, 58250], [-2630, 20000, 58320]),
];

/// The tower on the plateau out to the north-west: the shaft 3 m square from
/// 190 m to 250 m, centred at (`x` -200, `z` 1150), and a 4 m cap on it to
/// 253 m. About 600 m from the stop (950 m was not drawn from the stop, and at
/// 32 m it read as a hut on the horizon); its top stands 63 m over the lid.
const TOWER: [([i32; 3], [i32; 3]); 2] = [
    ([-21500, TOP, 113500], [-18500, 25000, 116500]),
    ([-22000, 25000, 113000], [-18000, 25300, 117000]),
];

/// Every solid of the top, in map centimetres.
pub fn solids() -> Vec<Solid> {
    let mut out = Vec::new();
    let mut put = |(lo, hi): ([i32; 3], [i32; 3]), material: Material| {
        out.push(Solid::cm(lo, hi, material));
    };
    put(LIP, Material::Rock);
    put(LEDGE, Material::Stone);
    for b in CAIRN {
        put(b, Material::Rock);
    }
    for b in STONES {
        put(b, Material::Rock);
    }
    for b in TOWER {
        put(b, Material::Rock);
    }
    out
}

/// **The stop's standing height**, centimetres: the ledge's top.
pub const STOP_TOP: i32 = LEDGE.1[1];

/// **The stop's ledge**, as the box the course's exit is hopped on to.
pub fn ledge() -> Solid {
    Solid::cm(LEDGE.0, LEDGE.1, Material::Stone)
}

/// **The stop's eye**, centimetres: on the ledge's south-west corner, clear of
/// the cairn, held as `stops::EYE` (160 cm) over a standing body's feet.
pub const STOP_EYE: (i32, i32, i32) = (-3200, LEDGE.1[1] + 160, 57600);

/// **The tower's cap**, centimetres: a point 5 m in front of its south face
/// (`z` 1130) at its top (250 m), where the stop sees it first. A point inside
/// the cap, or a line to its middle, enters the cap or grazes the shaft's top
/// before it gets there.
pub const TOWER_CAP: (i32, i32, i32) = (-20000, 25000, 112500);

/// **The view's eye**, centimetres: the lip's top (191 m) and the eye over a
/// standing body's feet (`stops::EYE`), on the lip's tip over the hole.
pub const VIEW_EYE: (i32, i32, i32) = (0, LIP.1[1] + 160, 57500);

/// **Is this point (map metres, a body's feet) at the stop**: on the ledge,
/// and no further than `reach` from the cairn's middle on the flat. Where a
/// Novice takes its first class (`World::may_step_up`).
pub fn at_the_stop(feet: V3, reach: Fx) -> bool {
    let ledge = ledge();
    let (lo, hi) = (ledge.min, ledge.max);
    let over = |v: Fx, a: Fx, b: Fx| v.raw() >= a.raw() && v.raw() <= b.raw();
    // A hair under the top is still standing on it.
    let flat = V3::new(feet.x.sub(cairn().x), Fx::ZERO, feet.z.sub(cairn().z));
    over(feet.x, lo.x, hi.x)
        && over(feet.z, lo.z, hi.z)
        && feet.y.raw() >= hi.y.raw() - Fx::ONE.raw() / 8
        && flat.len().raw() <= reach.raw()
}

/// **The middle of the cairn's foot**, on the ledge's top, map metres.
pub fn cairn() -> V3 {
    let (lo, hi) = CAIRN[0];
    let c = Solid::cm(lo, hi, Material::Rock);
    V3::new(
        Fx::from_raw((c.min.x.raw() + c.max.x.raw()) / 2),
        c.min.y,
        Fx::from_raw((c.min.z.raw() + c.max.z.raw()) / 2),
    )
}

/// **Put the top on the plan**: one call from `super::plan`.
pub fn put(plan: &mut Plan) {
    plan.extras.extend(solids());
}
