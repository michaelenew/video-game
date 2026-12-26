//! **Whole rollback bursts, as the glue plays them** (ignored: a reading, not a
//! guard -- `docs/world/budgets/frame.md`). GGRS's SyncTest session asks, every
//! frame, for exactly the worst there is: a load, then the whole prediction
//! window played again with a snapshot saved for each, then the new frame.
//! Each burst is timed in thread CPU time round
//! [`net::handle_requests_kept`], what the game's online driver calls, and
//! takes the quickest of five identical runs; a second five runs split it by
//! request.
//!
//! `cargo test --release -p net --test burst -- --ignored --nocapture`
//!
//! `BURST_ONLY=text` runs the cases whose name holds it, `BURST_SUMS=file`
//! writes the world's checksum after every burst, `BURST_COLD=1` plays each
//! case's first burst on a thread that has worked nothing out yet (the `first`
//! column).

use net::ggrs::{GgrsRequest, PlayerType, SessionBuilder};
use net::{MAX_ROLLBACK_FRAMES, NetInput, SessionConfig, handle_requests_kept};
use sim::arena::ArenaId;
use sim::class::{Class, MOVERS};
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Fx, Input, V3, World};

const FRAMES: usize = 240;
const RUNS: usize = 5;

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

/// A script of buttons at random for every seat, the same every run.
fn flailing(seats: usize) -> Vec<Vec<Input>> {
    let mut rng = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    (0..FRAMES)
        .map(|_| {
            (0..seats)
                .map(|_| {
                    let r = next();
                    Input {
                        bits: (r & 0x1ff) as u16,
                        aim: (r >> 16) as u16,
                        pitch: ((r >> 32) as i16) / 8,
                        travel: Default::default(),
                        tune: Default::default(),
                    }
                })
                .collect()
        })
        .collect()
}

/// Fighters stood at a map point of a place (centimetres), `y` or its floor.
fn put(w: &mut World, i: usize, x: i32, z: i32) {
    let o = w.map_origin();
    let ground = w.terrain();
    let x = sim::arena::cm(x).sub(o.x);
    let z = sim::arena::cm(z).sub(o.z);
    let y = ground.floor_below(V3::new(
        x,
        Fx::from_int(300).min(ground.over_the_lower(x, z).y),
        z,
    ));
    w.players[i].pos = V3::new(x, y, z);
}

fn arrive<const N: usize>(classes: [Class; N], at: ArenaId) -> World {
    World::arrive(
        classes,
        sim::valley::Journey::default(),
        at,
        Some(0),
        N as u8,
    )
}

fn two() -> [Class; 2] {
    [Class::Champion, Class::Elementalist]
}

fn lobby() -> [Class; MAX_PLAYERS] {
    std::array::from_fn(|i| sim::class::ALL_CLASSES[i % sim::class::ALL_CLASSES.len()])
}

fn glade() -> ArenaId {
    sim::valley::ranges::RANGES
        .iter()
        .find(|r| r.name == "Glade")
        .unwrap()
        .arena
}

type Case = (&'static str, usize, fn() -> World);

fn cases() -> Vec<Case> {
    vec![
        ("versus", 2, || World::with_classes(two())),
        ("hunt", 2, || World::hunt(two())),
        ("the valley's cliffs", 2, || {
            arrive(two(), ArenaId::GALEWING)
        }),
        ("the Glade", 2, || arrive(two(), glade())),
        ("the great tree's foot", 2, || {
            let mut w = arrive(two(), ArenaId::WOOD);
            put(&mut w, 0, 0, -33500);
            put(&mut w, 1, 150, -33500);
            w
        }),
        ("the Underfall herd", 2, || {
            let mut w = arrive(two(), ArenaId::UNDERFALL);
            put(&mut w, 0, 0, 11500);
            put(&mut w, 1, 150, 11500);
            sim::underfall::stock_whole(&mut w);
            w
        }),
        ("four bred awake", 4, || {
            let classes = [MOVERS[0], MOVERS[1], MOVERS[2], MOVERS[3]];
            let mut w = arrive(classes, ArenaId::UNDERFALL);
            for i in 0..4 {
                let (x, z) = sim::breed::homes::home(i);
                put(&mut w, i, x * 100 + 800, z * 100);
            }
            w
        }),
        ("four bred awake, eight there", 8, || {
            let mut w = arrive(lobby(), ArenaId::UNDERFALL);
            for i in 0..8 {
                let (x, z) = sim::breed::homes::home(i % 4);
                put(&mut w, i, x * 100 + 800, z * 100 + 150 * (i as i32 / 4));
            }
            w
        }),
        ("one of eight seats taken", 8, || {
            // A room built for eight with one in it: what empty seats cost.
            let mut w = arrive(lobby(), ArenaId::UNDERFALL);
            let (x, z) = sim::breed::homes::home(0);
            put(&mut w, 0, x * 100 + 800, z * 100);
            for i in 1..8 {
                w.away.set(i);
            }
            w
        }),
        // On the climb's first rest: with the one-minute climb laid there is
        // no lookout. Readings from before are of another place.
        ("the course's foot", 2, || {
            let rest = &sim::underfall::seam::RESTS[0];
            let mut w = arrive(two(), ArenaId::UNDERFALL);
            put(&mut w, 0, rest.at.0, rest.at.1);
            let o = w.map_origin();
            w.players[0].pos.y = sim::arena::cm(rest.top + 100).sub(o.y);
            w
        }),
        ("the Siegeshell", 2, || {
            World::hunt_of(two(), SpeciesId::SIEGESHELL)
        }),
        ("eight on the busiest hill", 8, || {
            let busiest = sim::versus::STAGES
                .iter()
                .filter(|s| s.hill.is_some())
                .max_by_key(|s| s.arena.get().solids().len() + 4 * s.drifts.len() + s.vents.len())
                .map_or(ArenaId::QUARRY, |s| s.arena);
            World::versus_in(lobby(), busiest)
        }),
        ("eight on the valley's saddle", 8, || {
            arrive(lobby(), ArenaId::SADDLE)
        }),
        ("eight in the Glade", 8, || arrive(lobby(), glade())),
    ]
}

/// Nanoseconds by part of a burst.
#[derive(Clone, Copy, Default)]
struct Split {
    step: u128,
    save: u128,
    load: u128,
    checksum: u128,
}

impl Split {
    fn quickest(self, o: Split) -> Split {
        Split {
            step: self.step.min(o.step),
            save: self.save.min(o.save),
            load: self.load.min(o.load),
            checksum: self.checksum.min(o.checksum),
        }
    }
}

/// One session over the script. `cold` plays the first burst on a thread that
/// has worked nothing out, as a pool's next one might. `whole` times each burst in one call, and
/// otherwise each request on its own. Returns the bursts and, after each, the
/// world's checksum.
fn play(
    start: &World,
    players: usize,
    script: &[Vec<Input>],
    whole: bool,
    cold: bool,
) -> (Vec<u128>, Vec<Split>, Vec<u64>) {
    let mut builder = SessionBuilder::<SessionConfig>::new()
        .with_num_players(players)
        .with_max_prediction_window(MAX_ROLLBACK_FRAMES + 1)
        .with_check_distance(MAX_ROLLBACK_FRAMES)
        .with_input_delay(0);
    for handle in 0..players {
        builder = builder.add_player(PlayerType::Local, handle).unwrap();
    }
    let mut session = builder.start_synctest_session().unwrap();
    let mut world = start.clone();
    let mut ledger = regions::Ledger::new(&world, 0, false);
    let (mut bursts, mut splits, mut sums) = (Vec::new(), Vec::new(), Vec::new());
    for (f, inputs) in script.iter().enumerate() {
        for (handle, input) in inputs.iter().enumerate() {
            session
                .add_local_input(handle, NetInput::from(*input))
                .unwrap();
        }
        let requests = session.advance_frame().expect("checksums agree");
        let full = f > MAX_ROLLBACK_FRAMES;
        if whole {
            let mut burst = |requests| {
                let t = thread_ns();
                handle_requests_kept(&mut world, requests, &mut ledger, |_, _, _| {});
                thread_ns() - t
            };
            let ns = if cold && f == MAX_ROLLBACK_FRAMES + 1 {
                std::thread::scope(|s| s.spawn(|| burst(requests)).join().unwrap())
            } else {
                burst(requests)
            };
            if full {
                bursts.push(ns);
            }
        } else {
            let mut split = Split::default();
            for request in requests {
                let (kind, sum) = match &request {
                    GgrsRequest::SaveGameState { .. } => {
                        let t = thread_ns();
                        std::hint::black_box(world.checksum());
                        (1, thread_ns() - t)
                    }
                    GgrsRequest::LoadGameState { .. } => (2, 0),
                    GgrsRequest::AdvanceFrame { .. } => (0, 0),
                };
                let one = vec![request];
                let t = thread_ns();
                handle_requests_kept(&mut world, one, &mut ledger, |_, _, _| {});
                let ns = thread_ns() - t;
                match kind {
                    0 => split.step += ns,
                    1 => {
                        split.checksum += sum;
                        split.save += ns.saturating_sub(sum);
                    }
                    _ => split.load += ns,
                }
            }
            if full {
                splits.push(split);
            }
        }
        ledger.confirm_through(
            (world.frame).saturating_sub(MAX_ROLLBACK_FRAMES as u32),
            &world,
        );
        sums.push(world.checksum());
    }
    (bursts, splits, sums)
}

#[test]
#[ignore]
fn every_burst() {
    let only = std::env::var("BURST_ONLY").ok();
    let cold = std::env::var("BURST_COLD").is_ok();
    let mut sums_out = String::new();
    let mut all: Vec<u128> = Vec::new();
    println!(
        "case | players | mean us | p99 | worst | first | step | save | load | checksum (means)"
    );
    for (name, players, build) in cases() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let script = flailing(players);
        let start = build();
        let mut quick: Vec<u128> = Vec::new();
        let mut first = 0;
        let mut sums = Vec::new();
        for run in 0..RUNS {
            let (bursts, _, s) = play(&start, players, &script, true, cold && run == 0);
            if run == 0 {
                first = bursts[0];
                quick = bursts;
                sums = s;
            } else {
                assert_eq!(sums, s, "{name}: a run differs");
                for (q, b) in quick.iter_mut().zip(bursts) {
                    *q = (*q).min(b);
                }
            }
        }
        let mut split: Vec<Split> = Vec::new();
        for run in 0..RUNS {
            let (_, s, got) = play(&start, players, &script, false, false);
            assert_eq!(sums, got, "{name}: split run differs");
            if run == 0 {
                split = s;
            } else {
                for (q, b) in split.iter_mut().zip(s) {
                    *q = q.quickest(b);
                }
            }
        }
        for (f, s) in sums.iter().enumerate() {
            sums_out += &format!("{name}\t{f}\t{s:016x}\n");
        }
        let n = quick.len() as u128;
        let mean = |f: fn(&Split) -> u128| split.iter().map(f).sum::<u128>() / n / 1000;
        all.extend_from_slice(&quick);
        let avg = quick.iter().sum::<u128>() / n / 1000;
        quick.sort_unstable();
        println!(
            "{name} | {players} | {avg} | {} | {} | {} | {} | {} | {} | {}",
            quick[(quick.len() - 1) * 99 / 100] / 1000,
            quick[quick.len() - 1] / 1000,
            first / 1000,
            mean(|s| s.step),
            mean(|s| s.save),
            mean(|s| s.load),
            mean(|s| s.checksum),
        );
    }
    all.sort_unstable();
    let n = all.len();
    println!(
        "ALL bursts={n} mean={} p99={} worst={} over 4166us: {}",
        all.iter().sum::<u128>() / n as u128 / 1000,
        all[(n - 1) * 99 / 100] / 1000,
        all[n - 1] / 1000,
        all.iter().filter(|&&x| x > 4_166_666).count()
    );
    println!("World is {} bytes", std::mem::size_of::<World>());
    if let Ok(path) = std::env::var("BURST_SUMS") {
        std::fs::write(path, sums_out).unwrap();
    }
}
