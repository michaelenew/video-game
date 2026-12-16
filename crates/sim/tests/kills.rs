//! A kill leaves one part where the body fell (`keep::World::mourn`), the
//! floor gives up the oldest dropped part and never the wreck's gear, every
//! species has a part, and a walk with a drop replays bit for bit.

use sim::class::Class;
use sim::critter::MAX_CRITTERS;
use sim::fixed::Fx;
use sim::input::Input;
use sim::keep::{self, Item, LOOSE};
use sim::math::V3;
use sim::salvage::{Armour, Piece, Weapon};
use sim::species::{self, SpeciesId};
use sim::state::World;
use sim::valley::{self, ranges};

fn range_of(s: SpeciesId) -> World {
    let r = ranges::RANGES.iter().find(|r| r.species == s).unwrap();
    World::arrive(
        [Class::Champion],
        valley::Journey::default(),
        r.arena,
        Some(0),
        1,
    )
}

/// Stand seat 0 five metres from `at`: a kill is left only where somebody
/// is near enough to see it.
fn stand_near(w: &mut World, at: V3) {
    w.players[0].pos = V3::new(at.x.add(Fx::from_int(5)), at.y, at.z);
    w.players[0].vel = V3::ZERO;
}

fn idle() -> [Input; 1] {
    [Input::new(0)]
}

fn parts(w: &World) -> Vec<(SpeciesId, V3)> {
    w.loose
        .iter()
        .flatten()
        .filter_map(|l| match l.item {
            Item::Trophy(_, s) => Some((s, l.at)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_kill_lays_its_part_where_the_body_fell() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.loose = [None; LOOSE];
    w.advance(idle());
    let at = w.monsters[0].unwrap().pos;
    stand_near(&mut w, at);
    w.advance(idle());
    assert!(parts(&w).is_empty(), "nothing has died yet");
    w.monsters[0].as_mut().unwrap().health = 0;
    w.advance(idle());
    let want = Item::Trophy(keep::part_of(SpeciesId::MANTIS), SpeciesId::MANTIS);
    let l = w
        .loose
        .iter()
        .flatten()
        .find(|l| l.item == want)
        .expect("the Mantis left its part");
    assert!(l.at.x.sub(at.x).abs().raw() < Fx::from_int(2).raw());
    assert!(l.at.z.sub(at.z).abs().raw() < Fx::from_int(2).raw());
    // Only once.
    let n = parts(&w).len();
    for _ in 0..30 {
        w.advance(idle());
    }
    assert_eq!(parts(&w).len(), n, "a body that stays dead leaves one part");
}

#[test]
fn a_small_body_killed_leaves_its_part_too() {
    let mut w = range_of(SpeciesId::GNAWERS);
    w.loose = [None; LOOSE];
    w.advance(idle());
    let i = (0..MAX_CRITTERS)
        .find(|i| w.critters.all[*i].alive())
        .expect("a live gnawer");
    let at = w.critters.all[i].pos;
    stand_near(&mut w, at);
    w.advance(idle());
    let (mut pack, mut critters) = (w.pack.unwrap(), w.critters);
    sim::pack::killed(&mut pack, &mut critters, i);
    w.pack = Some(pack);
    w.critters = critters;
    w.advance(idle());
    let got = parts(&w);
    assert_eq!(got.len(), 1, "one part for one kill: {got:?}");
    assert_eq!(got[0].0, w.critters.species);
    assert!(got[0].1.x.sub(at.x).abs().raw() < Fx::from_int(3).raw());
}

#[test]
fn nobody_there_to_see_it_nothing_is_left() {
    // The Mantis's death wins its hunt, and the hunt's own trophies come
    // either way; the kill's part is the one more that a standing witness earns.
    let count = |standing: bool| {
        let mut w = range_of(SpeciesId::MANTIS);
        w.loose = [None; LOOSE];
        w.advance(idle());
        let at = w.monsters[0].unwrap().pos;
        stand_near(&mut w, at);
        w.advance(idle());
        if !standing {
            w.players[0].health = 0;
        }
        w.monsters[0].as_mut().unwrap().health = 0;
        w.advance(idle());
        parts(&w).len()
    };
    assert_eq!(count(true), count(false) + 1);
}

#[test]
fn a_full_floor_gives_up_the_oldest_dropped_part_and_never_gear() {
    let mut w = World::new();
    let gear = [
        Piece::Weapon(Weapon::Spear),
        Piece::Weapon(Weapon::Maul),
        Piece::Armour(Armour::Jerkin),
        Piece::Salve,
    ];
    for p in gear {
        assert!(w.lay(Item::Gear(p), V3::ZERO));
    }
    // Four dropped parts, each a frame apart; the first laid is the oldest
    // wherever it lies.
    let kinds = [
        SpeciesId::GNAWERS,
        SpeciesId::HORNBACK,
        SpeciesId::MANTIS,
        SpeciesId::GALEWING,
    ];
    for (k, s) in kinds.into_iter().enumerate() {
        w.frame = 100 + k as u32;
        assert!(w.lay_dropped(Item::Trophy(keep::part_of(s), s), V3::ZERO));
    }
    // Free the middle slot of the parts so that slot order is not age order.
    let slot = w.loose.iter().position(|l| matches!(l, Some(l) if l.item == Item::Trophy(keep::part_of(SpeciesId::HORNBACK), SpeciesId::HORNBACK))).unwrap();
    w.loose[slot] = None;
    w.frame = 200;
    assert!(w.lay_dropped(
        Item::Trophy(keep::part_of(SpeciesId::PAIR), SpeciesId::PAIR),
        V3::ZERO
    ));
    assert!(w.lay_dropped(
        Item::Trophy(keep::part_of(SpeciesId::SANDMAW), SpeciesId::SANDMAW),
        V3::ZERO
    ));
    // The floor was full: the Gnawers' part, the oldest, went.
    let held: Vec<SpeciesId> = parts(&w).into_iter().map(|p| p.0).collect();
    assert!(!held.contains(&SpeciesId::GNAWERS), "{held:?}");
    assert!(held.contains(&SpeciesId::MANTIS) && held.contains(&SpeciesId::GALEWING));
    for p in gear {
        assert!(w.loose.iter().flatten().any(|l| l.item == Item::Gear(p)));
    }
}

#[test]
fn a_floor_of_gear_alone_skips_the_drop() {
    let mut w = World::new();
    let piece = Piece::Weapon(Weapon::Spear);
    for _ in 0..LOOSE {
        assert!(w.lay(Item::Gear(piece), V3::ZERO));
    }
    let before = w.loose;
    assert!(!w.lay_dropped(
        Item::Trophy(keep::part_of(SpeciesId::MANTIS), SpeciesId::MANTIS),
        V3::ZERO
    ));
    assert_eq!(w.loose, before);
}

#[test]
fn every_species_has_a_part() {
    assert_eq!(keep::PART.len(), species::COUNT);
    for s in species::all() {
        // Each is a kind the morph understands (it has a virtue).
        let _ = sim::appetite::virtue_of(keep::part_of(s.id));
    }
}

#[test]
fn a_walk_with_a_drop_replays_bit_for_bit() {
    let run = || {
        let mut w = range_of(SpeciesId::MANTIS);
        for f in 0..120 {
            if f == 20 {
                let at = w.monsters[0].unwrap().pos;
                stand_near(&mut w, at);
            }
            if f == 40 {
                w.monsters[0].as_mut().unwrap().health = 0;
            }
            w.advance(idle());
        }
        (w.checksum(), w.loose, w.living)
    };
    let (a, b) = (run(), run());
    assert_eq!(a, b);
    assert!(a.1.iter().flatten().count() > 0);
}
