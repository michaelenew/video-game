//! **The Underfall's own map** (`sim::underfall`, the engine's stub, and
//! `sim::atlas::of`): a second atlas beside the valley's, chosen by arena id.
//! What it promises is that the stub composes and can be stood on and walked
//! over, and that nothing about the valley moved: every other arena still
//! asks the valley's atlas.

use sim::arena::{ArenaId, COUNT};
use sim::atlas;
use sim::valley;
use sim::{Class, Fx, Input, V3, World};

const CLASSES: [Class; 2] = [Class::Champion, Class::Elementalist];

fn on_underfall() -> World {
    World::arrive(
        CLASSES,
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn walk(w: &mut World, to: (i32, i32), jump: bool, frames: u32) {
    let to = (Fx::ratio(to.0, 100), Fx::ratio(to.1, 100));
    for f in 0..frames {
        let (dx, dz) = (to.0.sub(w.players[0].pos.x), to.1.sub(w.players[0].pos.z));
        if sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() < Fx::ratio(3, 2).raw() {
            return;
        }
        let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
        // A jump is a press, then a release.
        let keys = if jump && f % 40 < 12 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, aim, -1500), Input::new(0)]);
    }
}

#[test]
fn the_stub_composes_as_a_map_of_one_place() {
    let a = atlas::of(ArenaId::UNDERFALL);
    assert_eq!(a.places.len(), 1, "one place");
    assert!(a.doors.is_empty(), "no seams, no doors");
    assert_eq!(a.solids.len(), ArenaId::UNDERFALL.get().solids.len());
    assert!(a.placed(ArenaId::UNDERFALL).is_some());
    assert!(
        a.placed(valley::START).is_none(),
        "the valley is not on this map"
    );
    assert!(a.land.is_some(), "with land to draw");
    assert!(!std::ptr::eq(a, atlas::valley()), "a second atlas");
    assert!(std::ptr::eq(a, atlas::underfall()), "and one only");
}

#[test]
fn the_valley_is_every_other_places_map() {
    let mut n = 0;
    for i in 0..COUNT as u8 {
        let id = ArenaId(i);
        if sim::underfall::is(id) {
            assert!(std::ptr::eq(atlas::of(id), atlas::underfall()));
        } else {
            assert!(std::ptr::eq(atlas::of(id), atlas::valley()), "{id:?}");
            n += 1;
        }
    }
    for p in valley::all() {
        assert!(!sim::underfall::is(p.arena), "the valley's places only");
        assert!(std::ptr::eq(atlas::of(p.arena), atlas::valley()));
        assert!(
            atlas::of(p.arena).placed(p.arena).is_some(),
            "{:?}",
            p.arena
        );
    }
    assert!(n > 40);
}

#[test]
fn a_fighter_stands_on_the_stub_and_walks_it() {
    let mut w = on_underfall();
    assert!(w.valley.on, "on a map");
    assert_eq!(w.map_origin(), V3::ZERO);
    for _ in 0..30 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let p = &w.players[0];
    assert!(p.pos.y.raw().abs() < Fx::ratio(1, 10).raw(), "on the floor");
    assert_eq!(w.place_of(0).map(|(id, _)| id), Some(ArenaId::UNDERFALL));

    // Across the floor to the middle, round the boxes.
    walk(&mut w, (0, 0), false, 600);
    let at = w.players[0].pos;
    assert!(
        at.x.raw().abs() < Fx::ratio(3, 1).raw(),
        "walked to the middle: {at:?}"
    );
    assert!(at.y.raw().abs() < Fx::ratio(1, 10).raw());

    // Up the step and onto the lip, two metres over the floor.
    walk(&mut w, (5200, 0), true, 900);
    for _ in 0..90 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let at = w.players[0].pos;
    assert!(at.x.to_f32_for_render() > 44.0, "on the lip: {at:?}");
    assert!(
        (at.y.to_f32_for_render() - 2.0).abs() < 0.1,
        "two metres up: {at:?}"
    );
}
