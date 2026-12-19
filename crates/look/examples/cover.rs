//! **Where every tuft of the Underfall's ground cover stands**, from above:
//! `cargo run -p look --example cover -- [out.ppm] [x0 z0 x1 z1] [band]`.
//!
//! One dot a tuft (grass green, sedge dark, reed straw, flower by its own
//! colour) over the field's own tint -- brown where it is worn, blue where
//! it is water -- so that rows, edges, discs and a uniform carpet show here
//! in a second without starting the game. `band` is `near` (default), `dense` or `mid`.

use look::cover::{self, Band, Field, Ground, Kind};
use sim::Fx;
use sim::valley::land::Land;

struct Underfall(Land);

impl Ground for Underfall {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.0.height(fx(x), fx(z)).to_f32_for_render()
    }
    fn depth(&self, x: f32, z: f32) -> f32 {
        let s = self.0.sample(fx(x), fx(z));
        s.water
            .map_or(0.0, |w| (w.sub(s.height)).to_f32_for_render().max(0.0))
    }
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or("cover.ppm".into());
    let num = |i: usize, d: f32| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (x0, z0, x1, z1) = (num(1, -64.0), num(2, 48.0), num(3, 64.0), num(4, 144.0));
    let band = match args.get(5).map(String::as_str) {
        Some("mid") => Band::Mid,
        Some("dense") => Band::Dense,
        _ => Band::Near,
    };
    let g = Underfall(sim::underfall::layout::land());
    let mut field = Field::new();
    // What a chunk of the field costs, once: the 64 m squares are worked
    // out the first time a tile in them is placed.
    let started = std::time::Instant::now();
    for cz in 0..8 {
        for cx in -4..4 {
            let _ = cover::soil(&field, &g, cx as f32 * 64.0 + 1.0, cz as f32 * 64.0 + 1.0);
        }
    }
    println!(
        "field: {} chunks in {:.1} ms",
        field.chunks(),
        started.elapsed().as_secs_f32() * 1000.0
    );
    let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
    let px = 8.0;
    let (w, h) = (((x1 - x0) * px) as usize, ((z1 - z0) * px) as usize);
    let mut img = vec![0u8; w * h * 3];
    for j in 0..h {
        for i in 0..w {
            let (x, z) = (x0 + i as f32 / px, z0 + j as f32 / px);
            let s = cover::soil(&field, &g, x, z);
            let c = if g.depth(x, z) > 0.0 {
                [0.25, 0.45, 0.6]
            } else {
                let base = palette.of(sim::arena::Material::Grass);
                look::palette::lit(cover::ground(&palette, base, &s, x, z))
            };
            for k in 0..3 {
                img[(j * w + i) * 3 + k] = (c[k].clamp(0.0, 1.0) * 255.0 * 0.7) as u8;
            }
        }
    }
    let (tx0, tz0) = (
        (x0 / cover::TILE).floor() as i32,
        (z0 / cover::TILE).floor() as i32,
    );
    let (tx1, tz1) = (
        (x1 / cover::TILE).ceil() as i32,
        (z1 / cover::TILE).ceil() as i32,
    );
    let mut count = [0usize; 9];
    for tz in tz0..tz1 {
        for tx in tx0..tx1 {
            for t in cover::place(&mut field, &g, (tx, tz), band) {
                let (c, r) = match t.kind {
                    Kind::Grass => ([70, 200, 70], 1.0),
                    Kind::Sedge => ([10, 90, 40], 2.0),
                    Kind::Reed => ([240, 220, 120], 2.0),
                    Kind::Clover => ([150, 230, 90], 1.0),
                    Kind::SeedHead => ([230, 210, 150], 1.0),
                    Kind::Litter => ([200, 130, 50], 1.0),
                    Kind::Moss => ([40, 140, 90], 2.0),
                    Kind::Pebble => ([150, 150, 160], 1.0),
                    Kind::Flower => {
                        let b = cover::bloom(&palette, t.seed, t.tone);
                        (
                            [
                                (b[0] * 255.0) as u8,
                                (b[1] * 255.0) as u8,
                                (b[2] * 255.0) as u8,
                            ],
                            2.0,
                        )
                    }
                };
                count[t.kind as usize] += 1;
                let (cx, cz) = ((t.x - x0) * px, (t.z - z0) * px);
                for dj in -(r as i32)..=(r as i32) {
                    for di in -(r as i32)..=(r as i32) {
                        let (i, j) = (cx as i32 + di, cz as i32 + dj);
                        if i >= 0 && j >= 0 && (i as usize) < w && (j as usize) < h {
                            img[(j as usize * w + i as usize) * 3..][..3].copy_from_slice(&c);
                        }
                    }
                }
            }
        }
    }
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.extend(img);
    std::fs::write(&out, ppm).expect("write");
    println!(
        "{out}: grass {} sedge {} reed {} flower {} clover {} seed {} litter {} moss {} pebble {}; chunks {}",
        count[0],
        count[1],
        count[2],
        count[3],
        count[4],
        count[5],
        count[6],
        count[7],
        count[8],
        field.chunks()
    );
}
