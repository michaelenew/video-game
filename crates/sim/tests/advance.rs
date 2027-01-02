//! Class advancement (`docs/world/first-hour/class-advancement.md`, commit 3):
//! the table is the only place a class changes by progression. Since
//! 2027-01-02 it happens at Harrowgate's camp: a Recruit holding the first
//! hunt's plate walks up to one of five hunters and presses X.

use sim::advance::{ADVANCES, Where, row};
use sim::arena::ArenaId;
use sim::breed::world::FirstHunt;
use sim::class::{KITTED, MOVERS};
use sim::harrow::camp::{self, HUNTERS};
use sim::input::Travel;
use sim::replay::Start;
use sim::salvage::Carry;
use sim::state::{MAX_PLAYERS, World};
use sim::{Class, Fx, Input, V3};

#[test]
fn the_table_is_whole() {
    for a in ADVANCES {
        assert!(KITTED.contains(&a.from) && KITTED.contains(&a.to), "{a:?}");
        assert_ne!(a.from, a.to, "{a:?} goes nowhere");
        assert_eq!(a.at, Where::Camp);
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

/// The hunter's mark, map metres.
fn before(class: Class) -> V3 {
    let h = camp::hunter_of(class).expect("a hunter");
    V3::new(
        sim::arena::cm(h.mark.x),
        Fx::from_int(1),
        sim::arena::cm(h.mark.z),
    )
}

fn stand(w: &mut World, map: V3) {
    let at = map.sub(w.map_origin());
    w.players[0].pos = at;
    w.players[0].vel = V3::ZERO;
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
}

/// **The Recruit in Harrowgate**: the summit's own travel, class and kit
/// kept, the first hunt laid, the plate not yet taken.
fn recruit_in_harrowgate() -> World {
    let mut w = start();
    w.advance([
        Input::default().travelling(Travel::arena(ArenaId::YARD)),
        Input::default(),
    ]);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.players[0].class, Class::Recruit);
    w
}

/// **The Recruit holding the plate at the camp**, stood on a class's mark.
fn at_hunter(class: Class) -> World {
    let mut w = recruit_in_harrowgate();
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    stand(&mut w, before(class));
    assert_eq!(w.at_camp_hunter(0), Some(class));
    w
}

fn take() -> [Input; 2] {
    [Input::default().travelling(Travel::TAKE), Input::default()]
}

fn ask(to: Class) -> [Input; 2] {
    [
        Input::default().travelling(Travel::step_up(to)),
        Input::default(),
    ]
}

#[test]
fn an_advance_before_the_hunter_of_that_class_holds_and_nowhere_else_or_for_nobody_else() {
    // Right class, right hunter, plate in hand: it holds and does what the
    // row says -- and the notch is the same act.
    for to in MOVERS {
        let mut w = at_hunter(to);
        assert!(w.can_advance(0));
        assert!(w.may_advance(0, to));
        assert!(w.advance_class(0, to));
        assert_eq!(w.players[0].class, to);
        assert_eq!(w.players[0].kit, Carry::GRADUATED);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
        // Once: no row leaves a mover, and a hunter has nothing for it now.
        assert!(!w.can_advance(0));
        assert_eq!(w.at_camp_hunter(0), None);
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
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
    // Wrong place: the summit, where nobody is chosen.
    let mut w = start();
    assert!(!w.can_advance(0));
    for to in MOVERS {
        assert!(!w.advance_class(0, to));
    }
    // Wrong class: a Champion before a hunter, with the plate.
    let mut w = at_hunter(Class::DualMage);
    w.players[0].class = Class::Champion;
    assert!(!w.can_advance(0));
    assert_eq!(w.at_camp_hunter(0), None);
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

/// **No plate, nothing**: a hunter gives a Recruit nothing until the plate is
/// in its hands, and nothing twice.
#[test]
fn without_the_plate_or_out_of_any_mark_a_hunter_gives_nothing() {
    for to in MOVERS {
        for phase in [
            FirstHunt::HarrowLaid,
            FirstHunt::HarrowWon,
            FirstHunt::HarrowNotched,
        ] {
            let mut w = at_hunter(to);
            w.bred.first_hunt = phase;
            assert_eq!(w.at_camp_hunter(0), None, "{phase:?}");
            let was = w.clone();
            assert!(
                !w.may_advance(0, to) && !w.advance_class(0, to),
                "{phase:?}"
            );
            w.advance(take());
            assert_eq!(w.players[0].class, Class::Recruit, "{phase:?}");
            assert_eq!(w.bred.first_hunt, phase);
            assert_eq!(was.players[0].kit, w.players[0].kit);
            assert_eq!(w.becoming(0), None);
        }
        // Out of any mark: by the fire, between two hunters, on the road.
        for map in [
            V3::new(sim::arena::cm(-4600), Fx::from_int(1), sim::arena::cm(300)),
            V3::new(sim::arena::cm(-5750), Fx::from_int(1), sim::arena::cm(300)),
            V3::new(sim::arena::cm(-6200), Fx::from_int(1), sim::arena::cm(2400)),
        ] {
            let mut w = at_hunter(to);
            stand(&mut w, map);
            assert_eq!(w.at_camp_hunter(0), None);
            w.advance(take());
            assert_eq!(w.players[0].class, Class::Recruit);
            assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
            assert!(!w.advance_class(0, to));
        }
    }
    // A graduate with the plate at a hunter: nothing either.
    let mut w = at_hunter(Class::Champion);
    assert!(w.advance_class(0, Class::Champion));
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    w.players[0].becoming = 0;
    w.advance(take());
    assert_eq!(w.players[0].class, Class::Champion);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
    // Not the summit either: a Recruit up there, at a picture's mark.
    let mut w = start();
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    w.advance(take());
    assert_eq!(w.players[0].class, Class::Recruit);
}

/// **One press**: walking to each of the five and pressing X (the ordinary
/// Take) is exactly that class, flashes, notches -- and nothing else moves.
#[test]
fn one_press_of_x_before_each_hunter_is_exactly_that_class_with_the_flash_and_the_notch() {
    for to in MOVERS {
        let mut w = at_hunter(to);
        let (pos, health) = (w.players[0].pos, w.players[0].health);
        assert_eq!(w.became(0), None);
        w.advance(take());
        let p = &w.players[0];
        assert_eq!(p.class, to);
        assert_eq!(p.kit, Carry::GRADUATED);
        assert_eq!(w.became(0), Some(to), "the flash");
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched, "the notch");
        assert!(p.pos.sub(pos).flat_len() < Fx::from_int(1));
        assert!(p.health > 0 && health > 0);
        assert!(w.harrow_hunt_laid());
        // A second press does nothing more.
        w.advance(take());
        assert_eq!(w.players[0].class, to);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
    }
}

/// One stands inside one mark only: the five are apart, in the order of the
/// movers, clear and level.
#[test]
fn the_five_marks_are_apart_in_mover_order() {
    assert_eq!(HUNTERS.map(|h| h.class), MOVERS);
    for (i, a) in HUNTERS.iter().enumerate() {
        if let Some(b) = HUNTERS.get(i + 1) {
            let (dx, dz) = ((a.mark.x - b.mark.x) as f64, (a.mark.z - b.mark.z) as f64);
            let d = (dx * dx + dz * dz).sqrt();
            assert!((500.0..700.0).contains(&d), "about 6 m apart: {d}");
        }
        for b in HUNTERS.iter().skip(i + 1) {
            let (dx, dz) = ((a.mark.x - b.mark.x) as f64, (a.mark.z - b.mark.z) as f64);
            let d = (dx * dx + dz * dz).sqrt();
            assert!(
                d > (a.mark.radius + b.mark.radius) as f64 + 100.0,
                "{:?}",
                a.class
            );
        }
    }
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
        // The Recruit's companion and what it was fed, before the summit's
        // travel: the morph is the seat's own progress.
        let mut w = start();
        w.wake_morph(0);
        let meals = [WRECK[0], WRECK[4]];
        for item in meals {
            assert!(w.morphs[0].put(item));
            assert!(w.morphs[0].eat_slot(0, 0).is_some());
        }
        assert!(w.morphs[0].put(WRECK[5]));
        w.morphs[0].taken = 0b110001;
        w.advance([
            Input::default().travelling(Travel::arena(ArenaId::YARD)),
            Input::default(),
        ]);
        assert!(w.harrow_hunt_laid());
        assert_eq!(w.players[0].class, Class::Recruit);
        // A Recruit is saved as one: the rest is its own, bare-handed.
        let recruit = Camp::arrival(&w, &meals).unwrap();
        assert_eq!(recruit.classes[0], Class::Recruit);
        assert_eq!(recruit.world().players[0].class, Class::Recruit);
        // Hunt won, plate in hand, handed to the hunter by one press.
        w.bred.first_hunt = FirstHunt::HarrowPlate;
        stand(&mut w, before(class));
        w.advance(take());
        assert_eq!(w.players[0].class, class);
        // The save the Recruit began moves on to the class it chose.
        let mut start_of = recruit;
        assert_eq!(Camp::record(&mut start_of, &w, &meals), Some(true));
        assert_eq!(start_of.classes[0], class);
        let save = Camp::arrival(&w, &meals).unwrap();
        assert_eq!(save, start_of);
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
        assert_eq!(back.bred.first_hunt, FirstHunt::HarrowNotched);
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
        w.advance([Input::default().travelling(Travel::class(0, class))]);
        assert_eq!(w.players[0].class, Class::Recruit);
        let other = MOVERS.into_iter().find(|&c| c != class).unwrap();
        w.advance([
            Input::default().travelling(Travel::class(0, other)),
            Input::default(),
        ]);
        assert_eq!(w.players[0].class, Class::Recruit);
        w.advance(take());
        assert_eq!(w.players[0].class, class);
        w.advance([
            Input::default().travelling(Travel::class(0, other)),
            Input::default(),
        ]);
        assert_eq!(w.players[0].class, class);
        assert!(w.harrow_hunt_laid());
        assert_eq!(w.players[0].kit, Carry::GRADUATED);
    }
}

#[test]
fn a_practice_start_is_no_graduation_and_lays_no_hunt() {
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
    w.advance(take());
    assert_eq!(w.players[0].rounds_won, 2);
    assert_eq!(w.players[0].kit, Carry::GRADUATED);
    assert_eq!(w.players[0].kit.weapon(), None);
    assert_eq!(w.players[0].kit.salves(), 0);
    assert_eq!(w.players[0].mechanic, Class::Champion.starting_mechanic());
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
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
