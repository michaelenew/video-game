//! **Could a hand have done it?** The audit (`hunt::hand`) against the hunter's
//! own reflexes, and against inputs no hand could send.
//!
//! The first group runs the hunter exactly as `fight` does -- `Hunter::of`, a
//! card's plan, the class's hands finishing every frame -- taping each hunt,
//! and audits the tape. The rule (world-engagement §4b) is that a reflex may
//! only do what a hand could, so the honest result is whatever the audit says.
//! Those tests do not loosen a limit to pass: `KNOWN` below is the *ledger of
//! what the hands do today that no hand could*, and the ledger test fails
//! when a hunt's findings and the ledger differ, in either direction -- a
//! fix must delete its line, a new breach cannot arrive quietly.
//! `the_hunters_keep_the_rule` is the rule itself, with no ledger: it is
//! ignored, because it fails; `cargo test -p hunt --test hand -- --ignored`
//! runs it, and it passes the day the ledger is empty.

use hunt::hand::{self, Rule, Violation};
use hunt::{REACTION, plans};
use sim::replay::Tape;
use sim::species::SpeciesId;
use sim::state::Phase;
use sim::{Class, Input, World};

/// One frame as the game's local driver makes it (`tests/replay.rs`).
fn kept(w: &mut World, books: &mut regions::Ledger, inputs: [Input; 2]) {
    let mut all = [Input::default(); sim::state::MAX_PLAYERS];
    all[..2].copy_from_slice(&inputs);
    books.record(w, all);
    let (due, n) = books.due(w.frame + 1);
    w.advance_with(inputs, &due[..n]);
    books.confirm_through(w.frame, w);
}

/// Play one seat of a hunt with whatever decides its input, taping it.
fn driven(
    species: SpeciesId,
    class: Class,
    frames: u32,
    mut decide: impl FnMut(&World) -> Input,
) -> Tape {
    let mut w = World::hunt_of([class; 2], species).seated(1);
    let mut tape = Tape::begin(&w, "hand audit");
    let mut books = regions::Ledger::for_tape(&tape, &w, false);
    while w.frame < frames && matches!(w.phase, Phase::Fighting) {
        let inputs = [decide(&w), Input::default()];
        tape.record(w.frame, inputs);
        kept(&mut w, &mut books, inputs);
    }
    tape.finish(&w);
    tape
}

/// The hunter as `fight` plays it: its plan, its class's hands, a seed.
fn hunted(species: SpeciesId, class: Class, frames: u32, seed: u32) -> Tape {
    let card = plans::card(species).expect("a plan");
    let mut bot = hunt::Hunter::of(card, 0, seed, hunt::jump_apex(class));
    driven(species, class, frames, |w| {
        bot.watch(w);
        bot.act(w)
    })
}

/// The same hunt, the hunter's reflexes governed (`Hunter::governed`).
fn hunted_governed(species: SpeciesId, class: Class, frames: u32, seed: u32) -> Tape {
    let card = plans::card(species).expect("a plan");
    let mut bot = hunt::Hunter::of(card, 0, seed, hunt::jump_apex(class)).governed();
    let tape = driven(species, class, frames, |w| {
        bot.watch(w);
        bot.act(w)
    });
    let g = bot.governor().expect("governed");
    eprintln!(
        "governor {} / {} / seed {seed}: {} frames, {} presses delayed, {} taps dropped, look behind on {} frames",
        species.get().name,
        class.name(),
        tape.frames.len(),
        g.delayed,
        g.dropped,
        g.behind
    );
    tape
}

/// The hunts audited: two creatures at least, and the classes whose hands do
/// the most different things -- a sword, a shield (a guard), a mage's
/// aimed skillshots.
const HUNTS: [(SpeciesId, Class); 4] = [
    (SpeciesId::RIDGEBACK, Class::Champion),
    (SpeciesId::RIDGEBACK, Class::Bulwark),
    (SpeciesId::MIREBACK, Class::ShadowReaver),
    (SpeciesId::MANTIS, Class::Elementalist),
];

const FRAMES: u32 = 4_000;
const SEED: u32 = 7;

fn rules(found: &[Violation]) -> Vec<Rule> {
    Rule::ALL
        .iter()
        .copied()
        .filter(|r| found.iter().any(|v| v.rule == *r))
        .collect()
}

/// **What the hunters' hands do today that no hand could**, per hunt, by the
/// rules it breaks. Empty is the goal. See the module comment.
///
/// The Ridgeback's two gained `Sustained` 2026-12-23, from no change to the
/// hunters: wounded, it comes on rather than swinging at nobody from range,
/// so they are pressed for longer at a stretch.
///
/// The Mantis / Elementalist hunt lost `YawAccel` with the knockdown work
/// (the branch claude/combat-recovery): a heavy creature blow now throws the
/// hunter, so its trajectory, and which turns it makes, differ from the base
/// line's from the first fall on. No hand rule was changed.
const KNOWN: &[(SpeciesId, Class, &[Rule])] = &[
    (
        SpeciesId::RIDGEBACK,
        Class::Champion,
        &[
            Rule::Hold,
            Rule::Gap,
            Rule::Burst,
            Rule::Sustained,
            Rule::YawSpeed,
            Rule::YawAccel,
        ],
    ),
    (
        SpeciesId::RIDGEBACK,
        Class::Bulwark,
        &[
            Rule::Hold,
            Rule::Gap,
            Rule::Burst,
            Rule::Sustained,
            Rule::YawSpeed,
            Rule::YawAccel,
            Rule::PitchSpeed,
            Rule::PitchAccel,
        ],
    ),
    (
        SpeciesId::MIREBACK,
        Class::ShadowReaver,
        &[
            Rule::Hold,
            Rule::Gap,
            Rule::Burst,
            Rule::Sustained,
            Rule::YawSpeed,
            Rule::YawAccel,
            Rule::PitchSpeed,
            Rule::PitchAccel,
        ],
    ),
    (
        SpeciesId::MANTIS,
        Class::Elementalist,
        &[
            Rule::Hold,
            Rule::Gap,
            Rule::Burst,
            Rule::Sustained,
            Rule::PitchSpeed,
            Rule::PitchAccel,
        ],
    ),
];

#[test]
fn the_hunters_hands_are_audited_and_the_findings_are_the_ledger() {
    let mut wrong = Vec::new();
    for (species, class) in HUNTS {
        let tape = hunted(species, class, FRAMES, SEED);
        // The tape is the fight: it replays to where the hunt ended, so what
        // is audited is what happened.
        let text = tape.to_text();
        // `HAND_DUMP=<dir>` keeps the tapes, for `cargo run -p hunt --bin hand`.
        if let Ok(dir) = std::env::var("HAND_DUMP") {
            let name = format!("{}-{}.tape", species.get().name, class.name());
            std::fs::write(
                std::path::Path::new(&dir).join(name.replace(' ', "_")),
                &text,
            )
            .expect("dump");
        }
        let back = Tape::from_text(&text).expect("parses");
        let audit = hand::audit_tape(&back, 0).expect("the start rebuilds");
        eprintln!(
            "{} / {}:\n{}",
            species.get().name,
            class.name(),
            audit.render()
        );
        assert!(audit.frames > 600, "a hunt too short to say anything");
        let found = rules(&audit.violations);
        let known: &[Rule] = KNOWN
            .iter()
            .find(|(s, c, _)| *s == species && *c == class)
            .map_or(&[], |(_, _, r)| r);
        if found.as_slice() != known {
            wrong.push(format!(
                "{} / {}: audit found {:?}, ledger says {:?}",
                species.get().name,
                class.name(),
                found.iter().map(|r| r.name()).collect::<Vec<_>>(),
                known.iter().map(|r| r.name()).collect::<Vec<_>>()
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_governed_hunters_keep_the_rule() {
    for (species, class) in HUNTS {
        for seed in [SEED, 11, 23] {
            let tape = hunted_governed(species, class, FRAMES, seed);
            let audit = hand::audit_tape(&tape, 0).expect("the start rebuilds");
            assert!(audit.frames > 300, "a hunt too short to say anything");
            assert!(
                audit.clean(),
                "{} / {} / seed {seed}\n{}",
                species.get().name,
                class.name(),
                audit.render()
            );
        }
    }
}

#[test]
#[ignore = "fails today: the ungoverned hunters' hands break the rule (see KNOWN); the governed ones are the test above"]
fn the_hunters_keep_the_rule() {
    for (species, class) in HUNTS {
        let tape = hunted(species, class, FRAMES, SEED);
        let audit = hand::audit_tape(&tape, 0).expect("the start rebuilds");
        assert!(
            audit.clean(),
            "{} / {}\n{}",
            species.get().name,
            class.name(),
            audit.render()
        );
    }
}

// ---------------------------------------------------------------------------
// Negative: inputs no hand could send
// ---------------------------------------------------------------------------

fn held(bits: u16) -> Input {
    Input::new(bits)
}

#[test]
fn a_calm_hand_passes() {
    // A person: walks, turns the mouse along a bell, taps attack and dodge
    // at a human rate, holding each for a few frames.
    let mut inputs = Vec::new();
    let mut yaw: i32 = 0;
    for f in 0..600i32 {
        // A 90-degree turn over 12 frames, every 120 frames: a bell.
        let phase = f % 120;
        if phase < 12 {
            let t = phase as f32 / 12.0;
            let speed = (std::f32::consts::PI * t).sin() * 2.0 * 16384.0 / 12.0;
            yaw += speed as i32;
        }
        let mut bits = Input::W;
        if f % 20 < 4 {
            bits |= Input::LEFT;
        }
        if f % 90 < 3 {
            bits |= Input::SHIFT;
        }
        inputs.push(Input::aimed(bits, yaw as u16));
    }
    let found = hand::audit_inputs(&inputs, 0);
    assert!(
        found.is_empty(),
        "{:?}",
        found.iter().map(|v| v.line()).collect::<Vec<_>>()
    );
}

#[test]
fn snapped_aim_is_not_a_hand() {
    // Eight different looks, one frame each, a quarter turn apart: the
    // sparring bot's old failure, and a cheat's way of facing everything.
    let mut inputs = vec![Input::aimed(0, 0); 5];
    for k in 0..8u16 {
        inputs.push(Input::aimed(0, k.wrapping_mul(16_384)));
        inputs.push(Input::aimed(0, k.wrapping_mul(16_384)));
    }
    inputs.extend(vec![Input::aimed(0, 7u16.wrapping_mul(16_384)); 5]);
    let found = hand::audit_inputs(&inputs, 100);
    assert!(
        found.iter().any(|v| v.rule == Rule::YawSpeed),
        "a 90-degree frame passed"
    );
    assert!(found.iter().any(|v| v.rule == Rule::YawAccel));
    assert!(
        found.iter().all(|v| v.frame >= 100),
        "frames are the world's"
    );
    // And the wrap is a short way round, not 359 degrees: a fine turn across
    // the seam is nothing.
    let across: Vec<Input> = (0..20u32)
        .map(|f| Input::aimed(0, (65_530u32 + f * 40) as u16))
        .collect();
    assert!(hand::audit_inputs(&across, 0).is_empty());
}

#[test]
fn a_pitch_snap_is_not_a_hand() {
    let mut inputs = vec![Input::looking_at(0, 0, 0); 5];
    inputs.extend(vec![Input::looking_at(0, 0, 9_000); 5]);
    let found = hand::audit_inputs(&inputs, 0);
    assert!(found.iter().any(|v| v.rule == Rule::PitchSpeed));
}

#[test]
fn mashing_thirty_a_second_is_not_a_hand() {
    // One frame down, one frame up, on one button, for two seconds.
    let inputs: Vec<Input> = (0..120)
        .map(|f| held(if f % 2 == 0 { Input::LEFT } else { 0 }))
        .collect();
    let found = hand::audit_inputs(&inputs, 0);
    for rule in [Rule::Hold, Rule::Gap, Rule::Burst, Rule::Sustained] {
        assert!(found.iter().any(|v| v.rule == rule), "{rule:?} passed");
    }
    // A slower mash: every fourth frame, held two (15 a second) still breaks
    // the rates while breaking neither the hold nor the gap.
    let inputs: Vec<Input> = (0..120)
        .map(|f| held(if f % 4 < 2 { Input::LEFT } else { 0 }))
        .collect();
    let found = hand::audit_inputs(&inputs, 0);
    assert!(found.iter().any(|v| v.rule == Rule::Burst));
    assert!(found.iter().any(|v| v.rule == Rule::Sustained));
    assert!(
        !found
            .iter()
            .any(|v| v.rule == Rule::Hold || v.rule == Rule::Gap)
    );
}

#[test]
fn alternating_buttons_beat_the_per_button_cap_and_not_the_total() {
    // Four buttons in turn, each every 16 frames (3.75 a second each, 15 in
    // all): no one button is over its rate; the hand is.
    let buttons = [Input::LEFT, Input::RIGHT, Input::MIDDLE, Input::SPECIAL];
    let inputs: Vec<Input> = (0..180)
        .map(|f| {
            let slot = (f / 4) % 4;
            held(if f % 4 < 3 { buttons[slot] } else { 0 })
        })
        .collect();
    let found = hand::audit_inputs(&inputs, 0);
    assert!(found.iter().any(|v| v.rule == Rule::Total), "{found:?}");
}

#[test]
fn a_chord_of_five_is_not_a_hand() {
    let mut inputs = vec![held(0); 5];
    inputs.extend(vec![
        held(
            Input::SHIFT | Input::SPACE | Input::LEFT | Input::W | Input::MIDDLE
        );
        5
    ]);
    let found = hand::audit_inputs(&inputs, 0);
    assert!(found.iter().any(|v| v.rule == Rule::Chord));
}

/// A tape of a player who stands still and answers a wind-up. `lag` frames
/// after the world first shows one, it dodges: held four frames, then up.
fn answering(species: SpeciesId, class: Class, lag: usize) -> Tape {
    // Whether any creature is winding up, in each world seen so far.
    let mut seen: Vec<bool> = Vec::new();
    let mut up_until = 0u32;
    let mut cool = 0u32;
    driven(species, class, 3_000, |w| {
        let winding = w
            .monsters
            .iter()
            .flatten()
            .any(|m| matches!(m.doing, sim::monster::Doing::Startup { .. }));
        seen.push(winding);
        let now = seen.len() - 1;
        let edge = |k: usize| seen[k] && (k == 0 || !seen[k - 1]);
        let mut bits = 0;
        if now >= lag && edge(now - lag) && w.frame >= cool {
            up_until = w.frame + 4;
            cool = w.frame + 12;
        }
        if w.frame < up_until {
            bits |= Input::SHIFT;
        }
        Input::new(bits)
    })
}

#[test]
fn dodging_on_the_windup_frame_is_not_a_hand() {
    // The cheat: it reads the world as it is, this frame, and dodges on the
    // frame the wind-up first shows. Nothing else is wrong with its inputs.
    let tape = answering(SpeciesId::RIDGEBACK, Class::Champion, 0);
    let audit = hand::audit_tape(&tape, 0).expect("rebuilds");
    eprintln!("{}", audit.render());
    assert!(audit.windups >= 5, "the creature never wound up");
    assert!(
        audit
            .violations
            .iter()
            .all(|v| v.rule == Rule::EarlyDefence),
        "only the reaction should be wrong:\n{}",
        audit.render()
    );
    assert!(audit.count(Rule::EarlyDefence) >= 3, "{}", audit.render());
}

#[test]
fn the_same_dodge_a_reaction_late_is_a_hand() {
    // The control: the very same bot, reading the world REACTION frames old,
    // is clean. The audit is charging the delay, not the dodging.
    let tape = answering(SpeciesId::RIDGEBACK, Class::Champion, REACTION);
    let audit = hand::audit_tape(&tape, 0).expect("rebuilds");
    eprintln!("{}", audit.render());
    assert!(audit.windups >= 5);
    assert!(audit.defensive >= 3, "it never dodged");
    assert!(audit.clean(), "{}", audit.render());
}

#[test]
fn the_reaction_test_is_chance_aware() {
    // Dodging all the time is early for nearly every wind-up -- and is what
    // chance gives. A press every 14 frames, 30 wind-ups at random places:
    // not charged.
    let inputs: Vec<Input> = (0..3_000u32)
        .map(|f| held(if f % 14 < 3 { Input::SHIFT } else { 0 }))
        .collect();
    let starts: Vec<u32> = (0..30).map(|k| 100 + k * 97).collect();
    let mut audit = hand::Audit::default();
    hand::reaction(&mut audit, &inputs, 0, &starts, Some(Class::Champion));
    assert!(audit.early > 0, "the premise: some are early by chance");
    assert!(
        audit.count(Rule::EarlyDefence) == 0,
        "{} early, {:.1} allowed",
        audit.early,
        audit.allowed_early
    );
}

// ---------------------------------------------------------------------------
// What the governor costs the hunters
// ---------------------------------------------------------------------------

/// A hunt's outcome through the hunter's own report, governed or not.
fn reported(species: SpeciesId, class: Class, governed: bool, seed: u32) -> hunt::Report {
    let card = plans::card(species).expect("a plan");
    hunt::play_card_in_with(
        card,
        None,
        0,
        [class; sim::state::MAX_PLAYERS],
        1,
        18_000,
        seed,
        governed,
        |_| {},
    )
}

/// **Governed against not, each hunt, three seeds**: kill or not, frames to
/// kill, damage dealt and taken, swings that connected. Printed, with
/// `cargo test -p hunt --test hand the_governors_cost -- --nocapture`. A
/// hunter that loses once its hands are a hand's is a finding about the
/// reflexes (a person playing through them would lose too), not a number to
/// tune away by loosening a limit; so this asserts only that the governor
/// changed something.
#[test]
fn the_governors_cost_is_reported() {
    let mut table = String::from(
        "hunt                         seed | free: outcome   frames dealt taken swing/hit | hand: outcome   frames dealt taken swing/hit\n",
    );
    let mut differs = false;
    for (species, class) in HUNTS {
        for seed in [SEED, 11, 23] {
            let free = reported(species, class, false, seed);
            let hand = reported(species, class, true, seed);
            differs |= free.frames != hand.frames || free.taken != hand.taken;
            let row = |r: &hunt::Report| {
                format!(
                    "{:<12} {:>6} {:>5} {:>5} {:>4}/{:<4}",
                    format!("{:?}", r.outcome),
                    r.frames,
                    r.dealt,
                    r.taken,
                    r.swings,
                    r.connected
                )
            };
            table.push_str(&format!(
                "{:<28} {:>4} | {} | {}\n",
                format!("{} / {}", species.get().name, class.name()),
                seed,
                row(&free),
                row(&hand),
            ));
        }
    }
    eprintln!("{table}");
    assert!(differs, "the governor changed nothing");
}
