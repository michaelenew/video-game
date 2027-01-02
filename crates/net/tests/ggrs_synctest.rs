//! GGRS SyncTest.
//!
//! SyncTest replays the game locally with forced rollbacks and compares GGRS's
//! own checksums across the re-simulations. It is stricter than the hand-rolled
//! harness in `rollback.rs` and it is the standard way to catch
//! non-determinism, so it is the test that should fail first if the simulation
//! ever stops being a pure function.

use ggrs::{PlayerType, SessionBuilder};
use net::{NetInput, SessionConfig, handle_requests};
use sim::{Class, Input, World};

/// Which buttons a run is allowed to press.
///
/// The first nine bits: the clicks, the special, shift, WASD and space. It is
/// what the first version of this test used and it leaves out crouch and the
/// mechanic key.
const COMMON_BUTTONS: u16 = 0x1ff;
/// Everything, mechanic key and middle click included.
const EVERY_BUTTON: u16 = 0xfff;

/// Play 1200 frames of random input through SyncTest against a given world.
fn synctest(world: World, buttons: u16, label: &str) {
    synctest_with(world, label, 1200, |_, roll| {
        Input::aimed(roll() as u16 & buttons, roll() as u16)
    });
}

/// Play `frames` frames through SyncTest, each seat's input from `input`
/// (the frame, and a random number generator). The world as it ends.
fn synctest_with(
    world: World,
    label: &str,
    frames: u32,
    input: impl FnMut(u32, &mut dyn FnMut() -> u64) -> Input,
) -> World {
    synctest_seats(world, label, 2, frames, input)
}

/// [`synctest_with`] for a room of `seats` players, `input` asked for each in
/// seat order on each frame.
fn synctest_seats(
    mut world: World,
    label: &str,
    seats: usize,
    frames: u32,
    mut input: impl FnMut(u32, &mut dyn FnMut() -> u64) -> Input,
) -> World {
    let mut builder = SessionBuilder::<SessionConfig>::new()
        .with_num_players(seats)
        .with_check_distance(7);
    for handle in 0..seats {
        builder = builder
            .add_player(PlayerType::Local, handle)
            .expect("add a player");
    }
    let mut session = builder.start_synctest_session().expect("synctest session");

    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    let start = world.frame;
    for frame in 0..frames {
        for handle in 0..seats {
            session
                .add_local_input(handle, NetInput::from(input(frame, &mut next)))
                .expect("add input");
        }
        // A mismatch surfaces here as GgrsError::MismatchedChecksum.
        let requests = session
            .advance_frame()
            .unwrap_or_else(|e| panic!("{label}: desync at frame {frame}: {e}"));
        handle_requests(&mut world, requests);
    }

    assert_eq!(world.frame, start + frames);
    world
}

/// **The valley under rollback**: two fighters walk out of Hearth's gate
/// into the Mouth -- the world moves into the Mouth's coordinates on some
/// frame of it -- with every other button pressed at random, and SyncTest
/// rolls back across the move again and again. A move that was not a pure
/// function of the snapshot would desync on the frame it happens.
#[test]
fn ggrs_synctest_finds_no_desync_walking_from_one_place_into_the_next() {
    let mut w = World::versus_in(
        [Class::Elementalist, Class::ShadowReaver],
        sim::valley::START,
    );
    let zone = sim::valley::place(sim::arena::ArenaId::HEARTH)
        .unwrap()
        .seams[0]
        .zone;
    let mid = zone.middle();
    for p in w.players.iter_mut() {
        p.pos = sim::V3::new(mid.x.sub(sim::Fx::from_int(4)), sim::Fx::ZERO, mid.z);
    }
    let walking = |_: u32, roll: &mut dyn FnMut() -> u64| {
        let random = roll() as u16 & (Input::LEFT | Input::RIGHT | Input::SPACE | Input::MECHANIC);
        Input::looking_at(Input::W | random, 0, -1500)
    };
    let w = synctest_with(w, "the valley's gate", 900, walking);
    // Into the Mouth -- or, walking on, up to the herd that roams its meadow
    // (since 2026-10-22), whose hunt then runs in its territory's frame:
    // woken under rollback too.
    let mouth = sim::arena::ArenaId::MOUTH;
    assert!(
        w.arena == mouth || sim::valley::ranges::in_place(w.arena) == Some(mouth),
        "never got out of the town: in {}",
        w.arena().name
    );
}

/// **Going alone, under rollback** (2026-10-25): one player goes into a
/// tutorial hall, then the other into another, both swinging at their
/// dummies, and the first comes back with V -- the trips and the dummies
/// re-run again and again by SyncTest's forced rollbacks.
#[test]
fn ggrs_synctest_finds_no_desync_going_alone_into_the_halls() {
    let w = World::versus_in([Class::Champion, Class::ShadowReaver], sim::valley::START);
    let halls =
        [Class::Champion, Class::ShadowReaver].map(|c| sim::tutorial::for_class(c).unwrap().arena);
    let mut call = 0u32;
    let going = move |frame: u32, roll: &mut dyn FnMut() -> u64| {
        // Called once a seat, in seat order.
        let seat = (call % 2) as usize;
        call += 1;
        let random = roll() as u16 & (Input::LEFT | Input::RIGHT | Input::W | Input::SPACE);
        let trip = match (frame, seat) {
            (20, 1) => sim::input::Travel::arena(halls[1]),
            (200, 0) => sim::input::Travel::arena(halls[0]),
            (600, 1) => sim::input::Travel::VALLEY,
            _ => sim::input::Travel::NONE,
        };
        Input::looking_at(random, roll() as u16, 0).travelling(trip)
    };
    let w = synctest_with(w, "going alone", 900, going);
    assert!(w.hall_of(0).is_some(), "player one is in a hall");
    assert!(w.hall_of(1).is_none(), "player two went back");
}

/// The same for a range: walking in starts the hunt, its creature woken
/// where its wander had it (`sim::valley::sight`), under rollback. The
/// Pinewood's Moor, north of the road; a room until 2026-10-22, when the
/// Highlands went.
#[test]
fn ggrs_synctest_finds_no_desync_walking_into_a_range() {
    let moor = sim::valley::ranges::RANGES
        .iter()
        .find(|r| r.name == "Moor")
        .unwrap();
    let mut w = World::arrive(
        [Class::Bulwark, Class::Champion],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::PINEWOOD,
        None,
        2,
    );
    // On the road, a few metres short of the range's south edge.
    let (x, z) = (
        sim::arena::cm(moor.at.0),
        sim::arena::cm(moor.at.1 - moor.half - 600),
    );
    let at = sim::V3::new(x, sim::arena::cm(moor.floor + 1000), z).sub(w.map_origin());
    let floor = w.terrain().ground_under(at);
    for p in w.players.iter_mut() {
        p.pos = sim::V3::new(at.x, floor, at.z);
    }
    let north = Input::QUARTER_TURN;
    let walking = |_: u32, roll: &mut dyn FnMut() -> u64| {
        let random = roll() as u16 & (Input::LEFT | Input::RIGHT);
        Input::looking_at(Input::W | random, north, -1500)
    };
    let w = synctest_with(w, "the Moor's edge", 600, walking);
    assert_eq!(w.arena, moor.arena, "never got into the range");
    assert!(w.hunting(), "walked in and nothing to hunt");
}

#[test]
fn ggrs_synctest_finds_no_desync() {
    synctest(World::new(), COMMON_BUTTONS, "versus");
}

#[test]
fn ggrs_synctest_finds_no_desync_with_a_creature_in_the_arena() {
    // The creature is the most determinism-hostile thing in the simulation:
    // it carries a generator, it decides, and riders keep a position in a
    // rotating frame that is rebuilt from the snapshot every tick. If any of
    // that ever stops being a pure function, this is where it shows up.
    synctest(
        World::hunt([Class::Champion, Class::Bulwark]),
        COMMON_BUTTONS,
        "hunt",
    );
}

#[test]
fn ggrs_synctest_finds_no_desync_with_things_in_flight() {
    // The Blood mage is the only class with effects that *move*, and they move
    // in the one way that makes rollback safe: their position is worked out
    // from the frame they were cast on and the frame it is now, never
    // integrated. A blade caught halfway through a re-simulation has to land in
    // exactly the same place it did the first time, and so does the bank of
    // health it is carrying home.
    // **Every** button, unlike the two above: her `E` is an ability rather than
    // a state change, and a run that never presses it never casts the one thing
    // in the game that puts a spike in the ground.
    synctest(
        World::with_classes([Class::BloodMage; 2]),
        EVERY_BUTTON,
        "blood",
    );
}

/// **The Underfall's dozen under rollback**: two fighters in the basin, the
/// spider and its neighbours waking as they walk at it, with every button
/// pressed at random -- the creatures are woken, rested, sensing, striking and
/// struck by SyncTest's forced rollbacks again and again, and the checksum
/// they add to the snapshot must agree each time.
#[test]
fn ggrs_synctest_finds_no_desync_with_the_underfalls_dozen_awake() {
    let mut w = World::bred_hunt([Class::Champion, Class::DualMage], 20, 10);
    // Every kind asleep but the neighbours of the middle: four of them wake.
    w.bred.slain = 0;
    let t = w.terrain();
    for (i, p) in w.players.iter_mut().take(2).enumerate() {
        let (x, z) = (sim::Fx::from_int(-4 + 8 * i as i32), sim::Fx::from_int(98));
        p.pos = sim::V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
    }
    let fighting = |frame: u32, roll: &mut dyn FnMut() -> u64| {
        let walk = match (frame / 40) % 4 {
            0 => Input::W,
            1 => Input::W | Input::D,
            2 => Input::A,
            _ => Input::S,
        };
        let random = roll() as u16 & (Input::LEFT | Input::RIGHT | Input::SPACE | Input::SHIFT);
        Input::looking_at(walk | random, (roll() % 400) as u16, -300)
    };
    let w = synctest_with(w, "the Underfall's dozen", 900, fighting);
    assert!(
        w.bred.stirring(),
        "nothing woke: the test proved nothing about the dozen"
    );
}

/// **A small animal thrown, under rollback** (`Pool::throw`, `tests/thrown_animals.rs`):
/// the record's act 4, its phase, strength and velocity are in the snapshot,
/// so SyncTest's forced rollbacks across the whole of a fall -- air, lying and
/// rise -- must agree each time, while two fighters swing at random.
#[test]
fn ggrs_synctest_finds_no_desync_across_a_thrown_animals_fall() {
    use sim::breed::world::{THROWN, Tumble};
    let mut w = World::bred_hunt([Class::Champion, Class::DualMage], 22, 6);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let slot = w.bred.slot_of(22).expect("the small one woke");
    // (A session begins at frame 0: so does this world, awake and mid-fight.)
    w.frame = 0;
    let m = sim::moves::get(Class::Champion, sim::moves::champion::HAMMER_GROUND);
    let from = w.players[0].pos;
    assert!(w.bred.throw(slot, from, m.knockback, m.launch, m.hitstun));
    assert_eq!(w.bred.live[slot].act, THROWN);
    assert!(matches!(w.bred.live[slot].tumble(), Some(Tumble::Air(_))));
    let fighting = |frame: u32, roll: &mut dyn FnMut() -> u64| {
        let random = roll() as u16 & (Input::LEFT | Input::MIDDLE | Input::SPACE | Input::SHIFT);
        Input::looking_at(
            if frame % 60 < 30 { Input::W } else { Input::S } | random,
            (roll() % 400) as u16,
            -300,
        )
    };
    let w = synctest_with(w, "a thrown animal", 300, fighting);
    assert!(w.bred.stirring());
}

/// **A bred animal that has gone over an edge** is the thrown record in its Air
/// phase (`world::fall_from`), carrying its run, and one swept into deep water
/// is a bit of the pool (`Pool::swept`) that keeps it from waking while the
/// fighters stay: SyncTest's rollbacks across the whole of a fall, and across a
/// swept pool, must agree each time. (The Underfall has no lip a charge runs
/// off that a random fight finds: the record is put over one by hand, as
/// `tests/ledge_fall.rs` walks a real charge over a synthetic one.)
#[test]
fn ggrs_synctest_finds_no_desync_across_a_fall_and_a_swept_kind() {
    use sim::breed::world::{THROWN, Tumble, swept_bit};
    let mut w = World::bred_hunt([Class::Champion, Class::DualMage], 22, 6);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let slot = w.bred.slot_of(22).expect("the small one woke");
    w.frame = 0;
    {
        // Twenty metres up, running east at a few metres a second, as a body
        // that has gone over a lip is.
        let l = &mut w.bred.live[slot];
        l.y += sim::Fx::from_int(20).raw();
        l.act = THROWN;
        l.index = 1;
        l.act_a = 0;
        l.act_b = 0;
        l.roll = [4 * 512, 0];
        l.wall = 0;
        l.stun = 0;
    }
    assert!(matches!(w.bred.live[slot].tumble(), Some(Tumble::Air(_))));
    // And another kind swept from the pool, by a fighter's side.
    w.bred.swept = swept_bit(9);
    let fighting = |frame: u32, roll: &mut dyn FnMut() -> u64| {
        let random = roll() as u16 & (Input::LEFT | Input::MIDDLE | Input::SPACE | Input::SHIFT);
        Input::looking_at(
            if frame % 60 < 30 { Input::W } else { Input::S } | random,
            (roll() % 400) as u16,
            -300,
        )
    };
    let w = synctest_with(w, "a fall and a swept kind", 300, fighting);
    assert!(w.bred.stirring());
}

/// **The first small hunt, on the valley's map**: two fighters beside its
/// animal, walking round it and swinging at it, so that it wakes, flashes and
/// is struck under rollback.
#[test]
fn ggrs_synctest_finds_no_desync_fighting_the_first_hunt() {
    let mut w = World::first_hunt([Class::Champion, Class::DualMage]);
    let (x, z) = sim::breed::homes::FIRST_HUNT_MARK;
    let t = w.terrain();
    for (i, p) in w.players.iter_mut().take(2).enumerate() {
        let x = sim::Fx::from_int(x - 2 + 4 * i as i32);
        let z = sim::Fx::from_int(z + 3);
        p.pos = sim::V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
    }
    let fighting = |frame: u32, roll: &mut dyn FnMut() -> u64| {
        let walk = match (frame / 40) % 4 {
            0 => Input::W,
            1 => Input::D,
            2 => Input::S,
            _ => Input::A,
        };
        let random = roll() as u16 & (Input::LEFT | Input::SPACE | Input::SHIFT);
        // Looking south, at it.
        let south = 3 * Input::QUARTER_TURN;
        Input::looking_at(walk | random, south + (roll() % 400) as u16, -900)
    };
    let kind = sim::breed::homes::FIRST_HUNT;
    let full = sim::breed::world::health_of(kind);
    let w = synctest_with(w, "the first hunt", 900, fighting);
    let l = w.bred.slot_of(kind).map(|s| w.bred.live[s]);
    assert!(
        l.is_some_and(|l| (l.health as i32) < full) || w.first_hunt_won(),
        "it was never struck: {l:?}"
    );
}

/// **A pod taken, flown and let go under rollback** (`sim::glide`): both
/// fighters fall to one pod each, turn about, and let go at different frames.
#[test]
fn ggrs_synctest_finds_no_desync_over_a_pods_glide() {
    let mut w = World::arrive(
        [Class::Champion, Class::DualMage],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        2,
    );
    w.pods = [0; sim::glide::PODS.len()];
    let o = w.map_origin();
    for (k, p) in w.players.iter_mut().take(2).enumerate() {
        let one = sim::V3::new(sim::Fx::ZERO, sim::Fx::from_int(1), sim::Fx::ZERO);
        p.pos = sim::glide::at(k, o).sub(one);
        p.grounded = false;
    }
    let mut took = w.clone();
    for _ in 0..30 {
        took.advance([Input::default(); 2]);
    }
    assert!(
        took.players[..2].iter().all(|p| p.glide > 0),
        "nobody took a pod: the test proved nothing about them"
    );
    let flown = |frame: u32, roll: &mut dyn FnMut() -> u64| {
        let jump = if frame > 60 && roll().is_multiple_of(90) {
            Input::SPACE
        } else {
            0
        };
        Input::looking_at(jump, (0xA000 + (frame % 200) * 80) as u16, 0)
    };
    let w = synctest_with(w, "a pod's glide", 900, flown);
    assert!(w.players[..2].iter().all(|p| p.glide == 0), "never let go");
}

/// **R14 of the Reaver's promise card** (2026-12-16,
/// `docs/design/exploration/0040_reaver_setups_and_cash_ins.md`): a bout with
/// a Sentence, a full tally holding and the tally's break replays bit for bit
/// under SyncTest's forced rollbacks.
///
/// Not random buttons: the Reaver plays the card's own line -- the shadow
/// sent at him, the Shuriken thrown until five hold, a walk up to him, `E`,
/// and then nothing, so the hold runs out and breaks and the Sentence goes
/// off -- and he stands there. The same script is first played on a bare
/// world, to check it did all four things (the check that this test is about
/// what its name says), and then through SyncTest.
#[test]
fn ggrs_synctest_finds_no_desync_across_a_sentence_a_full_hold_and_its_break() {
    use sim::V3;
    use sim::moves::reaver::keys;
    use sim::state::Action;

    fn start() -> World {
        let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark]);
        w.players[0].pos = V3::new(sim::Fx::from_int(-6), sim::Fx::ZERO, sim::Fx::from_int(8));
        w.players[1].pos = V3::new(sim::Fx::from_int(-3), sim::Fx::ZERO, sim::Fx::from_int(8));
        w.players[1].facing = V3::new(sim::Fx::ONE.neg(), sim::Fx::ZERO, sim::Fx::ZERO);
        w
    }
    // The crosshair on his feet from where she starts, found the way the
    // camera finds it.
    let pitch = {
        let w = start();
        sim::aim::look_onto(
            w.players[0].pos,
            0,
            w.players[0].aloft,
            w.players[0].clear,
            w.players[1].pos,
        )
    };
    // Her buttons by frame. Marks first (the send, then the Shuriken every
    // twelve frames), then a step in, then E, then quiet.
    let script = move |frame: u32| -> Input {
        let bits = match frame {
            0..=1 => keys::SHADOW,
            21..=199 if frame % 12 < 2 => Input::MIDDLE,
            215..=232 => Input::W,
            236..=237 => keys::SENTENCE,
            _ => 0,
        };
        Input::looking_at(bits, 0, if frame < 236 { pitch } else { 0 })
    };
    const FRAMES: u32 = 760;

    // The bare play: it did all of it.
    let mut w = start();
    let (mut five, mut sentenced, mut broke, mut echoed) = (false, false, false, false);
    let mut hold_ran = 0u32;
    for frame in 0..FRAMES {
        w.advance([script(frame), Input::default()]);
        let v = &w.players[1];
        five |= v.marks >= sim::tuning::mark_cap();
        if v.marks >= sim::tuning::mark_cap() {
            hold_ran += 1;
        }
        sentenced |= v.sentence > 0;
        broke |= v.mark_broke > 0;
        echoed |= v.sentence_pop > 0;
        let _ = matches!(w.players[0].action, Action::Free);
    }
    assert!(five, "the script never reached five");
    assert!(hold_ran >= 200, "five held only {hold_ran} frames");
    assert!(sentenced, "the Sentence never landed");
    assert!(broke, "the hold never broke");
    assert!(echoed, "the echo never went off");

    // And through the rollbacks. The closure is asked for seat one, then seat
    // two, on each frame.
    let mut calls = 0u32;
    synctest_with(start(), "the Sentence and the hold", FRAMES, move |_, _| {
        let seat = calls % 2;
        let frame = calls / 2;
        calls += 1;
        if seat == 0 {
            script(frame)
        } else {
            Input::default()
        }
    });
}

/// **Light catches and stone carries, under rollback** (`sim::catch`): on the
/// Underfall's climb, a fighter stands on the first rest, steps on to the
/// slab beside it, rides it, walks off its side on the way up and is drawn
/// back as light -- the slab's clock and the draw re-run again and again. The
/// script is made on a bare world first, then played through SyncTest.
#[test]
fn ggrs_synctest_finds_no_desync_boarding_a_slab_leaving_it_and_being_caught() {
    use sim::underfall::seam;
    use sim::{Fx, V3};
    let start = || {
        let mut w = World::arrive(
            [Class::Champion, Class::DualMage],
            Default::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            2,
        );
        let o = w.map_origin();
        let at = seam::RESTS[0].middle().sub(o);
        for (i, p) in w.players.iter_mut().take(2).enumerate() {
            // A little over it, so that the rest lights (`lit` changes) some
            // frames in, where SyncTest's rollbacks reach.
            p.pos = at.add(V3::new(
                Fx::from_int(-2 * i as i32),
                Fx::from_int(3),
                Fx::ZERO,
            ));
            p.grounded = false;
            p.falling_from(p.pos.y);
        }
        w
    };
    // Toward the slab from the rest, in 65536ths of a turn.
    let (r, s) = (seam::RESTS[0].at, seam::SLABS[0].at);
    let turn = ((s.1 - r.1) as f64).atan2((s.0 - r.0) as f64) / std::f64::consts::TAU;
    let yaw = (turn.rem_euclid(1.0) * 65536.0) as u16;
    let slab = |w: &World| w.drift_box(&seam::slabs()[0].moved(V3::ZERO.sub(w.map_origin())));
    let mut w = start();
    let mut script = Vec::new();
    let (mut rode, mut caught) = (false, false);
    // The frames `lit` changes and the draw begins. SyncTest rolls every
    // frame back seven, so both are landed on once past the seventh.
    let (mut lit_at, mut drawn_at) = (None, None);
    for frame in 0..600u32 {
        let p = w.players[0];
        let on = slab(&w).over(p.pos.x, p.pos.z, Fx::ZERO);
        // Walk to the slab; stand on it; a second up, walk off its side.
        let bits = if p.lit == 0 {
            0
        } else if w.lifts[0] > 60 || rode {
            rode = true;
            if frame < 600 && !caught { Input::W } else { 0 }
        } else if on {
            0
        } else {
            Input::W
        };
        let way = if rode { yaw.wrapping_add(16384) } else { yaw };
        script.push((bits, way));
        w.advance([Input::aimed(bits, way), Input::new(0)]);
        caught |= w.players[0].drawn > 0;
        if w.players[0].lit > 0 {
            lit_at.get_or_insert(frame);
        }
        if w.players[0].drawn > 0 {
            drawn_at.get_or_insert(frame);
        }
    }
    assert!(
        lit_at > Some(8) && drawn_at > Some(8),
        "{lit_at:?} {drawn_at:?}"
    );
    assert!(rode && caught, "rode {rode}, caught {caught}");
    let mut call = 0u32;
    let play = move |frame: u32, roll: &mut dyn FnMut() -> u64| {
        let seat = call % 2;
        call += 1;
        let (bits, way) = script[frame as usize % script.len()];
        if seat == 0 {
            Input::aimed(bits, way)
        } else {
            Input::aimed(roll() as u16 & (Input::LEFT | Input::RIGHT), roll() as u16)
        }
    };
    let end = synctest_with(start(), "the climb's slab and catch", 600, play);
    assert!(end.players[0].lit == 1, "never lit the rest");
}

/// **The quarry's tail under rollback** (`sim::breed::quarry`): two fighters
/// swinging at it while it lies held, tears free, stands over them and comes
/// down again, with a plate or more coming off.
///
/// A rolled-back frame can only re-run what a frame did, and nothing in the
/// game yet takes hold of the tail, so the hold and the cracks are laid into
/// the world before the session starts. The fighters' inputs are made on a
/// bare run of that world first, then played through SyncTest.
#[test]
fn ggrs_synctest_finds_no_desync_fighting_the_quarrys_tail() {
    use sim::breed::quarry::{self, Doing, PLATES, Plate, Tail};
    use sim::math::{atan2_turns, wide_flat_dist};

    const FRAMES: u32 = 1200;
    let off = |w: &World| {
        let tail = Tail::of(&w.bred.live[0]);
        (0..PLATES).filter(|&n| tail.plate(n) == Plate::Off).count()
    };

    let mut start = World::quarry_hunt([Class::Champion, Class::Elementalist], 20, 1);
    while !Tail::of(&start.bred.live[0]).down() {
        for p in start.players.iter_mut().take(2) {
            p.health = 1000;
        }
        start.advance([Input::default(); 2]);
    }
    // Its outer plates cracked through, so a few blows take one off.
    let full = start.bred.live[0].health;
    for i in PLATES / 2..PLATES {
        let at = quarry::pieces(&start.bred.live[0])[i].at;
        while Tail::of(&start.bred.live[0]).plate(i) == Plate::Whole {
            start.bred.hurt_at(0, 40, at);
        }
    }
    start.bred.live[0].health = full;
    // The session counts frames from nought and `advance_each` asserts the
    // world agrees; the world has run for as long as the tail took to come
    // down (it is not down at birth, since the tail pulls up at the end of its
    // line), so it is told it is the first frame of this fight.
    start.frame = 0;
    let mut tail = Tail::of(&start.bred.live[0]);
    assert!(tail.hold(), "down, and could not be held");
    tail.keep(&mut start.bred.live[0]);
    // Each of them a pace to one side of a plate that lies there.
    let pieces = quarry::pieces(&start.bred.live[0]);
    for (p, i) in start.players.iter_mut().zip([9, 12]) {
        let way = sim::V3::from_turns(sim::Fx::from_raw(start.bred.live[0].facing as i32));
        let side = sim::V3::new(way.z.neg(), sim::Fx::ZERO, way.x);
        let at = pieces[i].at.add(side.scale(sim::Fx::from_int(3)));
        p.pos = sim::V3::new(at.x, start.bred.live[0].pos().y, at.z);
    }

    // What each presses: face the plate to work, walk to it, swing.
    let play = |w: &World, who: usize, frame: u32| -> Input {
        let l = w.bred.live[0];
        let me = w.players[who];
        let pieces = quarry::pieces(&l);
        let i = quarry::workable(&l, me.pos).unwrap_or(PLATES - 2);
        let at = pieces[i].at;
        let yaw = atan2_turns(at.z.sub(me.pos.z), at.x.sub(me.pos.x));
        let wire = (yaw.sub(me.carry_yaw).raw() as u32 & 0xFFFF) as u16;
        let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, at);
        let near = wide_flat_dist(me.pos, at).raw() < sim::Fx::from_int(3).raw();
        let walk = if near { 0 } else { Input::W };
        let swing = if frame % 24 < 2 { Input::LEFT } else { 0 };
        Input::looking_at(walk | swing, wire, pitch)
    };
    let mut bare = start.clone();
    let mut script = Vec::new();
    let (mut held, mut slams, mut broke) = (0, 0, 0);
    for frame in 0..FRAMES {
        let inputs = [play(&bare, 0, frame), play(&bare, 1, frame)];
        script.push(inputs);
        let before = off(&bare);
        bare.advance(inputs);
        broke += off(&bare).saturating_sub(before);
        let tail = Tail::of(&bare.bred.live[0]);
        held += (tail.doing() == Doing::Held) as u32;
        slams += (tail.doing() == Doing::Slam && tail.frame() == 1) as u32;
    }
    println!("held {held} frames, {slams} slams, {broke} plates off");
    assert!(
        held > 100 && slams > 0 && broke > 0,
        "{held} {slams} {broke}"
    );

    let mut calls = 0usize;
    let end = synctest_with(start, "the quarry's tail", FRAMES, move |_, _| {
        let (seat, frame) = (calls % 2, calls / 2);
        calls += 1;
        script[frame][seat]
    });
    assert_eq!(
        end.checksum(),
        bare.checksum(),
        "SyncTest played another fight"
    );
}

/// **The quarry's tail along a line, the ground breaking over it**
/// (`sim::heave`): plates rising under both fighters, a hole opening where it
/// comes up, and whoever stands there carried, thrown and struck.
#[test]
fn ggrs_synctest_finds_no_desync_as_the_tail_breaks_the_ground() {
    let mut w = World::quarry_on_the_line([Class::Champion, Class::Elementalist]);
    for p in &mut w.players {
        p.health = 1000;
    }
    let w = synctest_with(w, "the tail on its line", 1500, |_, roll| {
        Input::aimed(roll() as u16 & EVERY_BUTTON, roll() as u16)
    });
    assert!(w.heave.holes() > 0, "it never came up");
}

/// **The ride under rollback**: the tail on its run with two irons fast, the
/// cart dragged behind and two of the crew lashed to it, until it is spent and
/// goes under. The run, the lines and the cart each read the others.
#[test]
fn ggrs_synctest_finds_no_desync_on_the_quarrys_ride() {
    use sim::breed::quarry::{Doing, Tail};

    const FRAMES: u32 = 1700;
    let start = World::quarry_ride([Class::Champion, Class::Elementalist], 1);
    let play = |frame: u32| Input::looking_at(0, (frame * 97) as u16, 0);
    let mut bare = start.clone();
    let (mut ran, mut sank) = (0, 0);
    let from = bare.cart.pos;
    for frame in 0..FRAMES {
        bare.advance([play(frame); 2]);
        match Tail::of(&bare.bred.live[0]).doing() {
            Doing::Run => ran += 1,
            Doing::Sinks => sank += 1,
            _ => {}
        }
    }
    let far = sim::math::wide_flat_dist(from, bare.cart.pos);
    println!("ran {ran} frames, sank {sank}, the cart {far:?} m off");
    assert!(ran > 600 && sank > 0, "ran {ran}, sank {sank}");
    let mut calls = 0u32;
    let end = synctest_with(start, "the quarry's ride", FRAMES, move |_, _| {
        let frame = calls / 2;
        calls += 1;
        play(frame)
    });
    assert_eq!(
        end.checksum(),
        bare.checksum(),
        "SyncTest played another ride"
    );
}

/// **The quarry's roll under rollback**: it rolls only on a crew of three or
/// more, which the two-player runs above never make. Three fighters stand at
/// it where it lies, swinging, and are rolled on again and again.
///
/// Their health is laid high before the session starts, as a rolled-back frame
/// can only re-run what a frame did. The inputs are made on a bare run first,
/// then played through SyncTest.
#[test]
fn ggrs_synctest_finds_no_desync_as_the_quarrys_tail_rolls_on_a_crew() {
    use sim::breed::quarry::{self, PLATES, Tail};
    use sim::math::{atan2_turns, wide_flat_dist};

    const CREW: usize = 3;
    const FRAMES: u32 = 1500;
    let mut start = World::quarry_hunt([Class::Champion; CREW], 20, 1);
    for p in start.players.iter_mut().take(CREW) {
        p.health = 30_000;
    }

    // What each presses: walk to its own piece where it lies, and swing.
    let play = |w: &World, who: usize, frame: u32| -> Input {
        let l = w.bred.live[0];
        let me = w.players[who];
        let at = quarry::pieces(&l)[PLATES - 3 - who].at;
        let yaw = atan2_turns(at.z.sub(me.pos.z), at.x.sub(me.pos.x));
        let wire = (yaw.sub(me.carry_yaw).raw() as u32 & 0xFFFF) as u16;
        let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, at);
        let near = wide_flat_dist(me.pos, at).raw() < sim::Fx::from_int(3).raw();
        let tail = Tail::of(&l);
        let walk = if near || !tail.down() { 0 } else { Input::W };
        // Lunging after the winding tail can carry the whole crew to safety.
        // Keep watching the plate but stand ground when the roll begins.
        let swing = if tail.doing().rolls().is_none() && frame % 24 < 2 {
            Input::LEFT
        } else {
            0
        };
        Input::looking_at(walk | swing, wire, pitch)
    };
    let mut bare = start.clone();
    let mut script = Vec::new();
    let (mut rolls, mut struck, mut rolling) = (0, 0, false);
    for frame in 0..FRAMES {
        let inputs: [Input; CREW] = std::array::from_fn(|who| play(&bare, who, frame));
        script.push(inputs);
        let before: i32 = bare.players.iter().take(CREW).map(|p| p.health).sum();
        bare.advance(inputs);
        let tail = Tail::of(&bare.bred.live[0]);
        let now = tail.doing().rolls().is_some();
        rolls += (now && !rolling) as u32;
        rolling = now;
        let after: i32 = bare.players.iter().take(CREW).map(|p| p.health).sum();
        struck += (now && after < before) as u32;
    }
    println!("{rolls} rolls, somebody struck on {struck} frames of them");
    assert!(rolls >= 2 && struck > 0, "{rolls} rolls, {struck} struck");

    let mut calls = 0usize;
    let end = synctest_seats(start, "the quarry's roll", CREW, FRAMES, move |_, _| {
        let (seat, frame) = (calls % CREW, calls / CREW);
        calls += 1;
        script[frame][seat]
    });
    assert_eq!(
        end.checksum(),
        bare.checksum(),
        "SyncTest played another fight"
    );
}
