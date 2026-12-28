//! **The first frame of a cold process.** A table built the first time it is
//! asked for (`sim::lazy`) is paid for by whoever asks first. These say that
//! is never a frame: a world is built -- the loading moment -- and then
//! nothing more is, however it is played. No clock: [`sim::lazy::built`] is
//! counted.
//!
//! `cold_frame_report` (ignored) is the measurement: one case a process,
//! `COLD_CASE=<name>`, printing what the load cost and what the first frames
//! cost over the same frames warm. `docs/world/budgets/frame.md`.

use sim::arena::{ArenaId, Terrain};
use sim::class::{ALL_CLASSES, Class};
use sim::species::SpeciesId;
use sim::{Input, V3, World};

const CLASSES: [Class; 2] = [Class::Champion, Class::Elementalist];
const FRAMES: usize = 180;

fn valley(at: ArenaId, seam: Option<u8>) -> World {
    World::arrive(CLASSES, sim::valley::Journey::default(), at, seam, 2)
}

/// Just inside the town's east gate, walking out: the next place's frame.
fn at_the_gate() -> World {
    let mut w = World::versus_in(CLASSES, sim::valley::START);
    w.advance([Input::default(); 2]);
    let zone = sim::valley::place(ArenaId::HEARTH).unwrap().seams[0].zone;
    let mid = zone.middle();
    let ground = Terrain::placed(sim::atlas::valley(), ArenaId::HEARTH.get())
        .ground_under(V3::new(mid.x, zone.max.y, mid.z));
    w.players[0].pos = V3::new(mid.x, ground, mid.z);
    w
}

fn walking() -> Vec<[Input; 2]> {
    vec![[Input::looking_at(Input::W, 0, 0), Input::new(0)]; FRAMES]
}

/// Buttons at random, the same every run: every ability thrown and cut off.
fn flailing() -> Vec<[Input; 2]> {
    let mut rng = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    (0..FRAMES)
        .map(|_| {
            std::array::from_fn(|_| {
                let r = next();
                Input {
                    bits: (r & 0x1ff) as u16,
                    aim: (r >> 16) as u16,
                    pitch: ((r >> 32) as i16) / 8,
                    travel: Default::default(),
                    tune: Default::default(),
                }
            })
        })
        .collect()
}

/// One button at a time, a second apart: the first of each of a class's kinds.
fn each_button() -> Vec<[Input; 2]> {
    let mut out = Vec::new();
    for bit in 4..9 {
        for f in 0..60 {
            let bits = if f < 8 { 1u16 << bit } else { 0 };
            out.push([Input::looking_at(bits, 0, -1500), Input::new(0)]);
        }
    }
    out
}

type Case = (String, Box<dyn Fn() -> World>, Vec<[Input; 2]>);

fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    let mut add = |name: &str, build: Box<dyn Fn() -> World>, script| {
        out.push((name.to_string(), build, script));
    };
    add(
        "town",
        Box::new(|| valley(sim::valley::START, Some(0))),
        flailing(),
    );
    add(
        "valley",
        Box::new(|| valley(ArenaId::SADDLE, Some(0))),
        flailing(),
    );
    add(
        "cliffs",
        Box::new(|| valley(ArenaId::GALEWING, Some(0))),
        flailing(),
    );
    add("wood", Box::new(|| valley(ArenaId::WOOD, None)), flailing());
    add(
        "underfall",
        Box::new(|| valley(ArenaId::UNDERFALL, None)),
        flailing(),
    );
    add(
        "versus",
        Box::new(|| World::versus_in(CLASSES, ArenaId::QUARRY)),
        flailing(),
    );
    add(
        "five points",
        Box::new(|| World::versus_in(CLASSES, ArenaId::KILNWORKS)),
        flailing(),
    );
    add("hunt", Box::new(|| World::hunt(CLASSES)), flailing());
    for s in [
        SpeciesId::SIEGESHELL,
        SpeciesId::GNAWERS,
        SpeciesId::MIREBACK,
    ] {
        add(
            &format!("hunt {}", s.0),
            Box::new(move || World::hunt_of(CLASSES, s)),
            flailing(),
        );
    }
    add(
        "broken ground",
        Box::new(|| World::heave_range(CLASSES)),
        flailing(),
    );
    add("crossing", Box::new(at_the_gate), walking());
    add(
        "first hunt",
        Box::new(|| World::first_hunt(CLASSES)),
        walking(),
    );
    add(
        "bred woken",
        Box::new(|| World::bred_hunt(CLASSES, 20, 30)),
        {
            let mut v = walking();
            for (f, i) in v.iter_mut().enumerate() {
                i[0] = Input::looking_at(Input::W, 0, if f % 2 == 0 { 0 } else { -100 });
            }
            v
        },
    );
    // Trips: a new world built inside a frame, asked for from a menu.
    let trip = |t: sim::input::Travel| {
        let mut v = vec![[Input::new(0); 2]; FRAMES];
        v[0][0] = Input::default().travelling(t);
        v
    };
    // As the game starts (`sim::lazy::load_valley`), on a versus stage.
    let versus = || {
        sim::lazy::load_valley();
        World::versus_in(CLASSES, ArenaId::QUARRY)
    };
    for (name, t) in [
        ("trip to the valley", sim::input::Travel::VALLEY),
        (
            "trip to a hall",
            sim::input::Travel::arena(sim::tutorial::ALL[0].arena),
        ),
        (
            "trip to the keep",
            sim::input::Travel::hunt(SpeciesId::WARDEN),
        ),
        (
            "trip to a course",
            sim::input::Travel::arena(sim::course::after(ArenaId::QUARRY).arena),
        ),
    ] {
        add(name, Box::new(versus), trip(t));
    }
    add(
        "fast travel",
        Box::new(|| {
            sim::lazy::load_valley();
            let mut w = valley(sim::valley::START, Some(0));
            w.advance([Input::default(); 2]);
            w
        }),
        trip(sim::input::Travel::cairn(0)),
    );
    add(
        "restart underfall",
        Box::new(|| valley(ArenaId::UNDERFALL, None)),
        trip(sim::input::Travel::RESTART),
    );
    for c in ALL_CLASSES {
        add(
            &format!("abilities {c:?}"),
            Box::new(move || World::versus_in([c; 2], ArenaId::QUARRY)),
            each_button(),
        );
    }
    out
}

/// **A world built, no frame builds anything**: every place a session can
/// start in or walk into, played -- on the thread that loaded it and then on
/// another, which is what a pool of threads stepping the world comes to. A
/// process a case, since a table an earlier case built is built for the rest.
#[test]
fn no_frame_builds_a_table() {
    let me = std::env::current_exe().unwrap();
    for (name, ..) in cases() {
        let out = std::process::Command::new(&me)
            .args(["one_cold_case", "--exact", "--ignored", "--nocapture"])
            .env("COLD_CASE", &name)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && said.contains("1 passed"),
            "{name}:\n{said}{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// One case of [`no_frame_builds_a_table`], in the process it starts.
#[test]
#[ignore]
fn one_cold_case() {
    // Run with every ignored test and no case named: nothing to do.
    let Ok(want) = std::env::var("COLD_CASE") else {
        return;
    };
    let (name, build, script) = cases().into_iter().find(|c| c.0 == want).unwrap();
    let w = build();
    let loaded = sim::lazy::built();
    let play = |mut w: World| {
        for (f, inputs) in script.iter().enumerate() {
            w.advance(*inputs);
            std::hint::black_box(w.checksum());
            assert_eq!(
                sim::lazy::built(),
                loaded,
                "{name}: frame {f} built a table"
            );
        }
    };
    play(w.clone());
    std::thread::scope(|s| s.spawn(|| play(w)).join().unwrap());
}

#[cfg(unix)]
fn thread_ns() -> u128 {
    #[repr(C)]
    struct Timespec {
        sec: i64,
        nsec: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(id: i32, tp: *mut Timespec) -> i32;
    }
    let mut t = Timespec { sec: 0, nsec: 0 };
    // SAFETY: a writable timespec for the call.
    unsafe { clock_gettime(CLOCK, &mut t) };
    t.sec as u128 * 1_000_000_000 + t.nsec as u128
}

/// `CLOCK_THREAD_CPUTIME_ID`.
#[cfg(unix)]
const CLOCK: i32 = if cfg!(target_os = "macos") { 16 } else { 3 };

#[cfg(not(unix))]
fn thread_ns() -> u128 {
    0
}

/// One run: what building the world cost, then each frame, and the checksums.
fn run(build: &dyn Fn() -> World, script: &[[Input; 2]], elsewhere: bool) -> (u128, Vec<u128>) {
    let t = thread_ns();
    let mut w = build();
    let load = thread_ns() - t;
    let mut play = move || {
        let mut frames = Vec::with_capacity(script.len());
        for (f, inputs) in script.iter().enumerate() {
            let before = sim::lazy::built();
            let t = thread_ns();
            w.advance(*inputs);
            frames.push(thread_ns() - t);
            if sim::lazy::built() != before {
                eprintln!("BUILT in frame {f}: {}", sim::lazy::built() - before);
            }
        }
        frames
    };
    if elsewhere {
        (load, std::thread::scope(|s| s.spawn(play).join().unwrap()))
    } else {
        (load, play())
    }
}

#[test]
#[ignore]
fn cold_frame_report() {
    let Ok(want) = std::env::var("COLD_CASE") else {
        for (name, ..) in cases() {
            println!("CASE {name}");
        }
        return;
    };
    let elsewhere = std::env::var("COLD_THREAD").is_ok();
    let (name, build, script) = cases().into_iter().find(|c| c.0 == want).unwrap();
    let (load, cold) = run(&*build, &script, elsewhere);
    // The same script, warm, on this thread: the quickest of three.
    let mut warm = vec![u128::MAX; script.len()];
    let mut warm_load = u128::MAX;
    for _ in 0..3 {
        let (l, frames) = run(&*build, &script, false);
        warm_load = warm_load.min(l);
        for (w, f) in warm.iter_mut().zip(frames) {
            *w = (*w).min(f);
        }
    }
    let (at, excess) = cold
        .iter()
        .zip(&warm)
        .map(|(c, w)| c.saturating_sub(*w))
        .enumerate()
        .max_by_key(|x| x.1)
        .unwrap();
    println!(
        "ROW {name}{} | load {} ms (warm {} ms) | frame0 {} us (warm {}) | worst excess {} us at frame {at} (warm {}) | warm worst {} us",
        if elsewhere { " (other thread)" } else { "" },
        load / 1_000_000,
        warm_load / 1_000_000,
        cold[0] / 1000,
        warm[0] / 1000,
        excess / 1000,
        warm[at] / 1000,
        warm.iter().max().unwrap() / 1000,
    );
}
