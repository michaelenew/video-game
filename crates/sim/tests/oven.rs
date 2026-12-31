//! The Oven: the live tuning store and its bake.
//!
//! These live in their own test binary on purpose. Cargo runs each target as a
//! separate process, so the mutating tests below cannot reach the store that
//! `combat.rs` and `feel.rs` are reading — a global that tests mutate is a
//! source of flakes that only show up under load, which is the worst kind.

use sim::class::{ALL_CLASSES, Class};
use sim::oven::{self, AirField, Knob, MonsterField, MoveField, Scalar, Unit};
use sim::{Input, World};
use std::sync::{Mutex, MutexGuard};

/// Held by every test that reads or writes the live store.
///
/// Separate binaries keep the mutating tests away from `combat.rs` and
/// `feel.rs`, which is why this file exists -- but they do not keep them away
/// from *each other*. Tests inside one binary run in parallel, so "nothing is
/// dirty" and "editing the oven makes it dirty" were racing, and the loser
/// failed roughly one run in fifteen under load. A lock is the honest answer:
/// there is one store, and two tests that disagree about its contents cannot
/// both be right at the same instant.
static STORE: Mutex<()> = Mutex::new(());

fn the_store() -> MutexGuard<'static, ()> {
    // A panicking test poisons the lock, and the second failure would then be
    // reported instead of the first. The store is put back either way.
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_registry_covers_every_stored_value() {
    // If these ever disagree, `emit` writes arrays of the wrong length and the
    // generated file stops compiling -- which is a good failure, but a worse
    // error message than this one.
    let species: usize = sim::species::all().map(|s| s.knob_count()).sum();
    assert_eq!(
        oven::all_knobs().len(),
        oven::SCALAR_COUNT + oven::AIR_COUNT + oven::MOVE_COUNT + oven::VIEW_COUNT + species
    );
    assert_eq!(oven::ViewKnob::ALL.len(), oven::VIEW_COUNT);
    assert_eq!(Scalar::ALL.len(), oven::SCALAR_COUNT);
    assert_eq!(AirField::ALL.len() * oven::CLASSES, oven::AIR_COUNT);
    // Move storage is packed to each class's own slot count now -- the
    // Champion has ten and everyone else three -- so the width is a sum rather
    // than a product.
    assert_eq!(
        MoveField::ALL.len() * sim::moves::TOTAL_SLOTS,
        oven::MOVE_COUNT
    );
    // Every species' store: its baked file holds exactly its knobs, and they
    // fit the room the Oven keeps for one.
    for s in sim::species::all() {
        // A species that brings a pack keeps the pack's own numbers and a
        // row per kind of critter after its moves (`docs/design/critters.md`).
        let pack = s.pack.map_or(0, |p| {
            sim::pack::PackKnob::ALL.len() + p.kinds.len() * sim::critter::CritterField::ALL.len()
        });
        // And what it brings to the fight, after that: the senses row if it
        // has one, a row per hazard kind, a row per defended thing
        // (`docs/design/hazards.md`).
        let fight = if s.fight.row {
            sim::species::FightField::ALL.len()
        } else {
            0
        } + s.fight.hazards.len() * sim::hazard::HazardField::ALL.len()
            + s.fight.objectives.len() * sim::objective::ObjectiveField::ALL.len();
        // And last, for a species with a body, how it gets up and down
        // (`sim::climb`).
        let climb = if s.has_body() {
            sim::climb::ClimbField::ALL.len()
        } else {
            0
        };
        assert_eq!(
            s.knob_count(),
            sim::species::Common::ALL.len()
                + s.own.len()
                + s.moves.len() * MonsterField::ALL.len()
                + pack
                + fight
                + climb,
        );
        assert_eq!(
            s.tuned.len(),
            s.knob_count(),
            "{}'s tuned.rs holds {} numbers for {} knobs -- run `cargo run -p sim --bin bake_tuning`",
            s.name,
            s.tuned.len(),
            s.knob_count()
        );
        assert!(
            s.knob_count() <= oven::MAX_SPECIES_KNOBS,
            "{} has too many knobs",
            s.name
        );
        assert_eq!(oven::species_knobs(s).len(), s.knob_count());
    }
}

#[test]
fn every_knob_has_a_unique_id() {
    // Ids are what search matches and what labels each line of the baked file.
    // Two knobs sharing one would make a diff ambiguous about which number moved.
    let knobs = oven::all_knobs();
    let mut ids: Vec<String> = knobs.iter().map(|k| k.id()).collect();
    ids.sort();
    let before = ids.len();
    ids.dedup();
    assert_eq!(before, ids.len(), "duplicate knob id");
}

#[test]
fn every_knob_starts_inside_its_own_range() {
    let _store = the_store();
    // A value outside its slider range means the range is wrong, since the
    // committed value is by definition one someone chose.
    for knob in oven::all_knobs() {
        let (lo, hi) = knob.range();
        let v = knob.raw();
        assert!(
            v >= lo && v <= hi,
            "{} is {} but its range is {lo}..={hi}",
            knob.id(),
            v
        );
    }
}

#[test]
fn the_committed_files_are_what_the_oven_would_write() {
    let _store = the_store();
    // Catches a hand-edited `tuned.rs`, and catches a bake that wrote the file
    // but did not get committed. Either one leaves the repository saying
    // something the game does not do. Every file the bake writes: the shared
    // one, and each species' own.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    for (rel, wanted) in oven::baked_files() {
        let on_disk = std::fs::read_to_string(format!("{root}{rel}"))
            .unwrap_or_else(|e| panic!("{rel} is not readable: {e}"));
        if on_disk != wanted {
            // Report the first difference rather than both files: a
            // whole-file diff of three hundred lines in an assertion message
            // helps nobody.
            let first = on_disk
                .lines()
                .zip(wanted.lines())
                .position(|(a, b)| a != b)
                .unwrap_or(on_disk.lines().count().min(wanted.lines().count()));
            panic!(
                "{rel} is out of step with the Oven at line {} -- run \
                 `cargo run -p sim --bin bake_tuning`\n  on disk: {:?}\n  wanted:  {:?}",
                first + 1,
                on_disk.lines().nth(first),
                wanted.lines().nth(first)
            );
        }
    }
}

#[test]
fn nothing_is_dirty_before_anything_is_touched() {
    let _store = the_store();
    assert!(!oven::is_dirty());
    for knob in oven::all_knobs() {
        assert!(!knob.is_dirty(), "{} starts dirty", knob.id());
    }
}

#[test]
fn fixed_point_values_display_without_floating_point() {
    // The Oven lives inside `sim`, which is float-free as a determinism
    // guarantee. Showing a value to a person must not be the thing that breaks
    // it, so the conversion is integer arithmetic and this checks it is right.
    assert_eq!(Unit::Fixed.show(65536), "1");
    assert_eq!(Unit::Fixed.show(32768), "0.5");
    assert_eq!(Unit::Fixed.show(-65536), "-1");
    assert_eq!(Unit::Fixed.show(458752), "7");
    assert_eq!(Unit::Frames.show(14), "14");
    assert_eq!(Unit::Flag.show(0), "off");
}

/// Everything that writes to the store, in one test.
///
/// One writer, and it puts the store back when it is done. That was once the
/// whole story, on the reasoning that a single mutating test cannot race
/// itself -- which was true, and missed that the *readers* race it. They take
/// `the_store` too now.
#[test]
fn editing_the_oven_changes_the_game_and_can_be_undone() {
    let _store = the_store();
    let knob = Knob::Move(Class::Bulwark, 0, MoveField::Startup);
    let original = knob.raw();

    // The value the simulation reads is the value the palette writes.
    knob.set_raw(original + 9);
    assert_eq!(
        sim::moves::get(Class::Bulwark, 0).startup as i32,
        original + 9
    );
    assert!(knob.is_dirty() && oven::is_dirty());

    // And it actually changes play: a slower poke takes longer to become active.
    let frames_to_active = |_: ()| {
        let mut w = World::new();
        for f in 0..60u32 {
            w.advance([Input::new(Input::LEFT), Input::default()]);
            if matches!(w.players[0].action, sim::state::Action::Active { .. }) {
                return f;
            }
        }
        u32::MAX
    };
    let slow = frames_to_active(());
    oven::reset_to_baked();
    let quick = frames_to_active(());
    assert!(
        slow > quick,
        "adding nine frames of startup did not delay the hitbox: {slow} against {quick}"
    );

    assert!(!oven::is_dirty(), "reset left the store dirty");
    assert_eq!(knob.raw(), original);
}

#[test]
fn the_tuning_is_part_of_the_desync_checksum() {
    let _store = the_store();
    // Tuning is a rule rather than state, so rollback never carries it. Two
    // peers tuned differently would otherwise diverge silently and look like a
    // netcode bug; this is what turns that into an immediate desync.
    let w = World::new();
    let before = w.checksum();

    let knob = Knob::Scalar(Scalar::MoveSpeed);
    let original = knob.raw();
    knob.set_raw(original + 1000);
    let after = w.checksum();
    knob.set_raw(original);

    assert_ne!(
        before, after,
        "changing the tuning left the checksum alone, so a mistuned peer would desync silently"
    );
    assert_eq!(before, w.checksum(), "checksum did not come back");
}

#[test]
fn families_group_the_way_a_person_would_look_for_them() {
    // Three hundred numbers need families to be navigable at all. Each move
    // gets its own, named for the move and **for the key that throws it**,
    // because "Bulwark · Bash" is how someone asks for it and "which button is
    // this" is the next thing they ask.
    let knobs = oven::all_knobs();
    let families: Vec<String> = knobs.iter().map(|k| k.family()).collect();
    for expected in [
        "Movement",
        "Air",
        "Defence",
        "Match",
        "Bulwark · Bash [LMB]",
        "Bulwark · Grapple [Q]",
    ] {
        assert!(
            families.iter().any(|f| f == expected),
            "no family called {expected}"
        );
    }
    for class in ALL_CLASSES {
        assert!(
            families
                .iter()
                .any(|f| f == &format!("Air · {}", class.name())),
            "{} has no air family",
            class.name()
        );
    }
}

#[test]
fn each_family_is_collected_once() {
    // The palette draws one collapsing header per family and keys it by name,
    // so a family appearing twice is a duplicate widget — which is exactly what
    // happened when two air scalars were appended to the end of the registry
    // and the grouping assumed families were contiguous.
    let all = oven::all_knobs();
    let groups = oven::grouped(&all);

    let mut names: Vec<&String> = groups.iter().map(|(name, _)| name).collect();
    let before = names.len();
    names.sort();
    names.dedup();
    assert_eq!(before, names.len(), "a family is listed more than once");

    let total: usize = groups.iter().map(|(_, members)| members.len()).sum();
    assert_eq!(total, all.len(), "grouping lost or duplicated a knob");
}

#[test]
fn a_family_is_gathered_even_when_its_knobs_are_scattered() {
    // The property that matters, stated directly: appending a knob to the end
    // of the registry — which is what keeps every baked index valid — must not
    // split its family in the palette.
    let all = oven::all_knobs();
    let air: Vec<Knob> = all
        .iter()
        .copied()
        .filter(|k| k.family() == "Air")
        .collect();
    assert!(air.len() > 2, "not enough air scalars to be a real test");

    // They are genuinely not adjacent, or this would prove nothing.
    let positions: Vec<usize> = all
        .iter()
        .enumerate()
        .filter(|(_, k)| k.family() == "Air")
        .map(|(i, _)| i)
        .collect();
    let contiguous = positions.windows(2).all(|w| w[1] == w[0] + 1);
    assert!(
        !contiguous,
        "the air knobs are contiguous, so this test is not exercising the bug"
    );

    let groups = oven::grouped(&all);
    let found = groups
        .iter()
        .filter(|(name, _)| name == "Air")
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "the Air family was split across headers");
    assert_eq!(found[0].1.len(), air.len(), "the Air family lost a knob");
}

#[test]
fn moving_a_camera_knob_is_a_change_to_the_simulation() {
    let _store = the_store();
    // This used to assert the opposite, and the reversal is the point.
    //
    // A camera decides what you *see*, so for a while these were kept out of
    // the checksum and two people could play each other with different framing,
    // the way they already play at different fields of view. That held exactly
    // as long as aiming did not go through the camera.
    //
    // It does now: the crosshair is the aim, so the ray that decides where an
    // ability lands starts at the eye, and where the eye sits is these numbers.
    // Two peers framing the fight differently would place a fire pillar in
    // different spots and neither would be wrong -- which is the quiet
    // divergence this checksum exists to turn into a loud one.
    let w = World::new();
    let before = w.checksum();
    let knob = Knob::View(oven::ViewKnob::FeetNeutral);
    let original = knob.raw();
    knob.set_raw(original + 7);
    assert_ne!(
        before,
        w.checksum(),
        "moving a camera knob left the checksum alone, so a peer framing the game \
         differently would aim differently and neither of them would find out"
    );
    assert!(knob.is_dirty(), "the camera knob did not take");
    knob.set_raw(original);
    assert_eq!(before, w.checksum(), "putting it back did not put it back");
}

/// **The hash a checksum folds in is never an old one**: after every way the
/// Oven is written -- each store's own knob, a match's edits taken up and put
/// down, everything put back -- it is what reading every knob gives.
#[test]
fn the_kept_hash_follows_every_write() {
    let _held = the_store();
    let same = |what: &str| assert_eq!(oven::base_hash(), oven::base_hash_now(), "{what}");
    same("as baked");
    let baked = oven::base_hash();
    let id = sim::species::SpeciesId::RIDGEBACK;
    oven::set_scalar(Scalar::ALL[0], oven::scalar(Scalar::ALL[0]) + 1);
    same("a scalar");
    oven::set_air(Class::Champion, AirField::ALL[0], 7);
    same("the air");
    oven::set_move_field(Class::Champion, 0, MoveField::ALL[0], 7);
    same("a move");
    oven::set_view(oven::ViewKnob::ALL[0], 7);
    same("the camera");
    oven::set_species_raw(id, 0, oven::species_raw(id, 0) + 1);
    same("a species");
    assert_ne!(oven::base_hash(), baked);
    oven::reset_to_baked();
    same("put back");
    assert_eq!(oven::base_hash(), baked);
    // A match's edit is in the live store and not in this hash.
    let mut edits = oven::Edits::NONE;
    assert!(edits.set(0, 12_345));
    oven::adopt(&edits);
    same("an edit adopted");
    assert_eq!(oven::base_hash(), baked);
    oven::adopt(&oven::Edits::NONE);
    same("an edit put down");
    assert_eq!(oven::base_hash(), baked);
}

#[test]
fn retuning_the_first_job_leaves_the_valley_hunt_intact() {
    use sim::monster::{Blow, Monster};
    use sim::species::{SpeciesId, ridgeback};
    let _held = the_store();
    let blow = Blow {
        from: sim::V3::ZERO,
        unblockable: true,
        who: 0,
        class: Class::Champion,
        kind: Blow::NO_MOVE,
    };
    let hit = || {
        Monster::new(SpeciesId::RIDGEBACK)
            .take_blow(ridgeback::BARREL, 100, &blow)
            .0
    };
    let control = hit();
    oven::set_scalar(Scalar::CreatureWorthChampion, 0);
    let valley = hit();
    let shore = sim::tuning::monster_worth(SpeciesId::BRACKENMAW, blow.class, 100);
    oven::set_scalar(Scalar::ValleyWorthChampion, 0);
    let blocked = hit();
    oven::reset_to_baked();
    assert!(control > 0);
    assert_eq!(valley, control);
    assert_eq!(shore, 0);
    assert_eq!(blocked, 0);
}

#[test]
fn the_recovery_controls_move_the_strike_rig_without_extending_the_opening() {
    use sim::breed::world::{Spent, contact::slackness};
    let _held = the_store();
    let dropping = Spent { since: 6, left: 20 };
    let rising = Spent { since: 24, left: 5 };
    let down = slackness(dropping);
    let up = slackness(rising);
    oven::set_scalar(Scalar::FirstSag, 6);
    oven::set_scalar(Scalar::FirstGather, 12);
    let faster = slackness(dropping);
    let earlier = slackness(rising);
    let ready = slackness(Spent { since: 28, left: 1 });
    oven::reset_to_baked();
    assert!(faster.0 > down.0 && faster.1 > down.1);
    assert!(earlier.0 < up.0 && earlier.1 < up.1);
    assert_eq!(ready, (sim::Fx::ZERO, sim::Fx::ZERO));
}

/// A swept blow asks for two adjacent poses. Replaying the same frame with
/// another position or tuning must see that version of the creature.
#[test]
fn strike_boxes_follow_rollback_and_oven_edits() {
    use sim::breed::world::{Live, PartBox, unspent_boxes};
    use sim::{Fx, V3};

    let _store = the_store();
    let live = Live {
        kind: 26,
        health: 1,
        act: 3,
        ..Live::EMPTY
    };
    let pose = |l: &Live, now| {
        let mut parts = [PartBox {
            centre: V3::ZERO,
            axes: [V3::ZERO; 3],
            half: V3::ZERO,
            name: "",
        }; sim::beast::MAX_PARTS];
        let n = unspent_boxes(l, now, V3::ZERO, &mut parts);
        parts[..n]
            .iter()
            .map(|p| (p.name, p.centre, p.axes, p.half))
            .collect::<Vec<_>>()
    };
    let first = pose(&live, 0);
    let next = Live { act_a: 1, ..live };
    let second = pose(&next, 1);
    assert_eq!(pose(&live, 0), first);
    assert_eq!(pose(&next, 1), second);
    let shifted = Live {
        x: Fx::ONE.raw(),
        ..live
    };
    assert_ne!(pose(&shifted, 0), first);
    assert_eq!(pose(&live, 0), first);

    let flesh = Knob::Scalar(Scalar::BredFlesh);
    let original = flesh.raw();
    flesh.set_raw(1 - original);
    let changed = pose(&live, 0);
    flesh.set_raw(original);
    assert_ne!(changed, first);
    assert_eq!(pose(&live, 0), first);
}
