//! **Starts for tools that play the camp** (the Evidence lead's): a Recruit in
//! Harrowgate, with or without the plate, built the way the summit's X and the
//! first hunt build one, and loaded through `Start::world` like any other
//! start (`replay::Camp`).

use crate::{
    Class, Input,
    arena::ArenaId,
    breed::world::FirstHunt,
    input::Travel,
    replay::{Camp, Scene, Start},
    salvage::{Piece, Weapon},
    state::MAX_PLAYERS,
};

fn summit() -> Start {
    let mut classes = [Class::Champion; MAX_PLAYERS];
    classes[0] = Class::Recruit;
    Start {
        classes,
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
}

/// **A Recruit in Harrowgate as the wreck leaves one**: holding the guard's
/// spear (the wreck's standard loot), class Recruit, the first hunt laid, the
/// plate not held, on the road in. The kit is saved with the camp
/// (`Camp::kit`), so a reload holds the spear too.
pub fn recruit_camp_start() -> Start {
    recruit_camp_with(Some(Piece::Weapon(Weapon::Spear)))
}

/// The same start with empty hands, for a test of the unarmed Recruit.
pub fn recruit_camp_start_bare() -> Start {
    recruit_camp_with(None)
}

fn recruit_camp_with(loot: Option<Piece>) -> Start {
    let mut w = summit().world();
    w.advance([
        Input::default().travelling(Travel::arena(ArenaId::YARD)),
        Input::default(),
    ]);
    if let Some(piece) = loot {
        w.players[0].kit.take(piece).expect("a Recruit takes loot");
    }
    Camp::arrival(&w, &[]).expect("the summit's travel leaves a camp start")
}

/// **The Recruit holding the plate, on the mark of `class`'s hunter**,
/// grounded: one `Travel::TAKE` advances to that class. `class` must be one
/// of `class::MOVERS`. Armed like [`recruit_camp_start`].
pub fn recruit_with_plate_start(class: Class) -> Start {
    let mut w = recruit_camp_start().world();
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    let mut start = Camp::arrival(&w, &[]).expect("a Recruit with the plate");
    let Some(Scene::Harrow(camp)) = start.scene else {
        unreachable!("arrival is a camp scene")
    };
    start.scene = Some(Scene::Harrow(
        camp.on_mark_of(class).expect("a class with a camp hunter"),
    ));
    start
}

/// **The Recruit hurt to a quarter, standing by the camp fire**, armed like
/// [`recruit_camp_start`]: what a picture of the fire's rest starts from
/// (`sim::fire`), and a tool's test of it. Stand still for
/// `tuning::rest_dwell` frames and the rest is taken.
pub fn recruit_hurt_by_fire_start() -> Start {
    let mut start = recruit_camp_start();
    let Some(Scene::Harrow(camp)) = start.scene else {
        unreachable!("arrival is a camp scene")
    };
    start.scene = Some(Scene::Harrow(camp.hurt_by_fire()));
    start
}

/// **The Recruit on the east rise, as a first crossing leaves him**: armed
/// like [`recruit_camp_start`], facing west down over the camp. What the
/// camp's opening look (a picture, `docs/world/first-hour/east/`) starts from.
/// [`recruit_camp_start`] itself is the bend, where a reload lands.
pub fn recruit_arrival_start() -> Start {
    let mut start = recruit_camp_start();
    let Some(Scene::Harrow(camp)) = start.scene else {
        unreachable!("arrival is a camp scene")
    };
    start.scene = Some(Scene::Harrow(camp.at_the_rise()));
    start
}
