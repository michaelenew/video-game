//! The narrator, end to end on a short recorded course, and its parts.

use hunt::course::{Skill, run};
use tell::narrate::{Options, is_idle, narrate};

fn sword() -> sim::replay::Tape {
    run(0, Skill::Good, 60 * 90).tape
}

#[test]
fn the_sentences_carry_distances_in_metres() {
    let text = narrate(&sword(), &Options::default()).expect("replays");
    assert!(text.contains("At 1.0 s they struck target 1"), "{text}");
    let blow = text.lines().find(|l| l.contains("they struck")).unwrap();
    assert!(blow.contains(" m "), "a blow with no metres: {blow}");
    assert!(blow.to_lowercase().contains("the volume ended"), "{blow}");
    assert!(blow.contains("px wide"), "{blow}");
    assert!(text.contains("The clock stopped at"), "{text}");
}

#[test]
fn the_same_tape_is_the_same_text() {
    let tape = sword();
    let o = Options::default();
    assert_eq!(narrate(&tape, &o).unwrap(), narrate(&tape, &o).unwrap());
    // And through its own text, as a file would carry it.
    let again = sim::replay::Tape::from_text(&tape.to_text()).unwrap();
    assert_eq!(narrate(&tape, &o).unwrap(), narrate(&again, &o).unwrap());
}

#[test]
fn each_reader_turns_off() {
    let tape = sword();
    let on = narrate(&tape, &Options::default()).unwrap();
    let detailed = Options {
        detail: true,
        ..Options::default()
    };
    let on_detail = narrate(&tape, &detailed).unwrap();
    let no_screen = narrate(
        &tape,
        &Options {
            screen: false,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(on.contains("px wide") && !no_screen.contains("px wide"));
    let no_space = narrate(
        &tape,
        &Options {
            space: false,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(
        on.to_lowercase().contains("the volume ended")
            && !no_space.to_lowercase().contains("the volume ended")
    );
    let no_time = narrate(
        &tape,
        &Options {
            time: false,
            ..detailed.clone()
        },
    )
    .unwrap();
    assert!(on_detail.contains("after the press") && !no_time.contains("after the press"));
    let no_world = narrate(
        &tape,
        &Options {
            world: false,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(on.contains("It sounded like") && !no_world.contains("It sounded like"));
}

#[test]
fn detail_is_longer() {
    let tape = sword();
    let short = narrate(&tape, &Options::default()).unwrap();
    let long = narrate(
        &tape,
        &Options {
            detail: true,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(long.lines().count() > short.lines().count());
    assert!(long.contains("frames of startup"));
}

#[test]
fn a_larger_speck_line_names_more_specks() {
    let tape = sword();
    let wide = narrate(
        &tape,
        &Options {
            speck_px: 200.0,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(wide.contains("a speck"), "{wide}");
}

#[test]
fn idle_is_free_and_pressing_nothing_that_acts() {
    use sim::input::Input;
    use sim::state::Action;
    assert!(is_idle(0, &Action::Free));
    assert!(is_idle(Input::W | Input::D, &Action::Free));
    assert!(!is_idle(Input::LEFT, &Action::Free));
    assert!(!is_idle(0, &Action::Startup { kind: 0, left: 3 }));
}
