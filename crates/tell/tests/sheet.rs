//! The verb sheet, the stretches cut from a run, and what is under a fighter.
//! Everything here is a pure function of the simulation: no clock, no files.

use sim::arena::ArenaId;
use sim::class::Class;
use sim::envelope;
use sim::fixed::Fx;
use sim::input::Input;
use sim::math::V3;
use sim::replay::Tape;
use sim::state::World;
use tell::stretch::{self, Ending, Verdict};
use tell::verbs::{self, Family};

const MOVERS: [Class; 5] = [
    Class::Champion,
    Class::Elementalist,
    Class::DualMage,
    Class::ShadowReaver,
    Class::BloodMage,
];

/// The proving ground with two fighters, left standing for a few frames.
fn standing(class: Class) -> World {
    let mut w = World::versus_in([class, Class::Champion], ArenaId::PROVING_GROUND);
    for _ in 0..8 {
        envelope::tick(&mut w, Input::default());
    }
    w
}

/// A fresh world, as a tape starts it.
fn fresh(class: Class) -> World {
    World::versus_in([class, Class::Champion], ArenaId::PROVING_GROUND)
}

/// A tape of a world played with these inputs, one per frame, along +x.
fn tape_of(w: &World, frames: &[u16]) -> Tape {
    let mut tape = Tape::begin(w, "tell test");
    for (i, bits) in frames.iter().enumerate() {
        tape.record(
            w.frame + i as u32,
            [Input::aimed(*bits, 0), Input::default()],
        );
    }
    tape
}

#[test]
fn every_mover_has_a_sheet_of_six_to_sixteen_lines_with_real_numbers() {
    for class in MOVERS {
        let sheet = verbs::sheet(class);
        let n = sheet.lines.len();
        assert!((6..=16).contains(&n), "{class:?} has {n} lines");
        let walk = sheet
            .lines
            .iter()
            .find(|l| l.family == Family::Walk)
            .expect("a walk");
        assert!(
            walk.flat > 1.0 && walk.settle > 0.2,
            "{class:?} walks nowhere"
        );
        assert!(sheet.pace() > 3.0, "{class:?} pace {}", sheet.pace());
        for l in &sheet.lines {
            assert!(l.settle > 0.0, "{class:?} {} takes no time", l.name);
            assert!(l.flat >= 0.0 && l.peak >= 0.0, "{class:?} {}", l.name);
            // A verb that is a move has the game's own name for what it threw.
            let plain = ["Walk", "Jump", "Dodge", "Jump into airdodge", "Rush"];
            let on_the_floor = l.name.starts_with("Raise a stone");
            if !plain.contains(&l.name) && !on_the_floor {
                assert!(!l.moves.is_empty(), "{class:?} {} threw nothing", l.name);
            }
        }
        // A jump goes up; a dodge goes along.
        let jump = sheet.lines.iter().find(|l| l.name == "Jump").unwrap();
        assert!(jump.peak > 1.0, "{class:?} jump peak {}", jump.peak);
        let dodge = sheet.lines.iter().find(|l| l.name == "Dodge").unwrap();
        assert!(dodge.flat > 1.0, "{class:?} dodge {}", dodge.flat);
        // Plain words: every line ends in a full stop and says what follows.
        let text = sheet.to_text();
        assert!(text.lines().skip(1).all(|l| l.ends_with('.')), "{text}");
    }
}

#[test]
fn the_sheet_is_the_same_every_time() {
    for class in MOVERS {
        assert_eq!(
            verbs::sheet(class).to_text(),
            verbs::sheet(class).to_text(),
            "{class:?}"
        );
    }
}

#[test]
fn a_chain_the_owner_names_is_on_its_sheet() {
    let has = |class: Class, name: &str| {
        verbs::sheet(class)
            .lines
            .iter()
            .any(|l| l.chain && l.name.contains(name))
    };
    assert!(has(Class::ShadowReaver, "jump out of the dash"));
    assert!(has(Class::Elementalist, "jump onto it"));
    assert!(has(Class::Champion, "third attack held"));
    assert!(has(Class::BloodMage, "dash to the scythe"));
    assert!(has(Class::DualMage, "jump out of it"));
}

#[test]
fn a_walk_then_a_jump_is_one_stretch_with_its_need_and_its_sentence() {
    let w = fresh(Class::Champion);
    // Thirty frames of walking, then a held jump, then the air until down.
    let mut frames = vec![Input::W; 30];
    frames.extend(vec![Input::W | Input::SPACE; 24]);
    frames.extend(vec![Input::W; 60]);
    let tape = tape_of(&w, &frames);
    let cut = stretch::stretches(&tape, 0).expect("replays");
    assert!(!cut.is_empty());
    let first = &cut[0];
    assert!(
        matches!(first.need.ends, Ending::Landed(_)),
        "{:?}",
        first.need
    );
    assert!(first.need.flat > 6.0, "{:?}", first.need);
    assert!(first.need.peak > 3.0, "the jump went up: {:?}", first.need);
    assert!(
        first.need.rise.abs() < 0.3,
        "level ground: {:?}",
        first.need
    );
    let sheet = verbs::sheet(Class::Champion);
    let said = first.compare(&sheet);
    assert!(
        said.sentence
            .starts_with("She walked, then jumped to cross "),
        "{}",
        said.sentence
    );
    assert!(said.sentence.ends_with('.'));
    assert!(said.sentence.contains(" s;"), "{}", said.sentence);
    // The Rush covers it faster than a walk and a jump do.
    assert!(
        matches!(said.verdict, Verdict::Quicker(_)),
        "{}",
        said.sentence
    );
    assert!(
        said.sentence.contains("the Rush alone covers"),
        "{}",
        said.sentence
    );
    println!("{}", said.sentence);
}

#[test]
fn a_run_that_used_the_best_verb_says_so() {
    let w = fresh(Class::Champion);
    // The Rush, and then nothing until she has stopped.
    let mut frames = vec![Input::MECHANIC; 2];
    frames.extend(vec![0; 90]);
    let tape = tape_of(&w, &frames);
    let cut = stretch::stretches(&tape, 0).expect("replays");
    let first = &cut[0];
    assert!(
        first.used.contains(&stretch::Used::Rushed),
        "{:?}",
        first.used
    );
    let said = first.compare(&verbs::sheet(Class::Champion));
    assert_eq!(said.verdict, Verdict::Quickest, "{}", said.sentence);
    assert!(
        said.sentence
            .contains("this is the quickest way the sheet knows"),
        "{}",
        said.sentence
    );
    println!("{}", said.sentence);
}

#[test]
fn a_need_the_sheet_does_not_cover_is_said_so() {
    let w = fresh(Class::Champion);
    let tape = tape_of(&w, &[0; 30]);
    let cut = stretch::stretches(&tape, 0).expect("replays");
    let mut s = cut[0].clone();
    // A forty metre climb: no verb on any sheet gets there.
    s.need.flat = 3.0;
    s.need.rise = 40.0;
    let said = s.compare(&verbs::sheet(Class::Champion));
    assert_eq!(said.verdict, Verdict::NotOnSheet, "{}", said.sentence);
    assert!(
        said.sentence.contains("does not cover"),
        "{}",
        said.sentence
    );
}

#[test]
fn standing_still_is_a_pause_in_words() {
    let w = fresh(Class::Champion);
    let tape = tape_of(&w, &[0; 60]);
    let cut = stretch::stretches(&tape, 0).expect("replays");
    let said = cut[0].compare(&verbs::sheet(Class::Champion));
    assert_eq!(said.verdict, Verdict::Stood);
    assert!(said.sentence.contains("stood still"), "{}", said.sentence);
}

#[test]
fn surroundings_tell_a_pit_from_a_floor() {
    // A stage over a pit: on its island she is on the floor; off the edge of
    // it, with nothing under her but the kill plane, she is over a pit.
    let mut w = World::versus_in([Class::Champion, Class::Champion], ArenaId::ANVIL);
    for _ in 0..8 {
        envelope::tick(&mut w, Input::default());
    }
    assert!(
        stretch::kill_plane(&w).is_some(),
        "the anvil has a kill plane"
    );
    let on_island = stretch::surroundings(&w, 0).to_lowercase();
    assert!(on_island.contains("on the floor"), "{on_island}");
    assert!(!on_island.starts_with("over a pit"), "{on_island}");
    w.players[0].pos = V3::new(Fx::from_int(80), w.players[0].pos.y, Fx::from_int(80));
    w.players[0].grounded = false;
    let over = stretch::surroundings(&w, 0).to_lowercase();
    assert!(over.contains("over a pit"), "{over}");
    assert!(over.contains("kill plane"), "{over}");
    println!("{on_island}\n{over}");
}

#[test]
fn surroundings_tell_the_floor_a_ledge_and_a_wall() {
    let mut w = standing(Class::Champion);
    let floor = stretch::surroundings(&w, 0);
    assert!(floor.starts_with("On the floor"), "{floor}");
    assert!(floor.contains("under open sky"), "{floor}");
    assert!(floor.contains("m from the nearest wall"), "{floor}");
    // Up on the proving ground's platform, a step from its edge.
    let p = &mut w.players[0];
    p.pos = V3::new(Fx::from_int(7), Fx::ratio(3, 2), Fx::ZERO);
    let ledge = stretch::surroundings(&w, 0).to_lowercase();
    assert!(ledge.contains("on a ledge"), "{ledge}");
    assert!(ledge.contains("1.5 m"), "{ledge}");
    // Against the end wall.
    let p = &mut w.players[0];
    p.pos = V3::new(Fx::ZERO, Fx::ZERO, Fx::ratio(134, 10));
    let wall = stretch::surroundings(&w, 0).to_lowercase();
    assert!(wall.contains("against a wall"), "{wall}");
    println!("{floor}\n{ledge}\n{wall}");
}

#[test]
fn the_gated_abilities_are_on_the_sheet_having_started_the_move_the_gate_hides() {
    use sim::moves::{blood, champion, dual};
    let began = |class: Class, name: &str, slot: u8| {
        let sheet = verbs::sheet(class);
        let line = sheet
            .lines
            .iter()
            .find(|l| l.name.starts_with(name))
            .unwrap_or_else(|| panic!("{class:?} has no {name} on its sheet"));
        assert!(line.name.contains("needs") || name == "Spear, spear");
        let wanted = sim::moves::get(class, slot).name;
        assert!(
            line.moves.contains(&wanted),
            "{name} began {:?}, not {wanted}",
            line.moves
        );
    };
    began(Class::DualMage, "Abyss", dual::ABYSS);
    began(Class::DualMage, "Judgement", dual::JUDGEMENT);
    began(Class::BloodMage, "Heart", blood::HEART);
    began(Class::Champion, "Spear, spear", champion::HEAVEN_PIERCER);
}
