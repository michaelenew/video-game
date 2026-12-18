//! A `Destination::Grant` -- the `--dev` item panel's word -- is heard only
//! in a developer's world (`World::dev`). In play any peer can send the
//! word, so a plain world must not change at all when it arrives: not the
//! bag, not the checksum. The flag is set as a world is made, is carried
//! through a rebuild, and is never changed by a word or a frame.

use sim::breed::cross::TrophyKind;
use sim::class::Class;
use sim::input::{Input, Travel};
use sim::keep::Item;
use sim::species::SpeciesId;
use sim::state::World;
use sim::valley;

const CLASSES: [Class; 1] = [Class::Champion];

fn feather() -> Item {
    Item::Trophy(TrophyKind::Feather, SpeciesId::MANTIS)
}

fn world(dev: bool) -> World {
    World::arrive(CLASSES, valley::Journey::default(), valley::START, None, 1).developer(dev)
}

/// One frame in which seat zero sends `travel`.
fn sent(mut w: World, travel: Travel) -> World {
    w.advance([Input::new(0).travelling(travel)]);
    w
}

#[test]
fn a_grant_changes_nothing_in_a_plain_world() {
    let plain = sent(world(false), Travel::NONE);
    let forged = sent(world(false), Travel::grant(feather()));
    assert_eq!(forged.picked[0], None, "a plain world handed out a trophy");
    assert_eq!(forged.checksum(), plain.checksum());
    let egg = Item::Egg(SpeciesId::MANTIS);
    let forged = sent(world(false), Travel::grant(egg));
    assert!(!forged.valley.keep.carries_egg(0, SpeciesId::MANTIS));
    assert_eq!(forged.checksum(), plain.checksum());
}

#[test]
fn a_grant_is_given_in_a_dev_world() {
    let w = sent(world(true), Travel::grant(feather()));
    assert_eq!(w.picked[0], Some(feather()));
    let w = sent(world(true), Travel::grant(Item::Egg(SpeciesId::MANTIS)));
    assert!(w.valley.keep.carries_egg(0, SpeciesId::MANTIS));
}

#[test]
fn the_flag_is_hashed_only_when_set() {
    assert_ne!(world(true).checksum(), world(false).checksum());
    assert!(!world(false).dev);
}

#[test]
fn the_flag_survives_a_restart_and_is_not_changed_by_play() {
    let w = sent(world(true), Travel::RESTART);
    assert!(w.dev, "a restart dropped the dev flag");
    let w = sent(w, Travel::grant(feather()));
    assert_eq!(w.picked[0], Some(feather()));
    let w = sent(world(false), Travel::RESTART);
    assert!(!w.dev, "a restart made a play world a dev one");
}
