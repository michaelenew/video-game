//! **What a small body costs `view`**: the pose work for N Lakestilts
//! (`view::waders::cue` then `pose`, the whole of the presentation logic for
//! one wader). A measurement, not a guard:
//!
//!   cargo test --release -p view --test afford -- --ignored --nocapture
//!
//! The Bevy half (a transform and a skinned mesh per body) needs a GPU and is
//! not measured here; see `docs/world/creatures/generator/afford.md`.

use sim::critter::Critter;
use sim::species::lakestilts::{ADULT, Mood};
use sim::{Fx, V3};
use view::waders;

fn cpu_ns() -> u128 {
    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock_id: i32, tp: *mut Timespec) -> i32;
    }
    let mut t = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: valid timespec; 3 is CLOCK_THREAD_CPUTIME_ID on Linux.
    unsafe { clock_gettime(3, &mut t) };
    t.tv_sec as u128 * 1_000_000_000 + t.tv_nsec as u128
}

#[test]
#[ignore = "a measurement: see the file's header for how to run it"]
fn what_a_wader_costs_to_pose() {
    let sp = sim::species::SpeciesId::LAKESTILTS.get();
    let mut bodies: Vec<Critter> = (0..256)
        .map(|i| {
            let mut c = Critter::new(sp, ADULT, V3::new(Fx::from_int(i), Fx::ZERO, Fx::ZERO), 0);
            c.clock = (i * 7) as u16;
            c.vel = V3::new(Fx::ratio(1, 2), Fx::ZERO, Fx::ZERO);
            c
        })
        .collect();
    for far in [false, true] {
        println!(
            "{}",
            if far {
                "far shape: cue + far"
            } else {
                "near body: cue + pose + Rig::build"
            }
        );
        println!("  bodies  ns/frame  ns/body   (release, thread CPU)");
        for n in [8usize, 32, 64, 128, 256] {
            let mut runs = Vec::new();
            for _ in 0..9 {
                let t = cpu_ns();
                let mut sink = 0.0f32;
                for f in 0..2000u32 {
                    for (i, c) in bodies[..n].iter_mut().enumerate() {
                        c.clock = c.clock.wrapping_add(1);
                        let cue = waders::cue(c, sp, Mood::Calm, (f % 4) as f32 / 4.0, i);
                        if far {
                            sink += waders::far(&cue) as u8 as f32;
                        } else {
                            let pose = waders::pose(&cue);
                            let (species, _) = waders::of(cue.young);
                            let rig = sim::beast::Rig::build(species, V3::ZERO, Fx::ZERO, &pose);
                            sink += std::mem::size_of_val(&rig) as f32 + pose.hips.y.raw() as f32;
                        }
                    }
                }
                std::hint::black_box(sink);
                runs.push((cpu_ns() - t) / 2000);
            }
            runs.sort();
            let m = runs[runs.len() / 2];
            println!("  {n:6}  {m:8}  {:7}", m / n as u128);
        }
    }
}
