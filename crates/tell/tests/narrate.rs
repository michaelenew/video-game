//! The narrator, end to end on a short recorded course, and its parts.

use hunt::course::{Skill, run};
use tell::narrate::{Options, is_idle, narrate};

fn sword() -> sim::replay::Tape {
    run(0, Skill::Good, 60 * 90).tape
}

#[test]
fn the_sentences_carry_distances_in_metres() {
    let all = Options {
        detail: true,
        ..Options::default()
    };
    let text = narrate(&sword(), &all).expect("replays");
    assert!(text.contains("At 1.0 s they struck target 1"), "{text}");
    let blow = text.lines().find(|l| l.contains("they struck")).unwrap();
    assert!(blow.contains(" m "), "a blow with no metres: {blow}");
    assert!(blow.to_lowercase().contains("the volume ended"), "{blow}");
    assert!(blow.contains("px across"), "{blow}");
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
    let detailed = Options {
        detail: true,
        ..Options::default()
    };
    let on_detail = narrate(&tape, &detailed).unwrap();
    let no_screen = narrate(
        &tape,
        &Options {
            screen: false,
            ..detailed.clone()
        },
    )
    .unwrap();
    assert!(on_detail.contains("px across") && !no_screen.contains("px across"));
    let no_space = narrate(
        &tape,
        &Options {
            space: false,
            ..detailed.clone()
        },
    )
    .unwrap();
    assert!(
        on_detail.to_lowercase().contains("the volume ended")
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
            ..detailed.clone()
        },
    )
    .unwrap();
    assert!(on_detail.contains("it sounded like") && !no_world.contains("It sounded like"));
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

fn tokens(text: &str) -> usize {
    (text.chars().count() + 60) / 4
}

#[test]
fn the_default_of_three_courses_is_shorter_than_when_it_told_every_measurement() {
    // The default's size in tokens on the day it told everything: 1,931,
    // 1,093 and 1,463 (characters over four).
    for (class, nth, was) in [
        (sim::Class::Champion, 2, 1931),
        (sim::Class::ShadowReaver, 1, 1093),
        (sim::Class::DualMage, 1, 1463),
    ] {
        let n = sim::targetcourses::COURSES
            .iter()
            .enumerate()
            .filter(|(_, c)| c.class == class)
            .map(|(i, _)| i)
            .nth(nth - 1)
            .unwrap();
        let tape = run(n, Skill::Good, 60 * 90).tape;
        let text = tell::hooks::narrate(&tape, &Options::default()).unwrap();
        assert!(
            tokens(&text) < was,
            "{class:?} {nth}: {} tokens",
            tokens(&text)
        );
        // And the default is a function of the tape.
        assert_eq!(
            text,
            tell::hooks::narrate(&tape, &Options::default()).unwrap()
        );
    }
}

#[test]
fn an_ordinary_beat_carries_no_pixels_or_percent_and_an_odd_one_carries_its_own() {
    let n = sim::targetcourses::COURSES
        .iter()
        .position(|c| c.class == sim::Class::Champion)
        .unwrap()
        + 1;
    let tape = run(n, Skill::Good, 60 * 90).tape;
    let text = tell::hooks::narrate(&tape, &Options::default()).unwrap();
    let detail = tell::hooks::narrate(
        &tape,
        &Options {
            detail: true,
            ..Options::default()
        },
    )
    .unwrap();
    // The first blow, of an ordinary target: the verb story and the result.
    let first = text
        .lines()
        .find(|l| l.contains("they struck target 1"))
        .unwrap();
    let beat = first.split(" Next:").next().unwrap();
    assert!(
        !beat.contains(" px") && !beat.contains(" %") && beat.contains("broke"),
        "{beat}"
    );
    // The same beat in detail has them.
    let long = detail
        .lines()
        .find(|l| l.contains("they struck target 1"))
        .unwrap();
    assert!(long.contains(" px across") && long.contains(" %"), "{long}");
    // A target far off the middle of the screen carries exactly that.
    assert!(
        text.contains("It sat 15 % across, far from the middle."),
        "{text}"
    );
    // And one that broke from outside its volume carries the gap.
    let odd = text
        .lines()
        .find(|l| l.contains("target 9 took damage"))
        .unwrap();
    assert!(
        odd.contains("broke though")
            && odd.contains("did not reach it")
            && odd.contains(" m short"),
        "{odd}"
    );
    assert!(!odd.contains(" px wide"), "{odd}");
}
