//! The body-route-2 spike's bench: builds each cut of the two-legged wader
//! family, walks it, writes its parts for `docs/world/creatures/tools/draw_parts.py`
//! and prints what it measured.
//!
//! `cargo run --release -p sim --example family -- <out dir>`
//!
//! Frames in a `.parts` file: 0..7 the walk at eighths of a cycle, 8 standing,
//! 9 the neck reaching for the species' own target (the wader's water, the
//! grazer's reeds). A line is `frame part x,y,z;...` for the box's eight
//! corners, `+x` forward, `+y` up, `+z` right.

use std::hint::black_box;
use std::io::Write;
use std::time::Instant;

use sim::beast::{Pose, Rig};
use sim::family::entries::*;
use sim::family::{self, Cut, p};
use sim::fixed::Fx;
use sim::math::V3;
use sim::species::Species;
use sim::species::ridgeback;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

fn corners(sp: &'static Species, rig: &Rig, part: usize) -> String {
    let s = sp.shape(part);
    let mut out = String::new();
    for &x in &[s.min.x, s.max.x] {
        for &y in &[s.min.y, s.max.y] {
            for &z in &[s.min.z, s.max.z] {
                let w = rig.part_to_world(part, V3::new(x, y, z));
                out += &format!("{:.3},{:.3},{:.3};", m(w.x), m(w.y), m(w.z));
            }
        }
    }
    out
}

fn dump(
    path: &str,
    sp: &'static Species,
    c: &Cut,
    target: Fx,
    out: &mut impl Write,
) -> std::io::Result<()> {
    let mut f = std::fs::File::create(path)?;
    let cycle = Fx::ratio(c.cycle, 100);
    let mut frames: Vec<Pose> = (0..8)
        .map(|k| family::walk(c, Fx::ratio(k, 8), cycle))
        .collect();
    frames.push(family::stand(c));
    let (reach, got) = family::reach(sp, c, target);
    frames.push(reach);
    writeln!(
        out,
        "{:<16} reach target {:.2} m -> bill tip at {:.2} m",
        c.name,
        m(target),
        m(got)
    )?;
    for (k, pose) in frames.iter().enumerate() {
        let rig = Rig::build(sp, V3::ZERO, Fx::ZERO, pose);
        for i in 0..sp.parts.len() {
            writeln!(f, "{k} {i} {}", corners(sp, &rig, i))?;
        }
    }
    Ok(())
}

/// The height of the highest and lowest corner and the length, standing.
fn size(sp: &'static Species, c: &Cut) -> (f32, f32, f32, f32) {
    let rig = Rig::build(sp, V3::ZERO, Fx::ZERO, &family::stand(c));
    let (mut top, mut lo, mut x0, mut x1) = (0.0f32, 9.0f32, 9.0f32, -9.0f32);
    for i in 0..sp.parts.len() {
        let s = sp.shape(i);
        for &x in &[s.min.x, s.max.x] {
            for &y in &[s.min.y, s.max.y] {
                for &z in &[s.min.z, s.max.z] {
                    let w = rig.part_to_world(i, V3::new(x, y, z));
                    top = top.max(m(w.y));
                    x0 = x0.min(m(w.x));
                    x1 = x1.max(m(w.x));
                    if i != p::TOES_L && i != p::TOES_R {
                        lo = lo.min(m(w.y));
                    }
                }
            }
        }
    }
    (top, lo, x1 - x0, m(sp.shape(p::BODY).max.y))
}

fn bench(label: &str, n: u32, mut f: impl FnMut(u32)) {
    let t = Instant::now();
    for i in 0..n {
        f(i);
    }
    let ns = t.elapsed().as_nanos() as f64 / n as f64;
    println!("{label:<44} {ns:>9.0} ns/call");
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    std::fs::create_dir_all(&dir)?;
    let mut out = std::io::stdout();
    let kinds: [(&str, &'static Species, &Cut, Fx); 3] = [
        (
            "wader_adult",
            &LAKESTILT_SPECIES,
            &LAKESTILT,
            Fx::ratio(80, 100),
        ),
        (
            "wader_young",
            &LAKESTILT_YOUNG_SPECIES,
            &LAKESTILT_YOUNG,
            Fx::ratio(40, 100),
        ),
        (
            "grazer",
            &REEDGRAZER_SPECIES,
            &REEDGRAZER,
            Fx::ratio(140, 100),
        ),
    ];
    for (key, sp, c, target) in kinds {
        dump(&format!("{dir}/{key}.parts"), sp, c, target, &mut out)?;
        let (top, lo, len, deep) = size(sp, c);
        println!(
            "{:<16} head-top {top:.2} m, belly {:.2} m, body top {:.2} m, ankle {lo:.2} m, extent {len:.2} m ({deep:.2})",
            c.name,
            c.belly() as f32 / 100.0,
            (c.belly() + c.body_deep) as f32 / 100.0,
        );
    }
    println!();
    let c = &LAKESTILT;
    let sp: &'static Species = &LAKESTILT_SPECIES;
    let cycle = Fx::ratio(c.cycle, 100);
    bench("family walk pose (IK, 2 legs)", 2_000_000, |i| {
        black_box(family::walk(c, Fx::from_raw(i as i32 & 0xFFFF), cycle));
    });
    bench("family walk pose + Rig::build", 2_000_000, |i| {
        let pose = family::walk(c, Fx::from_raw(i as i32 & 0xFFFF), cycle);
        black_box(Rig::build(sp, V3::ZERO, Fx::ZERO, &pose));
    });
    let rb: &'static Species = &ridgeback::SPECIES;
    bench("ridgeback baked walk sample + Rig::build", 2_000_000, |i| {
        let pose = sim::beast::sample(rb, rb.stock.walk, Fx::from_raw(i as i32 & 0xFFFF));
        black_box(Rig::build(rb, V3::ZERO, Fx::ZERO, &pose));
    });
    bench("family reach (14 halvings, 15 rigs)", 100_000, |_| {
        black_box(family::reach(sp, c, Fx::ratio(80, 100)));
    });
    println!(
        "\nsize_of Pose {} B, Rig {} B, Cut {} B, Species {} B",
        std::mem::size_of::<Pose>(),
        std::mem::size_of::<Rig>(),
        std::mem::size_of::<Cut>(),
        std::mem::size_of::<Species>()
    );
    Ok(())
}
