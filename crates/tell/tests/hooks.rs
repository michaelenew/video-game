//! The narrator with the sheet's hooks: three layers in order, the five
//! cheap additions and their switches, the token count, and the safety and
//! help readers.

use hunt::course::{Skill, run};
use sim::arena::ArenaId;
use sim::class::Class;
use sim::input::Input;
use sim::replay::Tape;
use sim::state::World;
use tell::hooks::narrate;
use tell::narrate::{Options, RunBy};

fn sword() -> Tape {
    run(0, Skill::Good, 60 * 90).tape
}

fn told(o: &Options) -> String {
    narrate(&sword(), o).expect("replays")
}

/// The default's odd things: a clause with a measurement in pixels or percent
/// must be one of these (bands.rs), never an ordinary beat's.
const ODD: [&str; 8] = [
    "far from the middle",
    "(small)",
    "(a speck)",
    "covers",
    "off the screen",
    "tip was",
    "in clear view for only",
    "not in clear view",
];

#[test]
fn a_blow_is_told_as_the_verb_story_then_the_world_and_only_the_odd_measured() {
    let text = told(&Options::default());
    let blow = text
        .lines()
        .find(|l| l.starts_with("At 1.0 s they struck target 1"))
        .expect("the first blow");
    // The head and the verbs, then what the verb was new for, then what came
    // back: each a sentence of its own, with no measurement of an ordinary
    // thing in any of them.
    let (head, rest) = blow.split_once(": ").expect("a head and its verbs");
    assert!(head.contains("struck target 1"));
    let beat = rest.split(" Next:").next().unwrap();
    let sentences: Vec<&str> = beat.split(". ").collect();
    let at = |needle: &str| sentences.iter().position(|c| c.contains(needle));
    let verbs = at("they ").expect("verbs");
    let news = at("the first use of");
    let world = at("broke").expect("the world");
    assert!(verbs < world, "{blow}");
    assert!(news.is_none_or(|n| verbs < n && n < world), "{blow}");
    assert!(!beat.contains(" px") && !beat.contains(" %") && !beat.contains("the volume ended"));
    // Anywhere in the default, a pixel or a percent is only ever an odd one.
    for sentence in text.split(". ") {
        if sentence.contains(" px") || sentence.contains(" %") {
            assert!(
                ODD.iter().any(|o| sentence.contains(o)),
                "an ordinary measurement told: {sentence}"
            );
        }
    }
}

#[test]
fn each_addition_switches_off() {
    let on = told(&Options::default());
    assert!(on.contains("first use of"), "{on}");
    assert!(on.contains("Help counted"), "{on}");
    assert!(on.contains("It was a scripted run"), "{on}");
    let detailed = Options {
        detail: true,
        ..Options::default()
    };
    let on = told(&detailed);
    assert!(
        on.contains("in clear view") || on.contains("on the screen and clear"),
        "{on}"
    );
    assert!(on.contains("stand still"), "{on}");
    let off = |o: Options| narrate(&sword(), &o).unwrap();
    let no_dev = off(Options {
        development: false,
        ..Options::default()
    });
    assert!(!no_dev.contains("first use of"), "{no_dev}");
    let no_plan = off(Options {
        plan: false,
        ..detailed.clone()
    });
    assert!(
        !no_plan.contains("on the screen and clear for"),
        "{no_plan}"
    );
    let no_safety = off(Options {
        safety: false,
        ..detailed.clone()
    });
    assert!(!no_safety.contains("stand still"), "{no_safety}");
    let no_help = off(Options {
        help: false,
        ..Options::default()
    });
    assert!(!no_help.contains("Help counted"), "{no_help}");
}

#[test]
fn whose_run_it_is_comes_from_the_tape_unless_told() {
    let script = told(&Options::default());
    assert!(script.contains("a scripted run"));
    let bot = told(&Options {
        run_by: Some(RunBy::Bot),
        ..Options::default()
    });
    assert!(bot.contains("a bot's run") && !bot.contains("a scripted run"));
    let first = told(&Options {
        run_by: Some(RunBy::FirstAttempt),
        ..Options::default()
    });
    assert!(first.contains("a first attempt"));
    // A tape from anywhere else names no hand.
    let mut tape = sword();
    tape.build = "somewhere else".to_string();
    let unknown = narrate(&tape, &Options::default()).unwrap();
    assert!(unknown.contains("a run of unnamed hand"), "{unknown}");
    assert_eq!(RunBy::parse("first-attempt"), Some(RunBy::FirstAttempt));
    assert_eq!(RunBy::parse("nobody"), None);
}

#[test]
fn the_last_line_counts_its_tokens_and_the_count_is_near_a_quarter_of_the_characters() {
    let text = told(&Options::default());
    let last = text.lines().last().unwrap();
    let n: usize = last
        .split(", about ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("a token count");
    let lines: usize = last
        .split('[')
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("a line count");
    assert_eq!(
        lines,
        text.lines().count(),
        "the last line counts its lines"
    );
    let quarter = text.chars().count() / 4;
    assert!(
        n.abs_diff(quarter) * 10 <= quarter,
        "said {n}, a quarter of the text is {quarter}"
    );
}

#[test]
fn the_default_is_short_and_detail_keeps_every_cause() {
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
    assert!(short.len() < long.len());
    // No line of the default passes a few hundred characters per clause group.
    assert!(short.lines().all(|l| l.chars().count() < 900), "{short}");
    // A blow keeps its cause; its gap and its place on the screen are the
    // detail's, the default tells them only where they were odd.
    assert!(short.contains("broke"), "{short}");
    for needle in ["the volume ended", "px across", "%"] {
        assert!(long.contains(needle), "{needle} missing: {long}");
    }
    for needle in ["the volume ended", "px across"] {
        assert!(
            !short.contains(needle),
            "{needle} told of an ordinary beat: {short}"
        );
    }
    // Detail has what the short form leaves out.
    assert!(long.contains("the sheet says of it"), "{long}");
    assert!(long.contains("reach "), "{long}");
}

#[test]
fn a_press_made_early_is_counted_as_the_jump_buffer_fired() {
    // Jump, and while falling press the button again and again; the press
    // kept for the landing jumps her on arrival.
    let mut w = World::versus_in([Class::Champion, Class::Champion], ArenaId::PROVING_GROUND);
    let mut tape = Tape::begin(&w, "tell test");
    let mut push = |w: &mut World, bits: u16| {
        let inputs = [Input::aimed(bits, 0), Input::default()];
        tape.record(w.frame, inputs);
        w.advance(inputs);
    };
    for _ in 0..8 {
        push(&mut w, 0);
    }
    push(&mut w, Input::SPACE);
    let mut presses = 0;
    for _ in 0..200 {
        // Hold the button from half a metre above the floor on the way down:
        // a press the landing finds waiting for it.
        let p = &w.players[0];
        let low = !p.grounded && p.vel.y.raw() < 0 && p.pos.y.raw() < 32768;
        if low && presses == 0 {
            presses = 1;
        }
        // ... and keep it down through the landing and a few frames after.
        let held = presses > 0 && presses < 12;
        if presses > 0 {
            presses += 1;
        }
        push(&mut w, if held { Input::SPACE } else { 0 });
    }
    assert!(presses > 0);
    let text = narrate(&tape, &Options::default()).unwrap();
    assert!(text.contains("Help counted"), "no help line at all: {text}");
    let counted: u32 = text
        .split("jump buffer ")
        .nth(1)
        .and_then(|r| r.split(',').next())
        .and_then(|n| n.parse().ok())
        .expect("a count");
    assert!(counted >= 1, "the buffer was never seen to fire: {text}");
}

#[test]
fn standing_still_on_a_flat_floor_has_no_limit_and_a_section_clock_is_told() {
    let w = World::yard([Class::Champion], 0);
    let mut probes = 0;
    let said = tell::safety::limit(&w, 0, &mut probes, true).expect("on the floor");
    assert!(said.contains("without limit"), "{said}");
    assert_eq!(
        probes, 0,
        "nothing moves in a plain yard, so nothing is stepped"
    );
    // Some course has a section whose clock runs out; find one.
    let timed = (0..sim::targetcourses::COURSES.len())
        .map(|n| World::yard([sim::targetcourses::COURSES[n].class], n))
        .find(|w| w.section_time().is_some());
    if let Some(w) = timed {
        let said = tell::safety::limit(&w, 0, &mut probes, true).expect("on the floor");
        assert!(said.contains("clock"), "{said}");
    }
}

#[test]
fn a_moving_floor_is_stepped_on_in_a_copy_and_the_copy_is_bounded() {
    let mut probes = 0;
    let mut stepped = 0;
    for stage in sim::versus::STAGES {
        if sim::versus::drifts(stage.arena).is_empty() {
            continue;
        }
        let w = World::versus_in([Class::Champion, Class::Champion], stage.arena);
        let before = probes;
        let _ = tell::safety::limit(&w, 0, &mut probes, true);
        stepped += (probes - before) as usize;
    }
    assert!(stepped > 0, "no stage with a moving box was probed");
    assert!(probes <= tell::safety::MOST_PROBES);
}

/// The nth course (from 1) of a class, as `tell course <class> <n>` finds it.
fn course_of(class: Class, nth: usize) -> Tape {
    let n = sim::targetcourses::COURSES
        .iter()
        .enumerate()
        .filter(|(_, c)| c.class == class)
        .map(|(i, _)| i)
        .nth(nth - 1)
        .expect("that many courses");
    run(n, Skill::Good, 60 * 90).tape
}

#[test]
fn every_blow_prints_a_gap_or_says_why_it_cannot() {
    for (class, nth) in [
        (Class::Champion, 2),
        (Class::Elementalist, 1),
        (Class::BloodMage, 2),
        (Class::ShadowReaver, 3),
        (Class::DualMage, 1),
    ] {
        let all = Options {
            detail: true,
            ..Options::default()
        };
        let text = narrate(&course_of(class, nth), &all).unwrap();
        for line in text
            .lines()
            .filter(|l| l.contains(" they struck ") || l.contains(" took damage"))
        {
            assert!(
                line.contains("The volume ended")
                    || line.contains("the volume ended")
                    || line.contains("The move has no volume")
                    || line.contains("the move has no volume")
                    || line.contains("there is no gap to tell")
                    || line.contains("no volume to measure against")
                    || line.contains("while it was out its volume came no nearer"),
                "{class:?} {nth}: a blow with no gap: {line}"
            );
        }
    }
}

#[test]
fn a_blow_from_outside_its_volume_is_flagged_in_metres() {
    // The Champion's Shockwave lands with its volume well short of the
    // target's middle.
    let text = narrate(&course_of(Class::Champion, 2), &Options::default()).unwrap();
    let line = text
        .lines()
        .find(|l| l.contains("did not reach it") && l.contains("took damage"))
        .expect("a blow struck from outside its volume");
    assert!(
        line.contains(" broke though ")
            && line.contains("its volume ended ")
            && line.contains(" m short"),
        "{line}"
    );
    // A move with no volume says so and says how far the target was.
    let fissure = narrate(&course_of(Class::Elementalist, 1), &Options::default()).unwrap();
    assert!(
        fissure.contains("did not reach it: its reach of"),
        "{fissure}"
    );
}

#[test]
fn a_weapon_tip_far_from_the_target_on_the_screen_is_flagged() {
    let text = narrate(&course_of(Class::BloodMage, 2), &Options::default()).unwrap();
    assert!(
        text.contains("px from its middle on the screen (over a quarter of the screen's width)"),
        "{text}"
    );
    // And an off-screen target says which side.
    assert!(
        text.contains("the target was off the screen, below the bottom edge")
            || text.contains("off the screen, "),
        "{text}"
    );
    // The flag is off for a tip near the middle, and the default says nothing
    // of that tip at all (it is told in detail).
    let near = narrate(&sword(), &Options::default()).unwrap();
    assert!(!near.contains("the weapon's tip was"), "{near}");
    let near = narrate(
        &sword(),
        &Options {
            detail: true,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(
        near.contains("the weapon's tip was") && !near.contains("over a quarter"),
        "{near}"
    );
}

#[test]
fn the_default_of_the_longest_course_costs_what_it_is_budgeted() {
    // The trial course, 14.5 s: the coordinator's budget is about 40 lines and
    // 2,500 tokens for 20 s, so about 29 lines and 1,800 tokens for this one
    // (it is dense, a blow every 0.5 s, so a margin is allowed).
    let tape = run(20, Skill::Good, 60 * 90).tape;
    let text = narrate(&tape, &Options::default()).expect("replays");
    let lines = text.lines().count();
    let tokens = (text.chars().count() + 60) / 4;
    assert!(lines <= 30, "{lines} lines");
    assert!(tokens <= 2500, "{tokens} tokens");
    // Several targets struck by one blow are told once, then only what differs.
    assert!(!text.contains("1 blows left"), "{text}");
}

#[test]
fn a_target_broken_through_no_volume_says_what_broke_it() {
    // Whatever the blow's own table has (no volume, or one that fell short),
    // a target that broke is told what reached it, in one clause, or the
    // narration says plainly that the simulation does not say. Never silent.
    let mut said = 0;
    for (class, nth) in [
        (Class::Champion, 2),
        (Class::Elementalist, 1),
        (Class::BloodMage, 2),
        (Class::ShadowReaver, 3),
        (Class::DualMage, 1),
    ] {
        let text = narrate(&course_of(class, nth), &Options::default()).unwrap();
        for line in text
            .lines()
            .filter(|l| l.contains(" they struck ") || l.contains(" took damage"))
        {
            let outside = line.contains("the move has no volume")
                || line.contains("did not reach it")
                || line.contains("own volume ended");
            if outside && line.contains(" broke") {
                assert!(
                    (line.contains(", and the ") && line.contains(", whose volume reached "))
                        || line.contains("the simulation does not say what broke it"),
                    "{class:?} {nth}: a break from outside with no cause: {line}"
                );
                said += 1;
            }
        }
    }
    assert!(said > 0, "no break from outside a volume was probed");
}

#[test]
fn the_sentence_shapes_cost_at_most_a_fifth_more_and_never_vary_by_chance() {
    // Champion 2 told as one clause chain was 1,869 tokens; short sentences
    // with their connecting words may not cost more than 20 % over that.
    let tape = course_of(Class::Champion, 2);
    let text = narrate(&tape, &Options::default()).unwrap();
    let tokens = (text.chars().count() + 60) / 4;
    assert!(tokens <= 1869 * 12 / 10, "{tokens} tokens");
    // The shape is chosen from the facts: the same tape, the same words.
    assert_eq!(text, narrate(&tape, &Options::default()).unwrap());
    // And the shapes are there: a gap led with, a blow close behind another.
    assert!(
        text.contains(" broke though ") && text.contains(" did not reach it: its volume ended ")
    );
    assert!(text.contains(" broke too, though the Shockwave's own volume ended "));
    assert!(text.contains("Then, at ") || text.contains("A moment later, at "));
}

#[test]
fn the_reaver_account_says_plainly_that_target_3_broke_though_the_move_did_not_reach_it() {
    let text = narrate(&course_of(Class::ShadowReaver, 1), &Options::default()).unwrap();
    assert!(
        text.contains(
            "Target 3 broke though the Plunge did not reach it: its reach of 1.4 m ended 1.0 m short, and the shadow ring, whose volume reached 3.5 m, broke it."
        ),
        "{text}"
    );
    assert!(!text.contains("From 1.0 m outside"), "{text}");
}

#[test]
fn thousand_cuts_travel_does_not_spend_a_rush() {
    let text = told(&Options::default());
    assert!(text.contains("Thousand Cuts"), "{text}");
    assert!(!text.contains("first use of the Rush"), "{text}");
    assert!(!text.contains("then rushed"), "{text}");
}

#[test]
fn a_break_beyond_the_sword_is_not_credited_to_it() {
    let tape = run(0, Skill::Beginner, 60 * 8).tape;
    for detail in [false, true] {
        let (text, facts) = tell::hooks::narrate_facts(
            &tape,
            &Options {
                detail,
                ..Options::default()
            },
        )
        .unwrap();
        for target in [2, 3] {
            let broken = facts.breaks.iter().find(|b| b.target == target).unwrap();
            assert_eq!(
                broken.by, None,
                "an out-of-reach move must not be a spot-check answer"
            );
            let line = text
                .lines()
                .find(|l| l.contains(&format!("target {target} took damage")))
                .unwrap_or_else(|| panic!("{text}"));
            assert!(!line.contains("they struck"), "{line}");
            assert!(
                line.contains("the simulation does not say what broke it"),
                "{line}"
            );
        }
    }
}
