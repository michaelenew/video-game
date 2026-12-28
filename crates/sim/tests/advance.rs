//! Class advancement (`docs/world/first-hour/class-advancement.md`, commit 3):
//! the table is the only place a class changes by progression.

use sim::advance::{ADVANCES, Where, row};
use sim::class::{KITTED, MOVERS};
use sim::input::Travel;
use sim::replay::Start;
use sim::salvage::Carry;
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::step_up;
use sim::{Class, Fx, Input, V3};

#[test]
fn the_table_is_whole() {
    for a in ADVANCES {
        assert!(KITTED.contains(&a.from) && KITTED.contains(&a.to), "{a:?}");
        assert_ne!(a.from, a.to, "{a:?} goes nowhere");
        assert_eq!(a.at, Where::UnderfallStop);
    }
    for (i, a) in ADVANCES.iter().enumerate() {
        assert!(
            ADVANCES[i + 1..]
                .iter()
                .all(|b| (b.from, b.to) != (a.from, a.to)),
            "{a:?} twice"
        );
    }
    for to in MOVERS {
        assert!(row(Class::Recruit, to).is_some(), "no way to {to:?}");
    }
    // And only those: nothing goes to the Recruit or the Bulwark, and nothing
    // leaves a class that has been advanced already.
    assert_eq!(ADVANCES.len(), MOVERS.len());
    for from in KITTED.into_iter().filter(|c| *c != Class::Recruit) {
        assert!(ADVANCES.iter().all(|a| a.from != from), "{from:?}");
    }
}

fn start() -> World {
    let mut classes = [Class::Champion; MAX_PLAYERS];
    classes[0] = Class::Recruit;
    Start {
        classes,
        hunt: None,
        arena: Some(sim::arena::ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world()
}

fn stand(w: &mut World, map: V3) {
    let at = map.sub(w.map_origin());
    w.players[0].pos = at;
    w.players[0].vel = V3::ZERO;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
}

#[test]
fn an_advance_from_the_wrong_class_or_place_is_refused() {
    let at_the_rock = step_up::rock().add(V3::new(Fx::from_int(-3), Fx::ZERO, Fx::ZERO));
    // Right class, right place: it holds, and does what the row says.
    let mut w = start();
    stand(&mut w, at_the_rock);
    assert!(w.can_advance(0));
    assert!(w.may_advance(0, Class::DualMage));
    assert!(w.advance_class(0, Class::DualMage));
    assert_eq!(w.players[0].class, Class::DualMage);
    assert_eq!(w.players[0].kit, Carry::GRADUATED);
    // Once: no row leaves a mover.
    assert!(!w.can_advance(0));
    assert!(!w.advance_class(0, Class::Champion));
    assert_eq!(w.players[0].class, Class::DualMage);
    // A class no row reaches: the Bulwark, the Recruit itself.
    let mut w = start();
    stand(&mut w, at_the_rock);
    for to in [Class::Bulwark, Class::Recruit] {
        assert!(!w.advance_class(0, to), "{to:?}");
    }
    assert_eq!(w.players[0].class, Class::Recruit);
    // Wrong place: the wreck, far from the rock.
    let mut w = start();
    assert!(!w.can_advance(0));
    assert!(!w.advance_class(0, Class::Champion));
    // Wrong class: a Champion at the rock.
    let mut w = start();
    stand(&mut w, at_the_rock);
    w.players[0].class = Class::Champion;
    assert!(!w.can_advance(0));
    assert!(!w.advance_class(0, Class::DualMage));
    // The wire's word goes through the same door.
    let mut w = start();
    stand(&mut w, at_the_rock);
    w.advance([
        Input::default().travelling(Travel::step_up(Class::Bulwark)),
        Input::default(),
    ]);
    assert_eq!(w.players[0].class, Class::Recruit);
    w.advance([
        Input::default().travelling(Travel::step_up(Class::Elementalist)),
        Input::default(),
    ]);
    assert_eq!(w.players[0].class, Class::Elementalist);
}

/// **Every class change in the simulation goes through a place that says what
/// it is.** `recast_in_place` is the one mechanism; it is called by the table's
/// own `advance_class`, by the Recruit's start and by Tab's pre-fight `recast`,
/// and each of those, with the other starts (`seat_join`, a hall's dummy), says
/// in its own words that it is NOT AN ADVANCEMENT.
#[test]
fn a_class_changes_only_where_it_is_said_to() {
    let files = [
        ("advance.rs", include_str!("../src/advance.rs")),
        ("salvage.rs", include_str!("../src/salvage.rs")),
        ("state.rs", include_str!("../src/state.rs")),
    ];
    let mut callers = Vec::new();
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let calls = text.matches(".recast_in_place(").count();
            if calls > 0 {
                callers.push((
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                    calls,
                ));
            }
        }
    }
    callers.sort();
    assert_eq!(
        callers,
        [
            ("advance.rs".to_string(), 1),
            ("salvage.rs".to_string(), 1),
            ("state.rs".to_string(), 1),
        ],
        "a new place changes a class: put it in the table, or state it is not an advancement"
    );
    // The sites that are not progression say so.
    let state = files[2].1;
    assert!(state.matches("NOT AN ADVANCEMENT").count() >= 3);
    assert!(files[1].1.contains("NOT AN ADVANCEMENT"));
    // The wire's `Become` word is advance_class and nothing else.
    assert!(state.contains(
        "Destination::Become(class)) => {\n                    self.advance_class(i, class);"
    ));
    let _ = files[0];
}
