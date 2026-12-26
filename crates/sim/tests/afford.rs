//! **How many small creatures can a frame afford?** A measuring test, not a
//! guard: it asserts nothing about a clock. The numbers and what they mean
//! are in `docs/world/creatures/generator/afford.md`.
//!
//!   cargo test --release -p sim --test afford -- --ignored --nocapture --test-threads=1
//!
//! Alternating runs, medians, thread CPU time (as `budget.rs` does).

use sim::arena::ArenaId;
use sim::critter::{Critter, Critters, MAX_CRITTERS};
use sim::meadow::{self, Meadow};
use sim::species::SpeciesId;
use sim::{Class, Fx, Input, V3, World};

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
unsafe extern "C" {
    fn clock_gettime(clock_id: i32, tp: *mut Timespec) -> i32;
}
fn cpu_ns() -> u128 {
    let mut t = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `t` is a valid timespec; 3 is CLOCK_THREAD_CPUTIME_ID on Linux.
    unsafe { clock_gettime(3, &mut t) };
    t.tv_sec as u128 * 1_000_000_000 + t.tv_nsec as u128
}

fn median(v: &mut [u128]) -> u128 {
    v.sort();
    v[v.len() / 2]
}

const FRAMES: usize = 600;
const RUNS: usize = 11;
/// Counts above `MAX_CRITTERS` are skipped; to see them, raise the cap in
/// `critter.rs` temporarily (never commit it) -- the cost curve past 32 in
/// the write-up was measured that way.
const ALL_COUNTS: [usize; 8] = [0, 8, 16, 24, 32, 64, 128, 256];

/// A hunt of `species` on `place` with `n` of `kind` stood on a ring of
/// `radius` metres round the one live fighter.
fn scene(species: SpeciesId, place: Option<ArenaId>, kind: u8, n: usize, radius: i32) -> World {
    let mut w = match place {
        Some(p) => World::hunt_in([Class::Champion; 2], [Some(species), None], p),
        None => World::hunt_of([Class::Champion; 2], species),
    };
    w.players[1].health = 0;
    w.critters = Critters::NONE;
    w.critters.species = species;
    let me = w.players[0].pos;
    for i in 0..n {
        let a = (i as i32 * 65536) / n.max(1) as i32;
        let (s, c) = (
            sim::fixed::sin_turns(Fx::from_raw(a)),
            sim::fixed::cos_turns(Fx::from_raw(a)),
        );
        let r = Fx::from_int(radius);
        let (x, z) = if radius > 0 {
            (me.x.add(c.mul(r)), me.z.add(s.mul(r)))
        } else {
            // radius <= 0: a square grid, `-radius` metres apart, nobody
            // touching anybody (the worst case for keep-apart is not this).
            let side = (n as f64).sqrt().ceil() as i32;
            let (gx, gz) = (i as i32 % side - side / 2, i as i32 / side - side / 2);
            let g = -radius;
            (
                me.x.add(Fx::from_int(gx * g + 3)),
                me.z.add(Fx::from_int(gz * g + 3)),
            )
        };
        let y = w
            .terrain()
            .floor_below(V3::new(x, me.y.add(Fx::from_int(20)), z));
        let mut p = w.pack.take().expect("a pack species");
        sim::pack::spawn(
            &mut p,
            &mut w.critters,
            kind,
            V3::new(x, y, z),
            (a + 32768) as u16,
        );
        w.pack = Some(p);
    }
    w
}

fn run(mut w: World) -> u128 {
    let idle = [Input::default(); 2];
    let t = cpu_ns();
    for _ in 0..FRAMES {
        w.players[0].health = w.players[0].full_health();
        w.advance(idle);
    }
    std::hint::black_box(w.checksum());
    (cpu_ns() - t) / FRAMES as u128
}

fn table(name: &str, build: &dyn Fn(usize) -> World) {
    let counts: Vec<usize> = ALL_COUNTS
        .iter()
        .copied()
        .filter(|&n| n <= MAX_CRITTERS)
        .collect();
    let mut samples = vec![Vec::new(); counts.len()];
    for _ in 0..RUNS {
        for (k, &n) in counts.iter().enumerate() {
            samples[k].push(run(build(n)));
        }
    }
    let base = median(&mut samples[0].clone());
    println!("{name}");
    println!("  bodies  ns/advance  delta  ns/body");
    for (k, &n) in counts.iter().enumerate() {
        let m = median(&mut samples[k]);
        let per = if n > 0 {
            (m as i128 - base as i128) / n as i128
        } else {
            0
        };
        println!("  {n:6}  {m:10}  {:5}  {per:7}", m as i128 - base as i128);
    }
}

#[test]
#[ignore = "a measurement: see the file's header for how to run it"]
fn what_a_small_body_costs_an_advance() {
    use sim::species::{gnats, gnawers, lakestilts};
    for radius in [4, 30, -6] {
        println!("--- ring radius {radius} m, one idle fighter in the middle ---");
        table(&format!("gnawers (r={radius})"), &|n| {
            scene(SpeciesId::GNAWERS, None, gnawers::GNAWER, n, radius)
        });
        table(&format!("gnats (r={radius})"), &|n| {
            scene(SpeciesId::GNATS, None, gnats::GNAT, n, radius)
        });
        table(&format!("lakestilts (r={radius})"), &|n| {
            scene(
                SpeciesId::LAKESTILTS,
                Some(ArenaId::HORNBACK),
                lakestilts::ADULT,
                n,
                radius,
            )
        });
    }
}

#[test]
#[ignore = "a measurement: see the file's header for how to run it"]
fn what_a_far_record_costs_a_confirmed_frame() {
    // The Underfall, thirty animals in the Meadow, nobody near: `keep` is the
    // one thing the Meadow does per confirmed frame. The record count is
    // varied by shortening the table the step walks.
    let counts = [0usize, 10, 20, 30];
    let mut samples = vec![Vec::new(); counts.len()];
    for _ in 0..RUNS {
        for (k, &n) in counts.iter().enumerate() {
            let (mut w, mut m) = {
                let mut w = World::arrive(
                    [Class::Champion; 2],
                    sim::valley::Journey::default(),
                    ArenaId::UNDERFALL,
                    None,
                    2,
                );
                for (i, side) in [(0usize, 130), (1, -130)] {
                    w.players[i].pos =
                        V3::new(Fx::from_int(side), w.players[i].pos.y, Fx::from_int(-60));
                }
                w.monsters = Default::default();
                let m = Meadow::open(&w);
                (w, m)
            };
            m.n = n.min(m.n);
            let idle = [Input::default(); 2];
            let (mut spent, mut spent_adv) = (0u128, 0u128);
            for _ in 0..FRAMES {
                let t = cpu_ns();
                w.advance(idle);
                spent_adv += cpu_ns() - t;
                let t = cpu_ns();
                m.keep(&w, w.frame);
                spent += cpu_ns() - t;
            }
            let _ = spent_adv;
            samples[k].push(spent / FRAMES as u128);
        }
    }
    println!("far records: Meadow::keep per confirmed frame");
    println!("  records  ns/frame  ns/record (over zero)");
    let base = median(&mut samples[0].clone());
    for (k, &n) in counts.iter().enumerate() {
        let m = median(&mut samples[k]);
        let per = if n > 0 {
            (m as i128 - base as i128) / n as i128
        } else {
            0
        };
        println!("  {n:7}  {m:8}  {per:6}");
    }
    let _ = meadow::MAX_ANIMALS;
}

#[test]
#[ignore = "a measurement: see the file's header for how to run it"]
fn what_a_body_weighs() {
    use std::mem::size_of;
    let w = size_of::<World>();
    println!("World                 {w}");
    println!("cap (budget.rs)       {}", 26 * 1024);
    println!("headroom              {}", 26 * 1024 - w);
    println!("Critter               {}", size_of::<Critter>());
    println!("Critters ({MAX_CRITTERS})        {}", size_of::<Critters>());
    println!("Pack                  {}", size_of::<sim::pack::Pack>());
    println!("meadow::Link          {}", size_of::<meadow::Link>());
    println!("meadow::Record        {}", size_of::<meadow::Record>());
    println!("Meadow (outside)      {}", size_of::<Meadow>());
}
