//! Draw one picture from a fighter's camera and write it as a PNG.
//!
//! ```text
//! cargo run --release -p eye --example shot -- --hunt ridgeback
//! cargo run --release -p eye --example shot -- --valley hearth --yaw 90 --pitch -5
//! cargo run --release -p eye --example shot -- --list
//! ```
//!
//! Scenario (one of):
//!   --hunt <species>     a hunt in the creature's own arena (default ridgeback)
//!   --valley <place>     the valley, arriving at that place (`sim::World::arrive`)
//!   --underfall          the Underfall, from the Lip (`--at x,z` stands elsewhere)
//!   --arena <name>       with --hunt: fight somewhere else
//! Fighter:
//!   --class <name>       default champion
//!   --walk <frames>      hold W for this many frames first (default 0)
//!   --frames <n>         let the world run n idle frames first (a creature moves)
//! Camera:
//!   --yaw <deg> --pitch <deg>   where to look (default: at the creature, or
//!                               along the facing); pitch is positive up
//!   --fov <deg>                 vertical field of view (default 58)
//! Picture:
//!   --size WxH           default 320x180
//!   --scale <k>          write each pixel k times as wide and tall (default 1)
//!   --no-overlay         no crosshair or labels
//!   --out <path>         default target/eye.png
//!   --time <n>           also time n draws and print the mean

use std::time::Instant;

use sim::input::Input;
use sim::{Class, Fx, World};

fn arg(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn has(flag: &str) -> bool {
    std::env::args().any(|a| a == flag)
}

fn main() {
    // BASE=1: the build before the slope band and the camera's floor behind
    // (2026-12-12), for a before picture from the same tree.
    if std::env::var("BASE").is_ok() {
        sim::oven::set_scalar(sim::oven::Scalar::SlopeBand, 0);
        sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
    }
    if let Ok(v) = std::env::var("RISE_M") {
        let m = (v.parse::<f32>().unwrap_or(0.0) * 65536.0) as i32;
        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, m);
    }
    if has("--list") {
        println!("arenas:");
        for a in sim::arena::all() {
            println!("  {}", a.slug());
        }
        println!("species with a hunt:");
        for s in sim::species::all() {
            println!("  {}", s.slug());
        }
        return;
    }
    let class = arg("--class")
        .and_then(|n| {
            sim::class::ALL_CLASSES
                .iter()
                .copied()
                .find(|c| c.name().to_lowercase().contains(&n.to_lowercase()))
        })
        .unwrap_or(Class::Champion);

    let mut world = if has("--underfall") {
        World::arrive(
            [class],
            sim::valley::Journey::default(),
            sim::underfall::START,
            None,
            1,
        )
    } else if let Some(place) = arg("--valley") {
        let arena = sim::arena::named(&place).unwrap_or_else(|| {
            eprintln!("no arena is called {place} (try --list)");
            std::process::exit(2);
        });
        World::arrive([class], sim::valley::Journey::default(), arena.id, None, 1)
    } else {
        let name = arg("--hunt").unwrap_or_else(|| "ridgeback".into());
        let sp = sim::species::named(&name).unwrap_or_else(|| {
            eprintln!("no species is called {name} (try --list)");
            std::process::exit(2);
        });
        match arg("--arena") {
            Some(a) => {
                let arena = sim::arena::named(&a).unwrap_or_else(|| {
                    eprintln!("no arena is called {a}");
                    std::process::exit(2);
                });
                let mut herd = [None; sim::monster::MAX_MONSTERS];
                herd[0] = Some(sp.id);
                World::hunt_in([class], herd, arena.id)
            }
            None => World::hunt_of([class], sp.id),
        }
    };

    if let Some(at) = arg("--at") {
        let v: Vec<i32> = at
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        if let [x, z, ..] = v[..] {
            let (x, z) = (Fx::from_int(x), Fx::from_int(z));
            let ground = world.terrain();
            // A third number is the height to look down from, for what is
            // underfoot (as `SHOT_AT`'s): 400 would land on the Shelf.
            let from = v.get(2).copied().unwrap_or(400);
            let y = ground.ground_under(sim::V3::new(x, Fx::from_int(from), z));
            world.players[0].pos = sim::V3::new(x, y, z);
        }
    }

    let look = match (arg("--yaw"), arg("--pitch")) {
        (None, None) => None,
        (y, p) => Some(eye::Look::degrees(
            y.and_then(|v| v.parse().ok()).unwrap_or(0.0),
            p.and_then(|v| v.parse().ok()).unwrap_or(-12.0),
        )),
    };

    // Run the world a while: idle, or walking forward along the camera.
    let idle: u32 = arg("--frames").and_then(|n| n.parse().ok()).unwrap_or(0);
    let walk: u32 = arg("--walk").and_then(|n| n.parse().ok()).unwrap_or(0);
    let aim = look.map_or(0, |l| l.aim);
    for _ in 0..idle {
        world.advance([Input::default()]);
    }
    for _ in 0..walk {
        world.advance([Input::looking_at(Input::W, aim, 0)]);
    }

    let (w, h) = arg("--size")
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((320usize, 180usize));
    let mut opts = eye::Options::new(w, h);
    opts.look = look;
    opts.overlay = !has("--no-overlay");
    if let Some(f) = arg("--fov").and_then(|v| v.parse().ok()) {
        opts.fov_degrees = f;
    }

    let img = eye::draw_with(&world, 0, &opts);
    for l in &img.labels {
        println!(
            "{} at {:.0} m, head at pixel ({:.0}, {:.0}){}",
            l.text,
            l.metres,
            l.at.0,
            l.at.1,
            if l.on_screen {
                ""
            } else {
                " (off the picture)"
            }
        );
    }
    let scale: usize = arg("--scale").and_then(|v| v.parse().ok()).unwrap_or(1);
    let out = arg("--out").unwrap_or_else(|| "target/eye.png".into());
    img.scaled(scale.max(1))
        .write_png(&out)
        .expect("writing the png");
    println!("{out}  ({}x{})", img.w * scale.max(1), img.h * scale.max(1));

    if let Some(n) = arg("--time").and_then(|v| v.parse::<u32>().ok()) {
        let t = Instant::now();
        for _ in 0..n {
            std::hint::black_box(eye::draw_with(&world, 0, &opts));
        }
        println!(
            "{:.2} ms a picture at {w}x{h} (mean of {n})",
            t.elapsed().as_secs_f64() * 1000.0 / n as f64
        );
    }
}
