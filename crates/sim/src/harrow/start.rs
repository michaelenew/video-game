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

/// **A Recruit in Harrowgate exactly as the summit's X leaves it**: the wreck
/// loot kept, class Recruit, the first hunt laid, the plate not held, on the
/// road in.
pub fn recruit_camp_start() -> Start {
    let mut w = summit().world();
    w.advance([
        Input::default().travelling(Travel::arena(ArenaId::YARD)),
        Input::default(),
    ]);
    Camp::arrival(&w, &[]).expect("the summit's travel leaves a camp start")
}

/// **The Recruit holding the plate, on the mark of `class`'s hunter**,
/// grounded: one `Travel::TAKE` advances to that class. `class` must be one
/// of `class::MOVERS`. (A reload of it is bare-handed: the wreck loot is not
/// saved.)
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
