//! **The cart's shape**: Look's sizes (`docs/world/intro/staging.md` section
//! 3), in the cart's own frame -- `x` forward, `y` up, `z` to its side, the
//! origin on the ground under its middle. Read by the simulation for where it
//! is solid and by the renderer for where its parts are drawn. Level data,
//! as an arena's table of boxes is: nothing here is a feel number, those are
//! the Oven's (`Scalar::Cart*`).

use crate::fixed::Fx;
use crate::math::V3;

const fn dm(v: i32) -> Fx {
    Fx::ratio(v, 10)
}

const fn p(x: i32, y: i32, z: i32) -> V3 {
    V3::new(dm(x), dm(y), dm(z))
}

/// Half the deck's length and width, and its top above the cart's origin.
pub const DECK_HALF: Fx = dm(65);
pub const DECK_HALF_WIDE: Fx = dm(25);
pub const DECK: Fx = dm(15);

/// Where the hauling lines are made fast: between the noses of the skids.
pub const NOSE: V3 = p(82, 4, 0);

/// Where the ground is asked, under each end of each skid.
pub const SKID_HALF: Fx = dm(70);
pub const SKID_SIDE: Fx = dm(20);
/// How far over the last frame's lie a skid end looks down from for its
/// ground, so that it finds a floor it is about to climb on to.
pub const SKID_LOOK: Fx = dm(10);

/// How far over a point it is put at its floor is looked for from.
pub const PUT_LOOK: Fx = dm(40);

/// The mast's foot, how thick it is and how high it stands over the deck.
pub const MAST: V3 = p(-15, 15, 0);
pub const MAST_WIDE: Fx = dm(6);
pub const MAST_HIGH: Fx = dm(96);

/// The two harpoon engines' bases, how wide, and how high each stands shut
/// and open over the deck.
pub const ENGINES: [V3; 2] = [p(46, 15, -13), p(46, 15, 13)];
pub const ENGINE_WIDE: Fx = dm(10);
pub const ENGINE_SHUT: Fx = dm(7);
pub const ENGINE_OPEN: Fx = dm(16);

/// An iron striking this near the deck has struck the cart.
pub const IRON_SKIN: Fx = dm(3);

/// The pivot of each engine once it stands open: what its line pulls on, and
/// what an iron is aimed from. The muzzle is [`MUZZLE`] ahead of it along the
/// way the engine points.
pub const PIVOTS: [V3; 2] = [p(46, 30, -13), p(46, 30, 13)];
pub const MUZZLE: Fx = dm(18);

/// Where a taut line rides over the prow once the bank gives way.
pub const fn fairlead(side: usize) -> V3 {
    V3::new(NOSE.x, dm(20), PIVOTS[side].z)
}

/// The two drums of line: where they stand, how wide, how high.
pub const DRUMS: [V3; 2] = [p(16, 15, -14), p(16, 15, 14)];
/// Narrow enough that a body passes between the two at any heading.
pub const DRUM_WIDE: Fx = dm(9);
pub const DRUM_HIGH: Fx = dm(14);

/// The ends of the deck asked about when the way is blocked: ahead and
/// astern, across the cart.
pub const PROW: [V3; 3] = [p(82, 0, 0), p(65, 0, -25), p(65, 0, 25)];
pub const STERN: [V3; 3] = [p(-70, 0, 0), p(-65, 0, -25), p(-65, 0, 25)];

/// Points along the two sides of the deck, asked about as the ends are when
/// it is dragged or swung that way.
pub const SIDES: [V3; 8] = [
    p(-48, 0, -25),
    p(-16, 0, -25),
    p(16, 0, -25),
    p(48, 0, -25),
    p(-48, 0, 25),
    p(-16, 0, 25),
    p(16, 0, 25),
    p(48, 0, 25),
];

/// Where each seat stands beside a cart that has been put back.
pub const fn beside(seat: usize) -> V3 {
    p(20 * seat as i32, 0, -90)
}

/// **Where each seat's body is lashed**, `(x, z)` on the deck, round the mast.
pub const LASH: [(Fx, Fx); crate::state::MAX_PLAYERS] = [
    (dm(-22), dm(10)),
    (dm(-6), dm(-8)),
    (dm(-13), dm(12)),
    (dm(-14), dm(-12)),
    (dm(-23), dm(-9)),
    (dm(-5), dm(7)),
    (dm(-3), dm(0)),
    (dm(-27), dm(-1)),
];
