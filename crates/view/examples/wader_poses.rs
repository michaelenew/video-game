//! A gallery of the Lakestilts' poses, as boxes, for judging a silhouette
//! without launching the game: `cargo run -p view --example wader_poses -- <out.parts>`,
//! then `python3 docs/world/playbook/tools/wader_sheet.py <out.parts> <out.png>`.
//!
//! Prints each pose's crown and bill tip against the box the herd is hit in.

use std::io::Write;

use sim::beast::{Pose, Rig};
use sim::math::V3;
use sim::species::lakestilts::Mood;
use view::waders::{self, Cue};

fn corners(sp: &'static sim::species::Species, rig: &Rig, part: usize) -> (String, f32) {
    let s = sp.shape(part);
    let mut out = String::new();
    let mut top = f32::MIN;
    for &x in &[s.min.x, s.max.x] {
        for &y in &[s.min.y, s.max.y] {
            for &z in &[s.min.z, s.max.z] {
                let w = rig.part_to_world(part, V3::new(x, y, z));
                top = top.max(w.y.to_f32_for_render());
                out += &format!(
                    "{:.3},{:.3},{:.3};",
                    w.x.to_f32_for_render(),
                    w.y.to_f32_for_render(),
                    w.z.to_f32_for_render()
                );
            }
        }
    }
    (out, top)
}

fn base(young: bool) -> Cue {
    Cue {
        young,
        mood: Mood::Calm,
        speed: 0.0,
        clock: 0.0,
        head: 1.0,
        flinch: 0.0,
        down: 0.0,
        sentinel: false,
        slot: 0,
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or("wader.parts".into());
    let mut f = std::fs::File::create(&out).unwrap();
    let mut n = 0;
    for young in [false, true] {
        let (sp, _) = waders::of(young);
        let poses: Vec<(&str, Cue)> = vec![
            ("calm head up", base(young)),
            (
                "alert",
                Cue {
                    mood: Mood::Alert,
                    ..base(young)
                },
            ),
            (
                "drinking",
                Cue {
                    head: 0.0,
                    ..base(young)
                },
            ),
            (
                "head half down",
                Cue {
                    head: 0.5,
                    ..base(young)
                },
            ),
            (
                "walk 1.0 a",
                Cue {
                    speed: 1.0,
                    clock: 0.0,
                    ..base(young)
                },
            ),
            (
                "walk 1.0 b",
                Cue {
                    speed: 1.0,
                    clock: if young { 16.0 } else { 32.0 },
                    ..base(young)
                },
            ),
            (
                "brisk 4 a",
                Cue {
                    speed: 4.0,
                    clock: 0.0,
                    ..base(young)
                },
            ),
            (
                "bolt 8 a",
                Cue {
                    mood: Mood::Bolting,
                    speed: 8.0,
                    clock: 0.0,
                    ..base(young)
                },
            ),
            (
                "bolt 8 b",
                Cue {
                    mood: Mood::Bolting,
                    speed: 8.0,
                    clock: if young { 4.0 } else { 8.0 },
                    ..base(young)
                },
            ),
            (
                "flinch",
                Cue {
                    flinch: 1.0,
                    ..base(young)
                },
            ),
            (
                "sentinel scan",
                Cue {
                    sentinel: true,
                    mood: Mood::Uneasy,
                    clock: 150.0,
                    ..base(young)
                },
            ),
            (
                "dead",
                Cue {
                    down: 1.0,
                    ..base(young)
                },
            ),
        ];
        for (name, cue) in poses {
            let pose: Pose = waders::pose(&cue);
            let rig = Rig::build(sp, V3::ZERO, sim::Fx::ZERO, &pose);
            let mut crown = f32::MIN;
            let mut line = String::new();
            for i in 0..sp.parts.len() {
                let (c, top) = corners(sp, &rig, i);
                if i == sim::family::p::HEAD {
                    crown = top;
                }
                line += &format!("{n} {i} {c}\n");
            }
            let tip = rig
                .part_to_world(
                    sim::family::p::BILL,
                    V3::new(
                        sp.shape(sim::family::p::BILL).max.x,
                        sim::Fx::ZERO,
                        sim::Fx::ZERO,
                    ),
                )
                .y
                .to_f32_for_render();
            println!(
                "{} {:<15} crown {:.2} m  bill tip {:.2} m",
                if young { "young" } else { "adult" },
                name,
                crown,
                tip
            );
            write!(f, "{line}").unwrap();
            n += 1;
        }
    }
    println!("{n} poses to {out}");
}
