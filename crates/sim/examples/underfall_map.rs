//! **A top-down map of the Underfall's land and boxes** (round 9,
//! `docs/world/land9/README.md`), written as a PPM on stdout:
//!
//! ```text
//! cargo run --release -p sim --example underfall_map -- x0 z0 x1 z1 metres_per_pixel | convert ppm:- map.png
//! ```
//!
//! Blue is water (darker is deeper), sand the shoreline, green dry ground
//! (browner is higher), grey a box and pale blue-grey a box in the water.
//! Environment: `MOUNDS=file` adds mounds (`x z radius height` a line, metres)
//! to the land; `BASE=1` takes every mound off; `DUMP=file` writes the land's
//! heights over x -220..220, z 100..620 as f32 (what `docs/world/land9/
//! crossing.py` solves against); `NOISE=file` the old fall site and a flat
//! plateau's noise; `NEAR=x,z,r` lists the boxes within r metres on stderr.
use sim::underfall;

fn main() {
    let a: Vec<f32> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let (x0, z0, x1, z1, mpp) = (a[0], a[1], a[2], a[3], a[4]);
    let plan = underfall::plan();
    let mut ms = underfall::layout::mounds();
    if let Ok(f) = std::env::var("MOUNDS") {
        for l in std::fs::read_to_string(f).unwrap().lines() {
            let v: Vec<f32> = l
                .split_whitespace()
                .filter_map(|t| t.parse().ok())
                .collect();
            if v.len() == 4 {
                ms.push(sim::valley::land::mound(
                    (v[0] * 100.0) as i32,
                    (v[1] * 100.0) as i32,
                    (v[2] * 100.0) as i32,
                    (v[3] * 100.0) as i32,
                ));
            }
        }
    }
    if std::env::var("BASE").is_ok() || std::env::var("NOISE").is_ok() {
        ms.clear();
    }
    let land = underfall::layout::land_with(&ms);
    let land = &land;
    if let Ok(f) = std::env::var("NOISE") {
        // heights of the bare land (old site, x -140..0, z 560..700) and of a
        // huge flat plateau at +1 m (new site, x -200..0, z 130..380), 1 m grid
        let big = sim::valley::land::Land::raised(
            &[sim::valley::land::Way {
                points: vec![
                    sim::valley::land::at(-10000, 15000, 100, 20000),
                    sim::valley::land::at(-5000, 30000, 100, 20000),
                ],
                path: true,
                water: None,
            }],
            Vec::new(),
            &[],
        );
        let mut out = Vec::new();
        for z in 560..700 {
            for x in -140..0 {
                out.extend_from_slice(
                    &(land
                        .height(sim::Fx::from_int(x), sim::Fx::from_int(z))
                        .raw() as f32
                        / 65536.0)
                        .to_le_bytes(),
                );
            }
        }
        for z in 130..380 {
            for x in -200..0 {
                out.extend_from_slice(
                    &(big.height(sim::Fx::from_int(x), sim::Fx::from_int(z)).raw() as f32
                        / 65536.0)
                        .to_le_bytes(),
                );
            }
        }
        std::fs::write(f, out).unwrap();
        return;
    }
    if let Ok(f) = std::env::var("DUMP") {
        // f32 little endian grid, 1 m, x -220..220, z 100..620
        let mut out = Vec::new();
        for z in 100..620 {
            for x in -220..220 {
                let y = land.height(sim::Fx::from_int(x), sim::Fx::from_int(z));
                out.extend_from_slice(&(y.raw() as f32 / 65536.0).to_le_bytes());
            }
        }
        std::fs::write(f, out).unwrap();
        return;
    }
    let w = ((x1 - x0) / mpp) as usize;
    let h = ((z1 - z0) / mpp) as usize;
    let f = |v: sim::Fx| v.raw() as f32 / 65536.0;
    let mut img = vec![[0u8; 3]; w * h];
    for j in 0..h {
        for i in 0..w {
            let (x, z) = (x0 + i as f32 * mpp, z0 + j as f32 * mpp);
            let y = f(land.height(
                sim::Fx::from_raw((x * 65536.0) as i32),
                sim::Fx::from_raw((z * 65536.0) as i32),
            ));
            let c = if y < 0.0 {
                let d = (-y / 3.0).min(1.0);
                [
                    (40.0 * (1.0 - d)) as u8,
                    (110.0 - 50.0 * d) as u8,
                    (230.0 - 90.0 * d) as u8,
                ]
            } else if y < 0.3 {
                [230, 220, 120]
            } else {
                let t = (y / 12.0).min(1.0);
                [
                    (60.0 + 140.0 * t) as u8,
                    (150.0 - 40.0 * t) as u8,
                    (60.0 + 60.0 * t) as u8,
                ]
            };
            img[j * w + i] = c;
        }
    }
    // solids
    for s in &plan.extras {
        let (lx, hx, lz, hz) = (f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z));
        if hx < x0 || lx > x1 || hz < z0 || lz > z1 {
            continue;
        }
        if f(s.max.y) > 60.0 || (hx - lx) > 150.0 {
            continue;
        }
        let top = f(s.max.y);
        let col = if top < 0.3 {
            [90, 90, 140]
        } else {
            [70, 70, 70]
        };
        let (ia, ib) = (
            ((lx - x0) / mpp).floor().max(0.0) as usize,
            (((hx - x0) / mpp).ceil() as usize).min(w),
        );
        let (ja, jb) = (
            ((lz - z0) / mpp).floor().max(0.0) as usize,
            (((hz - z0) / mpp).ceil() as usize).min(h),
        );
        for j in ja..jb {
            for i in ia..ib {
                img[j * w + i] = col;
            }
        }
    }
    if let Ok(q) = std::env::var("NEAR") {
        let v: Vec<f32> = q.split(',').map(|t| t.parse().unwrap()).collect();
        for s in &plan.extras {
            let (lx, hx, lz, hz) = (f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z));
            if hx > v[0] - v[2] && lx < v[0] + v[2] && hz > v[1] - v[2] && lz < v[1] + v[2] {
                eprintln!(
                    "x {:.1}..{:.1} z {:.1}..{:.1} y {:.2}..{:.2} {:?}",
                    lx,
                    hx,
                    lz,
                    hz,
                    f(s.min.y),
                    f(s.max.y),
                    s.shape
                );
            }
        }
    }
    print!("P6\n{} {}\n255\n", w, h);
    use std::io::Write;
    let mut out = Vec::new();
    for p in &img {
        out.extend_from_slice(p);
    }
    std::io::stdout().write_all(&out).unwrap();
}
