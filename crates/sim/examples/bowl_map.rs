//! **The bowl's land from above** (`docs/world/bowl30/land.png`): shaded
//! relief with a contour every ten metres (heavy every fifty), water blue,
//! ground too steep to walk browned. A PPM on stdout:
//!
//! ```text
//! cargo run --release -p sim --example bowl_map -- x0 z0 x1 z1 metres_per_pixel | convert ppm:- land.png
//! ```
//!
//! North (+z) is up. `DUMP=file` writes instead the heights (f32 little
//! endian, metres over the floor, x then z) followed by the water depths, for
//! the views from a standing eye. `TABLE=file` draws a table still being
//! shaped instead of the one in `underfall::bowl`: `pad x0 z0 x1 z1`,
//! `way depth (x z y half)...`, `mound x z r h` and
//! `ridge x0 z0 x1 z1 r0 r1 h0 h1` in map centimetres. `SCENE=1` lists
//! instead what stands and runs on it (`docs/world/bowl32/mounds.py`).

use sim::Fx;
use sim::underfall::bowl;
use sim::valley::land::{Land, Way, at, mound, ridge};

fn table(path: &str) -> Land {
    let (mut pads, mut ways, mut mounds) = (Vec::new(), Vec::new(), Vec::new());
    for l in std::fs::read_to_string(path).unwrap().lines() {
        let mut w = l.split_whitespace();
        let kind = w.next().unwrap_or("");
        let v: Vec<i32> = w.map(|t| t.parse().unwrap()).collect();
        match kind {
            "pad" => pads.push(bowl::pad((v[0], v[1], v[2], v[3]))),
            "way" => ways.push(Way {
                points: v[1..]
                    .chunks(4)
                    .map(|p| at(p[0], p[1], p[2], p[3]))
                    .collect(),
                path: false,
                water: (v[0] >= 0).then_some(v[0]),
            }),
            "mound" => mounds.push(mound(v[0], v[1], v[2], v[3])),
            "ridge" => mounds.push(ridge(
                (v[0], v[1]),
                (v[2], v[3]),
                (v[4], v[5]),
                (v[6], v[7]),
            )),
            _ => {}
        }
    }
    Land::raised(&ways, pads, &mounds)
}

/// What a level place is kept under, for `docs/world/bowl32/mounds.py`: every
/// solid of the Shelf's (`solid name x0 z0 x1 z1 y0 y1`) and where the run
/// and the quarrel have their animals through the round (`score part x z`, the part its place in `run::CAST`).
fn scene() {
    let f = |v: Fx| v.raw() as f64 / 65536.0;
    for (name, part) in sim::shelf::parts() {
        for s in part.solids {
            let n = name.replace(' ', "_");
            let (a, b) = (s.min, s.max);
            println!(
                "solid {n} {} {} {} {} {} {}",
                f(a.x),
                f(a.z),
                f(b.x),
                f(b.z),
                f(a.y),
                f(b.y)
            );
        }
    }
    use sim::shelf::open::run;
    for (i, part) in run::CAST.iter().enumerate() {
        for hunted in [true, false] {
            for frame in (0..run::CYCLE).step_by(30) {
                let (x, z) = run::at(part, frame, hunted);
                println!("score {i} {:.1} {:.1}", f(x), f(z));
            }
        }
    }
}

fn main() {
    if std::env::var_os("SCENE").is_some() {
        scene();
        return;
    }
    let a: Vec<f32> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let (x0, z0, x1, z1, mpp) = (a[0], a[1], a[2], a[3], a[4]);
    let began = std::time::Instant::now();
    let land = match std::env::var("TABLE") {
        Ok(f) => table(&f),
        Err(_) => bowl::land(),
    };
    eprintln!("laid in {:?}", began.elapsed());
    let (w, h) = (((x1 - x0) / mpp) as usize, ((z1 - z0) / mpp) as usize);
    let f = |v: Fx| v.raw() as f32 / 65536.0;
    let q = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let mut height = vec![0f32; w * h];
    let mut wet = vec![0f32; w * h];
    for j in 0..h {
        for i in 0..w {
            let s = land.sample(q(x0 + i as f32 * mpp), q(z0 + j as f32 * mpp));
            height[j * w + i] = f(s.height);
            wet[j * w + i] = s.water.map_or(0.0, |t| f(t) - f(s.height));
        }
    }
    use std::io::Write;
    if let Ok(path) = std::env::var("DUMP") {
        let mut out = Vec::new();
        for v in height.iter().chain(wet.iter()) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        std::fs::write(path, out).unwrap();
        return;
    }
    let mut out = Vec::new();
    for row in 0..h {
        let j = h - 1 - row;
        for i in 0..w {
            let g = |i: usize, j: usize| height[j.min(h - 1) * w + i.min(w - 1)];
            let y = g(i, j);
            let gx = (g(i + 1, j) - g(i.saturating_sub(1), j)) / (2.0 * mpp);
            let gz = (g(i, j + 1) - g(i, j.saturating_sub(1))) / (2.0 * mpp);
            // Lit from the north west.
            let n = (gx * gx + gz * gz + 1.0).sqrt();
            let light = ((0.55 * gx - 0.55 * gz + 0.63) / n).clamp(0.0, 1.0);
            let t = (y / 140.0).clamp(0.0, 1.0);
            let mut c = [160.0 + 75.0 * t, 185.0 + 40.0 * t, 130.0 + 90.0 * t];
            if gx.hypot(gz) > 1.05 {
                c = [190.0, 150.0, 120.0];
            }
            let shade = 0.35 + 0.8 * light;
            let mut c = c.map(|v| v * shade);
            let band = |v: f32, step: f32| (v / step).floor();
            for (step, dark) in [(10.0, 0.7), (50.0, 0.4)] {
                if y > 0.5
                    && (band(y, step) != band(g(i + 1, j), step)
                        || band(y, step) != band(g(i, j + 1), step))
                {
                    c = c.map(|v| v * dark);
                }
            }
            if wet[j * w + i] > 0.0 {
                c = [60.0, 120.0, 200.0];
            }
            out.extend(c.map(|v| v.clamp(0.0, 255.0) as u8));
        }
    }
    print!("P6\n{w} {h}\n255\n");
    std::io::stdout().write_all(&out).unwrap();
}
