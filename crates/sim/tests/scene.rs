//! **The intro's fight plays itself** (`sim::scene`): run whole, for several
//! seeds, and held to the order of what happened.
//!
//! `cargo test -p sim --test scene -- --nocapture` prints the timeline of the
//! first seed (`SCENE_SEED=n` for another).

use sim::breed::quarry::{self, Plate, Tail};
use sim::cart::IronState;
use sim::effects::EffectKind;
use sim::fixed::Fx;
use sim::input::{Destination, Travel, Tune};
use sim::moves;
use sim::oven::Knob;
use sim::oven::Scalar;
use sim::replay::{Tape, Unfed};
use sim::scene::{BLOOD, Crew, DACE, ELEMENTALIST, GRIPPED, MAREN, NAMES, PLATE, REAVER, SHOWN};
use sim::state::{Action, MAX_PLAYERS, World};

/// The frames the whole of it is given: in the slowest seeds the tail sweeps
/// before it slams, and the crew wait for it.
const LONG: u32 = 60 * 54;
const SEEDS: [u32; 6] = [SHOWN, 1, 3, 7, 11, 1000];
/// The beats, in the order the script has them.
const BEATS: [&str; 10] = [
    "the tail bursts out",
    "the cart is open",
    "held by the Vise",
    "a plate is cracked",
    "the crack is opened",
    "the plate is off",
    "the second plate is off",
    "both irons are fast",
    "the cart is dragged",
    "all eight are lashed",
];

struct Ran {
    /// The frame each beat happened on, if it did.
    beats: [Option<u32>; BEATS.len()],
    lines: Vec<String>,
    /// Did a plate come off that had never been cracked?
    off_uncracked: bool,
    dead: Vec<&'static str>,
    thrown: Vec<String>,
    least_health: i32,
    cast: [bool; MAX_PLAYERS],
    effects: [bool; MAX_PLAYERS],
}

/// The tail's resting, at `quarters` quarters of what it is: how long it
/// stands, how long it rests after a blow, how long it lies.
fn resting(quarters: i32) -> Vec<Tune> {
    [Scalar::QuarryLooms, Scalar::QuarryRests, Scalar::QuarryDown]
        .into_iter()
        .filter(|_| quarters != 4)
        .map(|s| {
            let knob = Knob::Scalar(s);
            Tune::set(knob.cell(), knob.raw() * quarters / 4)
        })
        .collect()
}

/// `clean` is a world made before any knob was moved.
fn run(clean: &World, seed: u32, quarters: i32) -> Ran {
    // The last run's knobs are still in the store until a world with none of
    // them steps: put them back before the stage is built.
    clean.clone().advance([sim::Input::default(); MAX_PLAYERS]);
    let mut w = World::intro_scene(seed);
    let tunes = resting(quarters);
    let mut crew = Crew::new();
    let mut tape = Tape::begin(&w, "opening");
    let mut frames = Vec::with_capacity(LONG as usize);
    let mut out = Ran {
        beats: [None; BEATS.len()],
        lines: Vec::new(),
        off_uncracked: false,
        dead: Vec::new(),
        thrown: Vec::new(),
        least_health: i32::MAX,
        cast: [false; MAX_PLAYERS],
        effects: [false; MAX_PLAYERS],
    };
    let mut slams = 0;
    let mut counterroll = false;
    let mut roll_damage = 0;
    let mut contacts = [0; MAX_PLAYERS];
    let mut ordinary_hits = 0;
    let mut ordinary_damage = 0;
    let mut answered = false;
    let mut vise = false;
    let mut reach = None;
    let mut lever = None;
    let mut pry = None;
    let mut press = None;
    let mut threads = None;
    let mut burst = None;
    let mut lance = None;
    let mut strip = None;
    let mut was_kind = [None; MAX_PLAYERS];
    let mut was_tail = String::new();
    let mut was_plates = [Plate::Whole; quarry::PLATES];
    let mut was_irons = [IronState::Loose; 2];
    let mut was_lashed = 0u8;
    let mut was_health = w.players.map(|p| p.health);
    for frame in 0..LONG {
        let t = frame as f32 / 60.0;
        let mut inputs = crew.inputs(&w);
        // Moved in the match itself, a knob a frame, in this world only.
        if let Some(&tune) = tunes.get(frame as usize) {
            inputs[0] = inputs[0].tuning(tune);
        }
        for (i, input) in inputs.iter().enumerate() {
            if let Some(Destination::Crew(word)) = input.travel.destination() {
                out.lines
                    .push(format!("{t:6.2}  {}: says {word:?}", NAMES[i]));
            }
        }
        let prior = Tail::of(&w.bred.live[0]);
        let health = w.bred.live[0].health;
        let struck = w.bred.live[0].struck;
        let swung = w.bred.live[0].swung;
        if inputs[REAVER].travel == Travel::ABILITY {
            reach.get_or_insert(frame);
        }
        if inputs[BLOOD].travel == Travel::ABILITY {
            press.get_or_insert(frame);
        }
        tape.record(w.frame, inputs);
        w.advance(inputs);
        frames.push(w.state_checksum());
        let doing = Tail::of(&w.bred.live[0]).doing();
        if !vise {
            if doing == quarry::Doing::Slam && prior.doing() != doing {
                slams += 1;
            }
            if ordinary_hits > 0 && doing != prior.doing() {
                counterroll |= matches!(doing, quarry::Doing::RollOn | quarry::Doing::RollBack);
                answered |=
                    counterroll || matches!(doing, quarry::Doing::Slam | quarry::Doing::Sweep);
            }
            if matches!(doing, quarry::Doing::RollBack | quarry::Doing::RollOn) {
                for (seat, p) in w.players.iter().enumerate() {
                    if w.bred.live[0].struck & !struck & (1 << seat) != 0 {
                        roll_damage += (was_health[seat] - p.health).max(0);
                    }
                }
            }
            vise = inputs[ELEMENTALIST].travel == Travel::ABILITY;
            if !vise && health > w.bred.live[0].health {
                for (seat, count) in contacts.iter_mut().enumerate() {
                    if w.bred.live[0].swung & !swung & (1 << seat) != 0 {
                        *count += 1;
                    }
                }
                ordinary_hits += 1;
                ordinary_damage += health - w.bred.live[0].health;
            }
        }
        for e in w.effects.iter().flatten() {
            let owner = e.owner as usize;
            if owner == REAVER && e.kind == EffectKind::Lever {
                lever.get_or_insert(frame);
                let now = Tail::of(&w.bred.live[0]);
                if e.age == sim::effects::LeverPhase::wrenches()
                    && quarry::piece_at(&w.bred.live[0], e.home.add(e.dir)) == PLATE
                    && prior.plate(PLATE) == Plate::Cracked
                    && (now.open(PLATE) > prior.open(PLATE) || now.plate(PLATE) == Plate::Off)
                {
                    pry.get_or_insert(frame);
                }
            }
            if owner == MAREN && e.kind == EffectKind::TwinLance {
                lance.get_or_insert(frame);
                if let Some((from, _, _)) = e.twin_lance()
                    && prior.plate(GRIPPED) == Plate::Cracked
                    && Tail::of(&w.bred.live[0]).plate(GRIPPED) == Plate::Off
                    && quarry::piece_at(&w.bred.live[0], from) == GRIPPED
                    && health > w.bred.live[0].health
                {
                    strip.get_or_insert(frame);
                }
            }
            if owner == BLOOD && e.kind == EffectKind::Thorns {
                threads.get_or_insert(frame);
                if e.age == e.thorns_burst() && !e.thorns_broken() {
                    let damage = health - w.bred.live[0].health;
                    let mark = e.thorn_mark().expect("Thorns need a target");
                    assert_eq!(mark.body, sim::thorns::Body::Tail);
                    assert_eq!((mark.slot, mark.part), (0, PLATE));
                    if damage > 0 && prior.plate(PLATE) == Plate::Off {
                        println!("Thorns on exposed plate {PLATE} site, damage {damage}");
                        burst.get_or_insert(frame);
                    }
                }
            }
            if matches!(
                (owner, e.kind),
                (ELEMENTALIST, EffectKind::Vise)
                    | (DACE, EffectKind::Bear)
                    | (REAVER, EffectKind::Lever)
                    | (BLOOD, EffectKind::Thorns)
                    | (MAREN, EffectKind::TwinLance)
            ) {
                out.effects[owner] = true;
            }
        }
        for (i, p) in w.players.iter().enumerate() {
            let kind = p.action.attack_kind();
            if kind != was_kind[i] {
                if let Some(k) = kind {
                    out.cast[i] |= moves::ability(p.class) == Some(k);
                    let name = moves::get(p.class, k).name;
                    out.lines.push(format!("{t:6.2}  {}: {name}", NAMES[i]));
                }
                was_kind[i] = kind;
            }
            if p.health != was_health[i] {
                out.lines.push(format!(
                    "{t:6.2}  {}: hurt, {} -> {}",
                    NAMES[i], was_health[i], p.health
                ));
                was_health[i] = p.health;
            }
            out.least_health = out.least_health.min(p.health);
            if p.health <= 0 && !out.dead.contains(&NAMES[i]) {
                out.dead.push(NAMES[i]);
            }
            // Lashed, a body is at its place; unlashed once the cart runs, it
            // is standing on the deck or it has been thrown or left.
            let lashed = w.cart.lashed & (1 << i) != 0;
            let all = out.beats[9].is_some();
            if all
                && (!lashed || !w.cart.under_foot(p) || matches!(p.action, Action::HitStun { .. }))
            {
                out.thrown.push(format!("{t:.2} {}", NAMES[i]));
            }
        }
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let doing = format!("{:?}", tail.doing());
        if doing != was_tail {
            out.lines.push(format!("{t:6.2}  tail: {doing}"));
            was_tail = doing;
        }
        for (n, previous) in was_plates.iter_mut().enumerate() {
            let now = tail.plate(n);
            if now != *previous {
                out.lines
                    .push(format!("{t:6.2}  plate {n}: {now:?} (health {})", l.health));
                out.off_uncracked |= now == Plate::Off && *previous == Plate::Whole;
                *previous = now;
            }
        }
        for k in 0..2 {
            let now = w.cart.irons[k].state;
            let fast = |s| matches!(s, IronState::Fast | IronState::Taut);
            if now != was_irons[k] {
                if !(fast(now) && fast(was_irons[k])) {
                    let a = w.cart.local(w.cart.irons[k].at);
                    out.lines.push(format!(
                        "{t:6.2}  iron {}: {now:?} at cart ({:.1},{:.1},{:.1})",
                        k + 1,
                        a.x.to_f32_for_render(),
                        a.y.to_f32_for_render(),
                        a.z.to_f32_for_render()
                    ));
                }
                was_irons[k] = now;
            }
        }
        if w.cart.lashed != was_lashed {
            for (i, name) in NAMES.iter().enumerate() {
                if w.cart.lashed & !was_lashed & (1 << i) != 0 {
                    out.lines.push(format!("{t:6.2}  {name}: lashed"));
                }
            }
            was_lashed = w.cart.lashed;
        }
        let held = tail.doing() == quarry::Doing::Held;
        let fast = |k: usize| {
            w.cart.irons[k].far == sim::cart::FarEnd::Bred
                && matches!(w.cart.irons[k].state, IronState::Fast | IronState::Taut)
        };
        let happened = [
            tail.doing() != quarry::Doing::Under,
            w.cart.openness() >= Fx::ONE,
            held,
            tail.plate(PLATE) != Plate::Whole,
            tail.open(PLATE) > Fx::ZERO,
            tail.plate(PLATE) == Plate::Off,
            tail.plate(GRIPPED) == Plate::Off,
            fast(0) && fast(1),
            (fast(0) || fast(1)) && sim::math::wide_flat_len(w.cart.vel) > Fx::from_int(3),
            w.cart.lashed == 0xFF,
        ];
        for (k, yes) in happened.into_iter().enumerate() {
            if yes && out.beats[k].is_none() {
                out.beats[k] = Some(frame);
                out.lines.push(format!("{t:6.2}  == {} ==", BEATS[k]));
            }
        }
    }
    println!(
        "exchange {seed} rest {quarters}/4: {ordinary_hits} damage events, {ordinary_damage} damage before Vise, {slams} slams, counterroll {counterroll}, roll damage {roll_damage}, swing contacts {contacts:?}"
    );
    assert!(slams >= 2 && answered && ordinary_hits >= 2);
    if seed == SHOWN && quarters == 4 {
        assert!(counterroll && roll_damage > 0);
        assert!(contacts[DACE] > 0 && contacts[REAVER] > 0);
    }
    // The first strike can widen the crack too. Only the later wrench
    // hands it over. Measure the button presses and their visible effects.
    let handoff = [reach, lever, pry, press, threads, burst, lance, strip];
    println!(
        "seed {seed} rest {quarters}/4, frames (zero-based): Lever input, effect, wrench on {PLATE}, Thorns input, effect, burst on {PLATE}, Lance effect, strip {GRIPPED}: {handoff:?}"
    );
    assert!(
        handoff.iter().all(Option::is_some),
        "missing handoff: seed {seed}, rest {quarters}/4"
    );
    assert!(
        handoff.windows(2).all(|pair| pair[0] < pair[1]),
        "out of order: seed {seed}, rest {quarters}/4"
    );
    for tune in &tunes {
        let edit = tune.edit().expect("an edit");
        assert_eq!(w.edits.get(edit.0), Some(edit.1), "the knob did not move");
    }
    tape.finish(&w);
    let text = tape.to_text();
    let read = Tape::from_text(&text).expect("opening tape parses");
    assert_eq!(read.start, tape.start);
    assert_eq!(read.frames, tape.frames);
    // Only the eight recorded inputs drive playback. No crew or outcome script.
    let mut observer = Crew::new();
    let end = read
        .play(&mut Unfed, |before, recorded, after| {
            // Independently ask the crew again, after the replay has advanced.
            // The observer cannot affect the inputs or the world it watches.
            let mut expected = observer.inputs(before);
            if let Some(&tune) = tunes.get(before.frame as usize) {
                expected[0] = expected[0].tuning(tune);
            }
            assert_eq!(recorded, expected, "crew diverged at {}", before.frame);
            assert_eq!(
                after.state_checksum(),
                frames[before.frame as usize],
                "seed {seed}, rest {quarters}/4: diverged at {}",
                before.frame
            );
        })
        .expect("the opening can be rebuilt from its tape");
    assert_eq!(read.matched(&end), Some(true));
    if seed == SHOWN && quarters == 4 {
        compare_ride(&read);
    }
    if seed == SHOWN
        && quarters == 4
        && let Some(path) = std::env::var_os("SCENE_TAPE")
    {
        std::fs::write(path, text).expect("save the verified opening take");
    }
    assert_eq!(end.checksum(), w.checksum());
    out
}

/// One test, run in turn: the knobs are one store for the whole program.
///
/// The tail's timing is another team's to change, so the scene is run again
/// with a quarter less rest and a quarter more, and the same things happen in
/// the same order.
#[test]
fn it_plays_itself() {
    let clean = World::intro_scene(SHOWN);
    let recruit = &clean.players[sim::scene::RECRUIT];
    assert_eq!(recruit.class, sim::class::Class::Recruit);
    assert_eq!(recruit.kit, sim::salvage::Carry::NONE);
    // Without the Reaver's button press the Bear still cracks the
    // plate, but the Blood mage must not fire just because time passed.
    let mut missed = clean.clone();
    let mut crew = Crew::new();
    let mut cracked = false;
    for _ in 0..25 * 60 {
        let mut inputs = crew.inputs(&missed);
        if inputs[REAVER].travel == Travel::ABILITY {
            inputs[REAVER].travel = Travel::default();
        }
        assert_ne!(inputs[BLOOD].travel, Travel::ABILITY);
        missed.advance(inputs);
        cracked |= Tail::of(&missed.bred.live[0]).plate(PLATE) == Plate::Cracked;
    }
    assert!(cracked);
    dodge_matters(&clean);
    for quarters in [4, 3, 5] {
        holds_the_order(&clean, quarters, &SEEDS);
    }
}

fn holds_the_order(clean: &World, quarters: i32, seeds: &[u32]) {
    let shown = std::env::var("SCENE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(SHOWN);
    let mut faults = Vec::new();
    let extra = (quarters == 4 && !seeds.contains(&shown)).then_some(shown);
    for seed in seeds.iter().copied().chain(extra) {
        let ran = run(clean, seed, quarters);
        if seed == shown
            && quarters
                == std::env::var("SCENE_REST")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(4)
        {
            println!("seed {seed}\n{}", ran.lines.join("\n"));
        }
        let at: Vec<String> = ran
            .beats
            .iter()
            .map(|b| b.map_or("never".into(), |f| format!("{:.1}", f as f32 / 60.0)))
            .collect();
        println!(
            "seed {seed}, rest {quarters}/4: beats at {}; least health {}",
            at.join(" "),
            ran.least_health
        );
        let mut last = 0;
        for (k, b) in ran.beats.iter().enumerate() {
            // The cart opens in its own time, beside the drill; the last
            // hunter may still be running for the mast as the cart starts.
            if k == 1 || k == 9 {
                if b.is_none() {
                    faults.push(format!("seed {seed}: never: {}", BEATS[k]));
                }
                continue;
            }
            match b {
                Some(f) if *f >= last => last = *f,
                Some(f) => faults.push(format!("seed {seed}: out of order: {} at {f}", BEATS[k])),
                None => faults.push(format!("seed {seed}: never: {}", BEATS[k])),
            }
        }
        for seat in [ELEMENTALIST, DACE, REAVER, BLOOD, MAREN] {
            if !ran.effects[seat] {
                faults.push(format!(
                    "seed {seed}: {} produced no ability effect",
                    NAMES[seat]
                ));
            }
            if !ran.cast[seat] {
                faults.push(format!(
                    "seed {seed}: {} never used their ability",
                    NAMES[seat]
                ));
            }
        }
        if ran.off_uncracked {
            faults.push(format!(
                "seed {seed}: a plate came off that was never cracked"
            ));
        }
        if !ran.dead.is_empty() {
            faults.push(format!("seed {seed}: died: {:?}", ran.dead));
        }
        if let Some(first) = ran.thrown.first() {
            faults.push(format!("seed {seed}: thrown or left behind: {first}"));
        }
        // Twelve seconds of the ride with everybody on the mast.
        if ran.beats[9].is_none_or(|f| f + 12 * 60 > LONG) {
            faults.push(format!("seed {seed}: the ride is shorter than 12 s"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Replay the shown sweep twice. Only remove Dace's jump in one take.
fn dodge_matters(clean: &World) {
    let mut jumped = clean.clone();
    let mut stayed = clean.clone();
    let mut crew = Crew::new();
    let mut sweeping = false;
    for _ in 0..10 * 60 {
        let mut buttons = crew.inputs(&jumped);
        let now = Tail::of(&jumped.bred.live[0]).doing();
        if sweeping && now != quarry::Doing::Sweep {
            break;
        }
        sweeping |= now == quarry::Doing::Sweep;
        jumped.advance(buttons);
        if sweeping {
            buttons[DACE].bits &= !sim::Input::SPACE;
        }
        stayed.advance(buttons);
    }
    let avoided = jumped.players[DACE].health;
    let struck = stayed.players[DACE].health;
    println!("Dace after the sweep, jump {avoided}, same inputs without jump {struck}");
    assert!(sweeping && avoided > struck);
}

/// Play exactly the same input stream apart from the Recruit's single
/// lash command. Neither the cart nor the riders are repositioned.
fn compare_ride(lashed: &Tape) {
    use sim::input::CrewWord;
    use sim::math::{wide_flat_dist, wide_flat_len};
    use sim::scene::RECRUIT;
    let mut loose = World::intro_scene(SHOWN);
    let mut take = Tape::begin(&loose, "opening");
    let mut removed = 0;
    let mut launch = None;
    let mut landing = None;
    let mut frames = Vec::new();
    lashed
        .play(&mut Unfed, |_, mut buttons, safe| {
            let button = &mut buttons[RECRUIT].travel;
            if button.destination() == Some(Destination::Crew(CrewWord::Lash)) {
                *button = Travel::NONE;
                removed += 1;
                println!("Recruit lash omitted on input frame {}", loose.frame);
            }
            let was = loose.cart;
            let rider = &loose.players[RECRUIT];
            let standing = was.under_foot(rider) && rider.grounded;
            let at = was.local(rider.pos);
            take.record(loose.frame, buttons);
            loose.advance(buttons);
            frames.push(loose.state_checksum());
            if removed == 0 {
                assert_eq!(safe.state_checksum(), loose.state_checksum());
                return;
            }
            assert_ne!(safe.cart.lashed & 1, 0);
            assert_eq!(loose.cart.lashed & 1, 0);
            let now = loose.cart;
            let p = &loose.players[RECRUIT];
            if launch.is_none() && standing && !p.grounded && p.vel.y > Fx::ZERO {
                let jerk = wide_flat_len(now.deck_velocity(at).sub(was.deck_velocity(at)));
                assert!(jerk > sim::tuning::cart_throw_jerk());
                assert!(now.irons.iter().zip(was.irons).any(|(i, old)| {
                    old.state == IronState::Fast && i.state == IronState::Taut
                }));
                println!(
                    "frame {} line snap, deck change {:.3}, centre change {:.3}, upward speed {:.3} m/s",
                    loose.frame,
                    jerk.to_f32_for_render(),
                    wide_flat_len(now.vel.sub(was.vel)).to_f32_for_render(),
                    p.vel.y.to_f32_for_render()
                );
                launch = Some(loose.frame);
            }
            if launch.is_some() && landing.is_none() && p.grounded && !now.under_foot(p) {
                println!(
                    "frame {} landed off deck, centre {:.1} m away",
                    loose.frame,
                    wide_flat_dist(p.pos, now.pos).to_f32_for_render()
                );
                landing = Some(loose.frame);
            }
        })
        .unwrap();
    assert_eq!(removed, 1);
    assert!(launch.is_some() && landing.is_some());
    take.finish(&loose);
    let text = take.to_text();
    let read = Tape::from_text(&text).unwrap();
    assert_eq!(read.start, lashed.start);
    let end = read
        .play(&mut Unfed, |before, _, after| {
            assert_eq!(after.state_checksum(), frames[before.frame as usize]);
        })
        .unwrap();
    assert_eq!(read.matched(&end), Some(true));
    if let Some(path) = std::env::var_os("UNLASHED_TAPE") {
        std::fs::write(path, text).unwrap();
    }
}
