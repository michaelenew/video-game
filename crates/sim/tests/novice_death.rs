//! A Novice who dies wakes as a Novice (`crate::salvage`, `Carry::kept_through_death`).
//! What it keeps: the weapon in hand and the armour on (the same pieces, with
//! their wear so far) and the salves in the bag. Its moments -- the dodge's
//! edge, the bare hands' rest, the mail's wait -- start again. A seat that is
//! not a Novice stays [`Carry::NONE`] through a death.

use sim::arena::ArenaId;
use sim::input::Travel;
use sim::keep::Item;
use sim::replay::Start;
use sim::salvage::{Armour, Carry, Piece, Weapon};
use sim::species::SpeciesId;
use sim::state::{MAX_PLAYERS, World};
use sim::tuning as t;
use sim::{Class, Input};

fn ask(travel: Travel) -> [Input; 2] {
    [Input::default().travelling(travel), Input::default()]
}

fn idle() -> [Input; 2] {
    [Input::default(); 2]
}

fn underfall() -> World {
    Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world()
}

/// Every piece of the wreck still lying, with where it lies.
fn lying(w: &World) -> Vec<(Piece, sim::V3)> {
    w.loose
        .iter()
        .flatten()
        .filter_map(|l| match l.item {
            Item::Gear(p) => Some((p, l.at)),
            _ => None,
        })
        .collect()
}

/// Walk seat 0 onto the first lying piece matching `want` and ask for a take.
fn take_first(w: &mut World, want: impl Fn(Piece) -> bool) {
    let (_, at) = lying(w)
        .into_iter()
        .find(|(p, _)| want(*p))
        .expect("the wreck holds such a piece");
    w.players[0].pos = at;
    w.advance(ask(Travel::TAKE));
    w.advance(idle());
}

#[test]
fn a_novice_who_dies_wakes_a_novice_with_its_gear_and_salves() {
    let mut w = underfall();
    w.advance(ask(Travel::NOVICE));
    assert_eq!(w.players[0].class, sim::Class::Recruit);

    // A spear in hand, a jerkin on, and two salves in the bag.
    take_first(&mut w, |p| p == Piece::Weapon(Weapon::Spear));
    take_first(&mut w, |p| p == Piece::Armour(Armour::Jerkin));
    take_first(&mut w, |p| p == Piece::Salve);
    let k = w.players[0].kit;
    assert_eq!(k.weapon(), Some(Weapon::Spear));
    assert_eq!(k.armour(), Some(Armour::Jerkin));
    assert_eq!(k.salves(), 1);

    // Some wear on the gear, so the kept pieces are visibly the same ones.
    w.players[0].kit.landed_blow();
    w.players[0].kit.turn(10);
    let before = w.players[0].kit;

    // Die, and wake.
    w.players[0].health = 0;
    for _ in 0..120 {
        w.advance(idle());
    }

    let after = w.players[0].kit;
    assert_ne!(after, Carry::NONE, "a Novice who dies is still a Novice");
    assert_eq!(w.players[0].class, sim::Class::Recruit);
    assert_eq!(
        after.weapon(),
        Some(Weapon::Spear),
        "the weapon in hand is kept"
    );
    assert_eq!(
        after.armour(),
        Some(Armour::Jerkin),
        "the armour on is kept"
    );
    assert_eq!(after.salves(), 1, "the salves in the bag are kept");
    assert_eq!(after.landed(), before.landed(), "the weapon keeps its wear");
    assert_eq!(after.turned(), before.turned(), "the armour keeps its wear");
    assert_eq!(after, before.kept_through_death(), "and nothing else");

    // Taking works again: a salve lying in the wreck goes into the bag.
    assert!(lying(&w).iter().any(|(p, _)| *p == Piece::Salve));
    take_first(&mut w, |p| p == Piece::Salve);
    assert_eq!(
        w.players[0].kit.salves(),
        (1 + 1).min(t::salvage_salve_carry()),
        "a take after a death is taken"
    );
}

#[test]
fn a_seat_that_is_not_a_novice_stays_without_a_kit_through_a_death() {
    let mut w = underfall();
    w.players[0].health = 0;
    for _ in 0..120 {
        w.advance(idle());
    }
    assert_eq!(w.players[0].kit, Carry::NONE);
}

/// **A Novice's kit is kept through a restart and a valley word**, as the
/// morph is (`aa9d6e8f`): the same weapon in hand, armour on and salves in the
/// bag, with the moments of the fight started again. The Valley word moves a
/// seat only where the valley has a Hearth to walk to (the Underfall does
/// not), so the kit there is given by hand, and the Underfall's wreck is what
/// a restart there is checked against.
#[test]
fn a_novice_keeps_its_kit_through_a_restart_and_a_valley_word() {
    for (place, travel) in [
        (ArenaId::UNDERFALL, Travel::RESTART),
        (ArenaId::UNDERFALL, Travel::VALLEY),
        (ArenaId::HEARTH, Travel::RESTART),
        (ArenaId::HEARTH, Travel::VALLEY),
    ] {
        let mut w = Start {
            classes: [Class::Champion; MAX_PLAYERS],
            hunt: None,
            arena: Some(place),
            temper: 0,
            seats: 1,
            draft: false,
            dev: false,
            scene: None,
        }
        .tidied()
        .world();
        w.advance(ask(Travel::NOVICE));
        if place == ArenaId::UNDERFALL {
            take_first(&mut w, |p| p == Piece::Weapon(Weapon::Spear));
            take_first(&mut w, |p| p == Piece::Armour(Armour::Jerkin));
            take_first(&mut w, |p| p == Piece::Salve);
        } else {
            let k = &mut w.players[0].kit;
            k.take(Piece::Weapon(Weapon::Spear)).unwrap();
            k.take(Piece::Armour(Armour::Jerkin)).unwrap();
            k.take(Piece::Salve).unwrap();
        }
        w.players[0].kit.landed_blow();
        w.players[0].kit.turn(10);
        let before = w.players[0].kit;

        w.advance(ask(travel));
        w.advance(idle());

        let after = w.players[0].kit;
        let at = format!("{place:?} {travel:?}");
        assert_eq!(
            w.players[0].class,
            sim::Class::Recruit,
            "{at}: still a Novice"
        );
        assert_eq!(after.weapon(), Some(Weapon::Spear), "{at}");
        assert_eq!(after.armour(), Some(Armour::Jerkin), "{at}");
        assert_eq!(after.salves(), 1, "{at}");
        assert_eq!(after, before.kept_through_death(), "{at}");
    }
}

/// **The kit and the morph through a hunt and a course, and back again**: a
/// Hunt and an Arena (a jump course) keep the seat's kit and morph as a
/// restart does, and a Valley word from either keeps them too. A versus
/// match keeps neither -- a Novice's kit turns a blow and a morph lends a
/// virtue, and a versus match must be exactly what it was (`travelled`).
#[test]
fn a_novice_keeps_its_kit_and_morph_through_a_hunt_and_a_course() {
    let mut w = underfall();
    w.advance(ask(Travel::NOVICE));
    take_first(&mut w, |p| p == Piece::Weapon(Weapon::Spear));
    take_first(&mut w, |p| p == Piece::Armour(Armour::Jerkin));
    take_first(&mut w, |p| p == Piece::Salve);
    w.players[0].kit.landed_blow();
    w.players[0].kit.turn(10);
    w.wake_morph(0);
    w.morphs[0].meals = 2;
    let kit = w.players[0].kit;
    let morph = w.morphs[0];

    let course = sim::course::all().next().expect("a course").arena;
    let stage = sim::versus::STAGES[0].arena;
    let hunt = SpeciesId::HORNBACK;
    let kept = |w: &World, at: &str| {
        assert_eq!(w.players[0].kit, kit.kept_through_death(), "{at}: kit");
        assert_eq!(w.morphs[0], morph, "{at}: morph");
    };

    for (at, travel) in [
        ("hunt", Travel::hunt(hunt)),
        ("course", Travel::arena(course)),
    ] {
        let mut out = w.clone();
        out.advance(ask(travel));
        kept(&out, at);
        // And back to the valley from there, keeping both.
        out.advance(ask(Travel::VALLEY));
        out.advance(idle());
        kept(&out, &format!("{at} then valley"));
    }

    // Versus, and a versus stage reached as an arena: neither carries them.
    for (at, travel) in [
        ("versus", Travel::VERSUS),
        ("versus stage", Travel::arena(stage)),
    ] {
        let mut out = w.clone();
        out.advance(ask(travel));
        out.advance(idle());
        let at = at.to_string();
        assert_eq!(out.players[0].kit, Carry::NONE, "{at}: no kit in a match");
        assert!(!out.morphs[0].has, "{at}: no morph in a match");
    }
}

/// **A Novice's kit through a restart in a hunt or an arena** (the last
/// branch of `World::restarted`): the same kit, and the morph, as the valley
/// keeps them. A hunt in the Underfall, a hunt in its own place, and a
/// creature in the Hearth are each restarted from the top.
#[test]
fn a_novice_keeps_its_kit_and_morph_through_a_restart_in_a_hunt_or_an_arena() {
    for (at, hunt, arena) in [
        ("hunt", Some(SpeciesId::HORNBACK), None),
        (
            "hunt in the Underfall",
            Some(SpeciesId::HORNBACK),
            Some(ArenaId::UNDERFALL),
        ),
        ("arena", None, Some(ArenaId::UNDERFALL)),
    ] {
        let mut w = Start {
            classes: [Class::Champion; MAX_PLAYERS],
            hunt,
            arena,
            temper: 0,
            seats: 1,
            draft: false,
            dev: false,
            scene: None,
        }
        .tidied()
        .world();
        w.advance(ask(Travel::NOVICE));
        let k = &mut w.players[0].kit;
        k.take(Piece::Weapon(Weapon::Spear)).unwrap();
        k.take(Piece::Armour(Armour::Jerkin)).unwrap();
        k.take(Piece::Salve).unwrap();
        w.players[0].kit.landed_blow();
        w.players[0].kit.turn(10);
        w.wake_morph(0);
        w.morphs[0].meals = 2;
        let before = w.players[0].kit;
        let morph = w.morphs[0];

        w.advance(ask(Travel::RESTART));
        w.advance(idle());

        let after = w.players[0].kit;
        assert_eq!(
            w.players[0].class,
            sim::Class::Recruit,
            "{at}: still a Novice"
        );
        assert_eq!(after.weapon(), Some(Weapon::Spear), "{at}");
        assert_eq!(after.armour(), Some(Armour::Jerkin), "{at}");
        assert_eq!(after.salves(), 1, "{at}");
        assert_eq!(after, before.kept_through_death(), "{at}");
        assert_eq!(w.morphs[0].meals, morph.meals, "{at}: the morph is kept");
        assert!(w.morphs[0].has, "{at}: the morph is kept");
    }
}

/// **Winning keeps the kit too** (two blind walks, 2026-12-23): the
/// Brackenmaw beaten, "the hunt is won", and the Novice who won it was left
/// with nothing and told it had a class.
#[test]
fn a_novice_who_wins_the_hunt_keeps_its_kit() {
    let mut w = underfall();
    w.advance(ask(Travel::NOVICE));
    take_first(&mut w, |p| p == Piece::Weapon(Weapon::Spear));
    take_first(&mut w, |p| p == Piece::Armour(Armour::Jerkin));
    take_first(&mut w, |p| p == Piece::Salve);
    w.players[0].kit.landed_blow();
    w.players[0].kit.turn(10);

    // Stand beside the hunter until it wakes: then the shore is a hunt.
    for _ in 0..600 {
        if w.hunting() {
            break;
        }
        let m = w.monsters[0].expect("the hunter is stocked");
        let near = m.pos.x.add(sim::fixed::Fx::from_int(4));
        w.players[0].pos = sim::V3::new(near, m.pos.y, m.pos.z);
        w.players[0].health = 400;
        w.advance(idle());
    }
    assert!(w.hunting(), "the hunter woke");
    let before = w.players[0].kit;
    let mut won = false;
    for _ in 0..1200 {
        // It is won when the hunter is down and no small body stands.
        if !won {
            w.players[0].health = 400;
            for m in w.monsters.iter_mut().flatten() {
                m.health = 0;
            }
            for c in w.critters.iter_mut() {
                c.health = 0;
            }
        }
        won |= w.hunt_won().is_some();
        w.advance(idle());
        if won && matches!(w.phase, sim::state::Phase::Fighting) {
            break;
        }
    }
    assert!(won, "the hunt was won");
    assert!(
        w.monsters.iter().all(Option::is_none),
        "and the place quiet"
    );
    assert_eq!(w.players[0].health, w.players[0].full_health(), "rested");

    let after = w.players[0].kit;
    assert_eq!(
        w.players[0].class,
        sim::Class::Recruit,
        "still a Novice, not a class"
    );
    assert_eq!(after.weapon(), before.weapon());
    assert_eq!(after.armour(), before.armour());
    assert_eq!(after.salves(), before.salves());
    assert_eq!(after.landed(), before.landed(), "the same worn spear");
    assert_eq!(after.turned(), before.turned(), "the same worn jerkin");
}

/// And a fall on a jump course puts a Novice back with what it carried.
#[test]
fn a_novice_who_falls_on_a_course_keeps_its_kit() {
    let mut w = underfall();
    w.advance(ask(Travel::NOVICE));
    take_first(&mut w, |p| p == Piece::Weapon(Weapon::Spear));
    let course = sim::arena::all()
        .find(|a| sim::course::of(a.id).is_some())
        .expect("a course");
    w.advance(ask(Travel::arena(course.id)));
    w.advance(idle());
    assert_eq!(w.arena, course.id);
    let stood = w.players[0].pos;
    w.players[0].pos.y = sim::fixed::Fx::from_int(-200);
    for _ in 0..5 {
        w.advance(idle());
    }
    let back = w.players[0].pos.y.sub(stood.y).abs();
    assert!(back < sim::fixed::Fx::from_int(5), "put back on the course");
    assert_eq!(w.players[0].kit.weapon(), Some(Weapon::Spear));
}
