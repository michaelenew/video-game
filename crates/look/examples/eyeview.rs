//! **A quick eye on a map**: a picture from an eye position toward a target,
//! drawn on the CPU in about a second. A sketch for judging a blockout's
//! sightlines; never a stand-in for a screenshot (level-design L10).
//!
//! ```text
//! cargo run --release -p look --example eyeview -- <map> <out.png|ppm> \
//!     "ex,ey,ez,tx,ty,tz" [fov_deg=58] [w=960] [h=540] \
//!     [--fighter x,y,z] [--reach 1500] \
//!     [--pole x,y,z,h,r]...
//! ```
//!
//! `<map>` is `valley` or `underfall`; a `--pole` is a stand-in (a creature the map does not hold), flat orange; a second map is one more line in `atlas_of`.
//! Coordinates are map metres.

use look::eyeview::{Params, render};
use sim::atlas::{self, Atlas};

fn atlas_of(name: &str) -> Option<&'static Atlas> {
    match name {
        "valley" => Some(atlas::valley()),
        "underfall" => Some(atlas::underfall()),
        _ => None,
    }
}

fn nums(s: &str, n: usize) -> Vec<f32> {
    let v: Vec<f32> = s
        .split(',')
        .map(|t| {
            t.trim()
                .parse()
                .unwrap_or_else(|_| usage(&format!("not a number: {t}")))
        })
        .collect();
    if v.len() != n {
        usage(&format!("expected {n} numbers in \"{s}\""));
    }
    v
}

fn usage(why: &str) -> ! {
    eprintln!(
        "{why}\nusage: eyeview <map> <out.png|ppm> \"ex,ey,ez,tx,ty,tz\" [fov=58] [w=960] \
         [h=540] [--fighter x,y,z] [--reach m] [--pole x,y,z,h,r]"
    );
    std::process::exit(2);
}

fn main() {
    let mut pos = Vec::new();
    let (mut fighter, mut reach) = (None, None);
    let mut poles: Vec<Vec<f32>> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--fighter" => fighter = args.next().map(|s| nums(&s, 3)),
            "--pole" => poles.extend(args.next().map(|s| nums(&s, 5))),
            "--reach" => reach = args.next().map(|s| nums(&s, 1)[0]),
            _ => pos.push(a),
        }
    }
    if pos.len() < 3 {
        usage("needs a map, an output file and an eye");
    }
    let Some(map) = atlas_of(&pos[0]) else {
        usage(&format!("no map called {}", pos[0]));
    };
    let v = nums(&pos[2], 6);
    let mut p = Params::new([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
    if let Some(s) = pos.get(3) {
        p.fov = s.parse().unwrap_or(p.fov);
    }
    if let Some(s) = pos.get(4) {
        p.w = s.parse().unwrap_or(p.w);
    }
    if let Some(s) = pos.get(5) {
        p.h = s.parse().unwrap_or(p.h);
    }
    p.fighter = fighter.map(|f| [f[0], f[1], f[2]]);
    p.poles = poles
        .iter()
        .map(|v| [v[0], v[1], v[2], v[3], v[4]])
        .collect();
    if let Some(r) = reach {
        p.reach = r;
    }
    let g = |v: sim::Fx| v.to_f32_for_render();
    println!(
        "map x {:.0}..{:.0}, z {:.0}..{:.0}",
        g(map.lo.0),
        g(map.hi.0),
        g(map.lo.1),
        g(map.hi.1)
    );
    for pl in &map.places {
        println!(
            "  {:<22} at ({:.0}, {:.0}, {:.0})",
            pl.get().name,
            g(pl.at.x),
            g(pl.at.y),
            g(pl.at.z)
        );
    }
    let t = std::time::Instant::now();
    let px = render(map, &p);
    let out = &pos[1];
    if out.ends_with(".png") {
        let ppm = format!("{out}.ppm");
        look::sheet::write(&ppm, p.w, p.h, &px);
        let ok = std::process::Command::new("convert")
            .args([&ppm, out])
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            let _ = std::fs::remove_file(&ppm);
            println!("{out}");
        } else {
            eprintln!("convert failed; left {ppm}");
        }
    } else {
        look::sheet::write(out, p.w, p.h, &px);
    }
    println!(
        "{:.2} s (includes the heightfield)",
        t.elapsed().as_secs_f32()
    );
}
