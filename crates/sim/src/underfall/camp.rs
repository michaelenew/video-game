//! **The relief party's camp at the top of the climb** (`docs/world/first-hour/plan.md`
//! step 3, `docs/world/intro/script.md` scene 4): a captain in the player's way
//! from where the climb comes out, and five hunters in a half circle round a
//! fire behind him, one a class, facing him. **Nobody is chosen here**
//! (the owner, 2027-01-02: "the first hunt being how you earn the first class"):
//! the five are a first sight of what a Recruit could become, pictures and
//! nothing else. When the captain has said his say, X within his mark takes
//! the Recruit to Harrowgate as a Recruit ([`crate::wreck::Camp::leave`]); the
//! class is chosen at Harrowgate's camp with the plate
//! (`harrow::camp::HUNTERS`, `World::at_camp_hunter`).
//!
//! **Every mark is in this file** ([`CAPTAIN`], [`HUNTERS`], [`FIRE`]): map
//! centimetres `(x, z)`, a facing and a radius. The Underfall lead's real camp
//! replaces these numbers and nothing else moves. The people are pictures
//! (`game::camp`): not fighters, not seats, nothing in the world, nothing to
//! bump into or hit. Who has been heard is a memory, so it is
//! `sim::wreck::Camp`'s.

use super::bowl;
use crate::arena::cm;
use crate::class::Class;
use crate::fixed::Fx;
use crate::math::V3;

/// Where somebody stands: **map centimetres `(x, z)`**, the way they face in
/// degrees from `+x` toward `+z`, and how near to walk up to them, in
/// centimetres.
pub struct Mark {
    pub at: (i32, i32),
    pub facing: i32,
    pub radius: i32,
}

/// One of the five: the class and where they stand.
pub struct Hunter {
    pub class: Class,
    /// Where a picture of them is placed and which way it faces: the mark.
    /// **Not where they stand**, [`Hunter::body`] is -- 1.5 m to the side of
    /// it (`mark.facing` is the body's: toward the captain). Nothing is done
    /// at a mark: the summit chooses nobody.
    pub mark: Mark,
    /// Where the person is, map centimetres `(x, z)`.
    pub body: (i32, i32),
}

/// The fire the five sit round. **Not at [`bowl::CAMP`]**, 13 m short of it:
/// the summit's great horn stands between the climb-out and that mark, and
/// loose rocks lie round it.
pub const FIRE: (i32, i32) = (-5750, 57900);

/// The captain, 9 m short of the fire on the way from the climb-out, facing
/// back along it. His radius is how near a recruit is hailed from.
pub const CAPTAIN: Mark = Mark {
    at: (-4970, 57450),
    facing: -1,
    radius: 1700,
};

/// How far off what he has begun is still heard, metres.
pub const EARSHOT: i32 = 35;

/// **The breath at the top**: the captain does not hail until the recruit has
/// been out in the open at the summit this many frames (three seconds), **or**
/// has walked up to within [`PAST`] of him, whichever is first -- so the view
/// is the player's before anybody speaks, and a recruit who strides straight
/// at him is not made to stand and wait.
pub const BREATH: u32 = 180;

/// The nearer mark that ends the breath, metres from the captain.
pub const PAST: i32 = 10;

/// The five (pictures), 6.5 m round the fire and 5 m apart, in `class::MOVERS` order.
pub const HUNTERS: [Hunter; 5] = [
    Hunter {
        class: Class::Champion,
        mark: Mark {
            at: (-5425, 58463),
            facing: -58,
            radius: 240,
        },
        body: (-5562, 58402),
    },
    Hunter {
        class: Class::ShadowReaver,
        mark: Mark {
            at: (-5918, 58528),
            facing: -43,
            radius: 240,
        },
        body: (-6031, 58429),
    },
    Hunter {
        class: Class::Elementalist,
        mark: Mark {
            at: (-6313, 58225),
            facing: -24,
            radius: 240,
        },
        body: (-6388, 58095),
    },
    Hunter {
        class: Class::BloodMage,
        mark: Mark {
            at: (-6378, 57732),
            facing: -5,
            radius: 240,
        },
        body: (-6407, 57585),
    },
    Hunter {
        class: Class::DualMage,
        mark: Mark {
            at: (-6075, 57337),
            facing: 14,
            radius: 240,
        },
        body: (-6060, 57188),
    },
];

/// The hunter of a class.
pub fn hunter(class: Class) -> Option<&'static Hunter> {
    HUNTERS.iter().find(|h| h.class == class)
}

/// Who speaks before the choice and after it.
pub const CAPTAIN_NAME: &str = "Relief captain";

/// One line of the exchange, timed from the hail.
pub struct Line {
    pub from: u32,
    pub who: &'static str,
    pub says: &'static str,
}

/// Report the last thing the recruit could see. Nobody here knows if the
/// team will reach Maren in time. The token exchange isn't staged.
pub const LINES: [Line; 5] = [
    Line {
        from: 0,
        who: CAPTAIN_NAME,
        says: "Easy. You climbed up beside the falls?",
    },
    Line {
        from: 180,
        who: CAPTAIN_NAME,
        says: "Where's the rest of your column?",
    },
    Line {
        from: 330,
        who: Class::Recruit.name(),
        says: "Maren was bleeding. I left her on the ledge above the wreck.",
    },
    Line {
        from: 570,
        who: CAPTAIN_NAME,
        says: "Rope crew, down by the falls. Take a litter.",
    },
    Line {
        from: 1000,
        who: CAPTAIN_NAME,
        says: "Two days to Harrowgate. You're coming with us.",
    },
];

/// The frame after the hail when the exchange ends, and X at the captain
/// takes the Recruit to Harrowgate ([`crate::wreck::Camp::leave`]).
pub const DONE: u32 = 1200;

/// What the screen says the key does once he has done: data for the game's
/// prompt, shown when [`crate::wreck::Camp::can_leave`] holds.
pub const LEAVE: &str = "[X] Go with the column";

/// A mark in map metres, on the bowl's floor's datum (flat: the ground under
/// it is the terrain's to say).
pub fn at(mark: (i32, i32)) -> V3 {
    V3::new(cm(mark.0), cm(bowl::DATUM), cm(mark.1))
}

/// Whether a point (map metres) is within a mark's radius, on the flat.
pub fn within(point: V3, mark: &Mark) -> bool {
    gap(point, mark.at) <= cm(mark.radius)
}

/// Flat distance from a point (map metres) to a place (map centimetres).
pub fn gap(point: V3, mark: (i32, i32)) -> Fx {
    let m = at(mark);
    V3::new(point.x.sub(m.x), Fx::ZERO, point.z.sub(m.z)).len()
}
