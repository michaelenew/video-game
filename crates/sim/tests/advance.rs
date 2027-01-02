//! Class advancement (`docs/world/first-hour/class-advancement.md`, commit 3):
//! the table is the only place a class changes by progression.

use sim::advance::{ADVANCES, Where, row};
use sim::class::{KITTED, MOVERS};
use sim::input::Travel;
use sim::replay::Start;
use sim::salvage::Carry;
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::camp;
use sim::{Class, Fx, Input, V3};

#[test]
fn the_table_is_whole() {
    for a in ADVANCES {
        assert!(KITTED.contains(&a.from) && KITTED.contains(&a.to), "{a:?}");
        assert_ne!(a.from, a.to, "{a:?} goes nowhere");
        assert_eq!(a.at, Where::Hunter);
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

/// A step in front of a class's hunter, on the captain's side, map metres.
fn before(class: Class) -> V3 {
    let h = camp::hunter(class).expect("a hunter");
    let at = camp::at(h.mark.at);
    let to = camp::at(camp::CAPTAIN.at).sub(at).normalized();
    at.add(V3::new(to.x, Fx::ZERO, to.z))
}

fn stand(w: &mut World, map: V3) {
    let at = map.sub(w.map_origin());
    w.players[0].pos = at;
    w.players[0].vel = V3::ZERO;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
}

fn at_hunter(class: Class) -> World {
    let mut w = start();
    stand(&mut w, before(class));
    assert_eq!(w.at_hunter(0), Some(class));
    w
}

fn ask(to: Class) -> [Input; 2] {
    [
        Input::default().travelling(Travel::step_up(to)),
        Input::default(),
    ]
}

#[test]
fn an_advance_before_the_hunter_of_that_class_holds_and_nowhere_else_or_for_nobody_else() {
    // Right class, right hunter: it holds and does what the row says.
    for to in MOVERS {
        let mut w = at_hunter(to);
        assert!(w.can_advance(0));
        assert!(w.may_advance(0, to));
        assert!(w.advance_class(0, to));
        assert_eq!(w.players[0].class, to);
        assert_eq!(w.players[0].kit, Carry::GRADUATED);
        // Once: no row leaves a mover, and a hunter has nothing for it now.
        assert!(!w.can_advance(0));
        assert_eq!(w.at_hunter(0), None);
        assert!(!w.advance_class(0, Class::Champion));
        assert_eq!(w.players[0].class, to);
    }
    // Only that class's hunter: before the Champion, no other class.
    let mut w = at_hunter(Class::Champion);
    for to in MOVERS.into_iter().filter(|c| *c != Class::Champion) {
        assert!(!w.advance_class(0, to), "{to:?}");
    }
    // No hunter of the Bulwark, and nothing goes to a Recruit.
    for to in [Class::Bulwark, Class::Recruit] {
        assert!(!w.advance_class(0, to), "{to:?}");
    }
    assert_eq!(w.players[0].class, Class::Recruit);
    // Wrong place: the wreck, far from the camp.
    let mut w = start();
    assert!(!w.can_advance(0));
    assert!(!w.advance_class(0, Class::Champion));
    // Wrong class: a Champion before a hunter.
    let mut w = at_hunter(Class::DualMage);
    w.players[0].class = Class::Champion;
    assert!(!w.can_advance(0));
    assert!(!w.advance_class(0, Class::DualMage));
    // Down, or off its feet: refused, and the same seat is let through when up.
    let mut w = at_hunter(Class::BloodMage);
    w.players[0].health = 0;
    assert!(!w.advance_class(0, Class::BloodMage));
    let mut w = at_hunter(Class::BloodMage);
    w.players[0].grounded = false;
    assert!(!w.advance_class(0, Class::BloodMage));
    w.players[0].grounded = true;
    assert!(w.advance_class(0, Class::BloodMage));
}

#[test]
fn an_advance_keeps_the_share_of_health_where_it_stands_and_the_morph() {
    let mut w = at_hunter(Class::Elementalist);
    w.wake_morph(0);
    let (pos, facing) = (w.players[0].pos, w.players[0].facing);
    let full = w.players[0].full_health();
    w.players[0].health = full / 2;
    let morph = w.morphs[0];
    assert!(w.advance_class(0, Class::Elementalist));
    let p = &w.players[0];
    assert_eq!((p.pos, p.facing), (pos, facing));
    let share = p.health as i64 * 100 / p.full_health() as i64;
    assert!(
        (49..=51).contains(&share),
        "half the bar stays half: {share}"
    );
    assert_eq!(w.morphs[0], morph, "the morph is the body's");
}

#[test]
fn the_wires_word_goes_through_the_same_door() {
    let mut w = at_hunter(Class::ShadowReaver);
    w.advance(ask(Class::Bulwark));
    w.advance(ask(Class::DualMage));
    assert_eq!(w.players[0].class, Class::Recruit, "not their class");
    w.advance(ask(Class::ShadowReaver));
    assert_eq!(w.players[0].class, Class::ShadowReaver);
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

#[test]
fn a_kept_hunter_returns_with_their_morph_and_has_no_unearned_ability_on_tape() {
    use sim::{
        morph_seat::WRECK,
        replay::{Camp, Scene, Tape},
    };
    for class in MOVERS {
        let mut w = at_hunter(class);
        assert!(Camp::arrival(&w, &[]).is_none());
        w.wake_morph(0);
        let meals = [WRECK[0], WRECK[4]];
        for item in meals {
            assert!(w.morphs[0].put(item));
            assert!(w.morphs[0].eat_slot(0, 0).is_some());
        }
        assert!(w.morphs[0].put(WRECK[5]));
        w.morphs[0].taken = 0b110001;
        let before = w.clone();
        w.advance(ask(class));
        let travel = camp::after_choice(&before, &w).unwrap();
        w.advance([Input::default().travelling(travel), Input::default()]);
        assert!(Camp::arrival(&w, &[]).is_none());
        let save = Camp::arrival(&w, &meals).unwrap();
        let saved = save.to_line();
        assert!(Start::parse(&saved.replace("harrow-", "harrow-nope")).is_err());
        let start = Start::parse(&saved).unwrap();
        assert!(matches!(start.scene, Some(Scene::Harrow(_))));
        let mut back = start.world();
        assert_eq!(back.players[0].class, class);
        assert_eq!(back.players[0].kit, Carry::GRADUATED);
        assert_eq!(back.morphs[0].morph, w.morphs[0].morph);
        assert_eq!(back.morphs[0].bag, w.morphs[0].bag);
        assert_eq!(back.morphs[0].taken, w.morphs[0].taken);
        assert!(back.morphs[0].lent.is_none());
        assert!(back.harrow_hunt_laid());
        let mut tape = Tape::begin(&back, "camp");
        tape.start = start;
        let pair = [
            Input::default().travelling(Travel::ABILITY),
            Input::default(),
        ];
        tape.record(back.frame, pair);
        back.advance(pair);
        assert_eq!(back.players[0].action.attack_kind(), None);
        tape.finish(&back);
        let tape = Tape::from_text(&tape.to_text()).unwrap();
        let mut replay = tape.world().unwrap();
        replay.advance(tape.frames[0]);
        assert_eq!(tape.matched(&replay), Some(true));
    }
}

#[test]
fn a_picker_cannot_replace_a_recruit_or_overwrite_an_earned_class() {
    for class in MOVERS {
        let mut w = at_hunter(class).developer(true);
        w.advance([Input::default().travelling(Travel::admit(0, class))]);
        assert_eq!(w.players[0].class, Class::Recruit);
        let before = w.clone();
        w.advance([Input::default().travelling(Travel::class(0, class))]);
        assert_eq!(w.players[0].class, Class::Recruit);
        assert!(camp::after_choice(&before, &w).is_none());
        let before = w.clone();
        let other = MOVERS.into_iter().find(|&c| c != class).unwrap();
        w.advance([
            ask(class)[0],
            Input::default().travelling(Travel::class(0, other)),
        ]);
        assert_eq!(w.players[0].class, class);
        let road = camp::after_choice(&before, &w).unwrap();
        w.advance([
            Input::default().travelling(road),
            Input::default().travelling(Travel::class(0, other)),
        ]);
        assert_eq!(w.players[0].class, class);
        assert!(w.harrow_hunt_laid());
        assert_eq!(w.players[0].kit, Carry::GRADUATED);
    }
}

#[test]
fn a_class_difference_or_arena_jump_cannot_create_a_graduation() {
    let before = at_hunter(Class::Champion);
    let mut stale = before.clone();
    stale.players[0].class = Class::Champion;
    assert!(camp::after_choice(&before, &stale).is_none());
    stale.players[0].kit = Carry::GRADUATED;
    assert!(camp::after_choice(&start(), &stale).is_none());
    let mut practice =
        World::versus_in([Class::Champion; 2], sim::arena::ArenaId::UNDERFALL).seated(1);
    practice.advance([Input::default().travelling(Travel::class(0, Class::DualMage))]);
    assert_eq!(practice.players[0].class, Class::DualMage);
    practice.advance([Input::default().travelling(Travel::arena(sim::arena::ArenaId::YARD))]);
    assert!(!practice.harrow_hunt_laid());
}

#[test]
fn the_mantis_reads_recruit_weapons_without_mistaking_their_owner_for_a_champion() {
    use sim::{moves::champion as c, species::mantis::habit};
    let code = habit::code(Class::Recruit, c::FIRST);
    assert_eq!(habit::decode(code), Some((Class::Recruit, c::FIRST)));
    assert_ne!(code, habit::code(Class::Champion, c::FIRST));
    assert_eq!(code, habit::code(Class::Recruit, c::SECOND));
}

#[test]
fn choosing_champion_rebuilds_the_grid_instead_of_changing_a_label() {
    use sim::salvage::{Piece, Weapon};
    let mut w = at_hunter(Class::Champion);
    let p = &mut w.players[0];
    p.kit.take(Piece::Weapon(Weapon::Maul)).unwrap();
    p.kit.take(Piece::Salve).unwrap();
    p.rounds_won = 2;
    if let sim::Mechanic::Forms {
        chain, chain_left, ..
    } = &mut p.mechanic
    {
        *chain = 1;
        *chain_left = 30;
    }
    assert_ne!(p.mechanic, Class::Champion.starting_mechanic());
    let before = w.clone();
    w.advance(ask(Class::Champion));
    assert_eq!(w.players[0].rounds_won, 2);
    assert_eq!(w.players[0].kit, Carry::GRADUATED);
    assert_eq!(w.players[0].kit.weapon(), None);
    assert_eq!(w.players[0].kit.salves(), 0);
    assert_eq!(w.players[0].mechanic, Class::Champion.starting_mechanic());
    assert!(camp::after_choice(&before, &w).is_some());
    assert!(!w.morphs[0].has);
}

// ---------------------------------------------------------------------------
// The advancement moment (the owner, 2027-01-02: "a simple single animation
// ... some kind of flash thing a bit like MS level up"): a frame-counted
// `becoming` in the snapshot, the same for every class, used for nothing else.
// ---------------------------------------------------------------------------

use sim::tuning;

fn swing() -> [Input; 2] {
    [Input::new(Input::LEFT), Input::default()]
}

#[test]
fn an_advance_sets_the_flash_and_a_refused_one_does_not() {
    for to in MOVERS {
        let mut w = at_hunter(to);
        assert_eq!(w.becoming(0), None);
        assert!(w.advance_class(0, to));
        let len = tuning::becoming_length() as u16;
        assert_eq!(w.becoming(0), Some((0, len)), "{to:?}");
        assert_eq!(w.became(0), Some(to));
        // The cue is one frame long, the flash is not.
        w.advance([Input::default(); 2]);
        assert_eq!(w.became(0), None);
        assert_eq!(w.becoming(0), Some((1, len)));
        assert!(w.players[0].untouchable());
    }
    // Refused: wrong hunter, wrong place, and a seat that is not advancing.
    let mut w = at_hunter(Class::Champion);
    assert!(!w.advance_class(0, Class::DualMage));
    assert_eq!(w.becoming(0), None);
    let mut w = start();
    assert!(!w.advance_class(0, Class::Champion));
    assert_eq!(w.becoming(0), None);
}

#[test]
fn hands_are_locked_for_the_lock_and_back_after_and_it_is_over_well_inside_two_seconds() {
    let (len, lock) = (tuning::becoming_length(), tuning::becoming_lock());
    assert!(lock < len && len <= 120, "back well inside 2 s");
    let mut w = at_hunter(Class::Champion);
    assert!(w.advance_class(0, Class::Champion));
    let mut idle = w.clone();
    // Mashing during the lock does nothing: the body is as if untouched.
    // (`advance_class` here is the frame's own; the wire's word is the same.)
    for f in 0..lock - 1 {
        w.advance(swing());
        idle.advance([Input::default(); 2]);
        assert_eq!(w.players[0].action, idle.players[0].action, "frame {f}");
        assert_eq!(w.players[0].pos, idle.players[0].pos, "frame {f}");
    }
    // The frame control returns, the kit answers.
    w.advance(swing());
    assert_ne!(
        w.players[0].action, idle.players[0].action,
        "the kit is live"
    );
    // It runs out, and is not set again.
    for _ in 0..len {
        w.advance([Input::default(); 2]);
    }
    assert_eq!(w.becoming(0), None);
    assert!(!w.players[0].untouchable());
}

#[test]
fn the_flash_is_in_the_snapshot_and_replays_the_same() {
    let tape = |i: usize| -> [Input; 2] {
        if i % 7 == 0 {
            swing()
        } else {
            [Input::default(); 2]
        }
    };
    let run = |from: &World, n: usize| {
        let mut w = from.clone();
        let mut sums = Vec::new();
        for i in 0..n {
            w.advance(tape(i));
            sums.push(w.checksum());
        }
        (w, sums)
    };
    let mut w = at_hunter(Class::ShadowReaver);
    assert!(w.advance_class(0, Class::ShadowReaver));
    let (_, a) = run(&w, 100);
    let (_, b) = run(&w, 100);
    assert_eq!(a, b, "the same inputs, the same hashes");
    // Save mid-flash, run on, restore, run again: the counter came back.
    let mut mid = w.clone();
    for i in 0..20 {
        mid.advance(tape(i));
    }
    assert!(mid.becoming(0).is_some());
    let saved = mid.clone();
    let (_, first) = run(&mid, 80);
    let (_, second) = run(&saved, 80);
    assert_eq!(first, second);
    // And it is hashed: a world a frame further along differs in it.
    let mut other = saved.clone();
    other.players[0].becoming -= 1;
    assert_ne!(other.checksum(), saved.checksum());
}
