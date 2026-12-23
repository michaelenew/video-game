//! TRIAL, throwaway: `SalvageClicks` (`crate::salvage`). One test, because
//! the knob is one for the whole process.

use sim::arena::ArenaId;
use sim::input::Travel;
use sim::keep::Item;
use sim::oven::{Scalar, set_scalar};
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::World;
use sim::{Class, Input, valley};

const SWORD_ONLY: u16 = Input::LEFT;
const ALL: u16 = Input::LEFT | Input::RIGHT | Input::MIDDLE;

fn woken() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let wake = Input {
        travel: Travel::NOVICE,
        ..Input::default()
    };
    w.advance([wake, Input::default(), Input::default(), Input::default()]);
    w
}

/// The `(x, z)` of each lying weapon, map metres.
fn weapons(w: &World) -> Vec<(Weapon, i32, i32)> {
    let o = w.map_origin();
    w.loose
        .iter()
        .flatten()
        .filter_map(|l| match l.item {
            Item::Gear(Piece::Weapon(k)) => {
                let at = l.at.add(o);
                Some((
                    k,
                    at.x.to_f32_for_render().round() as i32,
                    at.z.to_f32_for_render().round() as i32,
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_three_modes() {
    // 0, as ever: one click, and a weapon replaces it.
    assert_eq!(sim::tuning::salvage_clicks(), 0);
    let mut c = Carry::novice();
    assert_eq!(c.press(ALL) & ALL, Input::LEFT);
    c.take(Piece::Weapon(Weapon::Spear)).unwrap();
    assert_eq!(c.weapon(), Some(Weapon::Spear));
    assert_eq!(c.press(ALL) & ALL, Input::RIGHT);
    assert!(weapons(&woken()).contains(&(Weapon::Maul, -31, 30)));

    // 1: each click given by its weapon, kept through death.
    set_scalar(Scalar::SalvageClicks, 1);
    let mut c = Carry::novice();
    assert_eq!(c.clicks(), SWORD_ONLY);
    // No bare-hands rest, and nothing on the others.
    for _ in 0..3 {
        assert_eq!(c.press(ALL | Input::SPECIAL | Input::MECHANIC), Input::LEFT);
    }
    assert_eq!(c.take(Piece::Weapon(Weapon::Maul)), Ok(None));
    assert_eq!(c.press(ALL), Input::LEFT | Input::MIDDLE);
    assert_eq!(c.take(Piece::Weapon(Weapon::Spear)), Ok(None));
    assert_eq!(c.press(ALL), ALL);
    assert_eq!(c.weapon(), None);
    assert_eq!(c.landed_blow(), None);
    assert_eq!(c.kept_through_death().clicks(), ALL);
    let w = woken();
    let mut lain = weapons(&w);
    lain.sort_by_key(|&(_, x, z)| (z, x));
    assert_eq!(lain, [(Weapon::Spear, -37, 30), (Weapon::Maul, -24, 77)]);

    // 2: all three from waking, and neither weapon laid.
    set_scalar(Scalar::SalvageClicks, 2);
    assert_eq!(Carry::novice().clicks(), ALL);
    assert_eq!(Carry::novice().press(ALL), ALL);
    assert!(weapons(&woken()).is_empty());

    set_scalar(Scalar::SalvageClicks, 0);
}
