//! **The intro's fight plays itself** (`sim::scene`): run whole, for several
//! seeds, and held to the order of what happened.
//!
//! `cargo test -p sim --test scene -- --nocapture` prints the timeline of the
//! first seed (`SCENE_SEED=n` for another).

use sim::breed::quarry::{self, Plate, Tail};
use sim::cart::IronState;
use sim::fixed::Fx;
use sim::input::{Destination, Tune};
use sim::moves;
use sim::oven::Knob;
use sim::oven::Scalar;
use sim::scene::{Crew, GRIPPED, NAMES, PLATE, SHOWN};
use sim::state::{Action, MAX_PLAYERS, World};

/// The frames the whole of it is given: in the slowest seeds the tail sweeps
/// before it slams, and the crew wait for it.
const LONG: u32 = 60 * 45;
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
    checksum: u64,
    /// Did a plate come off that had never been cracked?
    off_uncracked: bool,
    dead: Vec<&'static str>,
    thrown: Vec<String>,
    least_health: i32,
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
    let mut w = World::intro_scene(seed);
    // The last run's knobs are still in the store until a world with none of
    // them steps: put them back before the stage is built.
    clean.clone().advance([sim::Input::default(); MAX_PLAYERS]);
    let tunes = resting(quarters);
    let mut crew = Crew::new();
    let mut out = Ran {
        beats: [None; BEATS.len()],
        lines: Vec::new(),
        checksum: 0,
        off_uncracked: false,
        dead: Vec::new(),
        thrown: Vec::new(),
        least_health: i32::MAX,
    };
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
        w.advance(inputs);
        for (i, p) in w.players.iter().enumerate() {
            let kind = p.action.attack_kind();
            if kind != was_kind[i] {
                if let Some(k) = kind {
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
        for n in 0..quarry::PLATES {
            let now = tail.plate(n);
            if now != was_plates[n] {
                out.lines
                    .push(format!("{t:6.2}  plate {n}: {now:?} (health {})", l.health));
                out.off_uncracked |= now == Plate::Off && was_plates[n] == Plate::Whole;
                was_plates[n] = now;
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
    for tune in &tunes {
        let edit = tune.edit().expect("an edit");
        assert_eq!(w.edits.get(edit.0), Some(edit.1), "the knob did not move");
    }
    out.checksum = w.checksum();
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
        assert_eq!(
            ran.checksum,
            run(clean, seed, quarters).checksum,
            "seed {seed} is not twice the same"
        );
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
