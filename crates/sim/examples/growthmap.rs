//! **The Underfall's growth, as a plan** (`sim::underfall::growth`): counts by
//! kind, how long the table takes to make, and a PPM of a stretch of the map
//! with every entry drawn as a disc its footprint's size (hard ones ringed) over
//! the fields (damp as blue, lee as green, trodden as red, bare rock as grey).
//!
//! `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 px_per_m out.ppm`
//! (metres). With no arguments, only the counts.

use sim::underfall::growth::{self, Kind};

fn main() {
    let t = std::time::Instant::now();
    let table = growth::table();
    eprintln!("table made in {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
    for k in growth::KINDS {
        let n = table.iter().filter(|p| p.kind == k).count();
        let hard = table.iter().filter(|p| p.kind == k && p.hard).count();
        println!("{k:?}: {n} ({hard} collide)");
        if k == Kind::Scree {
            let b = table
                .iter()
                .filter(|p| p.kind == k && p.variant == growth::BONES)
                .count();
            println!("  of which bones: {b}");
            for r in [300, 700, 1700, 3000] {
                let n = table
                    .iter()
                    .filter(|p| p.variant == growth::BONES && p.kind == k)
                    .filter(|p| {
                        let (dx, dz) = ((p.x - 1100) as i64, (p.z - 7850) as i64);
                        dx * dx + dz * dz < (r as i64) * (r as i64)
                    })
                    .count();
                println!("    within {} m of the carcass: {n}", r / 100);
            }
        }
        if k == Kind::Sedge {
            let b = table
                .iter()
                .filter(|p| p.kind == k && p.variant == growth::FERN)
                .count();
            println!("  of which ferns: {b}");
        }
    }
    let solids = growth::solids();
    println!("{} plants, {} solids", table.len(), solids.len());
    // Where the roof's crystals are richest over dry ground, to look under.
    let mut rich: Vec<(i32, i32, i32)> = (-60..=60)
        .flat_map(|i| (4..=100).map(move |j| (i * 10, j * 10)))
        .map(|(x, z)| (growth::glow(x * 100, z * 100), x, z))
        .collect();
    rich.sort_unstable_by(|a, b| b.cmp(a));
    for (g, x, z) in rich.iter().take(5) {
        println!("rich glow {g} at x {x} z {z} (m)");
    }
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 6 {
        return;
    }
    let f = |i: usize| a[i].parse::<f64>().unwrap();
    let (x0, x1, z0, z1, ppm) = (f(0), f(1), f(2), f(3), f(4));
    let (w, h) = (((x1 - x0) * ppm) as usize, ((z1 - z0) * ppm) as usize);
    let mut img = vec![[0u8; 3]; w * h];
    for py in 0..h {
        for px in 0..w {
            let (x, z) = (
                ((x0 + px as f64 / ppm) * 100.0) as i32,
                ((z0 + py as f64 / ppm) * 100.0) as i32,
            );
            let (d, l, t, r) = (
                growth::damp(x, z),
                growth::lee(x, z),
                growth::trodden(x, z),
                growth::rock(x, z),
            );
            let y = growth::height(x, z);
            let base = 40 + (y.clamp(0, 4500) / 40) as i32;
            let c = [
                (base / 2 + t / 6 + r / 8) as u8,
                (base / 2 + l / 8 + 20) as u8,
                (base / 2 + d / 6) as u8,
            ];
            img[py * w + px] = c;
        }
    }
    for p in table {
        let col = match p.kind {
            Kind::Tree => [20, 90, 20],
            Kind::Boulder => [240, 240, 240],
            Kind::Log => [150, 90, 30],
            Kind::Bush => [90, 200, 60],
            Kind::Scree if p.variant == growth::BONES => [255, 250, 200],
            Kind::Scree => [190, 190, 150],
            Kind::Deadwood => [160, 120, 80],
            Kind::Reed => [230, 220, 90],
            Kind::Sedge if p.variant == growth::FERN => [60, 255, 120],
            Kind::Sedge => [120, 230, 160],
        };
        let r = ((p.r as f64 / 100.0) * ppm).max(1.0);
        let (cx, cz) = (
            (p.x as f64 / 100.0 - x0) * ppm,
            (p.z as f64 / 100.0 - z0) * ppm,
        );
        for dy in -(r as i32 + 1)..=(r as i32 + 1) {
            for dx in -(r as i32 + 1)..=(r as i32 + 1) {
                let d = ((dx * dx + dy * dy) as f64).sqrt();
                if d > r + if p.hard { 1.0 } else { 0.0 } {
                    continue;
                }
                let (px, py) = (cx as i32 + dx, cz as i32 + dy);
                if px < 0 || py < 0 || px as usize >= w || py as usize >= h {
                    continue;
                }
                let ring = p.hard && d > r - 0.6;
                img[py as usize * w + px as usize] = if ring { [255, 0, 255] } else { col };
            }
        }
    }
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for c in img {
        out.extend_from_slice(&c);
    }
    std::fs::write(&a[5], out).unwrap();
}
