//! **The developer flag in a tape's start line** (`replay::Start::dev`). A
//! `Destination::Grant` is heard only in a developer's world, so a tape
//! recorded in one that carries a grant must rebuild that world on playback:
//! the start line says `dev=1`, the start checksum holds, and the grant is
//! given again. A line without `dev` (an older tape) still parses as a plain
//! world, and a plain world's line is written exactly as it was.

use sim::breed::cross::TrophyKind;
use sim::class::Class;
use sim::input::{Input, Travel};
use sim::keep::Item;
use sim::replay::{Start, Tape, Unfed};
use sim::species::SpeciesId;
use sim::state::{MAX_PLAYERS, World};

fn feather() -> Item {
    Item::Trophy(TrophyKind::Feather, SpeciesId::MANTIS)
}

fn start(dev: bool) -> Start {
    Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(sim::arena::ArenaId::HEARTH),
        temper: 0,
        seats: 1,
        draft: false,
        dev,
        scene: None,
    }
}

/// A dev world with a grant in it, recorded as a tape.
fn recorded() -> (Tape, World) {
    let mut w = start(true).world();
    assert!(w.dev);
    let mut tape = Tape::begin(&w, "test");
    for frame in 0..60 {
        let travel = if frame == 0 {
            Travel::grant(feather())
        } else {
            Travel::NONE
        };
        let inputs = [Input::new(0).travelling(travel)];
        tape.record(w.frame, inputs);
        w.advance(inputs);
        if frame == 0 {
            assert_eq!(w.picked[0], Some(feather()), "the grant was given");
        }
    }
    tape.finish(&w);
    (tape, w)
}

#[test]
fn a_tape_recorded_in_a_dev_world_with_a_grant_plays_back_to_the_same_checksum() {
    let (tape, end) = recorded();
    assert!(
        tape.to_text().contains(" dev=1\n"),
        "the start line says dev"
    );

    let back = Tape::from_text(&tape.to_text()).expect("the tape reads back");
    assert!(back.start.dev);
    // The frame the grant was sent on: the seat has the item after it, as
    // it did in the game.
    let mut given = None;
    let played = back
        .play(&mut Unfed, |before, _, after| {
            if before.frame == 0 {
                given = Some(after.picked[0]);
            }
        })
        .expect("it plays");
    assert_eq!(given, Some(Some(feather())), "the grant is heard again");
    assert_eq!(back.matched(&played), Some(true));
    assert_eq!(played.state_checksum(), end.state_checksum());
}

#[test]
fn a_start_line_without_dev_is_a_plain_world_and_is_written_as_before() {
    let plain = start(false);
    assert_eq!(
        Start::parse(&plain.to_line()).expect("parses"),
        plain.tidied()
    );
    assert!(
        !plain.to_line().contains("dev"),
        "a plain line is unchanged"
    );

    let old = "p1=champion p2=bulwark temper=0 seats=1 arena=underfall";
    let parsed = Start::parse(old).expect("an old line parses");
    assert!(!parsed.dev);
    assert!(!parsed.world().dev);

    let dev = Start::parse(&format!("{old} dev=1")).expect("parses");
    assert!(dev.dev);
    assert!(dev.world().dev);
}

#[test]
fn a_dev_tape_whose_start_line_lost_its_flag_does_not_play() {
    let (tape, _) = recorded();
    let text = tape.to_text().replace(" dev=1\n", "\n");
    let stripped = Tape::from_text(&text).expect("reads");
    assert!(
        stripped.world().is_err(),
        "a start without dev is another world"
    );
}
