//! **The relief party's camp at the top of the climb** (the class choice:
//! `docs/world/first-hour/plan.md` step 3, `docs/world/intro/script.md` scene
//! 4): a captain in the player's way from where the climb comes out, and five
//! hunters in a half circle round a fire behind him, one a class, facing him.
//! A Novice who walks up to a hunter hears their line and may take their class
//! there and nowhere else (`World::at_hunter`).
//!
//! **Every mark is in this file** ([`CAPTAIN`], [`HUNTERS`], [`FIRE`]): map
//! centimetres `(x, z)`, a facing and a radius to walk up to. The Underfall
//! lead's real camp replaces these numbers and nothing else moves. The people are
//! pictures (`game::camp`): not fighters, not seats, nothing in the world,
//! nothing to bump into or hit. Who has been heard and what has been asked is
//! a memory, so it is `sim::wreck::Camp`'s.

use super::bowl;
use crate::arena::cm;
use crate::class::{Class, MOVERS};
use crate::fixed::Fx;
use crate::input::Travel;
use crate::math::V3;
use crate::state::World;

/// **The word after a class choice at the summit**, shared by the playable
/// game and the first hour's walk observer. It only exists on the frame the
/// world accepted the Recruit's advancement; failed or out of place words
/// leave no route to Harrowgate.
pub fn after_choice(before: &World, after: &World) -> Option<Travel> {
    (super::is(before.arena)
        && super::is(after.arena)
        && before.players[0].class == Class::Recruit
        && before.may_advance(0, after.players[0].class)
        && after.players[0].kit.is_graduated()
        && MOVERS.contains(&after.players[0].class))
    .then_some(Travel::arena(crate::arena::ArenaId::YARD))
}

/// Where somebody stands: **map centimetres `(x, z)`**, the way they face in
/// degrees from `+x` toward `+z`, and how near to walk up to them, in
/// centimetres.
pub struct Mark {
    pub at: (i32, i32),
    pub facing: i32,
    pub radius: i32,
}

/// One of the five: the class, where they stand, and what they say of it.
pub struct Hunter {
    pub class: Class,
    /// Where to stand to hear them and choose: the mark and its radius. **Not
    /// where they stand**, [`Hunter::body`] is -- 1.5 m to the side of it, so
    /// that a recruit who has walked up to the mark has the hunter beside them
    /// and never behind their own back (`mark.facing` is the body's: toward the
    /// captain).
    pub mark: Mark,
    /// Where the person is, map centimetres `(x, z)`.
    pub body: (i32, i32),
    pub says: &'static str,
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

/// The five, 6.5 m round the fire and 5 m apart, in `class::MOVERS` order.
pub const HUNTERS: [Hunter; 5] = [
    Hunter {
        class: Class::Champion,
        mark: Mark {
            at: (-5425, 58463),
            facing: -58,
            radius: 240,
        },
        body: (-5562, 58402),
        says: "Sword, hammer and spear. I meet a blow and hit back harder.",
    },
    Hunter {
        class: Class::ShadowReaver,
        mark: Mark {
            at: (-5918, 58528),
            facing: -43,
            radius: 240,
        },
        body: (-6031, 58429),
        says: "A second body, my shadow. I send it out and dash to it.",
    },
    Hunter {
        class: Class::Elementalist,
        mark: Mark {
            at: (-6313, 58225),
            facing: -24,
            radius: 240,
        },
        body: (-6388, 58095),
        says: "I raise stones, then work them with fire and wind.",
    },
    Hunter {
        class: Class::BloodMage,
        mark: Mark {
            at: (-6378, 57732),
            facing: -5,
            radius: 240,
        },
        body: (-6407, 57585),
        says: "I cut to bleed them, and blink to the blood I spill.",
    },
    Hunter {
        class: Class::DualMage,
        mark: Mark {
            at: (-6075, 57337),
            facing: 14,
            radius: 240,
        },
        body: (-6060, 57188),
        says: "Light and dark, aimed at myself. I dodge my own spells onto them.",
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
pub const LINES: [Line; 7] = [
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
        from: 770,
        who: CAPTAIN_NAME,
        says: "You got yourself out of there. You've earned a hunter's kit.",
    },
    Line {
        from: 1000,
        who: CAPTAIN_NAME,
        says: "Two days to Harrowgate. You're coming with us.",
    },
    Line {
        from: 1190,
        who: CAPTAIN_NAME,
        says: "Pick a hunter. They'll fit you out before we go.",
    },
];

/// The frame after the hail when the exchange ends.
pub const DONE: u32 = 1450;

/// What he says when the choice is made, and for how long.
pub const AFTER: &str = "Good. We move before dark.";
pub const AFTER_FRAMES: u32 = 240;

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

/// **Whose ground is this** (map metres, a body's feet): the nearest hunter
/// whose radius it is in, up in the bowl (the pit under the camp is not it).
pub fn hunter_at(feet: V3) -> Option<Class> {
    if feet.y < cm(bowl::ABOVE) {
        return None;
    }
    HUNTERS
        .iter()
        .filter(|h| within(feet, &h.mark))
        .min_by_key(|h| gap(feet, h.mark.at).raw())
        .map(|h| h.class)
}
